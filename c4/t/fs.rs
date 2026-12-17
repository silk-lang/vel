fn main() {
    let v: Vec<f64> = vec![];
    println!("{:?} {:?}", v.iter().sum::<f64>(), v.iter().product::<f64>());
    let w = vec![-0.0f64];
    println!("{:?}", w.iter().sum::<f64>());
}
