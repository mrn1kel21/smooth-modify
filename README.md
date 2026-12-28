<div align="center">

<h1>Smooth — Bypass Edition</h1>

<p>
  Форк оболочки <a href="https://github.com/fursonek/smooth">fursonek/smooth</a> для Windows 11<br>
  со встроенным островом обхода: <b>VPN (Xray-core)</b>, <b>Zapret</b> и <b>Telegram WS Proxy</b>.
</p>

<p>
  <a href="https://github.com/YOUR_USERNAME/smooth-bypass/releases"><img src="https://img.shields.io/github/v/release/YOUR_USERNAME/smooth-bypass?style=flat-square&color=f97316" alt="Release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat-square&logo=windows" alt="Windows">
  <img src="https://img.shields.io/badge/Rust-Edition%202024-DEA584?style=flat-square&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square" alt="GPL-3.0">
</p>

<!-- После загрузки своих скриншотов в docs/images/ раскомментируй блок ниже -->
<!--
<img src="docs/images/island.png" alt="Остров VPN / Zapret / WS в Smooth" width="100%">
-->

</div>

---

## ✨ Что добавлено поверх оригинального Smooth

Все инструменты управления вынесены на один компактный остров на панели: **`[ 🛡 VPN | ⚡ | ✈ WS ]`**, а настройка и установка компонентов — в новую вкладку **Настройки → Обход**.

| Модуль | Движок | Что умеет |
| :--- | :--- | :--- |
| **VPN** | [Xray-core](https://github.com/XTLS/Xray-core) (`v26.11.9`) | Парсинг подписок формата **Happ (JSON)**, группировка серверов (`SMART`, `BRIDGE`, `LTE`, `Other`), векторные флаги стран, переключатель системного прокси Windows, проверка падения при старте с логом в `vpn\xray.log`. |
| **Zapret** | [zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube) (`winws2.exe`) | Автосканирование `general*.bat` с натуральной сортировкой (`ALT2` перед `ALT10`), учёт `game_filter.enabled` и `youtube_ws.enabled`, скрытый запуск (через UAC при необходимости), кнопка выбора папки **«Обзор…»**, проверка `bin\winws2.exe` и запуск `service.bat`. |
| **TG WS** | [tg-ws-proxy-rs](https://github.com/valnesfjord/tg-ws-proxy-rs) | Фоновый локальный MTProto WS-прокси без лишних окон и иконок в трее, автогенерация 32-hex секрета, подключение в Telegram в один клик (`tg://proxy?...`), копирование ссылки, настройка порта и резервного режима Cloudflare. |

### Также сделано
- 📥 **Установка в один клик** — `Xray-core`, `Zapret` и `tg-ws-proxy-rs` скачиваются и распаковываются прямо из вкладки **Настройки → Обход** встроенными `curl.exe` и `tar.exe` (без сторонних зависимостей).
- 🌍 **Локализация** — добавлены переводы всех новых элементов на русский (`ru.txt`) и польский (`pl.txt`) языки.
- 🛡️ **Отключено автообновление с апстрима** — `general.updates` по умолчанию выключено, чтобы Smooth не перезаписал модифицированную сборку оригинальным релизом.
- 🚫 **Защита от «мёртвого» прокси** — при ошибке запуска `xray.exe` системный прокси Windows не включается, а причина выводится в уведомлении.

---

## 📸 Скриншоты

<!-- Сохрани скриншоты в docs/images/ и убери комментарии -->
<!--
| Остров на панели | Меню VPN | Меню Zapret |
| :---: | :---: | :---: |
| ![bar](docs/images/island.png) | ![vpn](docs/images/vpn-menu.png) | ![zapret](docs/images/zapret-menu.png) |
-->

---

## 🎮 Управление островом

| Кнопка | ЛКМ | ПКМ |
| :--- | :--- | :--- |
| **`🛡 VPN`** | Включить / отключить VPN | Выбор сервера, отключение, обновление подписки |
| **`⚡` (Zapret)** | Включить / отключить Zapret | Выбор стратегии (`ALT`…`ALT10`), запуск `service.bat` |
| **`✈ WS` (Telegram)** | Включить / отключить TG WS Proxy | Вкл/выкл, открыть в Telegram, копировать ссылку, настройки |

---

## 🚀 Быстрый старт (готовый `.exe`)

1. Скачайте последний `smooth.exe` со страницы [Releases](https://github.com/YOUR_USERNAME/smooth-bypass/releases) и запустите.
2. Откройте **Настройки → Обход** (ПКМ по панели → Настройки).
3. Нажмите **«Скачать»** рядом с нужными компонентами:
   - **Xray-core** — для VPN;
   - **Zapret** — автоматически скачается в `%LOCALAPPDATA%\Smooth\zapret` *(или нажмите **«Обзор…»**, чтобы указать свою папку)*;
   - **tg-ws-proxy-rs** — для Telegram WS Proxy.
4. Для **VPN** вставьте ссылку подписки (Happ JSON) и нажмите **«Обновить»**.
5. Для **Telegram** нажмите **«Открыть в Telegram»** — клиент сам предложит подключить локальный прокси.

> **SmartScreen и антивирус:** сборка не имеет цифровой подписи, поэтому при первом запуске Windows может показать предупреждение («Подробнее» → «Выполнить в любом случае»). Некоторые антивирусы также ложно реагируют на `WinDivert` / `winws2.exe` и `xray.exe` — при необходимости добавьте папку `%LOCALAPPDATA%\Smooth` в исключения.

---

## 🗂 Где хранятся данные и логи

Все данные находятся в `%LOCALAPPDATA%\Smooth\` *(можно открыть через **Настройки → Конфиденциальность → Открыть папку**)*:

```text
%LOCALAPPDATA%\Smooth\
├── config.toml            # Настройки Smooth, ссылка подписки, путь к Zapret, порт/секрет TG
├── vpn\
│   ├── xray.exe           # Xray-core v26.11.9
│   ├── subscription.json  # Кэш подписки
│   ├── active.json        # Активный конфиг сервера
│   └── xray.log           # Лог последнего запуска Xray
├── zapret\                # Установленная папка Zapret (если скачана через Smooth)
└── tg-ws-proxy\
    ├── tg-ws-proxy.exe    # tg-ws-proxy-rs
    └── tg-ws-proxy.log    # Лог Telegram WS Proxy
