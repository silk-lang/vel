fn main() {
    let s = String::from("x");
    let r: (String, &String);
    r = (String::from("y"), &s);
    println!("{} {}", r.0, r.1);
    drop(s);
}
