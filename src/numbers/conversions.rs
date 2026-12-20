// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/conversions-inl.h, src/numbers/conversions.cc, src/numbers/conversions.h

use std::ptr;
use crate::include::v8_internal::MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX;
use crate::lib::algorithm::fill_n;
use crate::lib::math::{fpclassify, isfinite_f64, isnan_f64};
use crate::lib::memory::{SandboxChars, UniquePtrArray, UniquePtrArray_2, make_unique_with_n};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::src::ast::ast_value_factory::Factory;
use crate::src::ast::modules::Handle;
use crate::src::base::bits::is_power_of_two_i32;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::{Double, uint64_to_double};
use crate::src::base::numbers::dtoa::{BASE10_MAXIMAL_LENGTH, DtoaMode, double_to_ascii};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, Vector, one_byte_vector};
use crate::src::bigint::bigint::{
    FromStringAccumulator, FromStringAccumulatorResult, Platform, PlatformDeleter, Processor, RWDigits,
};
use crate::src::bigint::tostring::to_string_result_length;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationType, CHAR_SIZE, MAX_INT, MAX_SAFE_INTEGER, MAX_UINT32, MIN_INT, MIN_SAFE_INTEGER, QUIET_NAN_MASK_STATIC,
};
use crate::src::copies::base::logging::cmp_eq_impl_i8;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::{factory, factory_base};
use crate::src::heap::factory_base::{AllocateRawWithImmortalMap, FactoryBase, ReadOnlyRoots};
use crate::src::objects::bigint::{BigInt, BigIntBase, FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, FlatContent, SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::sandbox_malloc::sandbox_alloc_array;
use crate::src::strings::char_predicates::{is_decimal_digit, is_white_space_or_line_terminator};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::modulo;
use crate::third_party::dragonbox::src::include::dragonbox::dragonbox::to_decimal;
use crate::third_party::fast_float::src::include::fast_float::float_common::{parse_options, parse_options_t};
use crate::third_party::fast_float::src::include::fast_float::parse_number::from_chars_advanced_const;

/// uint64_t constants prefixed with kFP64 are bit patterns of doubles.
/// uint64_t constants prefixed with kFP16 are bit patterns of doubles encoding
/// limits of half-precision floating point values.
pub const FP64_EXPONENT_BITS: i32 = 11;

pub const FP64_MANTISSA_BITS: i32 = 52;

pub const FP64_EXPONENT_BIAS: usize = 1023;

pub const FP64_SIGN_MASK: usize = 1 << (FP64_EXPONENT_BITS + FP64_MANTISSA_BITS);

pub const FP64_INFINITY: usize = 2047 << FP64_MANTISSA_BITS;

pub const FP16_INFINITY_AND_NAN_INFIMUM: usize = (FP64_EXPONENT_BIAS + 16) << FP64_MANTISSA_BITS;

pub const FP16_MIN_EXPONENT: usize = FP64_EXPONENT_BIAS - 14;

pub const FP16_DENORMAL_THRESHOLD: usize = FP16_MIN_EXPONENT << FP64_MANTISSA_BITS;

pub const FP16_MANTISSA_BITS: i32 = 10;

pub const FP16Q_NAN: u16 = 0x7e00;

pub const FP16_INFINITY: u16 = 0x7c00;

/// A value that, when added, rebiases the exponent of a double to the range of
/// the half precision and performs rounding as described above in
/// kFP64To16RoundingAddend. Note that 15-kFP64ExponentBias overflows into the
/// sign bit, but that bit is implicitly cut off when assigning the 64-bit double
/// to a 16-bit output.
pub const FP64_TO16_REBIAS_EXPONENT_AND_ROUND: usize = 13907117848343347199;

/// A magic value that aligns 10 mantissa bits at the bottom of the double when
/// added to a double using floating point addition. Depends on floating point
/// addition being round-to-nearest-even.
pub const FP64_TO16_DENORMAL_MAGIC: usize =
    (FP16_MIN_EXPONENT + (FP64_MANTISSA_BITS - FP16_MANTISSA_BITS) as usize) << FP64_MANTISSA_BITS;

pub static FP64_TO16_DENORMAL_MAGIC_STATIC: rt::Const<usize> = rt::Const::new(FP64_TO16_DENORMAL_MAGIC);

pub const FP32_WITHOUT_SIGN_MASK: u32 = 0x7fffffff;

pub const FP32_MIN_FP16_ZERO_REPRESENTABLE: u32 = 0x33000000;

pub const FP32_MAX_FP16_REPRESENTABLE: u32 = 0x47800000;

pub const FP32_SUBNORMAL_THRESHOLD_OF_FP16: u32 = 0x38800000;

/// The limit for the fractionDigits/precision for toFixed, toPrecision
/// and toExponential.
pub const MAX_FRACTION_DIGITS: i32 = 100;

pub const DOUBLE_TO_FIXED_MAX_DIGITS_BEFORE_POINT: i32 = 21;

/// Leave room in the result for appending a minus and a period.
pub const DOUBLE_TO_FIXED_MAX_CHARS: i32 = DOUBLE_TO_FIXED_MAX_DIGITS_BEFORE_POINT + MAX_FRACTION_DIGITS + 2;

/// Leave room in the result for appending a minus, for a period, up to 5 zeros
/// padding after the period and a zero in front of the period.
pub const DOUBLE_TO_PRECISION_MAX_CHARS: i32 = MAX_FRACTION_DIGITS + 8;

/// Leave room in the result for one digit before the period, a minus, a period,
/// the letter 'e', a minus or a plus depending on the exponent, and a three
/// digit exponent.
pub const DOUBLE_TO_EXPONENTIAL_MAX_CHARS: i32 = MAX_FRACTION_DIGITS + 8;

/// The algorithm starts with the decimal point in the middle and writes to the
/// left for the integer part and to the right for the fractional part.
/// 1024 characters for the exponent and 52 for the mantissa either way, with
/// additional space for sign and decimal point.
pub const DOUBLE_TO_RADIX_MAX_CHARS: i32 = 2200;

/// The fast double-to-(unsigned-)int conversion routine does not guarantee
/// rounding towards zero.
/// If x is NaN, the result is INT_MIN.  Otherwise the result is the argument x,
/// clamped to [INT_MIN, INT_MAX] and then rounded to an integer.
#[inline]
pub unsafe fn fast_d2_i_checked(x: f64) -> i32 {
    if !(x >= (-2147483647i32 - 1) as f64) {
        // Negation to catch NaNs.
        return -2147483647 - 1;
    }
    if x > 2147483647.0 {
        return i32::MAX;
    }
    rt::f64_to_i32(x)
}

/// The fast double-to-(unsigned-)int conversion routine does not guarantee
/// rounding towards zero.
/// The result is undefined if x is infinite or NaN, or if the rounded
/// integer value is outside the range of type int.
#[inline]
// DCHECK(x <= INT_MAX);
// DCHECK(x >= INT_MIN);
pub unsafe fn fast_d2_i(x: f64) -> i32 { rt::f64_to_i32(x) }

#[inline]
pub unsafe fn fast_i2_d(x: i32) -> f64 {
    // There is no rounding involved in converting an integer to a
    // double, so this code should compile to a few instructions without
    // any FPU pipeline stalls.
    x as f64
}

#[inline]
pub unsafe fn fast_ui2_d(x: u32) -> f64 {
    // There is no rounding involved in converting an unsigned integer to a
    // double, so this code should compile to a few instructions without
    // any FPU pipeline stalls.
    x as f64
}

/// Enumeration for allowing radix prefixes or ignoring junk when converting
/// strings to numbers. We never need to be able to allow both.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConversionFlag {
    NO_CONVERSION_FLAG,
    ALLOW_NON_DECIMAL_PREFIX,
    ALLOW_TRAILING_JUNK,
}

pub const DOUBLE_TO_STRING_MIN_BUFFER_SIZE: i32 = 100;

#[inline]
pub unsafe fn is_minus_zero(value: f64) -> bool {
    bit_cast::<isize, _>(&raw const value) == bit_cast::<isize, f64>(&-0.0)
}

// Include the non-inl header before the rest of the headers.

/// The fast double-to-unsigned-int conversion routine does not guarantee
/// rounding towards zero, or any reasonable value if the argument is larger
/// than what fits in an unsigned 32-bit integer.
#[inline]
pub unsafe fn fast_d2_ui(mut x: f64) -> u32 {
    // There is no unsigned version of lrint, so there is no fast path
    // in this function as there is in fast_d2_i. Using lrint doesn't work
    // for values of 2^31 and above.

    // Convert "small enough" doubles to uint32_t by fixing the 32
    // least significant non-fractional bits in the low 32 bits of the
    // double, and reading them from there.
    let _2_pow52: f64 = 4503599627370496.0;
    let negative = x < 0.0;
    if negative {
        x = -x;
    }
    if x < _2_pow52 {
        x += _2_pow52;
        let mantissa_ptr = &raw mut x as *mut rt::c_void;
        // Copy least significant 32 bits of mantissa.
        let result: u32 = (mantissa_ptr as *const u32).read_unaligned();
        return if negative { (!result).wrapping_add(1) } else { result };
    }
    // Large number (outside uint32 range), Infinity or NaN.
    // Return integer indefinite.
    0x80000000
}

/// This function should match the exact semantics of truncating x to
/// IEEE 754-2019 binary16 format using roundTiesToEven mode.
/// Adopted from https://gist.github.com/rygorous/2156668
#[inline]
pub unsafe fn double_to_float16(value: f64) -> u16 {
    let mut in_ = bit_cast::<usize, _>(&raw const value);
    // Take the absolute value of the input.
    let sign = in_ & FP64_SIGN_MASK;
    in_ ^= sign;
    let mut out: u16 = if in_ >= FP16_INFINITY_AND_NAN_INFIMUM {
        // Result is infinity or NaN.
        // NaN->qNaN
        if in_ > FP64_INFINITY { FP16Q_NAN } else { FP16_INFINITY }
    } else {
        // Result is a (de)normalized number or zero.

        if in_ < FP16_DENORMAL_THRESHOLD {
            // Result is a denormal or zero. Use the magic value and FP addition to
            // align 10 mantissa bits at the bottom of the float. Depends on FP
            // addition being round-to-nearest-even.
            let temp = bit_cast::<f64, _>(&raw const in_) + bit_cast::<f64, usize>(FP64_TO16_DENORMAL_MAGIC_STATIC.p());
            bit_cast::<usize, _>(&raw const temp).wrapping_sub(FP64_TO16_DENORMAL_MAGIC) as u16
        } else {
            // Result is not a denormal.

            // Remember if the result mantissa will be odd before rounding.
            let mant_odd = (in_ >> (FP64_MANTISSA_BITS - FP16_MANTISSA_BITS)) & 1;
            // Update the exponent and round to nearest even.
            //
            // Rounding to nearest even is handled in two parts. First, adding
            // FP64_TO16_REBIAS_EXPONENT_AND_ROUND has the effect of rebiasing the
            // exponent and that if any of the lower 41 bits of the mantissa are set,
            // the 11th mantissa bit from the front becomes set. Second, adding
            // mant_odd ensures ties are rounded to even.
            in_ = in_.wrapping_add(FP64_TO16_REBIAS_EXPONENT_AND_ROUND);
            in_ = in_.wrapping_add(mant_odd);
            (in_ >> (FP64_MANTISSA_BITS - FP16_MANTISSA_BITS)) as u16
        }
    };
    out |= (sign >> 48) as u16;
    out
}

/// This function should match the exact semantics of ECMA-262 20.2.2.17.
#[inline]
pub unsafe fn double_to_float32(x: f64) -> f32 {
    if x > f32::MAX as f64 {
        // kRoundingThreshold is the maximum double that rounds down to
        // the maximum representable float. Its mantissa bits are:
        // 1111111111111111111111101111111111111111111111111111
        // [<--- float range --->]
        // Note the zero-bit right after the float mantissa range, which
        // determines the rounding-down.
        if x <= ROUNDING_THRESHOLD {
            return f32::MAX;
        }
        return f32::INFINITY;
    }
    if x < f32::MIN as f64 {
        // Same as above, mirrored to negative numbers.
        if x >= DOUBLE_TO_FLOAT32_ROUNDING_THRESHOLD {
            return f32::MIN;
        }
        return -f32::INFINITY;
    }
    x as f32
}

/// kRoundingThreshold is the maximum double that rounds down to
/// the maximum representable float. Its mantissa bits are:
/// 1111111111111111111111101111111111111111111111111111
/// [<--- float range --->]
/// Note the zero-bit right after the float mantissa range, which
/// determines the rounding-down.
pub const ROUNDING_THRESHOLD: f64 = 3.4028235677973362e+38;

/// Same as above, mirrored to negative numbers.
pub const DOUBLE_TO_FLOAT32_ROUNDING_THRESHOLD: f64 = -3.4028235677973362e+38;

