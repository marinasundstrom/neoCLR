//! Invocation-owned child handles. The host reaps children released before exit.
use std::{
    collections::HashMap,
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

const INVALID: i64 = -1;
const MISSING: i64 = -2;
const DIRECTORY: i64 = -3;
const DENIED: i64 = -4;
const CLOSED: i64 = -5;
pub const UNAVAILABLE: i64 = -6;
fn os_error(e: io::Error) -> i64 {
    match e.kind() {
        io::ErrorKind::PermissionDenied => DENIED,
        _ => -(1i64 << 32) - i64::from(e.raw_os_error().unwrap_or(0) as u32),
    }
}
fn exit(status: ExitStatus) -> i64 {
    #[cfg(unix)]
    if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&status) {
        return (2i64 << 32) | i64::from(signal);
    }
    (1i64 << 32) | i64::from(status.code().unwrap_or_default() as u32)
}

#[derive(Debug, Default, Clone)]
pub struct ChildProcesses(Arc<Mutex<Table>>);
#[derive(Debug, Default)]
struct Table {
    next: i64,
    children: HashMap<i64, Child>,
    reaper: Option<mpsc::Sender<Child>>,
}
impl Drop for Table {
    fn drop(&mut self) {
        if let Some(reaper) = &self.reaper {
            for (_, child) in self.children.drain() {
                let _ = reaper.send(child);
            }
        }
    }
}

fn reaper() -> io::Result<mpsc::Sender<Child>> {
    let (sender, receiver) = mpsc::channel::<Child>();
    std::thread::Builder::new()
        .name("neoclr-child-reaper".into())
        .spawn(move || {
            let mut pending = Vec::<Child>::new();
            loop {
                let next = if pending.is_empty() {
                    receiver
                        .recv()
                        .map_err(|_| mpsc::RecvTimeoutError::Disconnected)
                } else {
                    receiver.recv_timeout(Duration::from_millis(20))
                };
                match next {
                    Ok(child) => pending.push(child),
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        // Keep reaping short-lived siblings even if another child runs indefinitely.
                        if pending.is_empty() {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => (),
                }
                pending.retain_mut(|child| match child.try_wait() {
                    Ok(None) => true,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => true,
                    _ => false,
                });
            }
        })?;
    Ok(sender)
}

impl ChildProcesses {
    /// Private VM protocol. Positive handles are scoped to this execution.
    pub fn call(&self, operation: i32, handle: i64, data: &str) -> i64 {
        let mut table = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if operation == 0 {
            let Some(id) = table.next.checked_add(1) else {
                return INVALID;
            };
            if table.reaper.is_none() {
                match reaper() {
                    Ok(tx) => table.reaper = Some(tx),
                    Err(e) => return os_error(e),
                }
            }
            return match launch(data) {
                Ok(child) => {
                    table.children.insert(id, child);
                    table.next = id;
                    id
                }
                Err(code) => code,
            };
        }
        let Some(child) = table.children.get_mut(&handle) else {
            return CLOSED;
        };
        match operation {
            1 => child
                .try_wait()
                .map(|s| s.map_or(0, exit))
                .unwrap_or_else(os_error),
            2 => match child.try_wait() {
                Ok(Some(_)) => 0,
                Ok(None) => match child.kill() {
                    Ok(()) => 0,
                    Err(e) => {
                        if matches!(child.try_wait(), Ok(Some(_))) {
                            0
                        } else {
                            os_error(e)
                        }
                    }
                },
                Err(e) => os_error(e),
            },
            3 => {
                let child = table.children.remove(&handle).unwrap();
                let _ = table.reaper.as_ref().unwrap().send(child);
                0
            }
            4 => i64::from(child.id()),
            _ => INVALID,
        }
    }
}

// A byte length precedes each UTF-8 field. Empty arguments and values survive framing.
fn field<'a>(input: &mut &'a str) -> Result<&'a str, i64> {
    let (length, rest) = input.split_once(':').ok_or(INVALID)?;
    let len = length.parse::<usize>().map_err(|_| INVALID)?;
    let (value, remaining) = rest.split_at_checked(len).ok_or(INVALID)?;
    *input = remaining;
    Ok(value)
}
fn launch(mut data: &str) -> Result<Child, i64> {
    if data.contains('\0') {
        return Err(INVALID);
    }
    let executable = field(&mut data)?;
    if executable.is_empty() {
        return Err(INVALID);
    }
    let parent = std::env::current_dir().map_err(os_error)?;
    let mut dir = parent.clone();
    let mut env: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let mut args = Vec::new();
    let same = |a: &std::ffi::OsStr, b: &str| {
        #[cfg(windows)]
        {
            a.to_string_lossy().to_uppercase() == b.to_uppercase()
        }
        #[cfg(not(windows))]
        {
            a == b
        }
    };
    while !data.is_empty() {
        let (tag, rest) = data.split_at_checked(1).ok_or(INVALID)?;
        data = rest;
        match tag {
            "a" => args.push(field(&mut data)?),
            "d" => {
                dir = parent.join({
                    let p = field(&mut data)?;
                    if p.is_empty() {
                        return Err(DIRECTORY);
                    }
                    p
                })
            }
            "c" => env.clear(),
            "e" | "r" => {
                let name = field(&mut data)?;
                if name.is_empty() || name.contains('=') {
                    return Err(INVALID);
                }
                env.retain(|(n, _)| !same(n, name));
                if tag == "e" {
                    env.push((name.into(), field(&mut data)?.into()));
                }
            }
            _ => return Err(INVALID),
        }
    }
    if !dir.is_dir() {
        return Err(DIRECTORY);
    }
    let file = Path::new(executable);
    let explicit = file.is_absolute()
        || file.components().count() > 1
        || executable.contains(std::path::is_separator);
    let candidates: Vec<PathBuf> = if explicit {
        vec![dir.join(file)]
    } else {
        let path = env.iter().find(|(k, _)| same(k, "PATH")).ok_or(MISSING)?;
        std::env::split_paths(&path.1)
            .map(|p| dir.join(p).join(file))
            .collect()
    };
    let mut failure = MISSING;
    for candidate in candidates {
        #[cfg(windows)]
        let candidate = {
            let p = if candidate.extension().is_none() {
                candidate.with_extension("exe")
            } else {
                candidate
            };
            if !p
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
            {
                return Err(INVALID);
            }
            p
        };
        match Command::new(candidate)
            .args(&args)
            .current_dir(&dir)
            .env_clear()
            .envs(env.iter().cloned())
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
        {
            Ok(child) => return Ok(child),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => match os_error(e) {
                DENIED => failure = DENIED,
                code => return Err(code),
            },
        }
    }
    Err(failure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_launch_io_errors_preserve_the_native_not_found_code() {
        let missing = io::Error::from_raw_os_error(2);
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);
        assert_eq!(os_error(missing), -(1i64 << 32) - 2);
    }

    #[test]
    fn rejects_invalid_launch_fields() {
        for data in ["", "0:", "99:x", "1:雪", "1:xq", "1:xe0:0:", "1:xa1:\0"] {
            assert_eq!(launch(data).unwrap_err(), INVALID);
        }
    }

    #[test]
    fn child_execution_requires_an_interpreter_grant() {
        assert!(
            crate::execution::ExecutionOptions::default()
                .child_processes
                .is_none()
        );
    }
}
