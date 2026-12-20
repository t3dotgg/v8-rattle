// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/bigint-inl.h, src/bigint/bigint.h

use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_5c72d, __Cr_unique_ptr_Platform_6668f};
use crate::lib::__utility::pair::pair;
use crate::src::copies::lib::__utility::swap::swap_Digits;

// Clang supports this since 3.9, GCC since 4.x.

// Integer division, rounding up.

/// The thresholds between schoolbook algorithms and the next best alternative
/// are very clear-cut on all platforms.
pub const kKaratsubaThreshold: u32 = 34;

pub const kBurnikelThreshold: u32 = 57;

pub const kNewtonInversionThreshold: u32 = 25;

/// On x64, Toom and Karatsuba have very similar performance between about
/// 200-400 digits; on ia32, Toom tends to win for more than about 200.
pub const kToomThreshold: u32 = 210;

/// 64-bit platform.
pub const kFftThreshold: u32 = 720;

pub const kFftInnerThreshold: u32 = 200;

/// Burnikel and Barrett take turns at winning between 9K-13K digits, above
/// that Barrett is a solid choice.
pub const kBarrettThreshold: u32 = 13000;

pub const kToStringFastThreshold: u32 = 23;

pub const kFromStringLargeThreshold: u32 = 25;

// Support for parsing BigInts from Strings, using an Accumulator object
// for intermediate state.

/// A minimal subset of std::vector, backed by the {Platform}'s allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowableDigitsVector {
    pub data_: *mut usize,
    pub end_: *mut usize,
    pub capacity_: *mut usize,
    pub platform_: *mut Platform,
}

impl GrowableDigitsVector {
    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        Self {
            data_: std::ptr::null_mut::<usize>(),
            end_: std::ptr::null_mut::<usize>(),
            capacity_: std::ptr::null_mut::<usize>(),
            platform_: platform,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).data_.is_null() {
            ((**((*this).platform_ as *const *const Platform_vtable)).Free)((*this).platform_, (*this).data_);
        }
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self, capacity: usize) {
        (*this).end_ = ((**((*this).platform_ as *const *const Platform_vtable)).Allocate)((*this).platform_, capacity);
        (*this).data_ = (*this).end_;
        (*this).capacity_ = (*this).data_.add(capacity);
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: usize) {
        if (*this).end_ == (*this).capacity_ {
            // Grow by 2x.
            let capacity = rt::ptr_diff((*this).capacity_, (*this).data_) as usize;
            let new_data: *mut usize = ((**((*this).platform_ as *const *const Platform_vtable)).Allocate)(
                (*this).platform_,
                2usize.wrapping_mul(capacity),
            );
            rt::memcpy(
                new_data as *mut rt::c_void,
                (*this).data_ as *const rt::c_void,
                capacity.wrapping_mul(size_of::<usize>()),
            );
            ((**((*this).platform_ as *const *const Platform_vtable)).Free)((*this).platform_, (*this).data_);
            (*this).data_ = new_data;
            (*this).capacity_ = (*this).data_.add(2usize.wrapping_mul(capacity));
            (*this).end_ = (*this).data_.add(capacity);
        }
        let v_1 = (*this).end_;
        (*this).end_ = v_1.add(1);
        *v_1 = value;
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }

    #[inline]
    pub unsafe fn op_index(this: *const Self, i: usize) -> usize { *(*this).data_.add(i) }

    #[inline]
    pub unsafe fn back(this: *const Self) -> usize { *(*this).end_.sub(1) }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut usize { (*this).data_ }
}

/// A container object for all metadata required for parsing a BigInt from
/// a string.
/// Aggressively optimized not to waste instructions for small cases, while
/// also scaling transparently to huge cases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FromStringAccumulator {
    pub stack_parts_: [usize; FromStringAccumulator::kStackParts as usize],
    pub heap_parts_: GrowableDigitsVector,
    pub max_multiplier_: usize,
    pub last_multiplier_: usize,
    pub max_digits_: u32,
    pub result_: FromStringAccumulator_Result_,
    pub stack_parts_used_: u32,
    pub inline_everything_: bool,
    pub radix_: u8,
}

impl rt::Destroy for FromStringAccumulator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FromStringAccumulator) { FromStringAccumulator::dtor(this) }
}

impl FromStringAccumulator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GrowableDigitsVector::dtor(&raw mut (*this).heap_parts_); }
}

pub type FromStringAccumulator_Result_ = i32;
pub mod from_string_accumulator_result_ {
    pub const kOk: i32 = 0;
    pub const kMaxSizeExceeded: i32 = 1;
}

impl FromStringAccumulator {
    /// Step 1: Create a FromStringAccumulator instance. For best performance,
    /// stack allocation is recommended.
    /// {max_digits} is only used for refusing to grow beyond a given size
    /// (see "Step 2" below). It does not cause pre-allocation, so feel free to
    /// specify a large maximum.
    /// TODO(jkummerow): The limit applies to the number of intermediate chunks,
    /// whereas the final result will be slightly smaller (depending on {radix}).
    /// So for sufficiently large N, setting max_digits=N here will not actually
    /// allow parsing BigInts with N digits. We can fix that if/when anyone cares.
    #[inline]
    pub unsafe fn new(max_digits: u32, platform: *mut Platform) -> Self {
        Self {
            stack_parts_: rt::room!([usize; 8]),
            heap_parts_: GrowableDigitsVector::new(platform),
            max_multiplier_: 0,
            last_multiplier_: 0,
            max_digits_: max_digits.max(Self::kStackParts),
            result_: from_string_accumulator_result_::kOk,
            stack_parts_used_: 0,
            inline_everything_: false,
            radix_: 0,
        }
    }

    /// Step 3: Check if a result is available, and determine its required
    /// allocation size (guaranteed to be <= max_digits passed to the constructor).
    #[inline]
    pub unsafe fn result(this: *mut Self) -> FromStringAccumulator_Result_ { (*this).result_ }

    #[inline]
    pub unsafe fn ResultLength(this: *mut Self) -> u32 {
        (*this).stack_parts_used_.max(GrowableDigitsVector::size(&raw const (*this).heap_parts_) as u32)
    }

    // Step 4: Use BigIntProcessor::FromString() to retrieve the result into an
    // {RWDigits} struct allocated for the size returned by step 3.

    /// Users may wish to align when to use stack or heap memory.
    pub const kStackParts: u32 = 8;
}

// Clang supports this since 3.9, GCC since 5.x.

/// Numerical value of the first 127 ASCII characters, using 255 as sentinel
/// for "invalid".
pub static kCharValue: rt::Const<[u8; 128]> = rt::Const::new([
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
    255, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 255, 255, 255, 255, 255, 255, 255, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
    20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 255, 255, 255, 255, 255, 255, 10, 11, 12, 13, 14,
    15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 255, 255, 255, 255, 255,
]);

/// A space- and time-efficient way to map {2,4,8,16,32} to {1,2,3,4,5}.
pub static kCharBits: rt::Const<[u8; 9]> = rt::Const::new([1, 2, 3, 0, 4, 0, 0, 0, 5]);

