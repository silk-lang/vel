use std::rc::Rc; use std::fmt::Debug;
trait Hello { fn hi(&self) -> String; }
struct B; impl Hello for B { fn hi(&self) -> String { "B".into() } }
impl Hello for i32 { fn hi(&self) -> String { format!("i{}", self) } }
struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop D{}", self.0); } }
impl Hello for D { fn hi(&self) -> String { format!("D{}", self.0) } }
fn main() {
    let v = vec![Box::new(B) as Box<dyn Hello>, Box::new(3)];
    for h in &v { println!("{}", h.hi()); }
    let r = Rc::new(D(1)) as Rc<dyn Hello>;
    let r2 = r.clone();
    println!("{} {}", r2.hi(), Rc::strong_count(&r));
    let s = Box::new([1, 2, 3]) as Box<[i32]>;
    println!("{:?} {}", s, s.len());
    let dd = Box::new(D(2)) as Box<dyn Hello>;
    let dbg = Box::new(5u8) as Box<dyn Debug>;
    println!("{} {:?}", dd.hi(), dbg);
    let same = Box::new(7) as Box<i32>;
    println!("{}", same);
}
