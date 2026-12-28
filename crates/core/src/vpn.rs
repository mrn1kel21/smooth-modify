#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum VpnStatus {
    #[default]
    Off,
    Connecting,
    On,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerGroup {
    Smart,
    Bridge,
    Lte,
    Other,
}

impl ServerGroup {
    pub fn from_name(name: &str) -> Self {
        if name.contains("LTE") {
            Self::Lte
        } else if name.contains("BRIDGE") {
            Self::Bridge
        // Учитываем и латинскую M, и кириллическую М ("SМART")
        } else if name.contains("SMART") || name.contains("S\u{041C}ART") {
            Self::Smart
        } else {
            Self::Other
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Smart => "SMART",
            Self::Bridge => "BRIDGE",
            Self::Lte => "LTE",
            Self::Other => "Other",
        }
    }
}

#[derive(Debug, Clone)]
pub struct VpnServer {
    pub index: usize,
    pub name: String,
    pub group: ServerGroup,
    pub http_port: u16,
    /// Готовый JSON-объект для xray.exe (уже без "remarks" и "meta")
    pub xray_json: String,
}

pub fn parse_subscription(body: &str) -> Result<Vec<VpnServer>, &'static str> {
    let objs = split_top_level_objects(body);
    if objs.is_empty() {
        return Err("Subscription JSON contains no server objects");
    }

    let servers = objs
        .into_iter()
        .enumerate()
        .map(|(index, raw_obj)| {
            let fields = top_level_fields(raw_obj);
            let name = fields
                .iter()
                .find(|(k, _)| k == "remarks")
                .and_then(|(_, v)| v.trim().starts_with('"').then(|| unescape_json_string(v.trim())))
                .unwrap_or_else(|| format!("Server {}", index + 1));

            let http_port = fields
                .iter()
                .find(|(k, _)| k == "inbounds")
                .and_then(|(_, v)| find_http_port(v))
                .unwrap_or(10809);

            let group = ServerGroup::from_name(&name);
            let xray_json = rebuild_without_keys(&fields, &["remarks", "meta"]);

            VpnServer {
                index,
                name,
                group,
                http_port,
                xray_json,
            }
        })
        .collect();

    Ok(servers)
}

fn find_http_port(inbounds_raw: &str) -> Option<u16> {
    for obj in split_top_level_objects(inbounds_raw) {
        let fields = top_level_fields(obj);
        let is_http = fields.iter().any(|(k, v)| {
            k == "protocol" && v.trim().starts_with('"') && unescape_json_string(v.trim()) == "http"
        });
        if is_http {
            return fields
                .iter()
                .find(|(k, _)| k == "port")
                .and_then(|(_, v)| v.trim().parse::<u16>().ok());
        }
    }
    None
}

fn rebuild_without_keys(fields: &[(String, &str)], drop_keys: &[&str]) -> String {
    let mut out = String::from("{");
    let mut first = true;
    for (k, v) in fields {
        if drop_keys.contains(&k.as_str()) {
            continue;
        }
        if !first {
            out.push(',');
        }
        first = false;
        out.push('"');
        out.push_str(k);
        out.push_str("\":");
        out.push_str(v);
    }
    out.push('}');
    out
}

fn split_top_level_objects(input: &str) -> Vec<&str> {
    let bytes = input.as_bytes();
    let Some(arr_start) = bytes.iter().position(|&b| b == b'[') else {
        return Vec::new();
    };

    let mut out = Vec::new();
    let mut i = arr_start + 1;
    let mut depth = 0usize;
    let mut obj_start = 0usize;
    let mut in_str = false;
    let mut esc = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
        } else {
            match b {
                b'"' => in_str = true,
                b'{' => {
                    if depth == 0 {
                        obj_start = i;
                    }
                    depth += 1;
                }
                b'}' => {
                    if depth > 0 {
                        depth -= 1;
                        if depth == 0 {
                            out.push(&input[obj_start..=i]);
                        }
                    }
                }
                b']' if depth == 0 => break,
                _ => {}
            }
        }
        i += 1;
    }
    out
}

