use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::thread::JoinHandle;
use std::time::Duration;

use iced::futures::{
    StreamExt,
    channel::mpsc::{self, UnboundedReceiver},
    stream::BoxStream,
};
use tracing::warn;

const CMD_ACTIVATE: u8 = b'S';
const CMD_SHUTDOWN: u8 = b'Q';
const ACK_OK: u8 = b'K';

static ACTIVATION_RX: Mutex<Option<UnboundedReceiver<()>>> = Mutex::new(None);

pub enum AcquireOutcome {
    Primary {
        guard: SingleInstanceGuard,
        activations: UnboundedReceiver<()>,
    },
    Secondary,
    Unavailable,
}

pub fn install_activation_receiver(rx: UnboundedReceiver<()>) {
    if let Ok(mut slot) = ACTIVATION_RX.lock() {
        *slot = Some(rx);
    }
}

pub fn activation_subscription() -> iced::Subscription<()> {
    iced::Subscription::run(activation_stream)
}

fn activation_stream() -> BoxStream<'static, ()> {
    let rx = ACTIVATION_RX.lock().ok().and_then(|mut slot| slot.take());
    match rx {
        Some(rx) => rx.boxed(),
        None => iced::futures::stream::pending().boxed(),
    }
}

fn sanitize_name(app_name: &str) -> String {
    app_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::OsStr;
    use std::io::{Read, Write};
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY,
        ERROR_PIPE_CONNECTED, GetLastError, HANDLE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_FIRST_PIPE_INSTANCE, FlushFileBuffers, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
    };
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
        PIPE_TYPE_BYTE, PIPE_WAIT, WaitNamedPipeW,
    };
    use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    use windows_sys::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId};
    use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

    struct SendHandle(HANDLE);
    // Win32 HANDLEs for named pipes and mutexes can be transferred across threads
    // when synchronized by our single-owner / shutdown protocol.
    unsafe impl Send for SendHandle {}

    pub struct SingleInstanceGuard {
        mutex_handle: SendHandle,
        pipe_name: String,
        shutdown: Arc<AtomicBool>,
        listener_thread: Option<JoinHandle<()>>,
    }

    impl Drop for SingleInstanceGuard {
        fn drop(&mut self) {
            self.shutdown.store(true, Ordering::SeqCst);
            let _ = signal_existing_pipe(&self.pipe_name, CMD_SHUTDOWN, 5);
            if let Some(handle) = self.listener_thread.take() {
                let _ = handle.join();
            }
            unsafe {
                CloseHandle(self.mutex_handle.0);
            }
        }
    }

    fn to_wide(value: &str) -> Vec<u16> {
        OsStr::new(value)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn names_for_app(app_name: &str) -> (String, String) {
        let sanitized = sanitize_name(app_name);
        let mutex_name = format!("Local\\{sanitized}-single-instance");

        let mut session_id: u32 = 0;
        let has_session =
            unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session_id) } != 0;
        let pipe_name = if has_session {
            format!(r"\\.\pipe\{sanitized}-s{session_id}")
        } else {
            format!(r"\\.\pipe\{sanitized}")
        };

        (mutex_name, pipe_name)
    }

    fn signal_existing_pipe(pipe_name: &str, cmd: u8, max_attempts: usize) -> bool {
        let pipe_wide = to_wide(pipe_name);
        for _ in 0..max_attempts {
            match std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(pipe_name)
            {
                Ok(mut file) => {
                    if file.write_all(&[cmd]).is_ok() {
                        let _ = file.flush();
                        let mut ack = [0u8; 1];
                        let _ = file.read(&mut ack);
                        return true;
                    }
                    return false;
                }
                Err(err) => {
                    let code = err.raw_os_error();
                    if code == Some(ERROR_PIPE_BUSY as i32) {
                        unsafe {
                            WaitNamedPipeW(pipe_wide.as_ptr(), 500);
                        }
                    } else if code == Some(ERROR_FILE_NOT_FOUND as i32) {
                        std::thread::sleep(Duration::from_millis(50));
                    } else {
                        break;
                    }
                }
            }
        }
        false
    }

    pub fn acquire(app_name: &str) -> AcquireOutcome {
        let (mutex_name, pipe_name) = names_for_app(app_name);
        let mutex_wide = to_wide(&mutex_name);

        for attempt in 0..2 {
            let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_wide.as_ptr()) };
            if mutex.is_null() {
                warn!("Failed to create single-instance mutex");
                return AcquireOutcome::Unavailable;
            }

            let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
            if already_exists {
                unsafe {
                    CloseHandle(mutex);
                    AllowSetForegroundWindow(ASFW_ANY);
                }

                if signal_existing_pipe(&pipe_name, CMD_ACTIVATE, 20) {
                    return AcquireOutcome::Secondary;
                }

                if attempt == 0 {
                    continue;
                }

                warn!("Single-instance mutex existed, but failed to signal existing pipe");
                return AcquireOutcome::Unavailable;
            }

            let pipe_wide = to_wide(&pipe_name);
            let pipe = unsafe {
                CreateNamedPipeW(
                    pipe_wide.as_ptr(),
                    PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                    1,
                    64,
                    64,
                    0,
                    std::ptr::null(),
                )
            };

            if pipe == INVALID_HANDLE_VALUE {
                unsafe {
                    CloseHandle(mutex);
                }
                warn!("Failed to create single-instance named pipe");
                return AcquireOutcome::Unavailable;
            }

            let (tx, rx) = mpsc::unbounded();
            let shutdown = Arc::new(AtomicBool::new(false));
            let shutdown_thread = Arc::clone(&shutdown);
            let pipe_handle = SendHandle(pipe);

            let listener_thread = std::thread::Builder::new()
                .name("cadence-single-instance".to_string())
                .spawn(move || {
                    let pipe = pipe_handle;
                    loop {
                        let connected = if unsafe { ConnectNamedPipe(pipe.0, std::ptr::null_mut()) }
                            != 0
                            || unsafe { GetLastError() } == ERROR_PIPE_CONNECTED
                        {
                            true
                        } else {
                            if shutdown_thread.load(Ordering::SeqCst) {
                                break;
                            }
                            warn!("Single-instance ConnectNamedPipe failed");
                            std::thread::sleep(Duration::from_millis(50));
                            false
                        };

                        if !connected {
                            continue;
                        }

                        let mut cmd = [0u8; 1];
                        let mut bytes_read: u32 = 0;
                        let read_ok = unsafe {
                            ReadFile(
                                pipe.0,
                                cmd.as_mut_ptr(),
                                cmd.len() as u32,
                                &mut bytes_read,
                                std::ptr::null_mut(),
                            )
                        } != 0;

                        if shutdown_thread.load(Ordering::SeqCst)
                            || (read_ok && bytes_read == 1 && cmd[0] == CMD_SHUTDOWN)
                        {
                            unsafe {
                                DisconnectNamedPipe(pipe.0);
                            }
                            break;
                        }

                        if read_ok && bytes_read == 1 && cmd[0] == CMD_ACTIVATE {
                            let _ = tx.unbounded_send(());
                            let ack = [ACK_OK];
                            let mut bytes_written: u32 = 0;
                            unsafe {
                                WriteFile(
                                    pipe.0,
                                    ack.as_ptr(),
                                    ack.len() as u32,
                                    &mut bytes_written,
                                    std::ptr::null_mut(),
                                );
                                FlushFileBuffers(pipe.0);
                            }
                        }

                        unsafe {
                            DisconnectNamedPipe(pipe.0);
                        }
                    }

                    unsafe {
                        CloseHandle(pipe.0);
                    }
                });

            let listener_thread = match listener_thread {
                Ok(handle) => Some(handle),
                Err(err) => {
                    unsafe {
                        CloseHandle(pipe);
                        CloseHandle(mutex);
                    }
                    warn!("Failed to spawn single-instance listener thread: {err}");
                    return AcquireOutcome::Unavailable;
                }
            };

            return AcquireOutcome::Primary {
                guard: SingleInstanceGuard {
                    mutex_handle: SendHandle(mutex),
                    pipe_name,
                    shutdown,
                    listener_thread,
                },
                activations: rx,
            };
        }

        AcquireOutcome::Unavailable
    }
}

