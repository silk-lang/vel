fn main() { let x = std::hint::black_box(3); let name = "abc"; if x > 5 { panic!("{x} {}", x + 1); } }
