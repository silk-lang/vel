use std::future::{Future, IntoFuture};
use std::pin::Pin;
struct Delayed(u32);
impl IntoFuture for Delayed {
    type Output = u32;
    type IntoFuture = Pin<Box<dyn Future<Output = u32>>>;
    fn into_future(self) -> Self::IntoFuture { let n = self.0; Box::pin(async move { n }) }
}
fn need<F: Future>(_f: F) {}
fn main() { need(Delayed(1)); }
