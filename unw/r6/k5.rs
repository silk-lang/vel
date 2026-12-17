fn main() {
    let a = [String::from("p"), String::from("q")];
    let v = [vec![1u8], vec![2]];
    let w: Vec<&[u8]> = vec![&[3u8][..], &[4u8][..]];
    println!("{} {:?} {:?} {}", a.concat(), v.concat(), w.concat(), ["a", "b"].join("-"));
}
