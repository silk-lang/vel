fn f() -> impl Iterator<Item = u32> { (0..3).map(|x| x as i64) } fn main() { f(); }
