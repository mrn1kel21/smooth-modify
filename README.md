<div align="center">

<h1>Smooth — Bypass Edition</h1>

<p>
  <b>English</b> | <a href="README.ru.md">Русский</a>
</p>

<p>
  A fork of <a href="https://github.com/fursonek/smooth">fursonek/smooth</a> for Windows 11<br>
  with a built-in bypass island: <b>VPN (Xray-core)</b>, <b>Zapret</b>, and <b>Telegram WS Proxy</b>.
</p>

<p>
  <a href="https://github.com/mrn1kel21/smooth-bypass/releases"><img src="https://img.shields.io/github/v/release/mrn1kel21/smooth-bypass?style=flat-square&color=f97316" alt="Release"></a>
  <a href="https://github.com/mrn1kel21/smooth-bypass/releases"><img src="https://img.shields.io/github/downloads/mrn1kel21/smooth-bypass/total?style=flat-square&color=22c55e&v=1" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat-square&logo=windows" alt="Windows">
  <img src="https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square" alt="GPL-3.0">
</p>

</div>

---

## ✨ What's Added Over Upstream Smooth

All bypass tools live on a single compact island on the bar — **`[ 🛡 VPN | ⚡ | ✈ WS ]`** — and are configured from the new **Settings → Bypass** tab.

| Module | Backend | Features |
| :--- | :--- | :--- |
| **VPN** | [Xray-core](https://github.com/XTLS/Xray-core) (`v26.11.9`) | Parses **Happ JSON** subscriptions, groups servers (`SMART`, `BRIDGE`, `LTE`, `Other`), renders vector country flags, toggles the Windows system proxy, logs output to `vpn\xray.log`, and prevents enabling a dead proxy if `xray.exe` exits early. |
| **Zapret** | [zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube) (`winws2.exe`) | Scans `general*.bat` with natural sorting (`ALT2` before `ALT10`), reads `game_filter.enabled` and `youtube_ws.enabled`, runs hidden (with UAC elevation if needed), includes a native folder picker (**Browse…**), validates `bin\winws2.exe`, and launches `service.bat`. |
| **TG WS** | [tg-ws-proxy-rs](https://github.com/valnesfjord/tg-ws-proxy-rs) | Headless local MTProto WebSocket proxy (no extra windows or tray icons), auto-generated 32-hex secret, one-click `tg://proxy?...` launch in Telegram Desktop, copy link button, configurable port, and optional Cloudflare fallback. |

### Highlights
- 📥 **One-click downloads** — `Xray-core`, `Zapret`, and `tg-ws-proxy-rs` download and extract directly from **Settings → Bypass** using built-in Windows `curl.exe` and `tar.exe` (zero extra dependencies).
- 🌍 **Localization** — all new strings are translated into English, Russian (`ru.txt`), and Polish (`pl.txt`).
- 🛡️ **Upstream auto-updates disabled by default** — `general.updates` defaults to `false` so upstream releases never overwrite this modified build.
- 🚫 **No dead proxy trap** — if `xray.exe` fails on startup, Smooth leaves the Windows system proxy off and surfaces the error in a toast notification.

---

## 🎮 Island Controls

| Control | Left-click | Right-click |
| :--- | :--- | :--- |
| **`🛡 VPN`** | Toggle VPN on / off | Server list, disconnect, refresh subscription |
| **`⚡` (Zapret)** | Toggle Zapret on / off | Strategy list (`ALT`…`ALT10`), open `service.bat` |
| **`✈ WS` (Telegram)** | Toggle TG WS Proxy on / off | Toggle, open in Telegram, copy proxy link, open Bypass settings |

---

## 🚀 Quick Start

1. Download `smooth.exe` from [Releases](https://github.com/mrn1kel21/smooth-bypass/releases) and run it.
2. Open **Settings → Bypass** (right-click the bar → Settings).
3. Click **Download** next to the components you need:
   - **Xray-core** — required for VPN;
   - **Zapret** — installs to `%LOCALAPPDATA%\Smooth\zapret` *(or click **Browse…** to pick an existing folder)*;
   - **tg-ws-proxy-rs** — required for Telegram WS Proxy.
4. For **VPN**, paste your Happ JSON subscription URL and click **Refresh**.
5. For **Telegram**, click **Open in Telegram** to add the local proxy in one click.

> **SmartScreen & Antivirus:** The binary is unsigned, so Windows SmartScreen may show a prompt on first launch (*More info → Run anyway*). Some antivirus tools also flag `WinDivert` / `winws2.exe` or `xray.exe` as false positives — add `%LOCALAPPDATA%\Smooth` to exclusions if needed.

---

## 🗂 Data & Logs

All files live under `%LOCALAPPDATA%\Smooth\` *(accessible via **Settings → Privacy → Open folder**)*:

```text
%LOCALAPPDATA%\Smooth\
├── config.toml            # Smooth settings, subscription URL, Zapret path, TG port/secret
├── vpn\
│   ├── xray.exe           # Xray-core v26.11.9
│   ├── subscription.json  # Cached subscription
│   ├── active.json        # Active server config
│   └── xray.log           # Last Xray startup/runtime log
├── zapret\                # Auto-installed Zapret folder (optional)
└── tg-ws-proxy\
    ├── tg-ws-proxy.exe    # tg-ws-proxy-rs
    └── tg-ws-proxy.log    # Telegram WS Proxy log
```

---

## 🛠 Build From Source

Requires **Rust** on Windows 10/11 (x64):

```powershell
git clone https://github.com/mrn1kel21/smooth-bypass.git
cd smooth-bypass
cargo test -p smooth-core
cargo build --release
```

The compiled binary is written to:
```text
target\release\smooth.exe
```

---

## 🩺 Troubleshooting

- **VPN starts, but websites don't load:**  
  Check `%LOCALAPPDATA%\Smooth\vpn\xray.log`. This fork pins **Xray-core `v26.11.9`** because `v26.12.22` removed `settings.vnext`, which many subscriptions still use. If you replaced `xray.exe` manually, click **Update** in **Settings → Bypass**.
- **Telegram stays on "Connecting…":**  
  Disable **Cloudflare fallback** first so direct WebSocket is used, or run diagnostics in PowerShell:
  ```powershell
  cd "$env:LOCALAPPDATA\Smooth\tg-ws-proxy"
  .\tg-ws-proxy.exe --check --default-domains
  Get-Content .\tg-ws-proxy.log -Tail 30
  ```
- **Zapret doesn't start or shows no configs:**  
  Verify the selected folder contains `general*.bat` and `bin\winws2.exe`.

---

## 🙏 Credits & License

- Upstream project: **[fursonek/smooth](https://github.com/fursonek/smooth)**
- VPN core: **[XTLS/Xray-core](https://github.com/XTLS/Xray-core)**
- Zapret bundle: **[Flowseal/zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube)**
- Telegram WS Proxy: **[valnesfjord/tg-ws-proxy-rs](https://github.com/valnesfjord/tg-ws-proxy-rs)** (port of [Flowseal/tg-ws-proxy](https://github.com/Flowseal/tg-ws-proxy))

Licensed under **GPL-3.0** — see [`LICENSE`](LICENSE).  
Independent project; not affiliated with Microsoft, Telegram, or any VPN provider.
