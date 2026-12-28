//! Right-click menus.
use crate::search;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_core::removal::{self, Remove};
use smooth_core::stash::StashKind;

struct Item {
    glyph: char,
    label: String,
    act: Act,
    bad: bool,
    flag: Option<[u8; 2]>,
    checked: bool,
}
const ROW: f32 = 34.0;
const GAP: f32 = 9.0;
const VPN_HEAD: f32 = 26.0;
const VPN_LIST_MAX_H: f32 = 340.0;
/// Marks a line that only says something.
const QUESTION: char = ' ';

/// Names what the uninstaller belongs to, which may be more than the app that was clicked.
pub fn question(st: &State, id: &str) -> String {
    let name = match st.app(id).map(|a| &a.remove) {
        Some(Remove::Entry(e)) => removal::title(&st.app_name(id), e),
        _ => st.app_name(id),
    };
    tr("Uninstall {}?").replace("{}", &name)
}

fn items(st: &State, monitor: isize, m: &Menu) -> Vec<Option<Item>> {
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false, flag: None, checked: false });
    let bad = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: true, flag: None, checked: false });
    match m {
        Menu::App(id) => {
            let t = st.tasks.iter().find(|t| t.id == *id);
            let windows = st.windows_on(id, monitor).len();
            let open = windows > 0;
            let game = id.starts_with("steam:");
            let mut v = vec![];
            if open && !game {
                v.push(i(g::ADD, tr("New window"), Act::NewWindow(id.clone())));
            } else if !open {
                v.push(i(g::WINDOW, tr("Open"), Act::Launch(id.clone())));
            }
            if !game {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend(search::place(st, id).map(|(glyph, label, act)| i(glyph, label, act)));
            if windows > 1 {
                // The way to them without a mouse to hover with.
                v.push(i(g::APPS, tr("All windows"), Act::Windows(id.clone())));
            }
            v.push(None);
            v.push(if t.is_some_and(|t| t.pinned) { i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())) } else { i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())) });
            v.push(if st.cfg.bar.icons.contains_key(id) { i(g::RESTART, tr("Original icon"), Act::ResetIcon(id.clone())) } else { i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(id.clone())) });
            v.push(i(g::HIDE, tr("Hide from the bar"), Act::HideApp(id.clone())));
            if open {
                v.push(None);
                v.push(i(g::CLOSE, if windows > 1 { tr("Close all windows") } else { tr("Close") }, Act::CloseApp(id.clone())));
                // Explorer is also the desktop.
                if !id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) {
                    v.push(bad(g::STOP, tr("End task"), Act::EndTask(id.clone())));
                }
            }
            v
        }
        Menu::StartApp(id) => {
            let [run, pins, gone] = search::with_app(st, id);
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            v.extend(run.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            v.push(None);
            v.extend(pins.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            if !gone.is_empty() {
                v.push(None);
                v.extend(gone.into_iter().map(|(glyph, label, act)| bad(glyph, label, act)));
            }
            v
        }
        Menu::Uninstall(id) => {
            // The question comes first, right under the pointer, so a second click hits nothing.
            let first = Item { glyph: QUESTION, label: question(st, id), act: Act::None, bad: false, flag: None, checked: false };
            vec![Some(first), None, bad(g::DELETE, tr("Uninstall"), Act::Uninstall(id.clone())), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::File(path) => {
            vec![i(g::WINDOW, tr("Open"), Act::Url(path.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), i(g::COPY, tr("Copy the path"), Act::Copy(path.clone()))]
        }
        Menu::Bar => {
            let mut v = vec![];
            if st.update.newer().is_some() {
                v = vec![i(g::DOWNLOAD, tr("Update Smooth"), Act::Open(What::Update)), None];
            }
            v.extend([
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))),
                i(g::APPS, tr("What is on the bar"), Act::Open(What::Settings(Page::Bar))),
                None,
                i(g::SPEED, tr("Task Manager"), Act::Url("taskmgr.exe".into())),
                i(g::RESTART, tr("Restart Explorer"), Act::RestartExplorer),
                None,
                i(g::CLOSE, tr("Quit"), Act::Quit),
            ]);
            v
        }
        Menu::Power => vec![
            i(g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
            i(g::MOON, tr("Sleep"), Act::Session(Session::Sleep)),
            i(g::SIGN_OUT, tr("Sign out"), Act::Session(Session::SignOut)),
            None,
            i(g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
            i(g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
        ],
        Menu::Tray(pid, key) => {
            let (glyph, label) = if st.cfg.bar.tray_pins.contains(key) { (g::UNPIN, tr("Unpin from the bar")) } else { (g::PIN, tr("Pin to the bar")) };
            let mut rows = vec![i(glyph, label, super::quick::toggle_pin(key.clone()))];
            if let Some(pid) = pid {
                rows.push(bad(g::STOP, tr("End task"), Act::EndProcess(*pid)));
            }
            rows
        }
        Menu::Stash(id) => {
            let Some(x) = st.stash.items.iter().find(|i| i.id == *id) else { return vec![] };
            let mut v = vec![
                i(g::PASTE, tr("Paste"), Act::Paste(*id)),
                i(g::COPY, tr("Copy"), Act::StashCopy(*id)),
                i(if x.pinned { g::UNPIN } else { g::PIN }, if x.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(*id)),
                None,
            ];
            match &x.kind {
                StashKind::Files(f) => {
                    if let Some(f) = f.first() {
                        v.push(i(g::WINDOW, tr("Open"), Act::Url(f.clone())));
                        v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())));
                    }
                }
                StashKind::Text(_) if x.link().is_some() => v.extend(x.link().map(|l| i(g::GLOBE, tr("Open link"), Act::Url(l.into())))),
                StashKind::Image(p) => {
                    v.extend([i(g::WINDOW, tr("Open"), Act::Url(p.clone())), i(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))])
                }
                _ => {}
            }
            if v.last().is_some_and(|l| l.is_some()) {
                v.push(None);
            }
            v.push(bad(g::DELETE, tr("Delete"), Act::StashDelete(*id)));
            v
        }
        Menu::Vpn | Menu::VpnGroup(..) | Menu::Zapret => vec![],
        Menu::TgProxy => {
            use smooth_core::tg::TgStatus;
            let on = st.tg.status == TgStatus::On;
            vec![
                if on {
                    bad(g::STOP, tr("Disable TG WS"), Act::TgToggle)
                } else {
                    i(g::PLAY, tr("Enable TG WS"), Act::TgToggle)
                },
                None,
                i(g::SEND, tr("Open in Telegram"), Act::TgOpen),
                i(g::COPY, tr("Copy proxy link"), Act::TgCopyLink),
                None,
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::Bypass))),
            ]
        }
    }
}