impl FromStringAccumulator {
    #[inline(always)]
    pub unsafe fn ParsePowerTwo_const_u8_ptr(
        this: *mut Self,
        mut current: *const u8,
        end: *const u8,
        radix: usize,
    ) -> *const u8 {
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
    pub unsafe fn ParsePowerTwo_const_u16_ptr(
        this: *mut Self,
        mut current: *const u16,
        end: *const u16,
        radix: usize,
    ) -> *const u16 {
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
    pub unsafe fn Parse_const_u8_ptr(this: *mut Self, start: *const u8, end: *const u8, radix: usize) -> *const u8 {
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        (*this).inline_everything_ = rt::ptr_diff(end, start) as u32 <= FromStringAccumulator_Parse_kInlineThreshold;
        if !(*this).inline_everything_ && (radix & radix.wrapping_sub(1)) == 0 {
            return Self::ParsePowerTwo_const_u8_ptr(this, start, end, radix);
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
    pub unsafe fn Parse_const_u16_ptr(this: *mut Self, start: *const u16, end: *const u16, radix: usize) -> *const u16 {
        let mut current = start;
        // The max supported radix is 36, and Math.log2(36) == 5.169..., so we
        // need at most 5.17 bits per char.
        (*this).inline_everything_ = rt::ptr_diff(end, start) as u32 <= FromStringAccumulator_Parse_kInlineThreshold;
        if !(*this).inline_everything_ && (radix & radix.wrapping_sub(1)) == 0 {
            return Self::ParsePowerTwo_const_u16_ptr(this, start, end, radix);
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

/// The max supported radix is 36, and Math.log2(36) == 5.169..., so we
/// need at most 5.17 bits per char.
pub const FromStringAccumulator_Parse_kInlineThreshold: u32 =
    FromStringAccumulator::kStackParts * kDigitBits as u32 * 100 / 517;

impl FromStringAccumulator {
    #[inline(always)]
    pub unsafe fn AddPart_usize(this: *mut Self, multiplier: usize, part: usize, is_last: bool) -> bool {
        if (*this).inline_everything_ {
            // Inlined version of {MultiplySingle}.
            let mut carry = part;
            let mut high: usize = 0;
            let mut i: u32 = 0;
            while i < (*this).stack_parts_used_ {
                let mut result = (*(&raw mut (*this).stack_parts_ as *mut usize).offset(i as isize) as u128)
                    .wrapping_mul(multiplier as u128);
                let new_high = result.wrapping_shr(kDigitBits as u32) as usize;
                let low = result as usize;
                result = (low as u128).wrapping_add(high as u128).wrapping_add(carry as u128);
                carry = result.wrapping_shr(kDigitBits as u32) as usize;
                *(&raw mut (*this).stack_parts_ as *mut usize).offset(i as isize) = result as usize;
                high = new_high;
                i = i.wrapping_add(1);
            }
            high = high.wrapping_add(carry);
            if high != 0 {
                let v_1 = (*this).stack_parts_used_;
                (*this).stack_parts_used_ = v_1.wrapping_add(1);
                *(&raw mut (*this).stack_parts_ as *mut usize).offset(v_1 as isize) = high;
            }
            return true;
        }
        if is_last {
            (*this).last_multiplier_ = multiplier;
        } else {
            (*this).max_multiplier_ = multiplier;
        }
        Self::AddPart(this, part)
    }

    #[inline(always)]
    pub unsafe fn AddPart(this: *mut Self, part: usize) -> bool {
        if (*this).stack_parts_used_ < Self::kStackParts {
            let v_1 = (*this).stack_parts_used_;
            (*this).stack_parts_used_ = v_1.wrapping_add(1);
            *(&raw mut (*this).stack_parts_ as *mut usize).offset(v_1 as isize) = part;
            return true;
        }
        if GrowableDigitsVector::size(&raw const (*this).heap_parts_) == 0 {
            // Initialize heap storage. Copy the stack part to make things easier later.
            GrowableDigitsVector::Init(&raw mut (*this).heap_parts_, (Self::kStackParts * 2) as usize);
            for i in 0..Self::kStackParts {
                GrowableDigitsVector::push_back(
                    &raw mut (*this).heap_parts_,
                    *(&raw mut (*this).stack_parts_ as *mut usize).offset(i as isize),
                );
            }
        }
        if GrowableDigitsVector::size(&raw const (*this).heap_parts_) as u32 >= (*this).max_digits_ {
            (*this).result_ = from_string_accumulator_result_::kMaxSizeExceeded;
            return false;
        }
        GrowableDigitsVector::push_back(&raw mut (*this).heap_parts_, part);
        true
    }
}

// Inlineable internal helpers.

/// Different environments disagree on how 64-bit uintptr_t and uint64_t are
/// defined, so we have to use templates to be generic.
#[inline]
pub unsafe fn CountLeadingZeros_usize(value: usize) -> i32 { value.leading_zeros() as i32 }

#[inline]
pub unsafe fn CountLeadingZeros(value: u32) -> i32 { value.leading_zeros() as i32 }

#[inline]
pub unsafe fn BitLength(n: i32) -> i32 { 32i32.wrapping_sub(CountLeadingZeros(n as u32)) }

pub const kHalfDigitBits: i32 = kDigitBits / 2;

pub const kHalfDigitBase: usize = 1 << kHalfDigitBits;

pub const kHalfDigitMask: usize = kHalfDigitBase - 1;

#[inline]
pub unsafe fn digit_ismax(x: usize) -> bool { !x == 0 }

/// {carry} will be set to 0 or 1.
#[inline]
pub unsafe fn digit_add2(a: usize, b: usize, carry: *mut usize) -> usize {
    let result = (a as u128).wrapping_add(b as u128);
    *carry = result.wrapping_shr(kDigitBits as u32) as usize;
    result as usize
}

/// This compiles to slightly better machine code than repeated invocations
/// of {digit_add2}.
#[inline]
pub unsafe fn digit_add3(a: usize, b: usize, c: usize, carry: *mut usize) -> usize {
    let result = (a as u128).wrapping_add(b as u128).wrapping_add(c as u128);
    *carry = result.wrapping_shr(kDigitBits as u32) as usize;
    result as usize
}

/// {borrow} will be set to 0 or 1.
#[inline]
pub unsafe fn digit_sub(a: usize, b: usize, borrow: *mut usize) -> usize {
    let result = (a as u128).wrapping_sub(b as u128);
    *borrow = (result.wrapping_shr(kDigitBits as u32) & 1) as usize;
    result as usize
}

/// {borrow_out} will be set to 0 or 1.
#[inline]
pub unsafe fn digit_sub2(a: usize, b: usize, borrow_in: usize, borrow_out: *mut usize) -> usize {
    let subtrahend = (b as u128).wrapping_add(borrow_in as u128);
    let result = (a as u128).wrapping_sub(subtrahend);
    *borrow_out = (result.wrapping_shr(kDigitBits as u32) & 1) as usize;
    result as usize
}

/// Returns the low half of the result. High half is in {high}.
#[inline]
pub unsafe fn digit_mul(a: usize, b: usize, high: *mut usize) -> usize {
    let result = (a as u128).wrapping_mul(b as u128);
    *high = result.wrapping_shr(kDigitBits as u32) as usize;
    result as usize
}

/// Returns the quotient.
/// quotient = (high << kDigitBits + low - remainder) / divisor
#[inline]
pub unsafe fn digit_div(high: usize, low: usize, divisor: usize, remainder: *mut usize) -> usize {
    rt::div_wide(high, low, divisor, remainder)
}

#[inline]
pub unsafe fn GreaterThanOrEqual(A: Digits, B: Digits) -> bool { Compare(A, B) >= 0 }

// Inlineable implementations of public functions.

#[inline]
pub unsafe fn CompareNoNormalize(mut A: Digits, mut B: Digits) -> i32 {
    let diff = Digits::len(&raw mut A).wrapping_sub(Digits::len(&raw mut B)) as i32;
    if diff != 0 {
        return diff;
    }
    let mut i = Digits::len(&raw mut A).wrapping_sub(1) as i32;
    while i >= 0 && Digits::op_index(&raw mut A, i as u32) == Digits::op_index(&raw mut B, i as u32) {
        i = i.wrapping_sub(1);
    }
    if i < 0 {
        return 0;
    }
    if Digits::op_index(&raw mut A, i as u32) > Digits::op_index(&raw mut B, i as u32) { 1 } else { -1 }
}

// These are the operations that this library supports.
// The signatures follow the convention:
//
//   void Operation(RWDigits results, Digits inputs);
//
// You must preallocate the result; use the respective {OperationResultLength}
// function to determine its minimum required length. The actual result may
// be smaller, so you should call result.Normalize() on the result.
//
// The operations are divided into two groups: "fast" (O(n) with small
// coefficient) operations are exposed directly as free functions, "slow"
// operations are split into a free function handling simple cases and
// a method on a {Processor} object for larger cases, which provides
// support for interrupting execution via the {Platform}'s {InterruptRequested}
// mechanism when it takes too long. These functions return a {Status} value.

/// Returns r such that r < 0 if A < B; r > 0 if A > B; r == 0 if A == B.
#[inline]
pub unsafe fn Compare(mut A: Digits, mut B: Digits) -> i32 {
    Digits::Normalize(&raw mut A);
    Digits::Normalize(&raw mut B);
    CompareNoNormalize(A, B)
}

// Z := X + Y. Returns Z's top digit.
#[inline(always)]
pub unsafe fn Add_Digits(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    let (X, Y) = if X.len_ < Y.len_ { (Y, X) } else { (X, Y) };
    let (z, x) = (at(Z.base.digits_), at(X.digits_));
    let (xn, yn, zn) = (X.len_ as usize, Y.len_ as usize, Z.base.len_ as usize);
    let (mut carry, mut top) = add_digits(z, x, at(Y.digits_), yn);
    let mut i = yn;
    while i < xn {
        (top, carry) = get(x, i).overflowing_add(carry as usize);
        set(z, i, top);
        i = i.wrapping_add(1);
    }
    if i < zn {
        top = carry as usize;
        set(z, i, top);
        top = clear_rest(z, i.wrapping_add(1), zn, top);
    }
    top
}

// Z := X - Y, where X is not less. Returns Z's top digit.
#[inline(always)]
pub unsafe fn Subtract_Digits(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    let (z, x) = (at(Z.base.digits_), at(X.digits_));
    let (xn, yn) = (X.len_ as usize, Y.len_ as usize);
    let (mut borrow, mut top) = subtract_digits(z, x, at(Y.digits_), yn);
    let mut i = yn;
    while i < xn {
        (top, borrow) = get(x, i).overflowing_sub(borrow as usize);
        set(z, i, top);
        i = i.wrapping_add(1);
    }
    clear_rest(z, xn, Z.base.len_ as usize, top)
}

#[inline]
pub unsafe fn SubtractWithNormalization(Z: RWDigits, mut X: Digits, mut Y: Digits) {
    Digits::Normalize(&raw mut X);
    Digits::Normalize(&raw mut Y);
    Subtract_Digits(Z, X, Y);
}

/// Addition of signed integers. Returns true if the result is negative.
#[inline]
pub unsafe fn AddSigned(Z: RWDigits, mut X: Digits, x_negative: bool, mut Y: Digits, y_negative: bool) -> bool {
    if x_negative == y_negative {
        Add_Digits(Z, X, Y);
        return x_negative;
    }
    Digits::Normalize(&raw mut X);
    Digits::Normalize(&raw mut Y);
    if CompareNoNormalize(X, Y) >= 0 {
        Subtract_Digits(Z, X, Y);
        return x_negative;
    }
    Subtract_Digits(Z, Y, X);
    !x_negative
}

/// Subtraction of signed integers. Returns true if the result is negative.
#[inline]
pub unsafe fn SubtractSigned(Z: RWDigits, mut X: Digits, x_negative: bool, mut Y: Digits, y_negative: bool) -> bool {
    if x_negative != y_negative {
        Add_Digits(Z, X, Y);
        return x_negative;
    }
    Digits::Normalize(&raw mut X);
    Digits::Normalize(&raw mut Y);
    if CompareNoNormalize(X, Y) >= 0 {
        Subtract_Digits(Z, X, Y);
        return x_negative;
    }
    Subtract_Digits(Z, Y, X);
    !x_negative
}

/// Z := X + 1
#[inline]
pub unsafe fn AddOne(mut Z: RWDigits, mut X: Digits) {
    let mut carry: usize = 1;
    let mut i: u32 = 0;
    while carry > 0 && i < Digits::len(&raw mut X) {
        let a_1 = digit_add2(Digits::op_index(&raw mut X, i), carry, &raw mut carry);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    if carry > 0 {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), carry);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut X) {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

/// Z := X - 1
#[inline]
pub unsafe fn SubtractOne(mut Z: RWDigits, mut X: Digits) {
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while borrow > 0 {
        let a_1 = digit_sub(Digits::op_index(&raw mut X, i), borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut X) {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

/// X += y.
#[inline]
pub unsafe fn Add(mut X: RWDigits, y: usize) {
    let mut carry = y;
    let mut i: u32 = 0;
    loop {
        let a_1 = digit_add2(
            RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut X, i)),
            carry,
            &raw mut carry,
        );
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut X, i), a_1);
        i = i.wrapping_add(1);
        if carry == 0 {
            break;
        }
    }
}

/// X -= y.
#[inline]
pub unsafe fn Subtract(mut X: RWDigits, y: usize) {
    let mut borrow = y;
    let mut i: u32 = 0;
    loop {
        let a_1 = digit_sub(
            RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut X, i)),
            borrow,
            &raw mut borrow,
        );
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut X, i), a_1);
        i = i.wrapping_add(1);
        if borrow == 0 {
            break;
        }
    }
}

// Z += X. Returns the "carry" (0 or 1) after adding all of X's digits.
#[inline]
pub unsafe fn InplaceAddAndReturnCarry(Z: RWDigits, X: Digits) -> usize {
    add_digits(at(Z.base.digits_), at(Z.base.digits_), at(X.digits_), X.len_ as usize).0 as usize
}

// Z -= X. Returns the "borrow" (0 or 1) after subtracting all of X's digits.
#[inline]
pub unsafe fn InplaceSubAndReturnBorrow(Z: RWDigits, X: Digits) -> usize {
    subtract_digits(at(Z.base.digits_), at(Z.base.digits_), at(X.digits_), X.len_ as usize).0 as usize
}

// These add exactly Y's digits to the matching digits in X, storing the
// result in (part of) Z, and return the carry/borrow.
#[inline]
pub unsafe fn AddAndReturnCarry(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    add_digits(at(Z.base.digits_), at(X.digits_), at(Y.digits_), Y.len_ as usize).0 as usize
}

#[inline]
pub unsafe fn SubtractAndReturnBorrow(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    subtract_digits(at(Z.base.digits_), at(X.digits_), at(Y.digits_), Y.len_ as usize).0 as usize
}

// Z := X * y, where y is a single digit. Returns Z's top digit.
#[inline]
pub unsafe fn MultiplySingle(Z: RWDigits, X: Digits, y: usize) -> usize {
    let (z, n) = (at(Z.base.digits_), X.len_ as usize);
    let top = multiply_by_1::<false>(z, at(X.digits_), n, y);
    clear_rest(z, n.wrapping_add(1), Z.base.len_ as usize, top)
}

// Z := X * Y. Returns Z's top digit. Takes the digits of Y in blocks of four: what is left over of the sum are four digits then, which stay in registers.
#[inline]
pub unsafe fn MultiplySchoolbook(Z: RWDigits, X: Digits, Y: Digits) -> usize {
    let (z, x, y) = (at(Z.base.digits_), at(X.digits_), at(Y.digits_));
    let (xn, yn) = (X.len_ as usize, Y.len_ as usize);
    let top = if xn == 4 && yn == 4 {
        multiply_4_by_4(z, x, y)
    } else if yn >= 2 {
        multiply_blocks(z, x, xn, y, yn)
    } else if yn == 1 {
        multiply_by_1::<false>(z, x, xn, get(y, 0))
    } else {
        0
    };
    let used = if yn == 0 { 0 } else { xn.wrapping_add(yn) };
    clear_rest(z, used, Z.base.len_ as usize, top)
}

// For the needs of {CachedMod}, computes product digits in columns
// [start_position, X.len() + Y.len()). Lower columns are skipped, so
// inbound carries are dropped and the result is approximate: the
// accumulated error is bounded by 2 * B^(start_position + 1).
#[inline(always)]
pub unsafe fn MultiplySpecialHigh(Z: RWDigits, X: Digits, Y: Digits, start_position: u32) {
    let (z, xn, yn) = (at(Z.base.digits_), X.len_ as usize, Y.len_ as usize);
    let end = xn.wrapping_add(yn).wrapping_sub(1);
    let top = multiply_columns(z, at(X.digits_), xn, at(Y.digits_), yn, start_position as usize, end);
    set(z, end, top);
}

// For the needs of {CachedMod}, computes only the low Z.len() digits of X*Y.
#[inline(always)]
pub unsafe fn MultiplySpecialLow(Z: RWDigits, X: Digits, Y: Digits) {
    multiply_columns(
        at(Z.base.digits_),
        at(X.digits_),
        X.len_ as usize,
        at(Y.digits_),
        Y.len_ as usize,
        0,
        Z.base.len_ as usize,
    );
}

// "Small" variants of "slow" operations. They return a pair: if they handled
// the given input, <true, Z[Z.len()-1]>; otherwise <false, undefined>.

/// Z := X * Y
#[inline]
pub unsafe fn MultiplySmall(Z: *mut RWDigits, X: *mut Digits, Y: *mut Digits) -> pair<bool, usize> {
    if Digits::len(X) == 0 || Digits::len(Y) == 0 {
        RWDigits::Clear(Z);
        return pair::<bool, usize>::__Cr_new_T_i32_ref_155_2f429(true, 0);
    }
    if Digits::len(X) < Digits::len(Y) {
        swap_Digits(X, Y);
    }
    if Digits::len(Y) == 1 {
        let top = MultiplySingle(*Z, *X, Digits::op_index(Y, 0));
        return pair::<bool, usize>::__Cr_new_T_T_155_a811d(true, top);
    }
    if Digits::len(Y) >= kKaratsubaThreshold {
        return pair::<bool, usize>::__Cr_new_T_i32_ref_155_2f429(false, 0);
    }
    let top = MultiplySchoolbook(*Z, *X, *Y);
    pair::<bool, usize>::__Cr_new_T_T_155_a811d(true, top)
}

/// Computes Q(uotient) and remainder for A/b, such that
/// Q = (A - remainder) / b, with 0 <= remainder < b.
/// Returns Q's top digit.
/// Q may be the same as A for an in-place division.
#[inline]
pub unsafe fn DivideSingle(mut Q: RWDigits, remainder: *mut usize, mut A: Digits, b: usize) -> usize {
    let mut rem: usize = 0;
    let length = Digits::len(&raw mut A);
    let mut top: usize;
    if Digits::op_index(&raw mut A, length.wrapping_sub(1)) >= b {
        let mut i = length.wrapping_sub(1);
        top = digit_div(rem, Digits::op_index(&raw mut A, i), b, &raw mut rem);
        let a_1 = top;
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Q, i), a_1);
        while {
            let v_2 = i;
            i = v_2.wrapping_sub(1);
            v_2
        } > 0
        {
            let a_3 = digit_div(rem, Digits::op_index(&raw mut A, i), b, &raw mut rem);
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Q, i), a_3);
        }
        let mut j = length;
        while j < Digits::len(&raw mut Q.base) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Q, j), {
                top = 0;
                0
            });
            j = j.wrapping_add(1);
        }
    } else {
        rem = Digits::op_index(&raw mut A, length.wrapping_sub(1));
        top = 0;
        let mut i = length.wrapping_sub(2);
        if i >= 0 {
            top = digit_div(rem, Digits::op_index(&raw mut A, i), b, &raw mut rem);
            let a_4 = top;
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Q, i), a_4);
            while {
                let v_5 = i;
                i = v_5.wrapping_sub(1);
                v_5
            } > 0
            {
                let a_6 = digit_div(rem, Digits::op_index(&raw mut A, i), b, &raw mut rem);
                RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Q, i), a_6);
            }
        }
        let mut j = length.wrapping_sub(1);
        while j < Digits::len(&raw mut Q.base) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Q, j), {
                top = 0;
                0
            });
            j = j.wrapping_add(1);
        }
    }
    *remainder = rem;
    top
}

