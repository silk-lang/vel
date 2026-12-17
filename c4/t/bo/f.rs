use std::ops::*;
fn main() {
    let a = 5i32.bitand(3);
    println!("{}", a + 1);
    let v = vec![1u8];
    let b = 2u64.add(1);
    println!("{}", b.max(2));
    let _ = v;
}
