use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
use std::mem::size_of_val;

struct YieldNow(bool);
impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending }
    }
}
fn yield_now() -> YieldNow { YieldNow(false) }

struct D(&'static str, u32);
impl Drop for D { fn drop(&mut self) { println!("drop {} {}", self.0, self.1); } }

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
    let mut n = 0;
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { println!("polls {}", n + 1); return v; }
        n += 1;
    }
}
fn poll_n<F: Future>(f: F, k: usize) {
    let w = unsafe { Waker::from_raw(noop_raw()) };
    let mut cx = Context::from_waker(&w);
    let mut f = Box::pin(f);
    for _ in 0..k { if let Poll::Ready(_) = f.as_mut().poll(&mut cx) { println!("ready early"); return; } }
    println!("dropping after {}", k);
}

async fn two(x: u32) -> u32 {
    let a = [x as u8; 100];
    yield_now().await;
    let b = [a[3].wrapping_add(1); 50];
    yield_now().await;
    a[0] as u32 + b[49] as u32
}
async fn arms(c: u32) -> u64 {
    match c {
        0 => { let p = [7u64; 4]; yield_now().await; p[2] + 1 }
        1 => { let q = (D("q", c), 3u16); yield_now().await; q.1 as u64 }
        _ => { let r = String::from("hello"); yield_now().await; r.len() as u64 }
    }
}
async fn seq_drops() -> u32 {
    let d1 = D("d1", 1);
    yield_now().await;
    drop(d1);
    let d2 = D("d2", 2);
    yield_now().await;
    let v = d2.1;
    let d3 = D("d3", v + 1);
    yield_now().await;
    d3.1
}
async fn borrowed() -> usize {
    let s = String::from("abc");
    let r = &s;
    yield_now().await;
    let t = vec![1u64, 2, 3];
    let u = &t;
    yield_now().await;
    r.len() + u.len()
}
async fn looped(n: u32) -> u32 {
    let mut acc = 0;
    for i in 0..n {
        let tmp = [i; 8];
        yield_now().await;
        acc += tmp[7];
    }
    let fin = [acc; 3];
    yield_now().await;
    fin[2]
}
async fn nested() -> u32 {
    let a = two(3).await;
    let b = arms(0).await as u32;
    a + b
}
async fn moved() -> usize {
    let s = String::from("moved");
    let n = consume(s);
    yield_now().await;
    let t = String::from("other");
    yield_now().await;
    n + t.len()
}
fn consume(s: String) -> usize { s.len() }
async fn generic<T: Clone + std::fmt::Debug>(x: T) -> String {
    let a = x.clone();
    yield_now().await;
    let b = (x, 5u8);
    yield_now().await;
    format!("{:?} {:?}", a, b)
}

fn main() {
    println!("{}", block_on(two(9)));
    println!("{}", block_on(arms(0)));
    println!("{}", block_on(arms(1)));
    println!("{}", block_on(arms(2)));
    println!("{}", block_on(seq_drops()));
    println!("{}", block_on(borrowed()));
    println!("{}", block_on(looped(4)));
    println!("{}", block_on(nested()));
    println!("{}", block_on(moved()));
    println!("{}", block_on(generic(vec![1, 2])));
    poll_n(seq_drops(), 1);
    poll_n(seq_drops(), 2);
    poll_n(seq_drops(), 3);
    poll_n(arms(1), 1);
    let v = vec![1u8, 2];
    let up = async move { let w = [0u32; 10]; yield_now().await; let z = [1u16; 30]; yield_now().await; v.len() + w.len() + z.len() };
    println!("sizes {} {} {} {} {} {} {} {} {}", size_of_val(&two(1)), size_of_val(&arms(1)), size_of_val(&seq_drops()), size_of_val(&borrowed()),
        size_of_val(&looped(1)), size_of_val(&nested()), size_of_val(&moved()), size_of_val(&generic(1u64)), size_of_val(&up));
    println!("opt {} {}", size_of_val(&Some(two(1))), size_of_val(&Some(seq_drops())));
    println!("{}", block_on(up));
}
