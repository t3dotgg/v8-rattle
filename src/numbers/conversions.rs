// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/conversions-inl.h, src/numbers/conversions.cc, src/numbers/conversions.h

use crate::include::v8_internal::kMaxSafeBufferSizeForSandbox;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::math::fpclassify;
use crate::lib::span::span_i8;
use crate::lib::string_view::string_view;
use crate::src::base::bits::IsPowerOfTwo_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::{bit_cast_f64_usize, bit_cast_usize_f64};
use crate::src::base::numbers::double::{Double, uint64_to_double};
use crate::src::base::numbers::dtoa::{DTOA_FIXED, DTOA_PRECISION, DTOA_SHORTEST, DoubleToAscii};
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::{OneByteVector, Vector_const_u16, Vector_const_u8, Vector_i8};
use crate::src::bigint::bigint::{
    FromStringAccumulator, Platform_Deleter, Platform_vtable, Processor, RWDigits, from_string_accumulator_result_,
};
use crate::src::bigint::tostring::ToStringResultLength;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationType, allocation_type, kCharSize, kMaxInt, kMaxSafeInteger, kMaxUInt32, kMinInt, kMinSafeInteger,
    kQuietNaNMask_,
};
use crate::src::copies::base::logging::CmpEQImpl_i8_i8;
use crate::src::copies::base::macros::bit_cast_isize_f64;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_i8_ptr_i32_i8;
use crate::src::copies::lib::__memory::unique_ptr::{SandboxChars, make_unique_u16_array_0, unique_ptr_usize_array_Deleter};
use crate::src::copies::lib::__optional::optional::optional_f64;
use crate::src::copies::lib::__utility::pair::pair_SandboxChars_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::DirectHandle_String_;
use crate::src::handles::maybe_handles::MaybeHandle_BigInt;
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::casting::Cast_HeapNumber_Object_Tagged;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_Object, Tagged_String_};
use crate::src::sandbox::sandbox_malloc::SandboxAllocArray_u8;
use crate::src::strings::char_predicates::{IsDecimalDigit, IsWhiteSpaceOrLineTerminator};
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::utils::Modulo;
use crate::third_party::dragonbox::src::include::dragonbox::dragonbox::to_decimal_f64_bae6;
use crate::third_party::fast_float::src::include::fast_float::float_common::{parse_options, parse_options_t_u16};
use crate::third_party::fast_float::src::include::fast_float::parse_number::{
    from_chars_advanced_f64_i8_i8_ptr, from_chars_advanced_f64_u16_u16_ptr,
};

// The fast double-to-unsigned-int conversion routine does not guarantee
// rounding towards zero, or any reasonable value if the argument is larger
// than what fits in an unsigned 32-bit integer.
#[inline]
pub unsafe fn FastD2UI(mut x: f64) -> u32 {
    // Convert "small enough" doubles to uint32_t by fixing the 32
    // least significant non-fractional bits in the low 32 bits of the
    // double, and reading them from there.
    let k2Pow52: f64 = 4503599627370496.0;
    let negative: bool = x < 0.0;
    if negative {
        x = -x;
    }
    if x < k2Pow52 {
        x += k2Pow52;
        let mantissa_ptr = &raw mut x as *mut rt::c_void;
        // Copy least significant 32 bits of mantissa.
        let result: u32 = (mantissa_ptr as *const u32).read_unaligned();
        return if negative { (!result).wrapping_add(1) } else { result };
    }
    // Large number (outside uint32 range), Infinity or NaN.
    0x80000000
}

// Adopted from https://gist.github.com/rygorous/2156668
#[inline]
pub unsafe fn DoubleToFloat16(value: f64) -> u16 {
    let mut in_ = bit_cast_usize_f64(&raw const value);
    let mut out: u16 = 0;
    // Take the absolute value of the input.
    let sign: usize = in_ & kFP64SignMask;
    in_ ^= sign;
    if in_ >= kFP16InfinityAndNaNInfimum {
        // Result is infinity or NaN.
        out = if in_ > kFP64Infinity { kFP16qNaN } else { kFP16Infinity };
    } else if in_ < kFP16DenormalThreshold {
        // Result is a denormal or zero. Use the magic value and FP addition to
        // align 10 mantissa bits at the bottom of the float. Depends on FP
        // addition being round-to-nearest-even.
        let temp: f64 = bit_cast_f64_usize(&raw const in_) + bit_cast_f64_usize(kFP64To16DenormalMagic_.p());
        out = bit_cast_usize_f64(&raw const temp).wrapping_sub(kFP64To16DenormalMagic) as u16;
    } else {
        // Remember if the result mantissa will be odd before rounding.
        let mant_odd: usize = in_.wrapping_shr((kFP64MantissaBits - kFP16MantissaBits) as u32) & 1;
        // Update the exponent and round to nearest even.
        //
        // Rounding to nearest even is handled in two parts. First, adding
        // kFP64To16RebiasExponentAndRound has the effect of rebiasing the
        // exponent and that if any of the lower 41 bits of the mantissa are set,
        // the 11th mantissa bit from the front becomes set. Second, adding
        // mant_odd ensures ties are rounded to even.
        in_ = in_.wrapping_add(kFP64To16RebiasExponentAndRound);
        in_ = in_.wrapping_add(mant_odd);
        out = in_.wrapping_shr((kFP64MantissaBits - kFP16MantissaBits) as u32) as u16;
    }
    out |= (sign >> 48) as u16;
    out
}

#[inline]
pub unsafe fn DoubleToFloat32(x: f64) -> f32 {
    if x > f32::MAX as f64 {
        // kRoundingThreshold is the maximum double that rounds down to
        // the maximum representable float. Its mantissa bits are:
        // 1111111111111111111111101111111111111111111111111111
        // [<--- float range --->]
        // Note the zero-bit right after the float mantissa range, which
        // determines the rounding-down.
        if x <= DoubleToFloat32_kRoundingThreshold_115 {
            return f32::MAX;
        }
        return f32::INFINITY;
    }
    if x < f32::MIN as f64 {
        // Same as above, mirrored to negative numbers.
        if x >= DoubleToFloat32_kRoundingThreshold_121 {
            return f32::MIN;
        }
        return -f32::INFINITY;
    }
    x as f32
}

// kRoundingThreshold is the maximum double that rounds down to
// the maximum representable float. Its mantissa bits are:
// 1111111111111111111111101111111111111111111111111111
// [<--- float range --->]
// Note the zero-bit right after the float mantissa range, which
// determines the rounding-down.
pub const DoubleToFloat32_kRoundingThreshold_115: f64 = 3.4028235677973362e+38;

// Same as above, mirrored to negative numbers.
pub const DoubleToFloat32_kRoundingThreshold_121: f64 = -3.4028235677973362e+38;

// https://tc39.es/ecma262/#sec-tointegerorinfinity
#[inline]
pub unsafe fn DoubleToInteger(x: f64) -> f64 {
    // ToIntegerOrInfinity normalizes -0 to +0. Special case 0 for performance.
    if isnan_f64(x) || x == 0.0 {
        return 0.0;
    }
    if !isfinite_f64(x) {
        return x;
    }
    // Add 0.0 in the truncation case to ensure this doesn't return -0.
    (if x > 0.0 { rt::math::floor(x) } else { rt::math::ceil(x) }) + 0.0
}

// Implements most of https://tc39.es/ecma262/#sec-toint32.
#[inline]
pub unsafe fn DoubleToInt32(x: f64) -> i32 {
    if isfinite_f64(x) && x <= 2147483647.0 && x >= (-2147483647i32).wrapping_sub(1) as f64 {
        // All doubles within these limits are trivially convertable to an int.
        return rt::f64_to_i32(x);
    }
    let d = Double::new(x);
    let exponent: i32 = d.Exponent();
    let mut bits: usize = 0;
    if exponent < 0 {
        if exponent <= -Double::kSignificandSize {
            return 0;
        }
        bits = d.Significand().wrapping_shr(exponent.wrapping_neg() as u32);
    } else {
        if exponent > 31 {
            return 0;
        }
        // Masking to a 32-bit value ensures that the result of the
        // static_cast<int64_t> below is not the minimal int64_t value,
        // which would overflow on multiplication with d.Sign().
        bits = d.Significand().wrapping_shl(exponent as u32) & 0xFFFFFFFF;
    }
    d.Sign().wrapping_mul(bits as i32)
}

// Implements https://heycam.github.io/webidl/#abstract-opdef-converttoint for
// the general case (step 1 and steps 8 to 12). Support for Clamp and
// EnforceRange will come in the future.
#[inline]
pub unsafe fn DoubleToWebIDLInt64(x: f64) -> isize {
    if isfinite_f64(x) && x <= kMaxSafeInteger && x >= kMinSafeInteger {
        // All doubles within these limits are trivially convertable to an int.
        return rt::f64_to_isize(x);
    }
    let d = Double::new(x);
    let exponent: i32 = d.Exponent();
    let mut bits: usize = 0;
    if exponent < 0 {
        if exponent <= -Double::kSignificandSize {
            return 0;
        }
        bits = d.Significand().wrapping_shr(exponent.wrapping_neg() as u32);
    } else {
        if exponent > 63 {
            return 0;
        }
        bits = d.Significand().wrapping_shl(exponent as u32);
        let bits_int64 = bits as isize;
        if bits_int64 == isize::MIN {
            return bits_int64;
        }
    }
    (d.Sign() as isize).wrapping_mul(bits as isize)
}

#[inline]
pub unsafe fn DoubleToWebIDLUint64(x: f64) -> usize { DoubleToWebIDLInt64(x) as usize }

#[inline]
pub unsafe fn DoubleToSmiInteger(value: f64, smi_int_value: *mut i32) -> bool {
    if !IsSmiDouble(value) {
        return false;
    }
    *smi_int_value = FastD2I(value);
    true
}

#[inline]
pub unsafe fn IsSmiDouble(value: f64) -> bool {
    value >= Smi::kMinValue as f64
        && value <= Smi::kMaxValue as f64
        && !IsMinusZero(value)
        && value == FastI2D(FastD2I(value))
}

#[inline]
pub unsafe fn IsInt32Double(value: f64) -> bool {
    value >= kMinInt as f64 && value <= kMaxInt as f64 && !IsMinusZero(value) && value == FastI2D(FastD2I(value))
}

#[inline]
pub unsafe fn IsUint32Double(value: f64) -> bool {
    !IsMinusZero(value) && value >= 0.0 && value <= kMaxUInt32 as f64 && value == FastUI2D(FastD2UI(value))
}

#[inline]
pub unsafe fn DoubleToUint32IfEqualToSelf(value: f64, uint32_value: *mut u32) -> bool {
    let k2Pow52: f64 = 4503599627370496.0;
    let kValidTopBits: u32 = 0x43300000;
    let kBottomBitMask: usize = 0x0000_0000_FFFF_FFFF;
    // Add 2^52 to the double, to place valid uint32 values in the low-significant
    // bits of the exponent, by effectively setting the (implicit) top bit of the
    // significand. Note that this addition also normalises 0.0 and -0.0.
    let shifted_value: f64 = value + k2Pow52;
    let result = bit_cast_usize_f64(&raw const shifted_value);
    if result >> 32 == kValidTopBits as usize {
        *uint32_value = (result & kBottomBitMask) as u32;
        return FastUI2D((result & kBottomBitMask) as u32) == value;
    }
    false
}

#[inline]
pub unsafe fn NumberToInt32(number: Tagged_Object) -> i32 {
    if IsSmi_Tagged_Object(number) {
        return Smi::ToInt(number);
    }
    DoubleToInt32(HeapNumber::value(Cast_HeapNumber_Object_Tagged(number, SourceLocation::CurrentIfDebug()).op_arrow()))
}

#[inline]
pub unsafe fn NumberToUint32(number: Tagged_Object) -> u32 {
    if IsSmi_Tagged_Object(number) {
        return Smi::ToInt(number) as u32;
    }
    DoubleToUint32(HeapNumber::value(
        Cast_HeapNumber_Object_Tagged(number, SourceLocation::CurrentIfDebug()).op_arrow(),
    ))
}

#[inline]
pub unsafe fn PositiveNumberToUint32(number: Tagged_Object) -> u32 {
    if IsSmi_Tagged_Object(number) {
        let value = Smi::ToInt(number);
        if value <= 0 {
            return 0;
        }
        return value as u32;
    }
    let value = HeapNumber::value(Cast_HeapNumber_Object_Tagged(number, SourceLocation::CurrentIfDebug()).op_arrow());
    // Catch all values smaller than 1 and use the double-negation trick for NANs.
    if !(value >= 1.0) {
        return 0;
    }
    let max: u32 = u32::MAX;
    if value < max as f64 {
        return rt::f64_to_u32(value);
    }
    max
}

#[inline]
pub unsafe fn NumberToInt64(number: Tagged_Object) -> isize {
    if IsSmi_Tagged_Object(number) {
        return Smi::ToInt(number) as isize;
    }
    let d = HeapNumber::value(Cast_HeapNumber_Object_Tagged(number, SourceLocation::CurrentIfDebug()).op_arrow());
    if isnan_f64(d) {
        return 0;
    }
    if d >= isize::MAX as f64 {
        return isize::MAX;
    }
    if d <= isize::MIN as f64 {
        return isize::MIN;
    }
    rt::f64_to_isize(d)
}

#[inline]
pub unsafe fn PositiveNumberToUint64(number: Tagged_Object) -> usize {
    if IsSmi_Tagged_Object(number) {
        let value = Smi::ToInt(number);
        if value <= 0 {
            return 0;
        }
        return value as usize;
    }
    let value = HeapNumber::value(Cast_HeapNumber_Object_Tagged(number, SourceLocation::CurrentIfDebug()).op_arrow());
    // Catch all values smaller than 1 and use the double-negation trick for NANs.
    if !(value >= 1.0) {
        return 0;
    }
    let max: usize = usize::MAX;
    if value < max as f64 {
        return rt::f64_to_usize(value);
    }
    max
}

#[inline]
pub unsafe fn TryNumberToSize(number: Tagged_Object, result: *mut usize) -> bool {
    // Do not create handles in this function! Don't use SealHandleScope because
    // the function can be used concurrently.
    if IsSmi_Tagged_Object(number) {
        let value = Smi::ToInt(number);
        if value >= 0 {
            *result = value as usize;
            return true;
        }
        false
    } else {
        let value =
            HeapNumber::value(Cast_HeapNumber_Object_Tagged(number, SourceLocation::CurrentIfDebug()).op_arrow());
        // If value is compared directly to the limit, the limit will be
        // casted to a double and could end up as limit + 1,
        // because a double might not have enough mantissa bits for it.
        // So we might as well cast the limit first, and use < instead of <=.
        let maxSize = usize::MAX as f64;
        if value >= 0.0 && value < maxSize {
            let size: usize = rt::f64_to_usize(value);
            if size > kMaxSafeBufferSizeForSandbox {
                return false;
            }
            *result = size;
            true
        } else {
            false
        }
    }
}

