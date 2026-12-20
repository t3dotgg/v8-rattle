// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/tostring.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::{abort, cerr};
use crate::lib::__memory::unique_ptr::{unique_ptr_RecursionLevel, unique_ptr_Storage};
use crate::src::bigint::bigint::{
    Compare, CountLeadingZeros_usize, Digits, DivideSingle, Platform, Processor, RWDigits,
    RWDigits_WritableDigitReference, Status, kDigitBits, kHalfDigitBits, kHalfDigitMask, kToStringFastThreshold,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::div_helpers::{DivideBarrettScratchSpace, InvertScratchSpace, LeftShift, RightShift, ShiftedDigits};
use crate::src::bigint::util::{CountTrailingZeros, IsPowerOfTwo};
use crate::src::bigint::vector_arithmetic::BitLength;

/// Lookup table for the maximum number of bits required per character of a
/// base-N string representation of a number. To increase accuracy, the array
/// value is the actual value multiplied by 32. To generate this table:
/// for (var i = 0; i <= 36; i++) { print(Math.ceil(Math.log2(i) * 32) + ","); }
pub static kMaxBitsPerChar: rt::Const<[u8; 37]> = rt::Const::new([
    0, 0, 32, 51, 64, 75, 83, 90, 96, 102, 107, 111, 115, 119, 122, 126, 128, 131, 134, 136, 139, 141, 143, 145, 147,
    149, 151, 153, 154, 156, 158, 159, 160, 162, 163, 165, 166,
]);

pub const kBitsPerCharTableShift: i32 = 5;

pub const kBitsPerCharTableMultiplier: usize = (1u32 << kBitsPerCharTableShift) as usize;

pub static kConversionChars: rt::Const<[i8; 37]> = rt::Const::new(rt::chars(b"0123456789abcdefghijklmnopqrstuvwxyz"));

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

/// A variant of ToStringFormatter::BasecaseLast, specialized for a radix
/// known at compile-time.
pub unsafe fn BasecaseFixedLast_10(mut chunk: usize, mut out: *mut i8) -> *mut i8 {
    while chunk != 0 {
        out = out.sub(1);
        *out = (b'0' as usize).wrapping_add(chunk % 10) as i8;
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
/// Includes an equivalent of ToStringFormatter::BasecaseMiddle, accordingly
/// specialized for a radix known at compile time.
pub unsafe fn DivideByMagic_10(mut rest: RWDigits, mut input: Digits, mut output: *mut i8) -> *mut i8 {
    let chunk_chars: i32 = 9;
    let chunk_divisor: usize = 1000000000;
    let mut remainder: usize = 0;
    let mut i = Digits::len(&raw mut input);
    while {
        let v_1 = i;
        i = v_1.wrapping_sub(1);
        v_1
    } > 0
    {
        let d = Digits::op_index(&raw mut input, i);
        let upper = remainder.wrapping_shl(kHalfDigitBits as u32) | d.wrapping_shr(kHalfDigitBits as u32);
        let u_result = upper / chunk_divisor;
        remainder = upper % chunk_divisor;
        let lower = remainder.wrapping_shl(kHalfDigitBits as u32) | (d & kHalfDigitMask);
        let l_result = lower / chunk_divisor;
        remainder = lower % chunk_divisor;
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut rest, i),
            u_result.wrapping_shl(kHalfDigitBits as u32) | l_result,
        );
    }
    // {remainder} is now the current chunk to be written out.
    for _ in 0..chunk_chars {
        output = output.sub(1);
        *output = (b'0' as usize).wrapping_add(remainder % 10) as i8;
        remainder = remainder / 10;
    }
    output
}

// The classic algorithm must check for interrupt requests if no faster
// algorithm is available.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringFormatter {
    pub digits_: Digits,
    pub radix_: i32,
    pub chunk_chars_: u32,
    pub sign_: bool,
    pub out_start_: *mut i8,
    pub out_end_: *mut i8,
    pub out_: *mut i8,
    pub chunk_divisor_: usize,
    pub processor_: *mut ProcessorImpl,
    pub platform_: *mut Platform,
}

