fn main() {
    let s = "a,b,,c,";
    println!("{:?}", "a1b22c".matches(char::is_numeric).collect::<Vec<_>>());
}
