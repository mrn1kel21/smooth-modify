<div align="center">

<h1>Smooth — Bypass Edition</h1>

<p>
  <a href="README.md">English</a> | <b>Русский</b>
</p>

<p>
  Форк оболочки <a href="https://github.com/fursonek/smooth">fursonek/smooth</a> для Windows 11<br>
  со встроенным островом обхода: <b>VPN (Xray-core)</b>, <b>Zapret</b> и <b>Telegram WS Proxy</b>.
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

## ✨ Что добавлено поверх оригинального Smooth

Все инструменты вынесены на один компактный остров на панели — **`[ 🛡 VPN | ⚡ | ✈ WS ]`** — а настройка и установка выполняются во вкладке **Настройки → Обход**.

| Модуль | Движок | Возможности |
| :--- | :--- | :--- |
| **VPN** | [Xray-core](https://github.com/XTLS/Xray-core) (`v26.11.9`) | Парсинг подписок **Happ (JSON)**, группировка серверов (`SMART`, `BRIDGE`, `LTE`, `Other`), векторные флаги стран, переключатель системного прокси Windows, лог в `vpn\xray.log`, защита от включения мёртвого прокси при падении `xray.exe`. |
| **Zapret** | [zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube) (`winws2.exe`) | Автосканирование `general*.bat` с натуральной сортировкой (`ALT2` перед `ALT10`), поддержка `game_filter.enabled` и `youtube_ws.enabled`, скрытый запуск (через UAC при необходимости), нативный выбор папки (**Обзор…**), проверка `bin\winws2.exe` и запуск `service.bat`. |
| **TG WS** | [tg-ws-proxy-rs](https://github.com/valnesfjord/tg-ws-proxy-rs) | Фоновый локальный MTProto WS-прокси (без лишних окон и иконок в трее), автогенерация 32-hex секрета, подключение в Telegram в один клик (`tg://proxy?...`), копирование ссылки, выбор порта и резервный режим Cloudflare. |

### Также сделано
- 📥 **Установка в один клик** — `Xray-core`, `Zapret` и `tg-ws-proxy-rs` скачиваются и распаковываются прямо из **Настройки → Обход** через встроенные в Windows `curl.exe` и `tar.exe` (без сторонних зависимостей).
- 🌍 **Локализация** — все новые строки переведены на английский, русский (`ru.txt`) и польский (`pl.txt`).
- 🛡️ **Отключено автообновление с оригинала** — `general.updates` по умолчанию выключено (`false`), чтобы Smooth не перезаписал сборку оригинальным релизом.
- 🚫 **Защита от «мёртвого» прокси** — при ошибке запуска `xray.exe` системный прокси Windows не включается, а причина выводится в уведомлении.

---

## 🎮 Управление островом

| Кнопка | ЛКМ | ПКМ |
| :--- | :--- | :--- |
| **`🛡 VPN`** | Включить / отключить VPN | Выбор сервера, отключение, обновление подписки |
| **`⚡` (Zapret)** | Включить / отключить Zapret | Выбор стратегии (`ALT`…`ALT10`), запуск `service.bat` |
| **`✈ WS` (Telegram)** | Включить / отключить TG WS Proxy | Вкл/выкл, открыть в Telegram, копировать ссылку, настройки Обхода |

---

## 🚀 Быстрый старт

1. Скачайте `smooth.exe` со страницы [Releases](https://github.com/mrn1kel21/smooth-bypass/releases) и запустите.
2. Откройте **Настройки → Обход** (ПКМ по панели → Настройки).
3. Нажмите **«Скачать»** рядом с нужными компонентами:
   - **Xray-core** — для VPN;
   - **Zapret** — скачается в `%LOCALAPPDATA%\Smooth\zapret` *(или нажмите **«Обзор…»**, чтобы выбрать свою папку)*;
   - **tg-ws-proxy-rs** — для Telegram WS Proxy.
4. Для **VPN** вставьте ссылку подписки (Happ JSON) и нажмите **«Обновить»**.
5. Для **Telegram** нажмите **«Открыть в Telegram»** — клиент сам предложит подключить локальный прокси.

> **SmartScreen и антивирус:** бинарник не подписан сертификатом, поэтому при первом запуске Windows может показать предупреждение (*Подробнее → Выполнить в любом случае*). Некоторые антивирусы также ложно реагируют на `WinDivert` / `winws2.exe` и `xray.exe` — при необходимости добавьте `%LOCALAPPDATA%\Smooth` в исключения.

---

## 🗂 Где хранятся данные и логи

Все файлы находятся в `%LOCALAPPDATA%\Smooth\` *(открывается через **Настройки → Конфиденциальность → Открыть папку**)*:

```text
%LOCALAPPDATA%\Smooth\
├── config.toml            # Настройки Smooth, ссылка подписки, путь к Zapret, порт/секрет TG
├── vpn\
│   ├── xray.exe           # Xray-core v26.11.9
│   ├── subscription.json  # Кэш подписки
│   ├── active.json        # Активный конфиг сервера
│   └── xray.log           # Лог последнего запуска Xray
├── zapret\                # Установленный Zapret (если скачан через Smooth)
└── tg-ws-proxy\
    ├── tg-ws-proxy.exe    # tg-ws-proxy-rs
    └── tg-ws-proxy.log    # Лог Telegram WS Proxy
```

---

## 🛠 Сборка из исходников

Требуется **Rust** (Windows 10/11, x64):

```powershell
git clone https://github.com/mrn1kel21/smooth-bypass.git
cd smooth-bypass
cargo test -p smooth-core
cargo build --release
```

Готовый файл появится в:
```text
target\release\smooth.exe
```

---

## 🩺 Частые проблемы

- **VPN запускается, но сайты не открываются:**  
  Проверьте `%LOCALAPPDATA%\Smooth\vpn\xray.log`. В проекте зафиксирован **Xray-core `v26.11.9`**, так как в `v26.12.22` удалили `settings.vnext`, который ещё используется во многих подписках. Если обновляли `xray.exe` вручную — нажмите **«Обновить»** во вкладке **Обход**.
- **Telegram бесконечно пишет «Соединение…»:**  
  Выключите **«Резерв через Cloudflare»** (чтобы шёл прямой WS) или проверьте диагностику в PowerShell:
  ```powershell
  cd "$env:LOCALAPPDATA\Smooth\tg-ws-proxy"
  .\tg-ws-proxy.exe --check --default-domains
  Get-Content .\tg-ws-proxy.log -Tail 30
  ```
- **Zapret не запускается или не видит конфиги:**  
  Убедитесь, что в выбранной папке есть `general*.bat` и `bin\winws2.exe`.

---

## 🙏 Благодарности и лицензия

- Оригинальный проект: **[fursonek/smooth](https://github.com/fursonek/smooth)**
- VPN-ядро: **[XTLS/Xray-core](https://github.com/XTLS/Xray-core)**
- Zapret-сборка: **[Flowseal/zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube)**
- Telegram WS Proxy: **[valnesfjord/tg-ws-proxy-rs](https://github.com/valnesfjord/tg-ws-proxy-rs)** (порт [Flowseal/tg-ws-proxy](https://github.com/Flowseal/tg-ws-proxy))

Распространяется под лицензией **GPL-3.0** — см. [`LICENSE`](LICENSE).  
Проект независимый и не связан с Microsoft, Telegram или VPN-сервисами.
