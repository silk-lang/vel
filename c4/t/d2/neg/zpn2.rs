fn main() { let mut m = vec![1]; println!("{:?} {}", m.iter_mut().next(), m.as_mut_ptr().is_null()); }
