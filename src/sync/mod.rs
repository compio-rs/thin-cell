//! Multithreaded version of `ThinCell`

mod state;
use state::*;

crate::thin_cell! {
    /// A compact (`1-usize`), multi-threaded smart pointer combining `Arc`
    /// and `Mutex`.
}

unsafe impl<T: ?Sized + Send + Sync> Send for ThinCell<T> {}
unsafe impl<T: ?Sized + Send + Sync> Sync for ThinCell<T> {}

#[cfg(feature = "weak")]
unsafe impl<T: ?Sized + Send + Sync> Send for Weak<T> {}
#[cfg(feature = "weak")]
unsafe impl<T: ?Sized + Send + Sync> Sync for Weak<T> {}

// SAFETY: `Ref` holds exclusive access to `T` via `State`'s atomic borrow bit,
// which has no thread-affinity requirement on unlock, so sending `Ref` across
// threads is sound when `T: Send`.
unsafe impl<T: ?Sized + Send> Send for Ref<'_, T> {}
// SAFETY: `&Ref` only exposes `&T` via `Deref`, which is sound to share across
// threads when `T: Sync`.
unsafe impl<T: ?Sized + Sync> Sync for Ref<'_, T> {}
