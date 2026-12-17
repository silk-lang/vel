fn mk<const M: usize>() -> [u8; M] { [7u8; M] }
fn main() { println!("{:?}", mk::<2>()); }
