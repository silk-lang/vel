fn main() { let mut v = vec![1]; let r = &mut v; let s = &*r; r.push(s.len()); let _ = s.len(); }
