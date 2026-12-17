use std::cell::Cell;
#[inline(never)] fn g<T>() -> &'static Option<T> { &None }
#[inline(never)] fn clobber(n: u64) -> u64 { let a = [n; 64]; a.iter().sum() }
fn main() { let a = g::<Cell<i32>>(); let b = g::<String>(); let c = g::<Vec<u8>>(); println!("{}", clobber(2)); println!("{} {} {}", a.is_none(), b.is_none(), c.is_none()); }
