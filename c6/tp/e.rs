fn main() { let mut v = vec![1usize]; let keep; v.push({ let r = &v; keep = r; 1 }); println!("{:?}", keep); }
