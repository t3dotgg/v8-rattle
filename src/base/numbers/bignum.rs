// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/bignum.cc, src/base/numbers/bignum.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::strings::HexCharOfValue;

impl Bignum {
    /// Guaranteed to lie in one Bigit.
    pub unsafe fn AssignUInt16(this: *mut Self, value: u16) {
        Self::Zero(this);
        if value == 0 {
            return;
        }
        Self::EnsureCapacity(this, 1);
        *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, 0) = value as u32;
        (*this).used_digits_ = 1;
    }

    pub unsafe fn AssignUInt64(this: *mut Self, mut value: usize) {
        let kUInt64Size: i32 = 64;
        Self::Zero(this);
        if value == 0 {
            return;
        }
        let needed_bigits = (kUInt64Size / Self::kBigitSize).wrapping_add(1);
        Self::EnsureCapacity(this, needed_bigits);
        for i in 0..needed_bigits {
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) =
                value as u32 & Self::kBigitMask;
            value = value.wrapping_shr(Self::kBigitSize as u32);
        }
        (*this).used_digits_ = needed_bigits;
        Self::Clamp(this);
    }

    pub unsafe fn AssignBignum(this: *mut Self, other: *const Self) {
        (*this).exponent_ = (*other).exponent_;
        let mut i: i32 = 0;
        while i < (*other).used_digits_ {
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) =
                *__Cr_array_b7f31::<u32, 128>::op_index_const(&raw const (*other).bigits_, i as usize);
            i = i.wrapping_add(1);
        }
        // Clear the excess digits (if there were any).
        let mut i = (*other).used_digits_;
        while i < (*this).used_digits_ {
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) = 0;
            i = i.wrapping_add(1);
        }
        (*this).used_digits_ = (*other).used_digits_;
    }
}

