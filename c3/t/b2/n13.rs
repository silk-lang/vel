fn main() { let mut v: Vec<&u32> = Vec::new(); for i in 0..3u32 { let x = i; v.push(&x); } println!("{:?}", v); }
