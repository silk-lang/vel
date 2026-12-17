struct E(u8); fn main() { let bb: Box<Box<E>> = Box::new(Box::new(E(30))); let inner = *bb; let _x = inner.0; }
