fn main() { let mut v = vec![1]; let mut refs = vec![]; for _ in 0..2 { refs.push(&mut v); } }
