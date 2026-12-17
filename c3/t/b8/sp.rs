fn main() {
    let a: i8 = -120;
    let b: i16 = -32000;
    let c: i32 = -2_000_000_000;
    let d: i64 = -9_000_000_000_000_000_000;
    let e: i128 = -170_141_183_460_469_231_731_687_303_715_884_105_000;
    let f: isize = -42;
    println!("{},{},{},{},{},{}", a / 3, b >> 4, c.wrapping_mul(3), d / -7, e % 97, f.abs());
    println!("{},{},{:?},{}", i8::MIN.saturating_sub(1), i32::MAX.wrapping_add(1), i64::MAX.checked_add(1), i128::MIN.wrapping_neg() == i128::MIN);
}