impl ToStringFormatter {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        X: Digits,
        radix: i32,
        sign: bool,
        out: *mut i8,
        chars_available: u32,
        processor: *mut ProcessorImpl,
    ) {
        (*this).digits_ = X;
        (*this).radix_ = radix;
        (*this).chunk_chars_ = 0;
        (*this).sign_ = sign;
        (*this).out_start_ = out;
        (*this).out_end_ = out.offset(chars_available as isize);
        (*this).out_ = (*this).out_end_;
        (*this).chunk_divisor_ = 0;
        (*this).processor_ = processor;
        (*this).platform_ = Processor::platform(processor as *mut Processor);
        Digits::Normalize(&raw mut (*this).digits_);
    }

    #[inline]
    pub unsafe fn Classic(this: *mut Self) {
        if Digits::len(&raw mut (*this).digits_) == 0 {
            (*this).out_ = (*this).out_.sub(1);
            *(*this).out_ = b'0' as i8;
            return;
        }
        if Digits::len(&raw mut (*this).digits_) == 1 {
            (*this).out_ = Self::BasecaseLast(this, Digits::op_index(&raw mut (*this).digits_, 0), (*this).out_);
            return;
        }
        // {rest} holds the part of the BigInt that we haven't looked at yet.
        // Not to be confused with "remainder"!
        let mut rest = ScratchDigits::new(Digits::len(&raw mut (*this).digits_), (*this).platform_);
        let _rest = rt::guard(&raw mut rest);
        // In the first round, divide the input, allocating a new BigInt for
        // the result == rest; from then on divide the rest in-place.
        let mut dividend = (*this).digits_;
        loop {
            if (*this).radix_ == 10 {
                // Faster but costs binary size, so we optimize the most common case.
                (*this).out_ = DivideByMagic_10(rest.base, dividend, (*this).out_);
            } else {
                let mut chunk: usize = 0;
                DivideSingle(rest.base, &raw mut chunk, dividend, (*this).chunk_divisor_);
                (*this).out_ = Self::BasecaseMiddle(this, chunk, (*this).out_);
                // Assume that a division is about ten times as expensive as a
                // multiplication.
            }
            Digits::Normalize(&raw mut rest.base.base);
            dividend = rest.base.base;
            if Digits::len(&raw mut rest.base.base) <= 1 {
                break;
            }
        }
        (*this).out_ = Self::BasecaseLast(
            this,
            RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut rest.base, 0)),
            (*this).out_,
        );
    }

    /// When processing the last (most significant) digit, don't write leading
    /// zeros.
    #[inline]
    pub unsafe fn BasecaseLast(this: *mut Self, mut digit: usize, mut out: *mut i8) -> *mut i8 {
        if (*this).radix_ == 10 {
            return BasecaseFixedLast_10(digit, out);
        }
        loop {
            out = out.sub(1);
            *out = *(kConversionChars.p() as *const i8).add(rt::rem(digit, (*this).radix_ as usize));
            digit = rt::div(digit, (*this).radix_ as usize);
            if digit <= 0 {
                break;
            }
        }
        out
    }

    /// When processing a middle (non-most significant) digit, always write the
    /// same number of characters (as many '0' as necessary).
    #[inline]
    pub unsafe fn BasecaseMiddle(this: *mut Self, mut digit: usize, mut out: *mut i8) -> *mut i8 {
        let mut i: u32 = 0;
        while i < (*this).chunk_chars_ {
            out = out.sub(1);
            *out = *(kConversionChars.p() as *const i8).add(rt::rem(digit, (*this).radix_ as usize));
            digit = rt::div(digit, (*this).radix_ as usize);
            i = i.wrapping_add(1);
        }
        out
    }

    /// Prepares data for {Classic}. Not needed for {BasePowerOfTwo}.
    pub unsafe fn Start(this: *mut Self) {
        let max_bits_per_char = *(kMaxBitsPerChar.p() as *const u8).offset((*this).radix_ as isize) as u32;
        (*this).chunk_chars_ =
            rt::div(kDigitBits as usize * kBitsPerCharTableMultiplier, max_bits_per_char as usize) as u32;
        (*this).chunk_divisor_ = digit_pow((*this).radix_ as usize, (*this).chunk_chars_ as usize);
        // By construction of chunk_chars_, there can't have been overflow.
    }

    pub unsafe fn Finish(this: *mut Self) -> u32 {
        while (*this).out_ < (*this).out_end_ && *(*this).out_ as u8 == b'0' {
            (*this).out_ = (*this).out_.add(1);
        }
        if (*this).sign_ {
            (*this).out_ = (*this).out_.sub(1);
            *(*this).out_ = b'-' as i8;
        }
        let mut excess: u32 = 0;
        if (*this).out_ > (*this).out_start_ {
            let actual_length = rt::ptr_diff((*this).out_end_, (*this).out_) as usize;
            excess = rt::ptr_diff((*this).out_, (*this).out_start_) as u32;
            rt::memmove((*this).out_start_ as *mut rt::c_void, (*this).out_ as *const rt::c_void, actual_length);
        }
        excess
    }

    pub unsafe fn BasePowerOfTwo(this: *mut Self) {
        let bits_per_char = CountTrailingZeros((*this).radix_ as u32);
        let char_mask = (*this).radix_.wrapping_sub(1);
        let mut digit: usize = 0;
        // Keeps track of how many unprocessed bits there are in {digit}.
        let mut available_bits: i32 = 0;
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut (*this).digits_).wrapping_sub(1) {
            let new_digit = Digits::op_index(&raw mut (*this).digits_, i);
            // Take any leftover bits from the last iteration into account.
            let current = ((digit | new_digit.wrapping_shl(available_bits as u32)) & char_mask as usize) as i32;
            *{
                (*this).out_ = (*this).out_.sub(1);
                (*this).out_
            } = *(kConversionChars.p() as *const i8).offset(current as isize);
            let consumed_bits = bits_per_char.wrapping_sub(available_bits);
            digit = new_digit.wrapping_shr(consumed_bits as u32);
            available_bits = kDigitBits.wrapping_sub(consumed_bits);
            while available_bits >= bits_per_char {
                *{
                    (*this).out_ = (*this).out_.sub(1);
                    (*this).out_
                } = *(kConversionChars.p() as *const i8).add(digit & char_mask as usize);
                digit = digit.wrapping_shr(bits_per_char as u32);
                available_bits = available_bits.wrapping_sub(bits_per_char);
            }
            i = i.wrapping_add(1);
        }
        // Take any leftover bits from the last iteration into account.
        let msd = Digits::msd(&raw mut (*this).digits_);
        let current = ((digit | msd.wrapping_shl(available_bits as u32)) & char_mask as usize) as i32;
        *{
            (*this).out_ = (*this).out_.sub(1);
            (*this).out_
        } = *(kConversionChars.p() as *const i8).offset(current as isize);
        digit = msd.wrapping_shr(bits_per_char.wrapping_sub(available_bits) as u32);
        while digit != 0 {
            *{
                (*this).out_ = (*this).out_.sub(1);
                (*this).out_
            } = *(kConversionChars.p() as *const i8).add(digit & char_mask as usize);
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
//             /            \                // is_toplevel_ == true.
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
    pub leading_zero_shift_: i32,
    /// The number of characters generated by *each half* of this level.
    pub char_count_: u32,
    pub is_toplevel_: bool,
    pub next_: *mut RecursionLevel,
    pub divisor_: ScratchDigits,
    pub inverse_storage_: unique_ptr_Storage,
    pub inverse_: Digits,
}

