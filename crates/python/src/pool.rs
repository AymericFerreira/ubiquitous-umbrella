use std::{
    mem, process,
    sync::{Arc, Mutex, PoisonError},
};

use pyo3::{exceptions::PyRuntimeError, PyErr, PyResult};
use rayon::{ThreadPool, ThreadPoolBuilder};

static POOL: Mutex<Option<(u32, Arc<ThreadPool>)>> = Mutex::new(None);

/// Returns the thread pool of this process.
///
/// Threads do not survive a fork. With rayon's global pool, a forked child
/// would wait forever for threads that do not exist. So a child makes its own.
pub fn current() -> PyResult<Arc<ThreadPool>> {
    let mut slot = POOL.lock().unwrap_or_else(PoisonError::into_inner);
    let pid = process::id();
    if let Some((owner, pool)) = &*slot {
        if *owner == pid {
            return Ok(pool.clone());
        }
    }
    let pool = ThreadPoolBuilder::new()
        .build()
        .map_err(|e| PyErr::new::<PyRuntimeError, _>(e.to_string()))?;
    let pool = Arc::new(pool);
    // Do not drop the parent's pool: it could wait on a lock that a lost
    // thread held during the fork.
    mem::forget(slot.replace((pid, pool.clone())));
    Ok(pool)
}