pub unsafe fn HexCharValue(c: i8) -> i32 {
    if b'0' as i8 <= c && c <= b'9' as i8 {
        return (c as i32).wrapping_sub(b'0' as i32);
    }
    if b'a' as i8 <= c && c <= b'f' as i8 {
        return 10i32.wrapping_add(c as i32).wrapping_sub(b'a' as i32);
    }
    if b'A' as i8 <= c && c <= b'F' as i8 {
        return 10i32.wrapping_add(c as i32).wrapping_sub(b'A' as i32);
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Bignum {
    pub unsafe fn AssignHexString(this: *mut Self, value: basic_string_view<i8, char_traits_i8>) {
        Self::Zero(this);
        let length = value.length() as i32;
        let needed_bigits = (length.wrapping_mul(4) / Self::kBigitSize).wrapping_add(1);
        Self::EnsureCapacity(this, needed_bigits);
        let mut string_index = length.wrapping_sub(1);
        for i in 0..needed_bigits.wrapping_sub(1) {
            // These bigits are guaranteed to be "full".
            let mut current_bigit: u32 = 0;
            for j in 0..Self::kBigitSize / 4 {
                current_bigit = current_bigit.wrapping_add(
                    HexCharValue(*value.op_index(string_index as usize)).wrapping_shl(j.wrapping_mul(4) as u32) as u32,
                );
                string_index = string_index.wrapping_sub(1);
            }
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) = current_bigit;
        }
        (*this).used_digits_ = needed_bigits.wrapping_sub(1);
        let mut most_significant_bigit: u32 = 0; // Could be = 0;
        let mut j: i32 = 0;
        while j <= string_index {
            most_significant_bigit <<= 4;
            most_significant_bigit =
                most_significant_bigit.wrapping_add(HexCharValue(*value.op_index(j as usize)) as u32);
            j = j.wrapping_add(1);
        }
        if most_significant_bigit != 0 {
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, (*this).used_digits_ as usize) =
                most_significant_bigit;
            (*this).used_digits_ = (*this).used_digits_.wrapping_add(1);
        }
        Self::Clamp(this);
    }

    pub unsafe fn AddBignum(this: *mut Self, other: *const Self) {
        // If this has a greater exponent than other append zero-bigits to this.
        // After this call exponent_ <= other.exponent_.
        Self::Align(this, other);
        // There are two possibilities:
        //   aaaaaaaaaaa 0000  (where the 0s represent a's exponent)
        //     bbbbb 00000000
        //   ----------------
        //   ccccccccccc 0000
        // or
        //    aaaaaaaaaa 0000
        //  bbbbbbbbb 0000000
        //  -----------------
        //  cccccccccccc 0000
        // In both cases we might need a carry bigit.

        Self::EnsureCapacity(
            this,
            1i32.wrapping_add(Self::BigitLength(this).max(Self::BigitLength(other))).wrapping_sub((*this).exponent_),
        );
        let mut carry: u32 = 0;
        let mut bigit_pos = (*other).exponent_.wrapping_sub((*this).exponent_);
        let mut i: i32 = 0;
        while i < (*other).used_digits_ {
            let sum = (*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, bigit_pos as usize))
                .wrapping_add(*__Cr_array_b7f31::<u32, 128>::op_index_const(&raw const (*other).bigits_, i as usize))
                .wrapping_add(carry);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, bigit_pos as usize) =
                sum & Self::kBigitMask;
            carry = sum.wrapping_shr(Self::kBigitSize as u32);
            bigit_pos = bigit_pos.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        while carry != 0 {
            let sum = (*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, bigit_pos as usize))
                .wrapping_add(carry);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, bigit_pos as usize) =
                sum & Self::kBigitMask;
            carry = sum.wrapping_shr(Self::kBigitSize as u32);
            bigit_pos = bigit_pos.wrapping_add(1);
        }
        (*this).used_digits_ = bigit_pos.max((*this).used_digits_);
    }

    /// Precondition: this >= other.
    pub unsafe fn SubtractBignum(this: *mut Self, other: *const Self) {
        // We require this to be bigger than other.
        Self::Align(this, other);
        let offset = (*other).exponent_.wrapping_sub((*this).exponent_);
        let mut borrow: u32 = 0;
        let mut i: i32 = 0;
        while i < (*other).used_digits_ {
            let difference =
                (*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i.wrapping_add(offset) as usize))
                    .wrapping_sub(*__Cr_array_b7f31::<u32, 128>::op_index_const(
                        &raw const (*other).bigits_,
                        i as usize,
                    ))
                    .wrapping_sub(borrow);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i.wrapping_add(offset) as usize) =
                difference & Self::kBigitMask;
            borrow = difference.wrapping_shr((Self::kChunkSize - 1) as u32);
            i = i.wrapping_add(1);
        }
        while borrow != 0 {
            let difference =
                (*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i.wrapping_add(offset) as usize))
                    .wrapping_sub(borrow);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i.wrapping_add(offset) as usize) =
                difference & Self::kBigitMask;
            borrow = difference.wrapping_shr((Self::kChunkSize - 1) as u32);
            i = i.wrapping_add(1);
        }
        Self::Clamp(this);
    }

    pub unsafe fn ShiftLeft(this: *mut Self, shift_amount: i32) {
        if (*this).used_digits_ == 0 {
            return;
        }
        (*this).exponent_ = (*this).exponent_.wrapping_add(shift_amount / Self::kBigitSize);
        let local_shift = shift_amount % Self::kBigitSize;
        Self::EnsureCapacity(this, (*this).used_digits_.wrapping_add(1));
        Self::BigitsShiftLeft(this, local_shift);
    }

    pub unsafe fn MultiplyByUInt32(this: *mut Self, factor: u32) {
        if factor == 1 {
            return;
        }
        if factor == 0 {
            Self::Zero(this);
            return;
        }
        if (*this).used_digits_ == 0 {
            return;
        }
        // The product of a bigit with the factor is of size kBigitSize + 32.
        // Assert that this number + 1 (for the carry) fits into double chunk.
        let mut carry: usize = 0;
        let mut i: i32 = 0;
        while i < (*this).used_digits_ {
            let product = (factor as usize)
                .wrapping_mul(*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) as usize)
                .wrapping_add(carry);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) =
                product as u32 & Self::kBigitMask;
            carry = product.wrapping_shr(Self::kBigitSize as u32);
            i = i.wrapping_add(1);
        }
        while carry != 0 {
            Self::EnsureCapacity(this, (*this).used_digits_.wrapping_add(1));
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, (*this).used_digits_ as usize) =
                carry as u32 & Self::kBigitMask;
            (*this).used_digits_ = (*this).used_digits_.wrapping_add(1);
            carry = carry.wrapping_shr(Self::kBigitSize as u32);
        }
    }

    pub unsafe fn MultiplyByUInt64(this: *mut Self, factor: usize) {
        if factor == 1 {
            return;
        }
        if factor == 0 {
            Self::Zero(this);
            return;
        }
        let mut carry: usize = 0;
        let low = factor & 0xFFFFFFFF;
        let high = factor >> 32;
        let mut i: i32 = 0;
        while i < (*this).used_digits_ {
            let product_low = low
                .wrapping_mul(*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) as usize);
            let product_high = high
                .wrapping_mul(*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) as usize);
            let tmp = (carry & Self::kBigitMask as usize).wrapping_add(product_low);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) =
                tmp as u32 & Self::kBigitMask;
            carry = carry
                .wrapping_shr(Self::kBigitSize as u32)
                .wrapping_add(tmp.wrapping_shr(Self::kBigitSize as u32))
                .wrapping_add(product_high.wrapping_shl((32 - Self::kBigitSize) as u32));
            i = i.wrapping_add(1);
        }
        while carry != 0 {
            Self::EnsureCapacity(this, (*this).used_digits_.wrapping_add(1));
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, (*this).used_digits_ as usize) =
                carry as u32 & Self::kBigitMask;
            (*this).used_digits_ = (*this).used_digits_.wrapping_add(1);
            carry = carry.wrapping_shr(Self::kBigitSize as u32);
        }
    }

    pub unsafe fn Square(this: *mut Self) {
        let product_length: i32 = 2i32.wrapping_mul((*this).used_digits_);
        Self::EnsureCapacity(this, product_length);
        // Comba multiplication: compute each column separately.
        // Example: r = a2a1a0 * b2b1b0.
        //    r =  1    * a0b0 +
        //        10    * (a1b0 + a0b1) +
        //        100   * (a2b0 + a1b1 + a0b2) +
        //        1000  * (a2b1 + a1b2) +
        //        10000 * a2b2
        //
        // In the worst case we have to accumulate nb-digits products of digit*digit.
        //
        // Assert that the additional number of bits in a DoubleChunk are enough to
        // sum up used_digits of Bigit*Bigit.
        if 1 << (2 * (Self::kChunkSize - Self::kBigitSize)) <= (*this).used_digits_ {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        let mut accumulator: usize = 0;
        // First shift the digits so we don't overwrite them.
        let copy_offset = (*this).used_digits_;
        let mut i: i32 = 0;
        while i < (*this).used_digits_ {
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, copy_offset.wrapping_add(i) as usize) =
                *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize);
            i = i.wrapping_add(1);
        }
        // We have two loops to avoid some 'if's in the loop.
        let mut i: i32 = 0;
        while i < (*this).used_digits_ {
            // Process temporary digit i with power i.
            // The sum of the two indices must be equal to i.
            let mut bigit_index1 = i;
            let mut bigit_index2: i32 = 0;
            // Sum all of the sub-products.
            while bigit_index1 >= 0 {
                let chunk1 = *__Cr_array_b7f31::<u32, 128>::op_index(
                    &raw mut (*this).bigits_,
                    copy_offset.wrapping_add(bigit_index1) as usize,
                );
                let chunk2 = *__Cr_array_b7f31::<u32, 128>::op_index(
                    &raw mut (*this).bigits_,
                    copy_offset.wrapping_add(bigit_index2) as usize,
                );
                accumulator = accumulator.wrapping_add((chunk1 as usize).wrapping_mul(chunk2 as usize));
                bigit_index1 = bigit_index1.wrapping_sub(1);
                bigit_index2 = bigit_index2.wrapping_add(1);
            }
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) =
                accumulator as u32 & Self::kBigitMask;
            accumulator = accumulator.wrapping_shr(Self::kBigitSize as u32);
            i = i.wrapping_add(1);
        }
        for i in (*this).used_digits_..product_length {
            let mut bigit_index1 = (*this).used_digits_.wrapping_sub(1);
            let mut bigit_index2 = i.wrapping_sub(bigit_index1);
            // Invariant: sum of both indices is again equal to i.
            // Inner loop runs 0 times on last iteration, emptying accumulator.
            while bigit_index2 < (*this).used_digits_ {
                let chunk1 = *__Cr_array_b7f31::<u32, 128>::op_index(
                    &raw mut (*this).bigits_,
                    copy_offset.wrapping_add(bigit_index1) as usize,
                );
                let chunk2 = *__Cr_array_b7f31::<u32, 128>::op_index(
                    &raw mut (*this).bigits_,
                    copy_offset.wrapping_add(bigit_index2) as usize,
                );
                accumulator = accumulator.wrapping_add((chunk1 as usize).wrapping_mul(chunk2 as usize));
                bigit_index1 = bigit_index1.wrapping_sub(1);
                bigit_index2 = bigit_index2.wrapping_add(1);
            }
            // The overwritten bigits_[i] will never be read in further loop iterations,
            // because bigit_index1 and bigit_index2 are always greater
            // than i - used_digits_.
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) =
                accumulator as u32 & Self::kBigitMask;
            accumulator = accumulator.wrapping_shr(Self::kBigitSize as u32);
        }
        // Since the result was guaranteed to lie inside the number the
        // accumulator must be 0 now.
        // Don't forget to update the used_digits and the exponent.
        (*this).used_digits_ = product_length;
        (*this).exponent_ = (*this).exponent_.wrapping_mul(2);
        Self::Clamp(this);
    }

    pub unsafe fn AssignPowerUInt16(this: *mut Self, mut base: u16, power_exponent: i32) {
        if power_exponent == 0 {
            Self::AssignUInt16(this, 1);
            return;
        }
        Self::Zero(this);
        let mut shifts: i32 = 0;
        // We expect base to be in range 2-32, and most often to be 10.
        // It does not make much sense to implement different algorithms for counting
        // the bits.
        while (base & 1) == 0 {
            base >>= 1;
            shifts = shifts.wrapping_add(1);
        }
        let mut bit_size: i32 = 0;
        let mut tmp_base = base as i32;
        while tmp_base != 0 {
            tmp_base >>= 1;
            bit_size = bit_size.wrapping_add(1);
        }
        let final_size = bit_size.wrapping_mul(power_exponent);
        // 1 extra bigit for the shifting, and one for rounded final_size.
        Self::EnsureCapacity(this, (final_size / Self::kBigitSize).wrapping_add(2));
        // Left to Right exponentiation.
        let mut mask: i32 = 1;
        while power_exponent >= mask {
            mask <<= 1;
        }
        // The mask is now pointing to the bit above the most significant 1-bit of
        // power_exponent.
        // Get rid of first 1-bit;
        mask >>= 2;
        let mut this_value = base as usize;
        let mut delayed_multipliciation = false;
        let max_32bits: usize = 0xFFFFFFFF;
        while mask != 0 && this_value <= max_32bits {
            this_value = this_value.wrapping_mul(this_value);
            // Verify that there is enough space in this_value to perform the
            // multiplication.  The first bit_size bits must be 0.
            if (power_exponent & mask) != 0 {
                let base_bits_mask: usize = !1usize.wrapping_shl(64i32.wrapping_sub(bit_size) as u32).wrapping_sub(1);
                let high_bits_zero = (this_value & base_bits_mask) == 0;
                if high_bits_zero {
                    this_value = this_value.wrapping_mul(base as usize);
                } else {
                    delayed_multipliciation = true;
                }
            }
            mask >>= 1;
        }
        Self::AssignUInt64(this, this_value);
        if delayed_multipliciation {
            Self::MultiplyByUInt32(this, base as u32);
        }
        // Now do the same thing as a bignum.
        while mask != 0 {
            Self::Square(this);
            if (power_exponent & mask) != 0 {
                Self::MultiplyByUInt32(this, base as u32);
            }
            mask >>= 1;
        }
        // And finally add the saved shifts.
        Self::ShiftLeft(this, shifts.wrapping_mul(power_exponent));
    }

    /// Pseudocode:
    ///  int result = this / other;
    ///  this = this % other;
    /// In the worst case this function is in O(this/other).
    /// Precondition: this/other < 16bit.
    pub unsafe fn DivideModuloIntBignum(this: *mut Self, other: *const Self) -> u16 {
        // Easy case: if we have less digits than the divisor than the result is 0.
        // Note: this handles the case where this == 0, too.
        if Self::BigitLength(this) < Self::BigitLength(other) {
            return 0;
        }
        Self::Align(this, other);
        let mut result: u16 = 0;
        // Start by removing multiples of 'other' until both numbers have the same
        // number of digits.
        while Self::BigitLength(this) > Self::BigitLength(other) {
            // This naive approach is extremely inefficient if the this divided other
            // might be big. This function is implemented for doubleToString where
            // the result should be small (less than 10).
            // Remove the multiples of the first digit.
            // Example this = 23 and other equals 9. -> Remove 2 multiples.
            result = result.wrapping_add(*__Cr_array_b7f31::<u32, 128>::op_index(
                &raw mut (*this).bigits_,
                (*this).used_digits_.wrapping_sub(1) as usize,
            ) as u16);
            Self::SubtractTimes(
                this,
                other,
                *__Cr_array_b7f31::<u32, 128>::op_index(
                    &raw mut (*this).bigits_,
                    (*this).used_digits_.wrapping_sub(1) as usize,
                ) as i32,
            );
        }
        // Both bignums are at the same length now.
        // Since other has more than 0 digits we know that the access to
        // bigits_[used_digits_ - 1] is safe.
        let this_bigit = *__Cr_array_b7f31::<u32, 128>::op_index(
            &raw mut (*this).bigits_,
            (*this).used_digits_.wrapping_sub(1) as usize,
        );
        let other_bigit = *__Cr_array_b7f31::<u32, 128>::op_index_const(
            &raw const (*other).bigits_,
            (*other).used_digits_.wrapping_sub(1) as usize,
        );
        if (*other).used_digits_ == 1 {
            // Shortcut for easy (and common) case.
            let quotient = rt::div(this_bigit, other_bigit) as i32;
            *__Cr_array_b7f31::<u32, 128>::op_index(
                &raw mut (*this).bigits_,
                (*this).used_digits_.wrapping_sub(1) as usize,
            ) = this_bigit.wrapping_sub(other_bigit.wrapping_mul(quotient as u32));
            result = result.wrapping_add(quotient as u16);
            Self::Clamp(this);
            return result;
        }
        let division_estimate = rt::div(this_bigit, other_bigit.wrapping_add(1)) as i32;
        result = result.wrapping_add(division_estimate as u16);
        Self::SubtractTimes(this, other, division_estimate);
        if other_bigit.wrapping_mul(division_estimate.wrapping_add(1) as u32) > this_bigit {
            // No need to even try to subtract. Even if other's remaining digits were 0
            // another subtraction would be too much.
            return result;
        }
        while Self::LessEqual(other, this) {
            Self::SubtractBignum(this, other);
            result = result.wrapping_add(1);
        }
        result
    }
}

