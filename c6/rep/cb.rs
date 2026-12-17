fn mk<const M: usize>() -> [Option<String>; M] { [const { None }; M] }
fn main() { let a: [Option<String>; 2] = [const { None }; 2]; let mut v: [Vec<u8>; 3] = [const { Vec::new() }; 3]; v[1].push(4); println!("{:?} {:?} {:?}", a, v, mk::<3>()); }
