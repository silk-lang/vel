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
fn main() {
    let s = String::from("abc");
    let c = async move || { let t = s; t.len() };
    println!("{}", block_on(c()));
    struct D(u8);
    impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
    let d = D(3);
    let e = async move || { let x = d; println!("in {}", x.0); };
    let f = e();
    println!("made");
    block_on(f);
    println!("end");
}
