trait T { fn f(&self) -> u8; fn new() -> Self where Self: Sized; fn g<X>(&self, _x: X) where Self: Sized {} }
impl T for u8 { fn f(&self) -> u8 { *self } fn new() -> Self { 3 } }
fn main() { let b: Box<dyn T> = Box::new(u8::new()); println!("{}", b.f()); }
