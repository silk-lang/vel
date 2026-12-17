struct B(u8);
fn sel<'a>(x: &'a u8, y: &'a u8) -> &'a u8 { if *x > *y { x } else { y } }
impl B { fn b(&self, k: &u8) -> &u8 { sel(&self.0, k) } }
fn main() {}
