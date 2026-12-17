fn main() {
    let s = "a,b,,c,";
    println!("{:?}", s.rsplitn(10, ',').collect::<Vec<_>>());
}
