#![feature(core_intrinsics)]
#![allow(internal_features)]
const fn f() -> u32 { let mut x = 1u32; let p = &mut x as *mut u32; unsafe { core::intrinsics::write_via_move(p, 5) }; x }
const C: u32 = f();
static mut G: [u64; 2] = [0; 2];
fn main() { println!("{}", C); }
