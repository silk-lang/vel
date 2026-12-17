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
async fn run<F: AsyncFn(i32) -> i32>(f: F) -> i32 { f(1).await + f(2).await }
async fn run_mut<F: AsyncFnMut() -> usize>(mut f: F) -> usize { f().await; f().await }
async fn run_once<F: AsyncFnOnce() -> String>(f: F) -> String { f().await }
fn main() {
    let base = 10;
    println!("{}", block_on(run(async |x| x + base)));
    let mut n = 0usize;
    println!("{}", block_on(run_mut(async || { n += 1; n })));
    println!("{}", n);
    let s = String::from("own");
    println!("{}", block_on(run_once(async move || s)));
}
