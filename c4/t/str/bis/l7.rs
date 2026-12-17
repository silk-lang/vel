fn main() {
    let s = "a,b,,c,";
    println!("{:?}", s.rsplitn(2, ',').collect::<Vec<_>>());
}
