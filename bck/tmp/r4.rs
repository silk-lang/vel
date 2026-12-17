fn main() { let bb = Box::new(Box::new(30u8)); let inner = *bb; }
