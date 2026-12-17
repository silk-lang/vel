#[derive(Debug, Default)] struct D { x: i32, o: Option<Box<D>> } fn main() { println!("{:?}", D::default()); }