/// This function should match the exact semantics of ECMA-262 9.4.
/// https://tc39.es/ecma262/#sec-tointegerorinfinity
#[inline]
pub unsafe fn double_to_integer(x: f64) -> f64 {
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

/// This function should match the exact semantics of ECMA-262 9.5.
/// Implements most of https://tc39.es/ecma262/#sec-toint32.
#[inline]
pub unsafe fn double_to_int32(x: f64) -> i32 {
    if isfinite_f64(x) && x <= 2147483647.0 && x >= (-2147483647i32 - 1) as f64 {
        // All doubles within these limits are trivially convertable to an int.
        return rt::f64_to_i32(x);
    }
    let d = Double::new(x);
    let exponent = d.exponent();
    let bits: usize = if exponent < 0 {
        if exponent <= -Double::SIGNIFICAND_SIZE {
            return 0;
        }
        d.significand() >> -exponent
    } else {
        if exponent > 31 {
            return 0;
        }
        // Masking to a 32-bit value ensures that the result of the
        // static_cast<int64_t> below is not the minimal int64_t value,
        // which would overflow on multiplication with d.Sign().
        (d.significand() << exponent) & 0xFFFFFFFF
    };
    d.sign().wrapping_mul(bits as i32)
}

/// Implements https://heycam.github.io/webidl/#abstract-opdef-converttoint for
/// the general case (step 1 and steps 8 to 12). Support for Clamp and
/// EnforceRange will come in the future.
#[inline]
pub unsafe fn double_to_web_idl_int64(x: f64) -> isize {
    if isfinite_f64(x) && x <= MAX_SAFE_INTEGER && x >= MIN_SAFE_INTEGER {
        // All doubles within these limits are trivially convertable to an int.
        return rt::f64_to_isize(x);
    }
    let d = Double::new(x);
    let exponent = d.exponent();
    let bits: usize;
    if exponent < 0 {
        if exponent <= -Double::SIGNIFICAND_SIZE {
            return 0;
        }
        bits = d.significand() >> -exponent;
    } else {
        if exponent > 63 {
            return 0;
        }
        bits = d.significand() << exponent;
        let bits_int64 = bits as isize;
        if bits_int64 == isize::MIN {
            return bits_int64;
        }
    }
    (d.sign() as isize).wrapping_mul(bits as isize)
}

#[inline]
pub unsafe fn double_to_web_idl_uint64(x: f64) -> usize { double_to_web_idl_int64(x) as usize }

/// Returns true if value can be converted to a SMI, and returns the resulting
/// integer value of the SMI in |smi_int_value|.
#[inline]
pub unsafe fn double_to_smi_integer(value: f64, smi_int_value: *mut i32) -> bool {
    if !is_smi_double(value) {
        return false;
    }
    *smi_int_value = fast_d2_i(value);
    // DCHECK(Smi::is_valid(*smi_int_value));
    true
}

#[inline]
pub unsafe fn is_smi_double(value: f64) -> bool {
    value >= Smi::MIN_VALUE as f64
        && value <= Smi::MAX_VALUE as f64
        && !is_minus_zero(value)
        && value == fast_i2_d(fast_d2_i(value))
}

/// Integer32 is an integer that can be represented as a signed 32-bit
/// integer. It has to be in the range [-2^31, 2^31 - 1].
/// We also have to check for negative 0 as it is not an Integer32.
#[inline]
pub unsafe fn is_int32_double(value: f64) -> bool {
    value >= MIN_INT as f64 && value <= MAX_INT as f64 && !is_minus_zero(value) && value == fast_i2_d(fast_d2_i(value))
}

/// UInteger32 is an integer that can be represented as an unsigned 32-bit
/// integer. It has to be in the range [0, 2^32 - 1].
/// We also have to check for negative 0 as it is not a UInteger32.
#[inline]
pub unsafe fn is_uint32_double(value: f64) -> bool {
    !is_minus_zero(value) && value >= 0.0 && value <= MAX_UINT32 as f64 && value == fast_ui2_d(fast_d2_ui(value))
}

/// Tries to convert |value| to a uint32, setting the result in |uint32_value|.
/// If the output does not compare equal to the input, returns false and the
/// value in |uint32_value| is left unspecified.
/// Used for conversions such as in ECMA-262 15.4.2.2, which check "ToUint32(len)
/// is equal to len".
#[inline]
pub unsafe fn double_to_uint32_if_equal_to_self(value: f64, uint32_value: *mut u32) -> bool {
    let _2_pow52: f64 = 4503599627370496.0;
    let valid_top_bits: u32 = 0x43300000;
    let bottom_bit_mask: usize = 0x0000_0000_FFFF_FFFF;
    // Add 2^52 to the double, to place valid uint32 values in the low-significant
    // bits of the exponent, by effectively setting the (implicit) top bit of the
    // significand. Note that this addition also normalises 0.0 and -0.0.
    let shifted_value = value + _2_pow52;
    // At this point, a valid uint32 valued double will be represented as:
    //
    // sign = 0
    // exponent = 52
    // significand = 1. 00...00 <value>
    //       implicit^          ^^^^^^^ 32 bits
    //                  ^^^^^^^^^^^^^^^ 52 bits
    //
    // Therefore, we can first check the top 32 bits to make sure that the sign,
    // exponent and remaining significand bits are valid, and only then check the
    // value in the bottom 32 bits.

    let result = bit_cast::<usize, _>(&raw const shifted_value);
    if result >> 32 == valid_top_bits as usize {
        *uint32_value = (result & bottom_bit_mask) as u32;
        return fast_ui2_d((result & bottom_bit_mask) as u32) == value;
    }
    false
}

#[inline]
pub unsafe fn number_to_int32(number: TaggedObject) -> i32 {
    if is_smi_object(number) {
        return Smi::to_int(number);
    }
    double_to_int32(HeapNumber::value(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number).arrow()))
}

#[inline]
pub unsafe fn number_to_uint32(number: TaggedObject) -> u32 {
    if is_smi_object(number) {
        return Smi::to_int(number) as u32;
    }
    double_to_uint32(HeapNumber::value(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number).arrow()))
}

/// Convert from Number object to C integer.
#[inline]
pub unsafe fn positive_number_to_uint32(number: TaggedObject) -> u32 {
    if is_smi_object(number) {
        let value = Smi::to_int(number);
        if value <= 0 {
            return 0;
        }
        return value as u32;
    }
    let value = HeapNumber::value(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number).arrow());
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
pub unsafe fn number_to_int64(number: TaggedObject) -> isize {
    if is_smi_object(number) {
        return Smi::to_int(number) as isize;
    }
    let d = HeapNumber::value(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number).arrow());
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
pub unsafe fn positive_number_to_uint64(number: TaggedObject) -> usize {
    if is_smi_object(number) {
        let value = Smi::to_int(number);
        if value <= 0 {
            return 0;
        }
        return value as usize;
    }
    let value = HeapNumber::value(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number).arrow());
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
pub unsafe fn try_number_to_size(number: TaggedObject, result: *mut usize) -> bool {
    // Do not create handles in this function! Don't use SealHandleScope because
    // the function can be used concurrently.
    if is_smi_object(number) {
        let value = Smi::to_int(number);
        rt::dcheck!(Smi::MAX_VALUE as u32 as usize <= usize::MAX);
        if value >= 0 {
            *result = value as usize;
            return true;
        }
        false
    } else {
        let value = HeapNumber::value(cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(number).arrow());
        // If value is compared directly to the limit, the limit will be
        // casted to a double and could end up as limit + 1,
        // because a double might not have enough mantissa bits for it.
        // So we might as well cast the limit first, and use < instead of <=.
        let max_size = usize::MAX as f64;
        if value >= 0.0 && value < max_size {
            let size: usize = rt::f64_to_usize(value);
            if size > MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX {
                return false;
            }
            *result = size;
            true
        } else {
            false
        }
    }
}

/// Converts a number into size_t.
#[inline]
pub unsafe fn number_to_size(number: TaggedObject) -> usize {
    let mut result: usize = 0;
    let is_valid = try_number_to_size(number, &raw mut result);
    check!(is_valid, c"is_valid");
    result
}

/// This function should match the exact semantics of ECMA-262 9.6.
#[inline]
pub unsafe fn double_to_uint32(x: f64) -> u32 { double_to_int32(x) as u32 }

// STLPort doesn't import fpclassify into the std namespace.

// significand_to_chars and its helpers are heavily inspired by
// dragonbox::to_chars.
// See //third_party/dragonbox/src/source/dragonbox_to_chars.cc

pub static RADIX100_TABLE: rt::Const<[i8; 200]> = rt::Const::new(rt::chars(b"00010203040506070809101112131415161718192021222324252627282930313233343536373839404142434445464748495051525354555657585960616263646566676869707172737475767778798081828384858687888990919293949596979899"));

pub static RADIX100_HEAD_TABLE: rt::Const<[i8; 200]> = rt::Const::new(rt::chars(b"\0\01\02\03\04\05\06\07\08\09\0101112131415161718192021222324252627282930313233343536373839404142434445464748495051525354555657585960616263646566676869707172737475767778798081828384858687888990919293949596979899"));

pub unsafe fn convert2_digits(n: u8, buffer: *mut i8) {
    rt::dcheck!((n as usize) < rt::len(RADIX100_TABLE.p()) / 2);
    mem_copy(
        buffer as *mut rt::c_void,
        (RADIX100_TABLE.p() as *const i8).offset((n as i32 * 2) as isize) as *const rt::c_void,
        2,
    );
}

/// Returns count of digits written.
pub unsafe fn convert_head_digits(n: u8, buffer: *mut i8) -> u8 {
    rt::dcheck!((n as usize) < rt::len(RADIX100_HEAD_TABLE.p()) / 2);
    let digit_count = (1 + (n >= 10) as i32) as u8;
    rt::dcheck!(digit_count <= 2);
    mem_copy(
        buffer as *mut rt::c_void,
        (RADIX100_HEAD_TABLE.p() as *const i8).offset((n as i32 * 2) as isize) as *const rt::c_void,
        digit_count as usize,
    );
    digit_count
}

pub unsafe fn convert8_digits(n: u32, buffer: *mut i8) {
    // 281474978 = ceil(2^48 / 1'000'000) + 1
    let mut prod = (n as usize).wrapping_mul(281474978);
    prod >>= 16;
    prod = prod.wrapping_add(1);
    convert2_digits((prod >> 32) as u8, buffer);
    prod = (prod & UINT32_MASK as usize) * 100;
    convert2_digits((prod >> 32) as u8, buffer.add(2));
    prod = (prod & UINT32_MASK as usize) * 100;
    convert2_digits((prod >> 32) as u8, buffer.add(4));
    prod = (prod & UINT32_MASK as usize) * 100;
    convert2_digits((prod >> 32) as u8, buffer.add(6));
}

pub const UINT32_MASK: u32 = MAX_UINT32;

/// Returns count of digits written.
pub unsafe fn convert_up_to9_digits(n: u32, mut buffer: *mut i8) -> u8 {
    if n >= 100_000_000 {
        // 9 digits.
        // 1441151882 = ceil(2^57 / 100'000'000) + 1
        let mut prod = (n as usize).wrapping_mul(1441151882);
        prod >>= 25;
        let head_digit = (prod >> 32) as u8;
        rt::dcheck!(head_digit < 10);
        *buffer = (b'0' as i8).wrapping_add(head_digit as i8);
        // Print remaining 8 digits.
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer.add(1));
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer.add(3));
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer.add(5));
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer.add(7));
        return 9;
    }
    if n >= 1_000_000 {
        // 7 or 8 digits.
        // 281474978 = ceil(2^48 / 1'000'000) + 1
        let mut prod = (n as usize).wrapping_mul(281474978);
        prod >>= 16;
        let head_digits = (prod >> 32) as u8;
        let head_digit_count = convert_head_digits(head_digits, buffer);
        buffer = buffer.offset(head_digit_count as isize);
        // Print remaining 6 digits.
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer);
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer.add(2));
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer.add(4));
        return (6 + head_digit_count as i32) as u8;
    }
    if n >= 10_000 {
        // 5 or 6 digits.
        // 429497 = ceil(2^32 / 10'000)
        let mut prod = (n as usize).wrapping_mul(429497);
        let head_digits = (prod >> 32) as u8;
        let head_digit_count = convert_head_digits(head_digits, buffer);
        buffer = buffer.offset(head_digit_count as isize);
        // Print remaining 4 digits.
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer);
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer.add(2));
        return (4 + head_digit_count as i32) as u8;
    }
    if n >= 100 {
        // 3 or 4 digits.
        // 42949673 = ceil(2^32 / 10'000)
        let mut prod = (n as usize).wrapping_mul(42949673);
        let head_digits = (prod >> 32) as u8;
        let head_digit_count = convert_head_digits(head_digits, buffer);
        buffer = buffer.offset(head_digit_count as isize);
        // Print remaining 2 digits.
        prod = (prod & CONVERT_UP_TO9_DIGITS_UINT32_MASK as usize) * 100;
        convert2_digits((prod >> 32) as u8, buffer);
        return (2 + head_digit_count as i32) as u8;
    }
    // 1 or 2 digits.
    convert_head_digits(n as u8, buffer)
}

pub const CONVERT_UP_TO9_DIGITS_UINT32_MASK: u32 = MAX_UINT32;

/// Returns count of digits written.
pub unsafe fn significand_to_chars(n: usize, buffer: *mut i8) -> u8 {
    rt::dcheck!(n < 99999999999999999); // Only supports up to 17 digits
    if n >= 100_000_000 {
        // If we have at least 9 digits, split into 2 blocks. The second one always
        // has exactly 8 digits.
        let first_block = (n / 100_000_000) as u32;
        let second_block = (n % 100_000_000) as u32;
        let first_block_digits = convert_up_to9_digits(first_block, buffer);
        convert8_digits(second_block, buffer.offset(first_block_digits as isize));
        first_block_digits.wrapping_add(8)
    } else {
        convert_up_to9_digits(n as u32, buffer)
    }
}

/// Helper class for building result strings in a character buffer. The
/// purpose of the class is to use safe operations that checks the
/// buffer bounds on all operations in debug mode.
/// This simple base class does not allow formatted output.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleStringBuilder {
    pub buffer: Vector<i8>,
    pub cursor: *mut i8,
}

impl SimpleStringBuilder {
    #[inline]
    pub unsafe fn new(buffer: *mut i8, size: usize) -> Self {
        Self { buffer: Vector::with_data(buffer, size), cursor: buffer }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !Self::is_finalized(this) {
            Self::finalize(this);
        }
    }

    /// Get the current position in the builder.
    #[inline]
    // DCHECK(!is_finalized());
    pub unsafe fn position(this: *const Self) -> usize { rt::ptr_diff((*this).cursor, (*this).buffer.begin()) as usize }

    /// Add a single character to the builder. It is not allowed to add
    /// 0-characters; use the finalize() method to terminate the string
    /// instead.
    #[inline(always)]
    pub unsafe fn add_character(this: *mut Self, c: i8) {
        rt::dcheck!(c != 0);
        rt::dcheck!(!Self::is_finalized(this));
        // DCHECK_LT(position(), buffer.size());
        let v = (*this).cursor;
        (*this).cursor = v.add(1);
        *v = c;
    }

    /// Add an entire string to the builder. 'len' must be equal to strlen().
    #[inline(always)]
    pub unsafe fn add_string(this: *mut Self, s: *const i8, len: usize) {
        // DCHECK_EQ(len, strlen(s));
        Self::add_substring(this, s, len);
    }

    /// Add a string literal to the builder.
    #[inline(always)]
    pub unsafe fn add_string_literal(this: *mut Self, s: *const [i8; 3]) {
        Self::add_substring(this, s as *const i8, 3 - 1);
    }

    /// Add the first 'n' characters of the given 0-terminated string 's' to the
    /// builder. The input string must have enough characters.
    #[inline(always)]
    pub unsafe fn add_substring(this: *mut Self, s: *const i8, n: usize) {
        rt::dcheck!(!Self::is_finalized(this));
        // DCHECK_LE(position() + n, buffer.size());
        // DCHECK_LE(n, strlen(s));
        mem_copy((*this).cursor as *mut rt::c_void, s as *const rt::c_void, n * CHAR_SIZE as usize);
        (*this).cursor = (*this).cursor.add(n);
    }

