#[inline(never)] fn f() -> &'static (i8, u64, char) { &(-3i32 as i8, -1i8 as u64, 97u8 as char) }
#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
fn main() { let r = f(); println!("{}", clobber(3)); println!("{:?}", r); }
