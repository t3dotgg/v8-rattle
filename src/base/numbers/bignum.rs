// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/numbers/bignum.cc, src/base/numbers/bignum.h

use crate::lib::array::array;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::strings::hex_char_of_value;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bignum {
    /// Zero-initialize the bigits storage.
    pub bigits: array<u32, 128>,
    pub used_digits: i32,
    /// The Bignum's value equals value(bigits) * 2^(exponent * BIGIT_SIZE).
    pub exponent: i32,
}

impl Bignum {
    /// 3584 = 128 * 28. We can represent 2^3584 > 10^1000 accurately.
    /// This bignum can encode much bigger numbers, since it contains an
    /// exponent.
    pub const MAX_SIGNIFICANT_BITS: i32 = 3584;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().bigits = array::<u32, 128> { __elems: [0; 128] };
        self.m().used_digits = 0;
        self.m().exponent = 0;
    }

    #[inline]
    pub unsafe fn times10(&self) { self.multiply_by_uint32(10); }

    #[inline]
    pub unsafe fn equal(a: Ptr<Self>, b: Ptr<Self>) -> bool { Self::compare(a, b) == 0 }

    #[inline]
    pub unsafe fn less_equal(a: Ptr<Self>, b: Ptr<Self>) -> bool { Self::compare(a, b) <= 0 }

    #[inline]
    pub unsafe fn less(a: Ptr<Self>, b: Ptr<Self>) -> bool { Self::compare(a, b) < 0 }

    /// Returns a + b == c
    #[inline]
    pub unsafe fn plus_equal(a: Ptr<Self>, b: Ptr<Self>, c: Ptr<Self>) -> bool { Self::plus_compare(a, b, c) == 0 }

    /// Returns a + b <= c
    #[inline]
    pub unsafe fn plus_less_equal(a: Ptr<Self>, b: Ptr<Self>, c: Ptr<Self>) -> bool { Self::plus_compare(a, b, c) <= 0 }

    /// Returns a + b < c
    #[inline]
    pub unsafe fn plus_less(a: Ptr<Self>, b: Ptr<Self>, c: Ptr<Self>) -> bool { Self::plus_compare(a, b, c) < 0 }

    pub const CHUNK_SIZE: i32 = (size_of::<u32>() * 8) as i32;

    /// With bigit size of 28 we loose some bits, but a double still fits easily
    /// into two chunks, and more importantly we can use the Comba multiplication.
    pub const BIGIT_SIZE: i32 = 28;

    pub const BIGIT_MASK: u32 = ((1i32 << Self::BIGIT_SIZE) - 1) as u32;

    /// Every instance allocates kBigitLength chunks on the stack. Bignums cannot
    /// grow. There are no checks if the stack-allocated space is sufficient.
    pub const BIGIT_CAPACITY: i32 = Self::MAX_SIGNIFICANT_BITS / Self::BIGIT_SIZE;

    #[inline]
    pub unsafe fn ensure_capacity(&self, size: i32) {
        if size > Self::BIGIT_CAPACITY {
            unreachable!();
        }
    }

    /// bigit_length includes the "hidden" digits encoded in the exponent.
    #[inline]
    pub unsafe fn bigit_length(&self) -> i32 { self.used_digits.wrapping_add(self.exponent) }

    /// Guaranteed to lie in one Bigit.
    pub unsafe fn assign_uint16(&self, value: u16) {
        // DCHECK_GE(BIGIT_SIZE, BitSize(value));
        self.zero();
        if value == 0 {
            return;
        }
        self.ensure_capacity(1);
        *self.bigits.index_mut(0).m() = value as u32;
        self.m().used_digits = 1;
    }

    pub unsafe fn assign_uint64(&self, mut value: usize) {
        let uint64_size: i32 = 64;
        self.zero();
        if value == 0 {
            return;
        }
        let needed_bigits = uint64_size / Self::BIGIT_SIZE + 1;
        self.ensure_capacity(needed_bigits);
        for i in 0..needed_bigits {
            *self.bigits.index_mut(i as usize).m() = value as u32 & Self::BIGIT_MASK;
            value = value >> Self::BIGIT_SIZE;
        }
        self.m().used_digits = needed_bigits;
        self.clamp();
    }

    pub unsafe fn assign_bignum(&self, other: Ptr<Self>) {
        self.m().exponent = other.exponent;
        let mut i: i32 = 0;
        while i < other.used_digits {
            *self.bigits.index_mut(i as usize).m() = *other.bigits.index(i as usize);
            i += 1;
        }
        // Clear the excess digits (if there were any).
        let mut i = other.used_digits;
        while i < self.used_digits {
            *self.bigits.index_mut(i as usize).m() = 0;
            i += 1;
        }
        self.m().used_digits = other.used_digits;
    }
}

