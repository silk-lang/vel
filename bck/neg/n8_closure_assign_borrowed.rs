fn main() { let mut o = Some(String::new()); let r = o.as_ref(); let mut c = || { o = None; }; c(); println!("{:?}", r); }
