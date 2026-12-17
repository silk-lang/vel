struct C(u32);
impl Iterator for C { type Item = u32; fn next(&mut self) -> Option<u32> { if self.0 == 0 { None } else { self.0 -= 1; Some(self.0 + 1) } } }
fn main() {
    let a: u32 = C(3).sum(); println!("{}", a);
    let b: u32 = C(3).chain(C(2)).sum(); println!("{}", b);
}