pub unsafe fn hex_char_value(c: i8) -> i32 {
    if b'0' as i8 <= c && c <= b'9' as i8 {
        return c as i32 - b'0' as i32;
    }
    if b'a' as i8 <= c && c <= b'f' as i8 {
        return 10 + c as i32 - b'a' as i32;
    }
    if b'A' as i8 <= c && c <= b'F' as i8 {
        return 10 + c as i32 - b'A' as i32;
    }
    unreachable!()
}

impl Bignum {
    pub unsafe fn assign_hex_string(&self, value: string_view) {
        self.zero();
        let length = value.length() as i32;
        let needed_bigits = length.wrapping_mul(4) / Self::BIGIT_SIZE + 1;
        self.ensure_capacity(needed_bigits);
        let mut string_index = length.wrapping_sub(1);
        for i in 0..needed_bigits - 1 {
            // These bigits are guaranteed to be "full".
            let mut current_bigit: u32 = 0;
            for j in 0..Self::BIGIT_SIZE / 4 {
                current_bigit =
                    current_bigit.wrapping_add((hex_char_value(*value.index(string_index as usize)) << (j * 4)) as u32);
                string_index = string_index.wrapping_sub(1);
            }
            *self.bigits.index_mut(i as usize).m() = current_bigit;
        }
        self.m().used_digits = needed_bigits - 1;
        let mut most_significant_bigit: u32 = 0; // Could be = 0;
        let mut j: i32 = 0;
        while j <= string_index {
            most_significant_bigit <<= 4;
            most_significant_bigit =
                most_significant_bigit.wrapping_add(hex_char_value(*value.index(j as usize)) as u32);
            j = j.wrapping_add(1);
        }
        if most_significant_bigit != 0 {
            *self.bigits.index_mut(self.used_digits as usize).m() = most_significant_bigit;
            self.m().used_digits = self.used_digits.wrapping_add(1);
        }
        self.clamp();
    }

    pub unsafe fn add_bignum(&self, other: Ptr<Self>) {
        rt::dcheck!(self.is_clamped());
        rt::dcheck!(other.is_clamped());
        // If this has a greater exponent than other append zero-bigits to this.
        // After this call exponent <= other.exponent.
        self.align(other);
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

        self.ensure_capacity(
            1i32.wrapping_add(self.bigit_length().max(other.bigit_length())).wrapping_sub(self.exponent),
        );
        let mut carry: u32 = 0;
        let mut bigit_pos = other.exponent.wrapping_sub(self.exponent);
        rt::dcheck!(bigit_pos >= 0);
        let mut i: i32 = 0;
        while i < other.used_digits {
            let sum = (*self.bigits.index_mut(bigit_pos as usize))
                .wrapping_add(*other.bigits.index(i as usize))
                .wrapping_add(carry);
            *self.bigits.index_mut(bigit_pos as usize).m() = sum & Self::BIGIT_MASK;
            carry = sum >> Self::BIGIT_SIZE;
            bigit_pos = bigit_pos.wrapping_add(1);
            i += 1;
        }
        while carry != 0 {
            let sum = (*self.bigits.index_mut(bigit_pos as usize)).wrapping_add(carry);
            *self.bigits.index_mut(bigit_pos as usize).m() = sum & Self::BIGIT_MASK;
            carry = sum >> Self::BIGIT_SIZE;
            bigit_pos = bigit_pos.wrapping_add(1);
        }
        self.m().used_digits = bigit_pos.max(self.used_digits);
        rt::dcheck!(self.is_clamped());
    }