    /// Add character padding to the builder. If count is non-positive,
    /// nothing is added to the builder.
    #[inline(always)]
    pub unsafe fn add_padding(this: *mut Self, c: i8, count: i32) {
        rt::dcheck!(!Self::is_finalized(this));
        // DCHECK_LE(position() + std::max(0, count), buffer.size());
        (*this).cursor = fill_n((*this).cursor, count, &raw const c);
    }

    /// Add the decimal representation of the value. The value is expected to be
    /// a positive integer with at most 3 digits.
    #[inline(always)]
    pub unsafe fn add_exponent(this: *mut Self, value: i32) {
        rt::dcheck!(!Self::is_finalized(this));
        rt::dcheck!(value >= 0);
        rt::dcheck!(value <= 999);
        if value >= 100 {
            // d1 = value / 10; d2 = value % 10;
            // 6554 = ceil(2^16 / 10)
            let d1 = (value as u32).wrapping_mul(6554) >> 16;
            let d2 = (value as u32).wrapping_sub(10 * d1);
            // DCHECK_LT(position() + 2, buffer.length());
            convert2_digits(d1 as u8, (*this).cursor);
            (*this).cursor = (*this).cursor.add(2);
            Self::add_character(this, (b'0' as u32).wrapping_add(d2) as i8);
        } else if value >= 10 {
            // DCHECK_LT(position() + 2, buffer.length());
            convert2_digits(value as u8, (*this).cursor);
            (*this).cursor = (*this).cursor.add(2);
        } else {
            rt::dcheck!(value < 10);
            Self::add_character(this, (b'0' as i32 + value) as i8);
        }
    }

    /// Finalize the string by, checking that there is no null-character in the
    /// content. Returns a pointer one past the last character.
    #[inline]
    pub unsafe fn finalize(this: *mut Self) -> *mut i8 {
        rt::dcheck!(!Self::is_finalized(this));
        // DCHECK_LE(position(), buffer.size());
        let ret_ = (*this).cursor;
        (*this).cursor = ptr::null_mut();
        rt::dcheck!(Self::is_finalized(this));
        ret_
    }

    #[inline]
    pub unsafe fn is_finalized(this: *const Self) -> bool { (*this).cursor.is_null() }
}

impl rt::Destroy for SimpleStringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleStringBuilder) { SimpleStringBuilder::destroy(this) }
}

#[inline]
pub unsafe fn junk_string_value() -> f64 { bit_cast::<_, usize>(QUIET_NAN_MASK_STATIC.p()) }

#[inline]
pub unsafe fn signed_zero(negative: bool) -> f64 { if negative { uint64_to_double(Double::SIGN_MASK) } else { 0.0 } }

#[inline]
pub unsafe fn is_digit(x: i32, radix: i32) -> bool {
    (x >= b'0' as i32 && x <= b'9' as i32 && x < (b'0' as i32).wrapping_add(radix))
        || (radix > 10 && x >= b'a' as i32 && x < (b'a' as i32).wrapping_add(radix).wrapping_sub(10))
        || (radix > 10 && x >= b'A' as i32 && x < (b'A' as i32).wrapping_add(radix).wrapping_sub(10))
}

pub unsafe fn sub_string_equals_u8(current: *mut *const u8, end: *const u8, mut substring: *const i8) -> bool {
    // DCHECK(**current == *substring);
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

pub unsafe fn sub_string_equals_u16(current: *mut *const u16, end: *const u16, mut substring: *const i8) -> bool {
    // DCHECK(**current == *substring);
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

/// Returns true if a nonspace character has been found and false if the
/// end was been reached before finding a nonspace character.
#[inline]
pub unsafe fn advance_to_nonspace_u8(current: *mut *const u8, end: *const u8) -> bool {
    while *current != end {
        if !is_white_space_or_line_terminator(**current as u32) {
            return true;
        }
        *current = (*current).add(1);
    }
    false
}

#[inline]
pub unsafe fn advance_to_nonspace_u16(current: *mut *const u16, end: *const u16) -> bool {
    while *current != end {
        if !is_white_space_or_line_terminator(**current as u32) {
            return true;
        }
        *current = (*current).add(1);
    }
    false
}

rt::forward!(*mut *const u8 as AdvanceToNonspace<u8>: advance_to_nonspace(current: Self, end: *const u8) -> bool = advance_to_nonspace_u8);
rt::forward!(*mut *const u16 as AdvanceToNonspace<u16>: advance_to_nonspace(current: Self, end: *const u16) -> bool = advance_to_nonspace_u16);

/// Parsing integers with radix 2, 4, 8, 16, 32. Assumes current != end.
pub unsafe fn internal_string_to_int_double<const RADIX_LOG_2: i32>(
    start: *const u8,
    end: *const u8,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // DCHECK_NE(current, end);
    // Skip leading 0s.
    while *current == b'0' {
        current = current.add(1);
        if current == end {
            return signed_zero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << RADIX_LOG_2;
    let lim_0 = b'0' as i32 + if 1i32 << RADIX_LOG_2 < 10 { 1 << RADIX_LOG_2 } else { 10 };
    let lim_a = b'a' as i32 + ((1 << RADIX_LOG_2) - 10);
    let lim_a_2 = b'A' as i32 + ((1 << RADIX_LOG_2) - 10);
    loop {
        let digit: i32 = if *current >= b'0' && (*current as i32) < lim_0 {
            *current as i8 as i32 - b'0' as i32
        } else if *current >= b'a' && (*current as i32) < lim_a {
            *current as i8 as i32 - b'a' as i32 + 10
        } else if *current >= b'A' && (*current as i32) < lim_a_2 {
            *current as i8 as i32 - b'A' as i32 + 10
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return junk_string_value();
            }
            if allow_trailing_junk || !advance_to_nonspace_u8(&raw mut current, end) {
                break;
            }
            return junk_string_value();
        };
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
            let dropped_bits = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let max_exponent: i32 = 1024;
            let mut zero_tail = true;
            loop {
                current = current.add(1);
                if current == end || !is_digit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0';
                if exponent <= max_exponent {
                    exponent = exponent.wrapping_add(RADIX_LOG_2);
                }
            }
            if !allow_trailing_junk && advance_to_nonspace_u8(&raw mut current, end) {
                return junk_string_value();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1); // Rounding up.
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1); // Rounding up.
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
    // DCHECK(number < (int64_t{1} << 53));
    // DCHECK(static_cast<int64_t>(static_cast<double>(number)) == number);
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    // DCHECK_NE(number, 0);
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

pub unsafe fn internal_string_to_int_double_u16<const RADIX_LOG_2: i32>(
    start: *const u16,
    end: *const u16,
    negative: bool,
    allow_trailing_junk: bool,
) -> f64 {
    let mut current = start;
    // DCHECK_NE(current, end);
    // Skip leading 0s.
    while *current == b'0' as u16 {
        current = current.add(1);
        if current == end {
            return signed_zero(negative);
        }
    }
    let mut number: isize = 0;
    let mut exponent: i32 = 0;
    let radix: i32 = 1 << RADIX_LOG_2;
    let lim_0 = b'0' as i32 + if 1i32 << RADIX_LOG_2 < 10 { 1 << RADIX_LOG_2 } else { 10 };
    let lim_a = b'a' as i32 + ((1 << RADIX_LOG_2) - 10);
    let lim_a_2 = b'A' as i32 + ((1 << RADIX_LOG_2) - 10);
    loop {
        let digit: i32 = if *current >= b'0' as u16 && (*current as i32) < lim_0 {
            *current as i8 as i32 - b'0' as i32
        } else if *current >= b'a' as u16 && (*current as i32) < lim_a {
            *current as i8 as i32 - b'a' as i32 + 10
        } else if *current >= b'A' as u16 && (*current as i32) < lim_a_2 {
            *current as i8 as i32 - b'A' as i32 + 10
        } else {
            // We've not found any digits, this must be junk.
            if current == start {
                return junk_string_value();
            }
            if allow_trailing_junk || !advance_to_nonspace_u16(&raw mut current, end) {
                break;
            }
            return junk_string_value();
        };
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
            let dropped_bits = number as i32 & dropped_bits_mask;
            number = number.wrapping_shr(overflow_bits_count as u32);
            exponent = overflow_bits_count;
            // Cap exponent to avoid int overflow on huge digit runs
            let max_exponent: i32 = 1024;
            let mut zero_tail = true;
            loop {
                current = current.add(1);
                if current == end || !is_digit(*current as i32, radix) {
                    break;
                }
                zero_tail = zero_tail && *current == b'0' as u16;
                if exponent <= max_exponent {
                    exponent = exponent.wrapping_add(RADIX_LOG_2);
                }
            }
            if !allow_trailing_junk && advance_to_nonspace_u16(&raw mut current, end) {
                return junk_string_value();
            }
            let middle_value: i32 = 1i32.wrapping_shl(overflow_bits_count.wrapping_sub(1) as u32);
            if dropped_bits > middle_value {
                number = number.wrapping_add(1); // Rounding up.
            } else if dropped_bits == middle_value {
                // Rounding to even to consistency with decimals: half-way case rounds
                // up if significant part is odd and down otherwise.
                if (number & 1) != 0 || !zero_tail {
                    number = number.wrapping_add(1); // Rounding up.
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
    // DCHECK(number < (int64_t{1} << 53));
    // DCHECK(static_cast<int64_t>(static_cast<double>(number)) == number);
    if exponent == 0 {
        if negative {
            if number == 0 {
                return -0.0;
            }
            number = number.wrapping_neg();
        }
        return number as f64;
    }
    // DCHECK_NE(number, 0);
    rt::math::ldexp(if negative { number.wrapping_neg() } else { number } as f64, exponent)
}

impl<const RADIX_LOG_2: i32> InternalStringToIntDouble<RADIX_LOG_2> for *const u8 {
    #[inline(always)]
    unsafe fn internal_string_to_int_double(start: Self, end: Self, negative: bool, allow_trailing_junk: bool) -> f64 {
        internal_string_to_int_double::<RADIX_LOG_2>(start, end, negative, allow_trailing_junk)
    }
}

impl<const RADIX_LOG_2: i32> InternalStringToIntDouble<RADIX_LOG_2> for *const u16 {
    #[inline(always)]
    unsafe fn internal_string_to_int_double(start: Self, end: Self, negative: bool, allow_trailing_junk: bool) -> f64 {
        internal_string_to_int_double_u16::<RADIX_LOG_2>(start, end, negative, allow_trailing_junk)
    }
}

/// Subclasses of StringToIntHelper get access to internal state:
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Running,
    Error,
    Junk,
    Empty,
    Zero,
    Done,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    Negative,
    Positive,
    None,
}

/// ES6 18.2.5 parseInt(string, radix) (with NumberParseIntHelper subclass);
/// and BigInt parsing cases from https://tc39.es/proposal-bigint/
/// (with StringToBigIntHelper subclass).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToIntHelper {
    pub vptr: *const rt::Table,
    pub subject: DirectHandle<String>,
    pub raw_one_byte_subject: *const u8,
    pub raw_two_byte_subject: *const u16,
    pub radix: i32,
    pub cursor: usize,
    pub length: usize,
    pub sign: Sign,
    pub leading_zero: bool,
    pub allow_binary_and_octal_prefixes: bool,
    pub allow_trailing_junk: bool,
    pub state: State,
}

impl StringToIntHelper {
    #[inline]
    pub unsafe fn construct_with_radix(this: *mut Self, subject: DirectHandle<String>, radix: i32) {
        (*this).vptr = rt::table!(STRING_TO_INT_HELPER_VTABLE);
        (*this).subject = subject;
        (*this).raw_one_byte_subject = ptr::null();
        (*this).raw_two_byte_subject = ptr::null();
        (*this).radix = radix;
        (*this).cursor = 0;
        (*this).length = 0;
        (*this).sign = Sign::None;
        (*this).leading_zero = false;
        (*this).allow_binary_and_octal_prefixes = false;
        (*this).allow_trailing_junk = true;
        (*this).state = State::Running;
        // DCHECK(subject->is_flat());
    }

    /// Used for the NumberParseInt operation
    #[inline]
    pub unsafe fn with_radix(subject: *const u8, radix: i32, length: usize) -> Self {
        Self {
            vptr: rt::table!(STRING_TO_INT_HELPER_VTABLE),
            subject: DirectHandle::new(),
            raw_one_byte_subject: subject,
            raw_two_byte_subject: ptr::null(),
            radix,
            cursor: 0,
            length,
            sign: Sign::None,
            leading_zero: false,
            allow_binary_and_octal_prefixes: false,
            allow_trailing_junk: true,
            state: State::Running,
        }
    }

    #[inline]
    pub unsafe fn new_u16(subject: *const u16, radix: i32, length: usize) -> Self {
        Self {
            vptr: rt::table!(STRING_TO_INT_HELPER_VTABLE),
            subject: DirectHandle::new(),
            raw_one_byte_subject: ptr::null(),
            raw_two_byte_subject: subject,
            radix,
            cursor: 0,
            length,
            sign: Sign::None,
            leading_zero: false,
            allow_binary_and_octal_prefixes: false,
            allow_trailing_junk: true,
            state: State::Running,
        }
    }

    /// Used for the string_to_bigint operation.
    #[inline]
    pub unsafe fn construct(this: *mut Self, subject: DirectHandle<String>) {
        (*this).vptr = rt::table!(STRING_TO_INT_HELPER_VTABLE);
        (*this).subject = subject;
        (*this).raw_one_byte_subject = ptr::null();
        (*this).raw_two_byte_subject = ptr::null();
        (*this).radix = 0;
        (*this).cursor = 0;
        (*this).length = 0;
        (*this).sign = Sign::None;
        (*this).leading_zero = false;
        (*this).allow_binary_and_octal_prefixes = false;
        (*this).allow_trailing_junk = true;
        (*this).state = State::Running;
        // DCHECK(subject->is_flat());
    }

    /// Used for parsing BigInt literals, where the input is a Zone-allocated
    /// buffer of one-byte digits, along with an optional radix prefix.
    #[inline]
    pub unsafe fn new(subject: *const u8, length: usize) -> Self {
        Self {
            vptr: rt::table!(STRING_TO_INT_HELPER_VTABLE),
            subject: DirectHandle::new(),
            raw_one_byte_subject: subject,
            raw_two_byte_subject: ptr::null(),
            radix: 0,
            cursor: 0,
            length,
            sign: Sign::None,
            leading_zero: false,
            allow_binary_and_octal_prefixes: false,
            allow_trailing_junk: true,
            state: State::Running,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Subclasses must implement these:
    #[inline(always)]
    pub unsafe fn parse_one_byte(this: *mut Self, start: *const u8) {
        ((**(this as *const *const StringToIntHelperVtable)).parse_one_byte)(this, start)
    }

    #[inline(always)]
    pub unsafe fn parse_two_byte(this: *mut Self, start: *const u16) {
        ((**(this as *const *const StringToIntHelperVtable)).parse_two_byte)(this, start)
    }

    /// Subclass constructors should call these for configuration before calling
    /// parse_int().
    #[inline]
    pub unsafe fn set_allow_binary_and_octal_prefixes(this: *mut Self) {
        (*this).allow_binary_and_octal_prefixes = true;
    }

    #[inline]
    pub unsafe fn set_disallow_trailing_junk(this: *mut Self) { (*this).allow_trailing_junk = false; }

    #[inline]
    pub unsafe fn allow_trailing_junk(this: *mut Self) -> bool { (*this).allow_trailing_junk }

    #[inline]
    pub unsafe fn is_one_byte(this: *const Self) -> bool {
        if !(*this).raw_two_byte_subject.is_null() {
            return false;
        }
        !(*this).raw_one_byte_subject.is_null()
            || String::is_one_byte_representation_underneath((*this).subject.deref())
    }

    #[inline]
    pub unsafe fn get_one_byte_vector(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> ConstVector<u8> {
        if !(*this).raw_one_byte_subject.is_null() {
            return ConstVector::with_data((*this).raw_one_byte_subject, (*this).length);
        }
        {
            let mut t = rt::room!(FlatContent);
            String::get_flat_content(&raw mut t, (*this).subject.arrow().arrow().arrow(), no_gc);
            FlatContent::to_one_byte_vector(&raw mut t)
        }
    }

    #[inline]
    pub unsafe fn get_two_byte_vector(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> ConstVector<u16> {
        if !(*this).raw_two_byte_subject.is_null() {
            return ConstVector::with_data((*this).raw_two_byte_subject, (*this).length);
        }
        {
            let mut t = rt::room!(FlatContent);
            String::get_flat_content(&raw mut t, (*this).subject.arrow().arrow().arrow(), no_gc);
            FlatContent::to_uc16_vector(&raw mut t)
        }
    }

    #[inline]
    pub unsafe fn radix(this: *mut Self) -> i32 { (*this).radix }

    #[inline]
    pub unsafe fn cursor(this: *mut Self) -> usize { (*this).cursor }

    #[inline]
    pub unsafe fn length(this: *mut Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn negative(this: *mut Self) -> bool { matches!((*this).sign, Sign::Negative) }

    #[inline]
    pub unsafe fn sign(this: *mut Self) -> Sign { (*this).sign }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> State { (*this).state }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, state: State) { (*this).state = state; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToIntHelperVtable {
    pub destroy: unsafe fn(*mut StringToIntHelper),
    pub delete: unsafe fn(*mut StringToIntHelper),
    pub parse_one_byte: unsafe fn(*mut StringToIntHelper, *const u8),
    pub parse_two_byte: unsafe fn(*mut StringToIntHelper, *const u16),
}

pub static STRING_TO_INT_HELPER_VTABLE: rt::Const<(rt::VTable<StringToIntHelperVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringToIntHelperVtable {
            destroy: StringToIntHelper::destroy,
            delete: |p0| unsafe {
                StringToIntHelper::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            parse_one_byte: |p0, p1| rt::pure_virtual(),
            parse_two_byte: |p0, p1| rt::pure_virtual(),
        },
    },));

impl StringToIntHelper {
    /// Subclasses must call this to do all the work.
    pub unsafe fn parse_int(this: *mut Self) {
        let no_gc = DisallowGarbageCollection::new();
        if Self::is_one_byte(this) {
            let vector = Self::get_one_byte_vector(this, &raw const no_gc);
            Self::detect_radix_internal_u8(this, vector.begin(), vector.size());
            if !matches!((*this).state, State::Running) {
                return;
            }
            Self::parse_one_byte(this, vector.begin());
        } else {
            let vector = Self::get_two_byte_vector(this, &raw const no_gc);
            Self::detect_radix_internal_u16(this, vector.begin(), vector.size());
            if !matches!((*this).state, State::Running) {
                return;
            }
            Self::parse_two_byte(this, vector.begin());
        }
    }

    pub unsafe fn detect_radix_internal_u8(this: *mut Self, mut current: *const u8, length: usize) {
        let start = current;
        (*this).length = length;
        let end = start.add(length);
        if !advance_to_nonspace_u8(&raw mut current, end) {
            Self::set_state(this, State::Empty);
            return;
        }
        if *current == b'+' {
            // Ignore leading sign; skip following spaces.
            current = current.add(1);
            if current == end {
                Self::set_state(this, State::Junk);
                return;
            }
            (*this).sign = Sign::Positive;
        } else if *current == b'-' {
            current = current.add(1);
            if current == end {
                Self::set_state(this, State::Junk);
                return;
            }
            (*this).sign = Sign::Negative;
        }
        if (*this).radix == 0 {
            // Radix detection.
            (*this).radix = 10;
            if *current == b'0' {
                current = current.add(1);
                if current == end {
                    Self::set_state(this, State::Zero);
                    return;
                }
                if *current == b'x' || *current == b'X' {
                    (*this).radix = 16;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, State::Junk);
                        return;
                    }
                } else if (*this).allow_binary_and_octal_prefixes && (*current == b'o' || *current == b'O') {
                    (*this).radix = 8;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, State::Junk);
                        return;
                    }
                } else if (*this).allow_binary_and_octal_prefixes && (*current == b'b' || *current == b'B') {
                    (*this).radix = 2;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, State::Junk);
                        return;
                    }
                } else {
                    (*this).leading_zero = true;
                }
            }
        } else if (*this).radix == 16 {
            if *current == b'0' {
                // Allow "0x" prefix.
                current = current.add(1);
                if current == end {
                    Self::set_state(this, State::Zero);
                    return;
                }
                if *current == b'x' || *current == b'X' {
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, State::Junk);
                        return;
                    }
                } else {
                    (*this).leading_zero = true;
                }
            }
        }
        // Skip leading zeros.
        while *current == b'0' {
            (*this).leading_zero = true;
            current = current.add(1);
            if current == end {
                Self::set_state(this, State::Zero);
                return;
            }
        }
        // Detect leading zeros with junk after them, if allowed.
        if (*this).leading_zero && (*this).allow_trailing_junk && !is_digit(*current as i32, (*this).radix) {
            Self::set_state(this, State::Zero);
            return;
        }
        if !(*this).leading_zero && !is_digit(*current as i32, (*this).radix) {
            Self::set_state(this, State::Junk);
            return;
        }
        // DCHECK(radix >= 2 && radix <= 36);
        (*this).cursor = rt::ptr_diff(current, start) as usize;
    }

    pub unsafe fn detect_radix_internal_u16(this: *mut Self, mut current: *const u16, length: usize) {
        let start = current;
        (*this).length = length;
        let end = start.add(length);
        if !advance_to_nonspace_u16(&raw mut current, end) {
            Self::set_state(this, State::Empty);
            return;
        }
        if *current == b'+' as u16 {
            // Ignore leading sign; skip following spaces.
            current = current.add(1);
            if current == end {
                Self::set_state(this, State::Junk);
                return;
            }
            (*this).sign = Sign::Positive;
        } else if *current == b'-' as u16 {
            current = current.add(1);
            if current == end {
                Self::set_state(this, State::Junk);
                return;
            }
            (*this).sign = Sign::Negative;
        }
        if (*this).radix == 0 {
            // Radix detection.
            (*this).radix = 10;
            if *current == b'0' as u16 {
                current = current.add(1);
                if current == end {
                    Self::set_state(this, State::Zero);
                    return;
                }
                if *current == b'x' as u16 || *current == b'X' as u16 {
                    (*this).radix = 16;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, State::Junk);
                        return;
                    }
                } else if (*this).allow_binary_and_octal_prefixes
                    && (*current == b'o' as u16 || *current == b'O' as u16)
                {
                    (*this).radix = 8;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, State::Junk);
                        return;
                    }
                } else if (*this).allow_binary_and_octal_prefixes
                    && (*current == b'b' as u16 || *current == b'B' as u16)
                {
                    (*this).radix = 2;
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, State::Junk);
                        return;
                    }
                } else {
                    (*this).leading_zero = true;
                }
            }
        } else if (*this).radix == 16 {
            if *current == b'0' as u16 {
                // Allow "0x" prefix.
                current = current.add(1);
                if current == end {
                    Self::set_state(this, State::Zero);
                    return;
                }
                if *current == b'x' as u16 || *current == b'X' as u16 {
                    current = current.add(1);
                    if current == end {
                        Self::set_state(this, State::Junk);
                        return;
                    }
                } else {
                    (*this).leading_zero = true;
                }
            }
        }
        // Skip leading zeros.
        while *current == b'0' as u16 {
            (*this).leading_zero = true;
            current = current.add(1);
            if current == end {
                Self::set_state(this, State::Zero);
                return;
            }
        }
        // Detect leading zeros with junk after them, if allowed.
        if (*this).leading_zero && (*this).allow_trailing_junk && !is_digit(*current as i32, (*this).radix) {
            Self::set_state(this, State::Zero);
            return;
        }
        if !(*this).leading_zero && !is_digit(*current as i32, (*this).radix) {
            Self::set_state(this, State::Junk);
            return;
        }
        // DCHECK(radix >= 2 && radix <= 36);
        (*this).cursor = rt::ptr_diff(current, start) as usize;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberParseIntHelper {
    pub base: StringToIntHelper,
    pub result: f64,
}

