fn eat(s: String) {} fn main() { let s = String::new(); let r = &s; eat(s); println!("{r}"); }
