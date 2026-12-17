fn main() {
    let s = String::from("abc");
    let c = move || { let d = move || s.len(); d() };
    println!("{}", c());
    println!("{}", c());
}