#[cfg(unix)]
mod platform {
    use super::*;
    use std::io::{ErrorKind, Read, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;

    pub struct SingleInstanceGuard {
        socket_path: PathBuf,
        shutdown: Arc<AtomicBool>,
        listener_thread: Option<JoinHandle<()>>,
    }

    impl Drop for SingleInstanceGuard {
        fn drop(&mut self) {
            self.shutdown.store(true, Ordering::SeqCst);
            if let Ok(mut stream) = UnixStream::connect(&self.socket_path) {
                let _ = stream.write_all(&[CMD_SHUTDOWN]);
                let _ = stream.flush();
            }
            if let Some(handle) = self.listener_thread.take() {
                let _ = handle.join();
            }
            let _ = std::fs::remove_file(&self.socket_path);
        }
    }

    pub(super) fn socket_path_for_app(app_name: &str) -> PathBuf {
        let sanitized = sanitize_name(app_name);
        if let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR")
            && !runtime_dir.is_empty()
        {
            let dir = PathBuf::from(runtime_dir);
            if dir.is_dir() {
                return dir.join(format!("{sanitized}.sock"));
            }
        }

        let file_name = match std::env::var("USER") {
            Ok(user) if !user.is_empty() => format!("{sanitized}-{}.sock", sanitize_name(&user)),
            _ => format!("{sanitized}.sock"),
        };
        std::env::temp_dir().join(file_name)
    }

    pub fn acquire(app_name: &str) -> AcquireOutcome {
        let socket_path = socket_path_for_app(app_name);

        for attempt in 0..2 {
            match UnixListener::bind(&socket_path) {
                Ok(listener) => {
                    let (tx, rx) = mpsc::unbounded();
                    let shutdown = Arc::new(AtomicBool::new(false));
                    let shutdown_thread = Arc::clone(&shutdown);

                    let listener_thread = std::thread::Builder::new()
                        .name("cadence-single-instance".to_string())
                        .spawn(move || {
                            for stream in listener.incoming() {
                                if shutdown_thread.load(Ordering::SeqCst) {
                                    break;
                                }
                                let Ok(mut stream) = stream else {
                                    continue;
                                };
                                let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
                                let _ = stream.set_write_timeout(Some(Duration::from_secs(1)));

                                let mut cmd = [0u8; 1];
                                if stream.read_exact(&mut cmd).is_err() {
                                    continue;
                                }

                                if shutdown_thread.load(Ordering::SeqCst) || cmd[0] == CMD_SHUTDOWN
                                {
                                    break;
                                }

                                if cmd[0] == CMD_ACTIVATE {
                                    let _ = tx.unbounded_send(());
                                    let _ = stream.write_all(&[ACK_OK]);
                                    let _ = stream.flush();
                                }
                            }
                        });

                    let listener_thread = match listener_thread {
                        Ok(handle) => Some(handle),
                        Err(err) => {
                            let _ = std::fs::remove_file(&socket_path);
                            warn!("Failed to spawn single-instance listener thread: {err}");
                            return AcquireOutcome::Unavailable;
                        }
                    };

                    return AcquireOutcome::Primary {
                        guard: SingleInstanceGuard {
                            socket_path,
                            shutdown,
                            listener_thread,
                        },
                        activations: rx,
                    };
                }
                Err(err) if err.kind() == ErrorKind::AddrInUse => {
                    match UnixStream::connect(&socket_path) {
                        Ok(mut stream) => {
                            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                            let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
                            if stream.write_all(&[CMD_ACTIVATE]).is_ok() {
                                let _ = stream.flush();
                                let mut ack = [0u8; 1];
                                let _ = stream.read(&mut ack);
                            }
                            return AcquireOutcome::Secondary;
                        }
                        Err(conn_err)
                            if matches!(
                                conn_err.kind(),
                                ErrorKind::ConnectionRefused | ErrorKind::NotFound
                            ) =>
                        {
                            let _ = std::fs::remove_file(&socket_path);
                            if attempt == 0 {
                                continue;
                            }
                            warn!("Failed to recover stale single-instance socket: {conn_err}");
                            return AcquireOutcome::Unavailable;
                        }
                        Err(conn_err) => {
                            warn!(
                                "Failed to connect to existing single-instance socket: {conn_err}"
                            );
                            return AcquireOutcome::Unavailable;
                        }
                    }
                }
                Err(err) => {
                    warn!("Failed to bind single-instance socket: {err}");
                    return AcquireOutcome::Unavailable;
                }
            }
        }

        AcquireOutcome::Unavailable
    }
}

#[cfg(not(any(target_os = "windows", unix)))]
mod platform {
    use super::*;

