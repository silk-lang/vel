fn main() { let mut v = vec![1]; let r: &'static Vec<i32> = &v; v.push(2); println!("{:?}", r); }
