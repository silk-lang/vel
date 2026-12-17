fn main() {
    let v = vec![1, 2, 2, 5];
    println!("{} {} {}", v.is_sorted(), [3, 1].is_sorted(), Vec::<i32>::new().is_sorted());
    println!("{} {}", [1.0, f64::NAN].is_sorted(), [0.5f64, 1.0].is_sorted());
    println!("{}", v.is_sorted_by(|a, b| a < b));
    println!("{}", v.is_sorted_by(|a, b| a <= b));
    println!("{}", ["bb", "a", "ccc"].is_sorted_by_key(|s| s.len()));
    println!("{}", ["a", "bb", "ccc"].is_sorted_by_key(|s| s.len()));
    println!("{} {}", v.iter().is_sorted(), v.iter().rev().is_sorted_by_key(|&x| -x));
    let words = vec![String::from("x"), String::from("y")];
    let r: &[String] = &words;
    println!("{}", r.is_sorted_by(|a, b| a.len() <= b.len()));
}
