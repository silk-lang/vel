fn f(a: [u8; 2]) -> u8 { a[3] }
fn main() { let v = vec![1]; let s = &v[..]; println!("{} {}", s[5], f([1, 2])); }
