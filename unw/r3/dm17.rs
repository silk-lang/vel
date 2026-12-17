use std::ops::DerefMut;
use std::pin::Pin;
fn need<T: DerefMut>() {}
struct G<T> { v: Vec<T>, n: usize }
fn m<T>() { need::<Pin<&mut G<T>>>(); }
fn main() {}
