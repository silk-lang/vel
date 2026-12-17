fn main() {
    let v = std::hint::black_box(i8::MIN);
    println!("{}", -(v + 1));
    println!("{}", -v);
}
