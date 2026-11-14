//! Bounded native-copy file work. Only the invocation owns managed callbacks.
use crate::{Fault, Value};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering},
        mpsc,
    },
};

const MAX_WORKERS: usize = 4;
const MAX_BYTES: usize = 4 * 1024 * 1024;
static WORKERS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static NEXT: AtomicI64 = AtomicI64::new(1);
#[cfg(test)]
static TEST_HOLD: AtomicBool = AtomicBool::new(false);
#[derive(Clone, Copy)]
pub(crate) enum Operation {
    Start,
    Cancel,
    Result,
}
struct Permit(usize);
impl Drop for Permit {
    fn drop(&mut self) {
        BYTES.fetch_sub(self.0, Ordering::AcqRel);
        WORKERS.fetch_sub(1, Ordering::AcqRel);
    }
}
#[allow(deprecated)]
fn reserve(bytes: usize) -> Option<Permit> {
    WORKERS
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
            (n < MAX_WORKERS).then_some(n + 1)
        })
        .ok()?;
    if BYTES
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
            n.checked_add(bytes).filter(|n| *n <= MAX_BYTES)
        })
        .is_err()
    {
        WORKERS.fetch_sub(1, Ordering::AcqRel);
        return None;
    }
    Some(Permit(bytes))
}
struct Pending {
    callback: Option<Value>,
    receiver: mpsc::Receiver<u8>,
    cancel: Arc<AtomicBool>,
    result: Option<u8>,
}
pub(crate) struct Appends {
    operations: BTreeMap<i64, Pending>,
    wake: Arc<crate::scheduler::Wake>,
}
impl Drop for Appends {
    fn drop(&mut self) {
        // Workers retain only copied bytes and capacity. No access to a dead VM.
        for operation in self.operations.values() {
            operation.cancel.store(true, Ordering::Release);
        }
    }
}
fn status(code: u8) -> Value {
    Value::Erased(Box::new(Value::Byte(code)))
}
impl Appends {
    pub(crate) fn with_wake(wake: Arc<crate::scheduler::Wake>) -> Self {
        Self {
            operations: BTreeMap::new(),
            wake,
        }
    }
    #[allow(deprecated)]
    pub(crate) fn invoke(&mut self, operation: Operation, args: &[Value]) -> Result<Value, Fault> {
        match (operation, args) {
            (
                Operation::Start,
                [
                    Value::String(path),
                    Value::String(text),
                    Value::Int32(limit),
                    callback,
                ],
            ) => {
                if *limit < 0 {
                    return Ok(status(1));
                }
                if path.is_empty() || path.contains('\0') {
                    return Ok(status(2));
                }
                if text.len() > *limit as usize {
                    return Ok(status(7));
                }
                if self.operations.len() >= 8 {
                    return Ok(status(8));
                }
                let Some(bytes) = path.len().checked_add(text.len()) else {
                    return Ok(status(8));
                };
                let Some(permit) = reserve(bytes) else {
                    return Ok(status(8));
                };
                let Ok(id) =
                    NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                else {
                    return Ok(status(8));
                };
                let path = path.to_string();
                let text = text.to_string();
                let cancel = Arc::new(AtomicBool::new(false));
                let worker_cancel = cancel.clone();
                let wake = self.wake.clone();
                let (sender, receiver) = mpsc::channel();
                if std::thread::Builder::new()
                    .name("neoclr-file-append".into())
                    .spawn(move || {
                        #[cfg(test)]
                        while TEST_HOLD.load(Ordering::Acquire) {
                            std::thread::sleep(std::time::Duration::from_millis(1));
                        }
                        let result =
                            crate::file_io::append_cancellable(&path, &text, &worker_cancel);
                        drop(permit);
                        let _ = sender.send(result);
                        wake.signal();
                    })
                    .is_err()
                {
                    return Ok(status(8));
                }
                self.operations.insert(
                    id,
                    Pending {
                        callback: Some(callback.clone()),
                        receiver,
                        cancel,
                        result: None,
                    },
                );
                Ok(Value::Erased(Box::new(Value::Int64(id))))
            }
            (Operation::Cancel, [Value::Int64(id)]) => {
                let op = self
                    .operations
                    .get_mut(id)
                    .ok_or_else(|| Fault::new("Unknown file append"))?;
                let pending = op.result.is_none();
                if pending {
                    op.cancel.store(true, Ordering::Release);
                }
                Ok(Value::Boolean(pending))
            }
            (Operation::Result, [Value::Int64(id)]) => {
                let op = self
                    .operations
                    .get(id)
                    .ok_or_else(|| Fault::new("Unknown file append"))?;
                if op.callback.is_some() || op.result.is_none() {
                    return Err(Fault::new("File append is not delivered"));
                }
                Ok(status(self.operations.remove(id).unwrap().result.unwrap()))
            }
            _ => Err(Fault::new("Invalid file append arguments")),
        }
    }
    pub(crate) fn poll(&mut self) -> Option<Value> {
        for op in self.operations.values_mut() {
            if op.callback.is_none() {
                continue;
            }
            if op.result.is_none() {
                op.result = match op.receiver.try_recv() {
                    Ok(value) => Some(value),
                    Err(mpsc::TryRecvError::Empty) => None,
                    Err(mpsc::TryRecvError::Disconnected) => Some(6),
                };
            }
            if op.result.is_some() {
                return op.callback.take();
            }
        }
        None
    }
    pub(crate) fn pending(&self) -> bool {
        self.operations.values().any(|op| op.callback.is_some())
    }
    pub(crate) fn trace_roots(&self, roots: &mut Vec<usize>) {
        for op in self.operations.values() {
            if let Some(callback) = &op.callback {
                crate::gc::trace(callback, roots);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    #[test]
    fn bounded_copied_work_acknowledges_cancellation_and_survives_owner_drop() {
        let path = std::env::temp_dir().join(format!("neoclr-async-append-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut service = Appends::with_wake(Arc::new(crate::scheduler::Wake::default()));
        let mut args = vec![
            Value::String(path.to_str().unwrap().into()),
            Value::String("seed雪".into()),
            Value::Int32(7),
            Value::Void,
        ];
        args[2] = Value::Int32(6);
        assert_eq!(service.invoke(Operation::Start, &args).unwrap(), status(7));
        args[2] = Value::Int32(7);
        TEST_HOLD.store(true, Ordering::Release);
        let mut ids = vec![];
        for _ in 0..4 {
            let Value::Erased(value) = service.invoke(Operation::Start, &args).unwrap() else {
                panic!()
            };
            let Value::Int64(id) = *value else {
                panic!("not admitted")
            };
            ids.push(id);
        }
        assert_eq!(service.invoke(Operation::Start, &args).unwrap(), status(8));
        args.clear(); // Workers retain their own native path/text copies.
        assert!(service.poll().is_none());
        for id in &ids[1..] {
            assert_eq!(
                service
                    .invoke(Operation::Cancel, &[Value::Int64(*id)])
                    .unwrap(),
                Value::Boolean(true)
            );
        }
        assert!(service.poll().is_none()); // Cancellation cannot release the task early.
        assert!(!path.exists());
        TEST_HOLD.store(false, Ordering::Release);
        let deadline = Instant::now() + Duration::from_secs(5);
        while service.pending() {
            service.poll();
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        for (index, id) in ids.into_iter().enumerate() {
            assert_eq!(
                service
                    .invoke(Operation::Result, &[Value::Int64(id)])
                    .unwrap(),
                status(if index == 0 { 0 } else { 9 })
            );
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "seed雪");
        TEST_HOLD.store(true, Ordering::Release);
        let args = [
            Value::String(path.to_str().unwrap().into()),
            Value::String("discarded".into()),
            Value::Int32(9),
            Value::Void,
        ];
        service.invoke(Operation::Start, &args).unwrap();
        drop(service);
        assert_eq!(WORKERS.load(Ordering::Acquire), 1);
        TEST_HOLD.store(false, Ordering::Release);
        while WORKERS.load(Ordering::Acquire) != 0 {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(BYTES.load(Ordering::Acquire), 0);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "seed雪");
        std::fs::remove_file(path).unwrap();
    }
}
