use std::ops::*;
fn main() {
    let mut x = 0b1010u8;
    x |= 1; x &= !2; x ^= 0xF0; x <<= 1; x >>= 2;
    println!("{x} {:08b}", x);
    let y: i32 = -16;
    println!("{} {} {}", y >> 2, (y as u32) >> 2, y.shr(1));
    println!("{}", 5i32.bitand(3).bitor(8).bitxor(1));
    println!("{} {}", !0u8, !5i32);
    println!("{}", i64::from_be_bytes([0x80, 0, 0, 0, 0, 0, 0, 1]));
    println!("{:?}", 0x01020304u32.to_le_bytes());
    println!("{:?}", 258u16.to_be_bytes());
    println!("{}", u32::from_ne_bytes(1u32.to_ne_bytes()));
    println!("{} {}", u8::try_from(300i32).is_err(), i8::try_from(-128i64).unwrap());
    println!("{:?}", u16::try_from(-1i32));
    match u8::try_from(256u32) { Err(e) => println!("{}", e), Ok(_) => {} }
    let z: u64 = 7u32.into();
    println!("{} {}", z, i64::from(-3i8));
    println!("{}", u8::MAX.wrapping_add(u8::MIN) as i16 - 300);
    println!("{} {}", i32::BITS, u128::BITS);
    println!("{} {}", 7u8.min(3), std::cmp::max(-1i64, -2));
}
