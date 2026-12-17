use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
fn noop_raw() -> RawWaker {
    fn clone(_: *const ()) -> RawWaker { noop_raw() }
    fn noop(_: *const ()) {}
    static VT: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    RawWaker::new(std::ptr::null(), &VT)
}
fn block_on<F: Future>(f: F) -> F::Output {
    let w = unsafe { Waker::from_raw(noop_raw()) };
    let mut cx = Context::from_waker(&w);
    let mut f = Box::pin(f);
    loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; } }
}
async fn outer() -> String {
    let s = colib::two(4).await;
    let t = [s as u16; 30];
    colib::yield_now().await;
    let g = colib::gen2(vec![t[0]]).await;
    g
}
fn main() {
    println!("{} {} {}", std::mem::size_of_val(&colib::two(1)), std::mem::size_of_val(&colib::gen2(1u8)), std::mem::size_of_val(&outer()));
    println!("{}", block_on(colib::two(7)));
    println!("{}", block_on(outer()));
}