impl RecursionLevel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).next_.is_null() {
            Self::dtor((*this).next_);
            rt::operator_delete((*this).next_ as *mut rt::c_void);
        }
        unique_ptr_Storage::__Cr_dtor_f9e16(&raw mut (*this).inverse_storage_);
        ScratchDigits::dtor(&raw mut (*this).divisor_);
    }

    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, base_divisor: usize, base_char_count: u32, platform: *mut Platform) {
        (*this).leading_zero_shift_ = 0;
        (*this).char_count_ = base_char_count;
        (*this).is_toplevel_ = true;
        (*this).next_ = std::ptr::null_mut::<Self>();
        (*this).divisor_ = ScratchDigits::new(1, platform);
        (*this).inverse_storage_ = unique_ptr_Storage::new_157();
        (*this).inverse_ = Digits::new();
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut (*this).divisor_.base, 0),
            base_divisor,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, next: *mut Self, platform: *mut Platform) {
        (*this).leading_zero_shift_ = 0;
        (*this).char_count_ = (*next).char_count_.wrapping_mul(2);
        (*this).is_toplevel_ = true;
        (*this).next_ = next;
        (*this).divisor_ =
            ScratchDigits::new(Digits::len(&raw mut (*next).divisor_.base.base).wrapping_mul(2), platform);
        (*this).inverse_storage_ = unique_ptr_Storage::new_157();
        (*this).inverse_ = Digits::new();
        (*next).is_toplevel_ = false;
        if (*this).char_count_ >= u32::MAX / 2 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"../../src/bigint/tostring.cc".as_ptr()),
                        c":".as_ptr(),
                    ),
                    344,
                ),
                c": ".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                cerr.p(),
                c"Assertion failed: char_count_ < std::numeric_limits<uint32_t>::max() / 2\n".as_ptr(),
            );
            abort();
        }
    }

    #[inline]
    pub unsafe fn LeftShiftDivisor(this: *mut Self) {
        (*this).leading_zero_shift_ = CountLeadingZeros_usize(Digits::msd(&raw mut (*this).divisor_.base.base));
        LeftShift((*this).divisor_.base, (*this).divisor_.base.base, (*this).leading_zero_shift_);
    }

    pub unsafe fn CreateLevels(
        base_divisor: usize,
        base_char_count: u32,
        target_bit_length: u32,
        processor: *mut ProcessorImpl,
    ) -> *mut Self {
        let platform = Processor::platform(processor as *mut Processor);
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor_usize(p_1, base_divisor, base_char_count, platform);
        let mut level_ = p_1;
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
        while BitLength((*level_).divisor_.base.base).wrapping_mul(2).wrapping_sub(1) <= target_bit_length {
            let prev = level_;
            let p_2 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_2, prev, platform);
            level_ = p_2;
            ProcessorImpl::Multiply(
                processor,
                (*level_).divisor_.base,
                (*prev).divisor_.base.base,
                (*prev).divisor_.base.base,
            );
            if ProcessorImpl::should_terminate(processor) {
                if !level_.is_null() {
                    Self::dtor(level_);
                    rt::operator_delete(level_ as *mut rt::c_void);
                }
                return std::ptr::null_mut::<Self>();
            }
            Digits::Normalize(&raw mut (*level_).divisor_.base.base);
            // Left-shifting the divisor must only happen after it's been used to
            // compute the next divisor.
            Self::LeftShiftDivisor(prev);
            Self::ComputeInverse(prev, processor, 0);
        }
        Self::LeftShiftDivisor(level_);
        // Not calling info->ComputeInverse here so that it can take the input's
        // length into account to save some effort on inverse generation.
        level_
    }

    /// The top level might get by with a smaller inverse than we could maximally
    /// compute, so the caller should provide the dividend length.
    pub unsafe fn ComputeInverse(this: *mut Self, processor: *mut ProcessorImpl, dividend_length: u32) {
        let mut inverse_len = Digits::len(&raw mut (*this).divisor_.base.base);
        if dividend_length != 0 {
            inverse_len = dividend_length.wrapping_sub(Digits::len(&raw mut (*this).divisor_.base.base));
        }
        let scratch_len = InvertScratchSpace(inverse_len);
        let platform = Processor::platform(processor as *mut Processor);
        let mut scratch = ScratchDigits::new(scratch_len, platform);
        let _scratch = rt::guard(&raw mut scratch);
        let inv_storage = rt::new_at(
            rt::operator_new(size_of::<Storage>()) as *mut Storage,
            Storage::new(inverse_len.wrapping_add(1), platform),
        );
        unique_ptr_Storage::reset_Storage_ptr(&raw mut (*this).inverse_storage_, inv_storage);
        let mut inverse_initializer = RWDigits::new(Storage::get(inv_storage), inverse_len.wrapping_add(1));
        let input = Digits::new_Digits(
            (*this).divisor_.base.base,
            Digits::len(&raw mut (*this).divisor_.base.base).wrapping_sub(inverse_len),
            inverse_len,
        );
        ProcessorImpl::Invert(processor, inverse_initializer, input, scratch.base);
        Digits::TrimOne(&raw mut inverse_initializer.base);
        (*this).inverse_ = inverse_initializer.base;
    }

    pub unsafe fn GetInverse(this: *mut Self, dividend_length: u32) -> Digits {
        let inverse_len = dividend_length.wrapping_sub(Digits::len(&raw mut (*this).divisor_.base.base));
        Digits::op_add(&raw mut (*this).inverse_, Digits::len(&raw mut (*this).inverse_).wrapping_sub(inverse_len))
    }
}

