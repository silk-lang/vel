fn f(x: u8) -> u8 { x + 200 }
fn main() {
    let v = std::hint::black_box(100u8);
    println!("start");
    println!("{}", f(v));
}
