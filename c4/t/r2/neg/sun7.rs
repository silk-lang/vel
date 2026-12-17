trait Sh { fn a(&self) -> u8; }
impl Sh for u8 { fn a(&self) -> u8 { *self } }
fn main() { let t: &(u8, dyn Sh) = &(1u8, 3u8); let _ = t.0; }
