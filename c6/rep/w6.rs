fn mk<const M: usize>(x: u8) -> [u8; M] { [x; M] }
fn main() { println!("{:?}", mk::<3>(7)); }
