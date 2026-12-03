# portscan-rs

Fast multithreaded TCP connect scanner written in Rust, **zero dependencies** (std only).

```console
$ portscan-rs 10.10.13.37 -p 1-10000 -t 400
[*] scanning 10.10.13.37 (10.10.13.37) · 10000 ports · 400 threads

PORT      STATE  SERVICE
22/tcp    open   ssh
80/tcp    open   http
6379/tcp  open   redis

[*] done in 3.41s · 3 open
```

## Build

```bash
cargo build --release
./target/release/portscan-rs <host> [-p 1-1024|22,80,443] [-t threads] [--timeout ms]
```

## How it works

- a pool of worker threads pulls ports from a shared atomic counter
- each worker does a full TCP handshake with `connect_timeout`
- open ports are sent back over a channel, then sorted and matched to common services

> ⚠️ Only scan hosts you own or are explicitly authorized to test (your lab, CTF / Root-Me / HTB targets).
