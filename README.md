# ek-windowsYogaapp — Windows Companion App per Yoga300

> **Stato**: 🚀 Bootstrapping — struttura iniziale
> **Versione**: 1.0.0
> **Progetto**: [ek-yoga300](https://github.com/FmDijut/ek-yoga300)

## Architettura

```
┌─────────────────────────────────────────────────────┐
│   yoga-win-companion (.exe)                         │
│   ┌──────────────┐  ┌──────────────┐               │
│   │  Frontend    │  │  CLI Parser  │               │
│   │  HTTP + WS   │  │  --service   │               │
│   │  :8085       │  │  --port N    │               │
│   └──────┬───────┘  └──────┬───────┘               │
│          └────────┬────────┘                        │
│                   ▼                                 │
│   yoga-win-core (.dll) — libreria nativa Windows    │
│   ┌──────────┬──────────┬──────────┬──────────┐    │
│   │  usbipd  │  bond    │  control │  diag    │    │
│   │ attach   │ scanner  │  TAZ     │ metrics  │    │
│   │ detach   │ session  │  mirror  │ telemetry│    │
│   │ list     │ probes   │  feature │          │    │
│   └──────────┴──────────┴──────────┴──────────┘    │
│   ┌──────────────────────────────────────────┐      │
│   │  FFI — Windows Native APIs               │      │
│   │  ChangeDisplaySettingsExW, IPC, USB,     │      │
│   │  Service Control, Network Interfaces     │      │
│   └──────────────────────────────────────────┘      │
└─────────────────────────────────────────────────────┘
```

## Crate

| Crate | Tipo | Ruolo |
|-------|------|-------|
| `yoga-win-core` | `cdylib` | Libreria .dll — FFI Windows, usbipd, bond, control plane, diag |
| `yoga-win-companion` | `bin` | Eseguibile .exe — entry point, frontend, orchestrazione |

## Build

```bash
cargo build              # Compila tutto (debug)
cargo build --release    # Compila rilascio (LTO, strip)
```

Il `.dll` viene prodotto in `target/release/yoga-win-core.dll` (o `.so` su Linux).
Il `.exe` in `target/release/yoga-win-companion.exe`.

## Uso

```bash
yoga-win-companion --service        # Avvia come servizio Windows (tray)
yoga-win-companion --port 8085      # Porta dashboard personalizzata
yoga-win-companion --scan           # Scansiona rete e stampa risultati
yoga-win-companion --attach yoga    # Attacca periferiche USB dallo Yoga
```

## Licenza

MIT — parte del progetto ek-yoga300
