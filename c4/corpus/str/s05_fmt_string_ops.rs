use std::fmt::Write;
fn main() {
    let mut s = String::with_capacity(4);
    for i in 0..5 { write!(s, "{i},").unwrap(); }
    println!("{s}");
    let v: Vec<String> = (1..4).map(|i| format!("<{:02}>", i)).collect();
    println!("{}", v.concat());
    let t = format!("{:>width$}", "r", width = 4);
    println!("[{t}]");
    let n: Option<&str> = None;
    println!("{}", n.unwrap_or("none"));
    println!("{}", n.map_or(0, |s| s.len()));
    println!("{}", "abc".chars().all(char::is_alphabetic));
    let parts: Vec<i32> = "1 2 3 x 4".split(' ').filter_map(|p| p.parse().ok()).collect();
    println!("{:?}", parts);
    let res: Result<Vec<i32>, _> = "1 2 x".split(' ').map(|p| p.parse::<i32>()).collect();
    println!("{:?}", res);
    let total: i32 = "1,2,3".split(',').map(|x| x.parse::<i32>().unwrap()).sum();
    println!("{total}");
    let caps: String = "hello world".split(' ').map(|w| { let mut c = w.chars(); match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => String::new() } }).collect::<Vec<_>>().join(" ");
    println!("{caps}");
    println!("{}", "x".len() + "yz".len());
    let mut chars: Vec<char> = "hello".chars().collect(); chars.sort(); chars.dedup();
    println!("{:?}", chars);
    println!("{:?}", "AbC".chars().map(|c| if c.is_uppercase() { c.to_ascii_lowercase() } else { c.to_ascii_uppercase() }).collect::<String>());
}
