#[inline(never)] fn f() -> &'static Option<u32> { &Some(5) }
#[inline(never)] fn g() -> &'static [Option<u8>; 2] { &[None; 2] }
#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
fn main() { let r = f(); let q = g(); println!("{}", clobber(3)); println!("{:?} {:?}", r, q); }
