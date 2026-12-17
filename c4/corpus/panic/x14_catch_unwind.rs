use std::panic;
fn main() {
    let r = panic::catch_unwind(|| { panic!("inner {}", 1); });
    println!("caught {}", r.is_err());
    let r2 = panic::catch_unwind(|| 5);
    println!("{:?}", r2);
    let r3 = panic::catch_unwind(|| { let v: Vec<i32> = vec![]; v[0] });
    match r3 { Err(e) => println!("{:?}", e.downcast_ref::<String>()), Ok(_) => {} }
    let r4 = panic::catch_unwind(|| { panic!("static str"); });
    match r4 { Err(e) => println!("{:?}", e.downcast_ref::<&str>()), Ok(_) => {} }
    println!("done");
}