    /// Precondition: this >= other.
    pub unsafe fn subtract_bignum(&self, other: Ptr<Self>) {
        rt::dcheck!(self.is_clamped());
        rt::dcheck!(other.is_clamped());
        // We require this to be bigger than other.
        rt::dcheck!(Self::less_equal(other, self.p()));
        self.align(other);
        let offset = other.exponent.wrapping_sub(self.exponent);
        let mut borrow: u32 = 0;
        let mut i: i32 = 0;
        while i < other.used_digits {
            rt::dcheck!(borrow == 0 || borrow == 1);
            let difference = (*self.bigits.index_mut(i.wrapping_add(offset) as usize))
                .wrapping_sub(*other.bigits.index(i as usize))
                .wrapping_sub(borrow);
            *self.bigits.index_mut(i.wrapping_add(offset) as usize).m() = difference & Self::BIGIT_MASK;
            borrow = difference >> (Self::CHUNK_SIZE - 1);
            i += 1;
        }
        while borrow != 0 {
            let difference = (*self.bigits.index_mut(i.wrapping_add(offset) as usize)).wrapping_sub(borrow);
            *self.bigits.index_mut(i.wrapping_add(offset) as usize).m() = difference & Self::BIGIT_MASK;
            borrow = difference >> (Self::CHUNK_SIZE - 1);
            i = i.wrapping_add(1);
        }
        self.clamp();
    }

    pub unsafe fn shift_left(&self, shift_amount: i32) {
        if self.used_digits == 0 {
            return;
        }
        self.m().exponent = self.exponent.wrapping_add(shift_amount / Self::BIGIT_SIZE);
        let local_shift = shift_amount % Self::BIGIT_SIZE;
        self.ensure_capacity(self.used_digits.wrapping_add(1));
        self.bigits_shift_left(local_shift);
    }

    pub unsafe fn multiply_by_uint32(&self, factor: u32) {
        if factor == 1 {
            return;
        }
        if factor == 0 {
            self.zero();
            return;
        }
        if self.used_digits == 0 {
            return;
        }
        // The product of a bigit with the factor is of size BIGIT_SIZE + 32.
        // Assert that this number + 1 (for the carry) fits into double chunk.
        // DCHECK_GE(kDoubleChunkSize, BIGIT_SIZE + 32 + 1);
        let mut carry: usize = 0;
        let mut i: i32 = 0;
        while i < self.used_digits {
            let product = (factor as usize * *self.bigits.index_mut(i as usize) as usize).wrapping_add(carry);
            *self.bigits.index_mut(i as usize).m() = product as u32 & Self::BIGIT_MASK;
            carry = product >> Self::BIGIT_SIZE;
            i += 1;
        }
        while carry != 0 {
            self.ensure_capacity(self.used_digits.wrapping_add(1));
            *self.bigits.index_mut(self.used_digits as usize).m() = carry as u32 & Self::BIGIT_MASK;
            self.m().used_digits = self.used_digits.wrapping_add(1);
            carry >>= Self::BIGIT_SIZE;
        }
    }

    pub unsafe fn multiply_by_uint64(&self, factor: usize) {
        if factor == 1 {
            return;
        }
        if factor == 0 {
            self.zero();
            return;
        }
        rt::dcheck!(Self::BIGIT_SIZE < 32);
        let mut carry: usize = 0;
        let low = factor & 0xFFFFFFFF;
        let high = factor >> 32;
        let mut i: i32 = 0;
        while i < self.used_digits {
            let product_low = low * *self.bigits.index_mut(i as usize) as usize;
            let product_high = high * *self.bigits.index_mut(i as usize) as usize;
            let tmp = (carry & Self::BIGIT_MASK as usize) + product_low;
            *self.bigits.index_mut(i as usize).m() = tmp as u32 & Self::BIGIT_MASK;
            carry = ((carry >> Self::BIGIT_SIZE) + (tmp >> Self::BIGIT_SIZE))
                .wrapping_add(product_high.wrapping_shl((32 - Self::BIGIT_SIZE) as u32));
            i += 1;
        }
        while carry != 0 {
            self.ensure_capacity(self.used_digits.wrapping_add(1));
            *self.bigits.index_mut(self.used_digits as usize).m() = carry as u32 & Self::BIGIT_MASK;
            self.m().used_digits = self.used_digits.wrapping_add(1);
            carry >>= Self::BIGIT_SIZE;
        }
    }