impl NumberParseIntHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringToIntHelper::destroy(this as *mut StringToIntHelper); }

    #[inline]
    pub unsafe fn new(string: DirectHandle<String>, radix: i32) -> Self {
        let mut this = Self { base: rt::room!(StringToIntHelper), result: 0.0 };
        StringToIntHelper::construct_with_radix(&raw mut this as *mut StringToIntHelper, string, radix);
        this.base.vptr = rt::table!(NUMBER_PARSE_INT_HELPER_VTABLE);
        this.result = 0.0;
        this
    }

    #[inline]
    pub unsafe fn new_str(string: *const u8, radix: i32, length: usize) -> Self {
        let mut this = Self { base: StringToIntHelper::with_radix(string, radix, length), result: 0.0 };
        this.base.vptr = rt::table!(NUMBER_PARSE_INT_HELPER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_u16(string: *const u16, radix: i32, length: usize) -> Self {
        let mut this = Self { base: StringToIntHelper::new_u16(string, radix, length), result: 0.0 };
        this.base.vptr = rt::table!(NUMBER_PARSE_INT_HELPER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn parse_internal<Char: Copy>(this: *mut Self, start: *const Char)
    where
        Self: HandleBaseTenCase<Char> + HandleGenericCase<Char>,
        *const Char: InternalStringToIntDouble<1>
            + InternalStringToIntDouble<2>
            + InternalStringToIntDouble<3>
            + InternalStringToIntDouble<4>
            + InternalStringToIntDouble<5>,
    {
        let current = start.add(StringToIntHelper::cursor(this as *mut StringToIntHelper));
        let end = start.add(StringToIntHelper::length(this as *mut StringToIntHelper));
        if StringToIntHelper::radix(this as *mut StringToIntHelper) == 10 {
            <Self as HandleBaseTenCase<Char>>::handle_base_ten_case(this, current, end);
            return;
        }
        if is_power_of_two_i32(StringToIntHelper::radix(this as *mut StringToIntHelper)) {
            (*this).result = Self::handle_power_of_two_case(this, current, end);
            StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Done);
            return;
        }
        <Self as HandleGenericCase<Char>>::handle_generic_case(this, current, end);
    }

    #[inline]
    pub unsafe fn handle_power_of_two_case<Char: Copy>(this: *mut Self, current: *const Char, end: *const Char) -> f64
    where
        *const Char: InternalStringToIntDouble<1>
            + InternalStringToIntDouble<2>
            + InternalStringToIntDouble<3>
            + InternalStringToIntDouble<4>
            + InternalStringToIntDouble<5>,
    {
        let allow_trailing_junk = true;
        // get_result() will take care of the sign bit, so ignore it for now.
        let negative = false;
        match StringToIntHelper::radix(this as *mut StringToIntHelper) {
            2 => <*const Char as InternalStringToIntDouble<1>>::internal_string_to_int_double(
                current,
                end,
                negative,
                allow_trailing_junk,
            ),
            4 => <*const Char as InternalStringToIntDouble<2>>::internal_string_to_int_double(
                current,
                end,
                negative,
                allow_trailing_junk,
            ),
            8 => <*const Char as InternalStringToIntDouble<3>>::internal_string_to_int_double(
                current,
                end,
                negative,
                allow_trailing_junk,
            ),
            16 => <*const Char as InternalStringToIntDouble<4>>::internal_string_to_int_double(
                current,
                end,
                negative,
                allow_trailing_junk,
            ),
            32 => <*const Char as InternalStringToIntDouble<5>>::internal_string_to_int_double(
                current,
                end,
                negative,
                allow_trailing_junk,
            ),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn parse_one_byte(this: *mut Self, start: *const u8) { Self::parse_internal(this, start); }

    #[inline]
    pub unsafe fn parse_two_byte(this: *mut Self, start: *const u16) { Self::parse_internal(this, start); }

    #[inline]
    pub unsafe fn get_result(this: *mut Self) -> f64 {
        StringToIntHelper::parse_int(this as *mut StringToIntHelper);
        match StringToIntHelper::state(this as *mut StringToIntHelper) {
            State::Junk | State::Empty => return junk_string_value(),
            State::Zero => return signed_zero(StringToIntHelper::negative(this as *mut StringToIntHelper)),
            State::Done => {
                return if StringToIntHelper::negative(this as *mut StringToIntHelper) {
                    -(*this).result
                } else {
                    (*this).result
                };
            }
            State::Error | State::Running => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn handle_base_ten_case_u8(this: *mut Self, current: *const u8, end: *const u8) {
        // DCHECK_LT(current, end);
        // DCHECK(isDigit(*current, 10));
        // fast_float takes a char/char16_t instead of a uint8_t/uint16_t. Cast the
        // pointers to match.
        let current_uc = current as *const i8;
        let end_uc = end as *const i8;
        // Use '0' as the decimal point so that after scanning the integer digits,
        // fast_float never matches a fractional part (since the integer loop stops
        // at a non-digit, which cannot be '0'), while chars_format::fixed disables
        // exponent parsing.
        from_chars_advanced_const(current_uc, end_uc, &raw mut (*this).result, HANDLE_BASE_TEN_CASE_OPTIONS_U8);
        // DCHECK_GT(ret.ptr, current_uc);
        StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Done);
    }

    #[inline]
    pub unsafe fn handle_base_ten_case_u16(this: *mut Self, current: *const u16, end: *const u16) {
        // DCHECK_LT(current, end);
        // DCHECK(isDigit(*current, 10));
        // fast_float takes a char/char16_t instead of a uint8_t/uint16_t. Cast the
        // pointers to match.
        let current_uc = current;
        let end_uc = end;
        // Use '0' as the decimal point so that after scanning the integer digits,
        // fast_float never matches a fractional part (since the integer loop stops
        // at a non-digit, which cannot be '0'), while chars_format::fixed disables
        // exponent parsing.
        from_chars_advanced_const(current_uc, end_uc, &raw mut (*this).result, HANDLE_BASE_TEN_CASE_OPTIONS_U16);
        // DCHECK_GT(ret.ptr, current_uc);
        StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Done);
    }
}

/// Use '0' as the decimal point so that after scanning the integer digits,
/// fast_float never matches a fractional part (since the integer loop stops
/// at a non-digit, which cannot be '0'), while chars_format::fixed disables
/// exponent parsing.
pub const HANDLE_BASE_TEN_CASE_OPTIONS_U16: parse_options_t<u16> =
    parse_options_t::<u16> { format: 20, decimal_point: b'0' as u16, base: 10 };

pub const HANDLE_BASE_TEN_CASE_OPTIONS_U8: parse_options =
    parse_options { format: 20, decimal_point: b'0' as i8, base: 10 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberParseIntHelperVtable {
    pub destroy: unsafe fn(*mut NumberParseIntHelper),
    pub delete: unsafe fn(*mut NumberParseIntHelper),
    pub parse_one_byte: unsafe fn(*mut NumberParseIntHelper, *const u8),
    pub parse_two_byte: unsafe fn(*mut NumberParseIntHelper, *const u16),
}

pub static NUMBER_PARSE_INT_HELPER_VTABLE: rt::Const<(rt::VTable<NumberParseIntHelperVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: NumberParseIntHelperVtable {
            destroy: NumberParseIntHelper::destroy,
            delete: |p0| unsafe {
                NumberParseIntHelper::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            parse_one_byte: NumberParseIntHelper::parse_one_byte,
            parse_two_byte: NumberParseIntHelper::parse_two_byte,
        },
    },));

pub trait HandleBaseTenCase<Char>: Sized {
    unsafe fn handle_base_ten_case(this: *mut NumberParseIntHelper, current: *const Char, end: *const Char);
}

pub trait HandleGenericCase<Char>: Sized {
    unsafe fn handle_generic_case(this: *mut NumberParseIntHelper, current: *const Char, end: *const Char);
}

pub trait InternalStringToIntDouble<const RADIX_LOG_2: i32>: Sized {
    unsafe fn internal_string_to_int_double(start: Self, end: Self, negative: bool, allow_trailing_junk: bool) -> f64;
}

rt::forward!(NumberParseIntHelper as HandleBaseTenCase<u8>: handle_base_ten_case(this: *mut Self, current: *const u8, end: *const u8) = Self::handle_base_ten_case_u8);
rt::forward!(NumberParseIntHelper as HandleBaseTenCase<u16>: handle_base_ten_case(this: *mut Self, current: *const u16, end: *const u16) = Self::handle_base_ten_case_u16);

impl NumberParseIntHelper {
    pub unsafe fn handle_generic_case_u8(this: *mut Self, mut current: *const u8, end: *const u8) {
        // The following code causes accumulating rounding error for numbers greater
        // than ~2^56. It's explicitly allowed in the spec: "if R is not 2, 4, 8, 10,
        // 16, or 32, then mathInt may be an implementation-dependent approximation to
        // the mathematical integer value" (15.1.2.2).

        let lim_0 = (b'0' as i32).wrapping_add(if StringToIntHelper::radix(this as *mut StringToIntHelper) < 10 {
            StringToIntHelper::radix(this as *mut StringToIntHelper)
        } else {
            10
        });
        let lim_a =
            (b'a' as i32).wrapping_add(StringToIntHelper::radix(this as *mut StringToIntHelper).wrapping_sub(10));
        let lim_a_2 =
            (b'A' as i32).wrapping_add(StringToIntHelper::radix(this as *mut StringToIntHelper).wrapping_sub(10));
        // NOTE: The code for computing the value may seem a bit complex at
        // first glance. It is structured to use 32-bit multiply-and-add
        // loops as long as possible to avoid losing precision.

        let mut done = false;
        loop {
            // Parse the longest part of the string starting at {current}
            // possible while keeping the multiplier, and thus the part
            // itself, within 32 bits.
            let mut part: u32 = 0;
            let mut multiplier: u32 = 1;
            loop {
                let d: u32 = if *current >= b'0' && (*current as i32) < lim_0 {
                    (*current as u32).wrapping_sub(b'0' as u32)
                } else if *current >= b'a' && (*current as i32) < lim_a {
                    (*current as u32).wrapping_sub(b'a' as u32).wrapping_add(10)
                } else if *current >= b'A' && (*current as i32) < lim_a_2 {
                    (*current as u32).wrapping_sub(b'A' as u32).wrapping_add(10)
                } else {
                    done = true;
                    break;
                };
                // Update the value of the part as long as the multiplier fits
                // in 32 bits. When we can't guarantee that the next iteration
                // will not overflow the multiplier, we stop parsing the part
                // by leaving the loop.
                let maximum_multiplier = MAX_UINT32 / 36;
                let m = multiplier.wrapping_mul(StringToIntHelper::radix(this as *mut StringToIntHelper) as u32);
                if m > maximum_multiplier {
                    break;
                }
                part =
                    part.wrapping_mul(StringToIntHelper::radix(this as *mut StringToIntHelper) as u32).wrapping_add(d);
                multiplier = m;
                // DCHECK(multiplier > part);
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            (*this).result = (*this).result * multiplier as f64 + part as f64;
            if done {
                break;
            }
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && advance_to_nonspace_u8(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Junk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Done);
    }

    pub unsafe fn handle_generic_case_u16(this: *mut Self, mut current: *const u16, end: *const u16) {
        // The following code causes accumulating rounding error for numbers greater
        // than ~2^56. It's explicitly allowed in the spec: "if R is not 2, 4, 8, 10,
        // 16, or 32, then mathInt may be an implementation-dependent approximation to
        // the mathematical integer value" (15.1.2.2).

        let lim_0 = (b'0' as i32).wrapping_add(if StringToIntHelper::radix(this as *mut StringToIntHelper) < 10 {
            StringToIntHelper::radix(this as *mut StringToIntHelper)
        } else {
            10
        });
        let lim_a =
            (b'a' as i32).wrapping_add(StringToIntHelper::radix(this as *mut StringToIntHelper).wrapping_sub(10));
        let lim_a_2 =
            (b'A' as i32).wrapping_add(StringToIntHelper::radix(this as *mut StringToIntHelper).wrapping_sub(10));
        // NOTE: The code for computing the value may seem a bit complex at
        // first glance. It is structured to use 32-bit multiply-and-add
        // loops as long as possible to avoid losing precision.

        let mut done = false;
        loop {
            // Parse the longest part of the string starting at {current}
            // possible while keeping the multiplier, and thus the part
            // itself, within 32 bits.
            let mut part: u32 = 0;
            let mut multiplier: u32 = 1;
            loop {
                let d: u32 = if *current >= b'0' as u16 && (*current as i32) < lim_0 {
                    (*current as u32).wrapping_sub(b'0' as u32)
                } else if *current >= b'a' as u16 && (*current as i32) < lim_a {
                    (*current as u32).wrapping_sub(b'a' as u32).wrapping_add(10)
                } else if *current >= b'A' as u16 && (*current as i32) < lim_a_2 {
                    (*current as u32).wrapping_sub(b'A' as u32).wrapping_add(10)
                } else {
                    done = true;
                    break;
                };
                // Update the value of the part as long as the multiplier fits
                // in 32 bits. When we can't guarantee that the next iteration
                // will not overflow the multiplier, we stop parsing the part
                // by leaving the loop.
                let maximum_multiplier = MAX_UINT32 / 36;
                let m = multiplier.wrapping_mul(StringToIntHelper::radix(this as *mut StringToIntHelper) as u32);
                if m > maximum_multiplier {
                    break;
                }
                part =
                    part.wrapping_mul(StringToIntHelper::radix(this as *mut StringToIntHelper) as u32).wrapping_add(d);
                multiplier = m;
                // DCHECK(multiplier > part);
                current = current.add(1);
                if current == end {
                    done = true;
                    break;
                }
            }
            (*this).result = (*this).result * multiplier as f64 + part as f64;
            if done {
                break;
            }
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && advance_to_nonspace_u16(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Junk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Done);
    }
}

rt::forward!(NumberParseIntHelper as HandleGenericCase<u8>: handle_generic_case(this: *mut Self, current: *const u8, end: *const u8) = Self::handle_generic_case_u8);
rt::forward!(NumberParseIntHelper as HandleGenericCase<u16>: handle_generic_case(this: *mut Self, current: *const u16, end: *const u16) = Self::handle_generic_case_u16);

/// Converts a string to a double value.
pub unsafe fn internal_string_to_double_u8(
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
    if !advance_to_nonspace_u8(&raw mut current, end) {
        return empty_string_val;
    }
    // The non-decimal prefix has to be the first thing after any whitespace,
    // so check for this first.
    if matches!(flag, ConversionFlag::ALLOW_NON_DECIMAL_PREFIX) {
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
                    // "0x".
                    return junk_string_value();
                }
                return internal_string_to_int_double::<4>(prefixed, end, false, false);
            } else if *prefixed == b'o' || *prefixed == b'O' {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    // "0o".
                    return junk_string_value();
                }
                return internal_string_to_int_double::<3>(prefixed, end, false, false);
            } else if *prefixed == b'b' || *prefixed == b'B' {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    // "0b".
                    return junk_string_value();
                }
                return internal_string_to_int_double::<1>(prefixed, end, false, false);
            }
        }
    }
    // From here we are parsing a StrDecimalLiteral, as per
    // https://tc39.es/ecma262/#sec-tonumber-applied-to-the-string-type
    let allow_trailing_junk = matches!(flag, ConversionFlag::ALLOW_TRAILING_JUNK);
    let mut value = 0.0f64;
    // fast_float takes a char/char16_t instead of a uint8_t/uint16_t. Cast the
    // pointers to match.
    let current_uc = current as *const i8;
    let end_uc = end as *const i8;
    let ret_ = from_chars_advanced_const(current_uc, end_uc, &raw mut value, INTERNAL_STRING_TO_DOUBLE_OPTIONS_U8);
    if ret_.ptr == end_uc {
        return value;
    }
    if ret_.ptr > current_uc {
        current = ret_.ptr as *const u8;
        if !allow_trailing_junk && advance_to_nonspace_u8(&raw mut current, end) {
            return junk_string_value();
        }
        return value;
    }
    // Failed to parse any number -- handle ±Infinity before giving up.
    // DCHECK_EQ(ret.ptr, current_uc);
    // DCHECK_NE(current, end);
    let on = *current;
    match on {
        b'+' | 73 => {
            if on == b'+' {
                // Ignore leading plus sign.
                current = current.add(1);
                if current == end {
                    return junk_string_value();
                }
                if *current as i32 != (*INFINITY_STRING.p())[0] as i32 {
                    return junk_string_value();
                }
            }
            if !sub_string_equals_u8(&raw mut current, end, INFINITY_STRING.p() as *const i8) {
                return junk_string_value();
            }
            if !allow_trailing_junk && advance_to_nonspace_u8(&raw mut current, end) {
                return junk_string_value();
            }
            f64::INFINITY
        }
        b'-' => {
            current = current.add(1);
            if current == end {
                return junk_string_value();
            }
            if *current as i32 != (*INFINITY_STRING.p())[0] as i32 {
                return junk_string_value();
            }
            if !sub_string_equals_u8(&raw mut current, end, INFINITY_STRING.p() as *const i8) {
                return junk_string_value();
            }
            if !allow_trailing_junk && advance_to_nonspace_u8(&raw mut current, end) {
                return junk_string_value();
            }
            -f64::INFINITY
        }
        _ => junk_string_value(),
    }
}

pub unsafe fn internal_string_to_double_u16(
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
    if !advance_to_nonspace_u16(&raw mut current, end) {
        return empty_string_val;
    }
    // The non-decimal prefix has to be the first thing after any whitespace,
    // so check for this first.
    if matches!(flag, ConversionFlag::ALLOW_NON_DECIMAL_PREFIX) {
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
                    // "0x".
                    return junk_string_value();
                }
                return internal_string_to_int_double_u16::<4>(prefixed, end, false, false);
            } else if *prefixed == b'o' as u16 || *prefixed == b'O' as u16 {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    // "0o".
                    return junk_string_value();
                }
                return internal_string_to_int_double_u16::<3>(prefixed, end, false, false);
            } else if *prefixed == b'b' as u16 || *prefixed == b'B' as u16 {
                prefixed = prefixed.add(1);
                if prefixed == end {
                    // "0b".
                    return junk_string_value();
                }
                return internal_string_to_int_double_u16::<1>(prefixed, end, false, false);
            }
        }
    }
    // From here we are parsing a StrDecimalLiteral, as per
    // https://tc39.es/ecma262/#sec-tonumber-applied-to-the-string-type
    let allow_trailing_junk = matches!(flag, ConversionFlag::ALLOW_TRAILING_JUNK);
    let mut value = 0.0f64;
    // fast_float takes a char/char16_t instead of a uint8_t/uint16_t. Cast the
    // pointers to match.
    let current_uc = current;
    let end_uc = end;
    let ret_ = from_chars_advanced_const(current_uc, end_uc, &raw mut value, INTERNAL_STRING_TO_DOUBLE_OPTIONS_U16);
    if ret_.ptr == end_uc {
        return value;
    }
    if ret_.ptr > current_uc {
        current = ret_.ptr;
        if !allow_trailing_junk && advance_to_nonspace_u16(&raw mut current, end) {
            return junk_string_value();
        }
        return value;
    }
    // Failed to parse any number -- handle ±Infinity before giving up.
    // DCHECK_EQ(ret.ptr, current_uc);
    // DCHECK_NE(current, end);
    let on = *current;
    match on {
        43 /* '+' */ | 73 => {
            if on == 43 /* '+' */ {
                // Ignore leading plus sign.
                current = current.add(1);
                if current == end {
                    return junk_string_value();
                }
                if *current as i32 != (*INFINITY_STRING.p())[0] as i32 {
                    return junk_string_value();
                }
            }
            if !sub_string_equals_u16(&raw mut current, end, INFINITY_STRING.p() as *const i8) {
                return junk_string_value();
            }
            if !allow_trailing_junk && advance_to_nonspace_u16(&raw mut current, end) {
                return junk_string_value();
            }
            f64::INFINITY
        }
        45 /* '-' */ => {
            current = current.add(1);
            if current == end {
                return junk_string_value();
            }
            if *current as i32 != (*INFINITY_STRING.p())[0] as i32 {
                return junk_string_value();
            }
            if !sub_string_equals_u16(&raw mut current, end, INFINITY_STRING.p() as *const i8) {
                return junk_string_value();
            }
            if !allow_trailing_junk && advance_to_nonspace_u16(&raw mut current, end) {
                return junk_string_value();
            }
            -f64::INFINITY
        }
        _ => junk_string_value(),
    }
}

