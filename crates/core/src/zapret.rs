use std::path::Path;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ZapretStatus {
    #[default]
    Off,
    On,
}

#[derive(Debug, Clone)]
pub struct ZapretConfig {
    pub index: usize,
    pub label: String,
    pub file_name: String,
}

/// `"general (ALT2).bat"` -> `"ALT2"`, `"general.bat"` -> `"general"`
pub fn clean_bat_label(file_name: &str) -> String {
    let stem = file_name
        .strip_suffix(".bat")
        .or_else(|| file_name.strip_suffix(".BAT"))
        .unwrap_or(file_name);
    if let Some(inner) = stem.strip_prefix("general (").and_then(|s| s.strip_suffix(')')) {
        inner.to_string()
    } else {
        stem.to_string()
    }
}

/// Натуральное сравнение строк, чтобы ALT2 шёл перед ALT10.
pub fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (mut ia, mut ib) = (a.as_bytes(), b.as_bytes());
    while !ia.is_empty() && !ib.is_empty() {
        if ia[0].is_ascii_digit() && ib[0].is_ascii_digit() {
            let na_len = ia.iter().take_while(|c| c.is_ascii_digit()).count();
            let nb_len = ib.iter().take_while(|c| c.is_ascii_digit()).count();
            let na: u64 = std::str::from_utf8(&ia[..na_len]).unwrap_or("0").parse().unwrap_or(0);
            let nb: u64 = std::str::from_utf8(&ib[..nb_len]).unwrap_or("0").parse().unwrap_or(0);
            match na.cmp(&nb) {
                std::cmp::Ordering::Equal => {
                    ia = &ia[na_len..];
                    ib = &ib[nb_len..];
                }
                ord => return ord,
            }
        } else {
            let ca = ia[0].to_ascii_lowercase();
            let cb = ib[0].to_ascii_lowercase();
            match ca.cmp(&cb) {
                std::cmp::Ordering::Equal => {
                    ia = &ia[1..];
                    ib = &ib[1..];
                }
                ord => return ord,
            }
        }
    }
    ia.len().cmp(&ib.len())
}

struct Vars {
    game_filter: String,
    game_filter_tcp: String,
    game_filter_udp: String,
    youtube_ws_options: String,
    youtube_ws_profile: String,
}

fn load_vars(dir: &Path) -> Vars {
    // 1. game_filter.enabled
    let mut mode = String::from("disabled");
    let mut tcp_range = String::from("1024-65535");
    let mut udp_range = String::from("1024-65535");
    if let Ok(text) = std::fs::read_to_string(dir.join("utils").join("game_filter.enabled")) {
        for line in text.lines() {
            let line = line.trim();
            let Some((k, v)) = line.split_once('=') else { continue };
            let k = k.trim();
            let v = v.trim();
            if k.eq_ignore_ascii_case("mode") {
                mode = v.to_string();
            } else if k.eq_ignore_ascii_case("all") {
                mode = "all".into();
            } else if k.eq_ignore_ascii_case("udp") {
                if v.is_empty() {
                    mode = "udp".into();
                } else if is_valid_port_range(v) {
                    udp_range = v.into();
                }
            } else if k.eq_ignore_ascii_case("tcp") {
                if v.is_empty() {
                    mode = "tcp".into();
                } else if is_valid_port_range(v) {
                    tcp_range = v.into();
                }
            }
        }
    }

    let (gf, gf_tcp, gf_udp) = if mode.eq_ignore_ascii_case("all") {
        (tcp_range.clone(), tcp_range, udp_range)
    } else if mode.eq_ignore_ascii_case("tcp") {
        (tcp_range.clone(), tcp_range, "12".into())
    } else if mode.eq_ignore_ascii_case("udp") {
        (udp_range.clone(), "12".into(), udp_range)
    } else {
        ("12".into(), "12".into(), "12".into())
    };

    // 2. youtube_ws.enabled (по умолчанию ws-disorder, как в service.bat)
    let mut ws_mode = String::from("ws-disorder");
    if let Ok(text) = std::fs::read_to_string(dir.join("utils").join("youtube_ws.enabled")) {
        for line in text.lines() {
            let line = line.trim();
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case("mode") && !v.trim().is_empty() {
                    ws_mode = v.trim().to_ascii_lowercase();
                }
            }
        }
    }

    let (ws_opts, ws_prof) = if ws_mode == "disabled" {
        (String::new(), String::new())
    } else {
        let (actions, extra) = if ws_mode == "ws-fake" {
            (
                "--lua-desync=fake:blob=gz:tcp_seq=-10000:tcp_ack=-66000:ip_id=zero:repeats=5 --lua-desync=multidisorder:pos=1,midsld:ip_id=zero",
                " --blob=gz:0x00000000",
            )
        } else {
            (
                "--lua-desync=multidisorder:pos=1,midsld-1:ip_id=zero",
                "",
            )
        };
        let opts = format!(
            r#"--wf-tcp-empty=1 --ipcache-hostname=1 --lua-init=@"..\lua\wssize-compensate.lua" --lua-init=@"..\lua\wssize-retry.lua"{extra}"#
        );
        let prof = format!(
            "--name=GooglevideoWS --filter-tcp=443 --hostlist-domains=googlevideo.com --payload=all --in-range=-s1 --lua-desync=wssize_first_retry --lua-desync=wssize_compensate --in-range=x --lua-desync=wssize:wsize=1:scale=1 --payload=tls_client_hello {actions} --new"
        );
        (opts, prof)
    };

    Vars {
        game_filter: gf,
        game_filter_tcp: gf_tcp,
        game_filter_udp: gf_udp,
        youtube_ws_options: ws_opts,
        youtube_ws_profile: ws_prof,
    }
}