#[inline]
pub unsafe fn ModSingle(mut A: Digits, b: usize) -> usize {
    let mut rem: usize = 0;
    let length = Digits::len(&raw mut A);
    if Digits::op_index(&raw mut A, length.wrapping_sub(1)) >= b {
        let mut i = length;
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            digit_div(rem, Digits::op_index(&raw mut A, i), b, &raw mut rem);
        }
    } else {
        rem = Digits::op_index(&raw mut A, length.wrapping_sub(1));
        let mut i = length.wrapping_sub(1);
        while {
            let v_2 = i;
            i = v_2.wrapping_sub(1);
            v_2
        } > 0
        {
            digit_div(rem, Digits::op_index(&raw mut A, i), b, &raw mut rem);
        }
    }
    rem
}

/// Q := A / B
#[inline]
pub unsafe fn DivideSmall(Q: *mut RWDigits, A: Digits, B: *mut Digits) -> pair<bool, usize> {
    let cmp = CompareNoNormalize(A, *B);
    if cmp < 0 {
        RWDigits::Clear(Q);
        return pair::<bool, usize>::__Cr_new_T_i32_ref_155_2f429(true, 0);
    }
    if cmp == 0 {
        let mut top: usize = 1;
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(Q, 0), 1);
        let mut i: u32 = 1;
        while i < Digits::len(Q as *mut Digits) {
            top = 0;
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(Q, i), 0);
            i = i.wrapping_add(1);
        }
        return pair::<bool, usize>::__Cr_new_T_T_155_a811d(true, top);
    }
    if Digits::len(B) == 1 {
        let mut remainder: usize = 0;
        let mut top = DivideSingle(*Q, &raw mut remainder, A, Digits::op_index(B, 0));
        return pair::<bool, usize>::__Cr_new_T_T_155_a811d(true, top);
    }
    pair::<bool, usize>::__Cr_new_T_i32_ref_155_2f429(false, 0)
}

/// R := A % B
#[inline]
pub unsafe fn ModuloSmall(R: *mut RWDigits, A: *mut Digits, B: *mut Digits) -> pair<bool, usize> {
    let cmp = CompareNoNormalize(*A, *B);
    if cmp < 0 {
        let mut top: usize = 0;
        let mut i: u32 = 0;
        while i < Digits::len(A) {
            top = Digits::op_index(A, i);
            let a_1 = top;
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(R, i), a_1);
            i = i.wrapping_add(1);
        }
        let mut i = Digits::len(A);
        while i < Digits::len(R as *mut Digits) {
            top = 0;
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(R, i), 0);
            i = i.wrapping_add(1);
        }
        return pair::<bool, usize>::__Cr_new_T_T_155_a811d(true, top);
    }
    if cmp == 0 {
        RWDigits::Clear(R);
        return pair::<bool, usize>::__Cr_new_T_i32_ref_155_2f429(true, 0);
    }
    if Digits::len(B) == 1 {
        let mut top = ModSingle(*A, Digits::op_index(B, 0));
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(R, 0), top);
        let mut i: u32 = 1;
        while i < Digits::len(R as *mut Digits) {
            top = 0;
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(R, i), 0);
            i = i.wrapping_add(1);
        }
        return pair::<bool, usize>::__Cr_new_T_T_155_a811d(true, top);
    }
    pair::<bool, usize>::__Cr_new_T_i32_ref_155_2f429(false, 0)
}

