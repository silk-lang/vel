struct E(u8); fn main() { let bb = Box::new(Box::new(E(30))); let inner: Box<E> = *bb; }
