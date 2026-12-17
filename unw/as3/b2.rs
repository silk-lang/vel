use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

struct N; impl Wake for N { fn wake(self: Arc<Self>) {} }
fn block_on<F: Future>(f: F) -> F::Output {
    let w = Waker::from(Arc::new(N)); let mut cx = Context::from_waker(&w);
    let mut f = std::pin::pin!(f);
    loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; } }
}
struct YieldOnce(bool);
impl Future for YieldOnce {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 { Poll::Ready(()) } else { self.0 = true; cx.waker().wake_by_ref(); Poll::Pending }
    }
}
fn yld() -> YieldOnce { YieldOnce(false) }

type BoxFut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
fn spawnish<F: Future + Send + 'static>(f: F) -> BoxFut<'static, F::Output> { Box::pin(f) }

fn run_all<F, Fut>(xs: Vec<u32>, f: F) -> impl Future<Output = u32>
where F: Fn(u32) -> Fut, Fut: Future<Output = u32> {
    async move { let mut t = 0; for x in xs { t += f(x).await; } t }
}

async fn arg_pos(f: impl Future<Output = u32>) -> u32 { f.await + 1 }

trait Svc<Req> { type Resp; fn call(&self, r: Req) -> BoxFut<'_, Self::Resp>; }
struct Echo(String);
impl Svc<u32> for Echo {
    type Resp = String;
    fn call(&self, r: u32) -> BoxFut<'_, String> { Box::pin(async move { yld().await; format!("{}{}", self.0, r) }) }
}

async fn shared(m: Arc<Mutex<Vec<u32>>>, v: u32) { yld().await; m.lock().unwrap().push(v); }

fn main() {
    println!("{}", block_on(run_all(vec![1, 2, 3], |x| async move { yld().await; x * 10 })));
    println!("{}", block_on(arg_pos(async { 4 })));
    let e = Echo("e".into());
    println!("{}", block_on(e.call(7)));
    let m = Arc::new(Mutex::new(Vec::new()));
    let futs: Vec<BoxFut<'static, ()>> = (0..3).map(|i| spawnish(shared(m.clone(), i))).collect();
    for f in futs.into_iter().rev() { block_on(f); }
    println!("{:?}", m.lock().unwrap());
    let c = |s: String| async move { yld().await; s.len() };
    println!("{}", block_on(c("abc".into())));
    let r = block_on(async {
        let a = async { 1u8 };
        let b = async { 2u8 };
        let (x, y) = (a.await, b.await);
        x + y
    });
    println!("{}", r);
}
