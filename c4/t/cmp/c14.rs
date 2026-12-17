fn main() { let a: Option<Box<dyn Fn()>> = None; let _ = a.is_none(); let o = Some(3); println!("{}", o == Some(3)); }
