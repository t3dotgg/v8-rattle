// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/tostring.cc

use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::bigint::vector_arithmetic;
use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, HALF_DIGIT_BITS, HALF_DIGIT_MASK, Platform, Processor, RWDigits, Status,
    TO_STRING_FAST_THRESHOLD, check, compare, count_leading_zeros, divide_single,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::div_helpers::{
    ShiftedDigits, divide_barrett_scratch_space, invert_scratch_space, left_shift, right_shift,
};
use crate::src::bigint::util::{count_trailing_zeros, is_power_of_two};
use crate::src::bigint::vector_arithmetic::bit_length;
use rt::{Place as _, Ptr, Text as _};

/// Lookup table for the maximum number of bits required per character of a
/// base-N string representation of a number. To increase accuracy, the array
/// value is the actual value multiplied by 32. To generate this table:
/// for (var i = 0; i <= 36; i++) { print(Math.ceil(Math.log2(i) * 32) + ","); }
pub static MAX_BITS_PER_CHAR: rt::Const<[u8; 37]> = rt::Const::new([
    0, 0, 32, 51, 64, 75, 83, 90, 96, 102, 107, 111, 115, 119, 122, 126, 128, 131, 134, 136, 139, 141, 143, 145, 147,
    149, 151, 153, 154, 156, 158, 159, 160, 162, 163, 165, 166,
]);

pub const BITS_PER_CHAR_TABLE_SHIFT: i32 = 5;

pub const BITS_PER_CHAR_TABLE_MULTIPLIER: usize = (1u32 << BITS_PER_CHAR_TABLE_SHIFT) as usize;

pub static CONVERSION_CHARS: rt::Const<[i8; 37]> = rt::Const::new(rt::chars(b"0123456789abcdefghijklmnopqrstuvwxyz"));

/// Raises {base} to the power of {exponent}. Does not check for overflow.
pub unsafe fn digit_pow(mut base: usize, mut exponent: usize) -> usize {
    let mut result: usize = 1;
    while exponent > 0 {
        if (exponent & 1) != 0 {
            result = result.wrapping_mul(base);
        }
        exponent >>= 1;
        base = base.wrapping_mul(base);
    }
    result
}

/// A variant of ToStringFormatter::basecase_last, specialized for a radix
/// known at compile-time.
pub unsafe fn basecase_fixed_last(mut chunk: usize, mut out: Ptr<i8>) -> Ptr<i8> {
    while chunk != 0 {
        out = out.sub(1);
        *out.m() = (b'0' as usize).wrapping_add(chunk % 10) as i8;
        chunk = chunk / 10;
    }
    out
}

/// By making {radix} a compile-time constant and computing {chunk_divisor}
/// as another compile-time constant from it, we allow the compiler to emit
/// an optimized instruction sequence based on multiplications with "magic"
/// numbers (modular multiplicative inverses) instead of actual divisions.
/// The price we pay is having to work on half digits; the technique doesn't
/// work with twodigit_t-by-digit_t divisions.
/// Includes an equivalent of ToStringFormatter::basecase_middle, accordingly
/// specialized for a radix known at compile time.
pub unsafe fn divide_by_magic(rest: RWDigits, input: Digits, mut output: Ptr<i8>) -> Ptr<i8> {
    let chunk_chars: i32 = 9;
    let chunk_divisor: usize = 1000000000;
    let mut remainder: usize = 0;
    let mut i = input.len();
    while {
        let v = i;
        i = v.wrapping_sub(1);
        v
    } > 0
    {
        let d = input.index(i);
        let upper = (remainder << HALF_DIGIT_BITS) | (d >> HALF_DIGIT_BITS);
        let u_result = upper / chunk_divisor;
        remainder = upper % chunk_divisor;
        let lower = (remainder << HALF_DIGIT_BITS) | (d & HALF_DIGIT_MASK);
        let l_result = lower / chunk_divisor;
        remainder = lower % chunk_divisor;
        Ptr::to(&mut rest.index(i)).assign((u_result << HALF_DIGIT_BITS) | l_result);
    }
    // {remainder} is now the current chunk to be written out.
    for _ in 0..chunk_chars {
        output = output.sub(1);
        *output.m() = (b'0' as usize).wrapping_add(remainder % 10) as i8;
        remainder = remainder / 10;
    }
    output
}

