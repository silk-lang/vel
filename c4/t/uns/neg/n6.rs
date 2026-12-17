trait T {} struct S; impl T for S {} fn main() { let r: std::cell::RefCell<Box<dyn T>> = std::cell::RefCell::new(Box::new(S)); let x: Box<dyn T> = Box::new(5u8); }
