struct Pt { x: u32, y: u32 }
const P: Pt = Pt { x: 11, y: 12 };
#[inline(never)] fn f() -> &'static Pt { &P }
#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
fn main() { let r = f(); println!("{}", clobber(3)); println!("{} {}", r.x, r.y); }
