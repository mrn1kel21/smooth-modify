use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct TgProxyManager {
    work_dir: PathBuf,
    exe_path: PathBuf,
    child: Option<Child>,
}

impl TgProxyManager {
    pub fn new(work_dir: impl AsRef<Path>) -> Self {
        let work_dir = work_dir.as_ref().to_path_buf();
        let exe_path = work_dir.join("tg-ws-proxy.exe");
        Self { work_dir, exe_path, child: None }
    }

    pub fn has_exe(&self) -> bool {
        self.exe_path.exists()
    }

    pub fn is_running(&mut self) -> bool {
        if let Some(child) = &mut self.child {
            match child.try_wait() {
                Ok(None) => return true,
                _ => self.child = None,
            }
        }
        false
    }

    pub fn start(&mut self, port: u16, secret: &str, default_domains: bool) -> Result<(), String> {
        self.stop();

        if !self.exe_path.exists() {
            return Err("tg-ws-proxy.exe не найден".into());
        }
        fs::create_dir_all(&self.work_dir).map_err(|e| e.to_string())?;
        let log_path = self.work_dir.join("tg-ws-proxy.log");
        let _ = fs::remove_file(&log_path);

        let mut cmd = Command::new(&self.exe_path);
        cmd.current_dir(&self.work_dir)
            .args([
                "--host",
                "127.0.0.1",
                "--port",
                &port.to_string(),
                "--secret",
                secret,
                "--log-file",
            ])
            .arg(&log_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);

        if default_domains {
            cmd.args([
                "--default-domains",
                "--dc-ip",
                "2:149.154.167.220",
                "--dc-ip",
                "4:149.154.167.220",
                "--pinned-upstream",
                "ws,cfproxy,tcp",
            ]);
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start tg-ws-proxy.exe: {e}"))?;

        std::thread::sleep(std::time::Duration::from_millis(200));
        if let Ok(Some(status)) = child.try_wait() {
            let msg = fs::read_to_string(&log_path)
                .ok()
                .and_then(|t| t.lines().rev().find(|l| !l.trim().is_empty()).map(str::to_string))
                .unwrap_or_else(|| format!("tg-ws-proxy.exe exited with {status}"));
            return Err(msg);
        }

        self.child = Some(child);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for TgProxyManager {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Скачивает и распаковывает последний valnesfjord/tg-ws-proxy-rs для Windows x64 (вызывать в фоновом потоке!).
pub fn install_latest(work_dir: &Path) -> Result<(), String> {
    const API: &str = "https://api.github.com/repos/valnesfjord/tg-ws-proxy-rs/releases/latest";

    fs::create_dir_all(work_dir).map_err(|e| format!("Не создана папка tg-ws-proxy: {e}"))?;

    let meta = Command::new("curl.exe")
        .args(["-fsSL", "-A", "Smooth/1.0", "--max-time", "30", API])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("curl.exe failed: {e}"))?;
    if !meta.status.success() {
        return Err(format!("Не удалось проверить релиз TG WS (curl exit {})", meta.status));
    }

    let json = String::from_utf8_lossy(&meta.stdout);
    let url = find_windows_zip_url(&json)
        .ok_or_else(|| "В релизе tg-ws-proxy-rs не найден x86_64-pc-windows-gnu.zip".to_string())?;

    let zip_path = work_dir.join("tg-ws-proxy-download.zip");
    let tmp_dir = work_dir.join("tg-extract-tmp");
    let _ = fs::remove_file(&zip_path);
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Не создана временная папка: {e}"))?;

    let dl = Command::new("curl.exe")
        .args(["-fsSL", "--retry", "2", "--max-time", "180", "-o"])
        .arg(&zip_path)
        .arg(&url)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("curl.exe failed: {e}"))?;
    if !dl.success() {
        let _ = fs::remove_file(&zip_path);
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!("Ошибка загрузки TG WS (curl exit {dl})"));
    }

    let ex = Command::new("tar.exe")
        .arg("-xf")
        .arg(&zip_path)
        .arg("-C")
        .arg(&tmp_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("tar.exe failed: {e}"))?;
    let _ = fs::remove_file(&zip_path);

    if !ex.success() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!("Ошибка распаковки TG WS (tar exit {ex})"));
    }

    let Some(exe) = find_tg_exe(&tmp_dir) else {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err("В архиве не найден tg-ws-proxy.exe".into());
    };

    let dest = work_dir.join("tg-ws-proxy.exe");
    fs::copy(&exe, &dest).map_err(|e| {
        let _ = fs::remove_dir_all(&tmp_dir);
        format!("Не удалось скопировать tg-ws-proxy.exe: {e}")
    })?;
    let _ = fs::remove_dir_all(&tmp_dir);
    Ok(())
}

fn find_windows_zip_url(json: &str) -> Option<String> {
    let mut rest = json;
    while let Some(pos) = rest.find("\"browser_download_url\"") {
        rest = &rest[pos + "\"browser_download_url\"".len()..];
        let after_colon = rest.trim_start().strip_prefix(':')?.trim_start();
        let inside = after_colon.strip_prefix('"')?;
        let end = inside.find('"')?;
        let url = &inside[..end];
        let low = url.to_ascii_lowercase();
        if low.contains("x86_64-pc-windows-gnu") && low.ends_with(".zip") {
            return Some(url.to_string());
        }
        rest = &inside[end + 1..];
    }
    None
}

fn find_tg_exe(dir: &Path) -> Option<PathBuf> {
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        if p.is_file() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
            if name.starts_with("tg-ws-proxy") && name.ends_with(".exe") {
                return Some(p);
            }
        } else if p.is_dir() {
            if let Some(found) = find_tg_exe(&p) {
                return Some(found);
            }
        }
    }
    None
}