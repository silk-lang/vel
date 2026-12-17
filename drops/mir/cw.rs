use std::mem::MaybeUninit;
const fn f() -> u32 { let mut x = 1u32; unsafe { core::ptr::write(&mut x, 5) }; x }
const fn g() -> (u32, u32) { let mut a = 3u32; let old = core::mem::replace(&mut a, 9); (old, a) }
const fn h() -> u64 { let mut m = MaybeUninit::<u64>::uninit(); m.write(77); unsafe { m.assume_init() } }
const C: u32 = f();
const G: (u32, u32) = g();
const H: u64 = h();
static S: [u32; 2] = { let mut a = [0u32; 2]; unsafe { core::ptr::write(&mut a[1], 4) }; a };
fn main() { println!("{} {:?} {} {:?}", C, G, H, S); }
