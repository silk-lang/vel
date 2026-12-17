fn main() {
    let s = "a,b,,c,";
    println!("{:?}", "a b c".rsplitn(1, ' ').collect::<Vec<_>>());
}