// The classic algorithm must check for interrupt requests if no faster
// algorithm is available.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringFormatter {
    pub digits: Digits,
    pub radix: i32,
    pub chunk_chars: u32,
    pub sign: bool,
    pub out_start: Ptr<i8>,
    pub out_end: Ptr<i8>,
    pub out: Ptr<i8>,
    pub chunk_divisor: usize,
    pub processor: Ptr<ProcessorImpl>,
    pub platform: Ptr<Platform>,
}

impl ToStringFormatter {
    #[inline]
    pub unsafe fn construct(
        &self,
        x: Digits,
        radix: i32,
        sign: bool,
        out: Ptr<i8>,
        chars_available: u32,
        processor: Ptr<ProcessorImpl>,
    ) {
        self.m().digits = x;
        self.m().radix = radix;
        self.m().chunk_chars = 0;
        self.m().sign = sign;
        self.m().out_start = out;
        self.m().out_end = out.offset(chars_available as isize);
        self.m().out = self.out_end;
        self.m().chunk_divisor = 0;
        self.m().processor = processor;
        self.m().platform = processor.platform();
        self.digits.normalize();
    }

    #[inline]
    pub unsafe fn classic(&self) {
        if self.digits.len() == 0 {
            self.m().out = self.out.sub(1);
            *self.out.m() = b'0' as i8;
            return;
        }
        if self.digits.len() == 1 {
            self.m().out = self.basecase_last(self.digits.index(0), self.out);
            return;
        }
        // {rest} holds the part of the BigInt that we haven't looked at yet.
        // Not to be confused with "remainder"!
        rt::scoped!(ScratchDigits, rest = ScratchDigits::new(self.digits.len(), self.platform));
        // In the first round, divide the input, allocating a new BigInt for
        // the result == rest; from then on divide the rest in-place.
        let mut dividend = self.digits;
        loop {
            if self.radix == 10 {
                // Faster but costs binary size, so we optimize the most common case.
                self.m().out = divide_by_magic(rest.base, dividend, self.out);
            } else {
                let mut chunk: usize = 0;
                divide_single(rest.base, chunk.p(), dividend, self.chunk_divisor);
                self.m().out = self.basecase_middle(chunk, self.out);
                // Assume that a division is about ten times as expensive as a
                // multiplication.
            }
            rest.normalize();
            dividend = rest.base.base;
            if rest.len() <= 1 {
                break;
            }
        }
        self.m().out = self.basecase_last(Ptr::to(&mut rest.index(0)).to_usize(), self.out);
    }

    /// When processing the last (most significant) digit, don't write leading
    /// zeros.
    #[inline]
    pub unsafe fn basecase_last(&self, mut digit: usize, mut out: Ptr<i8>) -> Ptr<i8> {
        if self.radix == 10 {
            return basecase_fixed_last(digit, out);
        }
        loop {
            out = out.sub(1);
            *out.m() = *CONVERSION_CHARS.p().cast::<i8>().add(rt::rem(digit, self.radix as usize));
            digit = rt::div(digit, self.radix as usize);
            if digit <= 0 {
                break;
            }
        }
        out
    }

    /// When processing a middle (non-most significant) digit, always write the
    /// same number of characters (as many '0' as necessary).
    #[inline]
    pub unsafe fn basecase_middle(&self, mut digit: usize, mut out: Ptr<i8>) -> Ptr<i8> {
        let mut i: u32 = 0;
        while i < self.chunk_chars {
            out = out.sub(1);
            *out.m() = *CONVERSION_CHARS.p().cast::<i8>().add(rt::rem(digit, self.radix as usize));
            digit = rt::div(digit, self.radix as usize);
            i += 1;
        }
        out
    }

