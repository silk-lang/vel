fn main() {
    let s = "a,b,,c,";
    println!("{:?}", ",".split_terminator(',').collect::<Vec<_>>());
}
