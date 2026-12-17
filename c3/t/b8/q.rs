const fn sz<T>(n: usize) -> usize { core::mem::size_of::<T>() + n }
const fn f() -> usize { sz::<u64>(2) }
const C: usize = f(); fn main() { println!("{}", C); }
