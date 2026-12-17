use std::cell::UnsafeCell;
use std::sync::atomic::AtomicPtr;
mod imp {
    use super::*;
    pub struct OnceCell<T> { queue: AtomicPtr<u8>, value: UnsafeCell<Option<T>> }
    impl<T> OnceCell<T> {
        pub const fn new() -> OnceCell<T> { OnceCell { queue: AtomicPtr::new(std::ptr::null_mut()), value: UnsafeCell::new(None) } }
        pub fn get(&self) -> bool { unsafe { (*self.value.get()).is_some() } }
    }
    unsafe impl<T: Sync + Send> Sync for OnceCell<T> {}
}
pub struct OnceCell<T>(imp::OnceCell<T>);
impl<T> OnceCell<T> { pub const fn new() -> OnceCell<T> { OnceCell(imp::OnceCell::new()) } }
pub struct Lazy<T, F = fn() -> T> { cell: OnceCell<T>, init: std::cell::Cell<Option<F>> }
unsafe impl<T, F: Send> Sync for Lazy<T, F> where OnceCell<T>: Sync {}
impl<T, F> Lazy<T, F> { pub const fn new(f: F) -> Lazy<T, F> { Lazy { cell: OnceCell::new(), init: std::cell::Cell::new(Some(f)) } } }
static L: Lazy<String> = Lazy::new(|| String::new());
static C: OnceCell<String> = OnceCell::new();
fn main() { println!("{}", C.0.get()); let _ = &L; }
