// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/leb-helper.h

pub const kPaddedVarInt32Size: usize = 5;

pub const kMaxVarInt32Size: usize = 5;

pub const kMaxVarInt64Size: usize = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelper {
    pub _empty: u8,
}

impl LEBHelper {
    /// Write a 32-bit unsigned LEB to {dest}, updating {dest} to point after
    /// the last uint8_t written. No safety checks.
    #[inline]
    pub unsafe fn write_u32v(dest: *mut *mut u8, mut val: u32) {
        while val >= 0x80 {
            let v_1 = *dest;
            *dest = v_1.add(1);
            *v_1 = (0x80 | (val & 0x7F)) as u8;
            val >>= 7;
        }
        let v_2 = *dest;
        *dest = v_2.add(1);
        *v_2 = (val & 0x7F) as u8;
    }

    /// Write a 32-bit signed LEB to {dest}, updating {dest} to point after
    /// the last uint8_t written. No safety checks.
    #[inline]
    pub unsafe fn write_i32v(dest: *mut *mut u8, mut val: i32) {
        if val >= 0 {
            while val >= 0x40 {
                // prevent sign extension.
                let v_1 = *dest;
                *dest = v_1.add(1);
                *v_1 = (0x80 | (val & 0x7F)) as u8;
                val >>= 7;
            }
            let v_2 = *dest;
            *dest = v_2.add(1);
            *v_2 = (val & 0xFF) as u8;
        } else {
            while val >> 6 != -1 {
                let v_3 = *dest;
                *dest = v_3.add(1);
                *v_3 = (0x80 | (val & 0x7F)) as u8;
                val >>= 7;
            }
            let v_4 = *dest;
            *dest = v_4.add(1);
            *v_4 = (val & 0x7F) as u8;
        }
    }

    /// Write a 64-bit unsigned LEB to {dest}, updating {dest} to point after
    /// the last uint8_t written. No safety checks.
    #[inline]
    pub unsafe fn write_u64v(dest: *mut *mut u8, mut val: usize) {
        while val >= 0x80 {
            let v_1 = *dest;
            *dest = v_1.add(1);
            *v_1 = (0x80 | (val & 0x7F)) as u8;
            val >>= 7;
        }
        let v_2 = *dest;
        *dest = v_2.add(1);
        *v_2 = (val & 0x7F) as u8;
    }

    /// Write a 64-bit signed LEB to {dest}, updating {dest} to point after
    /// the last uint8_t written. No safety checks.
    #[inline]
    pub unsafe fn write_i64v(dest: *mut *mut u8, mut val: isize) {
        if val >= 0 {
            while val >= 0x40 {
                // prevent sign extension.
                let v_1 = *dest;
                *dest = v_1.add(1);
                *v_1 = (0x80 | (val & 0x7F)) as u8;
                val >>= 7;
            }
            let v_2 = *dest;
            *dest = v_2.add(1);
            *v_2 = (val & 0xFF) as u8;
        } else {
            while val >> 6 != -1 {
                let v_3 = *dest;
                *dest = v_3.add(1);
                *v_3 = (0x80 | (val & 0x7F)) as u8;
                val >>= 7;
            }
            let v_4 = *dest;
            *dest = v_4.add(1);
            *v_4 = (val & 0x7F) as u8;
        }
    }

    /// Read a 32-bit unsigned LEB from {src}, updating {src} to point after
    /// the last uint8_t read. No safety checks.
    #[inline]
    pub unsafe fn read_u32v(src: *mut *const u8) -> u32 {
        let mut shift: u32 = 0;
        let v_1 = *src;
        *src = v_1.add(1);
        let mut byte = *v_1;
        let mut result = (byte & 0x7f) as u32;
        while (byte & 0x80) != 0 {
            let v_2 = *src;
            *src = v_2.add(1);
            byte = *v_2;
            shift = shift.wrapping_add(7);
            result = result | ((byte & 0x7f) as i32).wrapping_shl(shift) as u32;
        }
        result
    }

    // TODO(titzer): move core logic for decoding LEBs from decoder.h to here.

    /// Compute the size of {val} if emitted as an LEB32.
    #[inline]
    pub unsafe fn sizeof_u32v(mut val: usize) -> usize {
        let mut size: usize = 0;
        loop {
            size = size.wrapping_add(1);
            val = val >> 7;
            if val <= 0 {
                break;
            }
        }
        size
    }

    /// Compute the size of {val} if emitted as an LEB32.
    #[inline]
    pub unsafe fn sizeof_i32v(mut val: i32) -> usize {
        let mut size: usize = 1;
        if val >= 0 {
            while val >= 0x40 {
                // prevent sign extension.
                size = size.wrapping_add(1);
                val >>= 7;
            }
        } else {
            while val >> 6 != -1 {
                size = size.wrapping_add(1);
                val >>= 7;
            }
        }
        size
    }

    /// Compute the size of {val} if emitted as an unsigned LEB64.
    #[inline]
    pub unsafe fn sizeof_u64v(mut val: usize) -> usize {
        let mut size: usize = 0;
        loop {
            size = size.wrapping_add(1);
            val = val >> 7;
            if val <= 0 {
                break;
            }
        }
        size
    }
}
