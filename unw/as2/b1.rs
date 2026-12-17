use std::future::{Future, IntoFuture};
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

fn noop_raw() -> RawWaker {
    fn clone(_: *const ()) -> RawWaker { noop_raw() }
    fn noop(_: *const ()) {}
    static VT: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    RawWaker::new(std::ptr::null(), &VT)
}
fn block_on<F: Future>(f: F) -> F::Output {
    let waker = unsafe { Waker::from_raw(noop_raw()) };
    let mut cx = Context::from_waker(&waker);
    let mut f = Box::pin(f);
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; }
    }
}

struct YieldOnce(bool);
impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 { Poll::Ready(()) } else { self.0 = true; cx.waker().wake_by_ref(); Poll::Pending }
    }
}
fn yield_now() -> YieldOnce { YieldOnce(false) }

struct Delayed(u32);
impl IntoFuture for Delayed {
    type Output = u32;
    type IntoFuture = Pin<Box<dyn Future<Output = u32>>>;
    fn into_future(self) -> Self::IntoFuture {
        let n = self.0;
        Box::pin(async move { yield_now().await; n * 2 })
    }
}

trait Shape { async fn area(&self) -> f64; }
struct Sq(f64);
impl Shape for Sq { async fn area(&self) -> f64 { yield_now().await; self.0 * self.0 } }

async fn total<S: Shape>(xs: &[S]) -> f64 {
    let mut t = 0.0;
    for x in xs { t += x.area().await; }
    t
}

fn ret_impl(x: u32) -> impl Future<Output = u32> {
    async move { yield_now().await; x + 1 }
}

struct Counter { n: u32 }
impl Counter {
    async fn bump(&mut self) -> u32 { yield_now().await; self.n += 1; self.n }
}

async fn early(x: Option<u32>) -> Result<u32, String> {
    let v = x.ok_or_else(|| "none".to_string())?;
    yield_now().await;
    if v > 10 { return Err(format!("big {}", v)); }
    Ok(v)
}

async fn matcher(v: Vec<Option<String>>) -> usize {
    let mut n = 0;
    for s in v {
        match s {
            Some(ref s) if s.len() > 2 => { yield_now().await; n += s.len(); }
            Some(_) => n += 1,
            None => { yield_now().await; }
        }
    }
    n
}

async fn nested() -> String {
    let a = async { yield_now().await; String::from("a") };
    let b = async { String::from("b") };
    let (x, y) = (a.await, b.await);
    let c = async move { format!("{}{}", x, y) }.await;
    c
}

async fn with_while() -> u32 {
    let mut i = 0;
    let mut acc = 0;
    while i < 5 { yield_now().await; acc += i; i += 1; }
    let r = loop { yield_now().await; if acc > 3 { break acc * 10; } };
    r
}

fn main() {
    println!("{}", block_on(Delayed(21).into_future()));
    println!("{}", block_on(async { Delayed(4).await + 1 }));
    println!("{}", block_on(total(&[Sq(1.0), Sq(2.0), Sq(3.0)])));
    println!("{}", block_on(ret_impl(5)));
    let mut c = Counter { n: 0 };
    block_on(async { c.bump().await; c.bump().await; });
    println!("{}", c.n);
    println!("{:?} {:?} {:?}", block_on(early(Some(3))), block_on(early(None)), block_on(early(Some(30))));
    println!("{}", block_on(matcher(vec![Some("abcd".into()), None, Some("x".into()), Some("xyz".into())])));
    println!("{}", block_on(nested()));
    println!("{}", block_on(with_while()));
    let s = String::from("hello");
    let r = &s;
    println!("{}", block_on(async { yield_now().await; r.len() }));
    let futs: Vec<Pin<Box<dyn Future<Output = u32>>>> = (0u32..3).map(|i| Box::pin(async move { yield_now().await; i * i }) as Pin<Box<dyn Future<Output = u32>>>).collect();
    let mut sum = 0;
    for f in futs { sum += block_on(f); }
    println!("{}", sum);
}
