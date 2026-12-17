use std::ops::{Mul, Add, BitOr, Shl, Sub};
#[derive(Debug, Clone, Copy)] struct V(f64);
impl Mul<V> for f64 { type Output = V; fn mul(self, v: V) -> V { V(self * v.0) } }
#[derive(Debug, Clone, Copy)] struct W(u8);
impl Add<W> for u8 { type Output = u16; fn add(self, w: W) -> u16 { self as u16 * 100 + w.0 as u16 } }
impl Add<W> for i64 { type Output = i64; fn add(self, w: W) -> i64 { self - w.0 as i64 } }
impl BitOr<W> for bool { type Output = W; fn bitor(self, w: W) -> W { W(w.0 + self as u8) } }
impl Shl<W> for u32 { type Output = u32; fn shl(self, w: W) -> u32 { self << w.0 } }
impl<'a> Sub<&'a W> for i32 { type Output = i32; fn sub(self, w: &W) -> i32 { self - w.0 as i32 } }
fn main() {
    let b = V(3.0);
    println!("{:?} {:?}", 0.5 * b, 2.0f64 * b);
    println!("{} {}", 3u8 + W(4), 10i64 + W(4));
    println!("{:?} {}", true | W(1), 1u32 << W(3));
    println!("{}", 10 - &W(3));
    let mut s = 0.0; s = s + 2.0; println!("{}", s);
}
