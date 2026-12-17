const fn f() -> u32 { let mut x = 1u32; unsafe { core::ptr::write(core::ptr::addr_of_mut!(x), 5) }; x }
const C: u32 = f();
fn main() { println!("{}", C); }
