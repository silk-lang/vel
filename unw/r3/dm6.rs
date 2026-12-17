use std::pin::Pin;
fn m<T>(mut p: Pin<&mut T>, v: T) { *p = v; }
fn main() {}