    pub unsafe fn square(&self) {
        rt::dcheck!(self.is_clamped());
        let product_length: i32 = 2i32.wrapping_mul(self.used_digits);
        self.ensure_capacity(product_length);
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
        if 1 << (2 * (Self::CHUNK_SIZE - Self::BIGIT_SIZE)) <= self.used_digits {
            unimplemented!();
        }
        let mut accumulator: usize = 0;
        // First shift the digits so we don't overwrite them.
        let copy_offset = self.used_digits;
        let mut i: i32 = 0;
        while i < self.used_digits {
            *self.bigits.index_mut(copy_offset.wrapping_add(i) as usize).m() = *self.bigits.index_mut(i as usize);
            i += 1;
        }
        // We have two loops to avoid some 'if's in the loop.
        let mut i: i32 = 0;
        while i < self.used_digits {
            // Process temporary digit i with power i.
            // The sum of the two indices must be equal to i.
            let mut bigit_index1 = i;
            let mut bigit_index2: i32 = 0;
            // Sum all of the sub-products.
            while bigit_index1 >= 0 {
                let chunk1 = *self.bigits.index_mut(copy_offset.wrapping_add(bigit_index1) as usize);
                let chunk2 = *self.bigits.index_mut(copy_offset.wrapping_add(bigit_index2) as usize);
                accumulator = accumulator.wrapping_add(chunk1 as usize * chunk2 as usize);
                bigit_index1 -= 1;
                bigit_index2 = bigit_index2.wrapping_add(1);
            }
            *self.bigits.index_mut(i as usize).m() = accumulator as u32 & Self::BIGIT_MASK;
            accumulator >>= Self::BIGIT_SIZE;
            i += 1;
        }
        for i in self.used_digits..product_length {
            let mut bigit_index1 = self.used_digits.wrapping_sub(1);
            let mut bigit_index2 = i.wrapping_sub(bigit_index1);
            // Invariant: sum of both indices is again equal to i.
            // Inner loop runs 0 times on last iteration, emptying accumulator.
            while bigit_index2 < self.used_digits {
                let chunk1 = *self.bigits.index_mut(copy_offset.wrapping_add(bigit_index1) as usize);
                let chunk2 = *self.bigits.index_mut(copy_offset.wrapping_add(bigit_index2) as usize);
                accumulator = accumulator.wrapping_add(chunk1 as usize * chunk2 as usize);
                bigit_index1 = bigit_index1.wrapping_sub(1);
                bigit_index2 += 1;
            }
            // The overwritten bigits[i] will never be read in further loop iterations,
            // because bigit_index1 and bigit_index2 are always greater
            // than i - used_digits.
            *self.bigits.index_mut(i as usize).m() = accumulator as u32 & Self::BIGIT_MASK;
            accumulator >>= Self::BIGIT_SIZE;
        }
        // Since the result was guaranteed to lie inside the number the
        // accumulator must be 0 now.
        rt::dcheck!(accumulator == 0);
        // Don't forget to update the used_digits and the exponent.
        self.m().used_digits = product_length;
        self.m().exponent = self.exponent.wrapping_mul(2);
        self.clamp();
    }

    pub unsafe fn assign_power_uint16(&self, mut base: u16, power_exponent: i32) {
        rt::dcheck!(base != 0);
        rt::dcheck!(power_exponent >= 0);
        if power_exponent == 0 {
            self.assign_uint16(1);
            return;
        }
        self.zero();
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
        self.ensure_capacity(final_size / Self::BIGIT_SIZE + 2);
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
        self.assign_uint64(this_value);
        if delayed_multipliciation {
            self.multiply_by_uint32(base as u32);
        }
        // Now do the same thing as a bignum.
        while mask != 0 {
            self.square();
            if (power_exponent & mask) != 0 {
                self.multiply_by_uint32(base as u32);
            }
            mask >>= 1;
        }
        // And finally add the saved shifts.
        self.shift_left(shifts.wrapping_mul(power_exponent));
    }

