#![allow(dead_code)]
use std::mem::offset_of;
#[repr(packed)] struct P { a: u8, b: bool, c: u32 }
#[repr(packed(2))] struct Q { a: u8, b: u32, c: bool }
fn main() { println!("{} {} {}", offset_of!(P, a), offset_of!(P, b), offset_of!(P, c)); println!("{} {} {}", offset_of!(Q, a), offset_of!(Q, b), offset_of!(Q, c)); }
