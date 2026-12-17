#[derive(Debug, Default)] struct D { x: i32, y: u8 } fn main() { let d = D { x: 1, ..Default::default() }; println!("{:?}", d); }
