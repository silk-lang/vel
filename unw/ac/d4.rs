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
fn parse(x: &str) -> Result<i32, String> { x.parse::<i32>().map_err(|e| e.to_string()) }
fn main() {
    let c = async |a: &str| -> Result<i32, String> { let v = parse(a)?; if v > 100 { return Ok(100); } Ok(v * 2) };
    println!("{:?} {:?} {:?}", block_on(c("21")), block_on(c("x")), block_on(c("500")));
    let t = async || -> u8 { 7 };
    println!("{}", block_on(t()));
    struct D(u8);
    impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
    let k = async |d: D| { println!("got {}", d.0); };
    let fut = k(D(1));
    println!("made");
    block_on(fut);
    println!("done");
}
