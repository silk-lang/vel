fn main() {
    let p = (String::from("a"), String::from("b"));
    let c4 = || { let d = move || p.0.len(); d() };
    println!("{}", c4());
    println!("{}", p.0);
}
