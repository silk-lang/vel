fn main() {
    let s = std::hint::black_box(33u32);
    println!("{}", 1u32 << (s - 2));
    println!("{}", 1u32 << s);
}
