macro_rules! l { () => { (line!(), column!()) }; }
macro_rules! l2 { () => { l!() }; }


fn main() {
    println!("{:?}", l!());
    println!("{:?} {:?}", l2!(), (line!(), column!()));
    let f = file!(); println!("{}", f);
}
