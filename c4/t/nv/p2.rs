fn main() {
    let g = || loop {};
    let b = Some(2i64).unwrap_or_else(g);
    let h = |x: u8| -> u8 { if x > 0 { return x; } panic!() };
    println!("{} {}", b, h(3));
}
