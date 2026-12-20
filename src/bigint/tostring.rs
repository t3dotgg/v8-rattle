// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/tostring.cc

use crate::imports::{abort, cerr};
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_str};
use crate::src::bigint::vector_arithmetic;
use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, HALF_DIGIT_BITS, HALF_DIGIT_MASK, Platform, Processor, RWDigits, Status,
    TO_STRING_FAST_THRESHOLD, WritableDigitReference, compare, count_leading_zeros, divide_single,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::div_helpers::{
    ShiftedDigits, divide_barrett_scratch_space, invert_scratch_space, left_shift, right_shift,
};
use crate::src::bigint::util::{count_trailing_zeros, is_power_of_two};
use crate::src::bigint::vector_arithmetic::bit_length;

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
pub unsafe fn basecase_fixed_last(mut chunk: usize, mut out: *mut i8) -> *mut i8 {
    while chunk != 0 {
        out = out.sub(1);
        *out = (b'0' as usize + chunk % 10) as i8;
        chunk /= 10;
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
pub unsafe fn divide_by_magic(mut rest: RWDigits, mut input: Digits, mut output: *mut i8) -> *mut i8 {
    let chunk_chars: i32 = 9;
    let chunk_divisor: usize = 1000000000;
    let mut remainder: usize = 0;
    let mut i = Digits::len(&raw mut input);
    while {
        let v = i;
        i = v.wrapping_sub(1);
        v
    } > 0
    {
        let d = Digits::index(&raw mut input, i);
        let upper = (remainder << HALF_DIGIT_BITS) | (d >> HALF_DIGIT_BITS);
        let u_result = upper / chunk_divisor;
        remainder = upper % chunk_divisor;
        let lower = (remainder << HALF_DIGIT_BITS) | (d & HALF_DIGIT_MASK);
        let l_result = lower / chunk_divisor;
        remainder = lower % chunk_divisor;
        WritableDigitReference::assign(
            &mut RWDigits::index(&raw mut rest, i),
            (u_result << HALF_DIGIT_BITS) | l_result,
        );
    }
    // {remainder} is now the current chunk to be written out.
    for _ in 0..chunk_chars {
        output = output.sub(1);
        *output = (b'0' as usize + remainder % 10) as i8;
        remainder /= 10;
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
    pub out_start: *mut i8,
    pub out_end: *mut i8,
    pub out: *mut i8,
    pub chunk_divisor: usize,
    pub processor: *mut ProcessorImpl,
    pub platform: *mut Platform,
}

impl ToStringFormatter {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        x: Digits,
        radix: i32,
        sign: bool,
        out: *mut i8,
        chars_available: u32,
        processor: *mut ProcessorImpl,
    ) {
        (*this).digits = x;
        (*this).radix = radix;
        (*this).chunk_chars = 0;
        (*this).sign = sign;
        (*this).out_start = out;
        (*this).out_end = out.offset(chars_available as isize);
        (*this).out = (*this).out_end;
        (*this).chunk_divisor = 0;
        (*this).processor = processor;
        (*this).platform = Processor::platform(processor as *mut Processor);
        Digits::normalize(&raw mut (*this).digits);
    }

    #[inline]
    pub unsafe fn classic(this: *mut Self) {
        if Digits::len(&raw mut (*this).digits) == 0 {
            (*this).out = (*this).out.sub(1);
            *(*this).out = b'0' as i8;
            return;
        }
        if Digits::len(&raw mut (*this).digits) == 1 {
            (*this).out = Self::basecase_last(this, Digits::index(&raw mut (*this).digits, 0), (*this).out);
            return;
        }
        // {rest} holds the part of the BigInt that we haven't looked at yet.
        // Not to be confused with "remainder"!
        rt::scoped!(ScratchDigits, rest = ScratchDigits::new(Digits::len(&raw mut (*this).digits), (*this).platform));
        // In the first round, divide the input, allocating a new BigInt for
        // the result == rest; from then on divide the rest in-place.
        let mut dividend = (*this).digits;
        loop {
            if (*this).radix == 10 {
                // Faster but costs binary size, so we optimize the most common case.
                (*this).out = divide_by_magic(rest.base, dividend, (*this).out);
            } else {
                let mut chunk: usize = 0;
                divide_single(rest.base, &raw mut chunk, dividend, (*this).chunk_divisor);
                (*this).out = Self::basecase_middle(this, chunk, (*this).out);
                // Assume that a division is about ten times as expensive as a
                // multiplication.
            }
            Digits::normalize(&raw mut rest.base.base);
            dividend = rest.base.base;
            if Digits::len(&raw mut rest.base.base) <= 1 {
                break;
            }
        }
        (*this).out = Self::basecase_last(
            this,
            WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut rest.base, 0)),
            (*this).out,
        );
    }

    /// When processing the last (most significant) digit, don't write leading
    /// zeros.
    #[inline]
    pub unsafe fn basecase_last(this: *mut Self, mut digit: usize, mut out: *mut i8) -> *mut i8 {
        if (*this).radix == 10 {
            return basecase_fixed_last(digit, out);
        }
        loop {
            out = out.sub(1);
            *out = *(CONVERSION_CHARS.p() as *const i8).add(rt::rem(digit, (*this).radix as usize));
            digit = rt::div(digit, (*this).radix as usize);
            if digit <= 0 {
                break;
            }
        }
        out
    }

    /// When processing a middle (non-most significant) digit, always write the
    /// same number of characters (as many '0' as necessary).
    #[inline]
    pub unsafe fn basecase_middle(this: *mut Self, mut digit: usize, mut out: *mut i8) -> *mut i8 {
        let mut i: u32 = 0;
        while i < (*this).chunk_chars {
            out = out.sub(1);
            *out = *(CONVERSION_CHARS.p() as *const i8).add(rt::rem(digit, (*this).radix as usize));
            digit = rt::div(digit, (*this).radix as usize);
            i += 1;
        }
        out
    }

    /// Prepares data for {Classic}. Not needed for {base_power_of_two}.
    pub unsafe fn start(this: *mut Self) {
        let max_bits_per_char = *(MAX_BITS_PER_CHAR.p() as *const u8).offset((*this).radix as isize) as u32;
        (*this).chunk_chars =
            rt::div(DIGIT_BITS as usize * BITS_PER_CHAR_TABLE_MULTIPLIER, max_bits_per_char as usize) as u32;
        (*this).chunk_divisor = digit_pow((*this).radix as usize, (*this).chunk_chars as usize);
        // By construction of chunk_chars, there can't have been overflow.
    }

    pub unsafe fn finish(this: *mut Self) -> u32 {
        while (*this).out < (*this).out_end && *(*this).out as u8 == b'0' {
            (*this).out = (*this).out.add(1);
        }
        if (*this).sign {
            (*this).out = (*this).out.sub(1);
            *(*this).out = b'-' as i8;
        }
        let mut excess: u32 = 0;
        if (*this).out > (*this).out_start {
            let actual_length = rt::ptr_diff((*this).out_end, (*this).out) as usize;
            excess = rt::ptr_diff((*this).out, (*this).out_start) as u32;
            rt::memmove((*this).out_start as *mut rt::c_void, (*this).out as *const rt::c_void, actual_length);
        }
        excess
    }

    pub unsafe fn base_power_of_two(this: *mut Self) {
        let bits_per_char = count_trailing_zeros((*this).radix as u32);
        let char_mask = (*this).radix.wrapping_sub(1);
        let mut digit: usize = 0;
        // Keeps track of how many unprocessed bits there are in {digit}.
        let mut available_bits: i32 = 0;
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut (*this).digits).wrapping_sub(1) {
            let new_digit = Digits::index(&raw mut (*this).digits, i);
            // Take any leftover bits from the last iteration into account.
            let current = ((digit | new_digit.wrapping_shl(available_bits as u32)) & char_mask as usize) as i32;
            *{
                (*this).out = (*this).out.sub(1);
                (*this).out
            } = *(CONVERSION_CHARS.p() as *const i8).offset(current as isize);
            let consumed_bits = bits_per_char.wrapping_sub(available_bits);
            digit = new_digit.wrapping_shr(consumed_bits as u32);
            available_bits = DIGIT_BITS.wrapping_sub(consumed_bits);
            while available_bits >= bits_per_char {
                *{
                    (*this).out = (*this).out.sub(1);
                    (*this).out
                } = *(CONVERSION_CHARS.p() as *const i8).add(digit & char_mask as usize);
                digit = digit.wrapping_shr(bits_per_char as u32);
                available_bits = available_bits.wrapping_sub(bits_per_char);
            }
            i += 1;
        }
        // Take any leftover bits from the last iteration into account.
        let msd = Digits::msd(&raw mut (*this).digits);
        let current = ((digit | msd.wrapping_shl(available_bits as u32)) & char_mask as usize) as i32;
        *{
            (*this).out = (*this).out.sub(1);
            (*this).out
        } = *(CONVERSION_CHARS.p() as *const i8).offset(current as isize);
        digit = msd.wrapping_shr(bits_per_char.wrapping_sub(available_bits) as u32);
        while digit != 0 {
            *{
                (*this).out = (*this).out.sub(1);
                (*this).out
            } = *(CONVERSION_CHARS.p() as *const i8).add(digit & char_mask as usize);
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
    pub next: *mut RecursionLevel,
    pub divisor: ScratchDigits,
    pub inverse_storage: unique_ptr<Storage, default_delete<Storage>>,
    pub inverse: Digits,
}

impl RecursionLevel {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).next.is_null() {
            Self::destroy((*this).next);
            rt::operator_delete((*this).next as *mut rt::c_void);
        }
        unique_ptr::<Storage, default_delete<Storage>>::destroy_2::<()>(&raw mut (*this).inverse_storage);
        ScratchDigits::destroy(&raw mut (*this).divisor);
    }

    #[inline]
    pub unsafe fn construct_with_base_divisor(
        this: *mut Self,
        base_divisor: usize,
        base_char_count: u32,
        platform: *mut Platform,
    ) {
        (*this).leading_zero_shift = 0;
        (*this).char_count = base_char_count;
        (*this).is_toplevel = true;
        (*this).next = std::ptr::null_mut::<Self>();
        (*this).divisor = ScratchDigits::new(1, platform);
        (*this).inverse_storage = unique_ptr::<Storage, default_delete<Storage>>::new();
        (*this).inverse = Digits::new();
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut (*this).divisor.base, 0), base_divisor);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, next: *mut Self, platform: *mut Platform) {
        (*this).leading_zero_shift = 0;
        (*this).char_count = (*next).char_count.wrapping_mul(2);
        (*this).is_toplevel = true;
        (*this).next = next;
        (*this).divisor = ScratchDigits::new(Digits::len(&raw mut (*next).divisor.base.base).wrapping_mul(2), platform);
        (*this).inverse_storage = unique_ptr::<Storage, default_delete<Storage>>::new();
        (*this).inverse = Digits::new();
        (*next).is_toplevel = false;
        if !((*this).char_count < u32::MAX / 2) {
            print_str(
                ostream::shl_i32(
                    print_str(print_str(cerr.p(), c"../../src/bigint/tostring.cc".as_ptr()), c":".as_ptr()),
                    344,
                ),
                c": ".as_ptr(),
            );
            print_str(cerr.p(), c"Assertion failed: char_count_ < std::numeric_limits<uint32_t>::max() / 2\n".as_ptr());
            abort();
        }
    }

    #[inline]
    pub unsafe fn left_shift_divisor(this: *mut Self) {
        (*this).leading_zero_shift = count_leading_zeros(Digits::msd(&raw mut (*this).divisor.base.base));
        left_shift((*this).divisor.base, (*this).divisor.base.base, (*this).leading_zero_shift);
    }
}