    /// Prepares data for {Classic}. Not needed for {base_power_of_two}.
    pub unsafe fn start(&self) {
        let max_bits_per_char = *MAX_BITS_PER_CHAR.p().cast::<u8>().offset(self.radix as isize) as u32;
        self.m().chunk_chars =
            rt::div(DIGIT_BITS as usize * BITS_PER_CHAR_TABLE_MULTIPLIER, max_bits_per_char as usize) as u32;
        self.m().chunk_divisor = digit_pow(self.radix as usize, self.chunk_chars as usize);
        // By construction of chunk_chars, there can't have been overflow.
    }

    pub unsafe fn finish(&self) -> u32 {
        while self.out < self.out_end && *self.out as u8 == b'0' {
            self.m().out = self.out.add(1);
        }
        if self.sign {
            self.m().out = self.out.sub(1);
            *self.out.m() = b'-' as i8;
        }
        let mut excess: u32 = 0;
        if self.out > self.out_start {
            let actual_length = rt::ptr_diff(self.out_end, self.out) as usize;
            excess = rt::ptr_diff(self.out, self.out_start) as u32;
            rt::memmove(self.out_start.cast::<rt::c_void>(), self.out.cast::<rt::c_void>(), actual_length);
        }
        excess
    }

    pub unsafe fn base_power_of_two(&self) {
        let bits_per_char = count_trailing_zeros(self.radix as u32);
        let char_mask = self.radix.wrapping_sub(1);
        let mut digit: usize = 0;
        // Keeps track of how many unprocessed bits there are in {digit}.
        let mut available_bits: i32 = 0;
        let mut i: u32 = 0;
        while i < self.digits.len().wrapping_sub(1) {
            let new_digit = self.digits.index(i);
            // Take any leftover bits from the last iteration into account.
            let current = ((digit | new_digit.wrapping_shl(available_bits as u32)) & char_mask as usize) as i32;
            *({
                self.m().out = self.out.sub(1);
                self.out
            })
            .m() = *CONVERSION_CHARS.p().cast::<i8>().offset(current as isize);
            let consumed_bits = bits_per_char.wrapping_sub(available_bits);
            digit = new_digit.wrapping_shr(consumed_bits as u32);
            available_bits = DIGIT_BITS.wrapping_sub(consumed_bits);
            while available_bits >= bits_per_char {
                *({
                    self.m().out = self.out.sub(1);
                    self.out
                })
                .m() = *CONVERSION_CHARS.p().cast::<i8>().add(digit & char_mask as usize);
                digit = digit.wrapping_shr(bits_per_char as u32);
                available_bits = available_bits.wrapping_sub(bits_per_char);
            }
            i += 1;
        }
        // Take any leftover bits from the last iteration into account.
        let msd = self.digits.msd();
        let current = ((digit | msd.wrapping_shl(available_bits as u32)) & char_mask as usize) as i32;
        *({
            self.m().out = self.out.sub(1);
            self.out
        })
        .m() = *CONVERSION_CHARS.p().cast::<i8>().offset(current as isize);
        digit = msd.wrapping_shr(bits_per_char.wrapping_sub(available_bits) as u32);
        while digit != 0 {
            *({
                self.m().out = self.out.sub(1);
                self.out
            })
            .m() = *CONVERSION_CHARS.p().cast::<i8>().add(digit & char_mask as usize);
            digit = digit.wrapping_shr(bits_per_char as u32);
        }
    }
}

