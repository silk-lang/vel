mod m { pub trait T { fn zed(&self) -> u8 { 0 } } impl T for u8 {} }
fn main() { let x = 5u8; let _ = x.zed(); }
