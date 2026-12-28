use crate::util;
use smooth_core::zapret::{clean_bat_label, extract_winws2_args, natural_cmp, ZapretConfig};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT};
use windows::Win32::System::Threading::{TerminateProcess, WaitForSingleObject, CREATE_NO_WINDOW};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

pub struct ZapretManager {
    pub dir: PathBuf,
    child: Option<Child>,
    elevated_handle: Option<usize>,
    pub configs: Vec<ZapretConfig>,
    pub active_index: Option<usize>,
}

impl ZapretManager {
    pub fn new(dir: impl AsRef<Path>) -> Self {
        Self {
            dir: dir.as_ref().to_path_buf(),
            child: None,
            elevated_handle: None,
            configs: Vec::new(),
            active_index: None,
        }
    }

    pub fn scan(&mut self) -> Result<usize, String> {
        let entries = fs::read_dir(&self.dir).map_err(|e| format!("Не открыта папка Zapret: {e}"))?;
        let mut items: Vec<(String, String)> = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
            if !name.to_ascii_lowercase().ends_with(".bat") || name.eq_ignore_ascii_case("service.bat") {
                continue;
            }
            items.push((clean_bat_label(name), name.to_string()));
        }

        items.sort_by(|a, b| natural_cmp(&a.0, &b.0));

        let prev_file = self
            .active_index
            .and_then(|i| self.configs.get(i))
            .map(|c| c.file_name.clone());

        self.configs = items
            .into_iter()
            .enumerate()
            .map(|(index, (label, file_name))| ZapretConfig {
                index,
                label,
                file_name,
            })
            .collect();

        if let Some(prev) = prev_file {
            self.active_index = self.configs.iter().find(|c| c.file_name == prev).map(|c| c.index);
        }
        if self.active_index.is_none() && !self.configs.is_empty() {
            self.active_index = Some(0);
        }
        Ok(self.configs.len())
    }

    pub fn set_dir(&mut self, dir: impl AsRef<Path>) -> Result<usize, String> {
        let next = dir.as_ref().to_path_buf();
        if self.dir == next && !self.configs.is_empty() {
            return Ok(self.configs.len());
        }
        self.stop();
        self.dir = next;
        self.configs.clear();
        self.active_index = None;
        self.scan()
    }
    
    fn ensure_user_lists(&self) {
        let lists = self.dir.join("lists");
        let _ = fs::create_dir_all(&lists);
        let ipset = lists.join("ipset-exclude-user.txt");
        if !ipset.exists() {
            let _ = fs::write(ipset, "203.0.113.113/32\r\n");
        }
        let gen_user = lists.join("list-general-user.txt");
        if !gen_user.exists() {
            let _ = fs::write(gen_user, "# Never leave this file empty\r\ndomain.example.abc\r\n");
        }
        let exc_user = lists.join("list-exclude-user.txt");
        if !exc_user.exists() {
            let _ = fs::write(exc_user, "domain.example.abc\r\n");
        }
    }

    pub fn is_running(&mut self) -> bool {
        if let Some(child) = &mut self.child {
            match child.try_wait() {
                Ok(None) => return true,
                _ => self.child = None,
            }
        }
        if let Some(raw) = self.elevated_handle {
            let h = HANDLE(raw as *mut _);
            let alive = unsafe { WaitForSingleObject(h, 0) == WAIT_TIMEOUT };
            if alive {
                return true;
            }
            unsafe {
                let _ = CloseHandle(h);
            }
            self.elevated_handle = None;
        }
        false
    }

    pub fn start(&mut self, index: usize) -> Result<(), String> {
        self.stop();

        let cfg = self
            .configs
            .get(index)
            .ok_or_else(|| "Конфиг Zapret не найден".to_string())?
            .clone();

        self.ensure_user_lists();

        let bat_path = self.dir.join(&cfg.file_name);
        let bat_text = fs::read_to_string(&bat_path)
            .map_err(|e| format!("Не удалось прочитать {}: {e}", cfg.file_name))?;
        let args = extract_winws2_args(&self.dir, &bat_text)?;

        let bin_dir = self.dir.join("bin");
        let winws = bin_dir.join("winws2.exe");
        if !winws.exists() {
            return Err("Не найден bin\\winws2.exe".into());
        }

        match Command::new(&winws)
            .current_dir(&bin_dir)
            .args(&args)
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
        {
            Ok(child) => {
                self.child = Some(child);
                self.active_index = Some(index);
                Ok(())
            }
            // Если Smooth запущен без прав админа — запускаем winws2.exe через UAC скрыто
            Err(e) if e.raw_os_error() == Some(740) => {
                let h = spawn_elevated_hidden(&winws, &bin_dir, &args)?;
                self.elevated_handle = Some(h.0 as usize);
                self.active_index = Some(index);
                Ok(())
            }
            Err(e) => Err(format!("Ошибка запуска winws2.exe: {e}")),
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(raw) = self.elevated_handle.take() {
            let h = HANDLE(raw as *mut _);
            let killed = unsafe { TerminateProcess(h, 0).is_ok() };
            unsafe {
                let _ = CloseHandle(h);
            }
            if !killed {
                // Если Smooth без прав админа, завершаем повышенный winws2.exe
                let _ = run_taskkill_elevated();
            }
        }
    }

    pub fn open_service(&self) -> Result<(), String> {
        let bat = self.dir.join("service.bat");
        if !bat.exists() {
            return Err("Не найден service.bat".into());
        }
        if util::run(&bat.to_string_lossy(), "", true) {
            Ok(())
        } else {
            Err("Не удалось открыть service.bat".into())
        }
    }
}