    /// Pseudocode:
    ///  int result = this / other;
    ///  this = this % other;
    /// In the worst case this function is in O(this/other).
    /// Precondition: this/other < 16bit.
    pub unsafe fn divide_modulo_int_bignum(&self, other: Ptr<Self>) -> u16 {
        rt::dcheck!(self.is_clamped());
        rt::dcheck!(other.is_clamped());
        rt::dcheck!(other.used_digits > 0);
        // Easy case: if we have less digits than the divisor than the result is 0.
        // Note: this handles the case where this == 0, too.
        if self.bigit_length() < other.bigit_length() {
            return 0;
        }
        self.align(other);
        let mut result: u16 = 0;
        // Start by removing multiples of 'other' until both numbers have the same
        // number of digits.
        while self.bigit_length() > other.bigit_length() {
            // This naive approach is extremely inefficient if the this divided other
            // might be big. This function is implemented for doubleToString where
            // the result should be small (less than 10).
            // DCHECK(other.bigits[other.used_digits - 1] >= ((1 << BIGIT_SIZE) / 16));
            // Remove the multiples of the first digit.
            // Example this = 23 and other equals 9. -> Remove 2 multiples.
            result = result.wrapping_add(*self.bigits.index_mut(self.used_digits.wrapping_sub(1) as usize) as u16);
            self.subtract_times(other, *self.bigits.index_mut(self.used_digits.wrapping_sub(1) as usize) as i32);
        }
        rt::dcheck!(self.bigit_length() == other.bigit_length());
        // Both bignums are at the same length now.
        // Since other has more than 0 digits we know that the access to
        // bigits[used_digits - 1] is safe.
        let this_bigit = *self.bigits.index_mut(self.used_digits.wrapping_sub(1) as usize);
        let other_bigit = *other.bigits.index(other.used_digits.wrapping_sub(1) as usize);
        if other.used_digits == 1 {
            // Shortcut for easy (and common) case.
            let quotient = rt::div(this_bigit, other_bigit) as i32;
            *self.bigits.index_mut(self.used_digits.wrapping_sub(1) as usize).m() =
                this_bigit.wrapping_sub(other_bigit.wrapping_mul(quotient as u32));
            result = result.wrapping_add(quotient as u16);
            self.clamp();
            return result;
        }
        let division_estimate = rt::div(this_bigit, other_bigit.wrapping_add(1)) as i32;
        result = result.wrapping_add(division_estimate as u16);
        self.subtract_times(other, division_estimate);
        if other_bigit.wrapping_mul(division_estimate.wrapping_add(1) as u32) > this_bigit {
            // No need to even try to subtract. Even if other's remaining digits were 0
            // another subtraction would be too much.
            return result;
        }
        while Self::less_equal(other, self.p()) {
            self.subtract_bignum(other);
            result = result.wrapping_add(1);
        }
        result
    }
}

pub unsafe fn size_in_hex_chars(mut number: u32) -> i32 {
    // DCHECK_GT(number, 0);
    let mut result: i32 = 0;
    while number != 0 {
        number >>= 4;
        result = result.wrapping_add(1);
    }
    result
}

impl Bignum {
    pub unsafe fn to_hex_string(&self, buffer: Ptr<i8>, buffer_size: i32) -> bool {
        rt::dcheck!(self.is_clamped());
        // Each bigit must be printable as separate hex-character.
        rt::dcheck!(Self::BIGIT_SIZE % 4 == 0);
        let hex_chars_per_bigit = Self::BIGIT_SIZE / 4;
        if self.used_digits == 0 {
            if buffer_size < 2 {
                return false;
            }
            *buffer.add(0).m() = b'0' as i8;
            *buffer.add(1).m() = 0;
            return true;
        }
        // We add 1 for the terminating '\0' character.
        let needed_chars = self
            .bigit_length()
            .wrapping_sub(1)
            .wrapping_mul(hex_chars_per_bigit)
            .wrapping_add(size_in_hex_chars(*self.bigits.index(self.used_digits.wrapping_sub(1) as usize)))
            .wrapping_add(1);
        if needed_chars > buffer_size {
            return false;
        }
        let mut string_index = needed_chars.wrapping_sub(1);
        let v = string_index;
        string_index = v.wrapping_sub(1);
        *buffer.offset(v as isize).m() = 0;
        let mut i: i32 = 0;
        while i < self.exponent {
            for _ in 0..hex_chars_per_bigit {
                let v_2 = string_index;
                string_index = v_2.wrapping_sub(1);
                *buffer.offset(v_2 as isize).m() = b'0' as i8;
            }
            i += 1;
        }
        let mut i: i32 = 0;
        while i < self.used_digits.wrapping_sub(1) {
            let mut current_bigit = *self.bigits.index(i as usize);
            for _ in 0..hex_chars_per_bigit {
                let v_2 = string_index;
                string_index = v_2.wrapping_sub(1);
                *buffer.offset(v_2 as isize).m() = hex_char_of_value((current_bigit & 0xF) as i32);
                current_bigit >>= 4;
            }
            i += 1;
        }
        // And finally the last bigit.
        let mut most_significant_bigit = *self.bigits.index(self.used_digits.wrapping_sub(1) as usize);
        while most_significant_bigit != 0 {
            let v_2 = string_index;
            string_index = v_2.wrapping_sub(1);
            *buffer.offset(v_2 as isize).m() = hex_char_of_value((most_significant_bigit & 0xF) as i32);
            most_significant_bigit >>= 4;
        }
        true
    }

