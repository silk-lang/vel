use std::rc::Rc; use std::sync::Arc;
trait Animal { fn name(&self) -> String; }
struct Dog;
impl Animal for Dog { fn name(&self) -> String { "dog".into() } }
fn main() {
    let rc: Rc<dyn Animal> = Rc::new(Dog);
    let ar: Arc<dyn Animal> = Arc::new(Dog);
    let b: Box<dyn Animal> = Box::new(Dog);
    let v: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Dog)];
    let r = &Dog as &dyn Animal;
    let s: Rc<[i32]> = Rc::new([1, 2, 3]);
    println!("{} {} {} {} {} {:?}", rc.name(), ar.name(), b.name(), v.len(), r.name(), s);
}
