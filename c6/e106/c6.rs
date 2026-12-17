fn main() { let f: fn() -> &u8; let g: Box<dyn Fn(&u8, &u8) -> &u8>; }
