struct S { a: i32 } fn main() { let s = S { a: 1 }; let S { a } = s; println!("{a}"); }
