use std::ops::*;
fn half<T: Shr<u8, Output = T>>(x: T) -> T { x >> 1u8 }
fn sh<T: ShlAssign<i64> + Copy>(mut x: T) -> T { x <<= 3i64; x }
trait Foo<R> { fn foo(self, r: R) -> u8; }
impl Foo<u8> for i32 { fn foo(self, _r: u8) -> u8 { 1 } }
impl Foo<i32> for i32 { fn foo(self, _r: i32) -> u8 { 2 } }
impl Foo<&str> for i32 { fn foo(self, r: &str) -> u8 { r.len() as u8 } }
fn main() {
    let y: i32 = -16;
    println!("{} {} {} {}", y.shr(1), y.shl(2u8), y.shr(3i64), 7u8.shl(1));
    println!("{} {}", half(40u64), half(-9i16));
    println!("{} {}", sh(5u32), sh(-1i128));
    let mut z = 1u16; z <<= 3i8; z >>= 1usize; z.shl_assign(2u64); println!("{}", z);
    let w = 1u64 << 40u8; let v = (w >> 38i32) as u8; println!("{} {}", w, v);
    println!("{} {} {}", y.foo(1), y.foo(1u8), y.foo("abc"));
    let k = 3; println!("{}", y.foo(k));
}
