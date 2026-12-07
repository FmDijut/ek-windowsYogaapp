# 🏗️ Architettura — ek-windowsYogaapp v1

> **Windows Companion App per Yoga300**  
> Rust workspace con due crate: libreria (.dll) + eseguibile (.exe)

---

## 🎯 Scopo

Trasformare un Lenovo Yoga 300 in un **terminale slave touch USB/IP** per Windows.
La Companion App è il lato Windows che:

1. **Scopre** lo Yoga300 sulla rete (Ethernet, Wi-Fi Direct, Tailscale, BT PAN)
2. **Crea un bond multi-link** per affidabilità e bassa latenza
3. **Controlla usbipd-win** per attach/detach dispositivi USB remoti
4. **Specchia lo stato TAZ** dello Yoga per ottimizzare il bond
5. **Attiva feature progressivamente** in base alla qualità della connessione
6. **Espone dashboard diagnostica** su HTTP + WebSocket

---

## 📦 Crate

| Crate | Tipo | Path | Ruolo |
|-------|------|------|-------|
| `yoga-win-core` | `cdylib` | `crates/yoga-win-core/` | Libreria nativa Windows (.dll) — usbipd, bond, control, diag, FFI |
| `yoga-win-companion` | `bin` | `crates/yoga-win-companion/` | Eseguibile (.exe) — CLI, frontend, orchestrazione |

### Dipendenze

```mermaid
flowchart LR
    EXE["yoga-win-companion.exe"]
    DLL["yoga-win-core.dll"]
    USBIPD["usbipd-win\nesterno"]
    WINAPI["Windows API\ndisplay, service, memory"]
    
    EXE -->|path dep| DLL
    DLL -->|std::proc| USBIPD
    DLL -->|winapi FFI| WINAPI
```

---

## 🧬 Moduli yoga-win-core

```
yoga-win-core/
├── lib.rs           # Entry point .dll + FFI exports
├── usbipd/          # Integrazione usbipd-win
│   ├── client.rs    #   Attach, detach, list (sostituisce CLI)
│   └── bridge.rs    #   Monitoraggio stato VHCI
├── bond/            # Bond Manager multi-link
│   ├── types.rs     #   Tipi condivisi (BondSession, LinkProbeResult...)
│   ├── scanner.rs   #   Scopre Yoga300 su Ethernet, WiFi-Direct, BT, TS
│   └── manager.rs   #   Crea/monitora sessioni bond
├── control/         # Control Plane
│   ├── taz.rs       #   TAZ Mirror (stato Vortex Engine)
│   └── features.rs  #   Feature Activation Manager
├── diag/            # Diagnostica
│   └── mod.rs       #   Metriche, telemetria
└── ffi/             # Windows FFI
    └── mod.rs       #   Display rotation, service install, memory
```

---

## 🧬 Moduli yoga-win-companion

```
yoga-win-companion/
├── main.rs          # Entry point + orchestrazione
├── cli.rs           # Parsing argomenti CLI
└── frontend/        # Dashboard HTTP+WS
    ├── mod.rs
    └── server.rs    # Server actix-web + risorse statiche
```

---

## 🔌 Interfacce FFI (.dll → chiunque)

| Simbolo | Firma | Descrizione |
|---------|-------|-------------|
| `yoga_core_init` | `() -> i32` | Inizializza la libreria |
| `yoga_core_version` | `() -> &str` | Versione |
| `yoga_core_usbipd_attach` | `(bus_id) -> i32` | Attacca dispositivo USB |
| `yoga_core_usbipd_detach` | `(bus_id) -> i32` | Stacca dispositivo USB |
| `yoga_core_usbipd_list` | `() -> String` | Elenca dispositivi (JSON) |
| `yoga_core_bond_scan` | `(timeout_ms) -> String` | Scansiona link (JSON) |
| `yoga_core_bond_status` | `() -> String` | Stato bond (JSON) |
| `yoga_core_diag_metrics` | `() -> String` | Metriche diagnostiche (JSON) |

---

## 📡 Bond Multi-Link

| Link | IP Yoga | Priorità | Note |
|------|---------|----------|------|
| Ethernet | `192.168.221.128` | Alta | Cavo, massima affidabilità |
| Wi-Fi Direct | `192.168.137.2` | Media | 5 GHz P2P, buona latenza |
| Tailscale | mDNS | Bassa | Over internet, fallback |
| BT PAN | `10.0.0.2` | Bassa | Solo HID, emergenza |

---

## 🌀 Stati TAZ (mirror)

| Stato | Descrizione |
|-------|-------------|
| `S0_Sleep` | Yoga in sleep profondo (C6/C7), solo BLE |
| `S1_Standby` | Yoga in standby (C2/C3), radio attiva |
| `S2_Active` | Yoga operativo, bond attivo |
| `S3_Burst` | Yoga al 100% (1000 Hz), minima latenza |

---

## 📊 Feature Activation

| Livello | Feature | Requisiti minimi |
|---------|---------|-------------------|
| L0 | Nessuna | — |
| L1 | HID (mouse, tastiera, touch) | 100 Kbps, 25 ms RTT |
| L2 | Audio | 2 Mbps, 10 ms RTT |
| L3 | Display mirroring | 8 Mbps, 16 ms RTT |
| L4 | Hub USB completo | 12 Mbps, 16 ms RTT |
| L5 | Webcam | 50 Mbps, 5 ms RTT |

---

## 🔧 Build

```bash
# Debug
cargo build

# Release (LTO, stripped)
cargo build --release

# Solo core
cargo build -p yoga-win-core

# Solo companion
cargo build -p yoga-win-companion
```

Output:
- `target/release/yoga-win-core.dll`
- `target/release/yoga-win-companion.exe`

---

## 📋 Roadmap

- [x] **v1.0** — Struttura workspace + crate base
- [ ] **v1.1** — usbipd client funzionante (attach/detach/list reali)
- [ ] **v1.2** — Bond scanner (Ethernet + Wi-Fi Direct)
- [ ] **v1.3** — Frontend dashboard con metriche live
- [ ] **v1.4** — TAZ mirror + feature activation
- [ ] **v1.5** — Servizio Windows (tray icon, auto-start)
- [ ] **v2.0** — Primo deploy su Yoga300 reale

---

*Architettura v1 — 7 Dicembre 2026*
