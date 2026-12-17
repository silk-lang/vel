trait T { fn g<X>(&self, x: X); }
impl T for u8 { fn g<X>(&self, _x: X) {} }
fn main() { let b: Box<dyn T> = Box::new(1u8); let _ = b; }
