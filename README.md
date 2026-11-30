# Vivarium

> A cross-platform malware analysis sandbox. One static binary that builds, runs, monitors and tears down isolated analysis labs for Windows and Linux samples, driven by flags in a terminal or by its own local web interface.

<p align="center">
  <img src="assets/gif/logo.gif" alt="Vivarium" width="200">
</p>

**Status:** Design / pre-alpha. Everything here is written from scratch. "Vivarium" is a working name and can be changed.

**Releases:**

| Artifact | Target | Purpose |
|---|---|---|
| `vivarium.exe` | Windows x86_64 host | Run labs on a Windows machine (Hyper-V / QEMU-WHPX backends). Web interface embedded |
| `vivarium` (ELF) | Linux x86_64 / aarch64 host | Run labs on a Linux machine (KVM, gVisor, Kata backends). Web interface embedded |
| `vivarium-agent.exe` | Windows guest | In-guest monitor and executor |
| `vivarium-agent` (ELF) | Linux guest | In-guest monitor and executor |

> **Legal and safety notice:** This tool executes malicious software on purpose. Use it only on machines and networks you own or are authorized to use. Read [Security Model](#12-security-model-and-safe-operation) before analyzing real samples.

---

## Table of Contents

1. [Goals and Non-Goals](#1-goals-and-non-goals)
2. [Language Decision: Rust](#2-language-decision-rust)
3. [Support Matrix](#3-support-matrix)
4. [Architecture](#4-architecture)
5. [Components in Detail](#5-components-in-detail)
6. [Normalized Event Schema](#6-normalized-event-schema)
7. [Interfaces: CLI and Web](#7-interfaces-cli-and-web)
8. [Profiles](#8-profiles)
9. [Configuration](#9-configuration)
10. [Threat Intelligence](#10-threat-intelligence)
11. [Evasion Handling](#11-evasion-handling)
12. [Security Model and Safe Operation](#12-security-model-and-safe-operation)
13. [Repository Layout](#13-repository-layout)
14. [Dependencies (Crates)](#14-dependencies-crates)
15. [Build, Cross-Compile, Release](#15-build-cross-compile-release)
16. [Testing](#16-testing)
17. [Roadmap](#17-roadmap)
18. [Resources](#18-resources)
19. [Comparison with Related Tools](#19-comparison-with-related-tools)
20. [Performance and Resource Targets](#20-performance-and-resource-targets)
21. [Glossary](#21-glossary)
22. [Frequently Asked Design Questions](#22-frequently-asked-design-questions)
23. [Contributing and License](#23-contributing-and-license)

---

## 1. Goals and Non-Goals

### Goals

- **One CLI, one command to a working lab.** `vivarium --sample=sample.exe` and `vivarium --up=win10` should work without hand-building a lab.
- **Two front ends, one engine.** The same binary is a command line tool when given flags and a local web interface when double clicked. Both drive the same orchestrator, so neither can do something the other cannot.
- **Auto-detection.** Identify the sample type (PE, ELF, APK, script, Office, archive) and pick the right environment.
- **Fake internet built in.** A from-scratch network simulator (DNS, HTTP/S, SMTP, FTP, IRC, catch-all TCP/UDP) with full packet capture. Works the same for every guest OS.
- **Monitoring on three axes:** network, process, and interaction (files, registry, mutexes, persistence), plus a simulated user so dormant samples wake up.
- **One normalized event schema** across Windows, Linux, so reports, timelines, and intel lookups are OS-agnostic.
- **Everything CLI and scriptable.** Machine-readable JSON output everywhere. No GUI required.
- **Free threat-intel enrichment** using no-cost APIs.
- **Declarative profiles** (YAML) to define which tools are installed in a sandbox.
- **Two native releases:** Windows `.exe` and Linux ELF.

### Non-Goals (for v1)

- A web UI (an optional read-only report viewer may come later).
- Cloud / multi-tenant hosted service.
- Defeating every anti-analysis technique. Evasion handling is an ongoing area, not a v1 promise.
- macOS samples or hosts.
- Replacing full reverse-engineering suites. Vivarium launches and wraps RE tools; it does not reimplement Ghidra.

---

## 2. Language Decision: Rust

**Decision: Rust** for the host CLI, orchestrator, network simulator, and both guest agents.

| Criterion | Rust | Go | Winner |
|---|---|---|---|
| Parsing hostile input (PE, ELF, PCAP, APK, malformed protocols) | Memory-safe, no GC, strong type system | Memory-safe, but GC | Rust (slight) |
| Windows system APIs (ETW, registry, processes, Hyper-V) | Official Microsoft `windows` crate covers the Win32/WinRT surface | Community wrappers, more cgo | Rust |
| Linux eBPF | `aya` is pure Rust, no libbpf or C toolchain needed | `cilium/ebpf` is excellent | Tie |
| Small, low-noise guest agent | Tiny binaries, no runtime, predictable behavior | Larger binary, runtime threads and GC | Rust |
| Single static binary, both platforms | Yes (`musl` on Linux, static CRT on Windows) | Yes, easier | Go (slight) |
| Cross-compilation ease | Good with `cross` / `cargo-zigbuild` | Excellent, built in | Go |
| Development speed | Slower, steeper learning curve | Faster | Go |
| Async networking at scale (fake services) | `tokio`, `hyper`, `rustls`, `hickory-dns` | `net/http`, goroutines | Tie |
| Ecosystem for malware analysis | `goblin`, `object`, `yara-x`, `pelite` | `debug/pe`, `debug/elf`, fewer YARA options | Rust |

**Why Rust wins for this project:**

1. The tool's whole job is reading attacker-controlled data (binaries, network traffic, guest-produced logs). Memory safety in the code that touches that data is a security feature, not a style choice.
2. The guest agent runs next to malware. A tiny, runtime-free, GC-free binary has a smaller footprint to fingerprint, and predictable timing.
3. Windows and Linux kernel-level monitoring (ETW and eBPF) both have strong, maintained Rust libraries.
4. YARA-X (VirusTotal's Rust YARA rewrite) integrates natively.

**Honest trade-off:** Go would likely get you to a prototype faster. Rust costs more up front in learning and compile times. If speed to first demo is the only priority, Go is a valid choice, but for a security tool that must parse untrusted input and ship a stealthy agent, Rust is the better long-term fit.

---

## 3. Support Matrix

### Host (where you run `vivarium`)

| Host OS | Binary | Linux-sample isolation | Windows-sample isolation | Status |
|---|---|---|---|---|
| Linux | `vivarium` (ELF) | gVisor (`runsc`), Kata Containers, Firecracker | QEMU/KVM via libvirt | Primary target |
| Windows 10/11 Pro+ | `vivarium.exe` | Linux guest VM (Hyper-V) | Hyper-V VM (default), or QEMU with WHPX | Secondary target |

### Guest (where the sample runs)

| Guest | Isolation | Monitoring | Phase |
|---|---|---|---|
| Linux ELF / scripts | gVisor / Kata / Firecracker micro-VM | eBPF, syscall trace, agent | 1 |
| Windows PE / scripts / Office | Full VM (KVM or Hyper-V) | ETW, Sysmon (optional), agent | 2 |
| Android APK | Emulator or Android-x86 in a VM | Frida, logcat, proxy | 4 |

### Important isolation notes

- **A plain Docker container is not a malware boundary.** It shares the host kernel. Vivarium's Linux backend uses a hardened runtime (gVisor or Kata) or a micro-VM. Docker-style tooling may be used for the support services only.
- **Windows malware needs a real Windows kernel.** Windows guests are always full VMs, even when the CLI feels container-like.
- **Windows host** cannot run gVisor. Linux samples on a Windows host run inside a lightweight Linux VM under Hyper-V.

---

## 4. Architecture

```mermaid
flowchart TD
    CLI["vivarium CLI<br/>clap, JSON / table / NDJSON output"]
    WEB["Local web interface<br/>embedded assets, JSON API, event stream"]
    ORC["Orchestrator<br/>job queue, state machine, snapshots"]
    TRIAGE["Triage<br/>file type, hashes, YARA, static"]
    PROF["Profile engine<br/>YAML profiles, image build"]
    INTEL["Intel client<br/>free threat-intel APIs, local cache"]
    BACK["Backend driver layer<br/>one trait, many implementations"]
    LIN["Linux backend<br/>gVisor, Kata, Firecracker"]
    WIN["Windows backend<br/>KVM or Hyper-V full VM"]
    AND["Android backend<br/>Phase 4"]
    NET["Isolated virtual network<br/>bridge or virtual switch"]
    GW["Gateway: Vivarium Net<br/>DNS, HTTP/S, SMTP, FTP, IRC, catch-all TCP/UDP<br/>TLS interception, PCAP on the bridge"]
    COLL["Host collector<br/>normalized event stream"]
    REP["Reporting<br/>json, md, html, STIX, MISP"]

    CLI --> ORC
    WEB --> ORC
    ORC --> WEB
    ORC --> TRIAGE
    ORC --> PROF
    ORC --> INTEL
    ORC --> BACK
    PROF --> BACK
    TRIAGE --> PROF
    BACK --> LIN
    BACK --> WIN
    BACK --> AND
    LIN --> NET
    WIN --> NET
    AND --> NET
    NET --> GW
    GW --> COLL
    LIN --> COLL
    WIN --> COLL
    AND --> COLL
    TRIAGE --> COLL
    COLL --> REP
    INTEL --> REP
    ORC --> REP
```

Guest side and host side of the telemetry path:

```mermaid
flowchart LR
    subgraph G["Inside each guest, untrusted"]
        S["sample process tree"]
        A["vivarium-agent<br/>ETW on Windows, eBPF on Linux<br/>persistence diff, socket to PID map"]
        SIM["vivarium-sim<br/>user simulator"]
        S --> A
        SIM --> S
    end
    subgraph H["Host side, out of reach of the sample"]
        PCAP["Packet capture on the bridge<br/>PCAPNG"]
        FAKE["Fake services<br/>DNS, HTTP/S, SMTP, FTP, IRC"]
        SNAP["Disk diff and memory dump<br/>snapshot revert"]
        C["Collector and event store<br/>NDJSON"]
        PCAP --> C
        FAKE --> C
        SNAP --> C
    end
    A -->|"vsock on Linux, hvsocket on Hyper-V"| C
    S -->|"network traffic"| FAKE
    S -.->|"observed on the wire"| PCAP
    C --> R["Report and indicator enrichment"]
```

### Data flow for a full run

1. **Triage** the sample (type, hashes, entropy, YARA, imports, strings).
2. **Select a profile** and backend from the detected type.
3. **Create the lab:** restore a clean snapshot, attach to an isolated network, start the gateway.
4. **Start monitors:** host-side packet capture first, then the guest agent.
5. **Deliver and execute** the sample through the agent channel (never shared folders).
6. **Run the user simulator** and the timer.
7. **Collect** events, artifacts (dropped files, memory dumps, PCAP).
8. **Revert** to the clean snapshot and destroy the lab.
9. **Enrich** indicators with threat intel, then **write the report**.

```mermaid
flowchart TD
    IN["Sample in"] --> T["Triage: type, hashes, entropy, YARA, imports, strings"]
    T --> Q{"Mode"}
    Q -->|"triage only"| REPT["Static report, no execution"]
    Q -->|"full analyze"| SEL{"Detected type"}
    SEL -->|"PE or .NET or script on Windows"| PW["Windows profile<br/>full VM, KVM or Hyper-V"]
    SEL -->|"ELF or script on Linux"| PL["Linux profile<br/>gVisor, Kata or Firecracker"]
    SEL -->|"APK or DEX"| PA["Android profile<br/>Phase 4"]
    SEL -->|"unknown or packed"| PU["Fallback profile from operator flag"]
    PW --> LAB
    PL --> LAB
    PA --> LAB
    PU --> LAB
    LAB["Create lab: restore clean snapshot, isolated network, start gateway"] --> MON["Start monitors: PCAP on the bridge first, then guest agent"]
    MON --> EXEC["Deliver and execute through the agent channel"]
    EXEC --> RUN["Run: user simulator, timer, event stream"]
    RUN --> W{"Behavior during the run"}
    W -->|"dormant, no events"| ST["Stall handling: extend timer, patch sleeps, rerun with another sim profile"]
    W -->|"evasion check detected"| EV["Record the check, optionally rerun with a hardened profile"]
    W -->|"crash or early exit"| CR["Record exit code and last events"]
    W -->|"normal activity"| OK["Events, dropped files, injected regions"]
    ST --> COL
    EV --> COL
    CR --> COL
    OK --> COL
    COL["Collect: events, artifacts, memory dump, PCAP"] --> REV["Revert snapshot and destroy the lab"]
    REV --> ENR{"Intel enabled"}
    ENR -->|"yes"| INTEL["Enrich hashes, domains, IP addresses, URLs"]
    ENR -->|"no, offline run"| SKIP["Keep indicators local only"]
    INTEL --> OUT["Report: json, md, html, STIX, MISP"]
    SKIP --> OUT
    REPT --> OUT
```

Job lifecycle inside the orchestrator:

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Triaging
    Triaging --> StaticDone: triage mode
    Triaging --> LabCreating: full analyze
    Triaging --> Failed: unreadable or unsupported file
    LabCreating --> Monitoring
    LabCreating --> Failed: no backend, snapshot missing
    Monitoring --> Running
    Running --> Collecting: timer reached or sample exited
    Running --> Collecting: operator stop
    Running --> Degraded: agent channel lost
    Degraded --> Collecting: host-side data only
    Collecting --> Reverting
    Reverting --> Reporting
    Reverting --> Quarantined: revert failed, lab must not be reused
    Reporting --> Done
    StaticDone --> Reporting
    Failed --> [*]
    Quarantined --> [*]
    Done --> [*]
```

---

## 5. Components in Detail

### 5.1 CLI (`vivarium-cli`)

- Built with `clap`. Flag-only interface, listed in [Interfaces](#7-interfaces-cli-and-web).
- Exactly one action flag per invocation, enforced by a conflicting clap group, with `--sample` as the default action.
- Global modifiers: `--json`, `--quiet`, `--config`, `--workdir`.
- Long-running flags stream NDJSON events to stdout when `--json` is set.
- `--man` pages are markdown compiled into the binary, and `clap_mangen` generates `vivarium.1` at build time.
- Decides at startup whether this is a command line run or a web session, by flags first and terminal state second.

### 5.2 Orchestrator (`vivarium-core`)

- Owns lab lifecycle: create, snapshot, run, collect, revert, destroy.
- Keeps state in a local SQLite database (`rusqlite`), so jobs survive restarts.
- Runs a state machine per job: `Queued -> Preparing -> Running -> Collecting -> Reverting -> Done | Failed`.
- Enforces timeouts and always reverts, even after crashes (a watchdog cleans orphaned labs on startup).

### 5.3 Triage (`vivarium-triage`)

- **File type detection:** magic bytes first, extension second (never trust extension alone).
- **Hashes:** MD5, SHA-1, SHA-256, plus fuzzy hashes (ssdeep/TLSH equivalents) later.
- **PE:** sections, imports/exports, resources, entropy per section, packer hints, timestamp, signature info.
- **ELF:** segments, symbols, dynamic libs, stripped/packed hints.
- **APK:** manifest, permissions, components (Phase 4).
- **Scripts and Office:** detect PowerShell, VBS, JS, batch, shell, OLE/OOXML macros.
- **YARA rules** from the packs the operator installed, matched with `yara-x`. Vivarium ships no rules of its own.
- **Strings** extraction (ASCII and UTF-16), with FLOSS-style decoding as a later enhancement.


```mermaid
flowchart TD
    F["Input file"] --> M{"Magic bytes"}
    M -->|"MZ"| PE["PE path"]
    M -->|"7f 45 4c 46"| ELF["ELF path"]
    M -->|"PK zip container"| ZIP{"Container contents"}
    M -->|"d0 cf 11 e0"| OLE["Legacy Office, OLE compound file"]
    M -->|"text or script shebang"| SCR["Script path"]
    M -->|"none of the above"| EXT{"Extension and content heuristics"}
    ZIP -->|"AndroidManifest.xml"| APK["APK path, Phase 4"]
    ZIP -->|"word/, xl/, ppt/"| OOXML["OOXML path, macro extraction"]
    ZIP -->|"plain archive"| ARCH["Archive: list, optionally recurse one level"]
    PE --> PEX["Sections, imports, exports, resources<br/>per-section entropy, packer hints<br/>compile timestamp, Authenticode state"]
    PE --> PEK{"PE subsystem and flags"}
    PEK -->|"DLL"| DLL["Note exported entry points for the run phase"]
    PEK -->|"driver"| DRV["Flag kernel mode, needs a VM profile"]
    PEK -->|"console or GUI"| EXE["Standard user mode run"]
    PEK -->|"CLR header present"| NET[".NET path, note the managed entry point"]
    ELF --> ELFX["Segments, symbols, dynamic libraries<br/>stripped and packed hints, interpreter"]
    SCR --> SCRX["PowerShell, VBS, JS, batch, shell<br/>decode and deobfuscate layers where possible"]
    OLE --> OLEX["Streams and macro project"]
    OOXML --> OLEX
    EXT -->|"high entropy, no structure"| BLOB["Treat as shellcode or encrypted blob<br/>offer emulation instead of execution"]
    EXT -->|"still unknown"| UNK["Unknown: hashes and strings only<br/>operator picks the profile"]
    PEX --> COMMON
    DLL --> COMMON
    DRV --> COMMON
    EXE --> COMMON
    NET --> COMMON
    ELFX --> COMMON
    SCRX --> COMMON
    OLEX --> COMMON
    ARCH --> COMMON
    BLOB --> COMMON
    UNK --> COMMON
    APK --> COMMON
    COMMON["Always: MD5, SHA-1, SHA-256, fuzzy hash<br/>YARA-X rule scan, ASCII and UTF-16 strings"] --> OUTT["Triage record, feeds profile selection and the report"]
```

### 5.4 Backend drivers (`vivarium-backends`)

A single trait that every backend implements:

```rust
pub trait Backend {
    fn create(&self, spec: &LabSpec) -> Result<LabHandle>;
    fn snapshot(&self, lab: &LabHandle, name: &str) -> Result<()>;
    fn revert(&self, lab: &LabHandle, name: &str) -> Result<()>;
    fn start(&self, lab: &LabHandle) -> Result<()>;
    fn stop(&self, lab: &LabHandle) -> Result<()>;
    fn destroy(&self, lab: &LabHandle) -> Result<()>;
    fn channel(&self, lab: &LabHandle) -> Result<Box<dyn AgentChannel>>;
}
```

| Backend | Host | Used for | Mechanism |
|---|---|---|---|
| `gvisor` | Linux | Linux samples (fast) | OCI bundle run with `runsc` |
| `kata` | Linux | Linux samples (stronger) | Kata runtime, micro-VM per container |
| `firecracker` | Linux | Linux samples (strong, fast boot) | Firecracker REST API over a Unix socket |
| `kvm` | Linux | Windows, Android | libvirt / QEMU, qcow2 snapshots |
| `hyperv` | Windows | Windows and Linux guests | Hyper-V checkpoints via WMI/PowerShell, later the HCS API |
| `qemu-whpx` | Windows | Fallback | QEMU with the Windows Hypervisor Platform |

### 5.5 Agent channel

Samples must reach the guest without shared folders or clipboard.

- **VM guests:** `virtio-vsock` on KVM, Hyper-V sockets (`AF_HYPERV`) on Hyper-V. No guest IP networking is needed for control, so the malware network stays clean.
- **Micro-VM guests:** vsock as well.
- **gVisor guests:** a pipe or Unix socket passed through the OCI config.
- Messages are length-prefixed, authenticated with a per-lab key, and strictly schema-validated. The host treats everything coming from the guest as hostile input.


```mermaid
sequenceDiagram
    participant O as Orchestrator (host)
    participant C as Agent channel
    participant A as vivarium-agent (guest)
    participant S as Sample process
    O->>C: open channel, per-lab key
    C->>A: hello, schema version
    A-->>C: ready, OS build, agent version
    O->>A: start monitors (ETW or eBPF sessions)
    A-->>O: monitors active
    O->>A: deliver sample bytes, chunked and hashed
    A-->>O: write confirmed, hash matches
    O->>A: execute with arguments and working directory
    A->>S: create process, suspended then resumed
    loop during the run
        S-->>A: kernel events observed
        A-->>O: normalized events, length prefixed
        O->>A: keepalive and clock query
        A-->>O: guest clock, uptime, sim state
    end
    O->>A: stop, flush buffers
    A-->>O: final batch, persistence diff, dropped file list
    O->>C: close channel
    O->>O: memory dump, disk diff, snapshot revert
    Note over O,A: every guest message is size limited and schema validated<br/>the host never trusts agent data over host-side capture
```

### 5.6 Gateway and fake internet (`vivarium-net`)

Written from scratch in Rust on `tokio`. Runs on the host side of the isolated network, outside the guest, so malware cannot tamper with it.

| Service | Behavior |
|---|---|
| **DNS** | Answers every query with the gateway IP (configurable per-domain rules, NXDOMAIN rules, sinkhole lists). Logs all queries. Built on `hickory-dns`. |
| **HTTP / HTTPS** | Serves configurable responses (200 default, per-path templates, fake PE/ZIP/JS payloads). HTTPS via an on-the-fly CA (`rcgen` + `rustls`), with SNI-based certificate minting. |
| **SMTP / IMAP / POP3** | Accepts mail, records messages and attachments. |
| **FTP / TFTP** | Accepts and records uploads and downloads. |
| **IRC** | Minimal server for legacy bot traffic. |
| **Generic TCP/UDP catch-all** | Accepts connections on any port, logs payload, optionally replies with a configurable banner or echo. |
| **Protocol sniffing** | Detects HTTP, TLS, SMTP, IRC, etc. on non-standard ports and routes to the right handler. |

**Packet capture:** `AF_PACKET` on Linux and Npcap or a WinDivert-free approach on Windows, writing standard PCAPNG so Wireshark and `tshark` can read it. Capture happens on the virtual bridge/switch, not inside the guest.

**Modes:**

| Mode | Description |
|---|---|
| `isolated` (default) | No route to LAN or internet. All traffic ends at the gateway. |
| `controlled` | Allow-listed outbound only (specific domains/IPs), everything else faked. |
| `passthrough` | Real internet. Requires `--i-understand-the-risk` and is never the default. |

```mermaid
flowchart TD
    S["Sample in guest"] --> R{"Network mode"}
    R -->|"isolated, default"| I["All traffic ends at the gateway<br/>no route to LAN or internet"]
    R -->|"controlled"| CTRL{"Destination on the allow list"}
    R -->|"passthrough, needs --i-understand-the-risk"| P["Real internet, never the default"]
    CTRL -->|"yes"| OUT["Forwarded to the real host"]
    CTRL -->|"no"| I
    I --> SVC{"Protocol seen on the port"}
    SVC -->|"DNS"| D["Answer with the gateway IP, log the query"]
    SVC -->|"HTTP or HTTPS"| H["Templated response, on-the-fly CA for TLS"]
    SVC -->|"SMTP, IMAP, POP3"| M["Accept mail, store message and attachments"]
    SVC -->|"FTP or TFTP"| F["Accept and record transfers"]
    SVC -->|"IRC"| IRC["Minimal server, log the channel traffic"]
    SVC -->|"unknown"| CA["Catch-all TCP and UDP<br/>log payload, optional banner or echo"]
    D --> LOG["Gateway log plus PCAP on the bridge"]
    H --> LOG
    M --> LOG
    F --> LOG
    IRC --> LOG
    CA --> LOG
    OUT --> LOG
    P --> LOG
    LOG --> ATTR["Agent adds the process that owned the socket"]
```

**In-guest component (optional):** the agent can also report *which process* made each connection (socket-to-PID mapping). The gateway sees the traffic; the agent adds attribution. This replaces the role FakeNet-NG plays today, but split across host and guest so the sensitive part is out of malware's reach.

### 5.7 Monitors

#### Windows guest (`vivarium-agent.exe`)

| Signal | Source |
|---|---|
| Process create/exit, command line, parent | ETW (`Microsoft-Windows-Kernel-Process`) |
| Image/DLL loads | ETW (`Microsoft-Windows-Kernel-Process` image events) |
| File create/write/delete/rename | ETW (`Microsoft-Windows-Kernel-File`) |
| Registry key/value changes | ETW (`Microsoft-Windows-Kernel-Registry`) |
| Network connections with PID | ETW (`Microsoft-Windows-Kernel-Network`) |
| Injection, remote threads, handle ops | ETW threat-intelligence-style events where available, Sysmon as an optional extra |
| Persistence | Periodic diff of Run keys, services, scheduled tasks, startup folders, WMI subscriptions |
| API-level behavior | Optional user-mode hooking module (Phase 5) |

Rust access to ETW: `ferrisetw` or direct `windows` crate bindings.

#### Linux guest (`vivarium-agent`)

| Signal | Source |
|---|---|
| exec, fork, exit | eBPF tracepoints (`sched_process_exec`, etc.) via `aya` |
| File open/write/unlink/rename | eBPF on syscalls / LSM hooks |
| Network connect/accept with PID | eBPF `tcp_connect` / `inet_sock_set_state` |
| Syscall trace | eBPF raw tracepoints, or gVisor's built-in trace sessions |
| Persistence | Diff of cron, systemd units, `rc.local`, shell profiles, `LD_PRELOAD`, SSH keys |

For gVisor guests (where eBPF inside the sandbox is not available), the backend consumes gVisor's runtime trace stream instead and feeds the same event schema.

#### Host-side (outside the guest)

- PCAP on the virtual bridge (cannot be disabled by malware).
- VM disk and memory snapshots: before/after disk diffs, memory dump at end of run.
- Optional virtual machine introspection (LibVMI/DRAKVUF-style) is a long-term research item.

### 5.8 User simulator (`vivarium-sim`)

Many samples stay dormant with no user activity. A small cross-platform component in the agent:

- Moves the mouse, clicks, scrolls, types.
- Opens and closes windows, a browser, a document.
- Keeps uptime and "recent files" plausible.
- Scripted profiles: `idle`, `office-worker`, `developer`, `random`.

### 5.9 Reverse-engineering toolbox

Profiles can install CLI RE tools into the guest image. Vivarium does not reimplement them; it installs, versions, and wires them up.

| Category | Examples (Linux guests) | Examples (Windows guests) |
|---|---|---|
| Disassembly | radare2, Rizin, objdump | Rizin, Capstone-based tools |
| Decompile | Ghidra headless, RetDec | Ghidra headless |
| Static | `file`, `strings`, `readelf`, `binwalk`, `capa`, `floss` | `capa`, `floss`, `pe-sieve` CLI |
| Debug | `gdb`, `strace`, `ltrace` | `cdb` (CLI debugger) |
| Network | `tshark`, `tcpdump`, `mitmproxy` (CLI) | `tshark`, `netcat` builds |
| Android | `apktool`, `jadx` CLI, `frida-tools`, `adb` | same |

### 5.10 Web server (`vivarium-web`)

- `axum` on the same `tokio` runtime as everything else, bound to loopback by default.
- Interface assets are embedded in the binary with `rust-embed`, so a release is still one file.
- Exposes the local JSON API and one Server-Sent Events stream per run. Details in [Interfaces](#7-interfaces-cli-and-web).
- Holds no analysis logic of its own. Every endpoint is a thin wrapper over an orchestrator call, the same call a flag makes.
- Assets are authored as separate `.html`, `.css` and `.js` files with no inline styles or scripts, and every panel shows a skeleton placeholder until its data arrives.
- Every colour in the interface comes from the custom properties in `assets/css/root.css`. No other stylesheet declares a literal colour, so a theme change is one file. That file also carries the light theme, the typography scale, spacing, radii and motion tokens.

---

## 6. Normalized Event Schema

Every monitor, on every OS, emits events in one format. Version 1 draft:

```json
{
  "schema": "vivarium.event/1",
  "ts": "2026-01-15T10:21:33.481920Z",
  "lab": "lab-7f3a",
  "sample": "sha256:9b1f...",
  "source": "agent|gateway|host",
  "os": "windows|linux|android",
  "category": "process|file|registry|network|persistence|memory|ui|system",
  "action": "create",
  "actor": { "pid": 4120, "ppid": 3880, "image": "C:\\Users\\a\\sample.exe", "cmdline": "sample.exe" },
  "target": { "type": "file", "path": "C:\\Users\\a\\AppData\\Roaming\\x.dll" },
  "data": { "bytes": 20480, "sha256": "ab12..." },
  "tags": ["dropped-file"],
  "attack": ["T1547.001"]
}
```

Network example:

```json
{
  "schema": "vivarium.event/1",
  "ts": "2026-01-15T10:21:35.002113Z",
  "category": "network",
  "action": "http_request",
  "actor": { "pid": 4120, "image": "sample.exe" },
  "target": { "type": "url", "value": "http://evil.example/gate.php" },
  "data": { "method": "POST", "host": "evil.example", "bytes_out": 612, "user_agent": "Mozilla/4.0" },
  "tags": ["c2-candidate"]
}
```

**Rules:**

- Timestamps are UTC, microsecond precision, from the host clock.
- Paths are kept in their native form, with a normalized `path_norm` field for matching.
- Unknown fields are allowed (forward-compatible). Missing required fields are rejected.
- Events are append-only NDJSON on disk, one file per lab.
- Optional `attack` field maps behaviors to MITRE ATT&CK technique IDs.

**Field reference:**

| Field | Type | Required | Notes |
|---|---|---|---|
| `schema` | string | yes | Schema name and major version, `vivarium.event/1` |
| `ts` | string | yes | Coordinated Universal Time (UTC), microsecond precision, taken from the host clock |
| `lab` | string | yes | Lab identifier, so events from parallel runs never mix |
| `sample` | string | yes | `sha256:` of the delivered sample |
| `source` | enum | yes | `agent`, `gateway` or `host`, which decides how much the event is trusted |
| `os` | enum | yes | `windows`, `linux` or `android` |
| `category` | enum | yes | `process`, `file`, `registry`, `network`, `persistence`, `memory`, `ui`, `system` |
| `action` | string | yes | Verb within the category, for example `create`, `write`, `http_request`, `remote_thread` |
| `actor` | object | yes | Who acted: `pid`, `ppid`, `image`, `cmdline`, `user`, `integrity` where known |
| `target` | object | no | What was acted on: `type` plus `path`, `key`, `value`, `url`, `addr` or `port` |
| `data` | object | no | Category-specific detail, for example byte counts, hashes, protocol fields |
| `path_norm` | string | no | Normalized path for matching, with environment variables and short names resolved |
| `tags` | array | no | Analyst-facing labels such as `dropped-file`, `c2-candidate`, `evasion-check` |
| `attack` | array | no | MITRE ATT&CK technique identifiers, for example `T1547.001` |
| `seq` | integer | no | Per-source monotonic counter, used to detect dropped events |

Registry example, which shows a persistence write on Windows:

```json
{
  "schema": "vivarium.event/1",
  "ts": "2026-01-15T10:21:36.114509Z",
  "category": "registry",
  "action": "set_value",
  "source": "agent",
  "actor": { "pid": 4120, "image": "C:\\Users\\a\\sample.exe" },
  "target": {
    "type": "registry_value",
    "key": "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
    "value": "Updater"
  },
  "data": { "value_type": "REG_SZ", "value_data": "C:\\Users\\a\\AppData\\Roaming\\x.dll" },
  "tags": ["persistence", "run-key"],
  "attack": ["T1547.001"]
}
```

Memory example, which shows process injection detected from the host side:

```json
{
  "schema": "vivarium.event/1",
  "ts": "2026-01-15T10:21:37.880021Z",
  "category": "memory",
  "action": "remote_thread",
  "source": "agent",
  "actor": { "pid": 4120, "image": "sample.exe" },
  "target": { "type": "process", "pid": 2284, "image": "C:\\Windows\\explorer.exe" },
  "data": { "region_protect": "PAGE_EXECUTE_READWRITE", "region_bytes": 73728, "yara_hits": ["shellcode_generic"] },
  "tags": ["injection"],
  "attack": ["T1055.002"]
}
```

How the pieces relate:

```mermaid
erDiagram
    SAMPLE ||--o{ JOB : "analyzed by"
    PROFILE ||--o{ JOB : "selected for"
    LAB ||--o{ JOB : "hosts"
    JOB ||--o{ EVENT : "produces"
    JOB ||--o{ ARTIFACT : "collects"
    JOB ||--|| REPORT : "renders"
    EVENT ||--o{ INDICATOR : "yields"
    INDICATOR ||--o{ INTEL_RESULT : "enriched by"
    EVENT }o--|| SOURCE : "emitted by"
    EVENT }o--o{ ATTACK_TECHNIQUE : "mapped to"
    ARTIFACT }o--|| ARTIFACT_KIND : "is"
```

| Entity | Stored as | Lifetime |
|---|---|---|
| `SAMPLE` | Content-addressed blob plus triage record | Kept until the operator deletes it |
| `JOB` | Row in the local SQLite state database | Kept with the report |
| `LAB` | Backend handle plus snapshot name | Destroyed after every run |
| `EVENT` | Append-only NDJSON, one file per lab | Kept with the report |
| `ARTIFACT` | Dropped files, memory dump, PCAPNG, disk diff | Kept with the report, never opened on the host |
| `INDICATOR` | Extracted from events, defanged in output | Kept with the report |
| `INTEL_RESULT` | Cached response with source name and timestamp | Expires on `cache_ttl_hours` |

---

## 7. Interfaces: CLI and Web

One compiled binary, two front ends. A single static executable per platform, `vivarium.exe` on Windows and a static `vivarium` ELF on Linux, with the web assets embedded inside it. Nothing to install, no runtime, no second package.

```text
vivarium --sample=<path> [modifiers]
vivarium <action flag> [modifiers]
vivarium --web [modifiers]
```

Exactly one action flag per invocation. `--sample` is the default action, so the common case needs nothing else.

### Launch modes

The same binary is both interfaces. What it does depends on how it was started, not on which file was installed.

| How it is started | What happens |
|---|---|
| Double click the `.exe` or the `.elf`, or launch it from a file manager or a desktop entry | Starts the local web interface, opens the default browser at it, keeps running until the window says stop or the process is killed |
| `vivarium --sample=./x.exe` | Command line run, prints to the terminal, exits with a status code |
| `vivarium` in a terminal with no flags | Prints short help, with one line saying `--web` starts the interface |
| `vivarium --web` | Starts the web interface from a terminal, on purpose |
| `vivarium --web --no-browser --port=8777` | Starts the server only, for a remote desktop session or a second machine on the same host |

Detection rule, so a double click and a shell invocation never get confused:

```mermaid
flowchart TD
    ST["Process starts"] --> A{"Any flags given"}
    A -->|"yes"| F{"--web present"}
    F -->|"yes"| W["Web mode"]
    F -->|"no"| CLI["Command line mode, run the action flag"]
    A -->|"no flags"| T{"Attached to a real terminal"}
    T -->|"no console on Windows,<br/>no controlling terminal on Linux"| W
    T -->|"yes, started from a shell"| H["Print short help and the --web hint, exit 0"]
    W --> B{"--no-browser given"}
    B -->|"no"| OPEN["Bind 127.0.0.1, mint a session token,<br/>open the browser at the tokenized URL"]
    B -->|"yes"| PRINT["Bind, print the tokenized URL, wait"]
    OPEN --> SRV["Serve the interface and the local API"]
    PRINT --> SRV
    SRV --> SAME["Both front ends call the same orchestrator<br/>no logic lives in either one"]
    CLI --> SAME
```

On Windows the check is whether the process owns its console, which a double click does not. On Linux it is whether standard input is a terminal. Either check can be overridden with `--web` or with any action flag, so scripts and scheduled jobs are never surprised.


### Flag reference

### Analysis

| Flag | Short | Value | Meaning |
|---|---|---|---|
| `--sample` | `-s` | path | The file to analyze. Detects the type, picks the profile, builds the guest, runs, monitors, reports, cleans up |
| `--profile` | `-p` | name | Force a profile instead of auto-selection |
| `--triage` | | | Static analysis only, never executes the sample |
| `--shell` | | | Open a shell in the guest instead of only watching. With `--lab`, enter an existing lab |
| `--timeout` | `-t` | seconds | Run window, default 300, capped by `max_run_seconds` |
| `--sample-args` | | string | Arguments handed to the sample inside the guest |
| `--entry` | | name | Export or entry point to call, for a DLL or a managed assembly |
| `--yara` | | path | Extra rule directory used in triage and on memory |
| `--keep` | | | Do not revert the guest when the run ends |
| `--lab` | `-l` | id | Target an existing lab instead of creating one |

### Output

| Flag | Short | Value | Meaning |
|---|---|---|---|
| `--report` | `-r` | `md`, `json`, `html` | Report formats, comma separated |
| `--out` | `-o` | path | Directory for reports and artifacts |
| `--watch` | `-w` | | Stream events live during the run |
| `--iocs` | | `txt`, `csv`, `stix`, `misp` | Export indicators for the current run or for `--job` |
| `--timeline` | | | Print the merged cross-source timeline |
| `--pcap` | | path | Export the capture of the run or of `--lab` as PCAPNG |
| `--json` | | | Machine readable output on stdout, NDJSON for streams |
| `--quiet` | `-q` | | Errors only |
| `--defang` / `--no-defang` | | | Defang indicators in output, on by default |

### Network

| Flag | Short | Value | Meaning |
|---|---|---|---|
| `--net` | `-n` | `isolated`, `controlled`, `passthrough` | Network mode, default `isolated` |
| `--allow` | | list | Destinations permitted in `controlled` mode, domains or addresses |
| `--net-rules` | | path | DNS and HTTP response rule file for the gateway |
| `--tls-intercept` / `--no-tls-intercept` | | | Mint certificates on the fly for HTTPS, profile default otherwise |
| `--i-understand-the-risk` | | | Required with `--net=passthrough`, which is never the default |

### Threat intelligence

| Flag | Short | Value | Meaning |
|---|---|---|---|
| `--intel` / `--no-intel` | | | Enrich indicators for this run, or skip it |
| `--offline` | | | No outbound calls at all, mirrored feeds and cache only |
| `--upload` | | | Permit sending the sample itself to a service. Off by default |
| `--lookup` | | indicator | One off query for a hash, domain, address or URL |
| `--intel-sync` | | | Refresh the local mirrors of the free feeds |

### Detection rules

Vivarium ships no detection rules. Rule packs are fetched from their upstream projects when the operator asks for them, and they live in the work directory, never in this repository.

| Flag | Value | Meaning |
|---|---|---|
| `--rules-sources` | | The catalogue: every pack that can be installed, with its home and licence note |
| `--rules-install` | source | Download and install a pack, for example `sigmahq` or `yarahub` |
| `--rules-update` | | Re-download every installed pack |
| `--rules-list` | | Installed packs, their file counts and install dates |
| `--rules-remove` | source | Delete an installed pack |

| Pack | Kind | Upstream |
|---|---|---|
| `sigmahq` | Sigma | The SigmaHQ core rule set |
| `sigmahq-emerging` | Sigma | The SigmaHQ emerging threats tree |
| `yarahub` | YARA | YARAhub public TLP:WHITE rules from abuse.ch |

Matching uses the official Rust engines: `yara-x` from VirusTotal for YARA, and `sigma-rust` for parsing and evaluating Sigma rules against the normalized event stream. Nothing is reimplemented, and no rule text is vendored, so a pack update is a download rather than a release.

Licences stay with the rule authors. `--rules-sources` prints the licence note for each pack before anything is downloaded, and abuse.ch asks that the YARAhub archive is not fetched more than once every five minutes.

### Labs, images and profiles

Profiles are not shipped either. `--new-profile=<name>` writes a starter profile from a built-in template into the work directory, which the operator then edits.

| Flag | Value | Meaning |
|---|---|---|
| `--up` | profile | Create a lab and leave it running |
| `--down` | lab id or `all` | Stop and destroy a lab |
| `--list-labs` | | Labs and their state |
| `--snapshot` | name | Save a snapshot of `--lab` |
| `--revert` | name | Restore a snapshot of `--lab` |
| `--build-image` | profile | Build the base guest image and save its clean snapshot |
| `--install-tools` | | Install the profile's tools into `--lab` |
| `--list-profiles` | | Available profiles |
| `--show-profile` | name | Print one profile as it is parsed |
| `--new-profile` | name | Write a starter profile from a template: `win10-re`, `win10-office`, `linux-elf`, `linux-script`, `android` |

### Web interface

| Flag | Short | Value | Meaning |
|---|---|---|---|
| `--web` | | | Start the web interface, whatever the terminal state is |
| `--port` | | number | Port to listen on, default an open port above 8700 |
| `--bind` | | address | Listen address, default `127.0.0.1` |
| `--no-browser` | | | Do not open a browser, print the URL instead |
| `--token` | | string | Use a fixed session token instead of a freshly minted one |
| `--read-only` | | | Serve past runs and reports, refuse to start new ones |
| `--expose` | | | Required to bind anything other than a loopback address |

### Help and manual

| Flag | Short | Value | Meaning |
|---|---|---|---|
| `--help` | `-h` | | Short usage, common flags only, fits one screen |
| `--help-all` | | | Every flag with its default, grouped as above |
| `--man` | | | Full manual, paged |
| `--man` | | topic | One topic page, for example `--man=network` |
| `--man=list` | | | The topic catalog |
| `--examples` | | | Copy and paste recipes for the common jobs |
| `--explain` | | code | What an exit code or error identifier means, for example `--explain=6` |
| `--completions` | | `bash`, `zsh`, `fish`, `powershell` | Print a shell completion script |

### System

| Flag | Short | Value | Meaning |
|---|---|---|---|
| `--doctor` | | | Check virtualization, runtimes, permissions and isolation |
| `--config` | `-c` | path | Configuration file to use |
| `--workdir` | | path | State and artifact directory |
| `--version` | `-V` | | Version, commit and toolchain |

### Manual topics

`--man=list` prints this catalog. Pages are markdown compiled into the binary, so they work with no network and no extra files on disk. The same sources generate a `vivarium.1` roff page at build time with `clap_mangen`, so packaged installs also answer `man vivarium`.

| Topic | Covers |
|---|---|
| `quickstart` | First run, from `--doctor` to a finished report |
| `samples` | File types that are detected, and how `--triage` differs from a full run |
| `profiles` | Profile fields, templates, auto-selection rules, writing your own |
| `rules` | Installing rule packs from SigmaHQ and YARAhub, where they are stored, how matching works |
| `images` | Building a base image, snapshots, aging an image so it looks used |
| `backends` | gVisor, Kata, Firecracker, KVM, Hyper-V, and when each is picked |
| `network` | The three modes, the fake services, allow lists, packet capture |
| `events` | Event schema, categories, fields, reading the NDJSON stream |
| `reports` | Formats, output locations, indicator export to STIX and MISP |
| `intel` | Sources, keys, caching, offline mirrors, what `--upload` really sends |
| `evasion` | What the tool does about sandbox checks, and what it cannot fix |
| `safety` | Trust zones, the rules that follow from them, operator guidance |
| `exitcodes` | Every exit code with its usual cause |
| `troubleshooting` | Guest will not boot, agent never connects, isolation self-test fails |

### Examples

The whole tool in one line. Detect the type, pick the guest, run, report:

```bash
vivarium --sample=./invoice.exe
```

Same run with the knobs set explicitly:

```bash
vivarium --sample=./invoice.exe --profile=win10-re --timeout=300 --report=md,json --out=./cases/0142
```

Install rule packs once, then use them on every run:

```bash
vivarium --rules-sources
vivarium --rules-install=sigmahq
vivarium --rules-install=yarahub
vivarium --rules-list
```

Static only, with a rule directory of your own on top of the installed packs:

```bash
vivarium --sample=./suspicious.elf --triage --yara=~/my-rules/
```

Run a library by export, and look around inside while it runs:

```bash
vivarium --sample=./sample.dll --entry=ServiceMain --sample-args="-k test" --shell
```

Watch the live event stream and filter it:

```bash
vivarium --sample=./x.elf --watch --json | jq 'select(.category=="network")'
```

Sensitive sample, nothing leaves the machine:

```bash
vivarium --sample=./client-case.exe --offline --no-intel --net=isolated
```

Keep a lab between runs, then clean up:

```bash
vivarium --up=win10-re
vivarium --sample=./a.exe --lab=lab-7f3a --keep
vivarium --shell --lab=lab-7f3a
vivarium --pcap=./a.pcapng --lab=lab-7f3a
vivarium --down=lab-7f3a
```

One time setup:

```bash
vivarium --doctor
vivarium --new-profile=win10-re
vivarium --build-image=win10-re
vivarium --rules-install=sigmahq
```

Reading the manual:

```bash
vivarium --help
vivarium --man=list
vivarium --man=quickstart
vivarium --explain=6
```

### Exit codes

| Code | Meaning |
|---|---|
| `0` | Success |
| `1` | Generic error |
| `2` | Usage error, including two action flags in one invocation |
| `3` | Host prerequisites missing, see `--doctor` |
| `4` | Lab failure, such as create, boot or revert |
| `5` | Sample timeout reached with the run incomplete |
| `6` | Isolation check failed, the guest could reach the LAN or the internet |
| `7` | Web interface could not bind the requested address or port |

### Web interface in detail

The web interface is a thin client. Every button maps to the same orchestrator call a flag maps to, so the two interfaces can never drift apart in behavior.

```mermaid
flowchart TB
    subgraph BR["Browser on this machine"]
        UI["Single page interface<br/>separate .html, .css and .js files<br/>skeleton placeholders until data arrives"]
    end
    subgraph BIN["The vivarium binary"]
        SRV["Local HTTP server, axum on tokio<br/>assets embedded in the binary"]
        API["Local API, JSON over HTTP<br/>plus one event stream per run"]
        AUTH["Session token check and origin check"]
        ORC["Orchestrator, the same one the flags drive"]
    end
    LAB["Guest, created exactly as a command line run would create it"]
    UI -->|"HTTP requests"| AUTH
    AUTH -->|"valid token"| API
    AUTH -->|"missing or wrong token"| DENY["401, nothing else served"]
    API --> ORC
    ORC --> LAB
    LAB -->|"normalized events"| ORC
    ORC -->|"Server-Sent Events, one stream per run"| UI
    ORC --> STORE["State database, event store, artifacts"]
    STORE --> API
```

**What the interface offers**

| Screen | What it does | Flag equivalent |
|---|---|---|
| Submit | Drag a file in, pick a profile or leave it automatic, set the timeout, network mode and report formats, then start | `--sample`, `--profile`, `--timeout`, `--net`, `--report` |
| Run | Live process tree, event table with filters, network panel, screenshots of the guest desktop, a stop button | `--watch` |
| Terminal | A shell into the running guest, over the agent channel, in the browser | `--shell --lab=` |
| Labs | Running labs, their state, snapshot, revert, destroy | `--list-labs`, `--snapshot`, `--revert`, `--down` |
| Runs | Past runs, their verdicts, filtering by tag, family or technique | `--report`, `--timeline` |
| Report | The rendered report, indicator list, ATT&CK technique map, downloads for PCAPNG, artifacts and exports | `--report`, `--iocs`, `--pcap` |
| Profiles | Browse, show and create profiles from templates, build a base image, watch build progress | `--list-profiles`, `--show-profile`, `--new-profile`, `--build-image` |
| Rules | Installed rule packs with their file counts, the catalogue with an install button per pack, remove and update | `--rules-list`, `--rules-sources`, `--rules-install`, `--rules-remove` |
| Settings | Intel keys, default network mode, run limits, safety switches | the configuration file |
| Health | What `--doctor` checks, continuously, with a red banner when isolation cannot be guaranteed | `--doctor` |

**Local API shape**

| Method and path | Purpose |
|---|---|
| `POST /api/samples` | Upload a sample, returns its content address. Stored as an opaque blob, never opened on the host |
| `POST /api/runs` | Start a run from a sample and a set of options, returns a run identifier |
| `GET /api/runs` | List runs with their state and verdict |
| `GET /api/runs/{id}` | One run with its triage record, counts and verdict |
| `GET /api/runs/{id}/events` | Server-Sent Events while the run is live, paged JSON once it is finished |
| `POST /api/runs/{id}/stop` | End the run early, collect and revert |
| `GET /api/runs/{id}/artifacts/{name}` | Download PCAPNG, memory dump, dropped files. Dropped files always leave inside a password protected archive |
| `GET /api/labs`, `POST /api/labs`, `DELETE /api/labs/{id}` | Lab lifecycle |
| `POST /api/labs/{id}/shell` | Open the guest shell stream for the terminal screen |
| `GET /api/profiles`, `POST /api/profiles` | Read and write profiles |
| `POST /api/images/{profile}/build` | Build a base image, progress over an event stream |
| `GET /api/rules`, `GET /api/rules/sources` | Installed packs and the catalogue |
| `POST /api/rules/{id}/install`, `DELETE /api/rules/{id}` | Install or remove a rule pack |
| `GET /api/health` | The `--doctor` result as JSON, polled by the health banner |

**Rules the web interface follows**

- Loopback only by default. Binding anything else needs `--expose`, and the interface prints a warning banner for as long as it is bound that way.
- A session token is minted per start, passed once in the opened URL, then held in a cookie that is `HttpOnly`, `SameSite=Strict` and never written to logs.
- Every state changing request checks the token and the `Origin` header, so a page in another tab cannot drive the tool.
- The interface is served from the binary itself. No content delivery network, no outbound asset fetch, no analytics, so it works on an air-gapped analysis machine.
- No sample bytes are ever rendered as HTML. Strings and payload previews are escaped text, with a hex view for anything binary.
- Uploaded samples go straight into the blob store. The host never executes them, and the browser never receives them back except inside a password protected archive.
- `--read-only` makes the whole interface a viewer, which is the right mode when showing a case to someone else.
- One theme file. `assets/css/root.css` holds every colour, font, size, spacing, radius and duration as a custom property, in a dark default and a light variant. Every other stylesheet uses `var(...)` only, and a literal colour anywhere else fails review.
- Closing the browser does not stop a run. Stopping the process does, and it reverts the lab on the way out.


---

## 8. Profiles

Profiles are YAML files that describe a lab: base image, resources, network mode, tools, monitors, and the simulator.

The `win10-re` template, a Windows lab with reverse-engineering tooling installed. Write it with `--new-profile=win10-re`, then edit it:

```yaml
name: win10-re
description: Windows 10 analysis lab with RE tooling
os: windows
backend: auto
resources:
  cpus: 4
  memory_mb: 6144
  disk_gb: 60
network:
  mode: isolated
  services: [dns, http, https, smtp, ftp, catchall]
  tls_intercept: true
monitors:
  network: true
  process: true
  file: true
  registry: true
  persistence_diff: true
  memory_dump_on_exit: true
simulator:
  profile: office-worker
  duration_s: 120
tools:
  - capa
  - floss
  - pe-sieve
  - tshark
  - cdb
timeouts:
  run_s: 300
  boot_s: 90
snapshot: clean-baseline
```

The `linux-elf` template, a short Linux profile that leans on defaults:

```yaml
name: linux-elf
os: linux
backend: gvisor
resources: { cpus: 2, memory_mb: 2048 }
network: { mode: isolated, services: [dns, http, https, catchall] }
monitors: { network: true, process: true, file: true, syscalls: true }
tools: [radare2, strace, ltrace, tshark, capa]
```

**Auto-selection rules, used when `--profile` is not given:**

| Detected | Profile |
|---|---|
| PE (exe, dll, sys) | `win10-re` |
| PowerShell / VBS / JS / BAT / LNK / Office | `win10-office` |
| ELF | `linux-elf` |
| Shell / Python / Perl script | `linux-script` |
| APK / DEX | `android` (Phase 4) |
| Unknown | `--triage` only, ask the operator for a profile |

---

## 9. Configuration

Location: `~/.config/vivarium/config.toml` (Linux), `%APPDATA%\vivarium\config.toml` (Windows).

```toml
[general]
workdir = "~/.local/share/vivarium"
log_level = "info"

[network]
default_mode = "isolated"
subnet = "10.66.0.0/24"
capture = true

[intel]
enabled = true
cache_ttl_hours = 24
virustotal_key = ""
otx_key = ""
abusech_auth_key = ""
hybrid_analysis_key = ""

[web]
enabled = true
bind = "127.0.0.1"
port = 0
open_browser = true
read_only = false

[safety]
allow_passthrough = false
max_run_seconds = 900
auto_revert = true
allow_expose_web = false
```

---

## 10. Threat Intelligence

All sources are optional and used only when the user configures them. Lookups never upload the sample itself unless the user passes `--upload`.

| Source | What it gives | Cost / limits |
|---|---|---|
| **abuse.ch MalwareBazaar** | Hash lookups, sample metadata, tags | Free, needs a free auth key |
| **abuse.ch ThreatFox** | IOCs (IPs, domains, URLs, hashes) tied to malware families | Free |
| **abuse.ch URLhaus** | Malicious URLs and payload hosts | Free |
| **AlienVault OTX** | Pulses, IOC reputation | Free with account |
| **VirusTotal** | Multi-engine detections, relations | Free tier is rate-limited, non-commercial |
| **Hybrid Analysis** | Public sandbox reports | Free with vetted account |
| **MISP** (self-hosted) | Your own intel and sharing | Self-hosted |

Design notes:

- Responses are cached locally (SQLite) to stay within rate limits.
- Each source is an adapter implementing one `IntelSource` trait, so new sources are easy to add.
- Intel output is attached to IOCs in the report with source name and timestamp.
- `--intel-sync` can mirror free feeds (such as abuse.ch exports) for offline lookup.

Lookup path, which stays inside the local cache whenever it can:

```mermaid
flowchart TD
    I["Indicator from an event<br/>hash, domain, IP address, URL"] --> N{"Intel enabled in config"}
    N -->|"no"| LOCAL["Keep the indicator local, mark it unenriched"]
    N -->|"yes"| CACHE{"Fresh entry in the local cache"}
    CACHE -->|"yes, within cache_ttl_hours"| HIT["Use the cached verdict"]
    CACHE -->|"no"| FEED{"Offline mirror from --intel-sync covers it"}
    FEED -->|"yes"| MIRROR["Answer from the mirrored feed"]
    FEED -->|"no"| KEY{"Source key configured"}
    KEY -->|"no key"| SKIP["Skip that source, record why"]
    KEY -->|"key present"| RL{"Rate limit budget left"}
    RL -->|"no"| QUEUE["Queue for the next window, report as pending"]
    RL -->|"yes"| TYPE{"Indicator type"}
    TYPE -->|"hash"| H["MalwareBazaar, VirusTotal, Hybrid Analysis"]
    TYPE -->|"domain or URL"| D["URLhaus, ThreatFox, OTX, VirusTotal"]
    TYPE -->|"IP address"| P["ThreatFox, OTX, VirusTotal"]
    H --> STORE
    D --> STORE
    P --> STORE
    STORE["Store in cache with source name and timestamp"] --> OUT["Attach to the indicator in the report"]
    HIT --> OUT
    MIRROR --> OUT
    SKIP --> OUT
    QUEUE --> OUT
    LOCAL --> OUT
```

The sample itself is never uploaded unless the operator passes `--upload`. Hash-only lookups still leak the fact that someone has the sample, so `--offline` disables every outbound intel call for sensitive work.

---

## 11. Evasion Handling

Real samples often check whether they are being analyzed. Planned countermeasures, in order of effort:

| Technique malware uses | Countermeasure |
|---|---|
| Checks for VM vendor strings, MAC prefixes, drivers | Randomize hardware IDs, MACs, SMBIOS; hide hypervisor bit where possible |
| Checks uptime, recent files, installed programs | "Aged" base images with realistic documents, history, and software |
| Waits for mouse or keyboard input | User simulator |
| Long sleeps | Time acceleration: patch sleep calls in the agent, or advance the guest clock |
| Checks for analysis tools and processes | Keep the in-guest agent minimal and renamed; do monitoring from the host where possible |
| Checks for internet connectivity | Fake internet that answers convincingly, including connectivity-check domains |
| Checks screen resolution, CPU count, RAM | Realistic resource profiles |
| Detects debuggers | Prefer passive monitoring (ETW, eBPF) over attached debuggers |

Evasion handling is never "done." Reports include an `evasion_suspected` section when behavior suggests the sample detected the sandbox (early exit, only sleeps, queries VM artifacts).

How a suspected detection is handled during a run:

```mermaid
flowchart TD
    R["Run in progress"] --> OBS{"What the monitors see"}
    OBS -->|"queries VM artifacts: registry keys, drivers, MAC prefix, SMBIOS"| SIG1["Record an evasion-check event"]
    OBS -->|"sleeps far beyond the timeout"| SIG2["Stalling suspected"]
    OBS -->|"enumerates analysis tools or window titles"| SIG3["Tool detection suspected"]
    OBS -->|"exits in the first seconds with no activity"| SIG4["Early exit"]
    OBS -->|"checks connectivity domains then stops"| SIG5["Network check failed in the sample's view"]
    OBS -->|"normal activity"| OK["No action, keep collecting"]
    SIG1 --> SCORE
    SIG2 --> ACC{"Time acceleration allowed"}
    SIG3 --> SCORE
    SIG4 --> SCORE
    SIG5 --> FAKE["Tune gateway rules: connectivity-check hosts, realistic latency and payloads"]
    ACC -->|"yes"| PATCH["Patch sleep calls or advance the guest clock, keep running"]
    ACC -->|"no"| EXT["Extend the timeout once, within max_run_seconds"]
    PATCH --> SCORE
    EXT --> SCORE
    FAKE --> SCORE
    SCORE["Evasion score and the evidence behind it"] --> DEC{"Rerun allowed and budget left"}
    DEC -->|"yes"| HARD["Rerun with a hardened profile:<br/>randomized hardware identifiers, aged image,<br/>busier user simulator, minimal in-guest agent"]
    DEC -->|"no"| REP["Report an evasion_suspected section<br/>with every check the sample made"]
    HARD --> CMP{"Behavior changed on the rerun"}
    CMP -->|"yes"| REP2["Report both runs side by side"]
    CMP -->|"no"| REP
    OK --> REPOK["Normal report"]
```

A sample that only checks for a sandbox is still useful output: the list of checks it ran is a fingerprint of its family and packer.

---

## 12. Security Model and Safe Operation

### Threat model

Assume the sample is hostile and may try to:

1. Escape the guest and reach the host.
2. Reach your LAN or the internet.
3. Attack the agent channel or gateway services.
4. Tamper with monitors or logs.
5. Destroy or poison its own report.


Trust boundaries, from least trusted to most:

```mermaid
flowchart TB
    subgraph Z1["Zone 1: the sample, fully hostile"]
        SAMP["Sample process tree"]
        GUESTOS["Guest operating system"]
        AG["vivarium-agent, assumed compromisable"]
    end
    subgraph Z2["Zone 2: the isolated network, hostile traffic only"]
        BR["Virtual bridge or switch"]
        GWSVC["Fake services"]
    end
    subgraph Z3["Zone 3: host services, trusted but exposed"]
        VAL["Message validator: size limits, schema checks"]
        CAPT["Packet capture and snapshot diff"]
        HELP["Privileged helper: bridges, hypervisor calls"]
    end
    subgraph Z4["Zone 4: operator data, never reachable from Zone 1"]
        STATE["State database and event store"]
        BLOBS["Artifact blobs, opaque, never executed"]
        REPORTS["Reports and exports"]
    end
    SAMP --> GUESTOS --> AG
    SAMP --> BR --> GWSVC
    AG -->|"length-prefixed, authenticated, validated"| VAL
    GWSVC --> CAPT
    BR --> CAPT
    VAL --> STATE
    CAPT --> STATE
    STATE --> REPORTS
    CAPT --> BLOBS
    HELP --> BR
    HELP --> GUESTOS
    VAL -. "rejects malformed or oversized messages" .-> AG
    CAPT -. "authoritative when agent data disagrees" .-> VAL
```

Rules that follow from the zones:

| Boundary | What crosses it | What never crosses it |
|---|---|---|
| Zone 1 to Zone 3 | Schema-validated event messages, dropped file bytes as opaque blobs | Shared folders, clipboard, drag and drop, host paths, host credentials |
| Zone 2 to Zone 3 | Captured packets, fake service logs | Routed traffic to the local area network (LAN) or the internet in `isolated` mode |
| Zone 3 to Zone 4 | Normalized events, artifacts, reports | Anything executed from guest-supplied bytes |
| Zone 4 to the browser | Rendered reports, escaped text, artifacts inside a password protected archive | Raw sample bytes as a page, unescaped guest strings, tokens in logs or URLs after the first load |
| Zone 4 to Zone 1 | Sample bytes and run arguments, through the agent channel only | Operator files, keys, or previous reports |

### Design rules

- **Isolation by default.** Network mode is `isolated` unless explicitly changed. `passthrough` requires an explicit flag and prints a warning.
- **No shared folders, no clipboard sync, no drag-and-drop** between host and guest. Samples go in through the authenticated agent channel only.
- **Guest-to-host data is untrusted.** Every message from the agent is schema-validated, size-limited, and parsed by memory-safe Rust code. Dropped files are stored as opaque blobs, never opened or executed on the host.
- **Always revert.** Labs return to a clean snapshot after every run. Disposable by default.
- **Host-side monitoring is authoritative.** PCAP and snapshot diffs are collected outside the guest. Agent data is useful but treated as potentially falsified.
- **Least privilege on the host.** The CLI runs unprivileged where possible. Privileged operations (network bridges, hypervisor access) go through a narrow, audited helper.
- **Isolation self-test.** `--doctor` and every lab creation verify the guest cannot reach the host LAN or internet in `isolated` mode (exit code `6` on failure).
- **Defanged output.** Reports defang IOCs (`hxxp://`, `[.]`) by default.
- **The web interface is local.** It binds loopback, mints a session token per start, checks that token and the request origin on every state change, and refuses any other bind address without `--expose`. `allow_expose_web = false` in the configuration file forbids it outright.
- **Guest data is never markup.** Strings, paths and payload previews are escaped text in the interface, with a hex view for binary, so a sample cannot script the analyst's browser.
- **Update discipline.** Keep the hypervisor, runtimes, and host OS patched. Hypervisor escapes exist.

### Operator guidance

- Use a dedicated analysis machine or a dedicated VLAN if you can.
- Do not run Vivarium on a machine holding sensitive data or credentials.
- Do not analyze samples with the host's own AV exclusions covering your personal folders.
- Keep samples in an archive with a password (such as `infected`) when moving them around.
- If you're unsure, run `--triage` first.

---

## 13. Repository Layout

```mermaid
flowchart LR
    ROOT["vivarium/"] --> META["Cargo.toml workspace<br/>rust-toolchain.toml, rustfmt.toml, deny.toml<br/>README.md, .gitignore"]
    ROOT --> CRATES["crates/"]
    ROOT --> WEBA["web/<br/>index.html, assets/css, assets/js, assets/img"]
    ROOT --> DATA["images/<br/>base image build scripts"]
    ROOT --> BRAND["assets/<br/>img, gif, svg"]
    ROOT --> TESTS["tests/fixtures/<br/>benign test samples only"]

    CRATES --> C1["vivarium-cli<br/>binary: vivarium, vivarium.exe<br/>args, launch mode, manual, exit codes"]
    CRATES --> C2["vivarium-core<br/>orchestrator, job state machine, config, paths, doctor"]
    CRATES --> C3["vivarium-triage<br/>file typing, hashes, entropy"]
    CRATES --> C4["vivarium-backends<br/>driver trait plus gvisor, kata, firecracker, kvm, hyperv"]
    CRATES --> C5["vivarium-net<br/>gateway, services, rules, capture"]
    CRATES --> C6["vivarium-events<br/>schema types, validation, NDJSON store"]
    CRATES --> C7["vivarium-intel<br/>indicators, sources, cache"]
    CRATES --> C8["vivarium-report<br/>model plus md, json, STIX renderers"]
    CRATES --> C9["vivarium-profile<br/>YAML model, templates, auto-selection"]
    CRATES --> C10["vivarium-web<br/>axum server, JSON API, token auth, embedded assets"]
    CRATES --> C11["vivarium-agent<br/>binary: guest agent<br/>channel, monitor, persistence, sim"]
    CRATES --> C12["vivarium-rules<br/>rule pack catalog, install, store<br/>yara-x and Sigma engines"]
    CRATES --> C13["vivarium-ebpf<br/>eBPF programs, aya, no_std, built separately"]
```

The workspace builds two binaries: `vivarium`, the host tool with the web interface embedded, and `vivarium-agent`, the guest side. `vivarium-ebpf` is excluded from the workspace because it targets the BPF virtual machine and is built with `bpf-linker`.

---

## 14. Dependencies (Crates)

Pick these first; swap if a better option appears.

| Purpose | Crate |
|---|---|
| Async runtime | `tokio` |
| CLI | `clap` |
| Serialization | `serde`, `serde_json`, `serde_yaml`, `toml` |
| Logging / tracing | `tracing`, `tracing-subscriber` |
| Errors | `thiserror`, `anyhow` |
| Local DB | `rusqlite` |
| PE / ELF / Mach-O parsing | `goblin`, `object`, `pelite` |
| YARA engine | `yara-x`, the official Rust engine from VirusTotal |
| Sigma engine | `sigma-rust` for parsing and matching, `rsigma-eval` if correlation rules are needed later |
| Rule pack download | `reqwest`, `zip` |
| Hashing | `sha2`, `sha1`, `md-5` |
| DNS server | `hickory-server`, `hickory-proto` |
| HTTP server (gateway) | `hyper`, `hyper-util` |
| Web interface server | `axum`, `tower-http` |
| Embedded web assets | `rust-embed` |
| Browser launch | `opener` |
| Terminal detection | `is-terminal` |
| Guest shell in the browser | `tokio-tungstenite` for the shell stream |
| TLS and certificates | `rustls`, `tokio-rustls`, `rcgen` |
| Mail | `mail-parser`, custom SMTP state machine |
| Packet parsing | `etherparse`, `pnet`, `smoltcp` (for parsing/crafting) |
| PCAPNG writing | `pcap-file` |
| libvirt | `virt` |
| Linux eBPF | `aya`, `aya-ebpf` |
| Windows APIs | `windows` (official Microsoft crate) |
| Windows ETW | `ferrisetw` |
| Vsock | `tokio-vsock` (Linux); `AF_HYPERV` via `windows` / `socket2` on Windows |
| HTTP client (intel) | `reqwest` with `rustls-tls` |
| Process / sysinfo | `sysinfo` |
| Archive handling | `zip`, `tar`, `flate2`, `sevenz-rust` |
| Testing | `insta` (snapshots), `proptest`, `assert_cmd` |

---

## 15. Build, Cross-Compile, Release

### Toolchain

- Rust stable, pinned in `rust-toolchain.toml`.
- Targets:
  - `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` (static ELF)
  - `x86_64-pc-windows-msvc` (Windows exe, static CRT via `+crt-static`)
  - eBPF object built with `bpf-linker` (nightly component is currently required for `aya` programs)
- Web assets are plain HTML, CSS and JavaScript in the repository, with no framework build step required. A `build.rs` step minifies them and `rust-embed` compiles them into the binary, so the released executable is still one file.

### Build

Linux host binary:

```bash
cargo build --release -p vivarium-cli --target x86_64-unknown-linux-musl
```

Linux guest agent:

```bash
cargo build --release -p vivarium-agent --target x86_64-unknown-linux-musl
```

Windows host binary and agent, built on Windows or cross-compiled with `cargo-xwin`:

```bash
cargo build --release -p vivarium-cli   --target x86_64-pc-windows-msvc
cargo build --release -p vivarium-agent --target x86_64-pc-windows-msvc
```

Cross-compile helpers: `cross`, `cargo-zigbuild`, `cargo-xwin`.

### Release pipeline (GitHub Actions)

1. Build matrix for Linux (x86_64, aarch64) and Windows (x86_64).
2. Run tests and `cargo clippy -- -D warnings`, `cargo audit`, `cargo deny`.
3. Strip symbols, compress with `upx` only if it doesn't trigger false positives (usually avoid it).
4. Sign Windows binaries (Authenticode) and sign release artifacts (`cosign` or `minisign`).
5. Publish checksums (`SHA256SUMS`) and an SBOM (`cargo-cyclonedx`).
6. Attach artifacts: `vivarium-<version>-x86_64-linux.tar.gz`, `...-aarch64-linux.tar.gz`, `...-x86_64-windows.zip`.
7. Each archive holds one host executable with the interface inside it, plus the matching guest agent. Windows releases also carry an icon and version resource, so a double clicked `vivarium.exe` looks like an application rather than a loose binary.

### Reproducibility

Use `--locked`, vendored dependencies for releases, and record the toolchain version in `vivarium --version`.

---

## 16. Testing

**Never use real malware in CI.** Test with safe artifacts:

- **EICAR** test file for AV/triage paths.
- Purpose-built **benign behavior samples** you write yourself: programs that create files, set Run keys, make DNS and HTTP requests, spawn child processes, and inject into a harmless dummy process. These exercise every monitor and fake service.
- **Golden-file tests** (`insta`) for report output and event streams.
- **Interface tests:** the launch mode decision (flags, no flags with a terminal, no flags without one), token and origin rejection, and one end to end browser run against a benign sample.
- **Fuzzing** (`cargo-fuzz`) for every parser: agent messages, PE/ELF parsing, DNS/HTTP/SMTP handlers, YAML profiles.
- **Isolation tests:** a benign probe tries to reach the LAN and internet and must fail in `isolated` mode.
- **Backend conformance suite:** one test set every backend must pass (create, snapshot, revert, run, collect, destroy).

```mermaid
flowchart TD
    L1["Unit tests<br/>parsers, schema types, profile loading, path normalization"] --> L2
    L2["Property and fuzz tests<br/>agent messages, PE and ELF parsing, DNS, HTTP, SMTP, YAML profiles"] --> L3
    L3["Component tests<br/>gateway services answer correctly, event store round trips, intel cache honors the time to live"] --> L4
    L4["Backend conformance suite<br/>create, snapshot, revert, run, collect, destroy on every backend"] --> L5
    L5["Integration runs with benign behavior samples<br/>files, run keys, DNS and HTTP requests, child processes, dummy injection"] --> L6
    L6["Isolation tests<br/>a benign probe must fail to reach the LAN and the internet in isolated mode"] --> L7
    L7["Golden-file report tests with insta<br/>reports and event streams stay stable across refactors"]
```

| Layer | Runs where | Gate |
|---|---|---|
| Unit, property, fuzz | Continuous integration, every push | Must pass, no real malware, no network |
| Component | Continuous integration, every push | Must pass, loopback only |
| Backend conformance | Self-hosted runner with virtualization | Must pass before a release |
| Integration and isolation | Self-hosted runner with virtualization | Must pass before a release, isolation failure blocks the build |
| Golden files | Continuous integration, every push | Changes require a reviewed snapshot update |

---

## 17. Roadmap

| Phase | Deliverable | Notes |
|---|---|---|
| **0. Foundations** | Workspace, CLI skeleton, launch mode decision, event schema, config, `--doctor`, `--man` pages | Lock the schema early |
| **1. Linux MVP** | Triage, gVisor backend, gateway (DNS/HTTP/catch-all), PCAPNG, eBPF process/file/network monitors, JSON report, first web screens (submit, run, report) | `vivarium --sample=sample.elf` works end to end |
| **2. Windows guest** | KVM backend, Windows image build, Rust agent with ETW, persistence diff, user simulator | Linux host, Windows guest |
| **3. Windows host** | Hyper-V backend, `vivarium.exe` release, Windows gateway capture | Second release artifact |
| **4. Android** | Emulator/Android-x86 backend, Frida integration, APK triage, proxy-based traffic capture | |
| **5. Depth** | TLS interception polish, memory dumps, YARA on memory, STIX/MISP export, evasion hardening, user-mode API hooks, browser guest terminal and desktop screenshots | |
| **6. Research** | VM introspection, kernel-level monitoring, distributed workers | Long term |

**MVP definition of done:** a user on Linux runs one command on an ELF sample and receives a report with the process tree, file activity, network activity, a PCAP, YARA hits, and intel enrichment, with the lab fully reverted afterward.

---

## 18. Resources

Links were checked at the time of writing. Project homes move and drafts get new revisions, so verify the URL and the version before depending on any of them. Items marked **archived** or **unmaintained** are kept for study, not as dependencies.

```mermaid
flowchart LR
    RES["Resources"] --> L1["Build the tool<br/>Rust, async, eBPF, ETW, parsing"]
    RES --> L2["Run the sample safely<br/>isolation, virtualization, snapshots"]
    RES --> L3["See what it does<br/>monitoring, network, forensics"]
    RES --> L4["Understand the sample<br/>static analysis, RE, emulation"]
    RES --> L5["Know the enemy<br/>evasion, anti-analysis"]
    RES --> L6["Name and share findings<br/>threat intel, standards"]
    RES --> L7["Compare with prior art<br/>existing sandboxes and lab distros"]
    L1 --> R1["Rust and crates"]
    L2 --> R2["Isolation and virtualization"]
    L3 --> R3["Monitoring and telemetry"]
    L3 --> R4["Network capture and fake services"]
    L3 --> R8["Memory and disk forensics"]
    L4 --> R5["Static analysis and reverse engineering"]
    L4 --> R9["Emulation"]
    L5 --> R6["Evasion and anti-analysis"]
    L6 --> R7["Threat intelligence and standards"]
    L7 --> R10["Sandboxes and lab distros"]
```

### Rust and crates

Language and tooling:

- The Rust Programming Language (the book): https://doc.rust-lang.org/book/
- Rust by Example: https://doc.rust-lang.org/rust-by-example/
- The Cargo Book: https://doc.rust-lang.org/cargo/
- Rust API Guidelines (naming and interface design): https://rust-lang.github.io/api-guidelines/
- The Rustonomicon (unsafe Rust): https://doc.rust-lang.org/nomicon/
- Rust Fuzz Book (cargo-fuzz, libFuzzer): https://rust-fuzz.github.io/book/
- Rust Performance Book: https://nnethercote.github.io/perf-book/
- Asynchronous Programming in Rust (the async book, rewrite in progress): https://rust-lang.github.io/async-book/
- Tokio tutorial: https://tokio.rs/tokio/tutorial
- mini-redis, the reference Tokio application: https://github.com/tokio-rs/mini-redis
- tokio-console (async task debugger): https://github.com/tokio-rs/console
- crate documentation index: https://docs.rs/
- crate registry: https://crates.io/

Crates this project leans on:

- `tokio` (async runtime): https://tokio.rs/
- `clap` (command line parsing): https://docs.rs/clap/
- `serde` (serialization): https://serde.rs/
- `tracing` (structured logs and spans): https://docs.rs/tracing/
- `windows-rs`, official Microsoft Windows bindings: https://github.com/microsoft/windows-rs
- `ferrisetw`, Event Tracing for Windows (ETW) in Rust: https://github.com/n4r1b/ferrisetw
- `aya`, extended Berkeley Packet Filter (eBPF) in pure Rust: https://aya-rs.dev/
- `goblin`, parser for Portable Executable (PE), Executable and Linkable Format (ELF) and Mach-O: https://github.com/m4b/goblin
- `object`, another multi-format binary parser: https://github.com/gimli-rs/object
- YARA-X, the Rust rewrite of YARA: https://github.com/VirusTotal/yara-x
- Hickory DNS (formerly Trust-DNS): https://github.com/hickory-dns/hickory-dns
- `rustls` (Transport Layer Security, TLS): https://github.com/rustls/rustls
- `rcgen` (certificate generation for the on-the-fly certificate authority): https://github.com/rustls/rcgen
- `libpnet` (raw packets and link layer): https://github.com/libpnet/libpnet
- `pcap-file` (read and write PCAP and PCAPNG): https://crates.io/crates/pcap-file

### Isolation and virtualization

- gVisor: https://gvisor.dev/
- gVisor source and design documents: https://github.com/google/gvisor
- Kata Containers: https://katacontainers.io/
- Kata Containers documentation: https://github.com/kata-containers/kata-containers/tree/main/docs
- Firecracker: https://firecracker-microvm.github.io/
- Firecracker design and threat model: https://github.com/firecracker-microvm/firecracker/tree/main/docs
- Cloud Hypervisor (another Rust Virtual Machine Monitor, VMM): https://www.cloudhypervisor.org/
- libvirt: https://libvirt.org/
- QEMU documentation: https://www.qemu.org/documentation/
- Linux Kernel-based Virtual Machine (KVM) API: https://docs.kernel.org/virt/kvm/api.html
- Hyper-V on Windows: https://learn.microsoft.com/virtualization/hyper-v-on-windows/
- Hyper-V sockets (host to guest channel): https://learn.microsoft.com/virtualization/hyper-v-on-windows/user-guide/make-integration-service
- Windows Hypervisor Platform (WHPX) API: https://learn.microsoft.com/virtualization/api/hypervisor-platform/hypervisor-platform
- Windows Management Instrumentation (WMI) virtualization classes, for scripting Hyper-V: https://learn.microsoft.com/windows/win32/hyperv_v2/windows-virtualization-portal
- virtio-vsock: https://wiki.qemu.org/Features/VirtioVsock
- LibVMI (virtual machine introspection): https://libvmi.com/
- DRAKVUF (agentless black-box tracing on Xen): https://drakvuf.com/

### Monitoring and telemetry

Windows:

- Event Tracing for Windows (ETW) portal: https://learn.microsoft.com/windows/win32/etw/event-tracing-portal
- ETW kernel providers and event layouts: https://learn.microsoft.com/windows/win32/etw/msnt-systemtrace
- Sysmon: https://learn.microsoft.com/sysinternals/downloads/sysmon
- Sysmon configuration baselines, SwiftOnSecurity: https://github.com/SwiftOnSecurity/sysmon-config
- Sysmon configuration baselines, modular: https://github.com/olafhartong/sysmon-modular
- Sysinternals suite (Process Monitor, Process Explorer, Autoruns): https://learn.microsoft.com/sysinternals/

Linux:

- eBPF overview: https://ebpf.io/
- libbpf and BPF CO-RE (Compile Once, Run Everywhere): https://libbpf.readthedocs.io/
- Falco (runtime rules on syscalls): https://falco.org/
- Tetragon (eBPF observability and enforcement): https://tetragon.io/
- gVisor runtime monitoring, the trace stream used when eBPF is not available in the sandbox: https://gvisor.dev/docs/user_guide/runtimemonitor/

Both:

- Frida (dynamic instrumentation): https://frida.re/
- osquery (host state as SQL tables): https://osquery.io/
- Velociraptor (endpoint hunting and collection): https://docs.velociraptor.app/

### Network capture and fake services

- Wireshark and tshark documentation: https://www.wireshark.org/docs/
- pcapng file format, current Internet-Draft and issue tracker: https://datatracker.ietf.org/doc/draft-ietf-opsawg-pcapng/ and https://github.com/IETF-OPSAWG-WG/pcapng
- libpcap and tcpdump: https://www.tcpdump.org/
- Npcap (Windows capture driver): https://npcap.com/
- Zeek (network traffic to structured logs): https://zeek.org/
- Suricata (network intrusion detection and PCAP replay): https://suricata.io/
- Arkime (full packet capture indexing): https://arkime.com/
- tcpreplay: https://tcpreplay.appneta.com/
- mitmproxy: https://mitmproxy.org/

Fake-internet prior art, for study rather than reuse:

- FakeNet-NG (Mandiant FLARE): https://github.com/mandiant/flare-fakenet-ng
- INetSim: https://www.inetsim.org/
- dnschef: https://github.com/iphelix/dnschef
- Mandiant FLARE tooling, including the older ApateDNS: https://github.com/mandiant
- abuse.ch sinkhole and blocklist feeds, useful as domain rule input: https://urlhaus.abuse.ch/api/

### Memory and disk forensics

- Volatility 3: https://github.com/volatilityfoundation/volatility3
- Volatility 3 documentation: https://volatility3.readthedocs.io/
- MemProcFS (memory as a file system): https://github.com/ufrisk/MemProcFS
- Plaso and log2timeline (supertimelines): https://plaso.readthedocs.io/
- The Sleuth Kit (file system forensics): https://www.sleuthkit.org/
- libyal format libraries, the reference for on-disk structures: https://github.com/libyal

### Static analysis and reverse engineering

- capa (capability detection from a binary): https://github.com/mandiant/capa
- FLOSS (obfuscated string extraction): https://github.com/mandiant/flare-floss
- Ghidra: https://github.com/NationalSecurityAgency/ghidra
- Ghidra headless analyzer, documented in `support/analyzeHeadlessREADME.html` inside the release and in the repository docs: https://github.com/NationalSecurityAgency/ghidra
- radare2: https://rada.re/
- Rizin and Cutter: https://rizin.re/ and https://cutter.re/
- Detect It Easy, file type and packer identification with a command line build: https://github.com/horsicq/Detect-It-Easy
- pe-sieve (in-memory implant and injection scanner): https://github.com/hasherezade/pe-sieve
- PE-bear (PE structure viewer): https://github.com/hasherezade/pe-bear
- LIEF (parse, modify and rebuild PE, ELF and Mach-O): https://lief.re/
- binwalk v3, embedded file carving, now written in Rust: https://github.com/ReFirmLabs/binwalk
- oletools (Office documents, macros): https://github.com/decalage2/oletools
- dnSpyEx (.NET decompiler and debugger): https://github.com/dnSpyEx/dnSpy
- jadx (Android decompiler): https://github.com/skylot/jadx
- Apktool: https://apktool.org/
- Mobile Security Framework (MobSF): https://mobsf.github.io/docs/

### Emulation

- Unicorn Engine (CPU emulation): https://www.unicorn-engine.org/
- Qiling Framework (operating system level emulation on top of Unicorn): https://www.qiling.io/
- Speakeasy (Windows user mode and kernel mode emulation, Mandiant): https://github.com/mandiant/speakeasy

### Evasion and anti-analysis

- Unprotect Project, a catalogue of evasion techniques with code and YARA rules: https://unprotect.it/
- MITRE ATT&CK technique T1497, Virtualization and Sandbox Evasion: https://attack.mitre.org/techniques/T1497/
- al-khaser, proof of concept that runs the checks a sample would run: https://github.com/ayoubfaouzi/al-khaser
- pafish, the older sandbox detection demonstrator (**archived** in 2025, still useful as a checklist): https://github.com/a0rtega/pafish
- Check Point Evasion Encyclopedia: https://evasions.checkpoint.com/
- Unit 42 write-up on sandbox evasion in practice: https://unit42.paloaltonetworks.com/sandbox-evasion-memory-detection/

### Rule writing and detection content

- YARA documentation: https://yara.readthedocs.io/
- YARA-X site and documentation, the Rust reimplementation this project links against: https://virustotal.github.io/yara-x/
- YARAify, scan a file against a large public rule set and share rules through YARAhub: https://yaraify.abuse.ch/
- Sigma specification: https://github.com/SigmaHQ/sigma-specification
- pySigma, the converter library behind most Sigma backends: https://github.com/SigmaHQ/pySigma
- MITRE ATT&CK data sources, deprecated in ATT&CK v18 but still a good map of what a sensor can see: https://attack.mitre.org/datasources/

### Windows internals and debugging

- Debugging Tools for Windows, including WinDbg and the command line debugger `cdb`: https://learn.microsoft.com/windows-hardware/drivers/debugger/
- ETW Explorer, for reading provider manifests before subscribing to them: https://github.com/zodiacon/EtwExplorer
- krabsetw, a C++ ETW wrapper worth reading for provider and session setup: https://github.com/microsoft/krabsetw
- Windows Driver Kit samples, the reference for kernel-side event sources: https://github.com/microsoft/Windows-driver-samples

### Threat intelligence and standards

- MalwareBazaar: https://bazaar.abuse.ch/ and its API: https://bazaar.abuse.ch/api/
- ThreatFox: https://threatfox.abuse.ch/
- URLhaus: https://urlhaus.abuse.ch/
- abuse.ch authentication portal, needed for the free API keys: https://auth.abuse.ch/
- AlienVault Open Threat Exchange (OTX): https://otx.alienvault.com/ and its API: https://otx.alienvault.com/api
- VirusTotal API: https://docs.virustotal.com/
- Hybrid Analysis API: https://www.hybrid-analysis.com/docs/api/v2
- MISP (Malware Information Sharing Platform): https://www.misp-project.org/
- MISP object templates and taxonomies, useful when mapping the event schema: https://www.misp-project.org/datamodels/
- OpenCTI: https://docs.opencti.io/
- Structured Threat Information Expression (STIX) 2.1: https://oasis-open.github.io/cti-documentation/stix/intro
- MITRE ATT&CK: https://attack.mitre.org/
- ATT&CK Navigator, for coverage maps: https://mitre-attack.github.io/attack-navigator/
- Sigma, detection rule format worth exporting to: https://sigmahq.io/

### Sandboxes and lab distros, for comparison

- CAPEv2: https://github.com/kevoreilly/CAPEv2 and its documentation: https://capev2.readthedocs.io/en/latest/
- Cuckoo3 (the maintained successor line, CERT-EE): https://github.com/cert-ee/cuckoo3
- Cuckoo (legacy, **unmaintained**): https://github.com/cuckoosandbox/cuckoo
- DRAKVUF Sandbox (agentless, Xen based): https://github.com/CERT-Polska/drakvuf-sandbox
- FLARE-VM (Windows analysis workstation installer): https://github.com/mandiant/flare-vm
- REMnux (Linux analysis distribution): https://remnux.org/
- Joe Sandbox, ANY.RUN, Hybrid Analysis, Recorded Future Triage: hosted services, useful only for comparing behavior reports

### Papers worth reading before writing the backends

- gVisor: *Securing the Kernel API Boundary* and the gVisor design document: https://gvisor.dev/docs/architecture_guide/
- Firecracker: *Lightweight Virtualization for Serverless Applications*, USENIX NSDI 2020: https://www.usenix.org/conference/nsdi20/presentation/agache
- DRAKVUF: *Scalable, Automated Malware Analysis* (virtual machine introspection without an in-guest agent): https://drakvuf.com/
- *Barecloud* and *Malrec* style bare-metal and record-replay work, for the limits of hypervisor-based analysis: start from the DRAKVUF and gVisor bibliographies

### Books

- *Practical Malware Analysis*, Sikorski and Honig
- *Evasive Malware*, Kyle Cucci
- *The Art of Memory Forensics*, Ligh, Case, Levy, Walters
- *Malware Analyst's Cookbook*, Ligh, Adair, Hartstein, Richard
- *Windows Internals*, Yosifovich, Ionescu, Russinovich, Solomon
- *Linux Observability with BPF*, Calavera and Fontana
- *Learning eBPF*, Liz Rice
- *Rust for Rustaceans*, Jon Gjengset
- *Practical Binary Analysis*, Dennis Andriesse
- *Practical Reverse Engineering*, Dang, Gazet, Bachaalany

### Sample handling and law

- MalwareBazaar terms and submission policy, read before automating uploads: https://bazaar.abuse.ch/api/
- VirusTotal API documentation and terms, which restrict redistribution of downloaded samples: https://docs.virustotal.com/
- Keep local samples encrypted at rest and out of version control. No real malware belongs in this repository.

Phase dependencies, which show what can be built in parallel:

```mermaid
flowchart LR
    P0["Phase 0<br/>Foundations: workspace, CLI skeleton,<br/>event schema, config, doctor"]
    P1["Phase 1<br/>Linux MVP: triage, gVisor backend,<br/>gateway, PCAPNG, eBPF monitors, JSON report,<br/>first web screens"]
    P2["Phase 2<br/>Windows guest: KVM backend, image build,<br/>ETW agent, persistence diff, simulator"]
    P3["Phase 3<br/>Windows host: Hyper-V backend,<br/>vivarium.exe release, Windows capture"]
    P4["Phase 4<br/>Android: emulator backend, Frida,<br/>APK triage, proxy capture"]
    P5["Phase 5<br/>Depth: TLS polish, memory dumps,<br/>YARA on memory, STIX and MISP export,<br/>evasion hardening, API hooks"]
    P6["Phase 6<br/>Research: VM introspection,<br/>kernel monitoring, distributed workers"]
    P0 --> P1
    P1 --> P2
    P2 --> P3
    P1 --> P5
    P2 --> P5
    P1 --> P4
    P5 --> P6
    P3 --> P6
    P4 --> P6
    P1 -.->|"schema must not change after this point"| P2
    P0 -.->|"gateway and event store are shared by every later phase"| P5
```

---

## 19. Comparison with Related Tools

Vivarium is not the first analysis sandbox. The table says where it differs, so the design choices stay honest about what already exists.

| | Vivarium | CAPEv2 | Cuckoo3 | DRAKVUF Sandbox | FLARE-VM and REMnux |
|---|---|---|---|---|---|
| Shape | Single binary, flags or a local web interface | Server with web interface and workers | Server with web interface and workers | Server with web interface | A set of tools on a workstation |
| Language | Rust | Python | Python | C and Python | Mixed |
| Install | One binary plus a profile and an image | Long, many services | Long, Ubuntu with a fixed Python version | Hard, Xen host required | Installer scripts on a prepared machine |
| Guest agent | Small Rust agent, host capture is authoritative | Python agent in the guest | Python agent in the guest | None, virtual machine introspection instead | None, the analyst drives the tools |
| Windows telemetry | Event Tracing for Windows, optional Sysmon | Hooking library plus Sysmon | Hooking plus Sysmon | Breakpoints from outside the guest | Whatever tool the analyst runs |
| Linux telemetry | Extended Berkeley Packet Filter (eBPF), or the gVisor trace stream | Limited | Limited | Not the focus | Manual tracing tools |
| Fake internet | Built in, part of the same binary | External, usually INetSim or FakeNet-NG | External | External | Manual, usually FakeNet-NG |
| Isolation choices | gVisor, Kata, Firecracker, KVM, Hyper-V | Full virtual machines | Full virtual machines | Xen only | The workstation itself |
| Interactive lab | Yes, `--up`, `--shell`, `--down` | Not the focus | Not the focus | Not the focus | Yes, that is the whole point |
| Output | NDJSON events, md, html, json, STIX, MISP | Rich web report, json | Web report, json | Web report | None, the analyst writes it |
| Interface | Flags, or a local web interface from the same binary when double clicked | Web interface on a server | Web interface on a server | Web interface on a server | None, the tools themselves |
| Hosted option | No, local only | Self-hosted | Self-hosted | Self-hosted | Not applicable |

What Vivarium takes from each:

- From CAPEv2 and Cuckoo3: the job model, the idea of a profile per guest, and the lesson that an in-guest agent must be assumed unreliable.
- From DRAKVUF: host-side observation is harder to fool than anything inside the guest, which is why packet capture and snapshot diffs are authoritative here.
- From FakeNet-NG and INetSim: the protocol handlers a fake internet actually needs, and why they belong on the host side of the bridge.
- From FLARE-VM and REMnux: the tool list analysts expect in a lab, which is what profiles install rather than reimplement.

---

## 20. Performance and Resource Targets

Numbers to design against. They are targets for the first stable release, not measurements.

| Operation | Target | Why it matters |
|---|---|---|
| Web interface first paint | Under 300 milliseconds, assets come from the binary | A double click should feel like opening an app |
| Web event stream lag | Under 200 milliseconds behind the event | The run screen should feel live |
| Binary size with assets embedded | Under 25 megabytes per platform | Still one file people are willing to download |
| `vivarium --doctor` | Under 2 seconds | Operators run it constantly |
| Triage of a 5 megabyte PE file | Under 1 second without YARA, under 3 seconds with a few hundred rules | Triage runs before every analysis |
| gVisor lab create and start | Under 2 seconds | Linux runs should feel interactive |
| Firecracker lab boot | Under 3 seconds | The reason the backend exists |
| Windows virtual machine restore from snapshot | Under 20 seconds | Dominates Windows run time |
| Agent connect after boot | Under 2 seconds | A slow channel wastes the run window |
| Event ingestion | 20,000 events per second sustained, per lab | Noisy samples must not drop events |
| Gateway response latency | Under 5 milliseconds for DNS and HTTP | Slow answers look like a sandbox |
| Default run window | 300 seconds, capped by `max_run_seconds` | Long enough for most samples |
| Report render for a 100,000 event run | Under 5 seconds for markdown and json | Reports are read immediately after the run |
| Host memory per Linux lab | Under 512 megabytes with gVisor | Several labs in parallel on a laptop |
| Host memory per Windows lab | 4 to 8 gigabytes, set by the profile | Bounded by the guest, not by Vivarium |
| Parallel labs on a 16 core, 64 gigabyte host | 8 Linux labs or 4 Windows labs | Sizing guidance for operators |

Design consequences:

- Events are written as NDJSON through a buffered writer, never one file handle per event.
- The event store is append-only, and reports read it in one pass.
- Intel lookups are cached and batched, so a run never blocks on a rate limit.
- Snapshot restore, not reinstall, is the only supported way to clean a Windows lab.

---

## 21. Glossary

| Term | Expansion | Meaning here |
|---|---|---|
| API | Application Programming Interface | The surface a program exposes to other programs, here the local JSON one the web interface calls |
| APK | Android Package | Android application container, handled in Phase 4 |
| CSRF | Cross-Site Request Forgery | The attack the origin and token checks on the local API prevent |
| HTTP | Hypertext Transfer Protocol | How the browser talks to the embedded server |
| SPA | Single Page Application | The shape of the web interface, one page that updates in place |
| SSE | Server-Sent Events | One way stream the server uses to push live events to the page |
| TTY | Teletypewriter, now a terminal device | Whether one is attached decides command line mode or web mode |
| ATT&CK | Adversarial Tactics, Techniques, and Common Knowledge | MITRE's catalogue of attacker behavior, used for the `attack` field |
| CA | Certificate Authority | The on-the-fly issuer the gateway uses for TLS interception |
| DFIR | Digital Forensics and Incident Response | The work this tool supports |
| eBPF | extended Berkeley Packet Filter | In-kernel programs used for Linux guest monitoring |
| EDR | Endpoint Detection and Response | Product category that consumes this kind of telemetry |
| ELF | Executable and Linkable Format | Linux binary format |
| ETW | Event Tracing for Windows | The Windows kernel telemetry source the agent subscribes to |
| IOC | Indicator of Compromise | Hash, domain, IP address or URL extracted from a run |
| KVM | Kernel-based Virtual Machine | Linux hypervisor used for Windows and Android guests |
| LAN | Local Area Network | The network Vivarium must never reach from a lab |
| LSM | Linux Security Module | Hook point used by some eBPF monitors |
| MISP | Malware Information Sharing Platform | Sharing platform the reporter can export to |
| NDJSON | Newline Delimited JSON | On-disk and streaming event format |
| OCI | Open Container Initiative | Bundle format gVisor and Kata runtimes consume |
| PCAPNG | PCAP Next Generation, now PCAP Now Generic | Capture file format written by the gateway |
| PE | Portable Executable | Windows binary format |
| RE | Reverse Engineering | Static and manual analysis of a sample |
| SBOM | Software Bill of Materials | Dependency inventory published with releases |
| SIEM | Security Information and Event Management | Where exported events usually end up |
| SMBIOS | System Management BIOS | Firmware tables malware reads to spot a virtual machine |
| SNI | Server Name Indication | TLS field the gateway uses to mint the right certificate |
| STIX | Structured Threat Information Expression | Standard export format for indicators |
| TLS | Transport Layer Security | Encrypted transport the gateway intercepts |
| TLSH | Trend Micro Locality Sensitive Hash | Fuzzy hash used to group similar samples |
| UTC | Coordinated Universal Time | Every timestamp in the event schema |
| VMM | Virtual Machine Monitor | The component that runs a guest, such as QEMU or Firecracker |
| VMI | Virtual Machine Introspection | Observing a guest from outside, a long-term research item |
| WHPX | Windows Hypervisor Platform | API that lets QEMU use the Windows hypervisor |
| WMI | Windows Management Instrumentation | Interface used for Hyper-V control and a persistence location |
| YARA | Yet Another Recursive Acronym, pattern matching for files | Rule format used in triage and on memory |

---

## 22. Frequently Asked Design Questions

**Why not build on CAPEv2 or Cuckoo3 instead?**
Both are mature and both are Python services with a server, a database and worker machines. The goal here is a single binary an analyst can drop on a laptop, run once, and get a report from, with the fake internet in the same process tree. That is a different shape, not a better one.

**Why is the in-guest agent trusted so little?**
Because anything inside the guest runs on the sample's turf. The agent adds attribution that host-side capture cannot provide, such as which process owned a socket. When agent data and host-side capture disagree, host-side capture wins and the disagreement is recorded.

**Why write the fake internet instead of shipping FakeNet-NG?**
FakeNet-NG runs on the same machine as the sample, which puts it inside the blast radius. Splitting it means the protocol handlers live on the host side of the bridge where the sample cannot touch them, and the one part that must be in the guest, socket to process mapping, is the part whose loss costs the least.

**Why gVisor for Linux samples rather than a virtual machine every time?**
Because most Linux samples do not need a kernel of their own, and a two second start makes the tool usable interactively. Kata and Firecracker are there for the samples that do, and a profile chooses.

**Why can a Windows sample never run in a container?**
Windows malware needs a real Windows kernel. A container shares the host kernel, so there is nothing to share on a Linux host and nothing safe to share on a Windows one. Windows guests are always full virtual machines.

**What happens when a sample does nothing?**
That is a result, not a failure. The run records the checks it made, the sleeps it asked for, and the point where it exited, then the report flags `evasion_suspected` with the evidence. A rerun with a hardened profile is offered, not automatic.

**Why is the event schema locked so early?**
Every monitor, backend, report and export depends on it. Changing it later means rewriting all of them and invalidating stored runs, so Phase 0 fixes it and later phases add optional fields only.

**Can reports be fed into a SIEM?**
Yes. Events are NDJSON with stable field names, and the reporter exports STIX 2.1 and MISP JSON for indicators. Sigma is the intended rule format for anyone writing detections from a run.

**Why a web interface at all, if the command line already works?**
Because a double click is how most people open a tool, and because a process tree, an event table and a packet list are easier to read in a page than in a terminal. The interface adds no capability. It is a second way to reach the same orchestrator, so anything it can do has a flag, and anything a flag can do has a screen.

**Can the web interface be put on a server for a team?**
It is not built for that. It binds loopback, has one session token and no user accounts, roles or audit trail of who clicked what. `--expose` exists for the case where the browser is on the same machine through a remote desktop or a tunnel, and it prints a warning banner the whole time. A shared team deployment needs real accounts, which is out of scope for v1.

**Is passthrough networking ever acceptable?**
Rarely, and never by default. It requires an explicit flag, it prints a warning, and the configuration file can forbid it outright with `allow_passthrough = false`. Use `controlled` mode with an allow list first.

---

## 23. Contributing and License

### Contributing

- Open an issue before large changes.
- Every parser and network handler needs a fuzz target.
- No real malware in the repository, issues, or CI. Benign fixtures only.
- Run `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` before opening a PR.
- Security issues: report privately (add a `SECURITY.md` with contact details).

### Brand

| File | Use |
|---|---|
| `assets/svg/logo.svg` | The mark, vector, the only source of truth. Everything else is rendered from it |
| `assets/svg/icon.svg` | The mark with no glow, for the browser tab and small sizes |
| `assets/img/logo-*.png`, `assets/img/icon-*.png`, `assets/img/favicon.ico` | Raster sizes for packaging, the Windows icon resource and favicons |
| `assets/img/banner.png`, `assets/img/banner-wide.png` | Header images, mark and name only |
| `assets/gif/logo.gif` | The mark alone, animated, transparent background |
| `assets/img/social-preview.png` | 1280 by 640, for the repository social preview setting |
| `web/assets/css/root.css` | Every colour, font, size, spacing, radius and duration in the project, dark and light |

The mark is one crystal, drawn as facets of a single shape. Do not recolour it outside the violet range in `root.css`, do not add a drop shadow, and do not place it on a background that is neither `--bg0` nor `--cream`.

### License

Recommended: **Apache-2.0** (patent grant, permissive) or **MIT**. Choose before the first public commit and add a `LICENSE` file. Rules and third-party tool installers keep their own licenses; document them in `THIRD_PARTY.md`.

### Disclaimer

Vivarium is provided for defensive security research, incident response, and education. The authors accept no liability for damage caused by misuse or by running malware on inadequately isolated systems.