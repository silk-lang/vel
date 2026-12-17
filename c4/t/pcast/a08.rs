fn main() { let t = (1u8, 2u8); let p = &t as *const (u8, u8); let _s = p as *mut str; }
