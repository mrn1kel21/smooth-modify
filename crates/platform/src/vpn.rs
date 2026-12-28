use smooth_core::vpn::{parse_subscription, VpnServer};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct VpnManager {
    work_dir: PathBuf,
    xray_path: PathBuf,
    child: Option<Child>,
    proxy_enabled: bool,
    pub servers: Vec<VpnServer>,
    pub active_index: Option<usize>,
}

impl VpnManager {
    pub fn new(work_dir: impl AsRef<Path>) -> Self {
        let work_dir = work_dir.as_ref().to_path_buf();
        let xray_path = work_dir.join("xray.exe");
        Self {
            work_dir,
            xray_path,
            child: None,
            proxy_enabled: false,
            servers: Vec::new(),
            active_index: None,
        }
    }

    pub fn has_xray(&self) -> bool {
        self.xray_path.exists()
    }

    pub fn work_dir(&self) -> &Path {
        &self.work_dir
    }

    /// Читает сохранённый subscription.json при запуске Smooth (мгновенно, без сети)
    pub fn load_cached(&mut self) -> Result<usize, String> {
        let body = fs::read_to_string(self.work_dir.join("subscription.json"))
            .map_err(|e| e.to_string())?;
        let servers = parse_subscription(&body).map_err(|e| e.to_string())?;
        let count = servers.len();
        self.servers = servers;
        if self.active_index.is_none() && count > 0 {
            self.active_index = Some(0);
        }
        Ok(count)
    }

    /// Скачивает свежую подписку через встроенный curl.exe (вызывать в фоновом потоке!)
    pub fn refresh_subscription(&mut self, url: &str) -> Result<usize, String> {
        let output = Command::new("curl.exe")
            .args(["-fsSL", "-A", "Happ/2.0", "--max-time", "15", url])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("curl.exe failed: {e}"))?;

        if !output.status.success() {
            return Err(format!("HTTP error (curl exit {})", output.status));
        }

        let body = String::from_utf8(output.stdout)
            .map_err(|e| format!("Invalid UTF-8: {e}"))?;
        let servers = parse_subscription(&body).map_err(|e| e.to_string())?;

        let _ = fs::create_dir_all(&self.work_dir);
        let _ = fs::write(self.work_dir.join("subscription.json"), &body);

