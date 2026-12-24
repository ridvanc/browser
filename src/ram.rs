//! Tarayıcının gerçek bellek kullanımı: kendimiz + WebKit'in bütün alt süreçleri.
//! PSS kullanılır; paylaşılan kütüphaneler böylece iki kez sayılmaz.

use std::fs;

#[derive(Debug, Clone, PartialEq)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    pub kb: u64,
}

pub fn measure(root: u32) -> Vec<Process> {
    let mut found: Vec<Process> = Vec::new();
    let mut queue = vec![root];
    while let Some(pid) = queue.pop() {
        if found.iter().any(|p| p.pid == pid) {
            continue;
        }
        let name = fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        found.push(Process { pid, name: name.trim().to_string(), kb: process_kb(pid) });
        queue.extend(children(pid));
    }
    found
}

#[cfg_attr(not(gtk), allow(dead_code))]
pub fn total_mb(processes: &[Process]) -> u64 {
    processes.iter().map(|p| p.kb).sum::<u64>() / 1024
}

fn process_kb(pid: u32) -> u64 {
    if let Ok(text) = fs::read_to_string(format!("/proc/{pid}/smaps_rollup")) {
        if let Some(kb) = field_kb(&text, "Pss:") {
            return kb;
        }
    }
    // smaps_rollup okunamazsa: özel (paylaşılmayan) bellek
    let text = fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    field_kb(&text, "RssAnon:").unwrap_or(0)
}

/// "Pss:   1234 kB" satırındaki sayı.
fn field_kb(text: &str, field: &str) -> Option<u64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(field) {
            return rest.split_whitespace().next()?.parse::<u64>().ok();
        }
    }
    None
}

fn children(pid: u32) -> Vec<u32> {
    let mut all = Vec::new();
    let Ok(threads) = fs::read_dir(format!("/proc/{pid}/task")) else { return all };
    for thread in threads {
        let Ok(thread) = thread else { continue };
        let path = thread.path().join("children");
        let text = fs::read_to_string(path).unwrap_or_default();
        for word in text.split_whitespace() {
            if let Ok(child) = word.parse::<u32>() {
                all.push(child);
            }
        }
    }
    all
}

#[cfg_attr(not(gtk), allow(dead_code))]
/// Bu makinede verilen portu dinleyen biri var mı?
pub fn is_listening(port: u16) -> bool {
    listeners().iter().any(|(listening, _)| *listening == port)
}

/// HTTP konuşmadığı bilinen yaygın servisler.
const NOT_HTTP: &[u16] = &[3306, 5432, 6379, 27017, 5672, 9092, 11211, 1433, 1521, 2181, 5037, 5900];

/// Çalışan geliştirme sunucuları: port ve (öğrenilebiliyorsa) süreç adı.
pub fn dev_servers() -> Vec<(u16, String)> {
    let mut found = listeners();
    // 32768 ve üstü çoğunlukla geçici portlardır
    found.retain(|(port, _)| *port >= 1024 && *port < 32768 && !NOT_HTTP.contains(port));
    found.sort_unstable();
    found.dedup_by_key(|(port, _)| *port);
    let names = if found.is_empty() { Vec::new() } else { socket_owners() };
    let mut servers = Vec::new();
    for (port, inode) in found {
        let owner = names.iter().find(|(socket, _)| *socket == inode);
        servers.push((port, owner.map(|(_, name)| name.clone()).unwrap_or_default()));
    }
    servers
}

fn listeners() -> Vec<(u16, u64)> {
    let mut all = parse_listening(&fs::read_to_string("/proc/net/tcp").unwrap_or_default());
    all.extend(parse_listening(&fs::read_to_string("/proc/net/tcp6").unwrap_or_default()));
    all
}

/// Dinlenen (port, soket numarası) çiftleri.
fn parse_listening(table: &str) -> Vec<(u16, u64)> {
    let mut all = Vec::new();
    for line in table.lines().skip(1) {
        let columns: Vec<&str> = line.split_whitespace().collect();
        // 1: yerel adres, 3: durum (0A = LISTEN), 9: soket numarası
        if columns.len() < 10 || columns[3] != "0A" {
            continue;
        }
        let Some((_, port)) = columns[1].rsplit_once(':') else { continue };
        if let (Ok(port), Ok(inode)) = (u16::from_str_radix(port, 16), columns[9].parse::<u64>()) {
            all.push((port, inode));
        }
    }
    all
}

/// Kendi süreçlerimizin açık soketleri: (soket numarası, süreç adı). Başkalarınınki okunamaz.
fn socket_owners() -> Vec<(u64, String)> {
    let mut all = Vec::new();
    let Ok(processes) = fs::read_dir("/proc") else { return all };
    for process in processes {
        let Ok(process) = process else { continue };
        if !process.file_name().to_string_lossy().starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let Ok(files) = fs::read_dir(process.path().join("fd")) else { continue };
        let mut name = String::new();
        for file in files {
            let Ok(file) = file else { continue };
            let Ok(target) = fs::read_link(file.path()) else { continue };
            let target = target.to_string_lossy().to_string();
            let Some(inode) = target.strip_prefix("socket:[").and_then(|t| t.strip_suffix(']')) else { continue };
            if name.is_empty() {
                name = fs::read_to_string(process.path().join("comm")).unwrap_or_default().trim().to_string();
            }
            if let Ok(inode) = inode.parse::<u64>() {
                all.push((inode, name.clone()));
            }
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fields() {
        let text = "Rss:  900 kB\nPss:                4321 kB\nPss_Dirty: 1 kB\n";
        assert_eq!(field_kb(text, "Pss:"), Some(4321));
        assert_eq!(field_kb(text, "Yok:"), None);
    }

    #[test]
    fn measures_itself() {
        let all = measure(std::process::id());
        assert!(all[0].kb > 0);
        assert!(!all[0].name.is_empty());
    }

    #[test]
    fn names_the_server_process() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(is_listening(port));
        let inode = listeners().iter().find(|(p, _)| *p == port).unwrap().1;
        assert!(socket_owners().iter().any(|(socket, name)| *socket == inode && !name.is_empty()));
        drop(listener);
        assert!(!is_listening(port));
    }

    #[test]
    fn finds_listening_ports() {
        let table = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
\
            0: 0100007F:0BB8 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 77 1 x
\
            1: 0100007F:1F90 0100007F:9999 01 00000000:00000000 00:00000000 00000000  1000        0 78 1 x
\
            2: bozuk
\
            3: 00000000:0016 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 79 1 x
";
        assert_eq!(parse_listening(table), vec![(3000, 77), (22, 79)]);
    }
}
