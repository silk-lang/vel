fn z<const M: usize>() -> [(u8, u64); M] { [(1, 2); M] }
fn b<const M: usize>(v: bool) -> [bool; M] { [v; M] }
fn main() { println!("{:?} {:?} {:?} {:?}", z::<3>(), z::<0>(), b::<2>(true), b::<1>(false)); }
