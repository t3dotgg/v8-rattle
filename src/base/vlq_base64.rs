// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vlq-base64.cc

pub static kCharToDigit: rt::Const<[i8; 128]> = rt::Const::new([
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0x3e, -1, -1, -1, 0x3f, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39,
    0x3a, 0x3b, 0x3c, 0x3d, -1, -1, -1, -1, -1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
    0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, -1, -1, -1, -1, -1, -1, 0x1a, 0x1b, 0x1c, 0x1d,
    0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30,
    0x31, 0x32, 0x33, -1, -1, -1, -1, -1,
]);

pub const kContinueShift: u32 = 5;

pub const kContinueMask: u32 = (1i32 << kContinueShift) as u32;

pub const kDataMask: u32 = kContinueMask - 1;

pub unsafe fn charToDigitDecode(c: u8) -> i8 {
    (if c < 128 { *(kCharToDigit.p() as *const i8).offset(c as isize) as i32 } else { -1i32 }) as i8
}

pub unsafe fn charToDigitDecodeForTesting(c: u8) -> i8 { charToDigitDecode(c) }

pub unsafe fn VLQBase64Decode(start: *const i8, sz: usize, pos: *mut usize) -> i32 {
    let mut res: u32 = 0;
    let mut shift: usize = 0;
    let mut digit: i32 = 0;
    loop {
        if *pos >= sz {
            return i32::MIN;
        }
        digit = charToDigitDecode(*start.add(*pos) as u8) as i32;
        let is_last_byte: bool = shift.wrapping_add(kContinueShift as usize) >= 32;
        if digit == -1 || (is_last_byte && digit >> 2 != 0) {
            return i32::MIN;
        }
        res = res.wrapping_add((digit as u32 & kDataMask).wrapping_shl(shift as u32));
        shift = shift.wrapping_add(kContinueShift as usize);
        *pos = (*pos).wrapping_add(1);
        if (digit as u32 & kContinueMask) == 0 {
            break;
        }
    }
    (if (res & 1) != 0 { ((res >> 1) as i32).wrapping_neg() as u32 } else { res >> 1 }) as i32
}
