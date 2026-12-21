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

use crate::lib::string::strchr;
use crate::third_party::re2::src::util::utf::{RUNEERROR, RUNEMAX, RUNESELF, RUNESYNC};
use rt::{Place as _, Ptr, Text as _};

pub type Enum = u32;
pub const BIT1: Enum = 7;
pub const BITX: Enum = 6;
pub const BIT2: Enum = 5;
pub const BIT3: Enum = 4;
pub const BIT4: Enum = 3;
pub const BIT5: Enum = 2;
pub const T1: Enum = (((1i32 << (BIT1 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const TX: Enum = (((1i32 << (BITX as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const T2: Enum = (((1i32 << (BIT2 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const T3: Enum = (((1i32 << (BIT3 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const T4: Enum = (((1i32 << (BIT4 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const T5: Enum = (((1i32 << (BIT5 as i32 + 1)) - 1) ^ 0xFF) as u32;
pub const RUNE1: Enum = ((1i32 << (BIT1 as i32 + 0 * BITX as i32)) - 1) as u32;
pub const RUNE2: Enum = ((1i32 << (BIT2 as i32 + 1 * BITX as i32)) - 1) as u32;
pub const RUNE3: Enum = ((1i32 << (BIT3 as i32 + 2 * BITX as i32)) - 1) as u32;
pub const RUNE4: Enum = ((1i32 << (BIT4 as i32 + 3 * BITX as i32)) - 1) as u32;
// 0001 1111 1111 1111 1111 1111

pub const MASKX: Enum = ((1i32 << BITX as i32) - 1) as u32;
pub const TESTX: Enum = MASKX ^ 0xFF;
pub const BAD: Enum = RUNEERROR;

pub unsafe fn chartorune(rune: Ptr<i32>, str_: Ptr<i8>) -> i32 {
    let mut c2: i32 = 0;
    let mut c3: i32 = 0;
    let mut l: i32 = 0;
    // one character sequence
    // 	00000-0007F => T1
    let c = *str_.cast::<u8>() as i32;
    if c < TX as i32 {
        *rune.m() = c;
        return 1;
    }
    // two character sequence
    // 	0080-07FF => T2 Tx
    let c1 = *str_.add(1).cast::<u8>() as i32 ^ TX as i32;
    'bad: {
        if (c1 & TESTX as i32) != 0 {
            break 'bad;
        }
        if c < T3 as i32 {
            if c < T2 as i32 {
                break 'bad;
            }
            l = ((c << BITX) | c1) & RUNE2 as i32;
            if l <= RUNE1 as i32 {
                break 'bad;
            }
            *rune.m() = l;
            return 2;
        }
        // three character sequence
        // 	0800-FFFF => T3 Tx Tx
        c2 = *str_.add(2).cast::<u8>() as i32 ^ TX as i32;
        if (c2 & TESTX as i32) != 0 {
            break 'bad;
        }
        if c < T4 as i32 {
            l = ((((c << BITX) | c1) << BITX) | c2) & RUNE3 as i32;
            if l <= RUNE2 as i32 {
                break 'bad;
            }
            *rune.m() = l;
            return 3;
        }
        // four character sequence (21-bit value)
        // 	10000-1FFFFF => T4 Tx Tx Tx
        c3 = *str_.add(3).cast::<u8>() as i32 ^ TX as i32;
        if (c3 & TESTX as i32) != 0 {
            break 'bad;
        }
        if c < T5 as i32 {
            l = ((((((c << BITX) | c1) << BITX) | c2) << BITX) | c3) & RUNE4 as i32;
            if l <= RUNE3 as i32 {
                break 'bad;
            }
            *rune.m() = l;
            return 4;
        }
    }
    // Support for 5-byte or longer UTF-8 would go here, but
    // since we don't have that, we'll just fall through to bad.

    // bad decoding
    *rune.m() = BAD as i32;
    1
}

pub unsafe fn runetochar(str_: Ptr<i8>, rune: Ptr<i32>) -> i32 {
    // Runes are signed, so convert to unsigned for range check.
    // one character sequence
    // 	00000-0007F => 00-7F
    let mut c = *rune as u32;
    if c <= RUNE1 {
        *str_.add(0).m() = c as i8;
        return 1;
    }
    // two character sequence
    // 	0080-07FF => T2 Tx
    if c <= RUNE2 {
        *str_.add(0).m() = (T2 | c.wrapping_shr((1 * BITX as i32) as u32) as i8 as Enum) as i8;
        *str_.add(1).m() = (TX | (c & MASKX)) as i8;
        return 2;
    }
    // If the Rune is out of range, convert it to the error rune.
    // Do this test here because the error rune encodes to three bytes.
    // Doing it earlier would duplicate work, since an out of range
    // Rune wouldn't have fit in one or two bytes.
    if c > RUNEMAX {
        c = RUNEERROR;
    }
    // three character sequence
    // 	0800-FFFF => T3 Tx Tx
    if c <= RUNE3 {
        *str_.add(0).m() = (T3 | c.wrapping_shr((2 * BITX as i32) as u32) as i8 as Enum) as i8;
        *str_.add(1).m() = (TX | (c.wrapping_shr((1 * BITX as i32) as u32) & MASKX)) as i8;
        *str_.add(2).m() = (TX | (c & MASKX)) as i8;
        return 3;
    }
    // four character sequence (21-bit value)
    //    10000-1FFFFF => T4 Tx Tx Tx
    *str_.add(0).m() = (T4 | c.wrapping_shr((3 * BITX as i32) as u32) as i8 as Enum) as i8;
    *str_.add(1).m() = (TX | (c.wrapping_shr((2 * BITX as i32) as u32) & MASKX)) as i8;
    *str_.add(2).m() = (TX | (c.wrapping_shr((1 * BITX as i32) as u32) & MASKX)) as i8;
    *str_.add(3).m() = (TX | (c & MASKX)) as i8;
    4
}

pub unsafe fn runelen(mut rune: i32) -> i32 {
    rt::local!(str_, [i8; 10]);
    runetochar(str_.cast(), rune.p())
}

pub unsafe fn fullrune(str_: Ptr<i8>, n: i32) -> i32 {
    if n > 0 {
        let c = *str_.cast::<u8>() as i32;
        if c < TX as i32 {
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

pub unsafe fn utflen(mut s: Ptr<i8>) -> i32 {
    let mut c: i32 = 0;
    let mut rune: i32 = 0;
    let mut n: i32 = 0;
    loop {
        c = *s.cast::<u8>() as i32;
        if c < RUNESELF as i32 {
            if c == 0 {
                return n;
            }
            s = s.add(1);
        } else {
            s = s.offset(chartorune(rune.p(), s) as isize);
        }
        n = n.wrapping_add(1);
    }
}

pub unsafe fn utfrune(mut s: Ptr<i8>, c: i32) -> Ptr<i8> {
    let mut c1: i32 = 0;
    let mut r: i32 = 0;
    let mut n: i32 = 0;
    // not part of utf sequence
    if c < RUNESYNC as i32 {
        return strchr(s, c);
    }
    loop {
        c1 = *s.cast::<u8>() as i32;
        if c1 < RUNESELF as i32 {
            if c1 == 0 {
                return Ptr::null();
            }
            if c1 == c {
                return s;
            }
            s = s.add(1);
            continue;
        }
        n = chartorune(r.p(), s);
        if r == c {
            return s;
        }
        s = s.offset(n as isize);
    }
}
