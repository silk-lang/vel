use std::any::Any;
fn takes(b: Box<dyn Any + Send + Sync>) -> bool { b.is::<i32>() }
fn main() {
    let a: Box<dyn Any + Send> = Box::new((1, 2.0));
    println!("{}", a.is::<(i32, f64)>());
    println!("{}", takes(Box::new(3)));
    let s: &(dyn Any + Send) = &4;
    println!("{:?}", s.downcast_ref::<i32>());
    let v: Vec<Box<dyn Any + Send>> = vec![Box::new(1), Box::new([1u8, 2]), Box::new(-1.5)];
    println!("{} {} {}", v[0].is::<i32>(), v[1].is::<[u8; 2]>(), v[2].is::<f64>());
    let r = std::panic::catch_unwind(|| std::panic::resume_unwind(Box::new(6)));
    println!("{:?}", r.unwrap_err().downcast_ref::<i32>());
}
