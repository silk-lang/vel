fn main() {
    let mut v = vec![1];
    let w = vec![5];
    let c = |x: &Vec<i32>| x.len() + w.len();
    let n = c(&v);
    v.push(2);
    let d = |x: &str| -> String { format!("{}{}", x, w.len()) };
    let s = d("a");
    drop(w);
    println!("{} {} {:?}", n, s, v);
    let k = 3;
    let e = || k + 1;
    let m = e();
    println!("{}", m);
}
