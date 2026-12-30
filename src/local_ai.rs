// Ollama runs only during explicit setup or a Local AI editing session.
use serde_json::Value;
type Result<T> = std::result::Result<T, String>;
pub const MODEL: &str = "qwen2.5:3b";
const ARCHIVE_BYTES: u64 = 1_812_044_673;
const SHA: &str = "29af00634c3e9122d0c48bc4973b96b5a1fd62ce359b0a25043c36c522bfc891";
const URL: &str =
    "https://github.com/ollama/ollama/releases/download/v0.40.26/ollama-windows-amd64.zip";
fn percent(done: u64, total: u64) -> u64 {
    done.saturating_mul(100)
        .checked_div(total)
        .unwrap_or(0)
        .min(100)
}
fn pull_status(v: &Value) -> Result<(String, bool)> {
    if v.get("error").is_some() {
        return Err(
            "Ollama could not download Qwen. Check disk space and internet access, then retry."
                .into(),
        );
    }
    let done = v["status"] == "success";
    let message = match v["total"].as_u64().filter(|n| *n > 0) {
        Some(total) if total > 1_000_000 => format!(
            "Downloading Qwen 2.5 3B · {}%",
            percent(v["completed"].as_u64().unwrap_or(0), total)
        ),
        _ if v["status"] == "pulling manifest" => "Checking model files…".to_owned(),
        _ => "Verifying Qwen 2.5 3B…".to_owned(),
    };
    Ok((message, done))
}
#[cfg(windows)]
pub use platform::*;
#[cfg(windows)]
mod platform {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::{
        fs,
        io::{BufRead, BufReader, Read, Write},
        net::{TcpListener, TcpStream},
        os::windows::{io::AsRawHandle, process::CommandExt},
        path::{Path, PathBuf},
        process::{Child, Command, Stdio},
        sync::{Arc, Mutex},
        time::{Duration, Instant},
    };
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::{CloseHandle, HANDLE},
            System::JobObjects::*,
        },
    };
    fn sys(file: &str) -> Result<Command> {
        let root = std::env::var_os("SystemRoot").ok_or("Windows folder unavailable")?;
        Ok(Command::new(
            PathBuf::from(root).join("System32").join(file),
        ))
    }
    fn curl() -> Result<Command> {
        let mut c = sys("curl.exe")?;
        c.args([
            "-q",
            "--silent",
            "--fail",
            "--connect-timeout",
            "15",
            "--max-time",
            "5400",
            "--speed-limit",
            "100",
            "--speed-time",
            "120",
        ]);
        Ok(c)
    }
    fn base() -> Result<PathBuf> {
        Ok(dirs::data_local_dir()
            .ok_or("No application data folder")?
            .join("XXII-ARGB")
            .join("LocalAI"))
    }
    fn executable() -> Option<PathBuf> {
        let local = dirs::data_local_dir()?;
        let mut paths = vec![
            base().ok()?.join("runtime/ollama.exe"),
            local.join("Programs/Ollama/ollama.exe"),
        ];
        if let Some(p) = std::env::var_os("ProgramFiles") {
            paths.push(PathBuf::from(p).join("Ollama/ollama.exe"))
        }
        paths.into_iter().find(|p| p.is_file())
    }
    // The owner is held only by the event loop. Dropping it closes the job
    // even if a worker thread is still blocked on an HTTP response.
    pub struct Owner(pub Session);
    #[derive(Clone)]
    pub struct Session(Arc<Mutex<State>>);
    struct State {
        job: Option<isize>,
        server: Option<(u16, Child)>,
    }
    impl Owner {
        pub fn new() -> Result<Self> {
            unsafe {
                let handle = CreateJobObjectW(None, PCWSTR::null()).map_err(|e| e.to_string())?;
                let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
                limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                if let Err(e) = SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                    std::mem::size_of_val(&limits) as u32,
                ) {
                    let _ = CloseHandle(handle);
                    return Err(e.to_string());
                }
                Ok(Self(Session(Arc::new(Mutex::new(State {
                    job: Some(handle.0 as isize),
                    server: None,
                })))))
            }
        }
    }
    impl Drop for Owner {
        fn drop(&mut self) {
            let mut state = self.0 .0.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(raw) = state.job.take() {
                unsafe {
                    let _ = CloseHandle(HANDLE(raw as _));
                }
            }
            state.server.take();
        }
    }
    #[test]
    fn closing_owner_stops_only_its_own_process() {
        let command = || {
            let mut cmd = sys("ping.exe").unwrap();
            cmd.args(["-n", "30", "127.0.0.1"]).stdout(Stdio::null());
            cmd
        };
        let owner = Owner::new().unwrap();
        let worker = owner.0.clone();
        let mut owned = worker.spawn(command(), false).unwrap();
        let mut control = command().spawn().unwrap();
        drop(owner);
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline && owned.try_wait().unwrap().is_none() {
            std::thread::sleep(Duration::from_millis(10));
        }
        let stopped = owned.try_wait().unwrap().is_some();
        let alive = control.try_wait().unwrap().is_none();
        for child in [&mut control, &mut owned] {
            let _ = child.kill();
            let _ = child.wait();
        }
        assert!(stopped && alive && worker.check().is_err());
    }
    struct Stage(PathBuf);
    impl Drop for Stage {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    impl Session {
        fn check(&self) -> Result<()> {
            self.0
                .lock()
                .unwrap()
                .job
                .map(|_| ())
                .ok_or("Cancelled".into())
        }
        fn spawn(&self, mut cmd: Command, pipe: bool) -> Result<Child> {
            let state = self.0.lock().unwrap();
            let raw = state.job.ok_or("Cancelled")?;
            let mut child = cmd
                .creation_flags(0x08000000)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .stdout(if pipe { Stdio::piped() } else { Stdio::null() })
                .spawn()
                .map_err(|e| format!("Could not start local AI tool. {e}"))?;
            if unsafe { AssignProcessToJobObject(HANDLE(raw as _), HANDLE(child.as_raw_handle())) }
                .is_err()
            {
                let _ = child.kill();
                let _ = child.wait();
                return Err(
                    "Windows could not isolate this AI session. No service was left running."
                        .into(),
                );
            }
            Ok(child)
        }
        fn install(&self, notify: &mut impl FnMut(String)) -> Result<PathBuf> {
            let root = base()?;
            fs::create_dir_all(&root).map_err(|e| e.to_string())?;
            let dir = root.join(format!(
                "setup-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ));
            fs::create_dir(&dir).map_err(|e| e.to_string())?;
            let stage = Stage(dir);
            let archive = stage.0.join("ollama.zip");
            let mut file = fs::File::create(&archive).map_err(|e| e.to_string())?;
            let mut command = curl()?;
            command.args([
                "--location",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-redirs",
                "5",
                URL,
            ]);
            notify("Downloading Ollama for Windows…".into());
            let mut download = self.spawn(command, true)?;
            let mut stream = download.stdout.take().unwrap();
            let mut sha = Sha256::new();
            let mut bytes = 0u64;
            let mut last = 0;
            let mut buf = vec![0u8; 128 * 1024];
            loop {
                let count = stream.read(&mut buf).map_err(|e| e.to_string())?;
                if count == 0 {
                    break;
                }
                bytes += count as u64;
                if bytes > ARCHIVE_BYTES {
                    return Err("Unexpected Ollama archive size.".into());
                }
                sha.update(&buf[..count]);
                file.write_all(&buf[..count])
                    .map_err(|e| format!("Cannot save Ollama. {e}"))?;
                let pct = percent(bytes, ARCHIVE_BYTES);
                if pct != last {
                    last = pct;
                    notify(format!("Downloading Ollama · {pct}%"))
                }
            }
            drop(file);
            if !download.wait().is_ok_and(|s| s.success()) || bytes != ARCHIVE_BYTES {
                return Err("Ollama download incomplete. Check the connection and retry.".into());
            }
            if format!("{:x}", sha.finalize()) != SHA {
                return Err("Ollama verification failed. The archive was discarded.".into());
            }
            notify("Verified Ollama. Extracting the Windows runtime…".into());
            let dst = stage.0.join("runtime");
            fs::create_dir(&dst).map_err(|e| e.to_string())?;
            let mut tar = sys("tar.exe")?;
            tar.arg("-xf").arg(&archive).arg("-C").arg(&dst);
            if !self.spawn(tar, false)?.wait().is_ok_and(|s| s.success())
                || !dst.join("ollama.exe").is_file()
            {
                return Err(
                    "Could not extract Ollama. Check disk space and Windows tar.exe.".into(),
                );
            }
            self.check()?;
            fs::rename(dst, root.join("runtime"))
                .map_err(|e| format!("Could not install the runtime. {e}"))?;
            Ok(root.join("runtime/ollama.exe"))
        }
        fn start(&self, path: &Path) -> Result<u16> {
            let socket = TcpListener::bind(("127.0.0.1", 0)).map_err(|e| e.to_string())?;
            let port = socket.local_addr().map_err(|e| e.to_string())?.port();
            let mut cmd = Command::new(path);
            cmd.arg("serve")
                .current_dir(path.parent().unwrap())
                .env("OLLAMA_HOST", format!("127.0.0.1:{port}"))
                .env("OLLAMA_NO_CLOUD", "1")
                .env("OLLAMA_KEEP_ALIVE", "0");
            drop(socket);
            let mut child = self.spawn(cmd, false)?;
            let deadline = Instant::now() + Duration::from_secs(30);
            while Instant::now() < deadline {
                self.check()?;
                if child.try_wait().map_err(|e| e.to_string())?.is_some() {
                    return Err("Ollama stopped during startup. Check your installation.".into());
                }
                if TcpStream::connect_timeout(
                    &([127, 0, 0, 1], port).into(),
                    Duration::from_millis(120),
                )
                .is_ok()
                {
                    let mut s = self.0.lock().unwrap();
                    if s.job.is_none() {
                        return Err("Cancelled".into());
                    }
                    s.server = Some((port, child));
                    return Ok(port);
                }
                std::thread::sleep(Duration::from_millis(130));
            }
            let _ = child.kill();
            let _ = child.wait();
            Err("Ollama did not start in 30 seconds.".into())
        }
        pub fn port(&self) -> Result<u16> {
            {
                let mut state = self.0.lock().unwrap();
                if state.job.is_none() {
                    return Err("Cancelled".into());
                }
                if let Some((port, child)) = &mut state.server {
                    if matches!(child.try_wait(), Ok(None)) {
                        return Ok(*port);
                    }
                }
                state.server = None;
            }
            if let Some(path) = executable() {
                return self.start(&path);
            }
            // Retain compatibility with an already running custom installation.
            if crate::designer::installed(11434).is_ok() {
                return Ok(11434);
            }
            Err("Open Settings → Local AI and choose Download & set up.".into())
        }
        pub fn setup(&self, download: bool, mut notify: impl FnMut(String)) -> Result<String> {
            let path = match executable() {
                Some(p) => p,
                None if download => self.install(&mut notify)?,
                None => {
                    return Err("No standard installation found. Choose Download & set up.".into())
                }
            };
            notify("Starting an isolated Ollama session…".into());
            let port = self.start(&path)?;
            let available = crate::designer::installed(port)?;
            if available.iter().any(|s| s == MODEL) {
                return Ok("Ready · Qwen 2.5 3B is installed.".into());
            }
            if !download {
                return Ok(if available.is_empty() {
                    "Ollama found. Download a model to continue.".into()
                } else {
                    format!(
                        "Ollama found · {} local models. Qwen 2.5 3B is optional.",
                        available.len()
                    )
                });
            }
            let mut c = curl()?;
            c.args([
                "--noproxy",
                "*",
                "--no-buffer",
                "-H",
                "Content-Type: application/json",
                "--data-binary",
                &serde_json::json!({"model":MODEL,"stream":true}).to_string(),
                &format!("http://127.0.0.1:{port}/api/pull"),
            ]);
            notify("Requesting Qwen 2.5 3B…".into());
            let mut pull = self.spawn(c, true)?;
            let mut complete = false;
            let mut last = String::new();
            for line in BufReader::new(pull.stdout.take().unwrap()).lines() {
                let v: Value = serde_json::from_str(&line.map_err(|e| e.to_string())?)
                    .map_err(|_| "Invalid model download response")?;
                let (message, done) = pull_status(&v)?;
                complete |= done;
                if message != last {
                    notify(message.clone());
                    last = message;
                }
            }
            if !pull.wait().is_ok_and(|s| s.success())
                || !complete
                || !crate::designer::installed(port)?.iter().any(|s| s == MODEL)
            {
                return Err("Model download incomplete. Retry to resume.".into());
            }
            Ok("Ready · Qwen 2.5 3B is installed.".into())
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn download_states() {
        assert_eq!(percent(1, 0), 0);
        assert_eq!(percent(11, 10), 100);
        assert_eq!(percent(ARCHIVE_BYTES / 2, ARCHIVE_BYTES), 49);
        assert_eq!(
            pull_status(&json!({"completed":1000000,"total":4000000})).unwrap(),
            ("Downloading Qwen 2.5 3B · 25%".into(), false)
        );
        assert!(pull_status(&json!({"status":"success"})).unwrap().1);
        assert!(pull_status(&json!({"error":"oops"})).is_err());
    }
}
