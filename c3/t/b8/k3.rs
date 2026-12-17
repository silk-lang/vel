use std::mem::MaybeUninit;
const fn h() -> u64 { let mut m = MaybeUninit::<u64>::uninit(); m.write(77); unsafe { m.assume_init() } }
const H: u64 = h();
fn main() { println!("{}", H); }
