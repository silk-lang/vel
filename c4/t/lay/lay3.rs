#![allow(dead_code)]
macro_rules! off { ($s:expr, $($f:tt),*) => {{ let b = &$s as *const _ as usize; let mut v = Vec::new(); $( v.push(&$s.$f as *const _ as usize - b); )* v }} }
struct S0 { f0: (u8, u16), f1: [u8; 3] }
struct S1 { f0: bool, f1: [u16; 3] }
struct S2 { f0: u8, f1: Option<u8> }
struct S3 { f0: u64, f1: u8 }
struct S4 { f0: u32, f1: u16 }
struct S5 { f0: bool, f1: Option<u8> }
struct S6 { f0: u64, f1: char }
struct S7 { f0: [u16; 3], f1: u16 }
struct S8 { f0: (u8, u16), f1: u64 }
struct S9 { f0: u8, f1: u64 }
struct S10 { f0: char, f1: [u8; 3] }
struct S11 { f0: u32, f1: char }
struct S12 { f0: u32, f1: u16 }
struct S13 { f0: u32, f1: (u8, u16) }
struct S14 { f0: (u8, u16), f1: Option<u8> }
struct S15 { f0: u32, f1: u32 }
struct S16 { f0: u8, f1: u8 }
struct S17 { f0: u64, f1: u64 }
struct S18 { f0: u32, f1: u32 }
struct S19 { f0: [u8; 3], f1: bool }
struct S20 { f0: u64, f1: [u16; 3] }
struct S21 { f0: u64, f1: u32 }
struct S22 { f0: u64, f1: char }
struct S23 { f0: [u8; 3], f1: u8 }
struct S24 { f0: bool, f1: char }
struct S25 { f0: u32, f1: u32, f2: [u8; 3] }
struct S26 { f0: u16, f1: bool, f2: [u8; 3] }
struct S27 { f0: (u8, u16), f1: (u8, u16), f2: u8 }
struct S28 { f0: (u8, u16), f1: bool, f2: u16 }
struct S29 { f0: [u8; 3], f1: bool, f2: [u8; 3] }
struct S30 { f0: Option<u8>, f1: bool, f2: u32 }
struct S31 { f0: Option<u8>, f1: Option<u8>, f2: u32 }
struct S32 { f0: u8, f1: [u8; 3], f2: u8 }
struct S33 { f0: bool, f1: char, f2: u8 }
struct S34 { f0: [u16; 3], f1: char, f2: bool }
struct S35 { f0: char, f1: (u8, u16), f2: u8 }
struct S36 { f0: Option<u8>, f1: u8, f2: u32 }
struct S37 { f0: (u8, u16), f1: u64, f2: u16 }
struct S38 { f0: u64, f1: Option<u8>, f2: bool }
struct S39 { f0: [u16; 3], f1: bool, f2: [u16; 3] }
struct S40 { f0: [u8; 3], f1: Option<u8>, f2: u16 }
struct S41 { f0: (u8, u16), f1: bool, f2: [u8; 3] }
struct S42 { f0: u8, f1: char, f2: u16 }
struct S43 { f0: u64, f1: bool, f2: [u16; 3] }
struct S44 { f0: (u8, u16), f1: bool, f2: u32 }
struct S45 { f0: bool, f1: [u8; 3], f2: [u16; 3] }
struct S46 { f0: u16, f1: [u8; 3], f2: bool }
struct S47 { f0: [u8; 3], f1: u32, f2: u16 }
struct S48 { f0: u32, f1: [u8; 3], f2: Option<u8> }
struct S49 { f0: u32, f1: u8, f2: u16 }
struct S50 { f0: (u8, u16), f1: [u16; 3], f2: char, f3: u8 }
struct S51 { f0: u64, f1: (u8, u16), f2: bool, f3: [u8; 3] }
struct S52 { f0: Option<u8>, f1: char, f2: u32, f3: u8 }
struct S53 { f0: u8, f1: Option<u8>, f2: bool, f3: u64 }
struct S54 { f0: u32, f1: (u8, u16), f2: u32, f3: char }
struct S55 { f0: u16, f1: u32, f2: char, f3: bool }
struct S56 { f0: u32, f1: u8, f2: char, f3: [u8; 3] }
struct S57 { f0: u32, f1: Option<u8>, f2: (u8, u16), f3: u32 }
struct S58 { f0: [u16; 3], f1: Option<u8>, f2: Option<u8>, f3: bool }
struct S59 { f0: Option<u8>, f1: [u8; 3], f2: [u8; 3], f3: Option<u8> }
struct S60 { f0: char, f1: u32, f2: u16, f3: char }
struct S61 { f0: [u16; 3], f1: u32, f2: Option<u8>, f3: bool }
struct S62 { f0: u32, f1: u16, f2: Option<u8>, f3: [u8; 3] }
struct S63 { f0: [u16; 3], f1: [u16; 3], f2: [u16; 3], f3: bool }
struct S64 { f0: u16, f1: bool, f2: (u8, u16), f3: u8 }
struct S65 { f0: [u8; 3], f1: bool, f2: [u16; 3], f3: [u8; 3] }
struct S66 { f0: Option<u8>, f1: [u8; 3], f2: [u8; 3], f3: bool }
struct S67 { f0: u32, f1: (u8, u16), f2: u8, f3: Option<u8> }
struct S68 { f0: [u16; 3], f1: [u8; 3], f2: bool, f3: [u8; 3] }
struct S69 { f0: Option<u8>, f1: [u8; 3], f2: [u16; 3], f3: bool }
struct S70 { f0: bool, f1: [u8; 3], f2: bool, f3: char }
struct S71 { f0: bool, f1: u32, f2: Option<u8>, f3: bool }
struct S72 { f0: bool, f1: [u16; 3], f2: u32, f3: [u16; 3] }
struct S73 { f0: u32, f1: u64, f2: bool, f3: Option<u8> }
struct S74 { f0: [u8; 3], f1: u16, f2: char, f3: u32 }
fn main() {
  let s = S0 { f0: Default::default(), f1: Default::default() }; println!("S0 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S0>());
  let t: ((u8, u16), [u8; 3],) = Default::default(); println!("T0 {:?}", off!(t, 0, 1));
  let s = S1 { f0: Default::default(), f1: Default::default() }; println!("S1 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S1>());
  let t: (bool, [u16; 3],) = Default::default(); println!("T1 {:?}", off!(t, 0, 1));
  let s = S2 { f0: Default::default(), f1: Default::default() }; println!("S2 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S2>());
  let t: (u8, Option<u8>,) = Default::default(); println!("T2 {:?}", off!(t, 0, 1));
  let s = S3 { f0: Default::default(), f1: Default::default() }; println!("S3 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S3>());
  let t: (u64, u8,) = Default::default(); println!("T3 {:?}", off!(t, 0, 1));
  let s = S4 { f0: Default::default(), f1: Default::default() }; println!("S4 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S4>());
  let t: (u32, u16,) = Default::default(); println!("T4 {:?}", off!(t, 0, 1));
  let s = S5 { f0: Default::default(), f1: Default::default() }; println!("S5 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S5>());
  let t: (bool, Option<u8>,) = Default::default(); println!("T5 {:?}", off!(t, 0, 1));
  let s = S6 { f0: Default::default(), f1: Default::default() }; println!("S6 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S6>());
  let t: (u64, char,) = Default::default(); println!("T6 {:?}", off!(t, 0, 1));
  let s = S7 { f0: Default::default(), f1: Default::default() }; println!("S7 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S7>());
  let t: ([u16; 3], u16,) = Default::default(); println!("T7 {:?}", off!(t, 0, 1));
  let s = S8 { f0: Default::default(), f1: Default::default() }; println!("S8 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S8>());
  let t: ((u8, u16), u64,) = Default::default(); println!("T8 {:?}", off!(t, 0, 1));
  let s = S9 { f0: Default::default(), f1: Default::default() }; println!("S9 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S9>());
  let t: (u8, u64,) = Default::default(); println!("T9 {:?}", off!(t, 0, 1));
  let s = S10 { f0: Default::default(), f1: Default::default() }; println!("S10 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S10>());
  let t: (char, [u8; 3],) = Default::default(); println!("T10 {:?}", off!(t, 0, 1));
  let s = S11 { f0: Default::default(), f1: Default::default() }; println!("S11 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S11>());
  let t: (u32, char,) = Default::default(); println!("T11 {:?}", off!(t, 0, 1));
  let s = S12 { f0: Default::default(), f1: Default::default() }; println!("S12 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S12>());
  let t: (u32, u16,) = Default::default(); println!("T12 {:?}", off!(t, 0, 1));
  let s = S13 { f0: Default::default(), f1: Default::default() }; println!("S13 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S13>());
  let t: (u32, (u8, u16),) = Default::default(); println!("T13 {:?}", off!(t, 0, 1));
  let s = S14 { f0: Default::default(), f1: Default::default() }; println!("S14 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S14>());
  let t: ((u8, u16), Option<u8>,) = Default::default(); println!("T14 {:?}", off!(t, 0, 1));
  let s = S15 { f0: Default::default(), f1: Default::default() }; println!("S15 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S15>());
  let t: (u32, u32,) = Default::default(); println!("T15 {:?}", off!(t, 0, 1));
  let s = S16 { f0: Default::default(), f1: Default::default() }; println!("S16 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S16>());
  let t: (u8, u8,) = Default::default(); println!("T16 {:?}", off!(t, 0, 1));
  let s = S17 { f0: Default::default(), f1: Default::default() }; println!("S17 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S17>());
  let t: (u64, u64,) = Default::default(); println!("T17 {:?}", off!(t, 0, 1));
  let s = S18 { f0: Default::default(), f1: Default::default() }; println!("S18 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S18>());
  let t: (u32, u32,) = Default::default(); println!("T18 {:?}", off!(t, 0, 1));
  let s = S19 { f0: Default::default(), f1: Default::default() }; println!("S19 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S19>());
  let t: ([u8; 3], bool,) = Default::default(); println!("T19 {:?}", off!(t, 0, 1));
  let s = S20 { f0: Default::default(), f1: Default::default() }; println!("S20 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S20>());
  let t: (u64, [u16; 3],) = Default::default(); println!("T20 {:?}", off!(t, 0, 1));
  let s = S21 { f0: Default::default(), f1: Default::default() }; println!("S21 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S21>());
  let t: (u64, u32,) = Default::default(); println!("T21 {:?}", off!(t, 0, 1));
  let s = S22 { f0: Default::default(), f1: Default::default() }; println!("S22 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S22>());
  let t: (u64, char,) = Default::default(); println!("T22 {:?}", off!(t, 0, 1));
  let s = S23 { f0: Default::default(), f1: Default::default() }; println!("S23 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S23>());
  let t: ([u8; 3], u8,) = Default::default(); println!("T23 {:?}", off!(t, 0, 1));
  let s = S24 { f0: Default::default(), f1: Default::default() }; println!("S24 {:?} {}", off!(s, f0, f1), std::mem::size_of::<S24>());
  let t: (bool, char,) = Default::default(); println!("T24 {:?}", off!(t, 0, 1));
  let s = S25 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S25 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S25>());
  let t: (u32, u32, [u8; 3],) = Default::default(); println!("T25 {:?}", off!(t, 0, 1, 2));
  let s = S26 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S26 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S26>());
  let t: (u16, bool, [u8; 3],) = Default::default(); println!("T26 {:?}", off!(t, 0, 1, 2));
  let s = S27 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S27 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S27>());
  let t: ((u8, u16), (u8, u16), u8,) = Default::default(); println!("T27 {:?}", off!(t, 0, 1, 2));
  let s = S28 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S28 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S28>());
  let t: ((u8, u16), bool, u16,) = Default::default(); println!("T28 {:?}", off!(t, 0, 1, 2));
  let s = S29 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S29 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S29>());
  let t: ([u8; 3], bool, [u8; 3],) = Default::default(); println!("T29 {:?}", off!(t, 0, 1, 2));
  let s = S30 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S30 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S30>());
  let t: (Option<u8>, bool, u32,) = Default::default(); println!("T30 {:?}", off!(t, 0, 1, 2));
  let s = S31 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S31 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S31>());
  let t: (Option<u8>, Option<u8>, u32,) = Default::default(); println!("T31 {:?}", off!(t, 0, 1, 2));
  let s = S32 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S32 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S32>());
  let t: (u8, [u8; 3], u8,) = Default::default(); println!("T32 {:?}", off!(t, 0, 1, 2));
  let s = S33 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S33 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S33>());
  let t: (bool, char, u8,) = Default::default(); println!("T33 {:?}", off!(t, 0, 1, 2));
  let s = S34 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S34 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S34>());
  let t: ([u16; 3], char, bool,) = Default::default(); println!("T34 {:?}", off!(t, 0, 1, 2));
  let s = S35 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S35 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S35>());
  let t: (char, (u8, u16), u8,) = Default::default(); println!("T35 {:?}", off!(t, 0, 1, 2));
  let s = S36 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S36 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S36>());
  let t: (Option<u8>, u8, u32,) = Default::default(); println!("T36 {:?}", off!(t, 0, 1, 2));
  let s = S37 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S37 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S37>());
  let t: ((u8, u16), u64, u16,) = Default::default(); println!("T37 {:?}", off!(t, 0, 1, 2));
  let s = S38 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S38 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S38>());
  let t: (u64, Option<u8>, bool,) = Default::default(); println!("T38 {:?}", off!(t, 0, 1, 2));
  let s = S39 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S39 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S39>());
  let t: ([u16; 3], bool, [u16; 3],) = Default::default(); println!("T39 {:?}", off!(t, 0, 1, 2));
  let s = S40 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S40 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S40>());
  let t: ([u8; 3], Option<u8>, u16,) = Default::default(); println!("T40 {:?}", off!(t, 0, 1, 2));
  let s = S41 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S41 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S41>());
  let t: ((u8, u16), bool, [u8; 3],) = Default::default(); println!("T41 {:?}", off!(t, 0, 1, 2));
  let s = S42 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S42 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S42>());
  let t: (u8, char, u16,) = Default::default(); println!("T42 {:?}", off!(t, 0, 1, 2));
  let s = S43 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S43 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S43>());
  let t: (u64, bool, [u16; 3],) = Default::default(); println!("T43 {:?}", off!(t, 0, 1, 2));
  let s = S44 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S44 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S44>());
  let t: ((u8, u16), bool, u32,) = Default::default(); println!("T44 {:?}", off!(t, 0, 1, 2));
  let s = S45 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S45 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S45>());
  let t: (bool, [u8; 3], [u16; 3],) = Default::default(); println!("T45 {:?}", off!(t, 0, 1, 2));
  let s = S46 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S46 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S46>());
  let t: (u16, [u8; 3], bool,) = Default::default(); println!("T46 {:?}", off!(t, 0, 1, 2));
  let s = S47 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S47 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S47>());
  let t: ([u8; 3], u32, u16,) = Default::default(); println!("T47 {:?}", off!(t, 0, 1, 2));
  let s = S48 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S48 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S48>());
  let t: (u32, [u8; 3], Option<u8>,) = Default::default(); println!("T48 {:?}", off!(t, 0, 1, 2));
  let s = S49 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S49 {:?} {}", off!(s, f0, f1, f2), std::mem::size_of::<S49>());
  let t: (u32, u8, u16,) = Default::default(); println!("T49 {:?}", off!(t, 0, 1, 2));
  let s = S50 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S50 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S50>());
  let t: ((u8, u16), [u16; 3], char, u8,) = Default::default(); println!("T50 {:?}", off!(t, 0, 1, 2, 3));
  let s = S51 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S51 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S51>());
  let t: (u64, (u8, u16), bool, [u8; 3],) = Default::default(); println!("T51 {:?}", off!(t, 0, 1, 2, 3));
  let s = S52 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S52 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S52>());
  let t: (Option<u8>, char, u32, u8,) = Default::default(); println!("T52 {:?}", off!(t, 0, 1, 2, 3));
  let s = S53 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S53 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S53>());
  let t: (u8, Option<u8>, bool, u64,) = Default::default(); println!("T53 {:?}", off!(t, 0, 1, 2, 3));
  let s = S54 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S54 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S54>());
  let t: (u32, (u8, u16), u32, char,) = Default::default(); println!("T54 {:?}", off!(t, 0, 1, 2, 3));
  let s = S55 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S55 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S55>());
  let t: (u16, u32, char, bool,) = Default::default(); println!("T55 {:?}", off!(t, 0, 1, 2, 3));
  let s = S56 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S56 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S56>());
  let t: (u32, u8, char, [u8; 3],) = Default::default(); println!("T56 {:?}", off!(t, 0, 1, 2, 3));
  let s = S57 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S57 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S57>());
  let t: (u32, Option<u8>, (u8, u16), u32,) = Default::default(); println!("T57 {:?}", off!(t, 0, 1, 2, 3));
  let s = S58 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S58 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S58>());
  let t: ([u16; 3], Option<u8>, Option<u8>, bool,) = Default::default(); println!("T58 {:?}", off!(t, 0, 1, 2, 3));
  let s = S59 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S59 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S59>());
  let t: (Option<u8>, [u8; 3], [u8; 3], Option<u8>,) = Default::default(); println!("T59 {:?}", off!(t, 0, 1, 2, 3));
  let s = S60 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S60 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S60>());
  let t: (char, u32, u16, char,) = Default::default(); println!("T60 {:?}", off!(t, 0, 1, 2, 3));
  let s = S61 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S61 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S61>());
  let t: ([u16; 3], u32, Option<u8>, bool,) = Default::default(); println!("T61 {:?}", off!(t, 0, 1, 2, 3));
  let s = S62 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S62 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S62>());
  let t: (u32, u16, Option<u8>, [u8; 3],) = Default::default(); println!("T62 {:?}", off!(t, 0, 1, 2, 3));
  let s = S63 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S63 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S63>());
  let t: ([u16; 3], [u16; 3], [u16; 3], bool,) = Default::default(); println!("T63 {:?}", off!(t, 0, 1, 2, 3));
  let s = S64 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S64 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S64>());
  let t: (u16, bool, (u8, u16), u8,) = Default::default(); println!("T64 {:?}", off!(t, 0, 1, 2, 3));
  let s = S65 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S65 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S65>());
  let t: ([u8; 3], bool, [u16; 3], [u8; 3],) = Default::default(); println!("T65 {:?}", off!(t, 0, 1, 2, 3));
  let s = S66 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S66 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S66>());
  let t: (Option<u8>, [u8; 3], [u8; 3], bool,) = Default::default(); println!("T66 {:?}", off!(t, 0, 1, 2, 3));
  let s = S67 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S67 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S67>());
  let t: (u32, (u8, u16), u8, Option<u8>,) = Default::default(); println!("T67 {:?}", off!(t, 0, 1, 2, 3));
  let s = S68 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S68 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S68>());
  let t: ([u16; 3], [u8; 3], bool, [u8; 3],) = Default::default(); println!("T68 {:?}", off!(t, 0, 1, 2, 3));
  let s = S69 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S69 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S69>());
  let t: (Option<u8>, [u8; 3], [u16; 3], bool,) = Default::default(); println!("T69 {:?}", off!(t, 0, 1, 2, 3));
  let s = S70 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S70 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S70>());
  let t: (bool, [u8; 3], bool, char,) = Default::default(); println!("T70 {:?}", off!(t, 0, 1, 2, 3));
  let s = S71 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S71 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S71>());
  let t: (bool, u32, Option<u8>, bool,) = Default::default(); println!("T71 {:?}", off!(t, 0, 1, 2, 3));
  let s = S72 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S72 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S72>());
  let t: (bool, [u16; 3], u32, [u16; 3],) = Default::default(); println!("T72 {:?}", off!(t, 0, 1, 2, 3));
  let s = S73 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S73 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S73>());
  let t: (u32, u64, bool, Option<u8>,) = Default::default(); println!("T73 {:?}", off!(t, 0, 1, 2, 3));
  let s = S74 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S74 {:?} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S74>());
  let t: ([u8; 3], u16, char, u32,) = Default::default(); println!("T74 {:?}", off!(t, 0, 1, 2, 3));
}
