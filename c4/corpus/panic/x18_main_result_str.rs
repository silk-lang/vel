fn main() -> Result<(), String> { let x: Result<i32, String> = Err("bad \"input\"".into()); let v = x?; println!("{v}"); Ok(()) }
