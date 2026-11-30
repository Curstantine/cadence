use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{Duration, Instant},
};

use directories::ProjectDirs;

/// Application identity used to resolve platform-standard directories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppIdentity {
    pub qualifier: String,
    pub organization: String,
    pub application: String,
    pub debug_suffix: Option<String>,
}

impl AppIdentity {
    /// Creates a new [`AppIdentity`] with a default `".debug"` suffix in debug builds.
    pub fn new(
        qualifier: impl Into<String>,
        organization: impl Into<String>,
        application: impl Into<String>,
    ) -> Self {
        Self {
            qualifier: qualifier.into(),
            organization: organization.into(),
            application: application.into(),
            debug_suffix: Some(".debug".to_string()),
        }
    }

    /// Overrides or disables the suffix appended to [`Self::application`] when
    /// `cfg!(debug_assertions)` is active.
    pub fn with_debug_suffix(mut self, suffix: Option<impl Into<String>>) -> Self {
        self.debug_suffix = suffix.map(Into::into);
        self
    }

    /// Returns the effective application identifier, appending [`Self::debug_suffix`]
    /// in debug builds if configured.
    pub fn effective_app_name(&self) -> String {
        #[cfg(debug_assertions)]
        if let Some(ref suffix) = self.debug_suffix {
            return format!("{}{}", self.application, suffix);
        }

        self.application.clone()
    }
}

/// Resolved and prepared filesystem directories for an application.
#[derive(Debug, Clone)]
pub struct AppPaths {
    pub app_name: String,
    /// The config directory for the application.
    ///
    /// | Platform | Value                                                       | Example                                                |
    /// | -------- | ----------------------------------------------------------- | ------------------------------------------------------ |
    /// | Linux    | `$XDG_CONFIG_HOME`/`app_name` or `$HOME`/.config/`app_name` | /home/curstantine/.config/cadence                      |
    /// | macOS    | `$HOME`/Library/Application Support/`app_name`              | /Users/Curstantine/Library/Application Support/cadence |
    /// | Windows  | `{FOLDERID_RoamingAppData}`\\`app_name`\\config             | C:\\Users\\Curstantine\\AppData\\Roaming\\cadence      |
    pub config_dir: PathBuf,
    /// The config file path of the application.
    ///
    /// `config_dir`/config.toml
    pub config_file: PathBuf,

    /// The data directory for the application.
    ///
    /// | Platform | Value                                                          | Example                                                |
    /// | -------- | -------------------------------------------------------------- | ------------------------------------------------------ |
    /// | Linux    | `$XDG_DATA_HOME`/`app_name` or `$HOME`/.local/share/`app_name` | /home/curstantine/.local/share/cadence                 |
    /// | macOS    | `$HOME`/Library/Application Support/`app_name`                 | /Users/Curstantine/Library/Application Support/cadence |
    /// | Windows  | `{FOLDERID_RoamingAppData}`\\`app_name`\\config                | C:\\Users\\Curstantine\\AppData\\Roaming\\cadence      |
    pub data_dir: PathBuf,

    /// The state directory for the application.
    ///
    /// | Platform | Value                                                           | Example                                                |
    /// | -------- | --------------------------------------------------------------- | ------------------------------------------------------ |
    /// | Linux    | `$XDG_STATE_HOME`/`app_name` or `$HOME`/.local/state/`app_name` | /home/curstantine/.local/state/cadence                 |
    /// | macOS    | `$HOME`/Library/Application Support/`app_name`                  | /Users/Curstantine/Library/Application Support/cadence |
    /// | Windows  | `{FOLDERID_RoamingAppData}`\\`app_name`\\config                 | C:\\Users\\Curstantine\\AppData\\Roaming\\cadence      |
    pub state_dir: PathBuf,
    /// The state file path of the application.
    ///
    /// `state_dir`/state.toml
    pub state_file: PathBuf,

    /// The cache directory for the application.
    ///
    /// | Platform | Value                                                     | Example                                           |
    /// | -------- | --------------------------------------------------------- | ------------------------------------------------- |
    /// | Linux    | `$XDG_CACHE_HOME`/`app_name` or `$HOME`/.cache/`app_name` | /home/curstantine/.cache/cadence                  |
    /// | macOS    | `$HOME`/Library/Caches/`app_name`                         | /Users/Curstantine/Library/Caches/cadence         |
    /// | Windows  | `{FOLDERID_RoamingAppData}`\\`app_name`\\config           | C:\\Users\\Curstantine\\AppData\\Roaming\\cadence |
    pub cache_dir: PathBuf,
}

