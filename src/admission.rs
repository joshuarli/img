use std::sync::{Condvar, Mutex, MutexGuard, atomic::{AtomicBool, Ordering}};
use std::time::Duration;

use img::still::{Description, MAX_INPUT_BYTES};

pub(crate) fn memory_limit() -> Result<u64, &'static str> {
    let probed = img::limits::SystemBudget::probe(1).per_image_bytes();
    match std::env::var("IMG_MEMORY_BUDGET").ok().map(|value| value.parse::<u64>()) {
        None => Ok(probed),
        Some(Ok(cap)) if cap > 0 => Ok(probed.min(cap)),
        Some(_) => Err("IMG_MEMORY_BUDGET must be a positive byte count"),
    }
}

pub(crate) fn webp_working_reservation(header: &Description, input: usize) -> u64 {
    let pixels = u64::from(header.width) * u64::from(header.height);
    pixels.saturating_mul(256)
        .saturating_add(input as u64)
        .saturating_add(MAX_INPUT_BYTES * 2)
}

/// The input is read and its reservation grows under the admission lock, so
/// a waiting job holds only memory already counted against the budget.
pub(crate) struct MemoryBudget {
    total: u64,
    free: Mutex<u64>,
    released: Condvar,
    admission: Mutex<()>,
    cancelled: &'static AtomicBool,
}

pub(crate) struct Reserved<'a> {
    budget: &'a MemoryBudget,
    bytes: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ReservationError {
    Limit(u64),
    Cancelled,
}

impl Reserved<'_> {
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }

    pub(crate) fn grow(&mut self, total: u64) -> Result<(), ReservationError> {
        if self.budget.cancelled.load(Ordering::Relaxed) {
            return Err(ReservationError::Cancelled);
        }
        if total <= self.bytes {
            return Ok(());
        }
        if total > self.budget.total {
            return Err(ReservationError::Limit(self.budget.total));
        }
        let additional = self.budget.reserve(total - self.bytes)?;
        self.bytes += additional.bytes;
        std::mem::forget(additional);
        Ok(())
    }
}

impl MemoryBudget {
    pub(crate) fn new(total: u64, cancelled: &'static AtomicBool) -> Self {
        Self {
            total,
            free: Mutex::new(total),
            released: Condvar::new(),
            admission: Mutex::new(()),
            cancelled,
        }
    }

    pub(crate) fn admission(&self) -> MutexGuard<'_, ()> {
        self.admission.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub(crate) fn free_now(&self) -> u64 {
        *self.free.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub(crate) fn reserve(&self, bytes: u64) -> Result<Reserved<'_>, ReservationError> {
        if bytes > self.total {
            return Err(ReservationError::Limit(self.total));
        }
        let mut free = self.free.lock().unwrap_or_else(|error| error.into_inner());
        while *free < bytes && !self.cancelled.load(Ordering::Relaxed) {
            free = self.released.wait_timeout(free, Duration::from_millis(50))
                .unwrap_or_else(|error| error.into_inner()).0;
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(ReservationError::Cancelled);
        }
        *free -= bytes;
        Ok(Reserved { budget: self, bytes })
    }
}

impl Drop for Reserved<'_> {
    fn drop(&mut self) {
        let mut free = self.budget.free.lock().unwrap_or_else(|error| error.into_inner());
        *free = (*free + self.bytes).min(self.budget.total);
        self.budget.released.notify_all();
    }
}
