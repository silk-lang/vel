fn f(x: u32) -> u8 { match x { u32::MAX => 1, 0..=7 => 2, _ => 3 } }
fn main() { let v = std::hint::black_box([u32::MAX, 5, 100]); println!("{} {} {}", f(v[0]), f(v[1]), f(v[2])); }
