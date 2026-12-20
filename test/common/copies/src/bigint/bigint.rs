// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/bigint-inl.h

use crate::src::bigint::bigint::{
    FromStringAccumulator, FromStringAccumulator_Parse_kInlineThreshold, kCharBits, kCharValue, kDigitBits,
};

impl FromStringAccumulator {
    #[inline(always)]
    pub unsafe fn ParsePowerTwo_i8_ptr(this: *mut Self, mut current: *mut i8, end: *mut i8, radix: usize) -> *mut i8 {
        (*this).radix_ = radix as u8;
        let char_bits = *(kCharBits.p() as *const u8).add(radix >> 2) as i32;
        let mut bits_left: i32 = 0;
        let mut done = false;
        loop {
            let mut part: usize = 0;
            bits_left = kDigitBits;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *(kCharValue.p() as *const u8).offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                if bits_left < char_bits {
                    break;
                }
                bits_left = bits_left.wrapping_sub(char_bits);
                part = part.wrapping_shl(char_bits as u32) | d;
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !Self::AddPart(this, part) {
                return current;
            }
            if done {
                break;
            }
        }
        // We use the unused {last_multiplier_} field to
        // communicate how many bits are unused in the last part.
        (*this).last_multiplier_ = bits_left as usize;
        current
    }

    #[inline(always)]
    pub unsafe fn ParsePowerTwo_const_i8_ptr(
        this: *mut Self,
        mut current: *const i8,
        end: *const i8,
        radix: usize,
    ) -> *const i8 {
        (*this).radix_ = radix as u8;
        let char_bits = *(kCharBits.p() as *const u8).add(radix >> 2) as i32;
        let mut bits_left: i32 = 0;
        let mut done = false;
        loop {
            let mut part: usize = 0;
            bits_left = kDigitBits;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *(kCharValue.p() as *const u8).offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                if bits_left < char_bits {
                    break;
                }
                bits_left = bits_left.wrapping_sub(char_bits);
                part = part.wrapping_shl(char_bits as u32) | d;
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !Self::AddPart(this, part) {
                return current;
            }
            if done {
                break;
            }
        }
        // We use the unused {last_multiplier_} field to
        // communicate how many bits are unused in the last part.
        (*this).last_multiplier_ = bits_left as usize;
        current
    }

    /// Step 2: Call this method to read all characters.
    /// {CharIt} should be a forward iterator and
    /// std::iterator_traits<CharIt>::value_type shall be a character type, such as
    /// uint8_t or uint16_t. {end} should be one past the last character (i.e.
    /// {start == end} would indicate an empty string). Returns the current
    /// position when an invalid character is encountered.
    #[inline(always)]
    pub unsafe fn Parse_i8_ptr(this: *mut Self, start: *mut i8, end: *mut i8, radix: usize) -> *mut i8 {
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        (*this).inline_everything_ = rt::ptr_diff(end, start) as u32 <= FromStringAccumulator_Parse_kInlineThreshold;
        if !(*this).inline_everything_ && (radix & radix.wrapping_sub(1)) == 0 {
            return Self::ParsePowerTwo_i8_ptr(this, start, end, radix);
        }
        let mut done = false;
        loop {
            let mut multiplier: usize = 1;
            let mut part: usize = 0;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *(kCharValue.p() as *const u8).offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                let mut new_multiplier: usize = 0;
                if rt::mul_overflow(multiplier, radix, &raw mut new_multiplier) {
                    break;
                }
                multiplier = new_multiplier;
                part = part.wrapping_mul(radix).wrapping_add(d);
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !Self::AddPart_usize(this, multiplier, part, done) {
                return current;
            }
            if done {
                break;
            }
        }
        current
    }

    #[inline(always)]
    pub unsafe fn Parse_const_i8_ptr(this: *mut Self, start: *const i8, end: *const i8, radix: usize) -> *const i8 {
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        (*this).inline_everything_ = rt::ptr_diff(end, start) as u32 <= FromStringAccumulator_Parse_kInlineThreshold;
        if !(*this).inline_everything_ && (radix & radix.wrapping_sub(1)) == 0 {
            return Self::ParsePowerTwo_const_i8_ptr(this, start, end, radix);
        }
        let mut done = false;
        loop {
            let mut multiplier: usize = 1;
            let mut part: usize = 0;
            loop {
                let mut d: usize = 0; // Numeric value of the current character {c}.
                let c = *current as u32;
                if c > 127 || {
                    d = *(kCharValue.p() as *const u8).offset(c as isize) as usize;
                    d
                } >= radix
                {
                    done = true;
                    break;
                }
                let mut new_multiplier: usize = 0;
                if rt::mul_overflow(multiplier, radix, &raw mut new_multiplier) {
                    break;
                }
                multiplier = new_multiplier;
                part = part.wrapping_mul(radix).wrapping_add(d);
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            if !Self::AddPart_usize(this, multiplier, part, done) {
                return current;
            }
            if done {
                break;
            }
        }
        current
    }
}
