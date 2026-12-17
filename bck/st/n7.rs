fn main() { let x: Option<&i32>; { x = Some(&String::from("a").len().min(3)); } let _ = x; let v = &vec![1]; println!("{:?}", v); let w = { &String::from("q") }; println!("{}", w); }
