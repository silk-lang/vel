fn main() { let x = 1u8; let _p = &x as *const u8 as *const u16; let v = vec![1u32]; let _q = &v[0] as *const u32 as usize; let _r = &v as *const Vec<u32> as *const u8; }