pub const INTERNAL_STRING_TO_DOUBLE_OPTIONS_U16: parse_options_t<u16> =
    parse_options_t::<u16> { format: 149, decimal_point: b'.' as u16, base: 10 };

pub const INTERNAL_STRING_TO_DOUBLE_OPTIONS_U8: parse_options =
    parse_options { format: 149, decimal_point: b'.' as i8, base: 10 };

pub static INFINITY_STRING: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Infinity"));

/// This version expects a zero-terminated character array.
pub unsafe fn string_to_double(str_: *const i8, flags: ConversionFlag, empty_string_val: f64) -> f64 {
    // We use {base::one_byte_vector} instead of {std::string_view} to avoid
    // instantiating the internal_string_to_double() template for {const char*} as
    // well.
    string_to_double_u8(one_byte_vector(str_), flags, empty_string_val)
}

/// Converts a string into a double value according to ECMA-262 9.3.1
pub unsafe fn string_to_double_u8(str_: ConstVector<u8>, flags: ConversionFlag, empty_string_val: f64) -> f64 {
    internal_string_to_double_u8(str_.begin(), str_.end(), flags, empty_string_val)
}

pub unsafe fn string_to_double_u16(str_: ConstVector<u16>, flags: ConversionFlag, empty_string_val: f64) -> f64 {
    internal_string_to_double_u16(str_.begin(), str_.end(), flags, empty_string_val)
}