fn spawn_elevated_hidden(exe: &Path, dir: &Path, args: &[String]) -> Result<HANDLE, String> {
    let params = args.iter().map(|a| quote_win_arg(a)).collect::<Vec<_>>().join(" ");
    let verb = w!("runas");
    let file = HSTRING::from(exe.to_string_lossy().as_ref());
    let params_h = HSTRING::from(params);
    let dir_h = HSTRING::from(dir.to_string_lossy().as_ref());

    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: verb,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params_h.as_ptr()),
        lpDirectory: PCWSTR(dir_h.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };

    unsafe {
        ShellExecuteExW(&mut sei).map_err(|e| format!("UAC запуск отменён/не удался: {e}"))?;
    }
    if sei.hProcess.is_invalid() {
        return Err("Не получен handle процесса winws2.exe".into());
    }
    Ok(sei.hProcess)
}

fn run_taskkill_elevated() -> bool {
    util::run("taskkill.exe", "/F /IM winws2.exe", true)
}

fn quote_win_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.bytes().any(|b| matches!(b, b' ' | b'\t' | b'"')) {
        return arg.to_string();
    }
    let mut out = String::from('"');
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        if ch == '\\' {
            backslashes += 1;
        } else if ch == '"' {
            for _ in 0..(backslashes * 2 + 1) {
                out.push('\\');
            }
            out.push('"');
            backslashes = 0;
        } else {
            for _ in 0..backslashes {
                out.push('\\');
            }
            out.push(ch);
            backslashes = 0;
        }
    }
    for _ in 0..(backslashes * 2) {
        out.push('\\');
    }
    out.push('"');
    out
}

/// Скачивает и распаковывает последний релиз Flowseal/zapret-discord-youtube (вызывать в фоновом потоке!).
pub fn install_latest(dest_dir: &Path) -> Result<PathBuf, String> {
    const API: &str = "https://api.github.com/repos/Flowseal/zapret-discord-youtube/releases/latest";

    let parent = dest_dir.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("Не создана папка данных: {e}"))?;

    let meta = Command::new("curl.exe")
        .args(["-fsSL", "-A", "Smooth/1.0", "--max-time", "30", API])
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()
        .map_err(|e| format!("curl.exe failed: {e}"))?;
    if !meta.status.success() {
        return Err(format!("Не удалось проверить релиз Zapret (curl exit {})", meta.status));
    }

    let json = String::from_utf8_lossy(&meta.stdout);
    let url = find_zip_download_url(&json)
        .ok_or_else(|| "В последнем релизе Zapret не найден .zip архив".to_string())?;

    let zip_path = parent.join("zapret-download.zip");
    let tmp_dir = parent.join("zapret-extract-tmp");
    let _ = fs::remove_file(&zip_path);
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Не создана временная папка: {e}"))?;

    let dl = Command::new("curl.exe")
        .args(["-fsSL", "--retry", "2", "--max-time", "180", "-o"])
        .arg(&zip_path)
        .arg(&url)
        .creation_flags(CREATE_NO_WINDOW.0)
        .status()
        .map_err(|e| format!("curl.exe failed: {e}"))?;
    if !dl.success() {
        let _ = fs::remove_file(&zip_path);
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!("Ошибка загрузки Zapret (curl exit {dl})"));
    }

    let ex = Command::new("tar.exe")
        .arg("-xf")
        .arg(&zip_path)
        .arg("-C")
        .arg(&tmp_dir)
        .creation_flags(CREATE_NO_WINDOW.0)
        .status()
        .map_err(|e| format!("tar.exe failed: {e}"))?;
    let _ = fs::remove_file(&zip_path);

    if !ex.success() {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(format!("Ошибка распаковки Zapret (tar exit {ex})"));
    }

    let Some(root) = find_zapret_root(&tmp_dir) else {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err("В архиве не найден bin\\winws2.exe".into());
    };

    if dest_dir.exists() {
        fs::remove_dir_all(dest_dir).map_err(|e| {
            let _ = fs::remove_dir_all(&tmp_dir);
            format!("Не удалось заменить папку Zapret (остановите winws2.exe): {e}")
        })?;
    }

    fs::rename(&root, dest_dir).map_err(|e| {
        let _ = fs::remove_dir_all(&tmp_dir);
        format!("Не удалось переместить папку Zapret: {e}")
    })?;
    let _ = fs::remove_dir_all(&tmp_dir);

    Ok(dest_dir.to_path_buf())
}

fn find_zip_download_url(json: &str) -> Option<String> {
    let mut rest = json;
    while let Some(pos) = rest.find("\"browser_download_url\"") {
        rest = &rest[pos + "\"browser_download_url\"".len()..];
        let after_colon = rest.trim_start().strip_prefix(':')?.trim_start();
        let inside = after_colon.strip_prefix('"')?;
        let end = inside.find('"')?;
        let url = &inside[..end];
        if url.to_ascii_lowercase().ends_with(".zip") {
            return Some(url.to_string());
        }
        rest = &inside[end + 1..];
    }
    None
}

fn find_zapret_root(dir: &Path) -> Option<PathBuf> {
    if dir.join("bin").join("winws2.exe").exists() {
        return Some(dir.to_path_buf());
    }
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let p = entry.path();
        if p.is_dir() && p.join("bin").join("winws2.exe").exists() {
            return Some(p);
        }
    }
    None
}