#[inline]
pub unsafe fn NumberToSize(number: Tagged_Object) -> usize {
    let mut result: usize = 0;
    let is_valid = TryNumberToSize(number, &raw mut result);
    rt::check!(is_valid, V8_Fatal, c"is_valid");
    result
}

#[inline]
pub unsafe fn DoubleToUint32(x: f64) -> u32 { DoubleToInt32(x) as u32 }

pub static kRadix100Table: rt::Const<[i8; 200]> = rt::Const::new(rt::chars(b"00010203040506070809101112131415161718192021222324252627282930313233343536373839404142434445464748495051525354555657585960616263646566676869707172737475767778798081828384858687888990919293949596979899"));

pub static kRadix100HeadTable: rt::Const<[i8; 200]> = rt::Const::new(rt::chars(b"\0\01\02\03\04\05\06\07\08\09\0101112131415161718192021222324252627282930313233343536373839404142434445464748495051525354555657585960616263646566676869707172737475767778798081828384858687888990919293949596979899"));

pub unsafe fn Convert2Digits(n: u8, buffer: *mut i8) {
    MemCopy(
        buffer as *mut rt::c_void,
        (kRadix100Table.p() as *const i8).offset((n as i32).wrapping_mul(2) as isize) as *const rt::c_void,
        2,
    );
}

// Returns count of digits written.
pub unsafe fn ConvertHeadDigits(n: u8, buffer: *mut i8) -> u8 {
    let digit_count = 1i32.wrapping_add((n >= 10) as i32) as u8;
    MemCopy(
        buffer as *mut rt::c_void,
        (kRadix100HeadTable.p() as *const i8).offset((n as i32).wrapping_mul(2) as isize) as *const rt::c_void,
        digit_count as usize,
    );
    digit_count
}

pub unsafe fn Convert8Digits(n: u32, buffer: *mut i8) {
    // 281474978 = ceil(2^48 / 1'000'000) + 1
    let mut prod = (n as i64).wrapping_mul(281474978) as usize;
    prod >>= 16;
    prod = prod.wrapping_add(1);
    Convert2Digits((prod >> 32) as u8, buffer);
    prod = (prod & Convert8Digits_kUint32Mask as usize).wrapping_mul(100);
    Convert2Digits((prod >> 32) as u8, buffer.add(2));
    prod = (prod & Convert8Digits_kUint32Mask as usize).wrapping_mul(100);
    Convert2Digits((prod >> 32) as u8, buffer.add(4));
    prod = (prod & Convert8Digits_kUint32Mask as usize).wrapping_mul(100);
    Convert2Digits((prod >> 32) as u8, buffer.add(6));
}

pub const Convert8Digits_kUint32Mask: u32 = kMaxUInt32;

// Returns count of digits written.
pub unsafe fn ConvertUpTo9Digits(n: u32, mut buffer: *mut i8) -> u8 {
    if n >= 100_000_000 {
        // 9 digits.
        // 1441151882 = ceil(2^57 / 100'000'000) + 1
        let mut prod = (n as i64).wrapping_mul(1441151882) as usize;
        prod >>= 25;
        let head_digit = (prod >> 32) as u8;
        *buffer = (b'0' as i8).wrapping_add(head_digit as i8);
        // Print remaining 8 digits.
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer.add(1));
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer.add(3));
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer.add(5));
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer.add(7));
        return 9;
    }
    if n >= 1_000_000 {
        // 7 or 8 digits.
        // 281474978 = ceil(2^48 / 1'000'000) + 1
        let mut prod = (n as i64).wrapping_mul(281474978) as usize;
        prod >>= 16;
        let head_digits = (prod >> 32) as u8;
        let head_digit_count = ConvertHeadDigits(head_digits, buffer);
        buffer = buffer.offset(head_digit_count as isize);
        // Print remaining 6 digits.
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer);
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer.add(2));
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer.add(4));
        return 6i32.wrapping_add(head_digit_count as i32) as u8;
    }
    if n >= 10_000 {
        // 5 or 6 digits.
        // 429497 = ceil(2^32 / 10'000)
        let mut prod = (n as i64).wrapping_mul(429497) as usize;
        let head_digits = (prod >> 32) as u8;
        let head_digit_count = ConvertHeadDigits(head_digits, buffer);
        buffer = buffer.offset(head_digit_count as isize);
        // Print remaining 4 digits.
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer);
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer.add(2));
        return 4i32.wrapping_add(head_digit_count as i32) as u8;
    }
    if n >= 100 {
        // 3 or 4 digits.
        // 42949673 = ceil(2^32 / 10'000)
        let mut prod = (n as i64).wrapping_mul(42949673) as usize;
        let head_digits = (prod >> 32) as u8;
        let head_digit_count = ConvertHeadDigits(head_digits, buffer);
        buffer = buffer.offset(head_digit_count as isize);
        // Print remaining 2 digits.
        prod = (prod & ConvertUpTo9Digits_kUint32Mask as usize).wrapping_mul(100);
        Convert2Digits((prod >> 32) as u8, buffer);
        return 2i32.wrapping_add(head_digit_count as i32) as u8;
    }
    // 1 or 2 digits.
    ConvertHeadDigits(n as u8, buffer)
}

pub const ConvertUpTo9Digits_kUint32Mask: u32 = kMaxUInt32;

// Returns count of digits written.
pub unsafe fn SignificandToChars(n: usize, buffer: *mut i8) -> u8 {
    if n >= 100_000_000 {
        // If we have at least 9 digits, split into 2 blocks. The second one always
        // has exactly 8 digits.
        let first_block = (n / 100_000_000) as u32;
        let second_block = (n % 100_000_000) as u32;
        let first_block_digits = ConvertUpTo9Digits(first_block, buffer);
        Convert8Digits(second_block, buffer.offset(first_block_digits as isize));
        first_block_digits.wrapping_add(8)
    } else {
        ConvertUpTo9Digits(n as u32, buffer)
    }
}

// Helper class for building result strings in a character buffer. The
// purpose of the class is to use safe operations that checks the
// buffer bounds on all operations in debug mode.
// This simple base class does not allow formatted output.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleStringBuilder {
    pub buffer_: Vector_i8,
    pub cursor_: *mut i8,
}

impl rt::Destroy for SimpleStringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleStringBuilder) { SimpleStringBuilder::dtor(this) }
}

impl SimpleStringBuilder {
    #[inline]
    pub unsafe fn new(buffer: *mut i8, size: usize) -> Self {
        Self { buffer_: Vector_i8::new_i8_ptr(buffer, size), cursor_: buffer }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !Self::is_finalized(this) {
            Self::Finalize(this);
        }
    }

    // Get the current position in the builder.
    #[inline]
    pub unsafe fn position(this: *const Self) -> usize {
        rt::ptr_diff((*this).cursor_, (*this).buffer_.begin()) as usize
    }

    #[inline(always)]
    pub unsafe fn AddCharacter(this: *mut Self, c: i8) {
        let v_1 = (*this).cursor_;
        (*this).cursor_ = v_1.add(1);
        *v_1 = c;
    }

    #[inline(always)]
    pub unsafe fn AddString(this: *mut Self, s: *const i8, len: usize) { Self::AddSubstring(this, s, len); }

    // Add a string literal to the builder.
    #[inline(always)]
    pub unsafe fn AddStringLiteral_3(this: *mut Self, s: *const [i8; 3]) {
        Self::AddSubstring(this, s as *const i8, 3 - 1);
    }

    #[inline(always)]
    pub unsafe fn AddSubstring(this: *mut Self, s: *const i8, n: usize) {
        MemCopy((*this).cursor_ as *mut rt::c_void, s as *const rt::c_void, n.wrapping_mul(kCharSize as usize));
        (*this).cursor_ = (*this).cursor_.add(n);
    }

    #[inline(always)]
    pub unsafe fn AddPadding(this: *mut Self, c: i8, count: i32) {
        (*this).cursor_ = fill_n_i8_ptr_i32_i8((*this).cursor_, count, &raw const c);
    }

    #[inline(always)]
    pub unsafe fn AddExponent(this: *mut Self, value: i32) {
        if value >= 100 {
            // d1 = value / 10; d2 = value % 10;
            // 6554 = ceil(2^16 / 10)
            let d1: u32 = (value as u32).wrapping_mul(6554) >> 16;
            let d2: u32 = (value as u32).wrapping_sub(10u32.wrapping_mul(d1));
            Convert2Digits(d1 as u8, (*this).cursor_);
            (*this).cursor_ = (*this).cursor_.add(2);
            Self::AddCharacter(this, (b'0' as u32).wrapping_add(d2) as i8);
        } else if value >= 10 {
            Convert2Digits(value as u8, (*this).cursor_);
            (*this).cursor_ = (*this).cursor_.add(2);
        } else {
            Self::AddCharacter(this, (b'0' as i32).wrapping_add(value) as i8);
        }
    }

    // Finalize the string by, checking that there is no null-character in the
    // content. Returns a pointer one past the last character.
    #[inline]
    pub unsafe fn Finalize(this: *mut Self) -> *mut i8 {
        let ret_ = (*this).cursor_;
        (*this).cursor_ = std::ptr::null_mut::<i8>();
        ret_
    }

    #[inline]
    pub unsafe fn is_finalized(this: *const Self) -> bool { (*this).cursor_.is_null() }
}

#[inline]
pub unsafe fn JunkStringValue() -> f64 { bit_cast_f64_usize(kQuietNaNMask_.p()) }

#[inline]
pub unsafe fn SignedZero(negative: bool) -> f64 { if negative { uint64_to_double(Double::kSignMask) } else { 0.0 } }

#[inline]
pub unsafe fn isDigit(x: i32, radix: i32) -> bool {
    (x >= b'0' as i32 && x <= b'9' as i32 && x < (b'0' as i32).wrapping_add(radix))
        || (radix > 10 && x >= b'a' as i32 && x < (b'a' as i32).wrapping_add(radix).wrapping_sub(10))
        || (radix > 10 && x >= b'A' as i32 && x < (b'A' as i32).wrapping_add(radix).wrapping_sub(10))
}

pub unsafe fn SubStringEquals_u8(current: *mut *const u8, end: *const u8, mut substring: *const i8) -> bool {
    substring = substring.add(1);
    while *substring != 0 {
        *current = (*current).add(1);
        if *current == end || **current as i32 != *substring as i32 {
            return false;
        }
        substring = substring.add(1);
    }
    *current = (*current).add(1);
    true
}

pub unsafe fn SubStringEquals_u16(current: *mut *const u16, end: *const u16, mut substring: *const i8) -> bool {
    substring = substring.add(1);
    while *substring != 0 {
        *current = (*current).add(1);
        if *current == end || **current as i32 != *substring as i32 {
            return false;
        }
        substring = substring.add(1);
    }
    *current = (*current).add(1);
    true
}

// Returns true if a nonspace character has been found and false if the
// end was been reached before finding a nonspace character.
#[inline]
pub unsafe fn AdvanceToNonspace_u8(current: *mut *const u8, end: *const u8) -> bool {
    while *current != end {
        if !IsWhiteSpaceOrLineTerminator(**current as u32) {
            return true;
        }
        *current = (*current).add(1);
    }
    false
}

#[inline]
pub unsafe fn AdvanceToNonspace_u16(current: *mut *const u16, end: *const u16) -> bool {
    while *current != end {
        if !IsWhiteSpaceOrLineTerminator(**current as u32) {
            return true;
        }
        *current = (*current).add(1);
    }
    false
}

