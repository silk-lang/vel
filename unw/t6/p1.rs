fn main() { let a = std::hint::black_box(i32::MIN); let r = std::panic::catch_unwind(|| a.abs()); println!("{:?}", r.is_err());
 let b = std::hint::black_box(3u8); println!("{}", b.wrapping_mul(b)); }