    pub unsafe fn bigit_at(&self, index: i32) -> u32 {
        if index >= self.bigit_length() {
            return 0;
        }
        if index < self.exponent {
            return 0;
        }
        *self.bigits.index(index.wrapping_sub(self.exponent) as usize)
    }

    pub unsafe fn compare(a: Ptr<Self>, b: Ptr<Self>) -> i32 {
        rt::dcheck!(a.is_clamped());
        rt::dcheck!(b.is_clamped());
        let bigit_length_a = a.bigit_length();
        let bigit_length_b = b.bigit_length();
        if bigit_length_a < bigit_length_b {
            return -1;
        }
        if bigit_length_a > bigit_length_b {
            return 1;
        }
        let mut i = bigit_length_a.wrapping_sub(1);
        while i >= a.exponent.min(b.exponent) {
            let bigit_a = a.bigit_at(i);
            let bigit_b = b.bigit_at(i);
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
    pub unsafe fn plus_compare(a: Ptr<Self>, b: Ptr<Self>, c: Ptr<Self>) -> i32 {
        rt::dcheck!(a.is_clamped());
        rt::dcheck!(b.is_clamped());
        rt::dcheck!(c.is_clamped());
        if a.bigit_length() < b.bigit_length() {
            return Self::plus_compare(b, a, c);
        }
        if a.bigit_length().wrapping_add(1) < c.bigit_length() {
            return -1;
        }
        if a.bigit_length() > c.bigit_length() {
            return 1;
        }
        // The exponent encodes 0-bigits. So if there are more 0-digits in 'a' than
        // 'b' has digits, then the bigit-length of 'a'+'b' must be equal to the one
        // of 'a'.
        if a.exponent >= b.bigit_length() && a.bigit_length() < c.bigit_length() {
            return -1;
        }
        let mut borrow: u32 = 0;
        // Starting at min_exponent all digits are == 0. So no need to compare them.
        let min_exponent = a.exponent.min(b.exponent).min(c.exponent);
        let mut i = c.bigit_length().wrapping_sub(1);
        while i >= min_exponent {
            let chunk_a = a.bigit_at(i);
            let chunk_b = b.bigit_at(i);
            let chunk_c = c.bigit_at(i);
            let sum = chunk_a.wrapping_add(chunk_b);
            if sum > chunk_c.wrapping_add(borrow) {
                return 1;
            } else {
                borrow = chunk_c.wrapping_add(borrow).wrapping_sub(sum);
                if borrow > 1 {
                    return -1;
                }
                borrow <<= Self::BIGIT_SIZE;
            }
            i = i.wrapping_sub(1);
        }
        if borrow == 0 {
            return 0;
        }
        -1
    }

    pub unsafe fn clamp(&self) {
        while self.used_digits > 0 && *self.bigits.index_mut(self.used_digits.wrapping_sub(1) as usize) == 0 {
            self.m().used_digits = self.used_digits.wrapping_sub(1);
        }
        if self.used_digits == 0 {
            // Zero.
            self.m().exponent = 0;
        }
    }

    pub unsafe fn is_clamped(&self) -> bool {
        self.used_digits == 0 || *self.bigits.index(self.used_digits.wrapping_sub(1) as usize) != 0
    }

    pub unsafe fn zero(&self) {
        let mut i: i32 = 0;
        while i < self.used_digits {
            *self.bigits.index_mut(i as usize).m() = 0;
            i += 1;
        }
        self.m().used_digits = 0;
        self.m().exponent = 0;
    }

    pub unsafe fn align(&self, other: Ptr<Self>) {
        if self.exponent > other.exponent {
            // If "X" represents a "hidden" digit (by the exponent) then we are in the
            // following case (a == this, b == other):
            // a:  aaaaaaXXXX   or a:   aaaaaXXX
            // b:     bbbbbbX      b: bbbbbbbbXX
            // We replace some of the hidden digits (X) of a with 0 digits.
            // a:  aaaaaa000X   or a:   aaaaa0XX
            let zero_digits = self.exponent.wrapping_sub(other.exponent);
            self.ensure_capacity(self.used_digits.wrapping_add(zero_digits));
            let mut i = self.used_digits.wrapping_sub(1);
            while i >= 0 {
                *self.bigits.index_mut(i.wrapping_add(zero_digits) as usize).m() = *self.bigits.index_mut(i as usize);
                i -= 1;
            }
            for i in 0..zero_digits {
                *self.bigits.index_mut(i as usize).m() = 0;
            }
            self.m().used_digits = self.used_digits.wrapping_add(zero_digits);
            self.m().exponent = self.exponent.wrapping_sub(zero_digits);
            rt::dcheck!(self.used_digits >= 0);
            rt::dcheck!(self.exponent >= 0);
        }
    }

    /// Requires this to have enough capacity (no tests done).
    /// Updates used_digits if necessary.
    /// by must be < BIGIT_SIZE.
    pub unsafe fn bigits_shift_left(&self, shift_amount: i32) {
        rt::dcheck!(shift_amount < Self::BIGIT_SIZE);
        rt::dcheck!(shift_amount >= 0);
        let mut carry: u32 = 0;
        let mut i: i32 = 0;
        while i < self.used_digits {
            let new_carry =
                (*self.bigits.index_mut(i as usize)).wrapping_shr(Self::BIGIT_SIZE.wrapping_sub(shift_amount) as u32);
            *self.bigits.index_mut(i as usize).m() =
                (*self.bigits.index_mut(i as usize)).wrapping_shl(shift_amount as u32).wrapping_add(carry)
                    & Self::BIGIT_MASK;
            carry = new_carry;
            i += 1;
        }
        if carry != 0 {
            *self.bigits.index_mut(self.used_digits as usize).m() = carry;
            self.m().used_digits = self.used_digits.wrapping_add(1);
        }
    }

    pub unsafe fn subtract_times(&self, other: Ptr<Self>, factor: i32) {
        rt::dcheck!(self.exponent <= other.exponent);
        if factor < 3 {
            for _ in 0..factor {
                self.subtract_bignum(other);
            }
            return;
        }
        let mut borrow: u32 = 0;
        let exponent_diff = other.exponent.wrapping_sub(self.exponent);
        let mut i: i32 = 0;
        while i < other.used_digits {
            let product = factor as usize * *other.bigits.index(i as usize) as usize;
            let remove = borrow as usize + product;
            let difference = (*self.bigits.index_mut(i.wrapping_add(exponent_diff) as usize))
                .wrapping_sub(remove as u32 & Self::BIGIT_MASK);
            *self.bigits.index_mut(i.wrapping_add(exponent_diff) as usize).m() = difference & Self::BIGIT_MASK;
            borrow = (difference >> (Self::CHUNK_SIZE - 1)).wrapping_add((remove >> Self::BIGIT_SIZE) as u32);
            i += 1;
        }
        let mut i = other.used_digits.wrapping_add(exponent_diff);
        while i < self.used_digits {
            if borrow == 0 {
                return;
            }
            let difference = (*self.bigits.index_mut(i as usize)).wrapping_sub(borrow);
            *self.bigits.index_mut(i as usize).m() = difference & Self::BIGIT_MASK;
            borrow = difference >> (Self::CHUNK_SIZE - 1);
            i += 1;
        }
        self.clamp();
        // DCHECK(Bignum::Equal(a, *this));
    }
}