enum VpnRow {
    Header(String),
    Server { idx: usize, name: String, flag: Option<[u8; 2]>, checked: bool },
}

fn vpn_rows(st: &State) -> Vec<VpnRow> {
    use smooth_core::vpn::ServerGroup;
    let mut rows = Vec::new();
    for grp in [ServerGroup::Smart, ServerGroup::Bridge, ServerGroup::Lte, ServerGroup::Other] {
        let list: Vec<_> = st.vpn.servers.iter().filter(|s| s.2 == grp).collect();
        if list.is_empty() {
            continue;
        }
        rows.push(VpnRow::Header(format!("{} ({})", grp.label(), list.len())));
        for (idx, name, _) in list {
            let (flag, clean) = smooth_core::vpn::strip_flag(name);
            rows.push(VpnRow::Server {
                idx: *idx,
                name: clean.into(),
                flag,
                checked: st.vpn.active == Some(*idx),
            });
        }
    }
    rows
}

fn vpn_rows_height(rows: &[VpnRow]) -> f32 {
    rows.iter()
        .map(|r| match r {
            VpnRow::Header(_) => VPN_HEAD,
            VpnRow::Server { .. } => ROW,
        })
        .sum()
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, m: &Menu) -> (f32, f32) {
    if matches!(m, Menu::Zapret) {
        let max_label = st
            .zapret
            .configs
            .iter()
            .map(|(_, name)| sh.measure(name, 13.0, 400, None).0)
            .fold(170.0_f32, f32::max)
            .min(320.0);
        let list_h = (st.zapret.configs.len() as f32 * ROW).min(VPN_LIST_MAX_H);
        return (max_label.ceil() + 104.0, 14.0 + 2.0 * (ROW + GAP) + list_h);
    }
    if matches!(m, Menu::Vpn) {
        let rows = vpn_rows(st);
        let max_label = rows
            .iter()
            .filter_map(|r| match r {
                VpnRow::Server { name, .. } => Some(sh.measure(name, 13.0, 400, None).0),
                VpnRow::Header(_) => None,
            })
            .fold(160.0_f32, f32::max)
            .min(320.0);
        let list_h = vpn_rows_height(&rows).min(VPN_LIST_MAX_H);
        return (max_label.ceil() + 104.0, 14.0 + 2.0 * (ROW + GAP) + list_h);
    }
    let v = items(st, ctx.monitor, m);
    let w = v.iter().flatten().map(|i| sh.measure(&i.label, 13.0, if i.glyph == QUESTION { 600 } else { 400 }, None).0 - if i.glyph == QUESTION { 28.0 } else { 0.0 });
    let w = w.fold(120.0, f32::max).min(320.0);
    let extra = if v.iter().flatten().any(|i| i.checked) { 24.0 } else { 0.0 };
    (w.ceil() + 68.0 + extra, v.iter().map(|i| if i.is_some() { ROW } else { GAP }).sum::<f32>() + 14.0)
}

