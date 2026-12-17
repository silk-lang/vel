#[derive(Debug)]
enum E { A, B(i32, i32), C { x: u8, y: Option<Box<E>> } }
fn main() {
    let v = vec![E::A, E::B(1, 2), E::C { x: 7, y: Some(Box::new(E::A)) }, E::C { x: 0, y: None }];
    println!("{:?}", v);
    println!("{:#?}", v);
    let r: Result<i32, String> = Err("bad".into());
    let o: Option<Result<(), ()>> = Some(Ok(()));
    println!("{:?} {:?} {:#?}", r, o, (1, "a", 'c'));
}
