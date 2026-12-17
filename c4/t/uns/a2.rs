use std::rc::Rc;
trait Animal { fn name(&self) -> String; }
struct Dog;
impl Animal for Dog { fn name(&self) -> String { "dog".into() } }
fn main() {
    let d = Rc::new(Dog);
    let rc: Rc<dyn Animal> = d;
    println!("{}", rc.name());
}