impl Processor {
    /// Crandall reduction, used by {CachedMod} when the cached divisor is close
    /// enough to a power of the digit base for {c} to be armed.
    #[inline(always)]
    pub unsafe fn CachedModFold(this: *mut Self, R: *mut RWDigits, A: *mut Digits, c: usize) -> usize {
        let B = *Self::GetCachedDivisor(this);
        let (r, a, b) = (at((*R).base.digits_), at((*A).digits_), at(B.digits_));
        // A is always at least n digits: the only caller is {BigIntModulusImpl},
        // which returns early when |x| < |y|.
        let (n, a_len) = (B.len_ as usize, (*A).len_ as usize);
        let mut over = if n == 4 && a_len & 3 == 0 {
            fold_4_digits(r, a, a_len == 8, b, c)
        } else {
            fold_digits(r, a, a_len, n, c)
        };
        while over != 0 || !less(r, b, n) {
            over = over.wrapping_sub(subtract_digits(r, r, b, n).0 as usize);
        }
        get(r, n.wrapping_sub(1))
    }

    #[inline(always)]
    pub unsafe fn CachedMod(this: *mut Self, R: *mut RWDigits, A: *mut Digits) -> usize {
        let c = Self::GetCachedModFoldFactor(this);
        if c != 0 {
            // A fold-armed divisor leaves {cached_inverse_} allocated but stale; this
            // path never reads it.
            return Self::CachedModFold(this, R, A, c);
        }
        let B = Self::GetCachedDivisor(this);
        let inv = Self::GetCachedInverse(this);
        let n = Digits::len(B);
        let scratch_space = Digits::len(A).wrapping_add(Digits::len(inv));
        // We rely on {CachedMod_MakeInverse} having allocated the scratch space,
        // and on that scratch space being big enough for our needs:
        // Since A.len() <= 2*n and inv.len == n+1, scratch_space == 3n + 1,
        // and {n} is capped by the max cached divisor size.
        const { assert!(Self::kSmallScratchSize >= Self::kMaxCachedModDivisorSize * 3 + 1) };
        let mut scratch = Self::GetSmallScratch_NoCheck(this);
        RWDigits::set_len(&raw mut scratch, scratch_space);
        // Perform multiplication with inverse to get an estimated quotient.
        // Q lives at offset 2n; only columns [2n - 2, ...) are needed to
        // recover it. The two skipped columns of carry leave Q at most 1
        // below the true quotient; the correction loop further down recovers
        // the off-by-one.
        let start_position: u32 = 2u32.wrapping_mul(n).wrapping_sub(2);
        if Digits::len(A) >= Digits::len(inv) {
            MultiplySpecialHigh(scratch, *A, *inv, start_position);
        } else {
            MultiplySpecialHigh(scratch, *inv, *A, start_position);
        }
        let Q = RWDigits::op_add(&raw mut scratch, 2u32.wrapping_mul(n)).base;
        // Perform correction.
        // We don't need to compute the high part of the product because it's
        // identical to A's high part anyway.
        // The length of Q is at least 1 and at most n + 1. The length of B is n.
        let mut product_low = RWDigits::new_RWDigits(scratch, 0, n.wrapping_add(1));
        MultiplySpecialLow(product_low, *B, Q);
        let borrow = SubtractAndReturnBorrow(*R, *A, Digits::new_Digits(product_low.base, 0, n));
        let An: usize = if Digits::len(A) > n { Digits::op_index(A, n) } else { 0 };
        let mut r_high = An
            .wrapping_sub(RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(&raw mut product_low, n)))
            .wrapping_sub(borrow);
        if (r_high & (1 << (kDigitBits - 1))) != 0 {
            loop {
                r_high = r_high.wrapping_add(InplaceAddAndReturnCarry(*R, *B));
                if r_high == 0 {
                    break;
                }
            }
        } else {
            while r_high != 0 || GreaterThanOrEqual((*R).base, *B) {
                r_high = r_high.wrapping_sub(InplaceSubAndReturnBorrow(*R, *B));
            }
        }
        RWDigits_WritableDigitReference::to_usize(&mut RWDigits::op_index(R, n.wrapping_sub(1)))
    }
}

#[inline]
pub unsafe fn DivideResultLength(mut A: Digits, mut B: Digits) -> u32 {
    // The Barrett division algorithm needs one extra digit for temporary use.
    let kBarrettExtraScratch = if Digits::len(&raw mut B) >= kBarrettThreshold { 1i32 } else { 0i32 } as u32;
    Digits::len(&raw mut A).wrapping_sub(Digits::len(&raw mut B)).wrapping_add(1).wrapping_add(kBarrettExtraScratch)
}