// Parsing integers with radix 2, 4, 8, 16, 32. Assumes current != end.
pub unsafe fn InternalStringToIntDouble_1_u8(
    start: *const u8,
    end: *const u8,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 1;
    let lim_a: i32 = 89;
    let lim_A: i32 = 57;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' && (*current as i32) < 50 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u8(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0';
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(1);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u8(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_1_u16(
    start: *const u16,
    end: *const u16,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' as u16 {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 1;
    let lim_a: i32 = 89;
    let lim_A: i32 = 57;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' as u16 && (*current as i32) < 50 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' as u16 && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' as u16 && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u16(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0' as u16;
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(1);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u16(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_2_u8(
    start: *const u8,
    end: *const u8,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 2;
    let lim_a: i32 = 91;
    let lim_A: i32 = 59;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' && (*current as i32) < 52 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u8(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0';
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(2);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u8(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_2_u16(
    start: *const u16,
    end: *const u16,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' as u16 {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 2;
    let lim_a: i32 = 91;
    let lim_A: i32 = 59;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' as u16 && (*current as i32) < 52 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' as u16 && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' as u16 && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u16(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0' as u16;
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(2);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u16(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_3_u8(
    start: *const u8,
    end: *const u8,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 3;
    let lim_a: i32 = 95;
    let lim_A: i32 = 63;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' && (*current as i32) < 56 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u8(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0';
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(3);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u8(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_3_u16(
    start: *const u16,
    end: *const u16,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' as u16 {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 3;
    let lim_a: i32 = 95;
    let lim_A: i32 = 63;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' as u16 && (*current as i32) < 56 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' as u16 && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' as u16 && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u16(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0' as u16;
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(3);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u16(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_4_u8(
    start: *const u8,
    end: *const u8,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 4;
    let lim_a: i32 = 103;
    let lim_A: i32 = 71;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' && (*current as i32) < 58 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u8(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0';
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(4);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u8(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_4_u16(
    start: *const u16,
    end: *const u16,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' as u16 {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 4;
    let lim_a: i32 = 103;
    let lim_A: i32 = 71;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' as u16 && (*current as i32) < 58 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' as u16 && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' as u16 && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u16(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0' as u16;
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(4);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u16(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_5_u8(
    start: *const u8,
    end: *const u8,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 5;
    let lim_a: i32 = 119;
    let lim_A: i32 = 87;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' && (*current as i32) < 58 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u8(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0';
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(5);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u8(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn InternalStringToIntDouble_5_u16(
    start: *const u16,
    end: *const u16,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // Skip leading 0s.
    while *current == b'0' as u16 {
        current = current.add(1);
        if current == end {
            return SignedZero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << 5;
    let lim_a: i32 = 119;
    let lim_A: i32 = 87;
    loop {
        let mut digit: i32 = 0;
        if *current >= b'0' as u16 && (*current as i32) < 58 {
            digit = (*current as i8 as i32).wrapping_sub(b'0' as i32);
        } else if *current >= b'a' as u16 && (*current as i32) < lim_a {
            digit = (*current as i8 as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        } else if *current >= b'A' as u16 && (*current as i32) < lim_A {
            digit = (*current as i8 as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return JunkStringValue();
            }
            if allow_trailing_junk || !AdvanceToNonspace_u16(&raw mut current, end) {
                break;
            }
            return JunkStringValue();
        }
        number = number.wrapping_mul(radix as isize).wrapping_add(digit as isize);
        let mut overflow = (number >> 53) as i32;
        if overflow != 0 {
            // Overflow occurred. Need to determine which direction to round the
            // result.
            let mut overflow_bits_count: i32 = 1;
            while overflow > 1 {
                overflow_bits_count = overflow_bits_count.wrapping_add(1);
                overflow >>= 1;
            }
            let dropped_bits_mask: i32 = 1i32.wrapping_shl(overflow_bits_count as u32).wrapping_sub(1);
            let dropped_bits: i32 = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let kMaxExponent: i32 = 1024;
            let mut zero_tail: bool = true;
            loop {
                current = current.add(1);
                if current == end || !isDigit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0' as u16;
                if exponent <= kMaxExponent {
                    exponent = exponent.wrapping_add(5);
                }
            }
            if !allow_trailing_junk && AdvanceToNonspace_u16(&raw mut current, end) {
                return JunkStringValue();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1);
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1);
                }
            }
            // Rounding up may cause overflow.
            if (number & (1 << 53)) != 0 {
                exponent = exponent.wrapping_add(1);
                number >>= 1;
            }
            break;
        }
        current = current.add(1);
        if current == end {
            break;
        }
    }
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

// Subclasses of StringToIntHelper get access to internal state:
pub type State = i32;
pub mod state {
    pub const kRunning: i32 = 0;
    pub const kError: i32 = 1;
    pub const kJunk: i32 = 2;
    pub const kEmpty: i32 = 3;
    pub const kZero: i32 = 4;
    pub const kDone: i32 = 5;
}

pub type Sign = i32;
pub mod sign {
    pub const kNegative: i32 = 0;
    pub const kPositive: i32 = 1;
    pub const kNone: i32 = 2;
}

// ES6 18.2.5 parseInt(string, radix) (with NumberParseIntHelper subclass);
// and BigInt parsing cases from https://tc39.es/proposal-bigint/
// (with StringToBigIntHelper subclass).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToIntHelper_vtable {
    pub destroy: unsafe fn(*mut StringToIntHelper),
    pub delete: unsafe fn(*mut StringToIntHelper),
    pub ParseOneByte: unsafe fn(*mut StringToIntHelper, *const u8),
    pub ParseTwoByte: unsafe fn(*mut StringToIntHelper, *const u16),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToIntHelper {
    pub vptr: *const rt::Table,
    pub subject_: DirectHandle_String_,
    pub raw_one_byte_subject_: *const u8,
    pub raw_two_byte_subject_: *const u16,
    pub radix_: i32,
    pub cursor_: usize,
    pub length_: usize,
    pub sign_: Sign,
    pub leading_zero_: bool,
    pub allow_binary_and_octal_prefixes_: bool,
    pub allow_trailing_junk_: bool,
    pub state_: State,
}

pub static StringToIntHelper_VTABLE: rt::Const<(rt::VTable<StringToIntHelper_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringToIntHelper_vtable {
            destroy: StringToIntHelper::dtor,
            delete: |p0| unsafe {
                StringToIntHelper::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ParseOneByte: |p0, p1| rt::pure_virtual(),
            ParseTwoByte: |p0, p1| rt::pure_virtual(),
        },
    },));

impl StringToIntHelper {
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, subject: DirectHandle_String_, radix: i32) {
        (*this).vptr = &raw const StringToIntHelper_VTABLE.0.0.slots as *const rt::Table;
        (*this).subject_ = subject;
        (*this).raw_one_byte_subject_ = std::ptr::null::<u8>();
        (*this).raw_two_byte_subject_ = std::ptr::null::<u16>();
        (*this).radix_ = radix;
        (*this).cursor_ = 0;
        (*this).length_ = 0;
        (*this).sign_ = sign::kNone;
        (*this).leading_zero_ = false;
        (*this).allow_binary_and_octal_prefixes_ = false;
        (*this).allow_trailing_junk_ = true;
        (*this).state_ = state::kRunning;
    }

    // Used for the NumberParseInt operation
    #[inline]
    pub unsafe fn new_i32(subject: *const u8, radix: i32, length: usize) -> Self {
        Self {
            vptr: &raw const StringToIntHelper_VTABLE.0.0.slots as *const rt::Table,
            subject_: DirectHandle_String_::new(),
            raw_one_byte_subject_: subject,
            raw_two_byte_subject_: std::ptr::null::<u16>(),
            radix_: radix,
            cursor_: 0,
            length_: length,
            sign_: sign::kNone,
            leading_zero_: false,
            allow_binary_and_octal_prefixes_: false,
            allow_trailing_junk_: true,
            state_: state::kRunning,
        }
    }

    #[inline]
    pub unsafe fn new_u16_ptr(subject: *const u16, radix: i32, length: usize) -> Self {
        Self {
            vptr: &raw const StringToIntHelper_VTABLE.0.0.slots as *const rt::Table,
            subject_: DirectHandle_String_::new(),
            raw_one_byte_subject_: std::ptr::null::<u8>(),
            raw_two_byte_subject_: subject,
            radix_: radix,
            cursor_: 0,
            length_: length,
            sign_: sign::kNone,
            leading_zero_: false,
            allow_binary_and_octal_prefixes_: false,
            allow_trailing_junk_: true,
            state_: state::kRunning,
        }
    }

    // Used for the StringToBigInt operation.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, subject: DirectHandle_String_) {
        (*this).vptr = &raw const StringToIntHelper_VTABLE.0.0.slots as *const rt::Table;
        (*this).subject_ = subject;
        (*this).raw_one_byte_subject_ = std::ptr::null::<u8>();
        (*this).raw_two_byte_subject_ = std::ptr::null::<u16>();
        (*this).radix_ = 0;
        (*this).cursor_ = 0;
        (*this).length_ = 0;
        (*this).sign_ = sign::kNone;
        (*this).leading_zero_ = false;
        (*this).allow_binary_and_octal_prefixes_ = false;
        (*this).allow_trailing_junk_ = true;
        (*this).state_ = state::kRunning;
    }

    // Used for parsing BigInt literals, where the input is a Zone-allocated
    // buffer of one-byte digits, along with an optional radix prefix.
    #[inline]
    pub unsafe fn new(subject: *const u8, length: usize) -> Self {
        Self {
            vptr: &raw const StringToIntHelper_VTABLE.0.0.slots as *const rt::Table,
            subject_: DirectHandle_String_::new(),
            raw_one_byte_subject_: subject,
            raw_two_byte_subject_: std::ptr::null::<u16>(),
            radix_: 0,
            cursor_: 0,
            length_: length,
            sign_: sign::kNone,
            leading_zero_: false,
            allow_binary_and_octal_prefixes_: false,
            allow_trailing_junk_: true,
            state_: state::kRunning,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    // Subclass constructors should call these for configuration before calling
    // ParseInt().
    #[inline]
    pub unsafe fn set_allow_binary_and_octal_prefixes(this: *mut Self) {
        (*this).allow_binary_and_octal_prefixes_ = true;
    }

    #[inline]
    pub unsafe fn set_disallow_trailing_junk(this: *mut Self) { (*this).allow_trailing_junk_ = false; }

    #[inline]
    pub unsafe fn allow_trailing_junk(this: *mut Self) -> bool { (*this).allow_trailing_junk_ }

    #[inline]
    pub unsafe fn IsOneByte(this: *const Self) -> bool {
        if !(*this).raw_two_byte_subject_.is_null() {
            return false;
        }
        !(*this).raw_one_byte_subject_.is_null()
            || String_::IsOneByteRepresentationUnderneath((*this).subject_.op_deref())
    }

    #[inline]
    pub unsafe fn GetOneByteVector(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> Vector_const_u8 {
        if !(*this).raw_one_byte_subject_.is_null() {
            return Vector_const_u8::new_u8_ptr((*this).raw_one_byte_subject_, (*this).length_);
        }
        {
            let mut t_1 = rt::room!(String__FlatContent);
            String_::GetFlatContent(&raw mut t_1, (*this).subject_.op_arrow().op_arrow().op_arrow(), no_gc);
            String__FlatContent::ToOneByteVector(&raw mut t_1)
        }
    }

    #[inline]
    pub unsafe fn GetTwoByteVector(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> Vector_const_u16 {
        if !(*this).raw_two_byte_subject_.is_null() {
            return Vector_const_u16::new_u16_ptr((*this).raw_two_byte_subject_, (*this).length_);
        }
        {
            let mut t_1 = rt::room!(String__FlatContent);
            String_::GetFlatContent(&raw mut t_1, (*this).subject_.op_arrow().op_arrow().op_arrow(), no_gc);
            String__FlatContent::ToUC16Vector(&raw mut t_1)
        }
    }

    #[inline]
    pub unsafe fn radix(this: *mut Self) -> i32 { (*this).radix_ }

    #[inline]
    pub unsafe fn cursor(this: *mut Self) -> usize { (*this).cursor_ }

    #[inline]
    pub unsafe fn length(this: *mut Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn negative(this: *mut Self) -> bool { (*this).sign_ == sign::kNegative }

    #[inline]
    pub unsafe fn sign(this: *mut Self) -> Sign { (*this).sign_ }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> State { (*this).state_ }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, state: State) { (*this).state_ = state; }

    pub unsafe fn ParseInt(this: *mut Self) {
        let no_gc = DisallowGarbageCollection::new();
        if Self::IsOneByte(this) {
            let vector = Self::GetOneByteVector(this, &raw const no_gc);
            Self::DetectRadixInternal_u8(this, vector.begin(), vector.size());
            if (*this).state_ != state::kRunning {
                return;
            }
            ((**(this as *const *const StringToIntHelper_vtable)).ParseOneByte)(this, vector.begin());
        } else {
            let vector = Self::GetTwoByteVector(this, &raw const no_gc);
            Self::DetectRadixInternal_u16(this, vector.begin(), vector.size());
            if (*this).state_ != state::kRunning {
                return;
            }
            ((**(this as *const *const StringToIntHelper_vtable)).ParseTwoByte)(this, vector.begin());
        }
    }

    pub unsafe fn DetectRadixInternal_u8(this: *mut Self, mut current: *const u8, length: usize) {
        let start = current;
        (*this).length_ = length;
        let end: *const u8 = start.add(length);
        if !AdvanceToNonspace_u8(&raw mut current, end) {
            Self::set_state(this, state::kEmpty);
            return;
        }
        if *current == b'+' {
            // Ignore leading sign; skip following spaces.
            current = current.add(1);
            if current == end {
                Self::set_state(this, state::kJunk);
                return;
            }
            (*this).sign_ = sign::kPositive;
        } else if *current == b'-' {
            current = current.add(1);
            if current == end {
                Self::set_state(this, state::kJunk);
                return;
            }
            (*this).sign_ = sign::kNegative;
        }
        if (*this).radix_ == 0 {
            // Radix detection.
            (*this).radix_ = 10;
            if *current == b'0' {
                current = current.add(1);
                if current == end {
                    Self::set_state(this, state::kZero);
                    return;
                }
                if *current == b'x' || *current == b'X' {
                    (*this).radix_ = 16;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, state::kJunk);
                        return;
                    }
                } else if (*this).allow_binary_and_octal_prefixes_ && (*current == b'o' || *current == b'O') {
                    (*this).radix_ = 8;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, state::kJunk);
                        return;
                    }
                } else if (*this).allow_binary_and_octal_prefixes_ && (*current == b'b' || *current == b'B') {
                    (*this).radix_ = 2;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, state::kJunk);
                        return;
                    }
                } else {
                    (*this).leading_zero_ = true;
                }
            }
        } else if (*this).radix_ == 16 {
            if *current == b'0' {
                // Allow "0x" prefix.
                current = current.add(1);
                if current == end {
                    Self::set_state(this, state::kZero);
                    return;
                }
                if *current == b'x' || *current == b'X' {
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, state::kJunk);
                        return;
                    }
                } else {
                    (*this).leading_zero_ = true;
                }
            }
        }
        // Skip leading zeros.
        while *current == b'0' {
            (*this).leading_zero_ = true;
            current = current.add(1);
            if current == end {
                Self::set_state(this, state::kZero);
                return;
            }
        }
        // Detect leading zeros with junk after them, if allowed.
        if (*this).leading_zero_ && (*this).allow_trailing_junk_ && !isDigit(*current as i32, (*this).radix_) {
            Self::set_state(this, state::kZero);
            return;
        }
        if !(*this).leading_zero_ && !isDigit(*current as i32, (*this).radix_) {
            Self::set_state(this, state::kJunk);
            return;
        }
        (*this).cursor_ = rt::ptr_diff(current, start) as usize;
    }

    pub unsafe fn DetectRadixInternal_u16(this: *mut Self, mut current: *const u16, length: usize) {
        let start = current;
        (*this).length_ = length;
        let end: *const u16 = start.add(length);
        if !AdvanceToNonspace_u16(&raw mut current, end) {
            Self::set_state(this, state::kEmpty);
            return;
        }
        if *current == b'+' as u16 {
            // Ignore leading sign; skip following spaces.
            current = current.add(1);
            if current == end {
                Self::set_state(this, state::kJunk);
                return;
            }
            (*this).sign_ = sign::kPositive;
        } else if *current == b'-' as u16 {
            current = current.add(1);
            if current == end {
                Self::set_state(this, state::kJunk);
                return;
            }
            (*this).sign_ = sign::kNegative;
        }
        if (*this).radix_ == 0 {
            // Radix detection.
            (*this).radix_ = 10;
            if *current == b'0' as u16 {
                current = current.add(1);
                if current == end {
                    Self::set_state(this, state::kZero);
                    return;
                }
                if *current == b'x' as u16 || *current == b'X' as u16 {
                    (*this).radix_ = 16;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, state::kJunk);
                        return;
                    }
                } else if (*this).allow_binary_and_octal_prefixes_
                    && (*current == b'o' as u16 || *current == b'O' as u16)
                {
                    (*this).radix_ = 8;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, state::kJunk);
                        return;
                    }
                } else if (*this).allow_binary_and_octal_prefixes_
                    && (*current == b'b' as u16 || *current == b'B' as u16)
                {
                    (*this).radix_ = 2;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, state::kJunk);
                        return;
                    }
                } else {
                    (*this).leading_zero_ = true;
                }
            }
        } else if (*this).radix_ == 16 {
            if *current == b'0' as u16 {
                // Allow "0x" prefix.
                current = current.add(1);
                if current == end {
                    Self::set_state(this, state::kZero);
                    return;
                }
                if *current == b'x' as u16 || *current == b'X' as u16 {
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, state::kJunk);
                        return;
                    }
                } else {
                    (*this).leading_zero_ = true;
                }
            }
        }
        // Skip leading zeros.
        while *current == b'0' as u16 {
            (*this).leading_zero_ = true;
            current = current.add(1);
            if current == end {
                Self::set_state(this, state::kZero);
                return;
            }
        }
        // Detect leading zeros with junk after them, if allowed.
        if (*this).leading_zero_ && (*this).allow_trailing_junk_ && !isDigit(*current as i32, (*this).radix_) {
            Self::set_state(this, state::kZero);
            return;
        }
        if !(*this).leading_zero_ && !isDigit(*current as i32, (*this).radix_) {
            Self::set_state(this, state::kJunk);
            return;
        }
        (*this).cursor_ = rt::ptr_diff(current, start) as usize;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberParseIntHelper {
    pub base: StringToIntHelper,
    pub result_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberParseIntHelper_vtable {
    pub destroy: unsafe fn(*mut NumberParseIntHelper),
    pub delete: unsafe fn(*mut NumberParseIntHelper),
    pub ParseOneByte: unsafe fn(*mut NumberParseIntHelper, *const u8),
    pub ParseTwoByte: unsafe fn(*mut NumberParseIntHelper, *const u16),
}

pub static NumberParseIntHelper_VTABLE: rt::Const<(rt::VTable<NumberParseIntHelper_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NumberParseIntHelper_vtable {
            destroy: NumberParseIntHelper::dtor,
            delete: |p0| unsafe {
                NumberParseIntHelper::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ParseOneByte: NumberParseIntHelper::ParseOneByte,
            ParseTwoByte: NumberParseIntHelper::ParseTwoByte,
        },
    },));

impl NumberParseIntHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringToIntHelper::dtor(this as *mut StringToIntHelper); }

    #[inline]
    pub unsafe fn new(string: DirectHandle_String_, radix: i32) -> Self {
        let mut this = Self { base: rt::room!(StringToIntHelper), result_: 0.0 };
        StringToIntHelper::ctor_i32(&raw mut this as *mut StringToIntHelper, string, radix);
        this.base.vptr = &raw const NumberParseIntHelper_VTABLE.0.0.slots as *const rt::Table;
        this.result_ = 0.0;
        this
    }

    #[inline]
    pub unsafe fn new_u8_ptr(string: *const u8, radix: i32, length: usize) -> Self {
        let mut this = Self { base: StringToIntHelper::new_i32(string, radix, length), result_: 0.0 };
        this.base.vptr = &raw const NumberParseIntHelper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_u16_ptr(string: *const u16, radix: i32, length: usize) -> Self {
        let mut this = Self { base: StringToIntHelper::new_u16_ptr(string, radix, length), result_: 0.0 };
        this.base.vptr = &raw const NumberParseIntHelper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ParseInternal_u8(this: *mut Self, start: *const u8) {
        let current: *const u8 = start.add(StringToIntHelper::cursor(this as *mut StringToIntHelper));
        let end: *const u8 = start.add(StringToIntHelper::length(this as *mut StringToIntHelper));
        if StringToIntHelper::radix(this as *mut StringToIntHelper) == 10 {
            Self::HandleBaseTenCase_u8(this, current, end);
            return;
        }
        if IsPowerOfTwo_i32(StringToIntHelper::radix(this as *mut StringToIntHelper)) {
            (*this).result_ = Self::HandlePowerOfTwoCase_u8(this, current, end);
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
            return;
        }
        Self::HandleGenericCase_u8(this, current, end);
    }

    #[inline]
    pub unsafe fn ParseInternal_u16(this: *mut Self, start: *const u16) {
        let current: *const u16 = start.add(StringToIntHelper::cursor(this as *mut StringToIntHelper));
        let end: *const u16 = start.add(StringToIntHelper::length(this as *mut StringToIntHelper));
        if StringToIntHelper::radix(this as *mut StringToIntHelper) == 10 {
            Self::HandleBaseTenCase_u16(this, current, end);
            return;
        }
        if IsPowerOfTwo_i32(StringToIntHelper::radix(this as *mut StringToIntHelper)) {
            (*this).result_ = Self::HandlePowerOfTwoCase_u16(this, current, end);
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
            return;
        }
        Self::HandleGenericCase_u16(this, current, end);
    }

    #[inline]
    pub unsafe fn ParseOneByte(this: *mut Self, start: *const u8) { Self::ParseInternal_u8(this, start); }

    #[inline]
    pub unsafe fn ParseTwoByte(this: *mut Self, start: *const u16) { Self::ParseInternal_u16(this, start); }

    #[inline]
    pub unsafe fn GetResult(this: *mut Self) -> f64 {
        StringToIntHelper::ParseInt(this as *mut StringToIntHelper);
        match StringToIntHelper::state(this as *mut StringToIntHelper) {
            state::kJunk | state::kEmpty => return JunkStringValue(),
            state::kZero => return SignedZero(StringToIntHelper::negative(this as *mut StringToIntHelper)),
            state::kDone => {
                return if StringToIntHelper::negative(this as *mut StringToIntHelper) {
                    -(*this).result_
                } else {
                    (*this).result_
                };
            }
            state::kError | state::kRunning => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn HandlePowerOfTwoCase_u8(this: *mut Self, current: *const u8, end: *const u8) -> f64 {
        let allow_trailing_junk: bool = true;
        // GetResult() will take care of the sign bit, so ignore it for now.
        let negative: bool = false;
        match StringToIntHelper::radix(this as *mut StringToIntHelper) {
            2 => InternalStringToIntDouble_1_u8(current, end, negative, allow_trailing_junk),
            4 => InternalStringToIntDouble_2_u8(current, end, negative, allow_trailing_junk),
            8 => InternalStringToIntDouble_3_u8(current, end, negative, allow_trailing_junk),
            16 => InternalStringToIntDouble_4_u8(current, end, negative, allow_trailing_junk),
            32 => InternalStringToIntDouble_5_u8(current, end, negative, allow_trailing_junk),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn HandlePowerOfTwoCase_u16(this: *mut Self, current: *const u16, end: *const u16) -> f64 {
        let allow_trailing_junk: bool = true;
        // GetResult() will take care of the sign bit, so ignore it for now.
        let negative: bool = false;
        match StringToIntHelper::radix(this as *mut StringToIntHelper) {
            2 => InternalStringToIntDouble_1_u16(current, end, negative, allow_trailing_junk),
            4 => InternalStringToIntDouble_2_u16(current, end, negative, allow_trailing_junk),
            8 => InternalStringToIntDouble_3_u16(current, end, negative, allow_trailing_junk),
            16 => InternalStringToIntDouble_4_u16(current, end, negative, allow_trailing_junk),
            32 => InternalStringToIntDouble_5_u16(current, end, negative, allow_trailing_junk),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn HandleBaseTenCase_u8(this: *mut Self, current: *const u8, end: *const u8) {
        // fast_float takes a char/char16_t instead of a uint8_t/uint16_t. Cast the
        // pointers to match.
        let current_uc = current as *const i8;
        let end_uc = end as *const i8;
        // Use '0' as the decimal point so that after scanning the integer digits,
        // fast_float never matches a fractional part (since the integer loop stops
        // at a non-digit, which cannot be '0'), while chars_format::fixed disables
        // exponent parsing.
        let ret_ = from_chars_advanced_f64_i8_i8_ptr(
            current_uc,
            end_uc,
            &raw mut (*this).result_,
            NumberParseIntHelper_HandleBaseTenCase_u8_kOptions,
        );
        StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
    }

    #[inline]
    pub unsafe fn HandleBaseTenCase_u16(this: *mut Self, current: *const u16, end: *const u16) {
        // fast_float takes a char/char16_t instead of a uint8_t/uint16_t. Cast the
        // pointers to match.
        let current_uc = current;
        let end_uc = end;
        // Use '0' as the decimal point so that after scanning the integer digits,
        // fast_float never matches a fractional part (since the integer loop stops
        // at a non-digit, which cannot be '0'), while chars_format::fixed disables
        // exponent parsing.
        let ret_ = from_chars_advanced_f64_u16_u16_ptr(
            current_uc,
            end_uc,
            &raw mut (*this).result_,
            NumberParseIntHelper_HandleBaseTenCase_u16_kOptions,
        );
        StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
    }
}

// Use '0' as the decimal point so that after scanning the integer digits,
// fast_float never matches a fractional part (since the integer loop stops
// at a non-digit, which cannot be '0'), while chars_format::fixed disables
// exponent parsing.
pub const NumberParseIntHelper_HandleBaseTenCase_u16_kOptions: parse_options_t_u16 =
    parse_options_t_u16 { format: 20, decimal_point: 48, base: 10 };

pub const NumberParseIntHelper_HandleBaseTenCase_u8_kOptions: parse_options =
    parse_options { format: 20, decimal_point: 48, base: 10 };

impl NumberParseIntHelper {
    pub unsafe fn HandleGenericCase_u8(this: *mut Self, mut current: *const u8, end: *const u8) {
        let lim_0: i32 = (b'0' as i32).wrapping_add(if StringToIntHelper::radix(this as *mut StringToIntHelper) < 10 {
            StringToIntHelper::radix(this as *mut StringToIntHelper)
        } else {
            10
        });
        let lim_a: i32 =
            (b'a' as i32).wrapping_add(StringToIntHelper::radix(this as *mut StringToIntHelper).wrapping_sub(10));
        let lim_A: i32 =
            (b'A' as i32).wrapping_add(StringToIntHelper::radix(this as *mut StringToIntHelper).wrapping_sub(10));
        let mut done: bool = false;
        loop {
            // Parse the longest part of the string starting at {current}
            // possible while keeping the multiplier, and thus the part
            // itself, within 32 bits.
            let mut part: u32 = 0;
            let mut multiplier: u32 = 1;
            loop {
                let mut d: u32 = 0;
                if *current >= b'0' && (*current as i32) < lim_0 {
                    d = (*current as i32).wrapping_sub(b'0' as i32) as u32;
                } else if *current >= b'a' && (*current as i32) < lim_a {
                    d = (*current as i32).wrapping_sub(b'a' as i32).wrapping_add(10) as u32;
                } else if *current >= b'A' && (*current as i32) < lim_A {
                    d = (*current as i32).wrapping_sub(b'A' as i32).wrapping_add(10) as u32;
                } else {
                    done = true;
                    break;
                }
                // Update the value of the part as long as the multiplier fits
                // in 32 bits. When we can't guarantee that the next iteration
                // will not overflow the multiplier, we stop parsing the part
                // by leaving the loop.
                let kMaximumMultiplier: u32 = kMaxUInt32 / 36;
                let m: u32 = multiplier.wrapping_mul(StringToIntHelper::radix(this as *mut StringToIntHelper) as u32);
                if m > kMaximumMultiplier {
                    break;
                }
                part =
                    part.wrapping_mul(StringToIntHelper::radix(this as *mut StringToIntHelper) as u32).wrapping_add(d);
                multiplier = m;
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            (*this).result_ = (*this).result_ * multiplier as f64 + part as f64;
            if done {
                break;
            }
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && AdvanceToNonspace_u8(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kJunk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
    }

    pub unsafe fn HandleGenericCase_u16(this: *mut Self, mut current: *const u16, end: *const u16) {
        let lim_0: i32 = (b'0' as i32).wrapping_add(if StringToIntHelper::radix(this as *mut StringToIntHelper) < 10 {
            StringToIntHelper::radix(this as *mut StringToIntHelper)
        } else {
            10
        });
        let lim_a: i32 =
            (b'a' as i32).wrapping_add(StringToIntHelper::radix(this as *mut StringToIntHelper).wrapping_sub(10));
        let lim_A: i32 =
            (b'A' as i32).wrapping_add(StringToIntHelper::radix(this as *mut StringToIntHelper).wrapping_sub(10));
        let mut done: bool = false;
        loop {
            // Parse the longest part of the string starting at {current}
            // possible while keeping the multiplier, and thus the part
            // itself, within 32 bits.
            let mut part: u32 = 0;
            let mut multiplier: u32 = 1;
            loop {
                let mut d: u32 = 0;
                if *current >= b'0' as u16 && (*current as i32) < lim_0 {
                    d = (*current as i32).wrapping_sub(b'0' as i32) as u32;
                } else if *current >= b'a' as u16 && (*current as i32) < lim_a {
                    d = (*current as i32).wrapping_sub(b'a' as i32).wrapping_add(10) as u32;
                } else if *current >= b'A' as u16 && (*current as i32) < lim_A {
                    d = (*current as i32).wrapping_sub(b'A' as i32).wrapping_add(10) as u32;
                } else {
                    done = true;
                    break;
                }
                // Update the value of the part as long as the multiplier fits
                // in 32 bits. When we can't guarantee that the next iteration
                // will not overflow the multiplier, we stop parsing the part
                // by leaving the loop.
                let kMaximumMultiplier: u32 = kMaxUInt32 / 36;
                let m: u32 = multiplier.wrapping_mul(StringToIntHelper::radix(this as *mut StringToIntHelper) as u32);
                if m > kMaximumMultiplier {
                    break;
                }
                part =
                    part.wrapping_mul(StringToIntHelper::radix(this as *mut StringToIntHelper) as u32).wrapping_add(d);
                multiplier = m;
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            (*this).result_ = (*this).result_ * multiplier as f64 + part as f64;
            if done {
                break;
            }
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && AdvanceToNonspace_u16(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kJunk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
    }
}

// Converts a string to a double value.
pub unsafe fn InternalStringToDouble_u8(
    mut current: *const u8,
    end: *const u8,
    flag: ConversionFlag,
    empty_string_val: f64,
) -> f64 {
    // To make sure that iterator dereferencing is valid the following
    // convention is used:
    // 1. Each '++current' statement is followed by check for equality to 'end'.
    // 2. If AdvanceToNonspace returned false then current == end.
    // 3. If 'current' becomes be equal to 'end' the function returns or goes to
    // 'parsing_done'.
    // 4. 'current' is not dereferenced after the 'parsing_done' label.
    // 5. Code before 'parsing_done' may rely on 'current != end'.
    if !AdvanceToNonspace_u8(&raw mut current, end) {
        return empty_string_val;
    }
    // The non-decimal prefix has to be the first thing after any whitespace,
    // so check for this first.
    if flag as i32 == ALLOW_NON_DECIMAL_PREFIX as i32 {
        // Copy the current iterator, so that on a failure to find the prefix, we
        // rewind to the start.
        let mut prefixed = current;
        if *prefixed == b'0' {
            prefixed = prefixed.add(1);
            if prefixed == end {
                return 0.0;
            }
            if *prefixed == b'x' || *prefixed == b'X' {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    return JunkStringValue();
                }
                return InternalStringToIntDouble_4_u8(prefixed, end, false, false);
            } else if *prefixed == b'o' || *prefixed == b'O' {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    return JunkStringValue();
                }
                return InternalStringToIntDouble_3_u8(prefixed, end, false, false);
            } else if *prefixed == b'b' || *prefixed == b'B' {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    return JunkStringValue();
                }
                return InternalStringToIntDouble_1_u8(prefixed, end, false, false);
            }
        }
    }
    // From here we are parsing a StrDecimalLiteral, as per
    // https://tc39.es/ecma262/#sec-tonumber-applied-to-the-string-type
    let allow_trailing_junk: bool = flag as i32 == ALLOW_TRAILING_JUNK as i32;
    let mut value = 0.0f64;
    // fast_float takes a char/char16_t instead of a uint8_t/uint16_t. Cast the
    // pointers to match.
    let current_uc = current as *const i8;
    let end_uc = end as *const i8;
    let ret_ =
        from_chars_advanced_f64_i8_i8_ptr(current_uc, end_uc, &raw mut value, InternalStringToDouble_u8_kOptions);
    if ret_.ptr == end_uc {
        return value;
    }
    if ret_.ptr > current_uc {
        current = ret_.ptr as *const u8;
        if !allow_trailing_junk && AdvanceToNonspace_u8(&raw mut current, end) {
            return JunkStringValue();
        }
        return value;
    }
    let on_1 = *current;
    match on_1 {
        b'+' | 73 => {
            if on_1 == b'+' {
                // Ignore leading plus sign.
                current = current.add(1);
                if current == end {
                    return JunkStringValue();
                }
                if *current as i32 != (*InternalStringToDouble_u8_kInfinityString.p())[0] as i32 {
                    return JunkStringValue();
                }
            }
            if !SubStringEquals_u8(&raw mut current, end, InternalStringToDouble_u8_kInfinityString.p() as *const i8) {
                return JunkStringValue();
            }
            if !allow_trailing_junk && AdvanceToNonspace_u8(&raw mut current, end) {
                return JunkStringValue();
            }
            f64::INFINITY
        }
        b'-' => {
            current = current.add(1);
            if current == end {
                return JunkStringValue();
            }
            if *current as i32 != (*InternalStringToDouble_u8_kInfinityString.p())[0] as i32 {
                return JunkStringValue();
            }
            if !SubStringEquals_u8(&raw mut current, end, InternalStringToDouble_u8_kInfinityString.p() as *const i8) {
                return JunkStringValue();
            }
            if !allow_trailing_junk && AdvanceToNonspace_u8(&raw mut current, end) {
                return JunkStringValue();
            }
            -f64::INFINITY
        }
        _ => JunkStringValue(),
    }
}

pub unsafe fn InternalStringToDouble_u16(
    mut current: *const u16,
    end: *const u16,
    flag: ConversionFlag,
    empty_string_val: f64,
) -> f64 {
    // To make sure that iterator dereferencing is valid the following
    // convention is used:
    // 1. Each '++current' statement is followed by check for equality to 'end'.
    // 2. If AdvanceToNonspace returned false then current == end.
    // 3. If 'current' becomes be equal to 'end' the function returns or goes to
    // 'parsing_done'.
    // 4. 'current' is not dereferenced after the 'parsing_done' label.
    // 5. Code before 'parsing_done' may rely on 'current != end'.
    if !AdvanceToNonspace_u16(&raw mut current, end) {
        return empty_string_val;
    }
    // The non-decimal prefix has to be the first thing after any whitespace,
    // so check for this first.
    if flag as i32 == ALLOW_NON_DECIMAL_PREFIX as i32 {
        // Copy the current iterator, so that on a failure to find the prefix, we
        // rewind to the start.
        let mut prefixed = current;
        if *prefixed == b'0' as u16 {
            prefixed = prefixed.add(1);
            if prefixed == end {
                return 0.0;
            }
            if *prefixed == b'x' as u16 || *prefixed == b'X' as u16 {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    return JunkStringValue();
                }
                return InternalStringToIntDouble_4_u16(prefixed, end, false, false);
            } else if *prefixed == b'o' as u16 || *prefixed == b'O' as u16 {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    return JunkStringValue();
                }
                return InternalStringToIntDouble_3_u16(prefixed, end, false, false);
            } else if *prefixed == b'b' as u16 || *prefixed == b'B' as u16 {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    return JunkStringValue();
                }
                return InternalStringToIntDouble_1_u16(prefixed, end, false, false);
            }
        }
    }
    // From here we are parsing a StrDecimalLiteral, as per
    // https://tc39.es/ecma262/#sec-tonumber-applied-to-the-string-type
    let allow_trailing_junk: bool = flag as i32 == ALLOW_TRAILING_JUNK as i32;
    let mut value = 0.0f64;
    // fast_float takes a char/char16_t instead of a uint8_t/uint16_t. Cast the
    // pointers to match.
    let current_uc = current;
    let end_uc = end;
    let ret_ =
        from_chars_advanced_f64_u16_u16_ptr(current_uc, end_uc, &raw mut value, InternalStringToDouble_u16_kOptions);
    if ret_.ptr == end_uc {
        return value;
    }
    if ret_.ptr > current_uc {
        current = ret_.ptr;
        if !allow_trailing_junk && AdvanceToNonspace_u16(&raw mut current, end) {
            return JunkStringValue();
        }
        return value;
    }
    let on_1 = *current;
    match on_1 {
        43 /* '+' */ | 73 => {
            if on_1 == 43 /* '+' */ {
                // Ignore leading plus sign.
                current = current.add(1);
                if current == end {
                    return JunkStringValue();
                }
                if *current as i32 != (*InternalStringToDouble_u16_kInfinityString.p())[0] as i32 {
                    return JunkStringValue();
                }
            }
            if !SubStringEquals_u16(&raw mut current, end, InternalStringToDouble_u16_kInfinityString.p() as *const i8) {
                return JunkStringValue();
            }
            if !allow_trailing_junk && AdvanceToNonspace_u16(&raw mut current, end) {
                return JunkStringValue();
            }
            f64::INFINITY
        }
        45 /* '-' */ => {
            current = current.add(1);
            if current == end {
                return JunkStringValue();
            }
            if *current as i32 != (*InternalStringToDouble_u16_kInfinityString.p())[0] as i32 {
                return JunkStringValue();
            }
            if !SubStringEquals_u16(&raw mut current, end, InternalStringToDouble_u16_kInfinityString.p() as *const i8) {
                return JunkStringValue();
            }
            if !allow_trailing_junk && AdvanceToNonspace_u16(&raw mut current, end) {
                return JunkStringValue();
            }
            -f64::INFINITY
        }
        _ => JunkStringValue(),
    }
}

pub const InternalStringToDouble_u16_kOptions: parse_options_t_u16 =
    parse_options_t_u16 { format: 149, decimal_point: 46, base: 10 };

pub const InternalStringToDouble_u8_kOptions: parse_options =
    parse_options { format: 149, decimal_point: 46, base: 10 };

pub static InternalStringToDouble_u8_kInfinityString: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Infinity"));

pub static InternalStringToDouble_u16_kInfinityString: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Infinity"));

pub unsafe fn StringToDouble(str_: *const i8, flags: ConversionFlag, empty_string_val: f64) -> f64 {
    // We use {base::OneByteVector} instead of {std::string_view} to avoid
    // instantiating the InternalStringToDouble() template for {const char*} as
    // well.
    StringToDouble_Vector_const_u8(OneByteVector(str_), flags, empty_string_val)
}

pub unsafe fn StringToDouble_Vector_const_u8(
    str_: Vector_const_u8,
    flags: ConversionFlag,
    empty_string_val: f64,
) -> f64 {
    InternalStringToDouble_u8(str_.begin(), str_.end(), flags, empty_string_val)
}

pub unsafe fn StringToDouble_Vector_const_u16(
    str_: Vector_const_u16,
    flags: ConversionFlag,
    empty_string_val: f64,
) -> f64 {
    InternalStringToDouble_u16(str_.begin(), str_.end(), flags, empty_string_val)
}

pub unsafe fn BinaryStringToDouble(str_: Vector_const_u8) -> f64 {
    InternalStringToIntDouble_1_u8(str_.begin().add(2), str_.end(), false, false)
}

pub unsafe fn OctalStringToDouble(str_: Vector_const_u8) -> f64 {
    InternalStringToIntDouble_3_u8(str_.begin().add(2), str_.end(), false, false)
}

pub unsafe fn HexStringToDouble(str_: Vector_const_u8) -> f64 {
    InternalStringToIntDouble_4_u8(str_.begin().add(2), str_.end(), false, false)
}

pub unsafe fn ImplicitOctalStringToDouble(str_: Vector_const_u8) -> f64 {
    InternalStringToIntDouble_3_u8(str_.begin(), str_.end(), false, false)
}

pub unsafe fn StringToInt(isolate: *mut Isolate, string: DirectHandle_String_, radix: i32) -> f64 {
    let mut helper = NumberParseIntHelper::new(string, radix);
    NumberParseIntHelper::GetResult(&raw mut helper)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToBigIntHelper_Isolate {
    pub base: StringToIntHelper,
    pub isolate_: *mut Isolate,
    pub accumulator_: FromStringAccumulator,
    pub behavior_: StringToBigIntHelper_Isolate_Behavior,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToBigIntHelper_Isolate_vtable {
    pub destroy: unsafe fn(*mut StringToBigIntHelper_Isolate),
    pub delete: unsafe fn(*mut StringToBigIntHelper_Isolate),
    pub ParseOneByte: unsafe fn(*mut StringToBigIntHelper_Isolate, *const u8),
    pub ParseTwoByte: unsafe fn(*mut StringToBigIntHelper_Isolate, *const u16),
}

impl rt::Destroy for StringToBigIntHelper_Isolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringToBigIntHelper_Isolate) { StringToBigIntHelper_Isolate::dtor(this) }
}

pub static StringToBigIntHelper_Isolate_VTABLE: rt::Const<(rt::VTable<StringToBigIntHelper_Isolate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringToBigIntHelper_Isolate_vtable {
            destroy: StringToBigIntHelper_Isolate::dtor,
            delete: |p0| unsafe {
                StringToBigIntHelper_Isolate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ParseOneByte: StringToBigIntHelper_Isolate::ParseOneByte,
            ParseTwoByte: StringToBigIntHelper_Isolate::ParseTwoByte,
        },
    },));

impl StringToBigIntHelper_Isolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringToBigIntHelper_Isolate_VTABLE.0.0.slots as *const rt::Table;
        FromStringAccumulator::dtor(&raw mut (*this).accumulator_);
        StringToIntHelper::dtor(this as *mut StringToIntHelper);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToBigIntHelper_LocalIsolate {
    pub base: StringToIntHelper,
    pub isolate_: *mut LocalIsolate,
    pub accumulator_: FromStringAccumulator,
    pub behavior_: StringToBigIntHelper_LocalIsolate_Behavior,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToBigIntHelper_LocalIsolate_vtable {
    pub destroy: unsafe fn(*mut StringToBigIntHelper_LocalIsolate),
    pub delete: unsafe fn(*mut StringToBigIntHelper_LocalIsolate),
    pub ParseOneByte: unsafe fn(*mut StringToBigIntHelper_LocalIsolate, *const u8),
    pub ParseTwoByte: unsafe fn(*mut StringToBigIntHelper_LocalIsolate, *const u16),
}

impl rt::Destroy for StringToBigIntHelper_LocalIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringToBigIntHelper_LocalIsolate) { StringToBigIntHelper_LocalIsolate::dtor(this) }
}

pub static StringToBigIntHelper_LocalIsolate_VTABLE: rt::Const<
    (rt::VTable<StringToBigIntHelper_LocalIsolate_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringToBigIntHelper_LocalIsolate_vtable {
        destroy: StringToBigIntHelper_LocalIsolate::dtor,
        delete: |p0| unsafe {
            StringToBigIntHelper_LocalIsolate::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ParseOneByte: StringToBigIntHelper_LocalIsolate::ParseOneByte,
        ParseTwoByte: StringToBigIntHelper_LocalIsolate::ParseTwoByte,
    },
},));

impl StringToBigIntHelper_LocalIsolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringToBigIntHelper_LocalIsolate_VTABLE.0.0.slots as *const rt::Table;
        FromStringAccumulator::dtor(&raw mut (*this).accumulator_);
        StringToIntHelper::dtor(this as *mut StringToIntHelper);
    }
}

pub type StringToBigIntHelper_Isolate_Behavior = i32;
pub mod string_to_big_int_helper_isolate_behavior {
    pub const kStringToBigInt: i32 = 0;
    pub const kLiteral: i32 = 1;
}

pub type StringToBigIntHelper_LocalIsolate_Behavior = i32;
pub mod string_to_big_int_helper_local_isolate_behavior {
    pub const kStringToBigInt: i32 = 0;
    pub const kLiteral: i32 = 1;
}

impl StringToBigIntHelper_Isolate {
    // Used for StringToBigInt operation (BigInt constructor and == operator).
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, string: DirectHandle_String_) {
        StringToIntHelper::ctor(this as *mut StringToIntHelper, string);
        (*this).base.vptr = &raw const StringToBigIntHelper_Isolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).accumulator_ =
            FromStringAccumulator::new(BigIntBase::kMaxLength, Processor::platform(Isolate::bigint_processor(isolate)));
        (*this).behavior_ = string_to_big_int_helper_isolate_behavior::kStringToBigInt;
        StringToIntHelper::set_allow_binary_and_octal_prefixes(this as *mut StringToIntHelper);
        StringToIntHelper::set_disallow_trailing_junk(this as *mut StringToIntHelper);
    }

    // Used for parsing BigInt literals, where the input is a buffer of
    // one-byte ASCII digits, along with an optional radix prefix.
    #[inline]
    pub unsafe fn ctor_u8_ptr(this: *mut Self, isolate: *mut Isolate, string: *const u8, length: usize) {
        *(this as *mut StringToIntHelper) = StringToIntHelper::new(string, length);
        (*this).base.vptr = &raw const StringToBigIntHelper_Isolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).accumulator_ =
            FromStringAccumulator::new(BigIntBase::kMaxLength, Processor::platform(Isolate::bigint_processor(isolate)));
        (*this).behavior_ = string_to_big_int_helper_isolate_behavior::kLiteral;
        StringToIntHelper::set_allow_binary_and_octal_prefixes(this as *mut StringToIntHelper);
    }
}

impl StringToBigIntHelper_LocalIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut LocalIsolate, string: *const u8, length: usize) {
        *(this as *mut StringToIntHelper) = StringToIntHelper::new(string, length);
        (*this).base.vptr = &raw const StringToBigIntHelper_LocalIsolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).accumulator_ = FromStringAccumulator::new(
            BigIntBase::kMaxLength,
            Processor::platform(LocalIsolate::bigint_processor(isolate)),
        );
        (*this).behavior_ = string_to_big_int_helper_local_isolate_behavior::kLiteral;
        StringToIntHelper::set_allow_binary_and_octal_prefixes(this as *mut StringToIntHelper);
    }
}

impl StringToBigIntHelper_Isolate {
    #[inline]
    pub unsafe fn ParseOneByte(this: *mut Self, start: *const u8) { Self::ParseInternal_u8(this, start); }
}

impl StringToBigIntHelper_LocalIsolate {
    #[inline]
    pub unsafe fn ParseOneByte(this: *mut Self, start: *const u8) { Self::ParseInternal_u8(this, start); }
}

impl StringToBigIntHelper_Isolate {
    #[inline]
    pub unsafe fn ParseTwoByte(this: *mut Self, start: *const u16) { Self::ParseInternal_u16(this, start); }
}

impl StringToBigIntHelper_LocalIsolate {
    #[inline]
    pub unsafe fn ParseTwoByte(this: *mut Self, start: *const u16) { Self::ParseInternal_u16(this, start); }
}

impl StringToBigIntHelper_Isolate {
    #[inline]
    pub unsafe fn GetResult(this: *mut Self) -> MaybeHandle_BigInt {
        StringToIntHelper::ParseInt(this as *mut StringToIntHelper);
        if (*this).behavior_ == string_to_big_int_helper_isolate_behavior::kStringToBigInt
            && StringToIntHelper::sign(this as *mut StringToIntHelper) != sign::kNone
            && StringToIntHelper::radix(this as *mut StringToIntHelper) != 10
        {
            return MaybeHandle_BigInt::new();
        }
        if StringToIntHelper::state(this as *mut StringToIntHelper) == state::kEmpty {
            if (*this).behavior_ == string_to_big_int_helper_isolate_behavior::kStringToBigInt {
                StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kZero);
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        match StringToIntHelper::state(this as *mut StringToIntHelper) {
            state::kJunk | state::kError => return MaybeHandle_BigInt::new(),
            state::kZero => {
                return MaybeHandle_BigInt::new_BigInt(BigInt::Zero_Isolate(
                    Self::isolate(this),
                    Self::allocation_type(this),
                ));
            }
            state::kDone => {
                return BigInt::Allocate_Isolate(
                    Self::isolate(this),
                    &raw mut (*this).accumulator_,
                    StringToIntHelper::negative(this as *mut StringToIntHelper),
                    Self::allocation_type(this),
                );
            }
            state::kEmpty | state::kRunning => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl StringToBigIntHelper_LocalIsolate {
    #[inline]
    pub unsafe fn GetResult(this: *mut Self) -> MaybeHandle_BigInt {
        StringToIntHelper::ParseInt(this as *mut StringToIntHelper);
        if (*this).behavior_ == string_to_big_int_helper_local_isolate_behavior::kStringToBigInt
            && StringToIntHelper::sign(this as *mut StringToIntHelper) != sign::kNone
            && StringToIntHelper::radix(this as *mut StringToIntHelper) != 10
        {
            return MaybeHandle_BigInt::new();
        }
        if StringToIntHelper::state(this as *mut StringToIntHelper) == state::kEmpty {
            if (*this).behavior_ == string_to_big_int_helper_local_isolate_behavior::kStringToBigInt {
                StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kZero);
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        match StringToIntHelper::state(this as *mut StringToIntHelper) {
            state::kJunk | state::kError => return MaybeHandle_BigInt::new(),
            state::kZero => {
                return MaybeHandle_BigInt::new_BigInt(BigInt::Zero_LocalIsolate(
                    Self::isolate(this),
                    Self::allocation_type(this),
                ));
            }
            state::kDone => {
                return BigInt::Allocate_LocalIsolate(
                    Self::isolate(this),
                    &raw mut (*this).accumulator_,
                    StringToIntHelper::negative(this as *mut StringToIntHelper),
                    Self::allocation_type(this),
                );
            }
            state::kEmpty | state::kRunning => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // Used for converting BigInt literals. The scanner has already checked
    // that the literal is valid and not too big, so this always succeeds.
    #[inline]
    pub unsafe fn DecimalString(this: *mut Self, processor: *mut Processor) -> pair_SandboxChars_u32 {
        StringToIntHelper::ParseInt(this as *mut StringToIntHelper);
        if StringToIntHelper::state(this as *mut StringToIntHelper) == state::kZero {
            // Input may have been "0x0" or similar.
            let mut out = SandboxChars::new_SandboxFreeDeleter_0(SandboxAllocArray_u8(1));
            let _out = rt::guard(&raw mut out);
            *out.get() = b'0';
            return pair_SandboxChars_u32::new_SandboxChars_i32_0(&raw mut out, &mut 1);
        }
        let num_digits = FromStringAccumulator::ResultLength(&raw mut (*this).accumulator_);
        let kStackStorageSize: u32 = FromStringAccumulator::kStackParts;
        rt::large!(stack_storage, [usize; 8]);
        let mut sandbox_storage = unique_ptr_usize_array_Deleter::new_Deleter_0(
            std::ptr::null_mut::<rt::c_void>(),
            Platform_Deleter::new(Processor::platform(processor)),
        );
        let _sandbox_storage = rt::guard(&raw mut sandbox_storage);
        let mut digit_storage = std::ptr::null_mut::<usize>();
        if num_digits <= kStackStorageSize {
            digit_storage = stack_storage as *mut usize;
        } else {
            let this_1 = Processor::platform(processor);
            unique_ptr_usize_array_Deleter::reset_usize_ptr_0(
                &raw mut sandbox_storage,
                ((**(this_1 as *const *const Platform_vtable)).Allocate)(this_1, num_digits as usize),
            );
            digit_storage = sandbox_storage.get();
        }
        let mut digits = RWDigits::new(digit_storage, num_digits);
        let mut status = Processor::FromString(processor, digits, &raw mut (*this).accumulator_);
        let mut num_chars = ToStringResultLength(digits.base, 10, false);
        let mut out = SandboxChars::new_SandboxFreeDeleter_0(SandboxAllocArray_u8(num_chars as usize));
        let _out_2 = rt::guard(&raw mut out);
        let chars = out.get() as *mut i8;
        status = Processor::ToString(processor, chars, &raw mut num_chars, &raw mut digits.base, 10, false);
        pair_SandboxChars_u32::new_SandboxChars_u32_ref_0(&raw mut out, &raw mut num_chars)
    }
}

impl StringToBigIntHelper_Isolate {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}

impl StringToBigIntHelper_LocalIsolate {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut LocalIsolate { (*this).isolate_ }
}

impl StringToBigIntHelper_Isolate {
    #[inline]
    pub unsafe fn ParseInternal_u8(this: *mut Self, start: *const u8) {
        let mut current: *const u8 = start.add(StringToIntHelper::cursor(this as *mut StringToIntHelper));
        let end: *const u8 = start.add(StringToIntHelper::length(this as *mut StringToIntHelper));
        current = FromStringAccumulator::Parse_const_u8_ptr(
            &raw mut (*this).accumulator_,
            current,
            end,
            StringToIntHelper::radix(this as *mut StringToIntHelper) as usize,
        );
        let result = FromStringAccumulator::result(&raw mut (*this).accumulator_);
        if result == from_string_accumulator_result_::kMaxSizeExceeded {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kError);
            return;
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && AdvanceToNonspace_u8(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kJunk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
    }

    #[inline]
    pub unsafe fn ParseInternal_u16(this: *mut Self, start: *const u16) {
        let mut current: *const u16 = start.add(StringToIntHelper::cursor(this as *mut StringToIntHelper));
        let end: *const u16 = start.add(StringToIntHelper::length(this as *mut StringToIntHelper));
        current = FromStringAccumulator::Parse_const_u16_ptr(
            &raw mut (*this).accumulator_,
            current,
            end,
            StringToIntHelper::radix(this as *mut StringToIntHelper) as usize,
        );
        let result = FromStringAccumulator::result(&raw mut (*this).accumulator_);
        if result == from_string_accumulator_result_::kMaxSizeExceeded {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kError);
            return;
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && AdvanceToNonspace_u16(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kJunk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
    }
}

impl StringToBigIntHelper_LocalIsolate {
    #[inline]
    pub unsafe fn ParseInternal_u8(this: *mut Self, start: *const u8) {
        let mut current: *const u8 = start.add(StringToIntHelper::cursor(this as *mut StringToIntHelper));
        let end: *const u8 = start.add(StringToIntHelper::length(this as *mut StringToIntHelper));
        current = FromStringAccumulator::Parse_const_u8_ptr(
            &raw mut (*this).accumulator_,
            current,
            end,
            StringToIntHelper::radix(this as *mut StringToIntHelper) as usize,
        );
        let result = FromStringAccumulator::result(&raw mut (*this).accumulator_);
        if result == from_string_accumulator_result_::kMaxSizeExceeded {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kError);
            return;
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && AdvanceToNonspace_u8(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kJunk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
    }

    #[inline]
    pub unsafe fn ParseInternal_u16(this: *mut Self, start: *const u16) {
        let mut current: *const u16 = start.add(StringToIntHelper::cursor(this as *mut StringToIntHelper));
        let end: *const u16 = start.add(StringToIntHelper::length(this as *mut StringToIntHelper));
        current = FromStringAccumulator::Parse_const_u16_ptr(
            &raw mut (*this).accumulator_,
            current,
            end,
            StringToIntHelper::radix(this as *mut StringToIntHelper) as usize,
        );
        let result = FromStringAccumulator::result(&raw mut (*this).accumulator_);
        if result == from_string_accumulator_result_::kMaxSizeExceeded {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kError);
            return;
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && AdvanceToNonspace_u16(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kJunk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, state::kDone);
    }
}

impl StringToBigIntHelper_Isolate {
    #[inline]
    pub unsafe fn allocation_type(this: *mut Self) -> AllocationType {
        // For literals, we allocate the BigInt in old space, since it's about
        // to be stored in the interpreter's constants array.
        if (*this).behavior_ == string_to_big_int_helper_isolate_behavior::kLiteral {
            allocation_type::kOld
        } else {
            allocation_type::kYoung
        }
    }
}

impl StringToBigIntHelper_LocalIsolate {
    #[inline]
    pub unsafe fn allocation_type(this: *mut Self) -> AllocationType {
        // For literals, we allocate the BigInt in old space, since it's about
        // to be stored in the interpreter's constants array.
        if (*this).behavior_ == string_to_big_int_helper_local_isolate_behavior::kLiteral {
            allocation_type::kOld
        } else {
            allocation_type::kYoung
        }
    }
}

pub unsafe fn StringToBigInt(isolate: *mut Isolate, mut string: DirectHandle_String_) -> MaybeHandle_BigInt {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    rt::large!(helper, StringToBigIntHelper_Isolate);
    StringToBigIntHelper_Isolate::ctor(helper, isolate, string);
    let _helper = rt::guard(helper);
    StringToBigIntHelper_Isolate::GetResult(helper)
}

pub unsafe fn BigIntLiteral_Isolate(isolate: *mut Isolate, string: *const i8) -> MaybeHandle_BigInt {
    Processor::ResetInterruptCheckBudget(Isolate::bigint_processor(isolate));
    rt::large!(helper, StringToBigIntHelper_Isolate);
    StringToBigIntHelper_Isolate::ctor_u8_ptr(helper, isolate, string as *const u8, rt::strlen(string));
    let _helper = rt::guard(helper);
    StringToBigIntHelper_Isolate::GetResult(helper)
}

pub unsafe fn BigIntLiteral_LocalIsolate(isolate: *mut LocalIsolate, string: *const i8) -> MaybeHandle_BigInt {
    Processor::ResetInterruptCheckBudget(LocalIsolate::bigint_processor(isolate));
    rt::large!(helper, StringToBigIntHelper_LocalIsolate);
    StringToBigIntHelper_LocalIsolate::ctor(helper, isolate, string as *const u8, rt::strlen(string));
    let _helper = rt::guard(helper);
    StringToBigIntHelper_LocalIsolate::GetResult(helper)
}

pub unsafe fn BigIntLiteralToDecimal(isolate: *mut LocalIsolate, literal: Vector_const_u8) -> pair_SandboxChars_u32 {
    rt::large!(helper, StringToBigIntHelper_LocalIsolate);
    StringToBigIntHelper_LocalIsolate::ctor(helper, isolate, literal.begin(), literal.size());
    let _helper = rt::guard(helper);
    StringToBigIntHelper_LocalIsolate::DecimalString(helper, LocalIsolate::bigint_processor(isolate))
}

pub unsafe fn DoubleToStringView(v: f64, buffer: Vector_i8) -> string_view {
    match fpclassify(v) {
        0 => string_view { __data_: c"NaN".as_ptr(), __size_: 3 },
        1 => string_view::__Cr_new_i8_ptr_1bb49(if v < 0.0 { c"-Infinity".as_ptr() } else { c"Infinity".as_ptr() }),
        2 => string_view { __data_: c"0".as_ptr(), __size_: 1 },
        _ => {
            if IsInt32Double(v) {
                // This will trigger if v is -0 and -0.0 is stringified to "0".
                // (see ES section 7.1.12.1
                // https://tc39.es/ecma262/#sec-tostring-applied-to-the-number-type)
                return IntToStringView(FastD2I(v), buffer);
            }
            let mut builder = SimpleStringBuilder::new(buffer.begin(), buffer.size());
            let _builder = rt::guard(&raw mut builder);
            let d = to_decimal_f64_bae6(v);
            if d.is_negative {
                SimpleStringBuilder::AddCharacter(&raw mut builder, b'-' as i8);
            }
            // Only in debug-builds the buffer is null-terminated.
            rt::large!(decimal_rep, [i8; 17]);
            let length = SignificandToChars(d.significand, decimal_rep as *mut i8) as i32;
            let decimal_point: i32 = length.wrapping_add(d.exponent);
            if length <= decimal_point && decimal_point <= 21 {
                // ECMA-262 section 9.8.1 step 6.
                SimpleStringBuilder::AddString(&raw mut builder, decimal_rep as *const i8, length as usize);
                SimpleStringBuilder::AddPadding(&raw mut builder, b'0' as i8, decimal_point.wrapping_sub(length));
            } else if 0 < decimal_point && decimal_point <= 21 {
                // ECMA-262 section 9.8.1 step 7.
                SimpleStringBuilder::AddSubstring(&raw mut builder, decimal_rep as *const i8, decimal_point as usize);
                SimpleStringBuilder::AddCharacter(&raw mut builder, b'.' as i8);
                SimpleStringBuilder::AddString(
                    &raw mut builder,
                    (decimal_rep as *mut i8).offset(decimal_point as isize),
                    length.wrapping_sub(decimal_point) as usize,
                );
            } else if decimal_point <= 0 && decimal_point > -6 {
                // ECMA-262 section 9.8.1 step 8.
                SimpleStringBuilder::AddStringLiteral_3(&raw mut builder, c"0.".as_ptr() as *const [i8; 3]);
                SimpleStringBuilder::AddPadding(&raw mut builder, b'0' as i8, decimal_point.wrapping_neg());
                SimpleStringBuilder::AddString(&raw mut builder, decimal_rep as *const i8, length as usize);
            } else {
                // ECMA-262 section 9.8.1 step 9 and 10 combined.
                SimpleStringBuilder::AddCharacter(&raw mut builder, (*decimal_rep)[0]);
                if length != 1 {
                    SimpleStringBuilder::AddCharacter(&raw mut builder, b'.' as i8);
                    SimpleStringBuilder::AddString(
                        &raw mut builder,
                        (decimal_rep as *mut i8).add(1),
                        length.wrapping_sub(1) as usize,
                    );
                }
                SimpleStringBuilder::AddCharacter(&raw mut builder, b'e' as i8);
                SimpleStringBuilder::AddCharacter(
                    &raw mut builder,
                    if decimal_point >= 0 { b'+' as i8 } else { b'-' as i8 },
                );
                let mut exponent: i32 = decimal_point.wrapping_sub(1);
                if exponent < 0 {
                    exponent = exponent.wrapping_neg();
                }
                SimpleStringBuilder::AddExponent(&raw mut builder, exponent);
            }
            string_view::__Cr_new_i8_ptr_i8_ptr_i8_ptr_i8_ptr_340_0dac0(
                buffer.begin(),
                SimpleStringBuilder::Finalize(&raw mut builder),
            )
        }
    }
}

pub unsafe fn IntToStringView(mut n: i32, buffer: Vector_i8) -> string_view {
    let mut negative: bool = true;
    if n >= 0 {
        n = n.wrapping_neg();
        negative = false;
    }
    // Build the string backwards from the least significant digit.
    let mut i: usize = buffer.size();
    loop {
        // We ensured n <= 0, so the subtraction does the right addition.
        i = i.wrapping_sub(1);
        *buffer.op_index(i) = (b'0' as i32).wrapping_sub(n % 10) as i8;
        n = n / 10;
        if n == 0 {
            break;
        }
    }
    if negative {
        i = i.wrapping_sub(1);
        *buffer.op_index(i) = b'-' as i8;
    }
    string_view::__Cr_new_i8_ptr_i8_ptr_i8_ptr_i8_ptr_340_0dac0(buffer.begin().add(i), buffer.end())
}

pub unsafe fn DoubleToFixedStringView(value: f64, f: i32, buffer: Vector_i8) -> string_view {
    let kFirstNonFixed: f64 = 1e21;
    let mut negative: bool = false;
    let mut abs_value = value;
    if value < 0.0 {
        abs_value = -value;
        negative = true;
    }
    // If abs_value has more than kDoubleToFixedMaxDigitsBeforePoint digits before
    // the point use the non-fixed conversion routine.
    if abs_value >= kFirstNonFixed {
        return DoubleToStringView(value, buffer);
    }
    // Find a sufficiently precise decimal representation of n.
    let mut decimal_point: i32 = 0;
    let mut sign: i32 = 0;
    // Add space for the '\0' byte.
    rt::large!(decimal_rep, [i8; 122]);
    let mut decimal_rep_length: i32 = 0;
    DoubleToAscii(
        value,
        DTOA_FIXED,
        f,
        span_i8::new_122(decimal_rep),
        &raw mut sign,
        &raw mut decimal_rep_length,
        &raw mut decimal_point,
    );
    // Create a representation that is padded with zeros if needed.
    let mut zero_prefix_length: i32 = 0;
    let mut zero_postfix_length: i32 = 0;
    if decimal_point <= 0 {
        zero_prefix_length = decimal_point.wrapping_neg().wrapping_add(1);
        decimal_point = 1;
    }
    if zero_prefix_length.wrapping_add(decimal_rep_length) < decimal_point.wrapping_add(f) {
        zero_postfix_length =
            decimal_point.wrapping_add(f).wrapping_sub(decimal_rep_length).wrapping_sub(zero_prefix_length);
    }
    let rep_length = zero_prefix_length.wrapping_add(decimal_rep_length).wrapping_add(zero_postfix_length) as u32;
    // TODO(pthier): Get rid of this intermediate string builder.
    let mut rep_buffer = rt::room!(UniqueArray_i8);
    UniqueArray_i8::NewForOverwrite(&raw mut rep_buffer, rep_length.wrapping_add(1) as usize);
    let _rep_buffer = rt::guard(&raw mut rep_buffer);
    let mut rep_builder = SimpleStringBuilder::new(
        UniqueArray_i8::begin(&raw const rep_buffer),
        UniqueArray_i8::size(&raw const rep_buffer),
    );
    let _rep_builder = rt::guard(&raw mut rep_builder);
    SimpleStringBuilder::AddPadding(&raw mut rep_builder, b'0' as i8, zero_prefix_length);
    SimpleStringBuilder::AddString(&raw mut rep_builder, decimal_rep as *const i8, decimal_rep_length as usize);
    SimpleStringBuilder::AddPadding(&raw mut rep_builder, b'0' as i8, zero_postfix_length);
    let rep_end = SimpleStringBuilder::Finalize(&raw mut rep_builder);
    // AddSubstring requires a null-terminated string (for DCHECKs only).
    *rep_end = 0;
    // Create the result string by appending a minus and putting in a
    // decimal point if needed.
    let mut builder = SimpleStringBuilder::new(buffer.begin(), buffer.size());
    let _builder = rt::guard(&raw mut builder);
    if negative {
        SimpleStringBuilder::AddCharacter(&raw mut builder, b'-' as i8);
    }
    SimpleStringBuilder::AddSubstring(
        &raw mut builder,
        UniqueArray_i8::begin(&raw const rep_buffer),
        decimal_point as usize,
    );
    if f > 0 {
        SimpleStringBuilder::AddCharacter(&raw mut builder, b'.' as i8);
        SimpleStringBuilder::AddSubstring(
            &raw mut builder,
            UniqueArray_i8::begin(&raw const rep_buffer).offset(decimal_point as isize),
            f as usize,
        );
    }
    string_view::__Cr_new_i8_ptr_i8_ptr_i8_ptr_i8_ptr_340_0dac0(
        buffer.begin(),
        SimpleStringBuilder::Finalize(&raw mut builder),
    )
}

pub unsafe fn CreateExponentialRepresentation(
    decimal_rep: *mut i8,
    rep_length: i32,
    mut exponent: i32,
    negative: bool,
    significant_digits: i32,
    buffer: Vector_i8,
) -> string_view {
    let mut negative_exponent: bool = false;
    if exponent < 0 {
        negative_exponent = true;
        exponent = exponent.wrapping_neg();
    }
    let mut builder = SimpleStringBuilder::new(buffer.begin(), buffer.size());
    let _builder = rt::guard(&raw mut builder);
    if negative {
        SimpleStringBuilder::AddCharacter(&raw mut builder, b'-' as i8);
    }
    SimpleStringBuilder::AddCharacter(&raw mut builder, *decimal_rep.add(0));
    if significant_digits != 1 {
        SimpleStringBuilder::AddCharacter(&raw mut builder, b'.' as i8);
        SimpleStringBuilder::AddString(&raw mut builder, decimal_rep.add(1), rep_length.wrapping_sub(1) as usize);
        SimpleStringBuilder::AddPadding(&raw mut builder, b'0' as i8, significant_digits.wrapping_sub(rep_length));
    }
    SimpleStringBuilder::AddCharacter(&raw mut builder, b'e' as i8);
    SimpleStringBuilder::AddCharacter(&raw mut builder, if negative_exponent { b'-' as i8 } else { b'+' as i8 });
    SimpleStringBuilder::AddExponent(&raw mut builder, exponent);
    string_view::__Cr_new_i8_ptr_i8_ptr_i8_ptr_i8_ptr_340_0dac0(
        buffer.begin(),
        SimpleStringBuilder::Finalize(&raw mut builder),
    )
}

pub unsafe fn DoubleToExponentialStringView(mut value: f64, mut f: i32, buffer: Vector_i8) -> string_view {
    let mut negative: bool = false;
    if value < 0.0 {
        value = -value;
        negative = true;
    }
    // Find a sufficiently precise decimal representation of n.
    let mut decimal_point: i32 = 0;
    let mut sign: i32 = 0;
    // f corresponds to the digits after the point. There is always one digit
    // before the point. The number of requested_digits equals hence f + 1.
    // And we have to add one character for the null-terminator.
    rt::large!(decimal_rep, [i8; 102]);
    let mut decimal_rep_length: i32 = 0;
    if f == -1 {
        DoubleToAscii(
            value,
            DTOA_SHORTEST,
            0,
            span_i8::new_102(decimal_rep),
            &raw mut sign,
            &raw mut decimal_rep_length,
            &raw mut decimal_point,
        );
        f = decimal_rep_length.wrapping_sub(1);
    } else {
        DoubleToAscii(
            value,
            DTOA_PRECISION,
            f.wrapping_add(1),
            span_i8::new_102(decimal_rep),
            &raw mut sign,
            &raw mut decimal_rep_length,
            &raw mut decimal_point,
        );
    }
    let exponent: i32 = decimal_point.wrapping_sub(1);
    CreateExponentialRepresentation(
        decimal_rep as *mut i8,
        decimal_rep_length,
        exponent,
        negative,
        f.wrapping_add(1),
        buffer,
    )
}

pub unsafe fn DoubleToPrecisionStringView(mut value: f64, p: i32, buffer: Vector_i8) -> string_view {
    let mut negative: bool = false;
    if value < 0.0 {
        value = -value;
        negative = true;
    }
    // Find a sufficiently precise decimal representation of n.
    let mut decimal_point: i32 = 0;
    let mut sign: i32 = 0;
    // Add one for the terminating null character.
    rt::large!(decimal_rep, [i8; 101]);
    let mut decimal_rep_length: i32 = 0;
    DoubleToAscii(
        value,
        DTOA_PRECISION,
        p,
        span_i8::new_101(decimal_rep),
        &raw mut sign,
        &raw mut decimal_rep_length,
        &raw mut decimal_point,
    );
    let exponent: i32 = decimal_point.wrapping_sub(1);
    let mut result = string_view::__Cr_new_41bb1();
    if exponent < -6 || exponent >= p {
        result =
            CreateExponentialRepresentation(decimal_rep as *mut i8, decimal_rep_length, exponent, negative, p, buffer);
    } else {
        // Use fixed notation.
        let mut builder = SimpleStringBuilder::new(buffer.begin(), buffer.size());
        let _builder = rt::guard(&raw mut builder);
        if negative {
            SimpleStringBuilder::AddCharacter(&raw mut builder, b'-' as i8);
        }
        if decimal_point <= 0 {
            SimpleStringBuilder::AddStringLiteral_3(&raw mut builder, c"0.".as_ptr() as *const [i8; 3]);
            SimpleStringBuilder::AddPadding(&raw mut builder, b'0' as i8, decimal_point.wrapping_neg());
            SimpleStringBuilder::AddString(&raw mut builder, decimal_rep as *const i8, decimal_rep_length as usize);
            SimpleStringBuilder::AddPadding(&raw mut builder, b'0' as i8, p.wrapping_sub(decimal_rep_length));
        } else {
            let m = decimal_rep_length.min(decimal_point) as usize;
            SimpleStringBuilder::AddSubstring(&raw mut builder, decimal_rep as *const i8, m);
            SimpleStringBuilder::AddPadding(
                &raw mut builder,
                b'0' as i8,
                decimal_point.wrapping_sub(decimal_rep_length),
            );
            if decimal_point < p {
                SimpleStringBuilder::AddCharacter(&raw mut builder, b'.' as i8);
                let extra: i32 = if negative { 2 } else { 1 };
                if decimal_rep_length > decimal_point {
                    let len: i32 = decimal_rep_length.wrapping_sub(decimal_point);
                    let n = len.min(
                        p.wrapping_sub((SimpleStringBuilder::position(&raw const builder) as i32).wrapping_sub(extra)),
                    ) as usize;
                    SimpleStringBuilder::AddSubstring(
                        &raw mut builder,
                        (decimal_rep as *mut i8).offset(decimal_point as isize),
                        n,
                    );
                }
                SimpleStringBuilder::AddPadding(
                    &raw mut builder,
                    b'0' as i8,
                    extra.wrapping_add(p.wrapping_sub(SimpleStringBuilder::position(&raw const builder) as i32)),
                );
            }
        }
        result = string_view::__Cr_new_i8_ptr_i8_ptr_i8_ptr_i8_ptr_340_0dac0(
            buffer.begin(),
            SimpleStringBuilder::Finalize(&raw mut builder),
        );
    }
    result
}

pub unsafe fn DoubleToRadixStringView(mut value: f64, radix: i32, buffer: Vector_i8) -> string_view {
    rt::check!(radix >= 2 && radix <= 36, V8_Fatal, c"radix >= 2 && radix <= 36");
    rt::check!(isfinite_f64(value), V8_Fatal, c"std::isfinite(value)");
    // Character array used for conversion.
    let mut integer_cursor: usize = buffer.size() / 2;
    let mut fraction_cursor = integer_cursor;
    let negative: bool = value < 0.0;
    if negative {
        value = -value;
    }
    // Split the value into an integer part and a fractional part.
    let mut integer: f64 = rt::math::floor(value);
    let mut fraction: f64 = value - integer;
    // We only compute fractional digits up to the input double's precision.
    let mut delta: f64 = 0.5 * (Double::new(value).NextDouble() - value);
    delta = rt::max(Double::new(0.0).NextDouble(), delta);
    if fraction >= delta {
        // Insert decimal point.
        let v_1 = fraction_cursor;
        fraction_cursor = v_1.wrapping_add(1);
        *buffer.op_index(v_1) = b'.' as i8;
        loop {
            // Shift up by one digit.
            fraction *= radix as f64;
            delta *= radix as f64;
            // Write digit.
            let mut digit: i32 = rt::f64_to_i32(fraction);
            let v_2 = fraction_cursor;
            fraction_cursor = v_2.wrapping_add(1);
            *buffer.op_index(v_2) = *(DoubleToRadixStringView_chars.p() as *const i8).offset(digit as isize);
            // Calculate remainder.
            fraction -= digit as f64;
            // Round to even.
            if fraction > 0.5 || (fraction == 0.5 && (digit & 1) != 0) {
                if fraction + delta > 1.0 {
                    // We need to back trace already written digits in case of carry-over.
                    loop {
                        fraction_cursor = fraction_cursor.wrapping_sub(1);
                        if fraction_cursor == buffer.size() / 2 {
                            let _cmp = CmpEQImpl_i8_i8(b'.' as i8, *buffer.op_index(fraction_cursor));
                            rt::check!(_cmp, V8_Fatal, c"'.' == buffer[fraction_cursor]");
                            // Carry over to the integer part.
                            integer += 1.0;
                            break;
                        }
                        let c = *buffer.op_index(fraction_cursor);
                        // Reconstruct digit.
                        digit = if c > b'9' as i8 {
                            (c as i32).wrapping_sub(b'a' as i32).wrapping_add(10)
                        } else {
                            (c as i32).wrapping_sub(b'0' as i32)
                        };
                        if digit.wrapping_add(1) < radix {
                            let v_3 = fraction_cursor;
                            fraction_cursor = v_3.wrapping_add(1);
                            *buffer.op_index(v_3) = *(DoubleToRadixStringView_chars.p() as *const i8)
                                .offset(digit.wrapping_add(1) as isize);
                            break;
                        }
                    }
                    break;
                }
            }
            if !(fraction >= delta) {
                break;
            }
        }
    }
    // Compute integer digits. Fill unrepresented digits with zero.
    while Double::new(integer / radix as f64).Exponent() > 0 {
        integer /= radix as f64;
        integer_cursor = integer_cursor.wrapping_sub(1);
        *buffer.op_index(integer_cursor) = b'0' as i8;
    }
    loop {
        let remainder = Modulo(integer, radix as f64);
        integer_cursor = integer_cursor.wrapping_sub(1);
        *buffer.op_index(integer_cursor) =
            *(DoubleToRadixStringView_chars.p() as *const i8).offset(rt::f64_to_i32(remainder) as isize);
        integer = (integer - remainder) / radix as f64;
        if !(integer > 0.0) {
            break;
        }
    }
    // Add sign and terminate string.
    if negative {
        integer_cursor = integer_cursor.wrapping_sub(1);
        *buffer.op_index(integer_cursor) = b'-' as i8;
    }
    string_view::new_i8_ptr_usize(buffer.begin().add(integer_cursor), fraction_cursor.wrapping_sub(integer_cursor))
}

// Character array used for conversion.
pub static DoubleToRadixStringView_chars: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"0123456789abcdefghijklmnopqrstuvwxyz"));

// ES6 18.2.4 parseFloat(string)
pub unsafe fn StringToDouble_Isolate_ptr(
    isolate: *mut Isolate,
    string: DirectHandle_String_,
    flag: ConversionFlag,
    empty_string_val: f64,
) -> f64 {
    let flattened = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    FlatStringToDouble(flattened.op_deref(), flag, empty_string_val)
}

pub unsafe fn FlatStringToDouble(string: Tagged_String_, flag: ConversionFlag, empty_string_val: f64) -> f64 {
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut flat, string.op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const flat) {
        StringToDouble_Vector_const_u8(String__FlatContent::ToOneByteVector(&raw const flat), flag, empty_string_val)
    } else {
        StringToDouble_Vector_const_u16(String__FlatContent::ToUC16Vector(&raw const flat), flag, empty_string_val)
    }
}

pub unsafe fn TryStringToDouble(
    isolate: *mut LocalIsolate,
    object: DirectHandle_String_,
    max_length_for_conversion: u32,
) -> optional_f64 {
    let length = String_::length(object.op_arrow().op_arrow().op_arrow());
    if length > max_length_for_conversion {
        return optional_f64::new_nullopt_t(nullopt);
    }
    let mut buffer = make_unique_u16_array_0(max_length_for_conversion as usize);
    let _buffer = rt::guard(&raw mut buffer);
    let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
    SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, isolate);
    let _access_guard = rt::guard(&raw mut access_guard);
    String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
        object.op_deref(),
        buffer.get(),
        0,
        length,
        &raw const access_guard,
    );
    let v = Vector_const_u16::new_u16_ptr(buffer.get(), length as usize);
    optional_f64::new_f64_0(StringToDouble_Vector_const_u16(v, ALLOW_NON_DECIMAL_PREFIX, 0.0))
}

pub unsafe fn TryStringToInt(isolate: *mut LocalIsolate, object: DirectHandle_String_, radix: i32) -> optional_f64 {
    let kMaxLengthForConversion: u32 = 20;
    let length = String_::length(object.op_arrow().op_arrow().op_arrow());
    if length > kMaxLengthForConversion {
        return optional_f64::new_nullopt_t(nullopt);
    }
    if String_::IsOneByteRepresentationUnderneath(object.op_deref()) {
        rt::large!(buffer, [u8; 20]);
        let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, isolate);
        let _access_guard = rt::guard(&raw mut access_guard);
        String_::WriteToFlat_u8_SharedStringAccessGuardIfNeeded_ref(
            object.op_deref(),
            buffer as *mut u8,
            0,
            length,
            &raw const access_guard,
        );
        let mut helper = NumberParseIntHelper::new_u8_ptr(buffer as *const u8, radix, length as usize);
        optional_f64::new_f64_0(NumberParseIntHelper::GetResult(&raw mut helper))
    } else {
        rt::large!(buffer, [u16; 20]);
        let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(&raw mut access_guard, isolate);
        let _access_guard_2 = rt::guard(&raw mut access_guard);
        String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(
            object.op_deref(),
            buffer as *mut u16,
            0,
            length,
            &raw const access_guard,
        );
        let mut helper = NumberParseIntHelper::new_u16_ptr(buffer as *const u16, radix, length as usize);
        optional_f64::new_f64_0(NumberParseIntHelper::GetResult(&raw mut helper))
    }
}

pub unsafe fn IsSpecialIndex(string: Tagged_String_) -> bool {
    let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
    SharedStringAccessGuardIfNeeded::NotNeeded(&raw mut access_guard);
    let _access_guard = rt::guard(&raw mut access_guard);
    IsSpecialIndex_SharedStringAccessGuardIfNeeded_ref(string, &raw mut access_guard)
}

pub unsafe fn IsSpecialIndex_SharedStringAccessGuardIfNeeded_ref(
    string: Tagged_String_,
    access_guard: *mut SharedStringAccessGuardIfNeeded,
) -> bool {
    // Max length of canonical double: -X.XXXXXXXXXXXXXXXXX-eXXX
    let kBufferSize: u32 = 24;
    let length = String_::length(string.op_arrow());
    if length == 0 || length > kBufferSize {
        return false;
    }
    rt::large!(buffer, [u16; 24]);
    String_::WriteToFlat_u16_SharedStringAccessGuardIfNeeded_ref(string, buffer as *mut u16, 0, length, access_guard);
    // If the first char is not a digit or a '-' or we can't match 'NaN' or
    // '(-)Infinity', bailout immediately.
    let mut offset: u32 = 0;
    if !IsDecimalDigit((*buffer)[0] as u32) {
        if (*buffer)[0] == b'-' as u16 {
            if length == 1 {
                return false;
            }
            if !IsDecimalDigit((*buffer)[1] as u32) {
                if !((*buffer)[1] == b'I' as u16 && length == 9) {
                    return false;
                }
            }
            offset = offset.wrapping_add(1);
        } else if !((*buffer)[0] == b'I' as u16 && length == 8) {
            if (*buffer)[0] == b'N' as u16 && length == 3 {
                // Match NaN.
                return (*buffer)[1] == b'a' as u16 && (*buffer)[2] == b'N' as u16;
            } else {
                return false;
            }
        }
    }
    // Expected fast path: key is an integer.
    if length.wrapping_sub(offset) <= IsSpecialIndex_kRepresentableIntegerLength {
        let initial_offset = offset;
        let mut matches: bool = true;
        while offset < length {
            matches &= IsDecimalDigit(*(buffer as *mut u16).offset(offset as isize) as u32);
            offset = offset.wrapping_add(1);
        }
        if matches {
            // Match 0 and -0.
            if *(buffer as *mut u16).offset(initial_offset as isize) == b'0' as u16 {
                return initial_offset == length.wrapping_sub(1);
            }
            return true;
        }
    }
    // Slow path: test DoubleToString(StringToDouble(string)) == string.
    let vector = Vector_const_u16::new_u16_ptr(buffer as *const u16, length as usize);
    let d = StringToDouble_Vector_const_u16(vector, NO_CONVERSION_FLAG, 0.0);
    if isnan_f64(d) {
        return false;
    }
    // Compute reverse string.
    rt::large!(reverse_buffer, [i8; 25]);
    let reverse_vector = Vector_i8::new_i8_ptr(reverse_buffer as *mut i8, size_of::<[i8; 25]>());
    let reverse_string = DoubleToStringView(d, reverse_vector);
    if reverse_string.length() != length as usize {
        return false;
    }
    for i in 0..length {
        if *reverse_string.__Cr_op_index_usize_const_fff00(i as usize) as u16
            != *(buffer as *mut u16).offset(i as isize)
        {
            return false;
        }
    }
    true
}

// Expected fast path: key is an integer.
pub const IsSpecialIndex_kRepresentableIntegerLength: u32 = 15;

pub unsafe fn DoubleToFloat32_NoInline(x: f64) -> f32 { DoubleToFloat32(x) }

pub unsafe fn DoubleToInt32_NoInline(x: f64) -> i32 { DoubleToInt32(x) }

// uint64_t constants prefixed with kFP64 are bit patterns of doubles.
// uint64_t constants prefixed with kFP16 are bit patterns of doubles encoding
// limits of half-precision floating point values.
pub const kFP64ExponentBits: i32 = 11;

pub const kFP64MantissaBits: i32 = 52;

pub const kFP64ExponentBias: usize = 1023;

pub const kFP64SignMask: usize = 1 << (kFP64ExponentBits + kFP64MantissaBits);

pub const kFP64Infinity: usize = 2047 << kFP64MantissaBits;

pub const kFP16InfinityAndNaNInfimum: usize = (kFP64ExponentBias + 16) << kFP64MantissaBits;

pub const kFP16MinExponent: usize = kFP64ExponentBias - 14;

pub const kFP16DenormalThreshold: usize = kFP16MinExponent << kFP64MantissaBits;

pub const kFP16MantissaBits: i32 = 10;

pub const kFP16qNaN: u16 = 0x7e00;

pub const kFP16Infinity: u16 = 0x7c00;

// A value that, when added, rebiases the exponent of a double to the range of
// the half precision and performs rounding as described above in
// kFP64To16RoundingAddend. Note that 15-kFP64ExponentBias overflows into the
// sign bit, but that bit is implicitly cut off when assigning the 64-bit double
// to a 16-bit output.
pub const kFP64To16RebiasExponentAndRound: usize = 13907117848343347199;

// A magic value that aligns 10 mantissa bits at the bottom of the double when
// added to a double using floating point addition. Depends on floating point
// addition being round-to-nearest-even.
pub const kFP64To16DenormalMagic: usize =
    (kFP16MinExponent + (kFP64MantissaBits - kFP16MantissaBits) as usize) << kFP64MantissaBits;

pub static kFP64To16DenormalMagic_: rt::Const<usize> = rt::Const::new(kFP64To16DenormalMagic);

pub const kFP32WithoutSignMask: u32 = 0x7fffffff;

pub const kFP32MinFP16ZeroRepresentable: u32 = 0x33000000;

pub const kFP32MaxFP16Representable: u32 = 0x47800000;

pub const kFP32SubnormalThresholdOfFP16: u32 = 0x38800000;

// The limit for the fractionDigits/precision for toFixed, toPrecision
// and toExponential.
pub const kMaxFractionDigits: i32 = 100;

// The fast double-to-(unsigned-)int conversion routine does not guarantee
// rounding towards zero.
// If x is NaN, the result is INT_MIN.  Otherwise the result is the argument x,
// clamped to [INT_MIN, INT_MAX] and then rounded to an integer.
#[inline]
pub unsafe fn FastD2IChecked(x: f64) -> i32 {
    if !(x >= (-2147483647i32).wrapping_sub(1) as f64) {
        return (-2147483647i32).wrapping_sub(1);
    }
    if x > 2147483647.0 {
        return i32::MAX;
    }
    rt::f64_to_i32(x)
}

// The fast double-to-(unsigned-)int conversion routine does not guarantee
// rounding towards zero.
// The result is undefined if x is infinite or NaN, or if the rounded
// integer value is outside the range of type int.
#[inline]
pub unsafe fn FastD2I(x: f64) -> i32 { rt::f64_to_i32(x) }

#[inline]
pub unsafe fn FastI2D(x: i32) -> f64 {
    // There is no rounding involved in converting an integer to a
    // double, so this code should compile to a few instructions without
    // any FPU pipeline stalls.
    x as f64
}

#[inline]
pub unsafe fn FastUI2D(x: u32) -> f64 {
    // There is no rounding involved in converting an unsigned integer to a
    // double, so this code should compile to a few instructions without
    // any FPU pipeline stalls.
    x as f64
}

// Enumeration for allowing radix prefixes or ignoring junk when converting
// strings to numbers. We never need to be able to allow both.
pub type ConversionFlag = u32;
pub const NO_CONVERSION_FLAG: ConversionFlag = 0;
pub const ALLOW_NON_DECIMAL_PREFIX: ConversionFlag = 1;
pub const ALLOW_TRAILING_JUNK: ConversionFlag = 2;

#[inline]
pub unsafe fn IsMinusZero(value: f64) -> bool { bit_cast_isize_f64(&raw const value) == bit_cast_isize_f64(&-0.0) }
