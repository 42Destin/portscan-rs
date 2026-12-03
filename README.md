<div align="center">

<img src="assets/demo.svg" width="100%" alt="portscan-rs demo"/>

<img src="https://img.shields.io/badge/Rust-0a0e14?style=for-the-badge&labelColor=0a0e14&logo=rust&logoColor=00d4ff"/>
<img src="https://img.shields.io/badge/dependencies-0-00d4ff?style=for-the-badge&labelColor=0a0e14"/>
<img src="https://img.shields.io/badge/10k_ports-%3C1s-00ff9c?style=for-the-badge&labelColor=0a0e14"/>

**A blazing-fast, multithreaded TCP port scanner. Pure Rust, standard library only.**

</div>

## ✨ Features

- ⚡ **Fast**: hundreds of worker threads share one atomic work queue, so no thread ever sits idle
- 🎯 **Flexible targets**: ranges and lists (`-p 1-1024`, `-p 22,80,443`, `-p 1-100,8080`)
- 🏷️ **Service hints** for 30+ common ports (ssh, smb, redis, mongodb, rdp…)
- 📦 **Zero dependencies**: one tiny static binary, builds in seconds

## 🚀 Quick start

```bash
git clone https://github.com/42Destin/portscan-rs && cd portscan-rs
cargo build --release
./target/release/portscan-rs <host> [-p 1-1024] [-t 200] [--timeout 400]
```

## 🧠 How it works

```
 ports ──► AtomicU32 cursor ──► N worker threads ──► connect_timeout() ──► mpsc channel ──► sorted report
```

Each worker grabs the next port index with `fetch_add`, attempts a full TCP handshake with a timeout and reports open ports through a channel. No async runtime, no locks.

> ⚠️ Only scan machines you own or are explicitly authorized to test (your lab, Root-Me, HTB, CTF targets).
