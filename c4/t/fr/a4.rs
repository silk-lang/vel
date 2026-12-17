fn f() -> impl Iterator<Item = u64> { (0u64..3).map(|x| x + 1) }
fn h() -> impl Iterator<Item = u64> { (0..3u64).map(|x| x * 2).filter(|x| x % 2 == 0) }
fn k() -> impl Fn(u8) -> u16 { |x| x as u16 + 1 }
fn main() { println!("{:?} {:?} {}", f().collect::<Vec<_>>(), h().collect::<Vec<_>>(), k()(3)); }
