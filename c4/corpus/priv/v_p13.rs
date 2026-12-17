enum E { V { x: i32, y: i32 } } fn main() { let E::V { x, .. } = E::V { x: 1, y: 2 }; println!("{x}"); }
