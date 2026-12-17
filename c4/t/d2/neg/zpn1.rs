fn main() { let mut m: [i32; 0] = []; println!("{:?} {}", m.iter_mut().next(), m.as_mut_ptr().is_null()); }
