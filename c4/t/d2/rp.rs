fn mk<T: Copy + Default, const N: usize>() -> [T; N] { [T::default(); N] }
fn mk2<T: Copy, const N: usize>(t: T) -> [T; N] { [t; N] }
fn main() { let a: [u8; 5] = mk(); println!("{:?}", a); let b: [u8; 5] = mk2(3); println!("{:?}", b); let c: [u16; 3] = mk(); println!("{:?}", c); let d = [u8::default(); 4]; println!("{:?}", d); }