    pub struct SingleInstanceGuard;

    pub fn acquire(_app_name: &str) -> AcquireOutcome {
        AcquireOutcome::Unavailable
    }
}

pub use platform::{SingleInstanceGuard, acquire};

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn wait_for_activation(rx: &mut UnboundedReceiver<()>, timeout: Duration) -> Option<()> {
        let deadline = Instant::now() + timeout;
        loop {
            match rx.try_recv() {
                Ok(val) => return Some(val),
                Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
                Err(_) => return None,
            }
        }
    }

    #[test]
    fn test_single_instance_signals_primary_and_releases_on_drop() {
        let app_name = format!("cadence-test-si-{}", std::process::id());

        let (guard, mut activations) = match acquire(&app_name) {
            AcquireOutcome::Primary { guard, activations } => (guard, activations),
            AcquireOutcome::Secondary => panic!("expected primary on first acquire"),
            AcquireOutcome::Unavailable => panic!("expected single instance to be available"),
        };

        assert!(matches!(acquire(&app_name), AcquireOutcome::Secondary));
        assert!(matches!(acquire(&app_name), AcquireOutcome::Secondary));

        assert_eq!(
            wait_for_activation(&mut activations, Duration::from_secs(2)),
            Some(())
        );
        assert_eq!(
            wait_for_activation(&mut activations, Duration::from_secs(2)),
            Some(())
        );

        drop(guard);

        let reacquired = match acquire(&app_name) {
            AcquireOutcome::Primary { guard, .. } => guard,
            AcquireOutcome::Secondary => panic!("expected primary after dropping guard"),
            AcquireOutcome::Unavailable => panic!("expected primary after dropping guard"),
        };
        drop(reacquired);
    }

    #[cfg(unix)]
    #[test]
    fn test_stale_socket_is_recovered() {
        let app_name = format!("cadence-test-stale-{}", std::process::id());
        let sock_path = platform::socket_path_for_app(&app_name);
        let _ = std::fs::remove_file(&sock_path);
        std::fs::write(&sock_path, b"stale").expect("write stale socket file");

        let guard = match acquire(&app_name) {
            AcquireOutcome::Primary { guard, .. } => guard,
            AcquireOutcome::Secondary => panic!("expected stale socket to be recovered"),
            AcquireOutcome::Unavailable => panic!("expected primary after recovering stale socket"),
        };
        drop(guard);
    }
}