/// Converts a binary string (of the form `0b[0-1]*`) into a double value
/// according to https://tc39.es/ecma262/#sec-numericvalue
// DCHECK_EQ(str[0], '0');
// DCHECK_EQ(tolower(str[1]), 'b');
pub unsafe fn binary_string_to_double(str_: ConstVector<u8>) -> f64 {
    internal_string_to_int_double::<1>(str_.begin().add(2), str_.end(), false, false)
}

/// Converts an octal string (of the form `0o[0-8]*`) into a double value
/// according to https://tc39.es/ecma262/#sec-numericvalue
// DCHECK_EQ(str[0], '0');
// DCHECK_EQ(tolower(str[1]), 'o');
pub unsafe fn octal_string_to_double(str_: ConstVector<u8>) -> f64 {
    internal_string_to_int_double::<3>(str_.begin().add(2), str_.end(), false, false)
}

/// Converts a hex string (of the form `0x[0-9a-f]*`) into a double value
/// according to https://tc39.es/ecma262/#sec-numericvalue
// DCHECK_EQ(str[0], '0');
// DCHECK_EQ(tolower(str[1]), 'x');
pub unsafe fn hex_string_to_double(str_: ConstVector<u8>) -> f64 {
    internal_string_to_int_double::<4>(str_.begin().add(2), str_.end(), false, false)
}

/// Converts an implicit octal string (a.k.a. LegacyOctalIntegerLiteral, of the
/// form `0[0-7]*`) into a double value according to
/// https://tc39.es/ecma262/#sec-numericvalue
pub unsafe fn implicit_octal_string_to_double(str_: ConstVector<u8>) -> f64 {
    internal_string_to_int_double::<3>(str_.begin(), str_.end(), false, false)
}

pub unsafe fn string_to_int(isolate: *mut Isolate, string: DirectHandle<String>, radix: i32) -> f64 {
    let mut helper = NumberParseIntHelper::new(string, radix);
    NumberParseIntHelper::get_result(&raw mut helper)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToBigIntHelper<IsolateT> {
    pub base: StringToIntHelper,
    pub isolate: *mut IsolateT,
    pub accumulator: FromStringAccumulator,
    pub behavior: StringToBigIntHelperBehavior,
}

impl StringToBigIntHelper<Isolate> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(STRING_TO_BIGINT_HELPER_ISOLATE_VTABLE);
        FromStringAccumulator::destroy(&raw mut (*this).accumulator);
        StringToIntHelper::destroy(this as *mut StringToIntHelper);
    }

    /// Used for string_to_bigint operation (BigInt constructor and == operator).
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, string: DirectHandle<String>) {
        StringToIntHelper::construct(this as *mut StringToIntHelper, string);
        (*this).base.vptr = rt::table!(STRING_TO_BIGINT_HELPER_ISOLATE_VTABLE);
        (*this).isolate = isolate;
        (*this).accumulator =
            FromStringAccumulator::new(BigIntBase::MAX_LENGTH, Processor::platform(Isolate::bigint_processor(isolate)));
        (*this).behavior = StringToBigIntHelperBehavior::StringToBigInt;
        StringToIntHelper::set_allow_binary_and_octal_prefixes(this as *mut StringToIntHelper);
        StringToIntHelper::set_disallow_trailing_junk(this as *mut StringToIntHelper);
    }

    /// Used for parsing BigInt literals, where the input is a buffer of
    /// one-byte ASCII digits, along with an optional radix prefix.
    #[inline]
    pub unsafe fn construct_isolate(this: *mut Self, isolate: *mut Isolate, string: *const u8, length: usize) {
        *(this as *mut StringToIntHelper) = StringToIntHelper::new(string, length);
        (*this).base.vptr = rt::table!(STRING_TO_BIGINT_HELPER_ISOLATE_VTABLE);
        (*this).isolate = isolate;
        (*this).accumulator =
            FromStringAccumulator::new(BigIntBase::MAX_LENGTH, Processor::platform(Isolate::bigint_processor(isolate)));
        (*this).behavior = StringToBigIntHelperBehavior::Literal;
        StringToIntHelper::set_allow_binary_and_octal_prefixes(this as *mut StringToIntHelper);
    }

    #[inline]
    pub unsafe fn parse_one_byte(this: *mut Self, start: *const u8) { Self::parse_internal(this, start); }

    #[inline]
    pub unsafe fn parse_two_byte(this: *mut Self, start: *const u16) { Self::parse_internal(this, start); }
}

impl StringToBigIntHelper<LocalIsolate> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(STRING_TO_BIGINT_HELPER_LOCAL_ISOLATE_VTABLE);
        FromStringAccumulator::destroy(&raw mut (*this).accumulator);
        StringToIntHelper::destroy(this as *mut StringToIntHelper);
    }

    #[inline]
    pub unsafe fn construct_isolate(this: *mut Self, isolate: *mut LocalIsolate, string: *const u8, length: usize) {
        *(this as *mut StringToIntHelper) = StringToIntHelper::new(string, length);
        (*this).base.vptr = rt::table!(STRING_TO_BIGINT_HELPER_LOCAL_ISOLATE_VTABLE);
        (*this).isolate = isolate;
        (*this).accumulator = FromStringAccumulator::new(
            BigIntBase::MAX_LENGTH,
            Processor::platform(LocalIsolate::bigint_processor(isolate)),
        );
        (*this).behavior = StringToBigIntHelperBehavior::Literal;
        StringToIntHelper::set_allow_binary_and_octal_prefixes(this as *mut StringToIntHelper);
    }

    #[inline]
    pub unsafe fn parse_one_byte(this: *mut Self, start: *const u8) { Self::parse_internal(this, start); }

    #[inline]
    pub unsafe fn parse_two_byte(this: *mut Self, start: *const u16) { Self::parse_internal(this, start); }

    /// Used for converting BigInt literals. The scanner has already checked
    /// that the literal is valid and not too big, so this always succeeds.
    #[inline]
    pub unsafe fn decimal_string(this: *mut Self, processor: *mut Processor) -> pair<SandboxChars, u32> {
        // DCHECK_EQ(behavior, Behavior::Literal);
        StringToIntHelper::parse_int(this as *mut StringToIntHelper);
        if matches!(StringToIntHelper::state(this as *mut StringToIntHelper), State::Zero) {
            // Input may have been "0x0" or similar.
            rt::scoped!(SandboxChars, out = SandboxChars::with_ptr(sandbox_alloc_array(1)));
            *out.get() = b'0';
            return pair::<SandboxChars, u32>::with_u1_sandbox_chars(&raw mut out, &mut 1);
        }
        // DCHECK_EQ(state(), State::Done);
        let num_digits = FromStringAccumulator::result_length(&raw mut (*this).accumulator);
        let stack_storage_size = FromStringAccumulator::STACK_PARTS;
        rt::local!(stack_storage, [usize; 8]);
        rt::scoped!(UniquePtrArray<PlatformDeleter, usize>, sandbox_storage = UniquePtrArray::<PlatformDeleter, usize>::with_mutrtcvoid(ptr::null_mut(), PlatformDeleter::new(Processor::platform(processor))));
        let digit_storage: *mut usize = if num_digits <= stack_storage_size {
            stack_storage as *mut usize
        } else {
            UniquePtrArray::reset_with_ptr_ptr(
                &raw mut sandbox_storage,
                Platform::allocate(Processor::platform(processor), num_digits as usize),
            );
            sandbox_storage.get()
        };
        let mut digits = RWDigits::new(digit_storage, num_digits);
        let mut status = Processor::from_string(processor, digits, &raw mut (*this).accumulator);
        // DCHECK_EQ(status, bigint::Status::kOk);
        let mut num_chars = to_string_result_length(digits.base, 10, false);
        rt::scoped!(SandboxChars, out = SandboxChars::with_ptr(sandbox_alloc_array(num_chars as usize)));
        let chars = out.get() as *mut i8;
        status = Processor::to_string(processor, chars, &raw mut num_chars, &raw mut digits.base, 10, false);
        // DCHECK_EQ(status, bigint::Status::kOk);
        pair::with_u1_5(&raw mut out, &raw mut num_chars)
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringToBigIntHelperBehavior {
    StringToBigInt,
    Literal,
}

impl<IsolateT: Copy> StringToBigIntHelper<IsolateT> {
    #[inline]
    pub unsafe fn get_result<T: Copy>(this: *mut Self) -> MaybeHandle<BigInt>
    where
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        FactoryBase<T>: AllocateRawWithImmortalMap + ReadOnlyRoots + factory_base::Isolate<IsolateT>,
        Tagged<FreshlyAllocatedBigInt>: Handle<IsolateT, FreshlyAllocatedBigInt>,
        IsolateT: Factory<T> + BigintProcessor,
    {
        StringToIntHelper::parse_int(this as *mut StringToIntHelper);
        if matches!((*this).behavior, StringToBigIntHelperBehavior::StringToBigInt)
            && !matches!(StringToIntHelper::sign(this as *mut StringToIntHelper), Sign::None)
            && StringToIntHelper::radix(this as *mut StringToIntHelper) != 10
        {
            return MaybeHandle::new();
        }
        if matches!(StringToIntHelper::state(this as *mut StringToIntHelper), State::Empty) {
            if matches!((*this).behavior, StringToBigIntHelperBehavior::StringToBigInt) {
                StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Zero);
            } else {
                unreachable!();
            }
        }
        match StringToIntHelper::state(this as *mut StringToIntHelper) {
            State::Junk | State::Error => return MaybeHandle::new(),
            State::Zero => {
                return MaybeHandle::from_handle(BigInt::zero::<IsolateT, T>(
                    Self::isolate(this),
                    Self::allocation_type(this),
                ));
            }
            State::Done => {
                return BigInt::allocate::<IsolateT, T>(
                    Self::isolate(this),
                    &raw mut (*this).accumulator,
                    StringToIntHelper::negative(this as *mut StringToIntHelper),
                    Self::allocation_type(this),
                );
            }
            State::Empty | State::Running => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut IsolateT { (*this).isolate }

    #[inline]
    pub unsafe fn parse_internal<Char: Copy>(this: *mut Self, start: *const Char)
    where
        FromStringAccumulator: Parse<Char, *const Char>,
        *mut *const Char: AdvanceToNonspace<Char>,
    {
        let mut current = start.add(StringToIntHelper::cursor(this as *mut StringToIntHelper));
        let end = start.add(StringToIntHelper::length(this as *mut StringToIntHelper));
        current = <FromStringAccumulator as Parse<Char, *const Char>>::parse(
            &raw mut (*this).accumulator,
            current,
            end,
            StringToIntHelper::radix(this as *mut StringToIntHelper) as usize,
        );
        let result = FromStringAccumulator::result(&raw mut (*this).accumulator);
        if matches!(result, FromStringAccumulatorResult::MaxSizeExceeded) {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Error);
            return;
        }
        if !StringToIntHelper::allow_trailing_junk(this as *mut StringToIntHelper)
            && <*mut *const Char as AdvanceToNonspace<Char>>::advance_to_nonspace(&raw mut current, end)
        {
            StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Junk);
            return;
        }
        StringToIntHelper::set_state(this as *mut StringToIntHelper, State::Done);
    }

    #[inline]
    pub unsafe fn allocation_type(this: *mut Self) -> AllocationType {
        // For literals, we allocate the BigInt in old space, since it's about
        // to be stored in the interpreter's constants array.
        if matches!((*this).behavior, StringToBigIntHelperBehavior::Literal) {
            AllocationType::Old
        } else {
            AllocationType::Young
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringToBigIntHelperVtable<IsolateT> {
    pub destroy: unsafe fn(*mut StringToBigIntHelper<IsolateT>),
    pub delete: unsafe fn(*mut StringToBigIntHelper<IsolateT>),
    pub parse_one_byte: unsafe fn(*mut StringToBigIntHelper<IsolateT>, *const u8),
    pub parse_two_byte: unsafe fn(*mut StringToBigIntHelper<IsolateT>, *const u16),
}

impl rt::Destroy for StringToBigIntHelper<Isolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringToBigIntHelper<Isolate>) { StringToBigIntHelper::<Isolate>::destroy(this) }
}

pub static STRING_TO_BIGINT_HELPER_ISOLATE_VTABLE: rt::Const<(rt::VTable<StringToBigIntHelperVtable<Isolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringToBigIntHelperVtable::<Isolate> {
            destroy: StringToBigIntHelper::<Isolate>::destroy,
            delete: |p0| unsafe {
                StringToBigIntHelper::<Isolate>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            parse_one_byte: StringToBigIntHelper::<Isolate>::parse_one_byte,
            parse_two_byte: StringToBigIntHelper::<Isolate>::parse_two_byte,
        },
    },));

