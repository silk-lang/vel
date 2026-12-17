fn main() { let m = "xyx".split_terminator("x"); let r = m.rev(); println!("{:?}", r.count()); }
