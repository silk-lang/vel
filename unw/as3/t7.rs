use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Wake, Waker};
use std::sync::Arc;
struct N; impl Wake for N { fn wake(self: Arc<Self>) {} }
fn block_on<F: Future>(f: F) -> F::Output { let w = Waker::from(Arc::new(N)); let mut cx = Context::from_waker(&w); let mut f = Box::pin(f); loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; } } }
struct S<T>(T);
impl<T: Clone + std::fmt::Debug> S<T> {
    async fn get(&self) -> T { self.0.clone() }
    async fn twice<U: std::fmt::Debug>(&self, u: U) -> (T, U) { let a = self.get().await; (a, u) }
}
fn main() { let s = S(String::from("x")); println!("{:?}", block_on(s.twice(5u8))); println!("{:?}", block_on(S(3i64).get())); }
