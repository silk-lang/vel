use std::ops::Shr;
fn main() {
    let y: i32 = -16;
    println!("{}", y.shr(1));
    println!("{}", y.shr(1u8));
    println!("{}", 5u64.shr(1));
}