impl AppPaths {
    /// Resolves platform directories for `identity` and creates the base directories.
    pub fn new(identity: &AppIdentity) -> Self {
        let app_name = identity.effective_app_name();
        let proj = ProjectDirs::from(&identity.qualifier, &identity.organization, &app_name);

        let (config_dir, data_dir, state_dir, cache_dir) = if let Some(ref p) = proj {
            let cfg = p.config_dir().to_path_buf();
            let data = p.data_dir().to_path_buf();
            let state = p
                .state_dir()
                .map(|s| s.to_path_buf())
                .unwrap_or_else(|| data.clone());
            let cache = p.cache_dir().to_path_buf();
            (cfg, data, state, cache)
        } else {
            (
                PathBuf::from("."),
                PathBuf::from("."),
                PathBuf::from("."),
                PathBuf::from(".cache"),
            )
        };

        let _ = std::fs::create_dir_all(&config_dir);
        let _ = std::fs::create_dir_all(&data_dir);
        let _ = std::fs::create_dir_all(&state_dir);
        let _ = std::fs::create_dir_all(&cache_dir);

        Self {
            app_name,
            config_file: config_dir.join("config.toml"),
            config_dir,
            data_dir,
            state_file: state_dir.join("state.toml"),
            state_dir,
            cache_dir,
        }
    }

    /// Resolves and ensures a subdirectory under a chosen base directory exists.
    pub fn ensure_subdir(&self, base: &Path, subdir: impl AsRef<Path>) -> PathBuf {
        let path = base.join(subdir);
        let _ = std::fs::create_dir_all(&path);
        path
    }
}

/// Discovers a bundled read-only resource directory (such as `"themes"` or `"layouts"`)
/// relative to the running executable, system XDG data directories, or workspace root in debug builds.
pub fn bundled_resource_dir(app_name: &str, subdir: &str) -> Option<PathBuf> {
    if let Ok(exe_path) = std::env::current_exe()
        && let Some(exe_dir) = exe_path.parent()
    {
        let candidate = cfg_select! {
            windows => exe_dir.join(subdir),
            target_os = "macos" => exe_dir.join("../Resources").join(subdir),
            _ => exe_dir.join("../share").join(app_name).join(subdir),
        };
        if candidate.is_dir() {
            return Some(candidate);
        }
    }

    cfg_select! {
        all(unix, not(target_os = "macos")) => {
            let xdg_dirs = std::env::var("XDG_DATA_DIRS")
                .unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
            for dir in xdg_dirs.split(':') {
                let path = Path::new(dir).join(app_name).join(subdir);
                if path.is_dir() {
                    return Some(path);
                }
            }
        }
        _ => {
            let _ = app_name;
        }
    }

    #[cfg(debug_assertions)]
    {
        let base = Path::new(subdir);
        for candidate in [
            base.to_path_buf(),
            Path::new("..").join(base),
            Path::new("../..").join(base),
        ] {
            if candidate.is_dir() {
                return Some(candidate);
            }
        }
    }

    None
}

/// Atomically writes content to the target path by writing to a temporary file
/// in the same directory and renaming it over the destination.
pub fn atomic_write(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let ext = path.extension().map_or("tmp".to_string(), |x| {
        format!("{}.{}.tmp", x.to_string_lossy(), std::process::id())
    });
    let tmp_path = path.with_extension(ext);
    std::fs::write(&tmp_path, content)?;
    std::fs::rename(&tmp_path, path)?;

    Ok(())
}

static APP_START_TIME: OnceLock<Instant> = OnceLock::new();

/// Records the startup instant if not already set, returning the start time.
pub fn init_app_start_time() -> Instant {
    *APP_START_TIME.get_or_init(Instant::now)
}

/// Duration elapsed since [`init_app_start_time`] was first invoked.
pub fn elapsed_since_app_start() -> Duration {
    APP_START_TIME
        .get()
        .map(|t| t.elapsed())
        .unwrap_or_default()
}

