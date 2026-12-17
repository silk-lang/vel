use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct YieldOnce(bool);
impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending }
    }
}
fn yld() -> YieldOnce { YieldOnce(false) }
async fn inner(d: D, fail: bool) -> u8 { let _l = D("inner-local"); yld().await; if fail { panic!("boom"); } drop(d); 1 }
fn main() {
    std::panic::set_hook(Box::new(|_| println!("panicked")));
    let mut cx = Context::from_waker(Waker::noop());
    let cap = D("cap");
    let mut f = Box::pin(async move { let _a = D("a"); let x = inner(D("arg"), true).await; let _c = cap; x });
    println!("{:?}", f.as_mut().poll(&mut cx).is_pending());
    let r = catch_unwind(AssertUnwindSafe(|| { let _ = f.as_mut().poll(&mut cx); }));
    println!("caught {}", r.is_err());
    drop(f);
    println!("--- cancel");
    let cap2 = D("cap2");
    let mut g = Box::pin(async move { let _a = D("a2"); let x = inner(D("arg2"), false).await; let _c = cap2; x });
    println!("{:?}", g.as_mut().poll(&mut cx).is_pending());
    drop(g);
    println!("--- unresumed");
    let cap3 = D("cap3");
    let h = async move { let _c = cap3; inner(D("arg3"), false).await };
    drop(h);
    println!("--- done");
    let k = inner(D("arg4"), false);
    drop(k);
    println!("end");
}
