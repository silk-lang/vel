use std::sync::mpsc;
fn main() {
    let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() -> i32 + Send>>();
    let worker = std::thread::spawn(move || { let mut s = 0; for f in rx { s += f(); } s });
    for i in 1..=4 { tx.send(Box::new(move || i * 3)).unwrap(); }
    drop(tx);
    println!("{}", worker.join().unwrap());
}
