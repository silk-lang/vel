use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut r = std::future::ready(7);
    println!("{:?}", Pin::new(&mut r).poll(&mut cx));
}
