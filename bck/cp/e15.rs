trait T { const C: u8; }
fn g<X: T>(v: u8) -> u8 { match v { X::NOPE => 1, _ => 2 } }
fn main() {}
