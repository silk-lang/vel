trait T {} fn main() { let b = Box::new(3u8) as Box<dyn T>; }