pub unsafe fn SizeInHexChars_u32(mut number: u32) -> i32 {
    let mut result: i32 = 0;
    while number != 0 {
        number >>= 4;
        result = result.wrapping_add(1);
    }
    result
}

impl Bignum {
    pub unsafe fn ToHexString(this: *const Self, buffer: *mut i8, buffer_size: i32) -> bool {
        // Each bigit must be printable as separate hex-character.
        let kHexCharsPerBigit = Self::kBigitSize / 4;
        if (*this).used_digits_ == 0 {
            if buffer_size < 2 {
                return false;
            }
            *buffer.add(0) = b'0' as i8;
            *buffer.add(1) = 0;
            return true;
        }
        // We add 1 for the terminating '\0' character.
        let needed_chars = Self::BigitLength(this)
            .wrapping_sub(1)
            .wrapping_mul(kHexCharsPerBigit)
            .wrapping_add(SizeInHexChars_u32(*__Cr_array_b7f31::<u32, 128>::op_index_const(
                &raw const (*this).bigits_,
                (*this).used_digits_.wrapping_sub(1) as usize,
            )))
            .wrapping_add(1);
        if needed_chars > buffer_size {
            return false;
        }
        let mut string_index = needed_chars.wrapping_sub(1);
        let v_1 = string_index;
        string_index = v_1.wrapping_sub(1);
        *buffer.offset(v_1 as isize) = 0;
        let mut i: i32 = 0;
        while i < (*this).exponent_ {
            for _ in 0..kHexCharsPerBigit {
                let v_2 = string_index;
                string_index = v_2.wrapping_sub(1);
                *buffer.offset(v_2 as isize) = b'0' as i8;
            }
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 0;
        while i < (*this).used_digits_.wrapping_sub(1) {
            let mut current_bigit =
                *__Cr_array_b7f31::<u32, 128>::op_index_const(&raw const (*this).bigits_, i as usize);
            for _ in 0..kHexCharsPerBigit {
                let v_3 = string_index;
                string_index = v_3.wrapping_sub(1);
                *buffer.offset(v_3 as isize) = HexCharOfValue((current_bigit & 0xF) as i32);
                current_bigit >>= 4;
            }
            i = i.wrapping_add(1);
        }
        // And finally the last bigit.
        let mut most_significant_bigit = *__Cr_array_b7f31::<u32, 128>::op_index_const(
            &raw const (*this).bigits_,
            (*this).used_digits_.wrapping_sub(1) as usize,
        );
        while most_significant_bigit != 0 {
            let v_4 = string_index;
            string_index = v_4.wrapping_sub(1);
            *buffer.offset(v_4 as isize) = HexCharOfValue((most_significant_bigit & 0xF) as i32);
            most_significant_bigit >>= 4;
        }
        true
    }

    pub unsafe fn BigitAt(this: *const Self, index: i32) -> u32 {
        if index >= Self::BigitLength(this) {
            return 0;
        }
        if index < (*this).exponent_ {
            return 0;
        }
        *__Cr_array_b7f31::<u32, 128>::op_index_const(
            &raw const (*this).bigits_,
            index.wrapping_sub((*this).exponent_) as usize,
        )
    }

    pub unsafe fn Compare(a: *const Self, b: *const Self) -> i32 {
        let bigit_length_a = Self::BigitLength(a);
        let bigit_length_b = Self::BigitLength(b);
        if bigit_length_a < bigit_length_b {
            return -1;
        }
        if bigit_length_a > bigit_length_b {
            return 1;
        }
        let mut i = bigit_length_a.wrapping_sub(1);
        while i >= (*a).exponent_.min((*b).exponent_) {
            let bigit_a = Self::BigitAt(a, i);
            let bigit_b = Self::BigitAt(b, i);
            if bigit_a < bigit_b {
                return -1;
            }
            if bigit_a > bigit_b {
                return 1;
            }
            // Otherwise they are equal up to this digit. Try the next digit.
            i = i.wrapping_sub(1);
        }
        0
    }

    /// Returns Compare(a + b, c);
    pub unsafe fn PlusCompare(a: *const Self, b: *const Self, c: *const Self) -> i32 {
        if Self::BigitLength(a) < Self::BigitLength(b) {
            return Self::PlusCompare(b, a, c);
        }
        if Self::BigitLength(a).wrapping_add(1) < Self::BigitLength(c) {
            return -1;
        }
        if Self::BigitLength(a) > Self::BigitLength(c) {
            return 1;
        }
        // The exponent encodes 0-bigits. So if there are more 0-digits in 'a' than
        // 'b' has digits, then the bigit-length of 'a'+'b' must be equal to the one
        // of 'a'.
        if (*a).exponent_ >= Self::BigitLength(b) && Self::BigitLength(a) < Self::BigitLength(c) {
            return -1;
        }
        let mut borrow: u32 = 0;
        // Starting at min_exponent all digits are == 0. So no need to compare them.
        let min_exponent = (*a).exponent_.min((*b).exponent_).min((*c).exponent_);
        let mut i = Self::BigitLength(c).wrapping_sub(1);
        while i >= min_exponent {
            let chunk_a = Self::BigitAt(a, i);
            let chunk_b = Self::BigitAt(b, i);
            let chunk_c = Self::BigitAt(c, i);
            let sum = chunk_a.wrapping_add(chunk_b);
            if sum > chunk_c.wrapping_add(borrow) {
                return 1;
            } else {
                borrow = chunk_c.wrapping_add(borrow).wrapping_sub(sum);
                if borrow > 1 {
                    return -1;
                }
                borrow = borrow.wrapping_shl(Self::kBigitSize as u32);
            }
            i = i.wrapping_sub(1);
        }
        if borrow == 0 {
            return 0;
        }
        -1
    }

    pub unsafe fn Clamp(this: *mut Self) {
        while (*this).used_digits_ > 0
            && *__Cr_array_b7f31::<u32, 128>::op_index(
                &raw mut (*this).bigits_,
                (*this).used_digits_.wrapping_sub(1) as usize,
            ) == 0
        {
            (*this).used_digits_ = (*this).used_digits_.wrapping_sub(1);
        }
        if (*this).used_digits_ == 0 {
            // Zero.
            (*this).exponent_ = 0;
        }
    }

    pub unsafe fn IsClamped(this: *const Self) -> bool {
        (*this).used_digits_ == 0
            || *__Cr_array_b7f31::<u32, 128>::op_index_const(
                &raw const (*this).bigits_,
                (*this).used_digits_.wrapping_sub(1) as usize,
            ) != 0
    }

    pub unsafe fn Zero(this: *mut Self) {
        let mut i: i32 = 0;
        while i < (*this).used_digits_ {
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) = 0;
            i = i.wrapping_add(1);
        }
        (*this).used_digits_ = 0;
        (*this).exponent_ = 0;
    }

