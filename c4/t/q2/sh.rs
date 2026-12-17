use std::ops::{Shl, Shr, ShlAssign, BitAnd, BitOr, BitXor};
fn main() {
    let a = 5i32; let b: u8 = 2;
    println!("{} {} {} {}", a.shl(&2), a.shr(&1u8), (&a).shl(b), (&a).shl(&b));
    println!("{} {} {}", &a << 3, a << &3u64, &a >> &1i16);
    let mut c = 1u64; c <<= &3; c.shl_assign(1u8); println!("{c}");
    println!("{} {} {}", (&6u8).bitand(&3), 6u8.bitor(&1), (&6u8).bitxor(2));
}
