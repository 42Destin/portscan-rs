use std::env;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process::exit;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::{Duration, Instant};

const GREEN: &str = "\x1b[1;32m";
const CYAN: &str = "\x1b[36m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

fn service(port: u16) -> &'static str {
    match port {
        21 => "ftp",
        22 => "ssh",
        23 => "telnet",
        25 => "smtp",
        53 => "dns",
        80 => "http",
        110 => "pop3",
        111 => "rpcbind",
        135 => "msrpc",
        139 => "netbios",
        143 => "imap",
        443 => "https",
        445 => "smb",
        993 => "imaps",
        995 => "pop3s",
        1433 => "mssql",
        1521 => "oracle",
        2049 => "nfs",
        3000 => "dev-http",
        3306 => "mysql",
        3389 => "rdp",
        5432 => "postgres",
        5900 => "vnc",
        6379 => "redis",
        8000 | 8080 | 8888 => "http-alt",
        8443 => "https-alt",
        9200 => "elasticsearch",
        27017 => "mongodb",
        _ => "?",
    }
}

fn parse_ports(spec: &str) -> Result<Vec<u16>, String> {
    let mut ports = Vec::new();
    for part in spec.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            let a: u16 = a.parse().map_err(|_| format!("bad port: {a}"))?;
            let b: u16 = b.parse().map_err(|_| format!("bad port: {b}"))?;
            if a > b {
                return Err(format!("bad range: {part}"));
            }
            ports.extend(a..=b);
        } else {
            ports.push(part.parse().map_err(|_| format!("bad port: {part}"))?);
        }
    }
    ports.sort_unstable();
    ports.dedup();
    Ok(ports)
}

fn usage() -> ! {
    eprintln!("usage: portscan-rs <host> [-p 1-1024|22,80,443] [-t threads] [--timeout ms]");
    exit(1);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        usage();
    }
    let host = args[0].clone();
    let mut spec = "1-1024".to_string();
    let mut threads = 200usize;
    let mut timeout = 400u64;
    let mut it = args.iter().skip(1);
    while let Some(a) = it.next() {
        let v = it.next().unwrap_or_else(|| usage());
        match a.as_str() {
            "-p" => spec = v.clone(),
            "-t" => threads = v.parse().unwrap_or_else(|_| usage()),
            "--timeout" => timeout = v.parse().unwrap_or_else(|_| usage()),
            _ => usage(),
        }
    }

    let ports = parse_ports(&spec).unwrap_or_else(|e| {
        eprintln!("{e}");
        exit(1)
    });
    let ip = match (host.as_str(), 0).to_socket_addrs().ok().and_then(|mut a| a.next()) {
        Some(a) => a.ip(),
        None => {
            eprintln!("cannot resolve {host}");
            exit(1)
        }
    };

    println!("{CYAN}[*]{RESET} scanning {host} ({ip}) · {} ports · {threads} threads", ports.len());
    let start = Instant::now();
    let ports = Arc::new(ports);
    let next = Arc::new(AtomicU32::new(0));
    let (tx, rx) = mpsc::channel();
    let timeout = Duration::from_millis(timeout);

    for _ in 0..threads.max(1).min(ports.len().max(1)) {
        let (ports, next, tx) = (Arc::clone(&ports), Arc::clone(&next), tx.clone());
        thread::spawn(move || loop {
            let i = next.fetch_add(1, Ordering::Relaxed) as usize;
            let Some(&port) = ports.get(i) else { break };
            if TcpStream::connect_timeout(&SocketAddr::new(ip, port), timeout).is_ok() {
                let _ = tx.send(port);
            }
        });
    }
    drop(tx);

    let mut open: Vec<u16> = rx.into_iter().collect();
    open.sort_unstable();
    if open.is_empty() {
        println!("{DIM}no open ports found{RESET}");
    } else {
        println!("\n{DIM}PORT      STATE  SERVICE{RESET}");
        for p in &open {
            println!("{GREEN}{:<9}{RESET} open   {}", format!("{p}/tcp"), service(*p));
        }
    }
    println!("\n{CYAN}[*]{RESET} done in {:.2}s · {} open", start.elapsed().as_secs_f64(), open.len());
}
