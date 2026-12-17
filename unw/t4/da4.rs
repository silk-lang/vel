// negative: must be rejected like rustc
fn main() {
    let a = 1;
    let b = 2;
    (a, b) = (3, 4);
    println!("{} {}", a, b);
}
