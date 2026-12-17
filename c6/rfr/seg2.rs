struct B(u8);
impl B { fn d(self: &Box<Self>) -> u8 { self.0 } }
fn main() { let b = Box::new(B(3)); println!("{}", b.d()); println!("{}", Box::new(B(4)).d()); }
