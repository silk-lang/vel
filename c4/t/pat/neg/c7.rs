enum E { V { x: u8 } } fn main() { let E::V { y } = E::V { x: 1 }; }