/// The bitwise operations assume that negative BigInts are represented as
/// sign+magnitude. Their behavior depends on the sign of the inputs: negative
/// inputs perform an implicit conversion to two's complement representation.
/// Z := X & Y
#[inline]
pub unsafe fn BitwiseAnd_PosPos(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    let pairs = Digits::len(&raw mut X).min(Digits::len(&raw mut Y));
    let mut i: u32 = 0;
    while i < pairs {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i) & Digits::op_index(&raw mut Y, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

/// Call this for a BigInt x = (magnitude=X, negative=true).
#[inline]
pub unsafe fn BitwiseAnd_NegNeg(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    // (-x) & (-y) == ~(x-1) & ~(y-1)
    //             == ~((x-1) | (y-1))
    //             == -(((x-1) | (y-1)) + 1)
    let pairs = Digits::len(&raw mut X).min(Digits::len(&raw mut Y));
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a_1 = digit_sub(Digits::op_index(&raw mut X, i), x_borrow, &raw mut x_borrow)
            | digit_sub(Digits::op_index(&raw mut Y, i), y_borrow, &raw mut y_borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < Digits::len(&raw mut X) {
        let a_2 = digit_sub(Digits::op_index(&raw mut X, i), x_borrow, &raw mut x_borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_2);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Y) {
        let a_3 = digit_sub(Digits::op_index(&raw mut Y, i), y_borrow, &raw mut y_borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_3);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
    Add(Z, 1);
}

/// Positive X, negative Y. Callers must swap arguments as needed.
#[inline]
pub unsafe fn BitwiseAnd_PosNeg(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    // x & (-y) == x & ~(y-1)
    let pairs = Digits::len(&raw mut X).min(Digits::len(&raw mut Y));
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a_1 =
            Digits::op_index(&raw mut X, i) & !digit_sub(Digits::op_index(&raw mut Y, i), borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut X) {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

#[inline]
pub unsafe fn BitwiseOr_PosPos(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    let pairs = Digits::len(&raw mut X).min(Digits::len(&raw mut Y));
    let mut i: u32 = 0;
    while i < pairs {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i) | Digits::op_index(&raw mut Y, i),
        );
        i = i.wrapping_add(1);
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < Digits::len(&raw mut X) {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Y) {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut Y, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

#[inline]
pub unsafe fn BitwiseOr_NegNeg(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    // (-x) | (-y) == ~(x-1) | ~(y-1)
    //             == ~((x-1) & (y-1))
    //             == -(((x-1) & (y-1)) + 1)
    let pairs = Digits::len(&raw mut X).min(Digits::len(&raw mut Y));
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a_1 = digit_sub(Digits::op_index(&raw mut X, i), x_borrow, &raw mut x_borrow)
            & digit_sub(Digits::op_index(&raw mut Y, i), y_borrow, &raw mut y_borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    // Any leftover borrows don't matter, the '&' would drop them anyway.
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
    Add(Z, 1);
}

#[inline]
pub unsafe fn BitwiseOr_PosNeg(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    // x | (-y) == x | ~(y-1) == ~((y-1) &~ x) == -(((y-1) &~ x) + 1)
    let pairs = Digits::len(&raw mut X).min(Digits::len(&raw mut Y));
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a_1 =
            digit_sub(Digits::op_index(&raw mut Y, i), borrow, &raw mut borrow) & !Digits::op_index(&raw mut X, i);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Y) {
        let a_2 = digit_sub(Digits::op_index(&raw mut Y, i), borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_2);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
    Add(Z, 1);
}

#[inline]
pub unsafe fn BitwiseXor_PosPos(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    let mut pairs = Digits::len(&raw mut X);
    if Digits::len(&raw mut Y) < Digits::len(&raw mut X) {
        swap_Digits(&raw mut X, &raw mut Y);
        pairs = Digits::len(&raw mut X);
    }
    let mut i: u32 = 0;
    while i < pairs {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i) ^ Digits::op_index(&raw mut Y, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Y) {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut Y, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

#[inline]
pub unsafe fn BitwiseXor_NegNeg(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    // (-x) ^ (-y) == ~(x-1) ^ ~(y-1) == (x-1) ^ (y-1)
    let pairs = Digits::len(&raw mut X).min(Digits::len(&raw mut Y));
    let mut x_borrow: usize = 1;
    let mut y_borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a_1 = digit_sub(Digits::op_index(&raw mut X, i), x_borrow, &raw mut x_borrow)
            ^ digit_sub(Digits::op_index(&raw mut Y, i), y_borrow, &raw mut y_borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < Digits::len(&raw mut X) {
        let a_2 = digit_sub(Digits::op_index(&raw mut X, i), x_borrow, &raw mut x_borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_2);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Y) {
        let a_3 = digit_sub(Digits::op_index(&raw mut Y, i), y_borrow, &raw mut y_borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_3);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
}

#[inline]
pub unsafe fn BitwiseXor_PosNeg(mut Z: RWDigits, mut X: Digits, mut Y: Digits) {
    // x ^ (-y) == x ^ ~(y-1) == ~(x ^ (y-1)) == -((x ^ (y-1)) + 1)
    let pairs = Digits::len(&raw mut X).min(Digits::len(&raw mut Y));
    let mut borrow: usize = 1;
    let mut i: u32 = 0;
    while i < pairs {
        let a_1 = Digits::op_index(&raw mut X, i) ^ digit_sub(Digits::op_index(&raw mut Y, i), borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    // (At least) one of the next two loops will perform zero iterations:
    while i < Digits::len(&raw mut X) {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i),
        );
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Y) {
        let a_2 = digit_sub(Digits::op_index(&raw mut Y, i), borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_2);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
    Add(Z, 1);
}

#[inline]
pub unsafe fn LeftShift(mut Z: RWDigits, mut X: Digits, shift: usize) {
    let digit_shift = (shift / kDigitBits as usize) as u32;
    let bits_shift = (shift % kDigitBits as usize) as i32;
    let mut i: u32 = 0;
    while i < digit_shift {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
    if bits_shift == 0 {
        while i < Digits::len(&raw mut X).wrapping_add(digit_shift) {
            RWDigits_WritableDigitReference::op_assign(
                &mut RWDigits::op_index(&raw mut Z, i),
                Digits::op_index(&raw mut X, i.wrapping_sub(digit_shift)),
            );
            i = i.wrapping_add(1);
        }
        while i < Digits::len(&raw mut Z.base) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
            i = i.wrapping_add(1);
        }
    } else {
        let mut carry: usize = 0;
        while i < Digits::len(&raw mut X).wrapping_add(digit_shift) {
            let d = Digits::op_index(&raw mut X, i.wrapping_sub(digit_shift));
            RWDigits_WritableDigitReference::op_assign(
                &mut RWDigits::op_index(&raw mut Z, i),
                d.wrapping_shl(bits_shift as u32) | carry,
            );
            carry = d.wrapping_shr(kDigitBits.wrapping_sub(bits_shift) as u32);
            i = i.wrapping_add(1);
        }
        if carry != 0 {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), carry);
            i = i.wrapping_add(1);
        }
        while i < Digits::len(&raw mut Z.base) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
            i = i.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn RightShift(mut Z: RWDigits, mut X: Digits, shift: usize, state: *const RightShiftState) {
    let digit_shift = (shift / kDigitBits as usize) as u32;
    let bits_shift = (shift % kDigitBits as usize) as i32;
    let mut i: u32 = 0;
    if bits_shift == 0 {
        while i < Digits::len(&raw mut X).wrapping_sub(digit_shift) {
            RWDigits_WritableDigitReference::op_assign(
                &mut RWDigits::op_index(&raw mut Z, i),
                Digits::op_index(&raw mut X, i.wrapping_add(digit_shift)),
            );
            i = i.wrapping_add(1);
        }
    } else {
        let mut carry = Digits::op_index(&raw mut X, digit_shift).wrapping_shr(bits_shift as u32);
        while i < Digits::len(&raw mut X).wrapping_sub(digit_shift).wrapping_sub(1) {
            let d = Digits::op_index(&raw mut X, i.wrapping_add(digit_shift).wrapping_add(1));
            RWDigits_WritableDigitReference::op_assign(
                &mut RWDigits::op_index(&raw mut Z, i),
                d.wrapping_shl(kDigitBits.wrapping_sub(bits_shift) as u32) | carry,
            );
            carry = d.wrapping_shr(bits_shift as u32);
            i = i.wrapping_add(1);
        }
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), carry);
        i = i.wrapping_add(1);
    }
    while i < Digits::len(&raw mut Z.base) {
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
        i = i.wrapping_add(1);
    }
    if (*state).must_round_down {
        // Rounding down (a negative value) means adding one to
        // its absolute value. This cannot overflow.
        Add(Z, 1);
    }
}

#[inline]
pub unsafe fn RightShift_ResultLength(mut X: Digits, x_sign: bool, shift: usize, state: *mut RightShiftState) -> u32 {
    let digit_shift = (shift / kDigitBits as usize) as u32;
    let bits_shift = (shift % kDigitBits as usize) as i32;
    if Digits::len(&raw mut X) <= digit_shift {
        return 0;
    }
    let mut result_length = Digits::len(&raw mut X).wrapping_sub(digit_shift);
    // For negative numbers, round down if any bit was shifted out (so that e.g.
    // -5n >> 1n == -3n and not -2n). Check now whether this will happen and
    // whether it can cause overflow into a new digit.
    let mut must_round_down = false;
    if x_sign {
        let mask: usize = 1usize.wrapping_shl(bits_shift as u32).wrapping_sub(1);
        if (Digits::op_index(&raw mut X, digit_shift) & mask) != 0 {
            must_round_down = true;
        } else {
            for i in 0..digit_shift {
                if Digits::op_index(&raw mut X, i) != 0 {
                    must_round_down = true;
                    break;
                }
            }
        }
    }
    // If bits_shift is non-zero, it frees up bits, preventing overflow.
    if must_round_down && bits_shift == 0 {
        // Overflow cannot happen if the most significant digit has unset bits.
        let rounding_can_overflow = digit_ismax(Digits::msd(&raw mut X));
        if rounding_can_overflow {
            result_length = result_length.wrapping_add(1);
        }
    }
    if !state.is_null() {
        (*state).must_round_down = must_round_down;
    }
    result_length
}

/// Z := (least significant n bits of X).
#[inline]
pub unsafe fn TruncateToNBits(mut Z: RWDigits, mut X: Digits, n: u32) {
    let digits = (n.wrapping_sub(1) / kDigitBits as u32).wrapping_add(1);
    let bits = (n % kDigitBits as u32) as i32;
    // Copy all digits except the MSD.
    let last = digits.wrapping_sub(1);
    for i in 0..last {
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, i),
            Digits::op_index(&raw mut X, i),
        );
    }
    // The MSD might contain extra bits that we don't want.
    let mut msd = Digits::op_index(&raw mut X, last);
    if bits != 0 {
        let drop_ = kDigitBits.wrapping_sub(bits);
        msd = msd.wrapping_shl(drop_ as u32).wrapping_shr(drop_ as u32);
    }
    RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, last), msd);
}

/// Z := 2**n - (least significant n bits of X).
#[inline]
pub unsafe fn TruncateAndSubFromPowerOfTwo(mut Z: RWDigits, mut X: Digits, n: u32) {
    let digits = (n.wrapping_sub(1) / kDigitBits as u32).wrapping_add(1);
    let bits = (n % kDigitBits as u32) as i32;
    // Process all digits except the MSD. Take X's digits, then simulate leading
    // zeroes.
    let last = digits.wrapping_sub(1);
    let have_x = last.min(Digits::len(&raw mut X));
    let mut borrow: usize = 0;
    let mut i: u32 = 0;
    while i < have_x {
        let a_1 = digit_sub2(0, Digits::op_index(&raw mut X, i), borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
        i = i.wrapping_add(1);
    }
    while i < last {
        let a_2 = digit_sub(0, borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_2);
        i = i.wrapping_add(1);
    }
    // The MSD might contain extra bits that we don't want.
    let mut msd: usize = if last < Digits::len(&raw mut X) { Digits::op_index(&raw mut X, last) } else { 0 };
    if bits == 0 {
        let a_3 = digit_sub2(0, msd, borrow, &raw mut borrow);
        RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, last), a_3);
    } else {
        let drop_ = kDigitBits.wrapping_sub(bits);
        msd = msd.wrapping_shl(drop_ as u32).wrapping_shr(drop_ as u32);
        let minuend_msd: usize = 1usize.wrapping_shl(bits as u32);
        let result_msd = digit_sub2(minuend_msd, msd, borrow, &raw mut borrow);
        // If all subtracted bits were zero, we have to get rid of the
        // materialized minuend_msd again.
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, last),
            result_msd & minuend_msd.wrapping_sub(1),
        );
    }
}

/// Z := (least significant n bits of X, interpreted as a signed n-bit integer).
/// Returns true if the result is negative; Z will hold the absolute value.
#[inline]
pub unsafe fn AsIntN(Z: RWDigits, mut X: Digits, x_negative: bool, n: u32) -> bool {
    let needed_digits = (n.wrapping_sub(1) / kDigitBits as u32).wrapping_add(1);
    let top_digit = Digits::op_index(&raw mut X, needed_digits.wrapping_sub(1));
    let compare_digit: usize = 1usize.wrapping_shl(n.wrapping_sub(1) % kDigitBits as u32);
    // The canonical algorithm would be: convert negative numbers to two's
    // complement representation, truncate, convert back to sign+magnitude. To
    // avoid the conversions, we predict what the result would be:
    // When the (n-1)th bit is not set:
    //  - truncate the absolute value
    //  - preserve the sign.
    // When the (n-1)th bit is set:
    //  - subtract the truncated absolute value from 2**n to simulate two's
    //    complement representation
    //  - flip the sign, unless it's the special case where the input is negative
    //    and the result is the minimum n-bit integer. E.g. asIntN(3, -12) => -4.
    let has_bit = (top_digit & compare_digit) == compare_digit;
    if !has_bit {
        TruncateToNBits(Z, X, n);
        return x_negative;
    }
    TruncateAndSubFromPowerOfTwo(Z, X, n);
    if !x_negative {
        // Result is negative.
        return true;
    }
    // Scan for the special case (see above): if all bits below the (n-1)th
    // digit are zero, the result is negative.
    if (top_digit & compare_digit.wrapping_sub(1)) != 0 {
        return false;
    }
    let mut i = needed_digits.wrapping_sub(2) as i32;
    while i >= 0 {
        if Digits::op_index(&raw mut X, i as u32) != 0 {
            return false;
        }
        i = i.wrapping_sub(1);
    }
    true
}

/// Returns -1 if this "asIntN" operation would be a no-op.
/// Returns -1 when the operation would return X unchanged.
#[inline]
pub unsafe fn AsIntNResultLength(mut X: Digits, x_negative: bool, n: u32) -> i32 {
    let needed_digits = (n.wrapping_sub(1) / kDigitBits as u32).wrapping_add(1);
    // Generally: decide based on number of digits, and bits in the top digit.
    if Digits::len(&raw mut X) < needed_digits {
        return -1;
    }
    if Digits::len(&raw mut X) > needed_digits {
        return needed_digits as i32;
    }
    let top_digit = Digits::op_index(&raw mut X, needed_digits.wrapping_sub(1));
    let compare_digit: usize = 1usize.wrapping_shl(n.wrapping_sub(1) % kDigitBits as u32);
    if top_digit < compare_digit {
        return -1;
    }
    if top_digit > compare_digit {
        return needed_digits as i32;
    }
    // Special case: if X == -2**(n-1), truncation is a no-op.
    if !x_negative {
        return needed_digits as i32;
    }
    let mut i = needed_digits.wrapping_sub(2) as i32;
    while i >= 0 {
        if Digits::op_index(&raw mut X, i as u32) != 0 {
            return needed_digits as i32;
        }
        i = i.wrapping_sub(1);
    }
    -1
}

/// Returns -1 if this "asUintN" operation would be a no-op.
/// Returns -1 when the operation would return X unchanged.
#[inline]
pub unsafe fn AsUintN_Pos_ResultLength(mut X: Digits, n: u32) -> i32 {
    let needed_digits = (n.wrapping_sub(1) / kDigitBits as u32).wrapping_add(1);
    if Digits::len(&raw mut X) < needed_digits {
        return -1;
    }
    if Digits::len(&raw mut X) > needed_digits {
        return needed_digits as i32;
    }
    let bits_in_top_digit = (n % kDigitBits as u32) as i32;
    if bits_in_top_digit == 0 {
        return -1;
    }
    let top_digit = Digits::op_index(&raw mut X, needed_digits.wrapping_sub(1));
    if top_digit.wrapping_shr(bits_in_top_digit as u32) == 0 {
        return -1;
    }
    needed_digits as i32
}

/// Z := (least significant n bits of X).
#[inline]
pub unsafe fn AsUintN_Pos(Z: RWDigits, X: Digits, n: u32) { TruncateToNBits(Z, X, n); }

/// Same, but X is the absolute value of a negative BigInt.
#[inline]
pub unsafe fn AsUintN_Neg(Z: RWDigits, X: Digits, n: u32) { TruncateAndSubFromPowerOfTwo(Z, X, n); }

/// The address in a pointer of the translated code, which is a `*mut T` or an `rt::Ptr<T>`.
#[inline(always)]
fn at(digits: impl rt::Pointer<Of = usize>) -> *mut usize { rt::Pointer::address(digits) }

// Digits are only aligned as the object is that they are in, to 4 bytes.
#[inline(always)]
unsafe fn get(digits: *const usize, i: usize) -> usize { digits.add(i).read_unaligned() }

#[inline(always)]
unsafe fn set(digits: *mut usize, i: usize, digit: usize) { digits.add(i).write_unaligned(digit); }

/// `x * y + a`: the low digit and the high one.
#[inline(always)]
fn times(x: usize, y: usize, a: usize) -> (usize, usize) {
    let sum = (x as u128).wrapping_mul(y as u128).wrapping_add(a as u128);
    (sum as usize, (sum >> 64) as usize)
}

/// `x * y + a + b`, which always fits in two digits.
#[inline(always)]
fn times_2(x: usize, y: usize, a: usize, b: usize) -> (usize, usize) {
    let sum = (x as u128).wrapping_mul(y as u128).wrapping_add(a as u128).wrapping_add(b as u128);
    (sum as usize, (sum >> 64) as usize)
}

/// z[..n + 1] = x[..n] * y, and + z[..n] with ADD. Returns the last digit.
#[inline(always)]
unsafe fn multiply_by_1<const ADD: bool>(z: *mut usize, x: *const usize, n: usize, y: usize) -> usize {
    let mut a0: usize = 0;
    let mut i = 0usize;
    while i < n {
        let (low, high) = if ADD { times_2(get(x, i), y, a0, get(z, i)) } else { times(get(x, i), y, a0) };
        set(z, i, low);
        a0 = high;
        i = i.wrapping_add(1);
    }
    set(z, n, a0);
    a0
}

/// The same for the two digits at `y`.
#[inline(always)]
unsafe fn multiply_by_2<const ADD: bool>(z: *mut usize, x: *const usize, n: usize, y: *const usize) -> usize {
    let (mut a0, mut a1): (usize, usize) = (0, 0);
    let mut i = 0usize;
    while i < n {
        let digit = get(x, i);
        let (low, carry) = if ADD { times_2(digit, get(y, 0), a0, get(z, i)) } else { times(digit, get(y, 0), a0) };
        set(z, i, low);
        let (s0, carry) = times_2(digit, get(y, 1), a1, carry);
        a0 = s0;
        a1 = carry;
        i = i.wrapping_add(1);
    }
    set(z, n, a0);
    set(z, n.wrapping_add(1), a1);
    a1
}

/// The same for four.
#[inline(always)]
unsafe fn multiply_by_4<const ADD: bool>(z: *mut usize, x: *const usize, n: usize, y: *const usize) -> usize {
    let (mut a0, mut a1, mut a2, mut a3): (usize, usize, usize, usize) = (0, 0, 0, 0);
    let mut i = 0usize;
    while i < n {
        let digit = get(x, i);
        let (low, carry) = if ADD { times_2(digit, get(y, 0), a0, get(z, i)) } else { times(digit, get(y, 0), a0) };
        set(z, i, low);
        let (s0, carry) = times_2(digit, get(y, 1), a1, carry);
        let (s1, carry) = times_2(digit, get(y, 2), a2, carry);
        let (s2, carry) = times_2(digit, get(y, 3), a3, carry);
        a0 = s0;
        a1 = s1;
        a2 = s2;
        a3 = carry;
        i = i.wrapping_add(1);
    }
    set(z, n, a0);
    set(z, n.wrapping_add(1), a1);
    set(z, n.wrapping_add(2), a2);
    set(z, n.wrapping_add(3), a3);
    a3
}

/// One digit times the four at `y`, on top of what the digits before have left.
#[inline(always)]
unsafe fn row_of_4(
    z: *mut usize,
    a: (usize, usize, usize, usize),
    digit: usize,
    y: *const usize,
) -> (usize, usize, usize, usize) {
    let (low, carry) = times(digit, get(y, 0), a.0);
    set(z, 0, low);
    let (s0, carry) = times_2(digit, get(y, 1), a.1, carry);
    let (s1, carry) = times_2(digit, get(y, 2), a.2, carry);
    let (s2, carry) = times_2(digit, get(y, 3), a.3, carry);
    (s0, s1, s2, carry)
}

/// 256 bits times 256 bits, as cryptography has them.
#[inline(always)]
unsafe fn multiply_4_by_4(z: *mut usize, x: *const usize, y: *const usize) -> usize {
    let digit = get(x, 0);
    let (low, carry) = times(digit, get(y, 0), 0);
    set(z, 0, low);
    let (s0, carry) = times(digit, get(y, 1), carry);
    let (s1, carry) = times(digit, get(y, 2), carry);
    let (s2, carry) = times(digit, get(y, 3), carry);
    let a = row_of_4(z.add(1), (s0, s1, s2, carry), get(x, 1), y);
    let a = row_of_4(z.add(2), a, get(x, 2), y);
    let a = row_of_4(z.add(3), a, get(x, 3), y);
    set(z, 4, a.0);
    set(z, 5, a.1);
    set(z, 6, a.2);
    set(z, 7, a.3);
    a.3
}

unsafe fn multiply_blocks(z: *mut usize, x: *const usize, xn: usize, y: *const usize, yn: usize) -> usize {
    let mut top;
    let mut j;
    if yn >= 4 {
        top = multiply_by_4::<false>(z, x, xn, y);
        j = 4usize;
    } else {
        top = multiply_by_2::<false>(z, x, xn, y);
        j = 2;
    }
    while yn.wrapping_sub(j) >= 4 {
        top = multiply_by_4::<true>(z.add(j), x, xn, y.add(j));
        j = j.wrapping_add(4);
    }
    if yn.wrapping_sub(j) >= 2 {
        top = multiply_by_2::<true>(z.add(j), x, xn, y.add(j));
        j = j.wrapping_add(2);
    }
    if j < yn {
        top = multiply_by_1::<true>(z.add(j), x, xn, get(y, j));
    }
    top
}

#[cold]
#[inline(never)]
unsafe fn clear(z: *mut usize, from: usize, len: usize) {
    for i in from..len {
        set(z, i, 0);
    }
}

/// Sets what `z` has from `from` on to 0, which is nothing most often. Returns the last digit of `z`, which is `top` then.
#[inline(always)]
unsafe fn clear_rest(z: *mut usize, from: usize, len: usize, top: usize) -> usize {
    if from < len {
        clear(z, from, len);
        return 0;
    }
    top
}

/// z[i..i + N] = x[i..i + N] + y[i..i + N] + carry. Returns the carry and the last digit.
#[inline(always)]
unsafe fn add_block<const N: usize>(
    z: *mut usize,
    x: *const usize,
    y: *const usize,
    i: usize,
    carry: bool,
) -> (bool, usize) {
    let mut last = (carry, 0);
    for k in i..i.wrapping_add(N) {
        let (sum, carry) = get(x, k).carrying_add(get(y, k), last.0);
        set(z, k, sum);
        last = (carry, sum);
    }
    last
}

/// The same for a difference.
#[inline(always)]
unsafe fn subtract_block<const N: usize>(
    z: *mut usize,
    x: *const usize,
    y: *const usize,
    i: usize,
    borrow: bool,
) -> (bool, usize) {
    let mut last = (borrow, 0);
    for k in i..i.wrapping_add(N) {
        let (difference, borrow) = get(x, k).borrowing_sub(get(y, k), last.0);
        set(z, k, difference);
        last = (borrow, difference);
    }
    last
}

/// The blocks of {add_digits} after the first one.
#[inline(never)]
unsafe fn add_blocks(z: *mut usize, x: *const usize, y: *const usize, n: usize, first: (bool, usize)) -> (bool, usize) {
    let mut last = first;
    let mut i = 4usize;
    while n.wrapping_sub(i) >= 4 {
        last = add_block::<4>(z, x, y, i, last.0);
        i = i.wrapping_add(4);
    }
    last
}

#[inline(never)]
unsafe fn subtract_blocks(
    z: *mut usize,
    x: *const usize,
    y: *const usize,
    n: usize,
    first: (bool, usize),
) -> (bool, usize) {
    let mut last = first;
    let mut i = 4usize;
    while n.wrapping_sub(i) >= 4 {
        last = subtract_block::<4>(z, x, y, i, last.0);
        i = i.wrapping_add(4);
    }
    last
}

/// z[..n] = x[..n] + y[..n]. Returns the carry and the last digit. In blocks, since the carry stays in the flag only where nothing jumps.
#[inline(always)]
unsafe fn add_digits(z: *mut usize, x: *const usize, y: *const usize, n: usize) -> (bool, usize) {
    let mut last = (false, 0);
    if n >= 4 {
        last = add_block::<4>(z, x, y, 0, false);
        if n >= 8 {
            last = add_blocks(z, x, y, n, last);
        }
    }
    if n & 2 != 0 {
        last = add_block::<2>(z, x, y, n & !3, last.0);
    }
    if n & 1 != 0 {
        last = add_block::<1>(z, x, y, n & !1, last.0);
    }
    last
}

/// z[..n] = x[..n] - y[..n]. Returns the borrow and the last digit.
#[inline(always)]
unsafe fn subtract_digits(z: *mut usize, x: *const usize, y: *const usize, n: usize) -> (bool, usize) {
    let mut last = (false, 0);
    if n >= 4 {
        last = subtract_block::<4>(z, x, y, 0, false);
        if n >= 8 {
            last = subtract_blocks(z, x, y, n, last);
        }
    }
    if n & 2 != 0 {
        last = subtract_block::<2>(z, x, y, n & !3, last.0);
    }
    if n & 1 != 0 {
        last = subtract_block::<1>(z, x, y, n & !1, last.0);
    }
    last
}

/// x[..n] < y[..n]. Most often the last digits say so.
#[inline(always)]
unsafe fn less(x: *const usize, y: *const usize, n: usize) -> bool {
    let mut i = n;
    while i > 0 {
        i = i.wrapping_sub(1);
        let (a, b) = (get(x, i), get(y, i));
        if a != b {
            return a < b;
        }
    }
    false
}

/// z[from..to] = these digits of x * y, without what the ones before them carry. Returns the digit that follows, or what it has so far.
#[inline(always)]
unsafe fn multiply_columns(
    z: *mut usize,
    x: *const usize,
    xn: usize,
    y: *const usize,
    yn: usize,
    from: usize,
    to: usize,
) -> usize {
    let (mut s0, mut s1, mut s2): (usize, usize, usize) = (0, 0, 0);
    let mut i = from;
    while i < to {
        let mut j = if i >= yn { i.wrapping_sub(yn).wrapping_add(1) } else { 0 };
        let last = if i < xn { i } else { xn.wrapping_sub(1) };
        while j <= last {
            let (low, high) = times(get(x, j), get(y, i.wrapping_sub(j)), 0);
            let (sum, carry) = s0.overflowing_add(low);
            s0 = sum;
            let (sum, carry) = s1.carrying_add(high, carry);
            s1 = sum;
            s2 = s2.wrapping_add(carry as usize);
            j = j.wrapping_add(1);
        }
        set(z, i, s0);
        s0 = s1;
        s1 = s2;
        s2 = 0;
        i = i.wrapping_add(1);
    }
    s0
}

/// {CachedModFold} for 256 bits and what is less than 256 or has 512, up to the last subtractions. All digits stay in registers.
/// Returns what is above them.
#[inline(always)]
unsafe fn fold_4_digits(r: *mut usize, a: *const usize, twice: bool, b: *const usize, c: usize) -> usize {
    let (mut r0, mut r1, mut r2, mut r3) = (get(a, 0), get(a, 1), get(a, 2), get(a, 3));
    let mut over = false;
    if twice {
        let (s0, carry) = times(get(a, 4), c, r0);
        let (s1, carry) = times_2(get(a, 5), c, r1, carry);
        let (s2, carry) = times_2(get(a, 6), c, r2, carry);
        let (s3, carry) = times_2(get(a, 7), c, r3, carry);
        let (low, high) = times(carry, c, 0);
        let (s0, carry) = s0.overflowing_add(low);
        let (s1, carry) = s1.carrying_add(high, carry);
        let (s2, carry) = s2.carrying_add(0, carry);
        let (s3, carry) = s3.carrying_add(0, carry);
        (r0, r1, r2, r3, over) = (s0, s1, s2, s3, carry);
    }
    // For 2^255 - 19 and the like it is as likely as not that this has to be done, so it takes no branch. (Of `select_unpredictable` Rattle makes one when there are several.)
    let (d0, borrow) = r0.overflowing_sub(get(b, 0));
    let (d1, borrow) = r1.borrowing_sub(get(b, 1), borrow);
    let (d2, borrow) = r2.borrowing_sub(get(b, 2), borrow);
    let (d3, borrow) = r3.borrowing_sub(get(b, 3), borrow);
    let keep = (borrow & !over) as usize;
    let keep = (0 as usize).wrapping_sub(keep);
    set(r, 0, d0 ^ ((d0 ^ r0) & keep));
    set(r, 1, d1 ^ ((d1 ^ r1) & keep));
    set(r, 2, d2 ^ ((d2 ^ r2) & keep));
    set(r, 3, d3 ^ ((d3 ^ r3) & keep));
    (over & !borrow) as usize
}

/// The same for all others, without a subtraction.
#[inline(always)]
unsafe fn fold_digits(r: *mut usize, a: *const usize, a_len: usize, n: usize, c: usize) -> usize {
    // Each column sums A[i] + A[n+i]*c + carry, which for digit base D is at
    // most (D-1) + (D-1)^2 + (D-1) == D^2 - 1. It therefore fits in two digits
    // and {carry} stays single-digit for any {c}, including ~digit_t{0}.
    let more = a_len.wrapping_sub(n);
    let mut carry: usize = 0;
    let mut i = 0usize;
    while i < more {
        let (low, high) = times_2(get(a, n.wrapping_add(i)), c, get(a, i), carry);
        set(r, i, low);
        carry = high;
        i = i.wrapping_add(1);
    }
    while i < n {
        let (sum, over) = get(a, i).overflowing_add(carry);
        set(r, i, sum);
        carry = over as usize;
        i = i.wrapping_add(1);
    }
    if carry != 0 {
        let (low, high) = times(carry, c, get(r, 0));
        set(r, 0, low);
        carry = high;
        i = 1;
        while i < n && carry != 0 {
            let (sum, over) = get(r, i).overflowing_add(carry);
            set(r, i, sum);
            carry = over as usize;
            i = i.wrapping_add(1);
        }
    }
    carry
}

/// 64-bit platform.
pub const kLog2DigitBits: i32 = 6;

pub const kDigitBits: i32 = 1 << kLog2DigitBits;

/// Describes an array of digits, also known as a BigInt. Unsigned.
/// Does not own the memory it points at, and only gives read-only access to it.
/// Digits are stored in little-endian order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Digits {
    pub digits_: *mut usize,
    pub len_: u32,
}

impl Digits {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).digits_ = (*p1).digits_;
        (*this).len_ = (*p1).len_;
        this
    }

    /// This is the constructor intended for public consumption.
    #[inline]
    pub unsafe fn bigint_new_usize_ptr_u32_edd9a(mem: *const usize, len: u32) -> Self {
        Self::bigint_new_usize_ptr_u32_1fe30(mem as *mut usize, len)
    }

    #[inline]
    pub unsafe fn bigint_new_usize_ptr_u32_1fe30(mem: *mut usize, len: u32) -> Self {
        // Require 4-byte alignment (even on 64-bit platforms).
        // TODO(jkummerow): See if we can tighten BigInt alignment in V8 to
        // system pointer size, and raise this requirement to that.
        Self { digits_: mem, len_: len }
    }

    /// Provides a "slice" view into another Digits object.
    #[inline]
    pub unsafe fn new_Digits(src: Self, offset: u32, len: u32) -> Self {
        // offset > src.len_ is fine, but if offset looks like an underflow just
        // happened, that's suspicious.
        Self {
            digits_: src.digits_.offset(offset as isize),
            len_: len.min(if src.len_ > offset { src.len_.wrapping_sub(offset) } else { 0 }),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self::bigint_new_usize_ptr_u32_1fe30(std::ptr::null_mut::<usize>(), 0) }

    /// Alternative way to get a "slice" view into another Digits object.
    #[inline]
    pub unsafe fn op_add(this: *mut Self, i: u32) -> Self {
        Self::bigint_new_usize_ptr_u32_1fe30((*this).digits_.offset(i as isize), (*this).len_.wrapping_sub(i))
    }

    /// Provides access to individual digits.
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: u32) -> usize { Self::read_4byte_aligned(this, i) }

    /// Convenience accessor for the most significant digit.
    #[inline]
    pub unsafe fn msd(this: *mut Self) -> usize { Self::read_4byte_aligned(this, (*this).len_.wrapping_sub(1)) }

    /// Checks "pointer equality" (does not compare digits contents).
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.digits_ == other.digits_ && self.len_ == other.len_ }

    /// Decrements {len_} until there are no leading zero digits left.
    #[inline]
    pub unsafe fn Normalize(this: *mut Self) {
        while (*this).len_ > 0 && Self::msd(this) == 0 {
            (*this).len_ = (*this).len_.wrapping_sub(1);
        }
    }

    /// Unconditionally drops exactly one leading zero digit.
    #[inline]
    pub unsafe fn TrimOne(this: *mut Self) { (*this).len_ = (*this).len_.wrapping_sub(1); }

    #[inline]
    pub unsafe fn len(this: *mut Self) -> u32 { (*this).len_ }

    #[inline]
    pub unsafe fn digits(self) -> *const usize { self.digits_ }

    /// We require externally-provided digits arrays to be 4-byte aligned, but
    /// not necessarily 8-byte aligned; so on 64-bit platforms we use memcpy
    /// to allow unaligned reads.
    #[inline]
    pub unsafe fn read_4byte_aligned(this: *mut Self, i: u32) -> usize {
        if size_of::<usize>() == 4 {
            *(*this).digits_.offset(i as isize)
        } else {
            let result: usize = ((*this).digits_.offset(i as isize) as *const usize).read_unaligned();
            result
        }
    }
}

