struct D<'a>(&'a u8);
impl Drop for D<'_> { fn drop(&mut self) {} }
fn set<'a>(r: &mut D<'a>, v: D<'a>) { *r = v; }
fn main() { let mut x = 1u8; let mut d = D(&x); let r = &mut d; x = 2; *r = D(&5); let _ = x; }
