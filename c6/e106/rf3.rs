trait Tr { fn get(&self) -> &u8; }
struct A(u8);
impl Tr for A { fn get(&self) -> &u8 { &self.0 } }
struct B(u8);
impl B { fn g<T: Tr>(&self, t: &T) -> &u8 { t.get() } }
fn main() {}
