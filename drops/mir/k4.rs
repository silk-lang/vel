static S: [u32; 2] = { let mut a = [0u32; 2]; unsafe { core::ptr::write(&mut a[1], 4) }; a };
fn main() { println!("{:?}", S); }
