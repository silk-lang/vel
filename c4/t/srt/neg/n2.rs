fn main() { let v = vec![1, 2]; println!("{}", v.is_sorted_by(|a, b| a.cmp(b))); }
