fn main() {
    let a = ["a", "b"];
    let s = a.concat();
    println!("{} {}", s, ["x", "y", "z"].join("-"));
    let v = vec![String::from("p"), String::from("q")];
    println!("{} {}", v.concat(), v.join(", "));
    let m = [[1, 2], [3, 4]];
    println!("{:?} {:?}", m.concat(), m.join(&0));
    let w = vec![vec![1u8], vec![2, 3]];
    println!("{:?} {:?}", w.concat(), w.join(&[9u8][..]));
    let mut mm = [[0u8; 2]; 2];
    let b: &mut [u8] = std::borrow::BorrowMut::borrow_mut(&mut mm[0]);
    b[1] = 7;
    println!("{:?}", mm);
}
