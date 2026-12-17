fn mk<const M: usize>() -> [u8; M] { let a = [7u8; M]; a }
fn main() { println!("{:?}", mk::<2>()); }
