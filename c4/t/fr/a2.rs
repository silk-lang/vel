fn evens() -> impl Iterator<Item = u32> { (0..).filter(|x| x % 2 == 0) }
fn main() { println!("{:?}", evens().take(3).collect::<Vec<_>>()); }
