fn main() { let r: Result<u8, std::num::ParseIntError> = "x1".parse(); r.expect("parsing failed"); }
