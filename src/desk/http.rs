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
        Err(error) => problem(&format!("Bağlanılamadı: {error}")),
    }
}

/// Sunucuya ulaşmamış isteğin yanıtı.
pub fn problem(text: &str) -> Value {
    json!({ "durum": text, "sinif": "kotu", "basliklar": "", "govde": "" })
}

/// Kısa bir metin yanıtı; olmazsa sessizce `None`. Bekletmez: 4 saniyede vazgeçer.
pub fn read(url: &str) -> Option<String> {
    let request = Request { method: "GET".to_string(), url: url.to_string(), headers: "User-Agent: tuy".to_string(), body: String::new() };
    let (code, _, _, body) = exchange_within(&request, 4, 256 * 1024).ok()?;
    (code == 200).then(|| String::from_utf8_lossy(&body).to_string())
}

fn exchange(request: &Request) -> Result<(u16, String, String, Vec<u8>), Box<dyn std::error::Error>> {
    exchange_within(request, 60, BODY_LIMIT)
}

fn exchange_within(request: &Request, secs: u64, limit: u64) -> Result<(u16, String, String, Vec<u8>), Box<dyn std::error::Error>> {
    // Kendinden imzalı sertifika yalnızca bu makinenin kendi adreslerinde kabul edilir
    let local = address::is_loopback(address::host_of(&request.url));
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .disable_verification(local)
        .build();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(secs)))
        .http_status_as_error(false)
        .allow_non_standard_methods(true)
        // Yerel adrese giden istek sertifika denetimsizdir: başka makineye yönlenirse izlenmez
        .max_redirects(if local { 0 } else { 10 })
        .max_redirects_will_error(false)
        .tls_config(tls);
    // "localhost" önce ::1 olarak denenir. Sunucu yalnızca 127.0.0.1'i dinliyorsa Windows bunu ancak iki saniyede bildirir
    #[cfg(windows)]
    let config = match address::port_of(&request.url) {
        Some(port) if local && address::host_of(&request.url).ends_with("localhost") && super::system::only_ipv4(port) => {
            config.ip_family(ureq::config::IpFamily::Ipv4Only)
        }
        _ => config,
    };
    let agent: ureq::Agent = config.build().into();
    let mut builder = ureq::http::Request::builder().method(request.method.as_str()).uri(address::sendable(&request.url));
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
    let body = response.body_mut().with_config().limit(limit).read_to_vec()?;
    Ok((status.as_u16(), status.canonical_reason().unwrap_or("").to_string(), headers, body))
}

pub const RELEASES: &str = "https://github.com/ridvanc/browser/releases/latest";

/// Yayındaki son sürüm. Yalnızca kullanıcı isteyince sorulur; depo gizliyse GitHub "yok" der.
pub fn latest_version() -> Option<String> {
    let request = Request {
        method: "GET".to_string(),
        url: "https://api.github.com/repos/ridvanc/browser/releases/latest".to_string(),
        headers: "User-Agent: tuy\nAccept: application/vnd.github+json".to_string(),
        body: String::new(),
    };
    let (code, _, _, body) = exchange(&request).ok()?;
    let answer: Value = serde_json::from_slice(&body).ok()?;
    answer["tag_name"].as_str().filter(|_| code == 200).map(|tag| tag.trim_start_matches('v').to_string())
}

/// "0.10.0", "0.9.1"den yenidir.
pub fn is_newer(other: &str, own: &str) -> bool {
    let parts = |text: &str| text.split('.').map(|part| part.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    parts(other) > parts(own)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn versions_compare_by_number() {
        assert!(is_newer("0.10.0", "0.9.1") && is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("0.2.0", "0.2.0") && !is_newer("0.1.9", "0.2.0"));
    }

    #[test]
    fn localhost_answers_at_once() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 1024]).unwrap();
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
        });
        let started = Instant::now();
        let answer = send(&Request { method: "GET".to_string(), url: format!("http://localhost:{port}/"), headers: String::new(), body: String::new() });
        server.join().unwrap();
        assert_eq!(answer["govde"], "ok");
        assert!(started.elapsed() < Duration::from_millis(1500), "::1 beklendi: {:?}", started.elapsed());
    }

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
            url: format!("http://127.0.0.1:{port}/x y?ad=ğ"),
            headers: "Content-Type: application/json\nX-Yetki: gizli".to_string(),
            body: "{\"a\":1}".to_string(),
        });
        let seen = server.join().unwrap().to_lowercase();
        assert!(seen.starts_with("put /x%20y?ad=%c4%9f http/1.1"), "{seen}");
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
