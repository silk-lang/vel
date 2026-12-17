fn main() {
    let fs = [0.0f64, -0.0, 0.5, -0.5, 1.9, -1.9, 255.5, 256.0, -129.0, 1e10, -1e10, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 4294967295.9, 9.3e18, 1.8e19];
    for f in fs {
        println!("{:?}: u8 {} i8 {} u16 {} i16 {} u32 {} i32 {} u64 {} i64 {} u128 {} i128 {} usize {}", f,
            f as u8, f as i8, f as u16, f as i16, f as u32, f as i32, f as u64, f as i64, f as u128, f as i128, f as usize);
    }
    let g = [3.9f32, -3.9, f32::NAN, f32::MAX, 16777217.0];
    for f in g { println!("{} {} {} {}", f as i32, f as u64, f as i128, f as f64); }
    println!("{} {} {}", -1i32 as u32, -1i8 as u64, 300i32 as u8);
    println!("{} {} {}", 200u8 as i8, u64::MAX as i32, i64::MIN as i16);
    println!("{} {}", u128::MAX as f32, u128::MAX as f64);
    println!("{} {}", i128::MIN as f64, (1u128 << 100) as f64);
    println!("{} {}", u64::MAX as f64, i64::MAX as f32);
    println!("{} {}", 16777217i32 as f32, 9007199254740993i64 as f64);
    println!("{} {}", 'A' as u8, 'é' as u8);
    println!("{} {}", 0x41u8 as char, 233u8 as char);
    println!("{} {}", true as i32, false as u8);
    println!("{:?}", char::from_u32(0x1F600));
    println!("{:?}", char::from_u32(0xD800));
    println!("{:?}", char::from_digit(7, 10));
    println!("{:?}", 'z'.to_digit(36));
    println!("{}", 1e300f64 as f32);
    println!("{}", -1e-50f64 as f32);
    println!("{}", (0.1f32 + 0.2f32) as f64);
    let x: i64 = -3; println!("{}", x as usize);
    println!("{}", (-1i64) as u128);
    println!("{}", (u32::MAX as i32) as i64);
}
