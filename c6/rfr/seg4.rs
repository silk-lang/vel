struct B(u8);
impl B { fn d(self: &Box<Self>) -> u8 { 7 } }
fn main() { let b = Box::new(B(3)); println!("{}", B::d(&b)); println!("{}", b.d()); }
