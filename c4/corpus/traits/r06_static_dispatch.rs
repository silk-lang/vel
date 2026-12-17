trait Hello { fn hi(&self) -> String { "default".into() } }
struct A; struct B;
impl Hello for A {}
impl Hello for B { fn hi(&self) -> String { "B".into() } }
impl Hello for i32 { fn hi(&self) -> String { format!("i32 {}", self) } }
impl<T: Hello> Hello for Vec<T> { fn hi(&self) -> String { self.iter().map(|x| x.hi()).collect::<Vec<_>>().join("+") } }
impl<T: Hello + ?Sized> Hello for Box<T> { fn hi(&self) -> String { format!("box({})", (**self).hi()) } }
trait Zero { fn zero() -> Self; }
impl Zero for i64 { fn zero() -> Self { 0 } }
impl Zero for String { fn zero() -> Self { String::from("0") } }
fn z<T: Zero>() -> T { T::zero() }
struct Counter { n: u32 }
impl Counter { fn new() -> Self { Counter { n: 0 } } fn inc(&mut self) -> &mut Self { self.n += 1; self } fn get(&self) -> u32 { self.n } }
trait Visitor { fn visit(&mut self, n: i32); }
struct Sum(i32);
impl Visitor for Sum { fn visit(&mut self, n: i32) { self.0 += n; } }
fn walk(v: &mut dyn Visitor, xs: &[i32]) { for &x in xs { v.visit(x); } }
fn main() {
    println!("{} {} {}", A.hi(), B.hi(), 7.hi());
    println!("{}", vec![A, A].hi());
    println!("{}", vec![Box::new(B) as Box<dyn Hello>, Box::new(3)].hi());
    let e: i64 = z(); let s: String = z(); println!("{} {}", e, s);
    println!("{}", Counter::new().inc().inc().inc().get());
    let mut s = Sum(0); walk(&mut s, &[1, 2, 3]); println!("{}", s.0);
    println!("{}", <A as Hello>::hi(&A));
    println!("{}", Hello::hi(&B));
}
