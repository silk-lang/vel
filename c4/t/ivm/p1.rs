trait Tr { fn f(&self) -> &'static str; }
impl Tr for i64 { fn f(&self) -> &'static str { "i64" } }
trait Two { fn g(self) -> u32; }
impl Two for i32 { fn g(self) -> u32 { 32 } }
impl Two for i64 { fn g(self) -> u32 { 64 } }
trait Fl { fn h(&self) -> f64; }
impl Fl for f32 { fn h(&self) -> f64 { 32.0 } }
impl Fl for f64 { fn h(&self) -> f64 { *self * 2.0 } }
fn main() {
    let x = 5;
    println!("{}", x.f());
    let y: i64 = x + 1;
    println!("{} {}", y, 7.g());
    let z = 3; let w: i64 = 4;
    println!("{}", z.g() + w.g());
    let q = 1.5;
    println!("{}", q.h());
    let a = 10; let b = 20;
    println!("{:?} {} {}", a.partial_cmp(&b), a.min(b), b.clamp(0, 15));
    let v = vec![4, 9, 2];
    println!("{:?}", v.iter().copied().reduce(|a, b| a.max(b)));
    let mut s = vec![5, 3, 8]; s.sort_by(|a, b| a.cmp(b).reverse()); println!("{:?}", s);
    println!("{}", 2.0_f64.max(1.0) + 3.0f32.min(1.0) as f64);
    let m = 3; println!("{}", m.to_string() + &4.to_string());
    let e = 1.0; println!("{}", e.clone() + 1.0);
}
