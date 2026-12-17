use std::ops::*;
use std::num::NonZeroU8;
fn main() {
    let a = 5i32;
    println!("{}", a.bitor(8));
    println!("{}", a.bitxor(1).bitand(6));
    let n = NonZeroU8::new(4).unwrap();
    let b = 1u8;
    println!("{}", b.bitor(n));
    println!("{}", b.bitor(2u8));
    let t = true;
    println!("{}", t.bitor(false));
    let v: Vec<u32> = vec![1, 2, 4];
    println!("{}", v.iter().fold(0u32, |acc, x| acc.bitor(*x)));
}