// "Fast" divide-and-conquer conversion to string. The basic idea is to
// recursively cut the BigInt in half (using a division with remainder,
// the divisor being ~half as large (in bits) as the current dividend).
//
// As preparation, we build up a linked list of metadata for each recursion
// level. We do this bottom-up, i.e. start with the level that will produce
// two halves that are register-sized and bail out to the base case.
// Each higher level (executed earlier, prepared later) uses a divisor that is
// the square of the previously-created "next" level's divisor. Preparation
// terminates when the current divisor is at least half as large as the bigint.
// We also precompute each level's divisor's inverse, so we can use
// Barrett division later.
//
// Example: say we want to format 1234567890123, and we can fit two decimal
// digits into a register for the base case.
//
//              1234567890123
//                    ↓
//               %100000000 (a)              // RecursionLevel 2,
//             /            \                // is_toplevel == true.
//         12345            67890123
//           ↓                  ↓
//    (e) %10000             %10000 (b)      // RecursionLevel 1
//        /    \            /      \
//       1     2345      6789      0123
//       ↓   (f) ↓         ↓ (d)     ↓
// (g) %100    %100      %100      %100 (c)  // RecursionLevel 0
//     / \     /   \     /   \     /   \
//    00 01   23   45   67   89   01   23
//        ↓    ↓    ↓    ↓    ↓    ↓    ↓    // Base case.
//       "1" "23" "45" "67" "89" "01" "23"
//
// We start building RecursionLevels in order 0 -> 1 -> 2, performing the
// squarings 100² = 10000 and 10000² = 100000000 each only once. Execution
// then happens in order (a) through (g); lower-level divisors are used
// repeatedly. We build the string from right to left.
// Note that we can skip the division at (g) and fall through directly.
// Also, note that there are two chunks with value 1: one of them must produce
// a leading "0" in its string representation, the other must not.
//
// In this example, {base_divisor} is 100 and {base_char_count} is 2.

// TODO(jkummerow): Investigate whether it is beneficial to build one or two
// fewer RecursionLevels, and use the topmost level for more than one division.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursionLevel {
    pub leading_zero_shift: i32,
    /// The number of characters generated by *each half* of this level.
    pub char_count: u32,
    pub is_toplevel: bool,
    pub next: Ptr<RecursionLevel>,
    pub divisor: ScratchDigits,
    pub inverse_storage: unique_ptr<Storage, default_delete<Storage>>,
    pub inverse: Digits,
}

impl RecursionLevel {
    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.next.is_null() {
            self.next.destroy();
            rt::operator_delete(self.next.cast::<rt::c_void>());
        }
        self.inverse_storage.destroy::<(), (), (), ()>();
        self.divisor.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_base_divisor(
        &self,
        base_divisor: usize,
        base_char_count: u32,
        platform: Ptr<Platform>,
    ) {
        self.m().leading_zero_shift = 0;
        self.m().char_count = base_char_count;
        self.m().is_toplevel = true;
        self.m().next = Ptr::null();
        self.m().divisor = ScratchDigits::new(1, platform);
        self.m().inverse_storage = unique_ptr::<Storage, default_delete<Storage>>::new();
        self.m().inverse = Digits::new();
        Ptr::to(&mut self.divisor.index(0)).assign(base_divisor);
    }

    #[inline]
    pub unsafe fn construct(&self, next: Ptr<Self>, platform: Ptr<Platform>) {
        self.m().leading_zero_shift = 0;
        self.m().char_count = next.char_count.wrapping_mul(2);
        self.m().is_toplevel = true;
        self.m().next = next;
        self.m().divisor = ScratchDigits::new(next.divisor.len().wrapping_mul(2), platform);
        self.m().inverse_storage = unique_ptr::<Storage, default_delete<Storage>>::new();
        self.m().inverse = Digits::new();
        next.m().is_toplevel = false;
        check!(
            self.char_count < u32::MAX / 2,
            c"../../src/bigint/tostring.cc",
            344,
            c"Assertion failed: char_count_ < std::numeric_limits<uint32_t>::max() / 2\n"
        );
    }

    #[inline]
    pub unsafe fn left_shift_divisor(&self) {
        self.m().leading_zero_shift = count_leading_zeros(self.divisor.msd());
        left_shift(self.divisor.base, self.divisor.base.base, self.leading_zero_shift);
    }

