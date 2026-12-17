use std::future::Future;
use std::task::{Context, Poll, Waker};
async fn g() -> u8 { let mut f = Box::pin(async { 1u8 }); let a = (&mut f).await; let b = Box::pin(async { 2u8 }).await; let mut c = std::pin::pin!(async { 3u8 }); let d = c.as_mut().await; a + b + d }
fn main() { let mut cx = Context::from_waker(Waker::noop()); let mut f = Box::pin(g()); if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { println!("{}", v); } }
