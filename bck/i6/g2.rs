#[inline(never)] fn f() -> &'static [u32; 4] { &[9u32; 4] }
#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
fn main() { let r = f(); println!("{}", clobber(3)); println!("{:?}", r); }