        let count = servers.len();
        self.servers = servers;
        if self.active_index.is_none() && count > 0 {
            self.active_index = Some(0);
        }
        Ok(count)
    }

    pub fn is_running(&mut self) -> bool {
        if let Some(child) = &mut self.child {
            match child.try_wait() {
                Ok(None) => return true,
                _ => {
                    self.child = None;
                    if self.proxy_enabled {
                        self.disable_system_proxy();
                    }
                }
            }
        }
        false
    }

    pub fn connect(&mut self, index: usize, use_system_proxy: bool) -> Result<(), String> {
        self.disconnect();

        let server = self
            .servers
            .get(index)
            .ok_or_else(|| "Server not found".to_string())?;

        fs::create_dir_all(&self.work_dir).map_err(|e| e.to_string())?;
        let active_path = self.work_dir.join("active.json");
        fs::write(&active_path, &server.xray_json).map_err(|e| e.to_string())?;

        let log_path = self.work_dir.join("xray.log");
        let mut cmd = Command::new(&self.xray_path);
        cmd.current_dir(&self.work_dir)
            .args(["run", "-c", "active.json"])
            .creation_flags(CREATE_NO_WINDOW);
        if let Ok(f) = fs::File::create(&log_path) {
            if let Ok(f2) = f.try_clone() {
                cmd.stdout(Stdio::from(f2));
            }
            cmd.stderr(Stdio::from(f));
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start xray.exe: {e}"))?;

        // Если xray.exe сразу упал на конфиге — не включаем мёртвый системный прокси и показываем ошибку
        std::thread::sleep(std::time::Duration::from_millis(200));
        if let Ok(Some(status)) = child.try_wait() {
            let msg = fs::read_to_string(&log_path)
                .ok()
                .and_then(|t| t.lines().rev().find(|l| !l.trim().is_empty()).map(str::to_string))
                .unwrap_or_else(|| format!("xray.exe exited with {status}"));
            return Err(msg);
        }

        self.child = Some(child);
        self.active_index = Some(index);

        if use_system_proxy {
            self.enable_system_proxy(server.http_port);
        }
        Ok(())
    }

    pub fn disconnect(&mut self) {
        if self.proxy_enabled {
            self.disable_system_proxy();
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn enable_system_proxy(&mut self, http_port: u16) {
        let server = format!("127.0.0.1:{http_port}");
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings";
        let _ = Command::new("reg")
            .args(["add", key, "/v", "ProxyEnable", "/t", "REG_DWORD", "/d", "1", "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        let _ = Command::new("reg")
            .args(["add", key, "/v", "ProxyServer", "/t", "REG_SZ", "/d", &server, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        notify_proxy_changed();
        self.proxy_enabled = true;
    }

    fn disable_system_proxy(&mut self) {
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings";
        let _ = Command::new("reg")
            .args(["add", key, "/v", "ProxyEnable", "/t", "REG_DWORD", "/d", "0", "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        notify_proxy_changed();
        self.proxy_enabled = false;
    }
}

impl Drop for VpnManager {
    fn drop(&mut self) {
        self.disconnect();
    }
}

fn notify_proxy_changed() {
    #[link(name = "wininet")]
    unsafe extern "system" {
        fn InternetSetOptionW(
            h_internet: *mut core::ffi::c_void,
            dw_option: u32,
            lp_buffer: *mut core::ffi::c_void,
            dw_buffer_length: u32,
        ) -> i32;
    }
    const INTERNET_OPTION_SETTINGS_CHANGED: u32 = 39;
    const INTERNET_OPTION_REFRESH: u32 = 37;
    // SAFETY: passing null handle with these options refreshes WinINet proxy settings globally.
    unsafe {
        InternetSetOptionW(core::ptr::null_mut(), INTERNET_OPTION_SETTINGS_CHANGED, core::ptr::null_mut(), 0);
        InternetSetOptionW(core::ptr::null_mut(), INTERNET_OPTION_REFRESH, core::ptr::null_mut(), 0);
    }
}

/// Скачивает и распаковывает совместимый Xray-core v26.11.9 для Windows x64 (вызывать в фоновом потоке!).
/// v26.12.22 удалил settings.vnext/servers; v26.11.9 понимает и старый (vnext), и новый (плоский) формат.
pub fn install_xray(work_dir: &Path) -> Result<(), String> {
    const URL: &str = "https://github.com/XTLS/Xray-core/releases/download/v26.11.9/Xray-windows-64.zip";
    fs::create_dir_all(work_dir).map_err(|e| format!("Не создана папка vpn: {e}"))?;

    let zip_path = work_dir.join("xray-download.zip");
    let _ = fs::remove_file(&zip_path);

    let dl = Command::new("curl.exe")
        .args(["-fsSL", "--retry", "2", "--max-time", "180", "-o"])
        .arg(&zip_path)
        .arg(URL)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("curl.exe failed: {e}"))?;
    if !dl.success() {
        let _ = fs::remove_file(&zip_path);
        return Err(format!("Ошибка загрузки Xray (curl exit {dl})"));
    }

    let ex = Command::new("tar.exe")
        .arg("-xf")
        .arg(&zip_path)
        .arg("-C")
        .arg(work_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("tar.exe failed: {e}"))?;
    let _ = fs::remove_file(&zip_path);

    if !ex.success() {
        return Err(format!("Ошибка распаковки Xray (tar exit {ex})"));
    }
    if !work_dir.join("xray.exe").exists() {
        return Err("В архиве не найден xray.exe".into());
    }
    Ok(())
}