    pub unsafe fn Align(this: *mut Self, other: *const Self) {
        if (*this).exponent_ > (*other).exponent_ {
            // If "X" represents a "hidden" digit (by the exponent) then we are in the
            // following case (a == this, b == other):
            // a:  aaaaaaXXXX   or a:   aaaaaXXX
            // b:     bbbbbbX      b: bbbbbbbbXX
            // We replace some of the hidden digits (X) of a with 0 digits.
            // a:  aaaaaa000X   or a:   aaaaa0XX
            let zero_digits = (*this).exponent_.wrapping_sub((*other).exponent_);
            Self::EnsureCapacity(this, (*this).used_digits_.wrapping_add(zero_digits));
            let mut i = (*this).used_digits_.wrapping_sub(1);
            while i >= 0 {
                *__Cr_array_b7f31::<u32, 128>::op_index(
                    &raw mut (*this).bigits_,
                    i.wrapping_add(zero_digits) as usize,
                ) = *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize);
                i = i.wrapping_sub(1);
            }
            for i in 0..zero_digits {
                *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) = 0;
            }
            (*this).used_digits_ = (*this).used_digits_.wrapping_add(zero_digits);
            (*this).exponent_ = (*this).exponent_.wrapping_sub(zero_digits);
        }
    }

    /// Requires this to have enough capacity (no tests done).
    /// Updates used_digits_ if necessary.
    /// by must be < kBigitSize.
    pub unsafe fn BigitsShiftLeft(this: *mut Self, shift_amount: i32) {
        let mut carry: u32 = 0;
        let mut i: i32 = 0;
        while i < (*this).used_digits_ {
            let new_carry = (*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize))
                .wrapping_shr(Self::kBigitSize.wrapping_sub(shift_amount) as u32);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) =
                (*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize))
                    .wrapping_shl(shift_amount as u32)
                    .wrapping_add(carry)
                    & Self::kBigitMask;
            carry = new_carry;
            i = i.wrapping_add(1);
        }
        if carry != 0 {
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, (*this).used_digits_ as usize) = carry;
            (*this).used_digits_ = (*this).used_digits_.wrapping_add(1);
        }
    }

    pub unsafe fn SubtractTimes(this: *mut Self, other: *const Self, factor: i32) {
        if factor < 3 {
            for _ in 0..factor {
                Self::SubtractBignum(this, other);
            }
            return;
        }
        let mut borrow: u32 = 0;
        let exponent_diff = (*other).exponent_.wrapping_sub((*this).exponent_);
        let mut i: i32 = 0;
        while i < (*other).used_digits_ {
            let product = (factor as usize)
                .wrapping_mul(
                    *__Cr_array_b7f31::<u32, 128>::op_index_const(&raw const (*other).bigits_, i as usize) as usize
                );
            let remove = (borrow as usize).wrapping_add(product);
            let difference = (*__Cr_array_b7f31::<u32, 128>::op_index(
                &raw mut (*this).bigits_,
                i.wrapping_add(exponent_diff) as usize,
            ))
            .wrapping_sub(remove as u32 & Self::kBigitMask);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i.wrapping_add(exponent_diff) as usize) =
                difference & Self::kBigitMask;
            borrow = difference
                .wrapping_shr((Self::kChunkSize - 1) as u32)
                .wrapping_add(remove.wrapping_shr(Self::kBigitSize as u32) as u32);
            i = i.wrapping_add(1);
        }
        let mut i = (*other).used_digits_.wrapping_add(exponent_diff);
        while i < (*this).used_digits_ {
            if borrow == 0 {
                return;
            }
            let difference =
                (*__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize)).wrapping_sub(borrow);
            *__Cr_array_b7f31::<u32, 128>::op_index(&raw mut (*this).bigits_, i as usize) =
                difference & Self::kBigitMask;
            borrow = difference.wrapping_shr((Self::kChunkSize - 1) as u32);
            i = i.wrapping_add(1);
        }
        Self::Clamp(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bignum {
    /// Zero-initialize the bigits storage.
    pub bigits_: __Cr_array_b7f31<u32, 128>,
    pub used_digits_: i32,
    /// The Bignum's value equals value(bigits_) * 2^(exponent_ * kBigitSize).
    pub exponent_: i32,
}

impl Bignum {
    /// 3584 = 128 * 28. We can represent 2^3584 > 10^1000 accurately.
    /// This bignum can encode much bigger numbers, since it contains an
    /// exponent.
    pub const kMaxSignificantBits: i32 = 3584;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).bigits_ = __Cr_array_b7f31::<u32, 128> { __elems_: [0; 128] };
        (*this).used_digits_ = 0;
        (*this).exponent_ = 0;
    }

    #[inline]
    pub unsafe fn Times10(this: *mut Self) { Self::MultiplyByUInt32(this, 10); }

    #[inline]
    pub unsafe fn Equal(a: *const Self, b: *const Self) -> bool { Self::Compare(a, b) == 0 }

    #[inline]
    pub unsafe fn LessEqual(a: *const Self, b: *const Self) -> bool { Self::Compare(a, b) <= 0 }

    #[inline]
    pub unsafe fn Less(a: *const Self, b: *const Self) -> bool { Self::Compare(a, b) < 0 }

    /// Returns a + b == c
    #[inline]
    pub unsafe fn PlusEqual(a: *const Self, b: *const Self, c: *const Self) -> bool { Self::PlusCompare(a, b, c) == 0 }

    /// Returns a + b <= c
    #[inline]
    pub unsafe fn PlusLessEqual(a: *const Self, b: *const Self, c: *const Self) -> bool {
        Self::PlusCompare(a, b, c) <= 0
    }

    /// Returns a + b < c
    #[inline]
    pub unsafe fn PlusLess(a: *const Self, b: *const Self, c: *const Self) -> bool { Self::PlusCompare(a, b, c) < 0 }

    pub const kChunkSize: i32 = (size_of::<u32>() * 8) as i32;

    /// With bigit size of 28 we loose some bits, but a double still fits easily
    /// into two chunks, and more importantly we can use the Comba multiplication.
    pub const kBigitSize: i32 = 28;

    pub const kBigitMask: u32 = ((1i32 << Self::kBigitSize) - 1) as u32;

    /// Every instance allocates kBigitLength chunks on the stack. Bignums cannot
    /// grow. There are no checks if the stack-allocated space is sufficient.
    pub const kBigitCapacity: i32 = Self::kMaxSignificantBits / Self::kBigitSize;

    #[inline]
    pub unsafe fn EnsureCapacity(this: *mut Self, size: i32) {
        if size > Self::kBigitCapacity {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }

    /// BigitLength includes the "hidden" digits encoded in the exponent.
    #[inline]
    pub unsafe fn BigitLength(this: *const Self) -> i32 { (*this).used_digits_.wrapping_add((*this).exponent_) }
}
