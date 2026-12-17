fn main() { let x = 5u32; println!("{:>w$}|{:.p$}", x as f64 / 2.0, 1.0f64 / 3.0, w = 2 + 4, p = 1 + 1); }