impl ToStringFormatter {
    pub unsafe fn Fast(this: *mut Self) {
        let mut recursion_levels = unique_ptr_RecursionLevel::new_165(RecursionLevel::CreateLevels(
            (*this).chunk_divisor_,
            (*this).chunk_chars_,
            BitLength((*this).digits_),
            (*this).processor_,
        ));
        let _recursion_levels = rt::guard(&raw mut recursion_levels);
        if ProcessorImpl::should_terminate((*this).processor_) {
            return;
        }
        (*this).out_ = Self::ProcessLevel(this, recursion_levels.get(), (*this).digits_, (*this).out_, true);
    }

    /// Writes '0' characters right-to-left, starting at {out}-1, until the distance
    /// from {right_boundary} to {out} equals the number of characters that {level}
    /// is supposed to produce.
    pub unsafe fn FillWithZeros(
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
            if level_.is_null() { (*this).chunk_chars_ } else { (*level_).char_count_.wrapping_mul(2) };
        let end = right_boundary.offset((chunk_chars as isize).wrapping_neg());
        while out > end {
            out = out.sub(1);
            *out = b'0' as i8;
        }
        out
    }

    pub unsafe fn ProcessLevel(
        this: *mut Self,
        level_: *mut RecursionLevel,
        mut chunk: Digits,
        mut out: *mut i8,
        is_last_on_level: bool,
    ) -> *mut i8 {
        // Step 0: if only one digit is left, bail out to the base case.
        let mut normalized = chunk;
        Digits::Normalize(&raw mut normalized);
        if Digits::len(&raw mut normalized) <= 1 {
            let right_boundary = out;
            if Digits::len(&raw mut normalized) == 1 {
                out = Self::BasecaseLast(this, Digits::op_index(&raw mut normalized, 0), out);
            }
            return Self::FillWithZeros(this, level_, right_boundary, out, is_last_on_level);
        }
        // Step 1: If the chunk is guaranteed to remain smaller than the divisor
        // even after left-shifting, fall through to the next level immediately.
        if Digits::len(&raw mut normalized) < Digits::len(&raw mut (*level_).divisor_.base.base) {
            let right_boundary = out;
            out = Self::ProcessLevel(this, (*level_).next_, chunk, out, is_last_on_level);
            return Self::FillWithZeros(this, level_, right_boundary, out, is_last_on_level);
        }
        // Step 2: Prepare the chunk.
        let allow_inplace_modification = chunk.digits() != (*this).digits_.digits();
        let original_chunk = chunk;
        let mut chunk_shifted = ShiftedDigits::new(
            &raw mut chunk,
            (*this).platform_,
            (*level_).leading_zero_shift_,
            allow_inplace_modification,
        );
        let _chunk_shifted = rt::guard(&raw mut chunk_shifted);
        chunk = *(&raw const chunk_shifted as *const Digits);
        Digits::Normalize(&raw mut chunk);
        // Check (now precisely) if the chunk is smaller than the divisor.
        let comparison = Compare(chunk, (*level_).divisor_.base.base);
        if comparison <= 0 {
            let right_boundary = out;
            if comparison < 0 {
                // If the chunk is strictly smaller than the divisor, we can process
                // it directly on the next level as the right half, and know that the
                // left half is all '0'.
                // In case we shifted {chunk} in-place, we must undo that
                // before the call...
                ShiftedDigits::Reset(&raw mut chunk_shifted);
                // ...and otherwise undo the {chunk = chunk_shifted} assignment above.
                chunk = original_chunk;
                out = Self::ProcessLevel(this, (*level_).next_, chunk, out, is_last_on_level);
            } else {
                // If the chunk is equal to the divisor, we know that the right half
                // is all '0', and the left half is '...0001'.
                // Handling this case specially is an optimization; we could also
                // fall through to the generic "chunk > divisor" path below.
                out = Self::FillWithZeros(this, (*level_).next_, right_boundary, out, false);
                out = out.sub(1);
                *out = b'1' as i8;
            }
            // In both cases, make sure the left half is fully written.
            return Self::FillWithZeros(this, level_, right_boundary, out, is_last_on_level);
        }
        // Step 3: Allocate space for the results.
        // Allocate one extra digit so the next level can left-shift in-place.
        // TODO(jkummerow): Consider caching the allocation on {level}.
        let mut right =
            ScratchDigits::new(Digits::len(&raw mut (*level_).divisor_.base.base).wrapping_add(1), (*this).platform_);
        let _right = rt::guard(&raw mut right);
        // Allocate one extra digit because DivideBarrett requires it.
        let mut left = ScratchDigits::new(
            Digits::len(&raw mut chunk)
                .wrapping_sub(Digits::len(&raw mut (*level_).divisor_.base.base))
                .wrapping_add(1),
            (*this).platform_,
        );
        let _left = rt::guard(&raw mut left);
        // Step 4: Divide to split {chunk} into {left} and {right}.
        let inverse_len = Digits::len(&raw mut chunk).wrapping_sub(Digits::len(&raw mut (*level_).divisor_.base.base));
        if inverse_len == 0 {
            ProcessorImpl::DivideSchoolbook(
                (*this).processor_,
                &raw mut left.base,
                &raw mut right.base,
                &raw mut chunk,
                &raw mut (*level_).divisor_.base.base,
            );
        } else if Digits::len(&raw mut (*level_).divisor_.base.base) == 1 {
            DivideSingle(
                left.base,
                RWDigits::digits(&raw mut right.base),
                chunk,
                RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut (*level_).divisor_.base, 0)),
            );
            let mut i: u32 = 1;
            while i < Digits::len(&raw mut right.base.base) {
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut right.base, i), 0);
                i = i.wrapping_add(1);
            }
        } else {
            let mut scratch =
                ScratchDigits::new(DivideBarrettScratchSpace(Digits::len(&raw mut chunk)), (*this).platform_);
            let _scratch = rt::guard(&raw mut scratch);
            // The top level only computes its inverse when {chunk.len()} is
            // available. Other levels have precomputed theirs.
            if (*level_).is_toplevel_ {
                RecursionLevel::ComputeInverse(level_, (*this).processor_, Digits::len(&raw mut chunk));
                if ProcessorImpl::should_terminate((*this).processor_) {
                    return out;
                }
            }
            let inverse = RecursionLevel::GetInverse(level_, Digits::len(&raw mut chunk));
            ProcessorImpl::DivideBarrett_Digits(
                (*this).processor_,
                left.base,
                right.base,
                chunk,
                (*level_).divisor_.base.base,
                inverse,
                scratch.base,
            );
            if ProcessorImpl::should_terminate((*this).processor_) {
                return out;
            }
        }
        RightShift(right.base, right.base.base, (*level_).leading_zero_shift_);
        // Step 5: Recurse.
        Self::ProcessLevel(this, (*level_).next_, right.base.base, out, false);
        if ProcessorImpl::should_terminate((*this).processor_) {
            return out;
        }
        // The recursive calls are required and hence designed to write exactly as
        // many characters as their level is responsible for.
        // We intentionally don't use {end_of_right_part} here to be prepared for
        // potential future multi-threaded execution.
        Self::ProcessLevel(
            this,
            (*level_).next_,
            left.base.base,
            out.offset(((*level_).char_count_ as isize).wrapping_neg()),
            is_last_on_level,
        )
    }
}

