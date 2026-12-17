use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

fn noop_raw() -> RawWaker {
    fn clone(_: *const ()) -> RawWaker { noop_raw() }
    fn noop(_: *const ()) {}
    static VT: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    RawWaker::new(std::ptr::null(), &VT)
}

fn block_on<F: Future>(mut f: F) -> F::Output {
    let waker = unsafe { Waker::from_raw(noop_raw()) };
    let mut cx = Context::from_waker(&waker);
    let mut f = unsafe { Pin::new_unchecked(&mut f) };
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
    }
}
async fn add(a: i32, b: i32) -> i32 { a + b }
fn main() {
    let v = vec![1, 2, 3];
    let c = async || { let mut t = 0; for x in &v { t += add(*x, 1).await; } t };
    println!("{}", block_on(c()));
    println!("{}", block_on(c()));
    struct D(i32);
    impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
    let d = D(7);
    let c4 = async move || { println!("in {}", d.0); };
    block_on(c4());
    println!("after call");
    drop(c4);
    println!("end");
}
