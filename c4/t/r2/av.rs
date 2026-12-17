enum E { V { a: u8 } } type A = E; fn main() { let A::V { a } = (A::V { a: 9 }); println!("{a}"); }
