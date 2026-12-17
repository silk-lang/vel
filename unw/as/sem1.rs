use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Yield(bool);
impl Future for Yield { type Output = (); fn poll(mut self: Pin<&mut Self>, _: &mut Context) -> Poll<()> { if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending } } }
fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = Box::pin(f);
    let mut cx = Context::from_waker(Waker::noop());
    let r = loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { break v; } println!("pending"); };
    println!("ready");
    drop(f);
    println!("dropped fut");
    r
}
async fn af(a: D, _b: D) -> u32 { println!("af body"); Yield(false).await; let _c = D("c"); drop(a); 5 }
fn main() {
    let u = D("upvar");
    let v = D("unused");
    let r = block_on(async move { let _x = &u; let _ = &v; println!("in"); Yield(false).await; println!("out"); 3 });
    println!("r={}", r);
    println!("{}", block_on(af(D("a"), D("b"))));
    let f = af(D("a2"), D("b2"));
    drop(f);
    println!("--");
    let mut f = Box::pin(af(D("a3"), D("b3")));
    let mut cx = Context::from_waker(Waker::noop());
    let _ = f.as_mut().poll(&mut cx);
    println!("cancel");
    drop(f);
    println!("{}", std::mem::size_of_val(&af(D("x"),D("y"))));
}
