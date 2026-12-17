trait T { const C: u8; } impl T for u8 { const C: u8 = 1; }
fn main() { let x = T::C; }
