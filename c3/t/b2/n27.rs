fn swap2<'a>(a: &mut &'a u8) { let l = 1u8; let mut r = &l; std::mem::swap(a, &mut r); }
fn main() { let p = 1u8; let mut rp = &p; swap2(&mut rp); println!("{}", rp); }