rt::forward!(RecursionLevel as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl RecursionLevel {
    pub unsafe fn create_levels(
        base_divisor: usize,
        base_char_count: u32,
        target_bit_length: u32,
        processor: *mut ProcessorImpl,
    ) -> *mut Self {
        let platform = Processor::platform(processor as *mut Processor);
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_with_base_divisor(p, base_divisor, base_char_count, platform);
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
        while bit_length((*level_).divisor.base.base).wrapping_mul(2).wrapping_sub(1) <= target_bit_length {
            let prev = level_;
            let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(p_2, prev, platform);
            level_ = p_2;
            ProcessorImpl::multiply(
                processor,
                (*level_).divisor.base,
                (*prev).divisor.base.base,
                (*prev).divisor.base.base,
            );
            if ProcessorImpl::should_terminate(processor) {
                if !level_.is_null() {
                    Self::destroy(level_);
                    rt::operator_delete(level_ as *mut rt::c_void);
                }
                return std::ptr::null_mut::<Self>();
            }
            Digits::normalize(&raw mut (*level_).divisor.base.base);
            // Left-shifting the divisor must only happen after it's been used to
            // compute the next divisor.
            Self::left_shift_divisor(prev);
            Self::compute_inverse(prev, processor, 0);
        }
        Self::left_shift_divisor(level_);
        // Not calling info->compute_inverse here so that it can take the input's
        // length into account to save some effort on inverse generation.
        level_
    }

    /// The top level might get by with a smaller inverse than we could maximally
    /// compute, so the caller should provide the dividend length.
    pub unsafe fn compute_inverse(this: *mut Self, processor: *mut ProcessorImpl, dividend_length: u32) {
        let mut inverse_len = Digits::len(&raw mut (*this).divisor.base.base);
        if dividend_length != 0 {
            inverse_len = dividend_length.wrapping_sub(Digits::len(&raw mut (*this).divisor.base.base));
        }
        let scratch_len = invert_scratch_space(inverse_len);
        let platform = Processor::platform(processor as *mut Processor);
        rt::scoped!(ScratchDigits, scratch = ScratchDigits::new(scratch_len, platform));
        let inv_storage = rt::new_at(
            rt::operator_new(size_of::<Storage>()) as *mut Storage,
            Storage::new(inverse_len.wrapping_add(1), platform),
        );
        unique_ptr::<Storage, default_delete<Storage>>::reset::<()>(&raw mut (*this).inverse_storage, inv_storage);
        let mut inverse_initializer = RWDigits::new(Storage::get(inv_storage), inverse_len.wrapping_add(1));
        let input = Digits::with_src(
            (*this).divisor.base.base,
            Digits::len(&raw mut (*this).divisor.base.base).wrapping_sub(inverse_len),
            inverse_len,
        );
        ProcessorImpl::invert(processor, inverse_initializer, input, scratch.base);
        Digits::trim_one(&raw mut inverse_initializer.base);
        (*this).inverse = inverse_initializer.base;
    }

    pub unsafe fn get_inverse(this: *mut Self, dividend_length: u32) -> Digits {
        let inverse_len = dividend_length.wrapping_sub(Digits::len(&raw mut (*this).divisor.base.base));
        Digits::add(&raw mut (*this).inverse, Digits::len(&raw mut (*this).inverse).wrapping_sub(inverse_len))
    }
}

impl ToStringFormatter {
    pub unsafe fn fast(this: *mut Self) {
        rt::scoped!(unique_ptr<RecursionLevel, default_delete<RecursionLevel>>, recursion_levels = unique_ptr::<RecursionLevel, default_delete<RecursionLevel>>::with_p(RecursionLevel::create_levels((*this).chunk_divisor, (*this).chunk_chars, bit_length((*this).digits), (*this).processor)));
        if ProcessorImpl::should_terminate((*this).processor) {
            return;
        }
        (*this).out = Self::process_level(this, recursion_levels.get(), (*this).digits, (*this).out, true);
    }

    /// Writes '0' characters right-to-left, starting at {out}-1, until the distance
    /// from {right_boundary} to {out} equals the number of characters that {level}
    /// is supposed to produce.
    pub unsafe fn fill_with_zeros(
        this: *mut Self,
        level_: *mut RecursionLevel,
        right_boundary: *mut i8,
        mut out: *mut i8,
        is_last_on_level: bool,
    ) -> *mut i8 {
        // Fill up with zeros up to the character count expected to be generated
        // on this level; unless this is the left edge of the result.
        if is_last_on_level {
            return out;
        }
        let chunk_chars: u32 =
            if level_.is_null() { (*this).chunk_chars } else { (*level_).char_count.wrapping_mul(2) };
        let end = right_boundary.offset((chunk_chars as isize).wrapping_neg());
        while out > end {
            out = out.sub(1);
            *out = b'0' as i8;
        }
        out
    }

    pub unsafe fn process_level(
        this: *mut Self,
        level_: *mut RecursionLevel,
        mut chunk: Digits,
        mut out: *mut i8,
        is_last_on_level: bool,
    ) -> *mut i8 {
        // Step 0: if only one digit is left, bail out to the base case.
        let mut normalized = chunk;
        Digits::normalize(&raw mut normalized);
        if Digits::len(&raw mut normalized) <= 1 {
            let right_boundary = out;
            if Digits::len(&raw mut normalized) == 1 {
                out = Self::basecase_last(this, Digits::index(&raw mut normalized, 0), out);
            }
            return Self::fill_with_zeros(this, level_, right_boundary, out, is_last_on_level);
        }
        // Step 1: If the chunk is guaranteed to remain smaller than the divisor
        // even after left-shifting, fall through to the next level immediately.
        if Digits::len(&raw mut normalized) < Digits::len(&raw mut (*level_).divisor.base.base) {
            let right_boundary = out;
            out = Self::process_level(this, (*level_).next, chunk, out, is_last_on_level);
            return Self::fill_with_zeros(this, level_, right_boundary, out, is_last_on_level);
        }
        // Step 2: Prepare the chunk.
        let allow_inplace_modification = chunk.digits() != (*this).digits.digits();
        let original_chunk = chunk;
        rt::scoped!(
            ShiftedDigits,
            chunk_shifted = ShiftedDigits::new(
                &raw mut chunk,
                (*this).platform,
                (*level_).leading_zero_shift,
                allow_inplace_modification
            )
        );
        chunk = *(&raw const chunk_shifted as *const Digits);
        Digits::normalize(&raw mut chunk);
        // Check (now precisely) if the chunk is smaller than the divisor.
        let comparison = compare(chunk, (*level_).divisor.base.base);
        if comparison <= 0 {
            let right_boundary = out;
            if comparison < 0 {
                // If the chunk is strictly smaller than the divisor, we can process
                // it directly on the next level as the right half, and know that the
                // left half is all '0'.
                // In case we shifted {chunk} in-place, we must undo that
                // before the call...
                ShiftedDigits::reset(&raw mut chunk_shifted);
                // ...and otherwise undo the {chunk = chunk_shifted} assignment above.
                chunk = original_chunk;
                out = Self::process_level(this, (*level_).next, chunk, out, is_last_on_level);
            } else {
                // If the chunk is equal to the divisor, we know that the right half
                // is all '0', and the left half is '...0001'.
                // Handling this case specially is an optimization; we could also
                // fall through to the generic "chunk > divisor" path below.
                out = Self::fill_with_zeros(this, (*level_).next, right_boundary, out, false);
                out = out.sub(1);
                *out = b'1' as i8;
            }
            // In both cases, make sure the left half is fully written.
            return Self::fill_with_zeros(this, level_, right_boundary, out, is_last_on_level);
        }
        // Step 3: Allocate space for the results.
        // Allocate one extra digit so the next level can left-shift in-place.
        // TODO(jkummerow): Consider caching the allocation on {level}.
        rt::scoped!(
            ScratchDigits,
            right =
                ScratchDigits::new(Digits::len(&raw mut (*level_).divisor.base.base).wrapping_add(1), (*this).platform)
        );
        // Allocate one extra digit because divide_barrett requires it.
        rt::scoped!(
            ScratchDigits,
            left = ScratchDigits::new(
                Digits::len(&raw mut chunk)
                    .wrapping_sub(Digits::len(&raw mut (*level_).divisor.base.base))
                    .wrapping_add(1),
                (*this).platform
            )
        );
        // Step 4: Divide to split {chunk} into {left} and {right}.
        let inverse_len = Digits::len(&raw mut chunk).wrapping_sub(Digits::len(&raw mut (*level_).divisor.base.base));
        if inverse_len == 0 {
            ProcessorImpl::divide_schoolbook(
                (*this).processor,
                &raw mut left.base,
                &raw mut right.base,
                &raw mut chunk,
                &raw mut (*level_).divisor.base.base,
            );
        } else if Digits::len(&raw mut (*level_).divisor.base.base) == 1 {
            divide_single(
                left.base,
                RWDigits::digits(&raw mut right.base),
                chunk,
                WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut (*level_).divisor.base, 0)),
            );
            let mut i: u32 = 1;
            while i < Digits::len(&raw mut right.base.base) {
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut right.base, i), 0);
                i += 1;
            }
        } else {
            rt::scoped!(
                ScratchDigits,
                scratch =
                    ScratchDigits::new(divide_barrett_scratch_space(Digits::len(&raw mut chunk)), (*this).platform)
            );
            // The top level only computes its inverse when {chunk.len()} is
            // available. Other levels have precomputed theirs.
            if (*level_).is_toplevel {
                RecursionLevel::compute_inverse(level_, (*this).processor, Digits::len(&raw mut chunk));
                if ProcessorImpl::should_terminate((*this).processor) {
                    return out;
                }
            }
            let inverse = RecursionLevel::get_inverse(level_, Digits::len(&raw mut chunk));
            ProcessorImpl::divide_barrett_with_i(
                (*this).processor,
                left.base,
                right.base,
                chunk,
                (*level_).divisor.base.base,
                inverse,
                scratch.base,
            );
            if ProcessorImpl::should_terminate((*this).processor) {
                return out;
            }
        }
        right_shift(right.base, right.base.base, (*level_).leading_zero_shift);
        // Step 5: Recurse.
        Self::process_level(this, (*level_).next, right.base.base, out, false);
        if ProcessorImpl::should_terminate((*this).processor) {
            return out;
        }
        // The recursive calls are required and hence designed to write exactly as
        // many characters as their level is responsible for.
        // We intentionally don't use {end_of_right_part} here to be prepared for
        // potential future multi-threaded execution.
        Self::process_level(
            this,
            (*level_).next,
            left.base.base,
            out.offset(((*level_).char_count as isize).wrapping_neg()),
            is_last_on_level,
        )
    }
}

