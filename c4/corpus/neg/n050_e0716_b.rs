fn main() { let v: &Vec<i32> = { &vec![1] }; let s = String::from("a"); let x: &str = &(s + "b"); let p; { p = &String::new().len(); } println!("{v:?}{x}{p}"); }
