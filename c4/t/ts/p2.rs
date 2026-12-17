trait A { fn d(&self) -> i32 { 1 } }
trait B { fn d(self) -> i32 where Self: Sized { 2 } }
impl A for i32 {}
impl B for i32 {}
#[derive(Clone, Debug, PartialEq, PartialOrd)]
struct S(i32);
trait Show { fn show(&self) -> String; }
impl Show for S { fn show(&self) -> String { format!("{:?}", self) } }
fn main() {
    println!("{} {}", 1i32.d(), (&1i32).d());
    println!("{}", S(1).clone().show());
    let v = vec![3, 1, 2];
    println!("{:?} {:?}", v.iter().max(), v.iter().cmp([1].iter()));
    println!("{:?}", S(1).partial_cmp(&S(2)));
    println!("{}", std::cmp::max(1, 2).max(3));
}
