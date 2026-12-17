use std::mem::MaybeUninit; const fn f() -> u32 { let m = MaybeUninit::<u32>::uninit(); unsafe { m.assume_init() } }
const C: u32 = f(); fn main() { println!("{}", C); }
