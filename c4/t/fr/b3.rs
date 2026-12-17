fn main() {
    let v = vec![String::from("a"), String::from("b")];
    let j: String = v.iter().fold(String::new(), |acc, s| acc + s); println!("{}", j);
    let k = v.iter().fold(0, |acc, s| acc + s.len()); println!("{}", k);
    let m = v.into_iter().fold(String::new(), |mut acc: String, s: String| { acc.push_str(&s); acc }); println!("{}", m);
}