#[cfg(any(windows, test))]
fn windows_explorer_select_arg(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('/', "\\");
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    format!("/select,\"{stripped}\"")
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
fn path_to_file_url(path: &Path) -> String {
    use std::fmt::Write;
    let mut out = String::from("file://");
    for byte in path.as_os_str().as_encoded_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                out.push(*byte as char);
            }
            b => {
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out
}

/// Reveals a file in the platform's native file manager (Explorer on Windows,
/// Finder on macOS, or via `org.freedesktop.FileManager1` / `xdg-open` on Linux).
pub fn reveal_in_file_manager(path: &Path) -> std::io::Result<()> {
    if path.as_os_str().is_empty() {
        return Ok(());
    }

    cfg_select! {
        windows => {
            use std::os::windows::process::CommandExt;
            let arg = windows_explorer_select_arg(path);
            std::process::Command::new("explorer")
                .raw_arg(arg)
                .spawn()?;
            Ok(())
        }
        target_os = "macos" => {
            std::process::Command::new("open")
                .arg("-R")
                .arg(path)
                .spawn()?;
            Ok(())
        }
        unix => {
            let owned = path.to_path_buf();
            std::thread::spawn(move || {
                let abs_path = std::fs::canonicalize(&owned).unwrap_or(owned);
                let file_url = path_to_file_url(&abs_path);
                let status = std::process::Command::new("dbus-send")
                    .args([
                        "--session",
                        "--dest=org.freedesktop.FileManager1",
                        "--type=method_call",
                        "/org/freedesktop/FileManager1",
                        "org.freedesktop.FileManager1.ShowItems",
                        &format!("array:string:{file_url}"),
                        "string:",
                    ])
                    .status();
                if matches!(status, Ok(s) if s.success()) {
                    return;
                }

                let target = abs_path.parent().unwrap_or(&abs_path);
                let _ = std::process::Command::new("xdg-open").arg(target).spawn();
            });
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Opens a directory directly in the platform's native file manager.
pub fn open_directory(dir: &Path) -> std::io::Result<()> {
    if dir.as_os_str().is_empty() {
        return Ok(());
    }

    cfg_select! {
        windows => {
            let raw = dir.to_string_lossy().replace('/', "\\");
            let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string();
            std::process::Command::new("explorer")
                .arg(stripped)
                .spawn()?;
            Ok(())
        }
        target_os = "macos" => {
            std::process::Command::new("open").arg(dir).spawn()?;
            Ok(())
        }
        unix => {
            let owned = dir.to_path_buf();
            std::thread::spawn(move || {
                let abs_path = std::fs::canonicalize(&owned).unwrap_or(owned);
                let _ = std::process::Command::new("xdg-open")
                    .arg(&abs_path)
                    .spawn();
            });
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Opens a file with the platform's default application.
pub fn open_file(path: &Path) -> std::io::Result<()> {
    if path.as_os_str().is_empty() {
        return Ok(());
    }

    cfg_select! {
        windows => {
            use std::os::windows::process::CommandExt;
            let raw = path.to_string_lossy().replace('/', "\\");
            let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
            std::process::Command::new("cmd")
                .raw_arg(format!("/c start \"\" \"{stripped}\""))
                .spawn()?;
            Ok(())
        }
        target_os = "macos" => {
            std::process::Command::new("open").arg(path).spawn()?;
            Ok(())
        }
        unix => {
            let owned = path.to_path_buf();
            std::thread::spawn(move || {
                let _ = std::process::Command::new("xdg-open").arg(&owned).spawn();
            });
            Ok(())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_identity_debug_isolation() {
        let id = AppIdentity::new("moe", "curstantine", "cadence_test");
        if cfg!(debug_assertions) {
            assert_eq!(id.effective_app_name(), "cadence_test.debug");
        } else {
            assert_eq!(id.effective_app_name(), "cadence_test");
        }

        let no_suffix =
            AppIdentity::new("moe", "curstantine", "cadence_test").with_debug_suffix(None::<&str>);
        assert_eq!(no_suffix.effective_app_name(), "cadence_test");
    }

    #[test]
    fn test_windows_explorer_select_arg_normalizes_slashes_and_verbatim_prefix() {
        assert_eq!(
            windows_explorer_select_arg(Path::new(r"\\?\C:/Music/Artist/Track 01.flac")),
            r#"/select,"C:\Music\Artist\Track 01.flac""#
        );
    }

    #[test]
    fn test_path_to_file_url_encodes_spaces() {
        assert_eq!(
            path_to_file_url(Path::new("/home/user/My Music/track 01.flac")),
            "file:///home/user/My%20Music/track%2001.flac"
        );
    }

    #[test]
    fn test_atomic_write_creates_and_overwrites() {
        let dir = std::env::temp_dir().join(format!("cadence_path_test_{}", std::process::id()));
        let file = dir.join("nested").join("sample.txt");

        atomic_write(&file, "hello").expect("initial write");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "hello");

        atomic_write(&file, "world").expect("overwrite");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "world");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
