use std::io::{Read, Write, BufRead, Cursor, Seek};
use std::hash::Hasher;
fn main() {
    let a: Box<dyn DoubleEndedIterator<Item = u8>> = Box::new(vec![1u8, 2].into_iter());
    let b: Box<dyn ExactSizeIterator<Item = u8>> = Box::new(vec![1u8].into_iter());
    let br: Box<dyn BufRead> = Box::new(Cursor::new(b"x\ny".to_vec()));
    let mut h: Box<dyn Hasher> = Box::new(std::collections::hash_map::DefaultHasher::new());
    let mut sk: Box<dyn Seek> = Box::new(Cursor::new(vec![0u8]));
    let it: &mut dyn Iterator<Item = u8> = &mut vec![5u8].into_iter();
    println!("{:?}", a.rev().count());
}
