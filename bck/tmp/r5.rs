struct E(u8); fn main() { let b = Box::new(E(30)); let i = *b; let _ = &b; }
