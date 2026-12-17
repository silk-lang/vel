use std::pin::Pin;
use std::marker::PhantomPinned;
struct G { n: usize, _p: PhantomPinned }
fn m(mut p: Pin<&mut G>) { p.n += 1; }
fn main() {}
