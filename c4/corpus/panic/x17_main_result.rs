#[derive(Debug)] struct MyErr(u8);
fn main() -> Result<(), MyErr> { println!("work"); Err(MyErr(7)) }
