use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut f = Box::pin(async { std::future::ready(5u8).await + 1 });
    println!("{:?}", f.as_mut().poll(&mut cx));
}
