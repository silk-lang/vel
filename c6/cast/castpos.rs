use std::fmt::Debug;
struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
trait Speak { fn say(&self) -> String; }
impl Speak for D { fn say(&self) -> String { format!("d{}", self.0) } }
fn main() {
    let s = String::from("ab");
    let f = Box::new(|| s.len()) as Box<dyn Fn() -> usize>;
    let g = Box::new(move |x: u32| x * 2) as Box<dyn Fn(u32) -> u32>;
    let d = Box::new(D(1)) as Box<dyn Speak>;
    let v: Vec<Box<dyn Speak>> = vec![Box::new(D(2)) as Box<dyn Speak>, d];
    let arr = Box::new([1, 2, 3]) as Box<[i32]>;
    let dbg = Box::new(vec![1u8]) as Box<dyn Debug>;
    println!("{} {} {:?} {:?} {}", f(), g(4), arr, dbg, v.iter().map(|x| x.say()).collect::<Vec<_>>().join(","));
    drop(v);
    println!("end");
}
