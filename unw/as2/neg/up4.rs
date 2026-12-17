use std::future::Future;
fn need<F: Future>(_f: F) {}
fn main() { let mut f = async { 1 }; need(&mut f); }
