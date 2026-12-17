fn main() { let mut v = vec![1]; let mut c = || &mut v; c().push(2); }
