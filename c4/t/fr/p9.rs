use std::ops::Add;
#[derive(Debug, Clone, Copy)] struct P(i32);
impl Add for P { type Output = P; fn add(self, o: P) -> P { P(self.0 + o.0) } }
impl<'a> Add<&'a P> for P { type Output = P; fn add(self, o: &P) -> P { P(self.0 * o.0) } }
fn counter() -> impl FnMut() -> u64 { let mut c = 10; move || { c += 1; c } }
fn sq() -> impl Fn(i8) -> i64 { |x| x as i64 * 1000 }
fn main() {
    let p = P(3); let q = P(4);
    println!("{:?} {:?}", p + q, p + &q);
    let mut c = counter(); c(); println!("{}", c());
    println!("{}", sq()(-7));
    let x = 7u8; let r = &x; println!("{} {} {}", r << 1, 1u8 << r, r >> &1u32);
    let b = true; println!("{} {}", &b & true, b | &false);
    let mut f = 1.5f32; f *= &2.0; f -= &0.5; println!("{}", f);
    let s = String::from("x"); let t = String::from("y"); let u = s + &t + &t; println!("{}", u);
    let mut acc = String::new(); for w in ["a", "b"].iter() { acc += w; acc += &w.repeat(2); } println!("{}", acc);
    let n = &-3i64; println!("{} {}", -n, !&5u8);
    println!("{}", (1..=4u32).map(|i| &i * 2).sum::<u32>());
    let v = vec![1u64, 2, 3]; let m: u64 = v.iter().fold(1, |a, x| a * x); println!("{}", m);
}