fn is_valid_port_range(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'-' || b == b',')
}

/// Извлекает аргументы `winws2.exe` из выбранного `general*.bat`.
pub fn extract_winws2_args(dir: &Path, bat_content: &str) -> Result<Vec<String>, String> {
    let mut joined = String::new();
    let mut capturing = false;
    let mut expect_next = false;

    for raw_line in bat_content.lines() {
        let trimmed = raw_line.trim();
        if !capturing {
            let Some(pos) = trimmed.find("winws2.exe") else { continue };
            capturing = true;
            let mut rest = &trimmed[pos + "winws2.exe".len()..];
            rest = rest.trim_start_matches('"').trim_start();
            if let Some(without_caret) = rest.strip_suffix('^') {
                joined.push_str(without_caret.trim_end());
                joined.push(' ');
                expect_next = true;
            } else {
                joined.push_str(rest);
                break;
            }
        } else if expect_next {
            if trimmed.is_empty() {
                continue;
            }
            if let Some(without_caret) = trimmed.strip_suffix('^') {
                joined.push_str(without_caret.trim_end());
                joined.push(' ');
            } else {
                joined.push_str(trimmed);
                break;
            }
        }
    }

    if joined.trim().is_empty() {
        return Err("В выбранном .bat не найдена команда winws2.exe".into());
    }

    let mut base = dir.to_string_lossy().to_string();
    if !base.ends_with('\\') && !base.ends_with('/') {
        base.push('\\');
    }
    let vars = load_vars(dir);

    let expanded = joined
        .replace("%~dp0", &base)
        .replace("%BIN%", &format!("{base}bin\\"))
        .replace("%LISTS%", &format!("{base}lists\\"))
        .replace("%LUA%", &format!("{base}lua\\"))
        .replace("%GameFilter%", &vars.game_filter)
        .replace("%GameFilterTCP%", &vars.game_filter_tcp)
        .replace("%GameFilterUDP%", &vars.game_filter_udp)
        .replace("%YoutubeWSOptions%", &vars.youtube_ws_options)
        .replace("%YoutubeWSProfile%", &vars.youtube_ws_profile);

    Ok(split_args(&expanded))
}

fn split_args(s: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has_token = false;

    for ch in s.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                has_token = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if has_token {
                    args.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            c => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        args.push(cur);
    }
    args
}