impl rt::Destroy for StringToBigIntHelper<LocalIsolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringToBigIntHelper<LocalIsolate>) {
        StringToBigIntHelper::<LocalIsolate>::destroy(this)
    }
}

pub static STRING_TO_BIGINT_HELPER_LOCAL_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<StringToBigIntHelperVtable<LocalIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringToBigIntHelperVtable::<LocalIsolate> {
        destroy: StringToBigIntHelper::<LocalIsolate>::destroy,
        delete: |p0| unsafe {
            StringToBigIntHelper::<LocalIsolate>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        parse_one_byte: StringToBigIntHelper::<LocalIsolate>::parse_one_byte,
        parse_two_byte: StringToBigIntHelper::<LocalIsolate>::parse_two_byte,
    },
},));

rt::forward!(StringToBigIntHelper<Isolate> as Construct<Isolate>: construct(this: *mut Self, isolate: *mut Isolate, string: *const u8, length: usize) = Self::construct_isolate);
rt::forward!(StringToBigIntHelper<LocalIsolate> as Construct<LocalIsolate>: construct(this: *mut Self, isolate: *mut LocalIsolate, string: *const u8, length: usize) = Self::construct_isolate);

pub trait Parse<T, CharIt>: Sized {
    unsafe fn parse(this: *mut FromStringAccumulator, start: CharIt, end: CharIt, radix: usize) -> CharIt;
}

pub trait AdvanceToNonspace<Char>: Sized {
    unsafe fn advance_to_nonspace(current: Self, end: *const Char) -> bool;
}

/// This follows https://tc39.es/proposal-bigint/#sec-string-to-bigint
/// semantics: "" => 0n.
pub unsafe fn string_to_bigint(isolate: *mut Isolate, mut string: DirectHandle<String>) -> MaybeHandle<BigInt> {
    string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    rt::object!(helper = StringToBigIntHelper::<Isolate>::construct(isolate, string));
    StringToBigIntHelper::<Isolate>::get_result::<factory::Factory>(helper)
}

pub trait BigintProcessor: Sized {
    unsafe fn bigint_processor(this: *mut Self) -> *mut Processor;
}

pub trait Construct<IsolateT>: Sized {
    unsafe fn construct(this: *mut Self, isolate: *mut IsolateT, string: *const u8, length: usize);
}

/// This version expects a zero-terminated character array. Radix will
/// be inferred from string prefix (case-insensitive):
///   0x -> hex
///   0o -> octal
///   0b -> binary
pub unsafe fn bigint_literal<IsolateT: Copy, T: Copy>(isolate: *mut IsolateT, string: *const i8) -> MaybeHandle<BigInt>
where
    StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
    IsolateT: BigintProcessor + Factory<T>,
    *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
    FactoryBase<T>: AllocateRawWithImmortalMap + ReadOnlyRoots + factory_base::Isolate<IsolateT>,
    Tagged<FreshlyAllocatedBigInt>: Handle<IsolateT, FreshlyAllocatedBigInt>,
{
    Processor::reset_interrupt_check_budget(<IsolateT as BigintProcessor>::bigint_processor(isolate));
    rt::object!(
        StringToBigIntHelper<IsolateT>,
        helper = <StringToBigIntHelper<IsolateT> as Construct<IsolateT>>::construct(
            isolate,
            string as *const u8,
            rt::strlen(string)
        )
    );
    StringToBigIntHelper::<IsolateT>::get_result::<T>(helper)
}

pub unsafe fn bigint_literal_to_decimal(
    isolate: *mut LocalIsolate,
    literal: ConstVector<u8>,
) -> pair<SandboxChars, u32> {
    rt::object!(
        helper = StringToBigIntHelper::<LocalIsolate>::construct_isolate(isolate, literal.begin(), literal.size())
    );
    StringToBigIntHelper::<LocalIsolate>::decimal_string(helper, LocalIsolate::bigint_processor(isolate))
}

pub unsafe fn double_to_string_view(v: f64, buffer: Vector<i8>) -> string_view {
    match fpclassify(v) {
        0 => string_view::of(c"NaN"),
        1 => {
            if v < 0.0 {
                string_view::of(c"-Infinity")
            } else {
                string_view::of(c"Infinity")
            }
        }
        2 => string_view::of(c"0"),
        _ => {
            if is_int32_double(v) {
                // This will trigger if v is -0 and -0.0 is stringified to "0".
                // (see ES section 7.1.12.1
                // https://tc39.es/ecma262/#sec-tostring-applied-to-the-number-type)
                return int_to_string_view(fast_d2_i(v), buffer);
            }
            rt::scoped!(SimpleStringBuilder, builder = SimpleStringBuilder::new(buffer.begin(), buffer.size()));
            let d = to_decimal(v);
            if d.is_negative {
                SimpleStringBuilder::add_character(&raw mut builder, b'-' as i8);
            }
            // Only in debug-builds the buffer is null-terminated.
            rt::local!(decimal_rep, [i8; (BASE10_MAXIMAL_LENGTH + 0) as usize]);
            let length = significand_to_chars(d.significand, decimal_rep as *mut i8) as i32;
            let decimal_point = length.wrapping_add(d.exponent);
            if length <= decimal_point && decimal_point <= 21 {
                // ECMA-262 section 9.8.1 step 6.
                SimpleStringBuilder::add_string(&raw mut builder, decimal_rep as *const i8, length as usize);
                SimpleStringBuilder::add_padding(&raw mut builder, b'0' as i8, decimal_point - length);
            } else if 0 < decimal_point && decimal_point <= 21 {
                // ECMA-262 section 9.8.1 step 7.
                SimpleStringBuilder::add_substring(&raw mut builder, decimal_rep as *const i8, decimal_point as usize);
                SimpleStringBuilder::add_character(&raw mut builder, b'.' as i8);
                SimpleStringBuilder::add_string(
                    &raw mut builder,
                    (decimal_rep as *mut i8).offset(decimal_point as isize),
                    (length - decimal_point) as usize,
                );
            } else if decimal_point <= 0 && decimal_point > -6 {
                // ECMA-262 section 9.8.1 step 8.
                SimpleStringBuilder::add_string_literal(&raw mut builder, rt::literal(b"0.\0"));
                SimpleStringBuilder::add_padding(&raw mut builder, b'0' as i8, -decimal_point);
                SimpleStringBuilder::add_string(&raw mut builder, decimal_rep as *const i8, length as usize);
            } else {
                // ECMA-262 section 9.8.1 step 9 and 10 combined.
                SimpleStringBuilder::add_character(&raw mut builder, (*decimal_rep)[0]);
                if length != 1 {
                    SimpleStringBuilder::add_character(&raw mut builder, b'.' as i8);
                    SimpleStringBuilder::add_string(
                        &raw mut builder,
                        (decimal_rep as *mut i8).add(1),
                        (length - 1) as usize,
                    );
                }
                SimpleStringBuilder::add_character(&raw mut builder, b'e' as i8);
                SimpleStringBuilder::add_character(
                    &raw mut builder,
                    if decimal_point >= 0 { b'+' as i8 } else { b'-' as i8 },
                );
                let mut exponent = decimal_point.wrapping_sub(1);
                if exponent < 0 {
                    exponent = exponent.wrapping_neg();
                }
                SimpleStringBuilder::add_exponent(&raw mut builder, exponent);
            }
            string_view::with_begin(buffer.begin(), SimpleStringBuilder::finalize(&raw mut builder))
        }
    }
}

