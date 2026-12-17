use std::convert::TryFrom;
use std::num::NonZeroU8;
fn main() {
    let a = u8::try_from(256u32).unwrap_err();
    let b = u8::try_from(-1i32).unwrap_err();
    let c = i8::try_from(200u8).unwrap_err();
    let d = i8::try_from(-200i64).unwrap_err();
    let e = NonZeroU8::try_from(0u8).unwrap_err();
    let f = u16::try_from(-5i8).unwrap_err();
    let g = usize::try_from(-1isize).unwrap_err();
    let h = u32::try_from(u64::MAX).unwrap_err();
    let i = i128::try_from(u128::MAX).unwrap_err();
    for x in [a, b, c, d, e, f, g, h, i] { println!("{:?} | {} | {:#?}", x, x, x); }
    println!("{} {}", a == b, a == c);
    let s: Box<dyn std::error::Error> = Box::new(b);
    println!("{}", s);
}
