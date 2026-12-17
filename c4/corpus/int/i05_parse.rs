fn main() {
    for s in ["42", "-42", "+42", "", " 1", "1 ", "256", "-0", "0x10", "1_000", "-", "+"] {
        println!("{:?}: u8 {:?} i32 {:?}", s, s.parse::<u8>(), s.parse::<i32>());
    }
    for s in ["1.5", "-0", "inf", "-inf", "NaN", "nan", "1e400", "1e-400", ".5", "5.", "abc", "", "1_0", "+3", "infinity", "0x1"] {
        match s.parse::<f64>() { Ok(v) => println!("{:?} ok {:?}", s, v), Err(e) => println!("{:?} err {} / {:?}", s, e, e) }
    }
    match "300".parse::<u8>() { Err(e) => println!("{}", e), Ok(_) => {} }
    match "".parse::<u8>() { Err(e) => println!("{}", e), Ok(_) => {} }
    match "-1".parse::<u8>() { Err(e) => println!("{} {:?}", e, e.kind()), Ok(_) => {} }
    match "-200".parse::<i8>() { Err(e) => println!("{} {:?}", e, e.kind()), Ok(_) => {} }
    match "x".parse::<bool>() { Err(e) => println!("{} {:?}", e, e), Ok(_) => {} }
    println!("{:?} {:?}", "true".parse::<bool>(), "ab".parse::<char>());
    match "ab".parse::<char>() { Err(e) => println!("{}", e), Ok(_) => {} }
    println!("{:?}", i64::from_str_radix("-ff", 16));
    println!("{:?}", u32::from_str_radix("zz", 36));
    println!("{:?}", u8::from_str_radix("102", 2));
}
