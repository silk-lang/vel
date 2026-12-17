use std::ops::Shr;
fn main() {
    let y: i32 = -16;
    let a: i32 = y.shr(1u32);
    println!("{}", a);
    println!("{}", 5u64.shr(1));
    let z = 5u64;
    println!("{}", z.shr(1));
}
