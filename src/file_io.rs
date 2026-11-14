//! Blocking, bounded UTF-8 file input/output for the initial platform library.
use std::io::{ErrorKind, Read, Write};

use crate::{Fault, Value};

// Explicit internal Byte protocol consumed by System.Storage.File's IL wrapper.
#[repr(u8)]
enum ReadStatus {
    InvalidLimit = 1,
    InvalidPath = 2,
    NotFound = 3,
    AccessDenied = 4,
    NotRegularFile = 5,
    ReadFailed = 6,
    TooLarge = 7,
    InvalidUtf8 = 8,
}

fn error(status: ReadStatus) -> Value {
    Value::Erased(Box::new(Value::Byte(status as u8)))
}

fn io_error(error_value: std::io::Error) -> Value {
    error(match error_value.kind() {
        ErrorKind::NotFound => ReadStatus::NotFound,
        ErrorKind::PermissionDenied => ReadStatus::AccessDenied,
        ErrorKind::InvalidInput => ReadStatus::InvalidPath,
        _ => ReadStatus::ReadFailed,
    })
}

pub(crate) fn read_all_text(path: &str, max_bytes: i32) -> Result<Value, Fault> {
    let Ok(limit) = usize::try_from(max_bytes) else {
        return Ok(error(ReadStatus::InvalidLimit));
    };
    if path.is_empty() || path.contains('\0') {
        return Ok(error(ReadStatus::InvalidPath));
    }
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) => return Ok(io_error(e)),
    };
    match file.metadata() {
        Ok(metadata) if !metadata.is_file() => return Ok(error(ReadStatus::NotRegularFile)),
        Ok(_) => {}
        Err(e) => return Ok(io_error(e)),
    }
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        // Probe one byte past the bound, even if metadata understates a growing file.
        let requested = chunk.len().min(limit - bytes.len() + 1);
        let count = match file.read(&mut chunk[..requested]) {
            Ok(0) => break,
            Ok(count) => count,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Ok(io_error(e)),
        };
        if count > limit - bytes.len() {
            return Ok(error(ReadStatus::TooLarge));
        }
        bytes
            .try_reserve_exact(count)
            .map_err(|_| Fault::new("file input allocation failed"))?;
        bytes.extend_from_slice(&chunk[..count]);
    }
    Ok(match String::from_utf8(bytes) {
        Ok(text) => Value::Erased(Box::new(Value::String(text.into()))),
        Err(_) => error(ReadStatus::InvalidUtf8),
    })
}

// Int32 status: 0 success, 1 invalid limit, 2 invalid path, 3 not found,
// 4 access denied, 5 not regular, 6 write failed, 7 too large.
pub(crate) fn write_all_text(path: &str, text: &str, max_bytes: i32) -> i32 {
    output_text(path, text, max_bytes, false)
}

pub(crate) fn append_all_text(path: &str, text: &str, max_bytes: i32) -> i32 {
    output_text(path, text, max_bytes, true)
}

fn output_text(path: &str, text: &str, max_bytes: i32, append: bool) -> i32 {
    let Ok(limit) = usize::try_from(max_bytes) else {
        return 1;
    };
    if path.is_empty() || path.contains('\0') {
        return 2;
    }
    if text.len() > limit {
        return 7;
    }
    let status = |e: std::io::Error| match e.kind() {
        ErrorKind::NotFound => 3,
        ErrorKind::PermissionDenied => 4,
        ErrorKind::InvalidInput => 2,
        ErrorKind::IsADirectory => 5,
        _ => 6,
    };
    let mut options = std::fs::OpenOptions::new();
    options
        .write(true)
        .create(true)
        .truncate(false)
        .append(append);
    #[cfg(unix)]
    if append {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let mut file = match options.open(path) {
        Ok(file) => file,
        Err(e) => return status(e),
    };
    match file.metadata() {
        Ok(metadata) if !metadata.is_file() => return 5,
        Ok(_) => {}
        Err(e) => return status(e),
    }
    let truncate = if append { Ok(()) } else { file.set_len(0) };
    match truncate
        .and_then(|()| file.write_all(text.as_bytes()))
        .and_then(|()| file.flush())
    {
        Ok(()) => 0,
        Err(e) => status(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_preserves_content_and_validates_before_open() {
        let path = std::env::temp_dir().join(format!("neoclr-append-{}.txt", std::process::id()));
        let name = path.to_str().unwrap();
        std::fs::write(&path, "seed").unwrap();
        assert_eq!(append_all_text(name, "雪\n", 4), 0);
        assert_eq!(append_all_text(name, "no", 1), 7);
        assert_eq!(append_all_text(name, "", -1), 1);
        assert_eq!(append_all_text("", "", 0), 2);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "seed雪\n");
        assert_eq!(append_all_text(name, "", 0), 0);
        assert_eq!(write_all_text(name, "reset", 5), 0);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "reset");
        std::fs::remove_file(&path).unwrap();
        assert_eq!(append_all_text(name, "too big", 0), 7);
        assert!(!path.exists());
        assert_eq!(append_all_text(name, "created", 7), 0);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "created");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn host_io_kinds_have_explicit_cross_platform_statuses() {
        for (kind, status) in [
            (ErrorKind::NotFound, 3),
            (ErrorKind::PermissionDenied, 4),
            (ErrorKind::InvalidInput, 2),
            (ErrorKind::Other, 6),
        ] {
            assert_eq!(
                io_error(std::io::Error::from(kind)),
                Value::Erased(Box::new(Value::Byte(status)))
            );
        }
    }
}

// Worker-only append. Cancellation is observed before opening and between writes;
// the result is published only after close. Never retry a failed close.
pub(crate) fn append_cancellable(
    path: &str,
    text: &str,
    cancel: &std::sync::atomic::AtomicBool,
) -> u8 {
    use std::sync::atomic::Ordering;
    if cancel.load(Ordering::Acquire) {
        return 9;
    }
    let error = |e: std::io::Error| match e.kind() {
        ErrorKind::NotFound => 3,
        ErrorKind::PermissionDenied => 4,
        ErrorKind::InvalidInput => 2,
        ErrorKind::IsADirectory => 5,
        _ => 6,
    };
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let mut file = match options.open(path) {
        Ok(file) => file,
        Err(e) => return error(e),
    };
    let mut status = match file.metadata() {
        Ok(metadata) if !metadata.is_file() => 5,
        Ok(_) => 0,
        Err(e) => error(e),
    };
    let mut bytes = text.as_bytes();
    while status == 0 {
        if cancel.load(Ordering::Acquire) {
            status = 9;
            break;
        }
        if bytes.is_empty() {
            break;
        }
        match file.write(&bytes[..bytes.len().min(65536)]) {
            Ok(0) => status = 6,
            Ok(count) => bytes = &bytes[count..],
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => status = error(e),
        }
    }
    #[cfg(unix)]
    let closed = {
        use std::os::fd::IntoRawFd;
        unsafe { libc::close(file.into_raw_fd()) == 0 }
    };
    #[cfg(windows)]
    let closed = {
        use std::os::windows::io::IntoRawHandle;
        unsafe { windows_sys::Win32::Foundation::CloseHandle(file.into_raw_handle()) != 0 }
    };
    if !closed && status == 0 {
        status = 6;
    }
    status
}
