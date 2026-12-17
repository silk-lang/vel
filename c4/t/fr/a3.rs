fn e() -> impl Iterator<Item = u32> { 0.. }
fn f() -> impl Iterator<Item = u64> { (0..3).map(|x| x + 1) }
fn g() -> impl Iterator<Item = u8> { vec![1, 2].into_iter() }
fn main() { println!("{:?} {:?} {:?}", e().take(2).collect::<Vec<_>>(), f().collect::<Vec<_>>(), g().collect::<Vec<_>>()); }
