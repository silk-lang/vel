fn main() { let mut o: Option<&u32> = None; for i in 0..3u32 { let x = i; o = Some(&x); } println!("{:?}", o); }