pub fn draw(ui: &mut Ui, m: &Menu) {
    if matches!(m, Menu::Zapret) {
        use smooth_core::zapret::ZapretStatus;
        let c = ui.c;
        let mut a = ui.p.area().inset(7.0, 7.0);

        // Верх: Включить / Отключить Zapret
        let top = a.cut_top(ROW);
        let (gl, label, bad) = if ui.st.zapret.status == ZapretStatus::On {
            (g::STOP, "Отключить Zapret", true)
        } else {
            (g::PLAY, "Включить Zapret", false)
        };
        ui.spot(top, label, 11.0, Act::ZapretToggle);
        let mut q = top.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(16.0), 14.0, if bad { c.bad } else { c.dim });
        q.cut_left(12.0);
        ui.text(label, q, 13.0, 400, if bad { c.bad } else { c.text });

        let sep = a.cut_top(GAP);
        ui.p.fill(rect(sep.x + 8.0, sep.cy() - 0.5, sep.w - 16.0, 1.0), 0.0, c.line);

        // Низ: Настройки (service.bat)
        let bot = a.cut_bottom(ROW);
        ui.spot(bot, "Настройки", 11.0, Act::ZapretSettings);
        let mut q = bot.inset(11.0, 0.0);
        ui.p.icon(g::SETTINGS, q.cut_left(16.0), 14.0, c.dim);
        q.cut_left(12.0);
        ui.text("Настройки", q, 13.0, 400, c.text);

        let sep2 = a.cut_bottom(GAP);
        ui.p.fill(rect(sep2.x + 8.0, sep2.cy() - 0.5, sep2.w - 16.0, 1.0), 0.0, c.line);

        // Середина: скроллируемый список конфигов
        let total = ui.st.zapret.configs.len() as f32 * ROW;
        ui.out.body = Some((a, total));
        return;
    }

    if matches!(m, Menu::Vpn) {
        use smooth_core::vpn::VpnStatus;
        let c = ui.c;
        let mut a = ui.p.area().inset(7.0, 7.0);

        // Закреплённый верх: Включить / Отключить VPN
        let top = a.cut_top(ROW);
        let (gl, label, bad) = if ui.st.vpn.status == VpnStatus::On {
            (g::STOP, "Отключить VPN", true)
        } else {
            (g::PLAY, "Включить VPN", false)
        };
        ui.spot(top, label, 11.0, Act::VpnToggle);
        let mut q = top.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(16.0), 14.0, if bad { c.bad } else { c.dim });
        q.cut_left(12.0);
        ui.text(label, q, 13.0, 400, if bad { c.bad } else { c.text });

        let sep = a.cut_top(GAP);
        ui.p.fill(rect(sep.x + 8.0, sep.cy() - 0.5, sep.w - 16.0, 1.0), 0.0, c.line);

        // Закреплённый низ: Обновить подписку
        let bot = a.cut_bottom(ROW);
        ui.spot(bot, "Обновить подписку", 11.0, Act::VpnRefresh);
        let mut q = bot.inset(11.0, 0.0);
        ui.p.icon(g::RESTART, q.cut_left(16.0), 14.0, c.dim);
        q.cut_left(12.0);
        ui.text("Обновить подписку", q, 13.0, 400, c.text);

        let sep2 = a.cut_bottom(GAP);
        ui.p.fill(rect(sep2.x + 8.0, sep2.cy() - 0.5, sep2.w - 16.0, 1.0), 0.0, c.line);

        // Середина: единый скроллируемый список всех серверов
        let total = vpn_rows_height(&vpn_rows(ui.st));
        ui.out.body = Some((a, total));
        return;
    }

    let c = ui.c;
    let mut a = ui.p.area().inset(7.0, 7.0);
    for i in items(ui.st, ui.ctx.monitor, m) {
        let Some(i) = i else {
            let r = a.cut_top(GAP);
            ui.p.fill(rect(r.x + 8.0, r.cy() - 0.5, r.w - 16.0, 1.0), 0.0, c.line);
            continue;
        };
        let r = a.cut_top(ROW);
        if i.glyph == QUESTION {
            ui.text(&i.label, r.inset(11.0, 0.0), 13.0, 600, c.text);
            continue;
        }
        ui.spot(r, &i.label, 11.0, i.act);
        let mut q = r.inset(11.0, 0.0);
        let col = if i.bad { c.bad } else { c.text };
        if let Some(code) = i.flag {
            draw_flag(ui, rect(q.x, q.cy() - 6.0, 18.0, 12.0), code);
            q.cut_left(18.0);
            q.cut_left(10.0);
        } else {
            ui.p.icon(i.glyph, q.cut_left(16.0), 14.0, if i.bad { c.bad } else { c.dim });
            q.cut_left(12.0);
        }
        if i.checked {
            ui.p.icon(g::CHECK, q.cut_right(16.0), 13.0, c.accent);
            q.cut_right(6.0);
        }
        ui.text(&i.label, q, 13.0, 400, col);
    }
}

