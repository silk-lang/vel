fn main() {
    let s = "a,b,,c,";
    println!("{:?}", "a,b;c".split_inclusive(|c| c == ',' || c == ';').collect::<Vec<_>>());
}
