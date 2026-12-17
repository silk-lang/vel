use std::rc::Rc;
fn main() {
    let z = Rc::new(4);
    std::thread::spawn(move || { drop(z); });
}
