use crate::{model::Settings, storage};
use serde::Serialize;
use std::{
    fs,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Debug)]
pub struct Outcome {
    pub passed: bool,
    pub inconclusive: bool,
    pub detail: String,
}
impl Outcome {
    // Also applied under the host lock at publication: cancellation can arrive
    // after the command/fingerprint finished but before its result is accepted.
    pub fn with_cancellation(self, cancelled: bool) -> Self {
        if cancelled {
            Self {
                passed: false,
                inconclusive: true,
                detail: "Local verification cancelled".into(),
            }
        } else {
            self
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct VerifyPreset {
    pub id: String,
    pub label: String,
    pub program: String,
    pub args: Vec<String>,
}

/// Detect common local verification commands from workspace manifests so users
/// can pick a safe preset instead of writing JSON argument arrays by hand.
pub fn detect_presets(workspace: &Path) -> Vec<VerifyPreset> {
    let mut presets = Vec::new();
    if !workspace.is_dir() {
        return presets;
    }
    if workspace.join("package.json").is_file() {
        let pm = if workspace.join("pnpm-lock.yaml").is_file() {
            "pnpm"
        } else if workspace.join("yarn.lock").is_file() {
            "yarn"
        } else if workspace.join("bun.lockb").is_file() || workspace.join("bun.lock").is_file() {
            "bun"
        } else {
            "npm"
        };
        let has_test_script = fs::read_to_string(workspace.join("package.json"))
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .is_some_and(|v| v["scripts"]["test"].is_string());
        if has_test_script {
            let cmd = if pm == "yarn" {
                "yarn test".to_string()
            } else {
                format!("{pm} test")
            };
            presets.push(VerifyPreset {
                id: format!("{pm}-test"),
                label: format!("Node ({cmd})"),
                program: if cfg!(windows) {
                    "powershell.exe".into()
                } else {
                    pm.into()
                },
                args: if cfg!(windows) {
                    vec!["-NoProfile".into(), "-Command".into(), cmd]
                } else {
                    vec!["test".into()]
                },
            });
        }
    }
    if workspace.join("Cargo.toml").is_file() || workspace.join("src-tauri/Cargo.toml").is_file() {
        let args = if workspace.join("Cargo.toml").is_file() {
            vec!["test".into()]
        } else {
            vec![
                "test".into(),
                "--manifest-path".into(),
                "src-tauri/Cargo.toml".into(),
            ]
        };
        presets.push(VerifyPreset {
            id: "cargo-test".into(),
            label: if workspace.join("Cargo.toml").is_file() {
                "Rust (cargo test)".into()
            } else {
                "Rust (src-tauri cargo test)".into()
            },
            program: "cargo".into(),
            args,
        });
    }
    if workspace.join("pyproject.toml").is_file()
        || workspace.join("pytest.ini").is_file()
        || workspace.join("setup.cfg").is_file()
    {
        presets.push(VerifyPreset {
            id: "pytest".into(),
            label: "Python (pytest)".into(),
            program: "python".into(),
            args: vec!["-m".into(), "pytest".into()],
        });
    }
    if workspace.join("go.mod").is_file() {
        presets.push(VerifyPreset {
            id: "go-test".into(),
            label: "Go (go test ./...)".into(),
            program: "go".into(),
            args: vec!["test".into(), "./...".into()],
        });
    }
    if let Ok(entries) = fs::read_dir(workspace) {
        let has_dotnet = entries.flatten().any(|e| {
            e.path()
                .extension()
                .is_some_and(|x| x == "sln" || x == "csproj")
        });
        if has_dotnet {
            presets.push(VerifyPreset {
                id: "dotnet-test".into(),
                label: ".NET (dotnet test)".into(),
                program: "dotnet".into(),
                args: vec!["test".into()],
            });
        }
    }
    presets
}

/// Bounded log tail reader that rejects symlinks and handles arbitrary bytes.
pub fn read_log_tail(log_path: &Path, max_bytes: u64) -> Result<String, String> {
    let meta = match fs::symlink_metadata(log_path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok("No verification log available yet. Run local verification first.".into());
        }
        Err(_) => return Err("Could not inspect verification log.".into()),
    };
    if storage::is_reparse_or_symlink(&meta) || !meta.file_type().is_file() {
        return Err("Refusing to read non-regular verification log file.".into());
    }
    let mut file = fs::File::open(log_path).map_err(|_| "Could not open verification log.")?;
    let len = meta.len();
    let truncated = len > max_bytes;
    if truncated {
        file.seek(SeekFrom::Start(len - max_bytes))
            .map_err(|_| "Could not seek verification log.")?;
    }
    let mut buf = Vec::with_capacity(len.min(max_bytes) as usize);
    file.take(max_bytes)
        .read_to_end(&mut buf)
        .map_err(|_| "Could not read verification log.")?;
    let text = String::from_utf8_lossy(&buf).into_owned();
    if text.is_empty() {
        Ok("Verification command exited without writing to standard output.".into())
    } else if truncated {
        Ok(format!("...[truncated earlier output]\n{text}"))
    } else {
        Ok(text)
    }
}

pub fn hidden(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
}

#[cfg(windows)]
fn hidden_suspended(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    // CREATE_NO_WINDOW | CREATE_SUSPENDED: child executes zero instructions
    // until assigned to the kill-on-close Job Object.
    command.creation_flags(0x08000000 | 0x00000004);
}

fn drain(mut stream: impl Read, log: Arc<Mutex<fs::File>>) {
    let mut buffer = [0u8; 4096];
    let mut written = 0;
    while let Ok(n) = stream.read(&mut buffer) {
        if n == 0 {
            break;
        }
        let keep = n.min(65536usize.saturating_sub(written));
        if keep > 0 {
            if let Ok(mut f) = log.lock() {
                let _ = f.write_all(&buffer[..keep]);
            }
            written += keep;
        }
    }
}

#[cfg(windows)]
struct CheckJob(windows_sys::Win32::Foundation::HANDLE);
#[cfg(windows)]
impl CheckJob {
    fn attach(child: &std::process::Child) -> Result<Self, ()> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::JobObjects::*;
        unsafe {
            let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if handle.is_null() {
                return Err(());
            }
            let job = Self(handle);
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                &info as *const _ as _,
                std::mem::size_of_val(&info) as u32,
            ) == 0
                || AssignProcessToJobObject(handle, child.as_raw_handle()) == 0
            {
                return Err(());
            }
            Ok(job)
        }
    }
    fn has_children(&self) -> bool {
        use windows_sys::Win32::System::JobObjects::*;
        unsafe {
            let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = std::mem::zeroed();
            QueryInformationJobObject(
                self.0,
                JobObjectBasicAccountingInformation,
                &mut info as *mut _ as _,
                std::mem::size_of_val(&info) as u32,
                std::ptr::null_mut(),
            ) == 0
                || info.ActiveProcesses > 0
        }
    }
}
#[cfg(windows)]
impl Drop for CheckJob {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

#[cfg(windows)]
fn resume_suspended_process(pid: u32) -> Result<(), ()> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
    };
    use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE || snapshot.is_null() {
            return Err(());
        }
        let mut entry: THREADENTRY32 = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        let mut resumed = 0usize;
        if Thread32First(snapshot, &mut entry) != 0 {
            loop {
                if entry.th32OwnerProcessID == pid {
                    let th = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                    if !th.is_null() {
                        if ResumeThread(th) != u32::MAX {
                            resumed += 1;
                        }
                        CloseHandle(th);
                    }
                }
                if Thread32Next(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snapshot);
        if resumed > 0 {
            Ok(())
        } else {
            Err(())
        }
    }
}

