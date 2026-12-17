const S: &str = "hello";
const A: [u16; 3] = [1, 2, 3];
#[inline(never)] fn f() -> &'static &'static str { &S }
#[inline(never)] fn g() -> &'static [u16; 3] { &A }
#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
fn main() { let r = f(); let q = g(); println!("{}", clobber(3)); println!("{} {:?}", r, q); }
