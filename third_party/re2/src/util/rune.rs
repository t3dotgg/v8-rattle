//
// The authors of this software are Rob Pike and Ken Thompson.
//              Copyright (c) 2002 by Lucent Technologies.
// Permission to use, copy, modify, and distribute this software for any
// purpose without fee is hereby granted, provided that this entire notice
// is included in all copies of any software which is or includes a copy
// or modification of this software and in all copies of the supporting
// documentation for such software.
// THIS SOFTWARE IS BEING PROVIDED "AS IS", WITHOUT ANY EXPRESS OR IMPLIED
// WARRANTY.  IN PARTICULAR, NEITHER THE AUTHORS NOR LUCENT TECHNOLOGIES MAKE ANY
// REPRESENTATION OR WARRANTY OF ANY KIND CONCERNING THE MERCHANTABILITY
// OF THIS SOFTWARE OR ITS FITNESS FOR ANY PARTICULAR PURPOSE.
//
// From third_party/re2/src/util/rune.cc

use crate::lib::string::strchr_i8_ptr_i32_64851;
use crate::third_party::re2::src::util::utf::{Runeerror, Runemax, Runeself, Runesync};

pub type Enum = u32;
pub const Bit1: Enum = 7;
pub const Bitx: Enum = 6;
pub const Bit2: Enum = 5;
pub const Bit3: Enum = 4;
pub const Bit4: Enum = 3;
pub const Bit5: Enum = 2;
pub const T1: Enum = (((1i32 << (Bit1 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const Tx: Enum = (((1i32 << (Bitx as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const T2: Enum = (((1i32 << (Bit2 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const T3: Enum = (((1i32 << (Bit3 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const T4: Enum = (((1i32 << (Bit4 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const T5: Enum = (((1i32 << (Bit5 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const Rune1: Enum = ((1i32 << (Bit1 as i32 + 0 * Bitx as i32)) - 1) as u32;
pub const Rune2: Enum = ((1i32 << (Bit2 as i32 + 1 * Bitx as i32)) - 1) as u32;
pub const Rune3: Enum = ((1i32 << (Bit3 as i32 + 2 * Bitx as i32)) - 1) as u32;
pub const Rune4: Enum = ((1i32 << (Bit4 as i32 + 3 * Bitx as i32)) - 1) as u32;
// 0001 1111 1111 1111 1111 1111

pub const Maskx: Enum = ((1i32 << Bitx as i32) - 1) as u32;
pub const Testx: Enum = Maskx ^ 0xFF;
pub const Bad: Enum = Runeerror;

pub unsafe fn chartorune(rune: *mut i32, str_: *const i8) -> i32 {
    let mut c2: i32 = 0;
    let mut c3: i32 = 0;
    let mut l: i32 = 0;
    // one character sequence
    // 	00000-0007F => T1
    let c = *(str_ as *mut u8) as i32;
    if c < Tx as i32 {
        *rune = c;
        return 1;
    }
    // two character sequence
    // 	0080-07FF => T2 Tx
    let c1 = *(str_.add(1) as *mut u8) as i32 ^ Tx as i32;
    'bad: {
        if (c1 & Testx as i32) != 0 {
            break 'bad;
        }
        if c < T3 as i32 {
            if c < T2 as i32 {
                break 'bad;
            }
            l = (c.wrapping_shl(Bitx) | c1) & Rune2 as i32;
            if l <= Rune1 as i32 {
                break 'bad;
            }
            *rune = l;
            return 2;
        }
        // three character sequence
        // 	0800-FFFF => T3 Tx Tx
        c2 = *(str_.add(2) as *mut u8) as i32 ^ Tx as i32;
        if (c2 & Testx as i32) != 0 {
            break 'bad;
        }
        if c < T4 as i32 {
            l = ((c.wrapping_shl(Bitx) | c1).wrapping_shl(Bitx) | c2) & Rune3 as i32;
            if l <= Rune2 as i32 {
                break 'bad;
            }
            *rune = l;
            return 3;
        }
        // four character sequence (21-bit value)
        // 	10000-1FFFFF => T4 Tx Tx Tx
        c3 = *(str_.add(3) as *mut u8) as i32 ^ Tx as i32;
        if (c3 & Testx as i32) != 0 {
            break 'bad;
        }
        if c < T5 as i32 {
            l = (((c.wrapping_shl(Bitx) | c1).wrapping_shl(Bitx) | c2).wrapping_shl(Bitx) | c3) & Rune4 as i32;
            if l <= Rune3 as i32 {
                break 'bad;
            }
            *rune = l;
            return 4;
        }
    }
    // Support for 5-byte or longer UTF-8 would go here, but
    // since we don't have that, we'll just fall through to bad.

    // bad decoding
    *rune = Bad as i32;
    1
}

pub unsafe fn runetochar(str_: *mut i8, rune: *const i32) -> i32 {
    // Runes are signed, so convert to unsigned for range check.
    // one character sequence
    // 	00000-0007F => 00-7F
    let mut c = *rune as u32;
    if c <= Rune1 {
        *str_.add(0) = c as i8;
        return 1;
    }
    // two character sequence
    // 	0080-07FF => T2 Tx
    if c <= Rune2 {
        *str_.add(0) = (T2 | c.wrapping_shr((1 * Bitx as i32) as u32) as i8 as Enum) as i8;
        *str_.add(1) = (Tx | (c & Maskx)) as i8;
        return 2;
    }
    // If the Rune is out of range, convert it to the error rune.
    // Do this test here because the error rune encodes to three bytes.
    // Doing it earlier would duplicate work, since an out of range
    // Rune wouldn't have fit in one or two bytes.
    if c > Runemax {
        c = Runeerror;
    }
    // three character sequence
    // 	0800-FFFF => T3 Tx Tx
    if c <= Rune3 {
        *str_.add(0) = (T3 | c.wrapping_shr((2 * Bitx as i32) as u32) as i8 as Enum) as i8;
        *str_.add(1) = (Tx | (c.wrapping_shr((1 * Bitx as i32) as u32) & Maskx)) as i8;
        *str_.add(2) = (Tx | (c & Maskx)) as i8;
        return 3;
    }
    // four character sequence (21-bit value)
    //    10000-1FFFFF => T4 Tx Tx Tx
    *str_.add(0) = (T4 | c.wrapping_shr((3 * Bitx as i32) as u32) as i8 as Enum) as i8;
    *str_.add(1) = (Tx | (c.wrapping_shr((2 * Bitx as i32) as u32) & Maskx)) as i8;
    *str_.add(2) = (Tx | (c.wrapping_shr((1 * Bitx as i32) as u32) & Maskx)) as i8;
    *str_.add(3) = (Tx | (c & Maskx)) as i8;
    4
}

pub unsafe fn runelen(rune: i32) -> i32 {
    rt::local!(str_, [i8; 10]);
    runetochar(str_ as *mut i8, &raw const rune)
}

pub unsafe fn fullrune(str_: *const i8, n: i32) -> i32 {
    if n > 0 {
        let c = *(str_ as *mut u8) as i32;
        if c < Tx as i32 {
            return 1;
        }
        if n > 1 {
            if c < T3 as i32 {
                return 1;
            }
            if n > 2 {
                if c < T4 as i32 || n > 3 {
                    return 1;
                }
            }
        }
    }
    0
}

pub unsafe fn utflen(mut s: *const i8) -> i32 {
    let mut c: i32 = 0;
    let mut rune: i32 = 0;
    let mut n: i32 = 0;
    loop {
        c = *(s as *mut u8) as i32;
        if c < Runeself as i32 {
            if c == 0 {
                return n;
            }
            s = s.add(1);
        } else {
            s = s.offset(chartorune(&raw mut rune, s) as isize);
        }
        n = n.wrapping_add(1);
    }
}

pub unsafe fn utfrune(mut s: *const i8, c: i32) -> *mut i8 {
    let mut c1: i32 = 0;
    let mut r: i32 = 0;
    let mut n: i32 = 0;
    // not part of utf sequence
    if c < Runesync as i32 {
        return strchr_i8_ptr_i32_64851(s as *mut i8, c);
    }
    loop {
        c1 = *(s as *mut u8) as i32;
        if c1 < Runeself as i32 {
            if c1 == 0 {
                return std::ptr::null_mut::<i8>();
            }
            if c1 == c {
                return s as *mut i8;
            }
            s = s.add(1);
            continue;
        }
        n = chartorune(&raw mut r, s);
        if r == c {
            return s as *mut i8;
        }
        s = s.offset(n as isize);
    }
}