    pub unsafe fn create_levels(
        base_divisor: usize,
        base_char_count: u32,
        target_bit_length: u32,
        processor: Ptr<ProcessorImpl>,
    ) -> Ptr<Self> {
        let platform = processor.platform();
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct_with_base_divisor(base_divisor, base_char_count, platform);
        let mut level_ = p;
        // We can stop creating levels when the next level's divisor, which is the
        // square of the current level's divisor, would be strictly bigger (in terms
        // of its numeric value) than the input we're formatting. Since computing that
        // next divisor is expensive, we want to predict the necessity based on bit
        // lengths. Bit lengths are an imperfect predictor of numeric value, so we
        // have to be careful:
        // - since we can't estimate which one of two numbers of equal bit length
        //   is bigger, we have to aim for a strictly bigger bit length.
        // - when squaring, the bit length sometimes doubles (e.g. 0b11² == 0b1001),
        //   but usually we "lose" a bit (e.g. 0b10² == 0b100).
        while bit_length(level_.divisor.base.base).wrapping_mul(2).wrapping_sub(1) <= target_bit_length {
            let prev = level_;
            let p_2 = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p_2.construct(prev, platform);
            level_ = p_2;
            processor.multiply(level_.divisor.base, prev.divisor.base.base, prev.divisor.base.base);
            if processor.should_terminate() {
                if !level_.is_null() {
                    level_.destroy();
                    rt::operator_delete(level_.cast::<rt::c_void>());
                }
                return Ptr::null();
            }
            level_.divisor.normalize();
            // Left-shifting the divisor must only happen after it's been used to
            // compute the next divisor.
            prev.left_shift_divisor();
            prev.compute_inverse(processor, 0);
        }
        level_.left_shift_divisor();
        // Not calling info->compute_inverse here so that it can take the input's
        // length into account to save some effort on inverse generation.
        level_
    }

    /// The top level might get by with a smaller inverse than we could maximally
    /// compute, so the caller should provide the dividend length.
    pub unsafe fn compute_inverse(&self, processor: Ptr<ProcessorImpl>, dividend_length: u32) {
        let mut inverse_len = self.divisor.len();
        if dividend_length != 0 {
            inverse_len = dividend_length.wrapping_sub(self.divisor.len());
        }
        let scratch_len = invert_scratch_space(inverse_len);
        let platform = processor.platform();
        rt::scoped!(ScratchDigits, scratch = ScratchDigits::new(scratch_len, platform));
        let inv_storage = rt::new_at(
            rt::operator_new(size_of::<Storage>()).cast::<Storage>(),
            Storage::new(inverse_len.wrapping_add(1), platform),
        );
        self.inverse_storage.reset::<(), (), (), ()>(inv_storage);
        let inverse_initializer = RWDigits::new(inv_storage.get(), inverse_len.wrapping_add(1));
        let input = Digits::with_src(self.divisor.base.base, self.divisor.len().wrapping_sub(inverse_len), inverse_len);
        processor.invert(inverse_initializer, input, scratch.base);
        inverse_initializer.trim_one();
        self.m().inverse = inverse_initializer.base;
    }

    pub unsafe fn get_inverse(&self, dividend_length: u32) -> Digits {
        let inverse_len = dividend_length.wrapping_sub(self.divisor.len());
        self.inverse.add(self.inverse.len().wrapping_sub(inverse_len))
    }
}

impl ToStringFormatter {
    pub unsafe fn fast(&self) {
        rt::scoped!(unique_ptr<RecursionLevel, default_delete<RecursionLevel>>, recursion_levels = unique_ptr::<RecursionLevel, default_delete<RecursionLevel>>::with_ptr(RecursionLevel::create_levels(self.chunk_divisor, self.chunk_chars, bit_length(self.digits), self.processor)));
        if self.processor.should_terminate() {
            return;
        }
        self.m().out = self.process_level(recursion_levels.get(), self.digits, self.out, true);
    }

    /// Writes '0' characters right-to-left, starting at {out}-1, until the distance
    /// from {right_boundary} to {out} equals the number of characters that {level}
    /// is supposed to produce.
    pub unsafe fn fill_with_zeros(
        &self,
        level_: Ptr<RecursionLevel>,
        right_boundary: Ptr<i8>,
        mut out: Ptr<i8>,
        is_last_on_level: bool,
    ) -> Ptr<i8> {
        // Fill up with zeros up to the character count expected to be generated
        // on this level; unless this is the left edge of the result.
        if is_last_on_level {
            return out;
        }
        let chunk_chars: u32 = if level_.is_null() { self.chunk_chars } else { level_.char_count.wrapping_mul(2) };
        let end = right_boundary.offset((chunk_chars as isize).wrapping_neg());
        while out > end {
            out = out.sub(1);
            *out.m() = b'0' as i8;
        }
        out
    }

