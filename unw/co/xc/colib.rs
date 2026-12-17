use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
pub struct YieldNow(bool);
impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
        if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending }
    }
}
pub fn yield_now() -> YieldNow { YieldNow(false) }
pub async fn two(x: u32) -> u32 {
    let a = [x as u8; 100];
    yield_now().await;
    let b = [a[3].wrapping_add(1); 50];
    yield_now().await;
    a[0] as u32 + b[49] as u32
}
pub async fn gen2<T: Clone + std::fmt::Debug>(x: T) -> String {
    let a = x.clone();
    yield_now().await;
    let b = (x, [5u8; 40]);
    yield_now().await;
    format!("{:?} {:?}", a, b.0)
}