pub fn body(ui: &mut Ui, m: &Menu) {
    if matches!(m, Menu::Zapret) {
        let c = ui.c;
        let mut a = ui.p.area();
        a.cut_right(10.0);

        for (idx, name) in &ui.st.zapret.configs {
            let r = a.cut_top(ROW);
            ui.spot(r, name, 11.0, Act::ZapretPick(*idx));
            let mut q = r.inset(11.0, 0.0);
            ui.p.icon(g::BOLT, q.cut_left(16.0), 14.0, c.dim);
            q.cut_left(12.0);
            if ui.st.zapret.active == Some(*idx) {
                ui.p.icon(g::CHECK, q.cut_right(16.0), 13.0, c.accent);
                q.cut_right(6.0);
            }
            ui.text(name, q, 13.0, 400, c.text);
        }
        return;
    }

    if !matches!(m, Menu::Vpn) {
        return;
    }
    let c = ui.c;
    let mut a = ui.p.area();
    // Оставляем 10px справа под тонкий скроллбар, чтобы не налезал на галочку
    a.cut_right(10.0);

    for row in vpn_rows(ui.st) {
        match row {
            VpnRow::Header(title) => {
                let r = a.cut_top(VPN_HEAD);
                ui.text(&title, r.inset(11.0, 0.0), 11.5, 600, c.dim);
            }
            VpnRow::Server { idx, name, flag, checked } => {
                let r = a.cut_top(ROW);
                ui.spot(r, &name, 11.0, Act::VpnPick(idx));
                let mut q = r.inset(11.0, 0.0);
                if let Some(code) = flag {
                    draw_flag(ui, rect(q.x, q.cy() - 6.0, 18.0, 12.0), code);
                    q.cut_left(18.0);
                    q.cut_left(10.0);
                } else {
                    ui.p.icon(g::GLOBE, q.cut_left(16.0), 14.0, c.dim);
                    q.cut_left(12.0);
                }
                if checked {
                    ui.p.icon(g::CHECK, q.cut_right(16.0), 13.0, c.accent);
                    q.cut_right(6.0);
                }
                ui.text(&name, q, 13.0, 400, c.text);
            }
        }
    }
}