pub fn run(settings: &Settings, log_path: &Path, cancel: Arc<AtomicBool>) -> Outcome {
    let fail = |s: &str| Outcome {
        passed: false,
        inconclusive: true,
        detail: s.into(),
    };
    if settings.verify_program.trim().is_empty() {
        return fail("No local verification executable configured");
    }
    if cancel.load(Ordering::SeqCst) {
        return fail("Local verification cancelled");
    }
    let before = match storage::fingerprint(Path::new(&settings.workspace)) {
        Ok(v) => v,
        Err(e) => return fail(&e),
    };
    let file = match fs::File::create(log_path) {
        Ok(f) => Arc::new(Mutex::new(f)),
        Err(_) => return fail("Cannot create local verification log"),
    };
    let mut command = Command::new(&settings.verify_program);
    #[cfg(windows)]
    hidden_suspended(&mut command);
    #[cfg(not(windows))]
    hidden(&mut command);
    command
        .args(&settings.verify_args)
        .current_dir(&settings.workspace)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if cancel.load(Ordering::SeqCst) {
        return fail("Local verification cancelled");
    }
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(_) => {
            return fail("Cannot start verification executable. Check its path and arguments.")
        }
    };
    #[cfg(windows)]
    let job = match CheckJob::attach(&child) {
        Ok(j) => j,
        Err(()) => {
            let _ = child.kill();
            let _ = child.wait();
            return fail("Cannot isolate verification process lifetime");
        }
    };
    #[cfg(windows)]
    if resume_suspended_process(child.id()).is_err() {
        let _ = child.kill();
        let _ = child.wait();
        return fail("Cannot resume isolated verification process");
    }
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let log = file.clone();
    let reader1 = thread::spawn(move || drain(out, log));
    let reader2 = thread::spawn(move || drain(err, file));
    let start = Instant::now();
    let outcome = loop {
        let cancelled = cancel.load(Ordering::SeqCst);
        if cancelled || start.elapsed().as_secs() >= settings.verify_timeout {
            #[cfg(windows)]
            {
                let mut kill = Command::new("taskkill.exe");
                hidden(&mut kill);
                let _ = kill
                    .args(["/PID", &child.id().to_string(), "/T", "/F"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            let _ = child.kill();
            let _ = child.wait();
            break fail(if cancelled {
                "Local verification cancelled"
            } else {
                "Local verification timed out"
            });
        }
        match child.try_wait() {
            Ok(Some(exit)) => {
                #[cfg(windows)]
                if job.has_children() {
                    break fail(
                        "Verification left child processes running. Completion is inconclusive.",
                    );
                }
                if !exit.success() {
                    break Outcome {
                        passed: false,
                        inconclusive: false,
                        detail: format!(
                            "Local check failed (exit {})",
                            exit.code().map_or("unknown".into(), |c| c.to_string())
                        ),
                    };
                }
                match storage::fingerprint(Path::new(&settings.workspace)) {
                    Ok(after) if before == after => {
                        break Outcome {
                            passed: true,
                            inconclusive: false,
                            detail: "Configured local check passed; source fingerprint unchanged"
                                .into(),
                        }
                    }
                    Ok(_) => {
                        break fail("Source changed during verification. Run the check again.")
                    }
                    Err(e) => break fail(&e),
                }
            }
            Ok(None) => thread::sleep(Duration::from_millis(100)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break fail("Cannot read verification process status");
            }
        }
    };
    #[cfg(windows)]
    drop(job);
    let drain_deadline = Instant::now() + Duration::from_secs(1);
    while (!reader1.is_finished() || !reader2.is_finished()) && Instant::now() < drain_deadline {
        thread::sleep(Duration::from_millis(10));
    }
    if reader1.is_finished() {
        let _ = reader1.join();
    }
    if reader2.is_finished() {
        let _ = reader2.join();
    }
    outcome.with_cancellation(cancel.load(Ordering::SeqCst))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_after_success_computation_overrides_pass_and_failure() {
        for passed in [true, false] {
            let outcome = Outcome {
                passed,
                inconclusive: false,
                detail: "Already computed".into(),
            };
            let result = outcome.with_cancellation(true);
            assert!(!result.passed);
            assert!(result.inconclusive);
            assert_eq!(result.detail, "Local verification cancelled");
        }
        assert!(
            Outcome {
                passed: true,
                inconclusive: false,
                detail: "Passed".into()
            }
            .with_cancellation(false)
            .passed
        );
    }
    #[test]
    fn detect_presets_finds_node_and_rust_projects() {
        let d = tempfile::tempdir().unwrap();
        fs::write(
            d.path().join("package.json"),
            r#"{"scripts":{"test":"node --test"}}"#,
        )
        .unwrap();
        fs::write(d.path().join("Cargo.toml"), "[package]\nname='x'\n").unwrap();
        let presets = detect_presets(d.path());
        assert!(presets.iter().any(|p| p.id == "npm-test"));
        assert!(presets.iter().any(|p| p.id == "cargo-test"));
    }
    #[test]
    fn read_log_tail_bounds_large_files_and_handles_invalid_utf8() {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        let mut bytes = vec![b'a'; 200];
        bytes.push(0xff);
        bytes.extend_from_slice(b"tail");
        f.write_all(&bytes).unwrap();
        let content = read_log_tail(f.path(), 32).unwrap();
        assert!(content.starts_with("...[truncated earlier output]"));
        assert!(content.ends_with("tail"));
    }
    fn config(path: &Path, code: &str) -> Settings {
        Settings {
            workspace: path.to_string_lossy().into(),
            verify_program: "powershell.exe".into(),
            verify_args: vec!["-NoProfile".into(), "-Command".into(), code.into()],
            verify_timeout: 5,
            ..Default::default()
        }
    }
    #[test]
    #[cfg(windows)]
    fn detached_descendants_make_completion_inconclusive_and_are_terminated() {
        let d = tempfile::tempdir().unwrap();
        let log = tempfile::NamedTempFile::new().unwrap();
        let external = tempfile::tempdir().unwrap();
        let pid_file = external.path().join("child.pid");
        let path = pid_file.to_string_lossy().replace('\'', "''");
        let code=format!("$p=Start-Process powershell.exe -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile','-Command','Start-Sleep 60'; $p.Id | Set-Content -LiteralPath '{path}'; exit 0");
        let result = run(
            &config(d.path(), &code),
            log.path(),
            Arc::new(AtomicBool::new(false)),
        );
        assert!(result.inconclusive);
        assert!(!result.passed);
        let pid = fs::read_to_string(&pid_file)
            .unwrap_or_else(|_| {
                panic!(
                    "{result:?}: {}",
                    fs::read_to_string(log.path()).unwrap_or_default()
                )
            })
            .trim()
            .to_string();
        assert!(
            !pid.is_empty(),
            "{result:?}: {}",
            fs::read_to_string(log.path()).unwrap_or_default()
        );
        let mut check = Command::new("powershell.exe");
        hidden(&mut check);
        let status=check.args(["-NoProfile","-Command",&format!("if(Get-Process -Id {pid} -ErrorAction SilentlyContinue){{exit 1}}else{{exit 0}}")]).status().unwrap();
        assert!(status.success(), "Detached verification child survived");
    }
    #[test]
    fn real_exit_codes_and_changed_sources() {
        let d = tempfile::tempdir().unwrap();
        let log = tempfile::NamedTempFile::new().unwrap();
        assert!(
            run(
                &config(d.path(), "exit 0"),
                log.path(),
                Arc::new(AtomicBool::new(false))
            )
            .passed
        );
        assert!(
            !run(
                &config(d.path(), "exit 7"),
                log.path(),
                Arc::new(AtomicBool::new(false))
            )
            .passed
        );
        assert!(
            !run(
                &config(d.path(), "Set-Content source.txt changed; exit 0"),
                log.path(),
                Arc::new(AtomicBool::new(false))
            )
            .passed
        );
    }
    #[test]
    fn cancellation_and_missing_executable_never_pass() {
        let d = tempfile::tempdir().unwrap();
        let log = tempfile::NamedTempFile::new().unwrap();
        let outcome = run(
            &config(d.path(), "Start-Sleep 20"),
            log.path(),
            Arc::new(AtomicBool::new(true)),
        );
        assert!(outcome.detail.contains("cancelled"));
        let mut c = config(d.path(), "exit 0");
        c.verify_program = "nekoafk-nonexistent-test-executable".into();
        assert!(!run(&c, log.path(), Arc::new(AtomicBool::new(false))).passed);
    }
    #[test]
    fn timeout_terminates_the_local_check() {
        let d = tempfile::tempdir().unwrap();
        let log = tempfile::NamedTempFile::new().unwrap();
        let result = run(
            &config(d.path(), "Start-Sleep 20"),
            log.path(),
            Arc::new(AtomicBool::new(false)),
        );
        assert!(!result.passed);
        assert!(result.detail.contains("timed out"));
    }
}