/// Writable version of a Digits array.
/// Does not own the memory it points at.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RWDigits {
    pub base: Digits,
}

impl RWDigits {
    #[inline]
    pub unsafe fn new(mem: *mut usize, len: u32) -> Self {
        Self { base: Digits::bigint_new_usize_ptr_u32_1fe30(mem, len) }
    }

    #[inline]
    pub unsafe fn new_RWDigits(src: Self, offset: u32, len: u32) -> Self {
        Self { base: Digits::new_Digits(src.base, offset, len) }
    }

    #[inline]
    pub unsafe fn op_add(this: *mut Self, i: u32) -> Self {
        Self::new((*this).base.digits_.offset(i as isize), (*this).base.len_.wrapping_sub(i))
    }
}

/// 64-bit platform. We only require digits arrays to be 4-byte aligned,
/// so we use a wrapper class to allow regular array syntax while
/// performing unaligned memory accesses under the hood.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RWDigits_WritableDigitReference {
    pub ptr_: *mut u32,
}

impl RWDigits_WritableDigitReference {
    /// Support "X[i] = x" notation.
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, digit: usize) { ((*this).ptr_ as *mut usize).write_unaligned(digit); }

    /// Support "X[i] = Y[j]" notation.
    #[inline]
    pub unsafe fn op_assign_WritableDigitReference_ref(this: *mut Self, src: Self) -> *mut Self {
        rt::memcpy_inline((*this).ptr_ as *mut rt::c_void, src.ptr_ as *const rt::c_void, size_of::<usize>());
        this
    }

    /// Support "x = X[i]" notation.
    #[inline]
    pub unsafe fn to_usize(this: *mut Self) -> usize {
        let result: usize = ((*this).ptr_ as *const usize).read_unaligned();
        result
    }

    /// Primary constructor.
    #[inline]
    pub unsafe fn new(ptr: *mut usize) -> Self { Self { ptr_: ptr as *mut u32 } }
}

