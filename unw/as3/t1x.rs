use std::future::Future;
trait Shape { async fn area(&self) -> f64; }
struct Sq(f64);
impl Shape for Sq { async fn area(&self) -> f64 { self.0 * self.0 } }
fn poll_once<F: Future>(f: F) -> usize { std::mem::size_of_val(&f) }
fn direct<S: Shape>(s: &S) -> usize { poll_once(s.area()) }
fn main() { println!("{}", direct(&Sq(2.0))); }
