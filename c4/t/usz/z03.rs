trait T { fn g(&self) -> i32; }
fn f(t: dyn T) {} fn main() {}
