fn main() {
    let mut o4: Option<Vec<i32>> = None; o4.get_or_insert_with(|| Vec::new()).push(1); println!("{:?}", o4);
}