pub unsafe fn int_to_string_view(mut n: i32, buffer: Vector<i8>) -> string_view {
    let mut negative = true;
    if n >= 0 {
        n = n.wrapping_neg();
        negative = false;
    }
    // Build the string backwards from the least significant digit.
    let mut i = buffer.size();
    loop {
        // We ensured n <= 0, so the subtraction does the right addition.
        i = i.wrapping_sub(1);
        *buffer.index(i) = (b'0' as i32 - n % 10) as i8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    if negative {
        i = i.wrapping_sub(1);
        *buffer.index(i) = b'-' as i8;
    }
    string_view::with_begin(buffer.begin().add(i), buffer.end())
}

/// Additional number to string conversions for the number type.
pub unsafe fn double_to_fixed_string_view(value: f64, f: i32, buffer: Vector<i8>) -> string_view {
    let first_non_fixed: f64 = 1e21;
    rt::dcheck!(f >= 0);
    rt::dcheck!(f <= MAX_FRACTION_DIGITS);
    let mut negative = false;
    let mut abs_value = value;
    if value < 0.0 {
        abs_value = -value;
        negative = true;
    }
    // If abs_value has more than DOUBLE_TO_FIXED_MAX_DIGITS_BEFORE_POINT digits before
    // the point use the non-fixed conversion routine.
    if abs_value >= first_non_fixed {
        return double_to_string_view(value, buffer);
    }
    // Find a sufficiently precise decimal representation of n.
    let mut decimal_point: i32 = 0;
    let mut sign: i32 = 0;
    // Add space for the '\0' byte.
    rt::local!(decimal_rep, [i8; (DOUBLE_TO_FIXED_MAX_DIGITS_BEFORE_POINT + MAX_FRACTION_DIGITS + 1) as usize]);
    let mut decimal_rep_length: i32 = 0;
    double_to_ascii(
        value,
        DtoaMode::DTOA_FIXED,
        f,
        <span<i8>>::from_arr(decimal_rep),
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
    let mut rep_buffer = rt::room!(UniqueArray<i8>);
    UniqueArray::new_for_overwrite(&raw mut rep_buffer, rep_length.wrapping_add(1) as usize);
    let _rep_buffer = rt::guard(&raw mut rep_buffer);
    rt::scoped!(
        SimpleStringBuilder,
        rep_builder = SimpleStringBuilder::new(
            <UniqueArray<i8>>::begin_i8(&raw const rep_buffer),
            UniqueArray::size(&raw const rep_buffer)
        )
    );
    SimpleStringBuilder::add_padding(&raw mut rep_builder, b'0' as i8, zero_prefix_length);
    SimpleStringBuilder::add_string(&raw mut rep_builder, decimal_rep as *const i8, decimal_rep_length as usize);
    SimpleStringBuilder::add_padding(&raw mut rep_builder, b'0' as i8, zero_postfix_length);
    let rep_end = SimpleStringBuilder::finalize(&raw mut rep_builder);
    // add_substring requires a null-terminated string (for DCHECKs only).
    *rep_end = 0;
    // Create the result string by appending a minus and putting in a
    // decimal point if needed.
    rt::scoped!(SimpleStringBuilder, builder = SimpleStringBuilder::new(buffer.begin(), buffer.size()));
    if negative {
        SimpleStringBuilder::add_character(&raw mut builder, b'-' as i8);
    }
    SimpleStringBuilder::add_substring(
        &raw mut builder,
        <UniqueArray<i8>>::begin_i8(&raw const rep_buffer),
        decimal_point as usize,
    );
    if f > 0 {
        SimpleStringBuilder::add_character(&raw mut builder, b'.' as i8);
        SimpleStringBuilder::add_substring(
            &raw mut builder,
            <UniqueArray<i8>>::begin_i8(&raw const rep_buffer).offset(decimal_point as isize),
            f as usize,
        );
    }
    string_view::with_begin(buffer.begin(), SimpleStringBuilder::finalize(&raw mut builder))
}

pub unsafe fn create_exponential_representation(
    decimal_rep: *mut i8,
    rep_length: i32,
    mut exponent: i32,
    negative: bool,
    significant_digits: i32,
    buffer: Vector<i8>,
) -> string_view {
    let mut negative_exponent = false;
    if exponent < 0 {
        negative_exponent = true;
        exponent = exponent.wrapping_neg();
    }
    rt::scoped!(SimpleStringBuilder, builder = SimpleStringBuilder::new(buffer.begin(), buffer.size()));
    if negative {
        SimpleStringBuilder::add_character(&raw mut builder, b'-' as i8);
    }
    SimpleStringBuilder::add_character(&raw mut builder, *decimal_rep.add(0));
    if significant_digits != 1 {
        SimpleStringBuilder::add_character(&raw mut builder, b'.' as i8);
        rt::dcheck!(rep_length as i128 == rt::strlen(decimal_rep) as i128);
        rt::dcheck!(significant_digits >= rep_length);
        SimpleStringBuilder::add_string(&raw mut builder, decimal_rep.add(1), rep_length.wrapping_sub(1) as usize);
        SimpleStringBuilder::add_padding(&raw mut builder, b'0' as i8, significant_digits.wrapping_sub(rep_length));
    }
    SimpleStringBuilder::add_character(&raw mut builder, b'e' as i8);
    SimpleStringBuilder::add_character(&raw mut builder, if negative_exponent { b'-' as i8 } else { b'+' as i8 });
    SimpleStringBuilder::add_exponent(&raw mut builder, exponent);
    string_view::with_begin(buffer.begin(), SimpleStringBuilder::finalize(&raw mut builder))
}

pub unsafe fn double_to_exponential_string_view(mut value: f64, mut f: i32, buffer: Vector<i8>) -> string_view {
    // f might be -1 to signal that f was undefined in JavaScript.
    rt::dcheck!(f >= -1 && f <= MAX_FRACTION_DIGITS);
    let mut negative = false;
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
    // Make sure that the buffer is big enough, even if we fall back to the
    // shortest representation (which happens when f equals -1).
    rt::dcheck!(BASE10_MAXIMAL_LENGTH <= MAX_FRACTION_DIGITS + 1);
    rt::local!(decimal_rep, [i8; (MAX_FRACTION_DIGITS + 1 + 1) as usize]);
    let mut decimal_rep_length: i32 = 0;
    if f == -1 {
        double_to_ascii(
            value,
            DtoaMode::DTOA_SHORTEST,
            0,
            <span<i8>>::from_arr(decimal_rep),
            &raw mut sign,
            &raw mut decimal_rep_length,
            &raw mut decimal_point,
        );
        f = decimal_rep_length.wrapping_sub(1);
    } else {
        double_to_ascii(
            value,
            DtoaMode::DTOA_PRECISION,
            f.wrapping_add(1),
            <span<i8>>::from_arr(decimal_rep),
            &raw mut sign,
            &raw mut decimal_rep_length,
            &raw mut decimal_point,
        );
    }
    rt::dcheck!(decimal_rep_length > 0);
    rt::dcheck!(decimal_rep_length <= f.wrapping_add(1));
    let exponent = decimal_point.wrapping_sub(1);
    create_exponential_representation(
        decimal_rep as *mut i8,
        decimal_rep_length,
        exponent,
        negative,
        f.wrapping_add(1),
        buffer,
    )
}

pub unsafe fn double_to_precision_string_view(mut value: f64, p: i32, buffer: Vector<i8>) -> string_view {
    // DCHECK(p >= kMinimalDigits && p <= MAX_FRACTION_DIGITS);
    let mut negative = false;
    if value < 0.0 {
        value = -value;
        negative = true;
    }
    // Find a sufficiently precise decimal representation of n.
    let mut decimal_point: i32 = 0;
    let mut sign: i32 = 0;
    // Add one for the terminating null character.
    rt::local!(decimal_rep, [i8; (MAX_FRACTION_DIGITS + 1) as usize]);
    let mut decimal_rep_length: i32 = 0;
    double_to_ascii(
        value,
        DtoaMode::DTOA_PRECISION,
        p,
        <span<i8>>::from_arr(decimal_rep),
        &raw mut sign,
        &raw mut decimal_rep_length,
        &raw mut decimal_point,
    );
    rt::dcheck!(decimal_rep_length <= p);
    let exponent = decimal_point.wrapping_sub(1);
    let result: string_view = if exponent < -6 || exponent >= p {
        create_exponential_representation(decimal_rep as *mut i8, decimal_rep_length, exponent, negative, p, buffer)
    } else {
        // Use fixed notation.
        rt::scoped!(SimpleStringBuilder, builder = SimpleStringBuilder::new(buffer.begin(), buffer.size()));
        if negative {
            SimpleStringBuilder::add_character(&raw mut builder, b'-' as i8);
        }
        if decimal_point <= 0 {
            SimpleStringBuilder::add_string_literal(&raw mut builder, rt::literal(b"0.\0"));
            SimpleStringBuilder::add_padding(&raw mut builder, b'0' as i8, decimal_point.wrapping_neg());
            SimpleStringBuilder::add_string(&raw mut builder, decimal_rep as *const i8, decimal_rep_length as usize);
            SimpleStringBuilder::add_padding(&raw mut builder, b'0' as i8, p.wrapping_sub(decimal_rep_length));
        } else {
            let m = decimal_rep_length.min(decimal_point) as usize;
            SimpleStringBuilder::add_substring(&raw mut builder, decimal_rep as *const i8, m);
            SimpleStringBuilder::add_padding(
                &raw mut builder,
                b'0' as i8,
                decimal_point.wrapping_sub(decimal_rep_length),
            );
            if decimal_point < p {
                SimpleStringBuilder::add_character(&raw mut builder, b'.' as i8);
                let extra: i32 = if negative { 2 } else { 1 };
                if decimal_rep_length > decimal_point {
                    rt::dcheck!(
                        decimal_rep_length.wrapping_sub(decimal_point) as i128
                            == rt::strlen((decimal_rep as *mut i8).offset(decimal_point as isize)) as i128
                    );
                    let len = decimal_rep_length.wrapping_sub(decimal_point);
                    rt::dcheck!(SimpleStringBuilder::position(&raw const builder) <= MAX_INT as usize);
                    let n = len.min(
                        p.wrapping_sub((SimpleStringBuilder::position(&raw const builder) as i32).wrapping_sub(extra)),
                    ) as usize;
                    SimpleStringBuilder::add_substring(
                        &raw mut builder,
                        (decimal_rep as *mut i8).offset(decimal_point as isize),
                        n,
                    );
                }
                SimpleStringBuilder::add_padding(
                    &raw mut builder,
                    b'0' as i8,
                    extra.wrapping_add(p.wrapping_sub(SimpleStringBuilder::position(&raw const builder) as i32)),
                );
            }
        }
        string_view::with_begin(buffer.begin(), SimpleStringBuilder::finalize(&raw mut builder))
    };
    result
}

pub unsafe fn double_to_radix_string_view(mut value: f64, radix: i32, buffer: Vector<i8>) -> string_view {
    // We don't expect to see zero here (callers should handle it).
    rt::dcheck!(0.0 != value);
    // Certain invalid inputs will cause this function to corrupt memory (write
    // out-of-bounds of the given buffer), so defend against that with CHECKs.
    check!(radix >= 2 && radix <= 36, c"radix >= 2 && radix <= 36");
    check!(isfinite_f64(value), c"std::isfinite(value)");
    // Character array used for conversion.
    let mut integer_cursor = buffer.size() / 2;
    let mut fraction_cursor = integer_cursor;
    let negative = value < 0.0;
    if negative {
        value = -value;
    }
    // Split the value into an integer part and a fractional part.
    let mut integer: f64 = rt::math::floor(value);
    let mut fraction = value - integer;
    // We only compute fractional digits up to the input double's precision.
    let mut delta: f64 = 0.5 * (Double::new(value).next_double() - value);
    delta = rt::max(Double::new(0.0).next_double(), delta);
    rt::dcheck!(delta > 0.0);
    if fraction >= delta {
        // Insert decimal point.
        let v = fraction_cursor;
        fraction_cursor = v.wrapping_add(1);
        *buffer.index(v) = b'.' as i8;
        loop {
            // Shift up by one digit.
            fraction *= radix as f64;
            delta *= radix as f64;
            // Write digit.
            let mut digit: i32 = rt::f64_to_i32(fraction);
            let v_2 = fraction_cursor;
            fraction_cursor = v_2.wrapping_add(1);
            *buffer.index(v_2) = *(DOUBLE_TO_RADIX_STRING_VIEW_CHARS.p() as *const i8).offset(digit as isize);
            // Calculate remainder.
            fraction -= digit as f64;
            // Round to even.
            if fraction > 0.5 || (fraction == 0.5 && (digit & 1) != 0) {
                if fraction + delta > 1.0 {
                    // We need to back trace already written digits in case of carry-over.
                    loop {
                        fraction_cursor = fraction_cursor.wrapping_sub(1);
                        if fraction_cursor == buffer.size() / 2 {
                            let _cmp = cmp_eq_impl_i8(b'.' as i8, *buffer.index(fraction_cursor));
                            rt::check!(_cmp, v8_fatal, c"'.' == buffer[fraction_cursor]");
                            // Carry over to the integer part.
                            integer += 1.0;
                            break;
                        }
                        let c = *buffer.index(fraction_cursor);
                        // Reconstruct digit.
                        digit = if c > b'9' as i8 { c as i32 - b'a' as i32 + 10 } else { c as i32 - b'0' as i32 };
                        if digit.wrapping_add(1) < radix {
                            let v_3 = fraction_cursor;
                            fraction_cursor = v_3.wrapping_add(1);
                            *buffer.index(v_3) = *(DOUBLE_TO_RADIX_STRING_VIEW_CHARS.p() as *const i8)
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
    while Double::new(integer / radix as f64).exponent() > 0 {
        integer /= radix as f64;
        integer_cursor = integer_cursor.wrapping_sub(1);
        *buffer.index(integer_cursor) = b'0' as i8;
    }
    loop {
        let remainder = modulo(integer, radix as f64);
        integer_cursor = integer_cursor.wrapping_sub(1);
        *buffer.index(integer_cursor) =
            *(DOUBLE_TO_RADIX_STRING_VIEW_CHARS.p() as *const i8).offset(rt::f64_to_i32(remainder) as isize);
        integer = (integer - remainder) / radix as f64;
        if !(integer > 0.0) {
            break;
        }
    }
    // Add sign and terminate string.
    if negative {
        integer_cursor = integer_cursor.wrapping_sub(1);
        *buffer.index(integer_cursor) = b'-' as i8;
    }
    rt::dcheck!(integer_cursor <= (1u32 << 31) as usize); // Didn't underflow.
    rt::dcheck!(fraction_cursor > integer_cursor);
    string_view::with_value(buffer.begin().add(integer_cursor), fraction_cursor.wrapping_sub(integer_cursor))
}

/// Character array used for conversion.
pub static DOUBLE_TO_RADIX_STRING_VIEW_CHARS: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"0123456789abcdefghijklmnopqrstuvwxyz"));

/// ES6 18.2.4 parseFloat(string)
pub unsafe fn string_to_double_isolate(
    isolate: *mut Isolate,
    string: DirectHandle<String>,
    flag: ConversionFlag,
    empty_string_val: f64,
) -> f64 {
    let flattened = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    flat_string_to_double(flattened.deref(), flag, empty_string_val)
}

pub unsafe fn flat_string_to_double(string: Tagged<String>, flag: ConversionFlag, empty_string_val: f64) -> f64 {
    let no_gc = DisallowGarbageCollection::new();
    // DCHECK(string->is_flat());
    let mut flat = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat, string.arrow(), &raw const no_gc);
    // DCHECK(flat.is_flat());
    if FlatContent::is_one_byte(&raw const flat) {
        string_to_double_u8(FlatContent::to_one_byte_vector(&raw const flat), flag, empty_string_val)
    } else {
        string_to_double_u16(FlatContent::to_uc16_vector(&raw const flat), flag, empty_string_val)
    }
}

pub unsafe fn try_string_to_double(
    isolate: *mut LocalIsolate,
    object: DirectHandle<String>,
    max_length_for_conversion: u32,
) -> optional<f64> {
    let length = String::length(object.arrow().arrow().arrow());
    if length > max_length_for_conversion {
        return optional::<f64>::from_nullopt_t_f64(NULLOPT);
    }
    rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, buffer = make_unique_with_n::<u16>(max_length_for_conversion as usize));
    rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(isolate));
    String::write_to_flat_with_access_guard(object.deref(), buffer.get(), 0, length, access_guard);
    let v = ConstVector::with_data(buffer.get(), length as usize);
    optional::from_value(string_to_double_u16(v, ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0))
}

pub unsafe fn try_string_to_int(isolate: *mut LocalIsolate, object: DirectHandle<String>, radix: i32) -> optional<f64> {
    let max_length_for_conversion: u32 = 20;
    let length = String::length(object.arrow().arrow().arrow());
    if length > max_length_for_conversion {
        return optional::<f64>::from_nullopt_t_f64(NULLOPT);
    }
    if String::is_one_byte_representation_underneath(object.deref()) {
        rt::local!(buffer, [u8; 20]);
        rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(isolate));
        String::write_to_flat_with_access_guard(object.deref(), buffer as *mut u8, 0, length, access_guard);
        let mut helper = NumberParseIntHelper::new_str(buffer as *const u8, radix, length as usize);
        optional::from_value(NumberParseIntHelper::get_result(&raw mut helper))
    } else {
        rt::local!(buffer, [u16; 20]);
        rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(isolate));
        String::write_to_flat_with_access_guard(object.deref(), buffer as *mut u16, 0, length, access_guard);
        let mut helper = NumberParseIntHelper::new_u16(buffer as *const u16, radix, length as usize);
        optional::from_value(NumberParseIntHelper::get_result(&raw mut helper))
    }
}

pub unsafe fn is_special_index(string: Tagged<String>) -> bool {
    rt::dcheck!(!SharedStringAccessGuardIfNeeded::is_needed_string_bool(string, true));
    let mut access_guard = rt::room!(SharedStringAccessGuardIfNeeded);
    SharedStringAccessGuardIfNeeded::not_needed(&raw mut access_guard);
    let _access_guard = rt::guard(&raw mut access_guard);
    is_special_index_with_access_guard(string, &raw mut access_guard)
}

pub unsafe fn is_special_index_with_access_guard(
    string: Tagged<String>,
    access_guard: *mut SharedStringAccessGuardIfNeeded,
) -> bool {
    // Max length of canonical double: -X.XXXXXXXXXXXXXXXXX-eXXX
    let buffer_size: u32 = 24;
    let length = String::length(string.arrow());
    if length == 0 || length > buffer_size {
        return false;
    }
    rt::local!(buffer, [u16; 24]);
    String::write_to_flat_with_access_guard(string, buffer as *mut u16, 0, length, access_guard);
    // If the first char is not a digit or a '-' or we can't match 'NaN' or
    // '(-)Infinity', bailout immediately.
    let mut offset: u32 = 0;
    if !is_decimal_digit((*buffer)[0] as u32) {
        if (*buffer)[0] == b'-' as u16 {
            if length == 1 {
                // Just '-' is bad.
                return false;
            }
            if !is_decimal_digit((*buffer)[1] as u32) {
                if (*buffer)[1] == b'I' as u16 && length == 9 {
                    // Allow matching of '-Infinity' below.
                } else {
                    return false;
                }
            }
            offset = offset.wrapping_add(1);
        } else if (*buffer)[0] == b'I' as u16 && length == 8 {
            // Allow matching of 'Infinity' below.
        } else if (*buffer)[0] == b'N' as u16 && length == 3 {
            // Match NaN.
            return (*buffer)[1] == b'a' as u16 && (*buffer)[2] == b'N' as u16;
        } else {
            return false;
        }
    }
    // Expected fast path: key is an integer.
    if length.wrapping_sub(offset) <= REPRESENTABLE_INTEGER_LENGTH {
        let initial_offset = offset;
        let mut matches = true;
        while offset < length {
            matches &= is_decimal_digit(*(buffer as *mut u16).offset(offset as isize) as u32);
            offset += 1;
        }
        if matches {
            // Match 0 and -0.
            if *(buffer as *mut u16).offset(initial_offset as isize) == b'0' as u16 {
                return initial_offset == length - 1;
            }
            return true;
        }
    }
    // Slow path: test DoubleToString(string_to_double(string)) == string.
    let vector = ConstVector::with_data(buffer as *const u16, length as usize);
    let d = string_to_double_u16(vector, ConversionFlag::NO_CONVERSION_FLAG, 0.0);
    if isnan_f64(d) {
        return false;
    }
    // Compute reverse string.
    rt::local!(reverse_buffer, [i8; 25]); // Result will be /0 terminated.
    let reverse_vector = Vector::with_data(reverse_buffer as *mut i8, rt::len(reverse_buffer));
    let reverse_string = double_to_string_view(d, reverse_vector);
    if reverse_string.length() != length as usize {
        return false;
    }
    for i in 0..length {
        if *reverse_string.index(i as usize) as u16 != *(buffer as *mut u16).offset(i as isize) {
            return false;
        }
    }
    true
}

/// Expected fast path: key is an integer.
/// (-)XXXXXXXXXXXXXXX
pub const REPRESENTABLE_INTEGER_LENGTH: u32 = 15;

pub unsafe fn double_to_float32_no_inline(x: f64) -> f32 { double_to_float32(x) }

pub unsafe fn double_to_int32_no_inline(x: f64) -> i32 { double_to_int32(x) }
