struct D<'a>(&'a u8);
impl Drop for D<'_> { fn drop(&mut self) { println!("drop {}", self.0); } }
fn set<'a>(r: &mut D<'a>, v: D<'a>) { *r = v; }
fn main() { let x = 1u8; let y = 2u8; let mut d = D(&x); set(&mut d, D(&y)); let r = &mut d; *r = D(&x); println!("end"); }
