#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)] struct K(u8, #[allow(dead_code)] char);
fn main() {
    let v = vec![(1, 'a'), (3, 'b'), (2, 'c'), (3, 'd'), (1, 'e')];
    println!("{:?} {:?}", v.iter().max_by_key(|p| p.0), v.iter().min_by_key(|p| p.0));
    println!("{:?} {:?}", v.iter().max_by(|a, b| a.0.cmp(&b.0)), v.iter().min_by(|a, b| a.0.cmp(&b.0)));
    let w = vec![K(1, 'x'), K(1, 'y')];
    println!("{:?}", w.iter().map(|k| k.0).max());
    println!("{:?}", ["bb", "a", "cc"].iter().max_by_key(|s| s.len()));
    println!("{:?}", ["bb", "a", "cc", "d"].iter().min_by_key(|s| s.len()));
}
