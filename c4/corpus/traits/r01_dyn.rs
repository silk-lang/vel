trait Named { fn name(&self) -> String; fn greet(&self) -> String { format!("Hello, {}", self.name()) } }
trait Animal: Named { fn sound(&self) -> &'static str; fn speak(&self) -> String { format!("{} says {}", self.name(), self.sound()) } }
struct Dog; struct Cat { n: u8 }
impl Named for Dog { fn name(&self) -> String { "Dog".into() } }
impl Animal for Dog { fn sound(&self) -> &'static str { "woof" } }
impl Named for Cat { fn name(&self) -> String { format!("Cat{}", self.n) } fn greet(&self) -> String { "meow hi".into() } }
impl Animal for Cat { fn sound(&self) -> &'static str { "meow" } fn speak(&self) -> String { "...".into() } }
fn all(v: &[Box<dyn Animal>]) { for a in v { println!("{} | {} | {}", a.speak(), a.greet(), a.sound()); } }
fn as_named(a: &dyn Animal) -> &dyn Named { a }
fn main() {
    let v: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat { n: 2 })];
    all(&v);
    for a in &v { println!("{}", as_named(a.as_ref()).greet()); }
    let r: &dyn Named = &Cat { n: 9 };
    println!("{}", r.name());
    let rc: std::rc::Rc<dyn Animal> = std::rc::Rc::new(Dog);
    println!("{}", rc.speak());
    println!("{}", std::mem::size_of::<&dyn Animal>() == 2 * std::mem::size_of::<usize>());
}
