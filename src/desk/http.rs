//! API istemcisinin istekleri. Ayrı iş parçacığında çalışır, pencere donmaz.

use crate::curl::{self, Request};
use crate::address;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const BODY_LIMIT: u64 = 50 * 1024 * 1024;

pub fn send(request: &Request) -> Value {
    let started = Instant::now();
    match exchange(request) {
        Ok((code, reason, headers, body)) => {
            let class = if code < 300 { "iyi" } else if code < 400 { "orta" } else { "kotu" };
            let millis = started.elapsed().as_millis();
            json!({
                "durum": format!("{code} {reason}   ·   {millis} ms   ·   {}", curl::size(body.len())),
                "sinif": class,
                "basliklar": headers.trim_end(),
                "govde": curl::readable(&body),
            })
        }
        Err(error) => json!({ "durum": format!("Bağlanılamadı: {error}"), "sinif": "kotu", "basliklar": "", "govde": "" }),
    }
}

fn exchange(request: &Request) -> Result<(u16, String, String, Vec<u8>), Box<dyn std::error::Error>> {
    // Kendinden imzalı sertifika yalnızca bu makinenin kendi adreslerinde kabul edilir
    let local = address::is_loopback(address::host_of(&request.url));
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .disable_verification(local)
        .build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        .http_status_as_error(false)
        .allow_non_standard_methods(true)
        // Yerel adrese giden istek sertifika denetimsizdir: başka makineye yönlenirse izlenmez
        .max_redirects(if local { 0 } else { 10 })
        .max_redirects_will_error(false)
        .tls_config(tls)
        .build()
        .into();
    let mut builder = ureq::http::Request::builder().method(request.method.as_str()).uri(&request.url);
    for (name, value) in curl::header_lines(&request.headers) {
        builder = builder.header(name, value);
    }
    let mut response = if request.body.is_empty() {
        agent.run(builder.body(())?)?
    } else {
        agent.run(builder.body(request.body.clone())?)?
    };
    let status = response.status();
    let mut headers = String::new();
    for (name, value) in response.headers() {
        headers.push_str(&format!("{name}: {}\n", String::from_utf8_lossy(value.as_bytes())));
    }
    let body = response.body_mut().with_config().limit(BODY_LIMIT).read_to_vec()?;
    Ok((status.as_u16(), status.canonical_reason().unwrap_or("").to_string(), headers, body))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn sends_method_headers_and_body() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut seen = Vec::new();
            let mut buffer = [0; 1024];
            while !seen.ends_with(b"{\"a\":1}") {
                let n = stream.read(&mut buffer).unwrap();
                assert!(n > 0, "istek yarım kaldı");
                seen.extend_from_slice(&buffer[..n]);
            }
            stream.write_all(b"HTTP/1.1 404 Not Found\r\nX-Deneme: evet\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"b\":[1,2]}").unwrap();
            String::from_utf8(seen).unwrap()
        });
        let answer = send(&Request {
            method: "PUT".to_string(),
            url: format!("http://127.0.0.1:{port}/x"),
            headers: "Content-Type: application/json\nX-Yetki: gizli".to_string(),
            body: "{\"a\":1}".to_string(),
        });
        let seen = server.join().unwrap().to_lowercase();
        assert!(seen.starts_with("put /x http/1.1"));
        assert!(seen.contains("x-yetki: gizli"));
        assert!(answer["durum"].as_str().unwrap().starts_with("404 Not Found"), "{answer}");
        assert_eq!(answer["sinif"], "kotu");
        assert!(answer["basliklar"].as_str().unwrap().contains("x-deneme: evet"));
        assert!(answer["govde"].as_str().unwrap().contains("\"b\""));
    }

    #[test]
    fn closed_server_is_an_error() {
        let answer = send(&Request { method: "GET".to_string(), url: "http://127.0.0.1:9/".to_string(), ..Default::default() });
        assert!(answer["durum"].as_str().unwrap().starts_with("Bağlanılamadı"), "{answer}");
    }
}
