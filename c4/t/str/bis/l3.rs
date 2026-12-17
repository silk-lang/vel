fn main() {
    let s = "a,b,,c,";
    println!("{:?}", s.split_terminator(',').collect::<Vec<_>>());
}
