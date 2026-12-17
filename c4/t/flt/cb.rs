fn main() {
    let x: f64 = std::hint::black_box(100.0);
    println!("{} {}", x.cbrt(), 0.3f64.cbrt());
}
