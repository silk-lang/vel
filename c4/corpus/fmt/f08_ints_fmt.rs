fn main() {
    println!("{} {} {} {}", i8::MIN, i16::MIN, i32::MIN, i64::MIN);
    println!("{} {}", i128::MIN, u128::MAX);
    println!("{:x} {:o} {:b}", i128::MIN, u128::MAX, -1i16);
    println!("{:>40}", i128::MAX);
    println!("{:?} {:?}", 0u8, usize::MAX);
    println!("{:+} {:+}", 0, i64::MIN);
    println!("{:#?}", [1u8, 2]);
    println!("{:3}|{:<3}|{:^3}|", 7u8, 7i8, -7);
    println!("{:#06b} {:#4x}", 5, 255);
    println!("{:02}:{:02}:{:02}", 1, 2, 30);
    println!("{:e}", 1500i32);
    println!("{:e}", 0u8);
    println!("{:E}", 12345678u64);
}
