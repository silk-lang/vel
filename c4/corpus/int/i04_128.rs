fn main() {
    let a: u128 = 0xDEAD_BEEF_CAFE_BABE_1234_5678_9ABC_DEF0;
    let b: u128 = 0x1_0000_0001;
    println!("{} {} {}", a / b, a % b, a.wrapping_mul(b));
    println!("{:x} {:X}", a >> 67, a << 13);
    let c: i128 = -170141183460469231731687303715884105728;
    println!("{} {} {}", c / 3, c % 7, (c + 1).abs());
    println!("{:?}", c.checked_neg());
    println!("{} {}", a.leading_zeros(), a.count_ones());
    println!("{:?} {:?}", u128::MAX.checked_add(1), i128::MAX.overflowing_add(1));
    println!("{}", (a as f64) / 1e30);
    let s: u128 = (1..=30u128).product();
    println!("{}", s);
    let v: i128 = "-123456789012345678901234567890".parse().unwrap();
    println!("{} {}", v, v * -2);
    println!("{}", u128::MAX.to_string().len());
    println!("{:?}", "340282366920938463463374607431768211456".parse::<u128>());
    println!("{}", i128::MIN.wrapping_div(-1));
    println!("{}", 10u128.pow(38));
    println!("{}", a.rotate_left(64) == a.swap_bytes().reverse_bits().rotate_left(64).reverse_bits().swap_bytes());
}
