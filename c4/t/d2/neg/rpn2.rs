fn f<const N: usize>() -> [String; N] { [String::new(); N] }
fn main() { let _ = f::<2>(); }