fn top_level_fields(obj: &str) -> Vec<(String, &str)> {
    let bytes = obj.as_bytes();
    let Some(start) = bytes.iter().position(|&b| b == b'{') else {
        return Vec::new();
    };

    let mut fields = Vec::new();
    let mut i = start + 1;

    while i < bytes.len() {
        i = skip_ws(bytes, i);
        if i >= bytes.len() || bytes[i] == b'}' {
            break;
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        if bytes[i] != b'"' {
            break;
        }
        let Some(key_end) = read_string_end(bytes, i) else {
            break;
        };
        let key = unescape_json_string(&obj[i..key_end]);
        i = skip_ws(bytes, key_end);
        if i >= bytes.len() || bytes[i] != b':' {
            break;
        }
        i = skip_ws(bytes, i + 1);
        let val_end = read_value_end(bytes, i);
        if val_end <= i {
            break;
        }
        fields.push((key, obj[i..val_end].trim()));
        i = val_end;
    }
    fields
}

fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn read_string_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start + 1;
    let mut esc = false;
    while i < bytes.len() {
        let b = bytes[i];
        if esc {
            esc = false;
        } else if b == b'\\' {
            esc = true;
        } else if b == b'"' {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

fn read_value_end(bytes: &[u8], start: usize) -> usize {
    if start >= bytes.len() {
        return start;
    }
    match bytes[start] {
        b'"' => read_string_end(bytes, start).unwrap_or(bytes.len()),
        b'{' | b'[' => {
            let mut i = start;
            let mut depth = 0usize;
            let mut in_str = false;
            let mut esc = false;
            while i < bytes.len() {
                let b = bytes[i];
                if in_str {
                    if esc {
                        esc = false;
                    } else if b == b'\\' {
                        esc = true;
                    } else if b == b'"' {
                        in_str = false;
                    }
                } else {
                    match b {
                        b'"' => in_str = true,
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            depth -= 1;
                            if depth == 0 {
                                return i + 1;
                            }
                        }
                        _ => {}
                    }
                }
                i += 1;
            }
            bytes.len()
        }
        _ => {
            let mut i = start;
            while i < bytes.len()
                && !bytes[i].is_ascii_whitespace()
                && bytes[i] != b','
                && bytes[i] != b'}'
                && bytes[i] != b']'
            {
                i += 1;
            }
            i
        }
    }
}

fn unescape_json_string(raw: &str) -> String {
    let s = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(raw);
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();

    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('/') => out.push('/'),
            Some('b') => out.push('\u{0008}'),
            Some('f') => out.push('\u{000C}'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('u') => {
                if let Some(code) = parse_hex4(&mut chars) {
                    if (0xD800..=0xDBFF).contains(&code) {
                        let clone = chars.clone();
                        if chars.next() == Some('\\') && chars.next() == Some('u') {
                            if let Some(low) = parse_hex4(&mut chars) {
                                if (0xDC00..=0xDFFF).contains(&low) {
                                    let cp = 0x10000
                                        + (((code as u32 - 0xD800) << 10)
                                            | (low as u32 - 0xDC00));
                                    if let Some(ch) = char::from_u32(cp) {
                                        out.push(ch);
                                        continue;
                                    }
                                }
                            }
                        } else {
                            chars = clone;
                        }
                    } else if let Some(ch) = char::from_u32(code as u32) {
                        out.push(ch);
                    }
                }
            }
            Some(other) => out.push(other),
            None => break,
        }
    }
    out
}

fn parse_hex4(chars: &mut std::str::Chars<'_>) -> Option<u16> {
    let mut val = 0u16;
    for _ in 0..4 {
        let d = chars.next()?.to_digit(16)? as u16;
        val = (val << 4) | d;
    }
    Some(val)
}

/// Вырезает ведущий эмодзи-флаг страны (`🇪🇺`, `🇳🇱`, ...), возвращая код `b"EU"` и чистое имя.
pub fn strip_flag(name: &str) -> (Option<[u8; 2]>, &str) {
    let mut chars = name.chars();
    let Some(a) = chars.next() else { return (None, name) };
    let Some(b) = chars.next() else { return (None, name) };
    let is_ri = |c: char| ('\u{1F1E6}'..='\u{1F1FF}').contains(&c);
    if is_ri(a) && is_ri(b) {
        let code = [
            (a as u32 - 0x1F1E6) as u8 + b'A',
            (b as u32 - 0x1F1E6) as u8 + b'A',
        ];
        (Some(code), chars.as_str().trim_start())
    } else {
        (None, name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_happ_json_and_strips_meta() {
        let sample = r#"[
          {
            "remarks": "\uD83C\uDDEA\uD83C\uDDFA SMART-Авто",
            "meta": { "serverDescription": "auto" },
            "inbounds": [
              { "protocol": "socks", "port": 10808 },
              { "protocol": "http", "port": 10809 }
            ],
            "outbounds": []
          },
          {
            "inbounds": [{ "protocol": "http", "port": 11809 }],
            "remarks": "🇸🇪 S\u041cART-Швеция [HYS2]"
          }
        ]"#;

        let servers = parse_subscription(sample).unwrap();
        assert_eq!(servers.len(), 2);
        assert_eq!(servers[0].group, ServerGroup::Smart);
        assert_eq!(servers[0].http_port, 10809);
        assert!(!servers[0].xray_json.contains("remarks"));
        assert!(!servers[0].xray_json.contains("meta"));
        assert_eq!(servers[1].group, ServerGroup::Smart);
        assert_eq!(servers[1].http_port, 11809);
    }
}