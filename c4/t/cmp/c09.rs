use std::rc::Rc; fn main() { let a = Rc::new(5); println!("{}", a == Rc::new(5)); }
