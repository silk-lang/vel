struct P; impl std::ops::Add<i64> for P { type Output = i64; fn add(self, o: i64) -> i64 { o } } fn main() { println!("{}", P + 5u8); }
