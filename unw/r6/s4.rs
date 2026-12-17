use std::rc::Rc;
fn req2<A, F: Send>(_a: A, _f: F, _g: F) {}
fn req3<F: Send>(_f: Vec<F>) {}
struct W;
impl W { fn m<F: Send>(&self, _x: u8, _f: F) {} }
fn main() {
    req2(1, Rc::new(2), Rc::new(3));
    req3(vec![Rc::new(2)]);
    W.m(1, Rc::new(5));
}
