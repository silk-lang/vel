fn main() {
    let p = (String::from("a"), String::from("b"));
    let c4 = || { drop(p.0); };
    c4();
    println!("{}", p.0);
}
