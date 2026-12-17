use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

struct NoopWake;
impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {}
}

fn block_on<F: Future>(f: F) -> F::Output {
    let waker = Waker::from(Arc::new(NoopWake));
    let mut cx = Context::from_waker(&waker);
    let mut f = std::pin::pin!(f);
    let mut n = 0;
    loop {
        match f.as_mut().poll(&mut cx) {
            Poll::Ready(v) => {
                println!("[ready after {} pending]", n);
                return v;
            }
            Poll::Pending => n += 1,
        }
    }
}

struct YieldNow(bool);
impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            Poll::Ready(())
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}
fn yield_now() -> YieldNow { YieldNow(false) }

async fn double(x: u64) -> u64 {
    yield_now().await;
    x * 2
}

async fn chain(x: u64) -> u64 {
    let a = double(x).await;
    let b = double(a).await;
    double(b).await + 1
}

async fn sum_vec(v: &Vec<u64>) -> u64 {
    let mut s = 0;
    for x in v.iter() {
        yield_now().await;
        s += *x;
    }
    s
}

async fn push_all(v: &mut Vec<String>, n: usize) {
    for i in 0..n {
        let s = format!("item{}", i);
        yield_now().await;
        v.push(s);
    }
}

async fn generic_max<T: PartialOrd + Copy + std::fmt::Debug>(a: T, b: T) -> T {
    yield_now().await;
    if a > b { a } else { b }
}

fn fib(n: u32) -> Pin<Box<dyn Future<Output = u64>>> {
    Box::pin(async move {
        if n < 2 {
            n as u64
        } else {
            yield_now().await;
            fib(n - 1).await + fib(n - 2).await
        }
    })
}

async fn parse(s: &str) -> Result<i32, std::num::ParseIntError> {
    yield_now().await;
    let v: i32 = s.parse()?;
    Ok(v * 10)
}

struct Counter {
    n: u32,
}
impl Counter {
    async fn bump(&mut self, by: u32) -> u32 {
        yield_now().await;
        self.n += by;
        self.n
    }
    async fn get(&self) -> u32 {
        self.n
    }
}

fn main() {
    println!("{}", block_on(chain(3)));
    let v = vec![1, 2, 3, 4];
    println!("{}", block_on(sum_vec(&v)));
    let mut out = Vec::new();
    block_on(push_all(&mut out, 3));
    println!("{:?}", out);
    println!("{}", block_on(generic_max(3, 9)));
    println!("{}", block_on(generic_max(2.5, -1.0)));
    println!("{:?}", block_on(generic_max('a', 'z')));
    println!("{}", block_on(fib(10)));
    println!("{:?}", block_on(parse("12")));
    println!("{:?}", block_on(parse("x")).is_err());
    let mut c = Counter { n: 1 };
    println!("{}", block_on(c.bump(5)));
    println!("{}", block_on(c.get()));
    // Borrow across await inside an async block.
    let r = block_on(async {
        let mut local = vec![1u8, 2, 3];
        let first = &mut local[0];
        yield_now().await;
        *first += 10;
        let total: u32 = local.iter().map(|&x| x as u32).sum();
        total
    });
    println!("{}", r);
    // Captures by reference and by move.
    let name = String::from("vel");
    let greeting = block_on(async { format!("hi {}", name) });
    println!("{} {}", greeting, name);
    let owned = String::from("moved");
    let len = block_on(async move {
        yield_now().await;
        owned.len()
    });
    println!("{}", len);
    // Nested async blocks and match on awaited values.
    let x = block_on(async {
        let inner = async { double(4).await };
        match inner.await {
            8 => "eight",
            _ => "other",
        }
    });
    println!("{}", x);
    // dyn futures in a vector
    let futs: Vec<Pin<Box<dyn Future<Output = u64>>>> = vec![Box::pin(double(1)), Box::pin(chain(1)), fib(5)];
    let res = block_on(async move {
        let mut acc = Vec::new();
        for f in futs {
            acc.push(f.await);
        }
        acc
    });
    println!("{:?}", res);
    // while loop with await and break value
    let n = block_on(async {
        let mut i = 0u32;
        loop {
            yield_now().await;
            i += 1;
            if i == 4 {
                break i * 100;
            }
        }
    });
    println!("{}", n);
}