impl ProcessorImpl {
    /// {out_length} initially contains the allocated capacity of {out}, and
    /// upon return will be set to the actual length of the result string.
    pub unsafe fn to_string(
        this: *mut Self,
        out: *mut i8,
        out_length: *mut u32,
        x: *mut Digits,
        radix: i32,
        sign: bool,
    ) {
        let use_fast_algorithm = Digits::len(x) >= TO_STRING_FAST_THRESHOLD;
        Self::to_string_impl(this, out, out_length, x, radix, sign, use_fast_algorithm);
    }

    /// Factored out so that tests can call it.
    pub unsafe fn to_string_impl(
        this: *mut Self,
        out: *mut i8,
        out_length: *mut u32,
        x: *mut Digits,
        radix: i32,
        sign: bool,
        fast: bool,
    ) {
        rt::local!(formatter = ToStringFormatter::construct(*x, radix, sign, out, *out_length, this));
        if is_power_of_two(radix) {
            ToStringFormatter::base_power_of_two(formatter);
        } else if fast {
            ToStringFormatter::start(formatter);
            ToStringFormatter::fast(formatter);
            if Self::should_terminate(this) {
                return;
            }
        } else {
            ToStringFormatter::start(formatter);
            ToStringFormatter::classic(formatter);
        }
        let excess = ToStringFormatter::finish(formatter);
        *out_length = (*out_length).wrapping_sub(excess);
        rt::memset(out.offset(*out_length as isize) as *mut rt::c_void, 0i32, excess as usize);
    }
}

impl Processor {
    /// {out_length} initially contains the allocated capacity of {out}, and
    /// upon return will be set to the actual length of the result string.
    pub unsafe fn to_string(
        this: *mut Self,
        out: *mut i8,
        out_length: *mut u32,
        x: *mut Digits,
        radix: i32,
        sign: bool,
    ) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        ProcessorImpl::to_string(impl_, out, out_length, x, radix, sign);
        ProcessorImpl::get_and_clear_status(impl_)
    }
}

pub unsafe fn to_string_result_length(x: Digits, radix: i32, sign: bool) -> u32 {
    let bit_length = vector_arithmetic::bit_length(x);
    let mut result: u32 = if is_power_of_two(radix) {
        let bits_per_char = count_trailing_zeros(radix as u32) as u32;
        rt::div(bit_length.wrapping_sub(1), bits_per_char).wrapping_add(1).wrapping_add(sign as u32)
    } else {
        // Maximum number of bits we can represent with one character.
        let max_bits_per_char = *(MAX_BITS_PER_CHAR.p() as *const u8).offset(radix as isize);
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
