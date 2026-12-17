trait Tr { fn get(&self, k: &u8) -> &u8; }
struct A(u8);
impl Tr for A { fn get(&self, k: &u8) -> &u8 { k } }
fn main() {}