impl ProcessorImpl {
    /// {out_length} initially contains the allocated capacity of {out}, and
    /// upon return will be set to the actual length of the result string.
    pub unsafe fn ToString(
        this: *mut Self,
        out: *mut i8,
        out_length: *mut u32,
        X: *mut Digits,
        radix: i32,
        sign: bool,
    ) {
        let use_fast_algorithm = Digits::len(X) >= kToStringFastThreshold;
        Self::ToStringImpl(this, out, out_length, X, radix, sign, use_fast_algorithm);
    }

    /// Factored out so that tests can call it.
    pub unsafe fn ToStringImpl(
        this: *mut Self,
        out: *mut i8,
        out_length: *mut u32,
        X: *mut Digits,
        radix: i32,
        sign: bool,
        fast: bool,
    ) {
        rt::local!(formatter, ToStringFormatter);
        ToStringFormatter::ctor(formatter, *X, radix, sign, out, *out_length, this);
        if IsPowerOfTwo(radix) {
            ToStringFormatter::BasePowerOfTwo(formatter);
        } else if fast {
            ToStringFormatter::Start(formatter);
            ToStringFormatter::Fast(formatter);
            if Self::should_terminate(this) {
                return;
            }
        } else {
            ToStringFormatter::Start(formatter);
            ToStringFormatter::Classic(formatter);
        }
        let excess = ToStringFormatter::Finish(formatter);
        *out_length = (*out_length).wrapping_sub(excess);
        rt::memset(out.offset(*out_length as isize) as *mut rt::c_void, 0i32, excess as usize);
    }
}