    pub unsafe fn process_level(
        &self,
        level_: Ptr<RecursionLevel>,
        mut chunk: Digits,
        mut out: Ptr<i8>,
        is_last_on_level: bool,
    ) -> Ptr<i8> {
        // Step 0: if only one digit is left, bail out to the base case.
        let normalized = chunk;
        normalized.normalize();
        if normalized.len() <= 1 {
            let right_boundary = out;
            if normalized.len() == 1 {
                out = self.basecase_last(normalized.index(0), out);
            }
            return self.fill_with_zeros(level_, right_boundary, out, is_last_on_level);
        }
        // Step 1: If the chunk is guaranteed to remain smaller than the divisor
        // even after left-shifting, fall through to the next level immediately.
        if normalized.len() < level_.divisor.len() {
            let right_boundary = out;
            out = self.process_level(level_.next, chunk, out, is_last_on_level);
            return self.fill_with_zeros(level_, right_boundary, out, is_last_on_level);
        }
        // Step 2: Prepare the chunk.
        let allow_inplace_modification = chunk.digits() != self.digits.digits();
        let original_chunk = chunk;
        rt::scoped!(
            ShiftedDigits,
            chunk_shifted =
                ShiftedDigits::new(chunk.p(), self.platform, level_.leading_zero_shift, allow_inplace_modification)
        );
        chunk = *chunk_shifted.p().cast::<Digits>();
        chunk.normalize();
        // Check (now precisely) if the chunk is smaller than the divisor.
        let comparison = compare(chunk, level_.divisor.base.base);
        if comparison <= 0 {
            let right_boundary = out;
            if comparison < 0 {
                // If the chunk is strictly smaller than the divisor, we can process
                // it directly on the next level as the right half, and know that the
                // left half is all '0'.
                // In case we shifted {chunk} in-place, we must undo that
                // before the call...
                chunk_shifted.reset();
                // ...and otherwise undo the {chunk = chunk_shifted} assignment above.
                chunk = original_chunk;
                out = self.process_level(level_.next, chunk, out, is_last_on_level);
            } else {
                // If the chunk is equal to the divisor, we know that the right half
                // is all '0', and the left half is '...0001'.
                // Handling this case specially is an optimization; we could also
                // fall through to the generic "chunk > divisor" path below.
                out = self.fill_with_zeros(level_.next, right_boundary, out, false);
                out = out.sub(1);
                *out.m() = b'1' as i8;
            }
            // In both cases, make sure the left half is fully written.
            return self.fill_with_zeros(level_, right_boundary, out, is_last_on_level);
        }
        // Step 3: Allocate space for the results.
        // Allocate one extra digit so the next level can left-shift in-place.
        // TODO(jkummerow): Consider caching the allocation on {level}.
        rt::scoped!(ScratchDigits, right = ScratchDigits::new(level_.divisor.len().wrapping_add(1), self.platform));
        // Allocate one extra digit because divide_barrett requires it.
        rt::scoped!(
            ScratchDigits,
            left = ScratchDigits::new(chunk.len().wrapping_sub(level_.divisor.len()).wrapping_add(1), self.platform)
        );
        // Step 4: Divide to split {chunk} into {left} and {right}.
        let inverse_len = chunk.len().wrapping_sub(level_.divisor.len());
        if inverse_len == 0 {
            ProcessorImpl::divide_schoolbook(
                self.processor.raw(),
                left.base.p().raw(),
                right.base.p().raw(),
                chunk.p().raw(),
                level_.divisor.base.base.p().raw(),
            );
        } else if level_.divisor.len() == 1 {
            divide_single(left.base, right.digits(), chunk, Ptr::to(&mut level_.divisor.index(0)).to_usize());
            let mut i: u32 = 1;
            while i < right.len() {
                Ptr::to(&mut right.index(i)).assign(0);
                i += 1;
            }
        } else {
            rt::scoped!(
                ScratchDigits,
                scratch = ScratchDigits::new(divide_barrett_scratch_space(chunk.len()), self.platform)
            );
            // The top level only computes its inverse when {chunk.len()} is
            // available. Other levels have precomputed theirs.
            if level_.is_toplevel {
                level_.compute_inverse(self.processor, chunk.len());
                if self.processor.should_terminate() {
                    return out;
                }
            }
            let inverse = level_.get_inverse(chunk.len());
            self.processor.divide_barrett_with_digits(
                left.base,
                right.base,
                chunk,
                level_.divisor.base.base,
                inverse,
                scratch.base,
            );
            if self.processor.should_terminate() {
                return out;
            }
        }
        right_shift(right.base, right.base.base, level_.leading_zero_shift);
        // Step 5: Recurse.
        self.process_level(level_.next, right.base.base, out, false);
        if self.processor.should_terminate() {
            return out;
        }
        // The recursive calls are required and hence designed to write exactly as
        // many characters as their level is responsible for.
        // We intentionally don't use {end_of_right_part} here to be prepared for
        // potential future multi-threaded execution.
        self.process_level(
            level_.next,
            left.base.base,
            out.offset((level_.char_count as isize).wrapping_neg()),
            is_last_on_level,
        )
    }
}

