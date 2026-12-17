use std::any::Any;
fn main() {
    let x: Box<dyn Any> = Box::new(1);
    println!("{:?}", x.downcast_ref::<i32>());
    let y: Box<dyn Any + Send> = Box::new(2);
    println!("{:?}", y.downcast_ref::<i32>());
    let z: Box<dyn Any + Send> = Box::new(2.5);
    println!("{:?}", z.downcast_ref::<f64>());
    let r = std::panic::catch_unwind(|| std::panic::resume_unwind(Box::new(6)));
    println!("{:?}", r.unwrap_err().downcast_ref::<i32>());
    let r = std::panic::catch_unwind(|| std::panic::panic_any(7));
    println!("{:?}", r.unwrap_err().downcast_ref::<i32>());
}
