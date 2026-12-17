fn main() { let mut v = vec![1]; let r = &mut v; let w = v; r.push(1); drop(w); }