impl ProcessorImpl {
    /// {out_length} initially contains the allocated capacity of {out}, and
    /// upon return will be set to the actual length of the result string.
    pub unsafe fn to_string(&self, out: Ptr<i8>, out_length: Ptr<u32>, x: Ptr<Digits>, radix: i32, sign: bool) {
        let use_fast_algorithm = x.len() >= TO_STRING_FAST_THRESHOLD;
        self.to_string_impl(out, out_length, x, radix, sign, use_fast_algorithm);
    }

    /// Factored out so that tests can call it.
    pub unsafe fn to_string_impl(
        &self,
        out: Ptr<i8>,
        out_length: Ptr<u32>,
        x: Ptr<Digits>,
        radix: i32,
        sign: bool,
        fast: bool,
    ) {
        rt::local!(formatter = ToStringFormatter::construct(*x, radix, sign, out, *out_length, self.p()));
        if is_power_of_two(radix) {
            formatter.base_power_of_two();
        } else if fast {
            formatter.start();
            formatter.fast();
            if self.should_terminate() {
                return;
            }
        } else {
            formatter.start();
            formatter.classic();
        }
        let excess = formatter.finish();
        *out_length.m() = (*out_length).wrapping_sub(excess);
        rt::memset(out.offset(*out_length as isize).cast::<rt::c_void>(), 0i32, excess as usize);
    }
}

impl Processor {
    /// {out_length} initially contains the allocated capacity of {out}, and
    /// upon return will be set to the actual length of the result string.
    pub unsafe fn to_string(
        &self,
        out: Ptr<i8>,
        out_length: Ptr<u32>,
        x: Ptr<Digits>,
        radix: i32,
        sign: bool,
    ) -> Status {
        let impl_ = self.p().cast::<ProcessorImpl>();
        impl_.to_string(out, out_length, x, radix, sign);
        impl_.get_and_clear_status()
    }
}

pub unsafe fn to_string_result_length(x: Digits, radix: i32, sign: bool) -> u32 {
    let bit_length = vector_arithmetic::bit_length(x);
    let mut result: u32 = if is_power_of_two(radix) {
        let bits_per_char = count_trailing_zeros(radix as u32) as u32;
        rt::div(bit_length.wrapping_sub(1), bits_per_char).wrapping_add(1).wrapping_add(sign as u32)
    } else {
        // Maximum number of bits we can represent with one character.
        let max_bits_per_char = *MAX_BITS_PER_CHAR.p().cast::<u8>().offset(radix as isize);
        // For estimating the result length, we have to be pessimistic and work with
        // the minimum number of bits one character can represent.
        let min_bits_per_char = max_bits_per_char.wrapping_sub(1);
        // Perform the following computation with uint64_t to avoid overflows.
        let mut chars_required = bit_length as usize;
        chars_required = chars_required.wrapping_mul(BITS_PER_CHAR_TABLE_MULTIPLIER);
        chars_required = rt::div(chars_required.wrapping_sub(1), min_bits_per_char as usize).wrapping_add(1);
        chars_required as u32
    };
    result = result.wrapping_add(sign as u32);
    result
}
