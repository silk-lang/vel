const L: usize = 3;
struct G<T, const N: usize> { a: [T; N] }
impl<T: Copy + std::fmt::Debug, const N: usize> G<T, N> { fn new(t: T) -> Self { G { a: [t; N] } } fn grid<const M: usize>(t: T) -> [[T; N]; M] { [[t; N]; M] } }
fn rep<const N: usize>() -> [Vec<u8>; N] { [const { Vec::new() }; N] }
fn tup<const N: usize>(x: (u8, u32)) -> [(u8, u32); N] { [x; N] }
fn main() {
    println!("{:?}", [7u8; L]);
    println!("{:?}", G::<u16, 4>::new(9).a);
    println!("{:?}", G::<char, 2>::grid::<3>('q'));
    println!("{:?}", rep::<3>());
    println!("{:?}", tup::<4>((1, 2)));
    println!("{:?}", G::<bool, 0>::new(true).a);
    let z: [i64; 6] = G::<i64, 6>::new(-1).a; println!("{}", z.iter().sum::<i64>());
}
