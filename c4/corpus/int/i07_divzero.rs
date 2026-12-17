fn main() {
    let z = std::hint::black_box(0i32);
    println!("{}", 10 / std::hint::black_box(3));
    println!("{}", 10 % z);
}