pub fn draw_flag(ui: &mut Ui, r: smooth_core::Rect, code: [u8; 2]) {
    use smooth_core::color::rgb;
    let p = &ui.p;
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);

    match &code {
        b"EU" => {
            p.fill(r, 0.0, rgb(0x003399));
            for k in 0..8 {
                let a = (k as f32) * std::f32::consts::TAU / 8.0;
                p.circle(r.cx() + a.cos() * 3.6, r.cy() + a.sin() * 3.6, 0.85, rgb(0xFFCC00));
            }
        }
        b"NL" => {
            let s = h / 3.0;
            p.fill(rect(x, y, w, s), 0.0, rgb(0xAE1C28));
            p.fill(rect(x, y + s, w, s), 0.0, rgb(0xFFFFFF));
            p.fill(rect(x, y + 2.0 * s, w, s), 0.0, rgb(0x21468B));
        }
        b"RU" => {
            let s = h / 3.0;
            p.fill(rect(x, y, w, s), 0.0, rgb(0xFFFFFF));
            p.fill(rect(x, y + s, w, s), 0.0, rgb(0x0039A6));
            p.fill(rect(x, y + 2.0 * s, w, s), 0.0, rgb(0xD52B1E));
        }
        b"DE" => {
            let s = h / 3.0;
            p.fill(rect(x, y, w, s), 0.0, rgb(0x1B1B1B));
            p.fill(rect(x, y + s, w, s), 0.0, rgb(0xDD0000));
            p.fill(rect(x, y + 2.0 * s, w, s), 0.0, rgb(0xFFCE00));
        }
        b"SE" => {
            p.fill(r, 0.0, rgb(0x006AA7));
            p.fill(rect(x + 5.0, y, 2.4, h), 0.0, rgb(0xFECC00));
            p.fill(rect(x, y + 4.8, w, 2.4), 0.0, rgb(0xFECC00));
        }
        b"CZ" => {
            p.fill(rect(x, y, w, h / 2.0), 0.0, rgb(0xFFFFFF));
            p.fill(rect(x, y + h / 2.0, w, h / 2.0), 0.0, rgb(0xD7141A));
            for step in 0..6 {
                let fh = 2.0;
                let top = y + step as f32;
                let bot = y + h - step as f32 - fh;
                let tw = ((step + 1) as f32) * (w * 0.45 / 6.0);
                p.fill(rect(x, top, tw, fh), 0.0, rgb(0x11457E));
                p.fill(rect(x, bot, tw, fh), 0.0, rgb(0x11457E));
            }
        }
        b"LV" => {
            p.fill(r, 0.0, rgb(0x9E3039));
            p.fill(rect(x, y + h * 0.4, w, h * 0.2), 0.0, rgb(0xFFFFFF));
        }
        b"GB" => {
            p.fill(r, 0.0, rgb(0x012169));
            p.fill(rect(x + w * 0.5 - 1.8, y, 3.6, h), 0.0, rgb(0xFFFFFF));
            p.fill(rect(x, y + h * 0.5 - 1.8, w, 3.6), 0.0, rgb(0xFFFFFF));
            p.fill(rect(x + w * 0.5 - 1.0, y, 2.0, h), 0.0, rgb(0xC8102E));
            p.fill(rect(x, y + h * 0.5 - 1.0, w, 2.0), 0.0, rgb(0xC8102E));
        }
        b"CA" => {
            p.fill(rect(x, y, 4.5, h), 0.0, rgb(0xD80621));
            p.fill(rect(x + 4.5, y, 9.0, h), 0.0, rgb(0xFFFFFF));
            p.fill(rect(x + 13.5, y, 4.5, h), 0.0, rgb(0xD80621));
            p.circle(r.cx(), r.cy(), 2.0, rgb(0xD80621));
        }
        b"FR" => {
            let s = w / 3.0;
            p.fill(rect(x, y, s, h), 0.0, rgb(0x0055A4));
            p.fill(rect(x + s, y, s, h), 0.0, rgb(0xFFFFFF));
            p.fill(rect(x + 2.0 * s, y, s, h), 0.0, rgb(0xEF4135));
        }
        b"US" => {
            p.fill(r, 0.0, rgb(0xFFFFFF));
            for k in 0..4 {
                p.fill(rect(x, y + k as f32 * 3.2, w, 1.6), 0.0, rgb(0xB22234));
            }
            p.fill(rect(x, y, w * 0.45, h * 0.55), 0.0, rgb(0x3C3B6E));
        }
        b"KZ" => {
            p.fill(r, 0.0, rgb(0x00AFCA));
            p.fill(rect(x + 1.2, y + 1.0, 1.1, h - 2.0), 0.0, rgb(0xFEC50C));
            p.circle(r.cx() + 0.8, r.cy(), 2.6, rgb(0xFEC50C));
        }
        _ => {
            p.icon(g::GLOBE, r, 13.0, ui.c.dim);
            return;
        }
    }
    p.stroke(r, 0.0, 0.7, ui.c.line);
}