impl Processor {
    /// {out_length} initially contains the allocated capacity of {out}, and
    /// upon return will be set to the actual length of the result string.
    pub unsafe fn ToString(
        this: *mut Self,
        out: *mut i8,
        out_length: *mut u32,
        X: *mut Digits,
        radix: i32,
        sign: bool,
    ) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        ProcessorImpl::ToString(impl_, out, out_length, X, radix, sign);
        ProcessorImpl::get_and_clear_status(impl_)
    }
}

pub unsafe fn ToStringResultLength(X: Digits, radix: i32, sign: bool) -> u32 {
    let bit_length = BitLength(X);
    let mut result: u32 = if IsPowerOfTwo(radix) {
        let bits_per_char = CountTrailingZeros(radix as u32) as u32;
        rt::div(bit_length.wrapping_sub(1), bits_per_char).wrapping_add(1).wrapping_add(sign as u32)
    } else {
        // Maximum number of bits we can represent with one character.
        let max_bits_per_char = *(kMaxBitsPerChar.p() as *const u8).offset(radix as isize);
        // For estimating the result length, we have to be pessimistic and work with
        // the minimum number of bits one character can represent.
        let min_bits_per_char = max_bits_per_char.wrapping_sub(1);
        // Perform the following computation with uint64_t to avoid overflows.
        let mut chars_required = bit_length as usize;
        chars_required = chars_required.wrapping_mul(kBitsPerCharTableMultiplier);
        chars_required = rt::div(chars_required.wrapping_sub(1), min_bits_per_char as usize).wrapping_add(1);
        chars_required as u32
    };
    result = result.wrapping_add(sign as u32);
    result
}
