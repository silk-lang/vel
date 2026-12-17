use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};
struct Two(u8);
impl Future for Two {
    type Output = u8;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u8> {
        if self.0 == 0 { Poll::Ready(7) } else { self.0 -= 1; cx.waker().wake_by_ref(); Poll::Pending }
    }
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut f = pin!(Two(2));
    loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { println!("{}", v); break; } println!("pending"); }
    let p: Pin<&mut String> = std::pin::pin!(String::from("s"),);
    println!("{}", p.len());
}
