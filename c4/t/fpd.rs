fn id(x: i32) -> i32 { x }
fn main() { let f: fn(i32) -> i32 = id; println!("{}", format!("{:?}", f).starts_with("0x")); let p: *const String = std::ptr::null(); println!("{:?}", p); }
