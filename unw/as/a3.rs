use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct YieldNow(bool);
impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending }
    }
}
fn yield_now() -> YieldNow { YieldNow(false) }

fn poll_n<F: Future>(f: Pin<&mut F>, n: usize) -> Option<F::Output> {
    let mut cx = Context::from_waker(Waker::noop());
    let mut f = f;
    for _ in 0..n {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return Some(v);
        }
    }
    None
}

async fn locals() -> u32 {
    let _a = D("a");
    yield_now().await;
    let _b = D("b");
    {
        let _c = D("c");
        yield_now().await;
    }
    let _d = D("d");
    yield_now().await;
    7
}

fn take(_x: D, y: u32) -> u32 { y }

async fn temps() -> u32 {
    let r = take(D("tmp-arg"), { yield_now().await; 3 });
    r
}

async fn panicky(n: u32) -> u32 {
    let _g = D("guard");
    yield_now().await;
    if n > 0 {
        panic!("boom {}", n);
    }
    n
}

fn main() {
    println!("== complete");
    let mut f = Box::pin(locals());
    println!("{:?}", poll_n(f.as_mut(), 10));
    drop(f);
    for k in 1..4 {
        println!("== cancel after {}", k);
        let mut f = Box::pin(locals());
        println!("{:?}", poll_n(f.as_mut(), k));
        drop(f);
        println!("dropped");
    }
    println!("== unresumed");
    let a = D("up-a");
    let b = D("up-b");
    let f = async move {
        let _x = &a;
        let _y = &b;
        yield_now().await;
    };
    drop(f);
    println!("== partially moved upvar");
    let a = D("pm-a");
    let b = D("pm-b");
    let mut f = Box::pin(async move {
        drop(a);
        yield_now().await;
        let _k = &b;
    });
    println!("{:?}", poll_n(f.as_mut(), 1));
    drop(f);
    println!("== temporaries");
    let mut f = Box::pin(temps());
    println!("{:?}", poll_n(f.as_mut(), 1));
    drop(f);
    println!("dropped");
    let mut f = Box::pin(temps());
    println!("{:?}", poll_n(f.as_mut(), 5));
    println!("== panic");
    let mut f = Box::pin(panicky(2));
    let r = catch_unwind(AssertUnwindSafe(|| poll_n(f.as_mut(), 5)));
    println!("caught {}", r.is_err());
    let r2 = catch_unwind(AssertUnwindSafe(|| poll_n(f.as_mut(), 1)));
    println!("caught again {}", r2.is_err());
    drop(f);
    println!("== resumed after completion");
    let mut f = Box::pin(panicky(0));
    println!("{:?}", poll_n(f.as_mut(), 5));
    let r3 = catch_unwind(AssertUnwindSafe(|| poll_n(f.as_mut(), 1)));
    println!("caught {}", r3.is_err());
    println!("== async block panics");
    let mut g = Box::pin(async {
        let _z = D("z");
        yield_now().await;
        let v: Vec<u32> = Vec::new();
        v[3]
    });
    let r4 = catch_unwind(AssertUnwindSafe(|| poll_n(g.as_mut(), 5)));
    println!("caught {}", r4.is_err());
    drop(g);
    println!("end");
}
