fn main() { let mut v: Vec<&u32> = vec![]; let mut r: &u32 = &0; for i in 0..3u32 { let x = i; r = &x; v.push(r); } println!("{:?}", v); }
