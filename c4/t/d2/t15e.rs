use std::sync::mpsc;
fn main() {
    let (tx, _rx) = mpsc::channel::<Box<dyn FnOnce() -> i32 + Send>>();
    let i = 3; tx.send(Box::new(move || i * 3)).unwrap();
}
