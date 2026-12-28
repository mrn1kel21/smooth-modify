#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TgStatus {
    #[default]
    Off,
    On,
}

/// Нормализует секрет к 32 hex-символам в нижнем регистре (допускает префикс `dd`).
pub fn normalize_secret(raw: &str) -> Option<String> {
    let s = raw.trim().to_ascii_lowercase();
    let hex = if s.len() == 34 && s.starts_with("dd") { &s[2..] } else { s.as_str() };
    (hex.len() == 32 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_string())
}

/// Генерирует случайный 32-hex секрет без внешних зависимостей.
pub fn generate_secret() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0u128, |d| d.as_nanos());
    let pid = std::process::id() as u64;

    let mut h1 = RandomState::new().build_hasher();
    h1.write_u128(nanos);
    h1.write_u64(pid);
    let a = h1.finish();

    let mut h2 = RandomState::new().build_hasher();
    h2.write_u128(nanos.rotate_left(17));
    h2.write_u64(a ^ 0x9e37_79b9_7f4a_7c15);
    let b = h2.finish();

    format!("{a:016x}{b:016x}")
}

/// Ссылка для быстрого подключения в Telegram Desktop.
pub fn tg_link(port: u16, secret: &str) -> String {
    let clean = normalize_secret(secret).unwrap_or_default();
    format!("tg://proxy?server=127.0.0.1&port={port}&secret=dd{clean}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_and_link() {
        let s = generate_secret();
        assert_eq!(s.len(), 32);
        assert_eq!(normalize_secret(&format!("DD{}", s.to_uppercase())), Some(s.clone()));
        assert_eq!(tg_link(1443, &s), format!("tg://proxy?server=127.0.0.1&port=1443&secret=dd{s}"));
    }
}