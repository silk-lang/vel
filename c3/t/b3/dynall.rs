use std::io::{Read, Write, BufRead, Cursor, Seek};
use std::fmt::{Debug, Display, Write as FW};
use std::hash::Hasher;
use std::error::Error;
fn main() {
    let a: Box<dyn DoubleEndedIterator<Item = u8>> = Box::new(vec![1u8, 2].into_iter());
    let b: Box<dyn ExactSizeIterator<Item = u8>> = Box::new(vec![1u8].into_iter());
    let mut r: Box<dyn Read> = Box::new(Cursor::new(vec![1u8, 2]));
    let mut w: Box<dyn Write> = Box::new(Vec::<u8>::new());
    let br: Box<dyn BufRead> = Box::new(Cursor::new(b"x\ny".to_vec()));
    let mut fw: Box<dyn FW> = Box::new(String::new());
    let mut h: Box<dyn Hasher> = Box::new(std::collections::hash_map::DefaultHasher::new());
    let e: Box<dyn Error> = Box::new(std::fmt::Error);
    let d: Box<dyn Debug> = Box::new(1); let s: Box<dyn Display> = Box::new(2);
    let mut sk: Box<dyn Seek> = Box::new(Cursor::new(vec![0u8]));
    let mut buf = [0u8; 2]; let n = r.read(&mut buf).unwrap(); w.write_all(b"hi").unwrap(); fw.write_str("q").unwrap(); h.write_u8(1);
    let it: &mut dyn Iterator<Item = u8> = &mut vec![5u8].into_iter();
    println!("{:?} {} {} {} {} {:?} {} {} {:?} {}", a.rev().collect::<Vec<_>>(), b.len(), n, br.lines().count(), e, d, s, h.finish() > 0, it.next(), sk.stream_position().unwrap());
}