impl RWDigits {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, i: u32) -> RWDigits_WritableDigitReference {
        RWDigits_WritableDigitReference::new((*this).base.digits_.offset(i as isize))
    }

    #[inline]
    pub unsafe fn digits(this: *mut Self) -> *mut usize { (*this).base.digits_ }

    #[inline]
    pub unsafe fn set_len(this: *mut Self, len: u32) { (*this).base.len_ = len; }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        rt::memset(
            (*this).base.digits_ as *mut rt::c_void,
            0i32,
            ((*this).base.len_ as usize).wrapping_mul(size_of::<usize>()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform_vtable {
    pub destroy: unsafe fn(*mut Platform),
    pub delete: unsafe fn(*mut Platform),
    pub Allocate: unsafe fn(*mut Platform, usize) -> *mut usize,
    pub Free: unsafe fn(*mut Platform, *mut usize),
    pub InterruptRequested: unsafe fn(*mut Platform) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform {
    pub vptr: *const rt::Table,
}

pub static Platform_VTABLE: rt::Const<(rt::VTable<Platform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Platform_vtable {
        destroy: Platform::dtor,
        delete: |p0| unsafe {
            Platform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Allocate: |p0, p1| rt::pure_virtual(),
        Free: |p0, p1| rt::pure_virtual(),
        InterruptRequested: |p0| rt::pure_virtual(),
    },
},));

impl Platform {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Platform_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Platform_Deleter {
    pub platform_: *mut Platform,
}

impl Platform_Deleter {
    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self { Self { platform_: platform } }

    #[inline]
    pub unsafe fn call(self, ptr: *mut usize) {
        ((**(self.platform_ as *const *const Platform_vtable)).Free)(self.platform_, ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform {
    pub base: Platform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPlatform_vtable {
    pub destroy: unsafe fn(*mut DefaultPlatform),
    pub delete: unsafe fn(*mut DefaultPlatform),
    pub Allocate: unsafe fn(*mut DefaultPlatform, usize) -> *mut usize,
    pub Free: unsafe fn(*mut DefaultPlatform, *mut usize),
    pub InterruptRequested: unsafe fn(*mut DefaultPlatform) -> bool,
}

pub static DefaultPlatform_VTABLE: rt::Const<(rt::VTable<DefaultPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPlatform_vtable {
        destroy: DefaultPlatform::dtor,
        delete: |p0| unsafe {
            DefaultPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Allocate: DefaultPlatform::Allocate,
        Free: DefaultPlatform::Free,
        InterruptRequested: DefaultPlatform::InterruptRequested,
    },
},));

impl DefaultPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Platform::new() };
        this.base.vptr = &raw const DefaultPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Platform::dtor(this as *mut Platform); }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, count: usize) -> *mut usize {
        rt::operator_new(rt::array_size::<usize>(count, 0)) as *mut usize
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, ptr: *mut usize) {
        if !ptr.is_null() {
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn InterruptRequested(this: *mut Self) -> bool { false }
}

/// RightShiftState is provided by RightShift_ResultLength and used by the actual
/// RightShift to avoid some recomputation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RightShiftState {
    pub must_round_down: bool,
}

impl RightShiftState {
    #[inline]
    pub unsafe fn new() -> Self { Self { must_round_down: false } }
}

pub type Status = i32;
pub mod status {
    pub const kOk: i32 = 0;
    pub const kInterrupted: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Processor {
    /// TODO(jkummerow): Consider merging ProcessorImpl and Processor.
    pub platform_: __Cr_unique_ptr_Platform_6668f,
    pub status_: Status,
    pub work_estimate_: usize,
    pub small_scratch_: __Cr_unique_ptr_5c72d<Platform_Deleter, usize>,
    pub cached_inverse_storage_: __Cr_unique_ptr_5c72d<Platform_Deleter, usize>,
    pub cached_divisor_: RWDigits,
    pub cached_inverse_: RWDigits,
    pub cached_inverse_allocated_length_: u32,
    pub divisor_count_: i32,
    pub cached_mod_fold_factor_: usize,
}
const _: () = assert!(Processor::kSmallScratchSize >= Processor::kMaxCachedModDivisorSize * 3 + 1);

impl Processor {
    /// Takes ownership of {platform}.
    #[inline]
    pub unsafe fn New(platform: *mut Platform) -> *mut Self {
        rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new(platform))
    }
}

/// Use this for any std::unique_ptr holding an instance of {Processor}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Processor_Destroyer {
    pub _empty: u8,
}

impl Processor_Destroyer {
    #[inline]
    pub unsafe fn call(this: *mut Self, proc: *mut Processor) { Processor::Destroy(proc); }
}

impl Processor {
    /// Modulo division that's optimized for small inputs and repeatedly-used
    /// divisors. {CachedMod_MakeInverse} must be called first; the divisor {B}
    /// given to it will be reused by {CachedMod}.
    /// Note: {CachedMod} uses schoolbook multiplication internally, so the
    /// value of {kMaxCachedModDivisorSize} shouldn't be much bigger than
    /// {kKaratsubaThreshold} defined in {bigint-inl.h}.
    /// 32 digits is enough for 2048 bit divisors on a 64-bit platform.
    pub const kMaxCachedModDivisorSize: u32 = 32;

    #[inline]
    pub unsafe fn GetCachedDivisor(this: *mut Self) -> *mut Digits { &raw mut (*this).cached_divisor_.base }

    /// To help callers determine divisors that are worth caching, we offer
    /// a counter.
    #[inline]
    pub unsafe fn inc_divisor_count(this: *mut Self) -> i32 {
        (*this).divisor_count_ = (*this).divisor_count_.wrapping_add(1);
        (*this).divisor_count_
    }

    #[inline]
    pub unsafe fn reset_divisor_count(this: *mut Self) { (*this).divisor_count_ = 1; }

    /// Callers that want to ensure that the next small operation won't be the
    /// one that exhausts the interrupt check budget and thereby causes an
    /// interrupt check can call this to reset the budget.
    #[inline]
    pub unsafe fn ResetInterruptCheckBudget(this: *mut Self) { (*this).work_estimate_ = 0; }

    #[inline]
    pub unsafe fn platform(this: *mut Self) -> *mut Platform { (*this).platform_.get() }

    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        Self {
            platform_: __Cr_unique_ptr_Platform_6668f::new_165(platform),
            status_: status::kOk,
            work_estimate_: 0,
            small_scratch_: __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::new_Deleter_0(
                std::ptr::null_mut::<rt::c_void>(),
                Platform_Deleter::new(platform),
            ),
            cached_inverse_storage_: __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::new_Deleter_0(
                std::ptr::null_mut::<rt::c_void>(),
                Platform_Deleter::new(platform),
            ),
            cached_divisor_: RWDigits::new(std::ptr::null_mut::<usize>(), 0),
            cached_inverse_: RWDigits::new(std::ptr::null_mut::<usize>(), 0),
            cached_inverse_allocated_length_: 0,
            divisor_count_: 0,
            cached_mod_fold_factor_: 0,
        }
    }

    /// Use {Destroy} or {Destroyer} instead of the destructor directly.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::__Cr_dtor_b0c75(&raw mut (*this).cached_inverse_storage_);
        __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::__Cr_dtor_b0c75(&raw mut (*this).small_scratch_);
        __Cr_unique_ptr_Platform_6668f::__Cr_dtor_bb102(&raw mut (*this).platform_);
    }

    /// Number of digits to keep around, to reduce the number of allocations.
    /// Arbitrarily chosen; should be large enough to hold a few scratch areas
    /// for commonly-occurring BigInt sizes. In particular, make it large enough
    /// for the needs of {CachedMod}.
    pub const kSmallScratchSize: u32 = 100;

    #[inline]
    pub unsafe fn GetSmallScratch(this: *mut Self) -> RWDigits {
        if !(*this).small_scratch_.to_bool() {
            let this_1 = (*this).platform_.op_arrow();
            __Cr_unique_ptr_5c72d::<Platform_Deleter, usize>::reset_usize_ptr_0(
                &raw mut (*this).small_scratch_,
                ((**(this_1 as *const *const Platform_vtable)).Allocate)(this_1, Self::kSmallScratchSize as usize),
            );
        }
        RWDigits::new((*this).small_scratch_.__Cr_get_const_d80cf(), Self::kSmallScratchSize)
    }

    #[inline]
    pub unsafe fn GetSmallScratch_NoCheck(this: *mut Self) -> RWDigits {
        RWDigits::new((*this).small_scratch_.__Cr_get_const_d80cf(), Self::kSmallScratchSize)
    }

    #[inline]
    pub unsafe fn GetCachedInverse(this: *mut Self) -> *mut Digits { &raw mut (*this).cached_inverse_.base }

    #[inline]
    pub unsafe fn GetCachedModFoldFactor(this: *mut Self) -> usize { (*this).cached_mod_fold_factor_ }

    #[inline]
    pub unsafe fn set_cached_mod_fold_factor(this: *mut Self, factor: usize) {
        (*this).cached_mod_fold_factor_ = factor;
    }
}

#[inline]
pub unsafe fn AddResultLength(x_length: u32, y_length: u32) -> u32 { x_length.max(y_length).wrapping_add(1) }

#[inline]
pub unsafe fn AddSignedResultLength(x_length: u32, y_length: u32, same_sign: bool) -> u32 {
    if same_sign { AddResultLength(x_length, y_length) } else { x_length.max(y_length) }
}

#[inline]
pub unsafe fn SubtractSignedResultLength(x_length: u32, y_length: u32, same_sign: bool) -> u32 {
    if same_sign { x_length.max(y_length) } else { AddResultLength(x_length, y_length) }
}

#[inline]
pub unsafe fn MultiplyResultLength(mut X: Digits, mut Y: Digits) -> u32 {
    Digits::len(&raw mut X).wrapping_add(Digits::len(&raw mut Y))
}

#[inline]
pub unsafe fn ModuloResultLength(mut B: Digits) -> u32 { Digits::len(&raw mut B) }

#[inline]
pub unsafe fn AsUintN_Neg_ResultLength(n: u32) -> u32 { (n.wrapping_sub(1) / kDigitBits as u32).wrapping_add(1) }
