enum E { V { x: u8, w: u8 } }
fn main() { let E::V { y } = E::V { x: 1, w: 2 }; }
