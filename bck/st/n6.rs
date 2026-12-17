fn keep(b: Box<dyn std::any::Any>) -> Box<dyn std::any::Any> { b }
fn main() { let a = 3; let b = keep(Box::new(&a)); println!("{}", b.is::<i32>()); }
