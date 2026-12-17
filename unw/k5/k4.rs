fn main() {
    let t = String::from("bb");
    let b: Box<dyn Fn() -> usize> = Box::new(move || { let x = t; x.len() });
    println!("{}", b());
}
