fn main() { let mut m = vec![1]; let a = (m.iter_mut().next(), m.as_mut_ptr()); let _ = a; }
