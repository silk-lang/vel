#[inline(never)] fn f() -> &'static (u8, u32) { &(1u8 as u8, 300u16 as u32) }
#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
fn main() { let r = f(); println!("{}", clobber(3)); println!("{:?}", r); }
