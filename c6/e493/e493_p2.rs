const unsafe fn put<T: Copy>(p: *mut T, v: T) { *p = v }
const C3: u32 = { let mut x = 1u32; unsafe { put(&mut x, 7) }; x };
fn main() { println!("{:?}", C3); }
