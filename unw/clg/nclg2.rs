fn cap<T>(t: T) -> impl Fn() + Send { move || { let _ = &t; } }
fn main() { cap(std::rc::Rc::new(1))(); }
