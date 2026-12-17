fn main() { let mut v = vec![1usize]; let r = &mut v; v.push(1); r.len(); let s = &v; s.len(); }
