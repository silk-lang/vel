use std::fmt::Debug;
fn show(v: &[&dyn Debug]) -> usize { v.len() }
fn main() {
    println!("{}", show(&[&1, &"s"]));
    let a: [&dyn Debug; 2] = [&1, &"s"]; println!("{:?}", a);
    let b: &[&dyn Debug] = &[&1u8, &2.5]; println!("{:?}", b);
    let c: Vec<Box<dyn Debug>> = vec![Box::new(1), Box::new("x")]; println!("{:?}", c);
}
