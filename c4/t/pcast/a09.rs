fn main() { let a = [1u8; 4]; let p = &a as *const [u8; 4]; let _s = p as *const [u16]; }
