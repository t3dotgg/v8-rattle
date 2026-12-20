// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/utils-inl.h, src/utils/utils.cc, src/utils/utils.h

use crate::builtin::__va_list_tag;
use crate::imports::{feof, ferror, fflush, fseek, ftell, fwrite, rewind, stdin, stdout};
use crate::include::v8_platform::PlatformVtable;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorI8Allocator;
use crate::lib::x86_64_linux_gnu::bits::stdio2::{fgets, fread};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::ast::ast_value_factory::{GetNext, HasMore};
use crate::src::base::hashing::{HashValue, hash, hash32, hash64};
use crate::src::base::macros::round_up_usize;
use crate::src::base::memory::read_unaligned_value_str;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::TimeConstants;
use crate::src::base::platform::wrappers::fclose;
use crate::src::common::globals::{CHAR_SIZE, IeeeDoubleLittleEndianArchType, MAX_SAFE_INTEGER_UINT64, SMI_HASH_MASK};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::copies::base::bits::count_leading_zeros_usize;
use crate::src::copies::lib::algorithm::mismatch;
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::src::init::v8::V8;
use crate::src::objects::string::StringCharacterStream;
use crate::src::strings::char_predicates::is_decimal_digit;
use crate::src::utils::allocation::{delete_array, new_array};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::utils::utils::{
    add_long_i16, add_long_i32, add_long_u16, add_long_u32, multiply_long_i16, multiply_long_i32, multiply_long_u16,
    multiply_long_u32,
};

// ----------------------------------------------------------------------------
// General helper functions

pub unsafe fn arithmetic_shift_right(x: i32, shift: i32) -> i32 {
    if x < 0 {
        // Right shift of signed values is implementation defined. Simulate a
        // true arithmetic right shift by adding leading sign bits.
        let mask: u32 = !(!0u32).wrapping_shr(shift as u32);
        ((x as u32).wrapping_shr(shift as u32) | mask) as i32
    } else {
        x.wrapping_shr(shift as u32)
    }
}

/// Returns the maximum of the two parameters according to JavaScript semantics.
pub unsafe fn js_max_f64(x: f64, y: f64) -> f64 {
    if isnan_f64(x) {
        return x;
    }
    if isnan_f64(y) {
        return y;
    }
    if signbit_f64(x) < signbit_f64(y) {
        return x;
    }
    if x > y { x } else { y }
}

pub unsafe fn js_max_f32(x: f32, y: f32) -> f32 {
    if isnan(x) {
        return x;
    }
    if isnan(y) {
        return y;
    }
    if signbit(x) < signbit(y) {
        return x;
    }
    if x > y { x } else { y }
}

/// Returns the maximum of the two parameters according to JavaScript semantics.
pub unsafe fn js_min_f64(x: f64, y: f64) -> f64 {
    if isnan_f64(x) {
        return x;
    }
    if isnan_f64(y) {
        return y;
    }
    if signbit_f64(x) < signbit_f64(y) {
        return y;
    }
    if x > y { y } else { x }
}

pub unsafe fn js_min_f32(x: f32, y: f32) -> f32 {
    if isnan(x) {
        return x;
    }
    if isnan(y) {
        return y;
    }
    if signbit(x) < signbit(y) {
        return y;
    }
    if x > y { y } else { x }
}

/// Returns the absolute value of its argument.
pub unsafe fn abs_i32(a: i32) -> u32 {
    // This is a branch-free implementation of the absolute value function and is
    // described in Warren's "Hacker's Delight", chapter 2. It avoids undefined
    // behavior with the arithmetic negation operation on signed values as well.
    let x = a as u32;
    let y = a.wrapping_shr((size_of::<i32>() * 8 - 1) as u32) as u32;
    (x ^ y).wrapping_sub(y)
}

pub unsafe fn abs_isize(a: isize) -> usize {
    // This is a branch-free implementation of the absolute value function and is
    // described in Warren's "Hacker's Delight", chapter 2. It avoids undefined
    // behavior with the arithmetic negation operation on signed values as well.
    let x = a as usize;
    let y = a.wrapping_shr((size_of::<isize>() * 8 - 1) as u32) as usize;
    (x ^ y).wrapping_sub(y)
}

#[inline]
pub unsafe fn modulo(x: f64, y: f64) -> f64 { rt::math::fmod(x, y) }

pub unsafe fn saturate_add(a: u16, b: u16) -> u16 {
    if a as i32 > u16::MAX as i32 - b as i32 {
        return u16::MAX;
    }
    a.wrapping_add(b)
}

pub trait MultiplyLong<Wide>: Sized {
    unsafe fn multiply_long(a: Self, b: Self) -> Wide;
}

#[cfg(feature = "unittests")]
impl MultiplyLong<i32> for i16 {
    #[inline(always)]
    unsafe fn multiply_long(a: Self, b: Self) -> i32 { multiply_long_i32(a, b) }
}

#[cfg(feature = "unittests")]
impl MultiplyLong<i16> for i8 {
    #[inline(always)]
    unsafe fn multiply_long(a: Self, b: Self) -> i16 { multiply_long_i16(a, b) }
}

#[cfg(feature = "unittests")]
impl MultiplyLong<u32> for u16 {
    #[inline(always)]
    unsafe fn multiply_long(a: Self, b: Self) -> u32 { multiply_long_u32(a, b) }
}

#[cfg(feature = "unittests")]
impl MultiplyLong<u16> for u8 {
    #[inline(always)]
    unsafe fn multiply_long(a: Self, b: Self) -> u16 { multiply_long_u16(a, b) }
}

pub trait AddLong<Wide>: Sized {
    unsafe fn add_long(a: Self, b: Self) -> Wide;
}

#[cfg(feature = "unittests")]
impl AddLong<i32> for i16 {
    #[inline(always)]
    unsafe fn add_long(a: Self, b: Self) -> i32 { add_long_i32(a, b) }
}

#[cfg(feature = "unittests")]
impl AddLong<i16> for i8 {
    #[inline(always)]
    unsafe fn add_long(a: Self, b: Self) -> i16 { add_long_i16(a, b) }
}

#[cfg(feature = "unittests")]
impl AddLong<u32> for u16 {
    #[inline(always)]
    unsafe fn add_long(a: Self, b: Self) -> u32 { add_long_u32(a, b) }
}

#[cfg(feature = "unittests")]
impl AddLong<u16> for u8 {
    #[inline(always)]
    unsafe fn add_long(a: Self, b: Self) -> u16 { add_long_u16(a, b) }
}

// ----------------------------------------------------------------------------
// Hash function.

/// Smi-payload-sized integer hashes. Mask the canonical hash from
/// base::hash32 / base::hash64 with SMI_HASH_MASK so the result is a
/// non-negative Smi payload, safe to pass to Smi::from_int. Use only when the
/// result will actually be stored as a Smi field; for bucket-modulo or
/// comparison use base::hash32 / base::hash64 directly to preserve entropy.
#[inline]
pub unsafe fn smi_hash32(key: u32) -> u32 { hash32(key) & SMI_HASH_MASK }

#[inline]
pub unsafe fn smi_hash64(key: usize) -> u32 { hash64(key) as u32 & SMI_HASH_MASK }

/// TODO(jgruber): Rename to reveal Smi-masking (e.g. SmiHashWithSeed).
#[inline]
pub unsafe fn compute_seeded_hash(key: u32, seed: usize) -> u32 { smi_hash64(key as usize ^ seed) }

/// TODO(jgruber): Rename to reveal Smi-masking (e.g. SmiHashPointer).
#[inline]
pub unsafe fn compute_pointer_hash(ptr: *mut rt::c_void) -> u32 { smi_hash32(ptr as usize as u32) }

/// TODO(jgruber): Rename to reveal Smi-masking (e.g. SmiHashAddress).
#[inline]
pub unsafe fn compute_address_hash(address: usize) -> u32 { smi_hash32((address & 0xFFFFFFFF) as u32) }

/// A pointer that can only be set once and doesn't allow NULL values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOncePointer<T, U = *const T> {
    pub pointer: U,
    pub _of: std::marker::PhantomData<T>,
}

impl SetOncePointer<Operator> {
    #[inline]
    pub unsafe fn new() -> Self { Self { pointer: std::ptr::null::<Operator>(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn is_set(self) -> bool { !self.pointer.is_null() }
}

impl SetOncePointer<Node, *mut Node> {
    #[inline]
    pub unsafe fn new() -> Self { Self { pointer: std::ptr::null_mut::<Node>(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn is_set(self) -> bool { !self.pointer.is_null() }
}

impl<T: Copy, U: Copy> SetOncePointer<T, U> {
    #[inline]
    pub unsafe fn get(self) -> U { self.pointer }

    #[inline]
    pub unsafe fn set(this: *mut Self, value: U) { (*this).pointer = value; }
}

#[inline(always)]
pub unsafe fn simd_mem_equal_with_order(lhs: *const u8, rhs: *const u8, count: usize, order: usize) -> bool {
    if order == 5 {
        // count: [17, 32]
        // Utilize more simd registers for better pipelining.
        let lhs128_start: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(lhs as *const rt::x86::__m128i);
        let lhs128_end: rt::x86::__m128i =
            rt::x86::_mm_lddqu_si128(lhs.add(count).offset((size_of::<rt::x86::__m128i>() as isize).wrapping_neg())
                as *const rt::x86::__m128i);
        let rhs128_start: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(rhs as *const rt::x86::__m128i);
        let rhs128_end: rt::x86::__m128i =
            rt::x86::_mm_lddqu_si128(rhs.add(count).offset((size_of::<rt::x86::__m128i>() as isize).wrapping_neg())
                as *const rt::x86::__m128i);
        let res_start: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi8(lhs128_start, rhs128_start);
        let res_end: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi8(lhs128_end, rhs128_end);
        let res = ((rt::x86::_mm_movemask_epi8(res_start) << 16) | rt::x86::_mm_movemask_epi8(res_end)) as u32;
        return res == SIMD_MATCHED32_MASK;
    }
    // count: [33, ...]
    let lhs128_unrolled: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(lhs as *const rt::x86::__m128i);
    let rhs128_unrolled: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(rhs as *const rt::x86::__m128i);
    let res_unrolled: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi8(lhs128_unrolled, rhs128_unrolled);
    let res_unrolled_mask = rt::x86::_mm_movemask_epi8(res_unrolled) as u16;
    if res_unrolled_mask != SIMD_MATCHED16_MASK {
        return false;
    }
    let mut i = count % size_of::<rt::x86::__m128i>();
    while i < count {
        {
            let lhs128: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(lhs.add(i) as *const rt::x86::__m128i);
            let rhs128: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(rhs.add(i) as *const rt::x86::__m128i);
            let res: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi8(lhs128, rhs128);
            let res_mask = rt::x86::_mm_movemask_epi8(res) as u16;
            if res_mask != SIMD_MATCHED16_MASK {
                return false;
            }
        }
        i = i.wrapping_add(size_of::<rt::x86::__m128i>());
    }
    true
}

pub const SIMD_MATCHED16_MASK: u16 = 65535;

pub const SIMD_MATCHED32_MASK: u32 = u32::MAX;

#[inline(always)]
pub unsafe fn overlapping_compare_u32(lhs: *const u8, rhs: *const u8, count: usize) -> bool {
    *(lhs as *const u32) == *(rhs as *const u32)
        && *(lhs.add(count).offset((size_of::<u32>() as isize).wrapping_neg()) as *const u32)
            == *(rhs.add(count).offset((size_of::<u32>() as isize).wrapping_neg()) as *const u32)
}

#[inline(always)]
pub unsafe fn overlapping_compare_usize(lhs: *const u8, rhs: *const u8, count: usize) -> bool {
    *(lhs as *const usize) == *(rhs as *const usize)
        && *(lhs.add(count).offset((size_of::<usize>() as isize).wrapping_neg()) as *const usize)
            == *(rhs.add(count).offset((size_of::<usize>() as isize).wrapping_neg()) as *const usize)
}

#[inline(always)]
pub unsafe fn overlapping_compare_u16(lhs: *const u8, rhs: *const u8, count: usize) -> bool {
    *(lhs as *const u16) == *(rhs as *const u16)
        && *(lhs.add(count).offset((size_of::<u16>() as isize).wrapping_neg()) as *const u16)
            == *(rhs.add(count).offset((size_of::<u16>() as isize).wrapping_neg()) as *const u16)
}

#[inline(always)]
pub unsafe fn simd_mem_equal(lhs: *const u8, rhs: *const u8, count: usize) -> bool {
    if count == 0 {
        return true;
    }
    if count == 1 {
        return *lhs == *rhs;
    }
    let order: usize = (size_of::<usize>() * 8).wrapping_sub(count_leading_zeros_usize(count - 1) as usize);
    match order {
        // count: [2, 2]
        1 => *(lhs as *const u16) == *(rhs as *const u16),
        // count: [3, 4]
        2 => overlapping_compare_u16(lhs, rhs, count),
        // count: [5, 8]
        3 => overlapping_compare_u32(lhs, rhs, count),
        // count: [9, 16]
        4 => overlapping_compare_usize(lhs, rhs, count),
        _ => simd_mem_equal_with_order(lhs, rhs, count, order),
    }
}

#[inline(always)]
pub unsafe fn widen_two_bytes_to_u32(p: *const u8) -> u32 {
    let x = read_unaligned_value_str::<u16>(p) as u32;
    (x | (x << 8)) & 0x00FF00FF
}

#[inline(always)]
pub unsafe fn widen_four_bytes_to_u64(p: *const u8) -> usize {
    let mut x = read_unaligned_value_str::<u32>(p) as usize;
    x = (x | (x << 16)) & 0x0000FFFF0000FFFF;
    (x | (x << 8)) & 0x00FF00FF00FF00FF
}

#[inline(always)]
pub unsafe fn compare_one_and_two_byte_chars_fallback(
    one_byte: *const u8,
    two_byte: *const u16,
    length: usize,
) -> bool {
    if length >= SWAR_CHUNK_SIZE {
        return widen_four_bytes_to_u64(one_byte) == read_unaligned_value_str::<usize>(two_byte as *const u8)
            && widen_four_bytes_to_u64(one_byte.add(length).offset((SWAR_CHUNK_SIZE as isize).wrapping_neg()))
                == read_unaligned_value_str::<usize>(
                    two_byte.add(length).offset((SWAR_CHUNK_SIZE as isize).wrapping_neg()) as *const u8,
                );
    }
    if length >= 2 {
        return widen_two_bytes_to_u32(one_byte) == read_unaligned_value_str::<u32>(two_byte as *const u8)
            && widen_two_bytes_to_u32(one_byte.add(length).sub(2))
                == read_unaligned_value_str::<u32>(two_byte.add(length).sub(2) as *const u8);
    }
    length == 0 || *one_byte as i32 == *two_byte as i32
}

pub const SWAR_CHUNK_SIZE: usize = 4;

// We intentionally use misaligned reads for the SIMD intrinsics below, disable
// alignment sanitization explicitly.

#[inline(always)]
pub unsafe fn compare_one_and_two_byte_chunk(ob: *const u8, tb: *const u16) -> bool {
    let ob8: rt::x86::__m128i = rt::x86::_mm_loadu_si64(ob as *const rt::c_void);
    let ob16: rt::x86::__m128i = rt::x86::_mm_unpacklo_epi8(ob8, rt::x86::_mm_setzero_si128());
    let tb16: rt::x86::__m128i = rt::x86::_mm_lddqu_si128(tb as *const rt::x86::__m128i);
    let eq: rt::x86::__m128i = rt::x86::_mm_cmpeq_epi16(ob16, tb16);
    rt::x86::_mm_movemask_epi8(eq) == 0xFFFF
}

#[inline(always)]
pub unsafe fn compare_one_and_two_byte_chars(one_byte: *const u8, two_byte: *const u16, length: usize) -> bool {
    if length < CHUNK_SIZE {
        return compare_one_and_two_byte_chars_fallback(one_byte, two_byte, length);
    }
    let mut i: usize = 0;
    while i.wrapping_add(CHUNK_SIZE) <= length {
        if !compare_one_and_two_byte_chunk(one_byte.add(i), two_byte.add(i)) {
            return false;
        }
        i = i.wrapping_add(CHUNK_SIZE);
    }
    if i < length {
        return compare_one_and_two_byte_chunk(
            one_byte.add(length).offset((CHUNK_SIZE as isize).wrapping_neg()),
            two_byte.add(length).offset((CHUNK_SIZE as isize).wrapping_neg()),
        );
    }
    true
}

pub const CHUNK_SIZE: usize = 8;

pub trait CompareCharsEqualUnsigned<rchar>: Sized {
    unsafe fn compare_chars_equal_unsigned(lhs: Self, rhs: *const rchar, chars: usize) -> bool;
}

/// Compare 8bit/16bit chars to 8bit/16bit chars.
#[inline]
pub unsafe fn compare_chars_equal_unsigned_u8_u8(lhs: *const u8, rhs: *const u8, chars: usize) -> bool {
    simd_mem_equal(lhs, rhs, chars)
}

#[inline]
pub unsafe fn compare_chars_equal_unsigned_u8_u16(lhs: *const u8, rhs: *const u16, chars: usize) -> bool {
    compare_one_and_two_byte_chars(lhs, rhs, chars)
}

#[inline]
pub unsafe fn compare_chars_equal_unsigned_u16_u8(lhs: *const u16, rhs: *const u8, chars: usize) -> bool {
    compare_one_and_two_byte_chars(rhs, lhs, chars)
}

#[inline]
pub unsafe fn compare_chars_equal_unsigned_u16_u16(lhs: *const u16, rhs: *const u16, chars: usize) -> bool {
    // memcmp compares byte-by-byte, but for equality it doesn't matter whether
    // two-byte char comparison is little- or big-endian.
    rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars.wrapping_mul(size_of::<u16>())) == 0
}

impl CompareCharsEqualUnsigned<u8> for *const u8 {
    #[inline(always)]
    unsafe fn compare_chars_equal_unsigned(lhs: Self, rhs: Self, chars: usize) -> bool {
        compare_chars_equal_unsigned_u8_u8(lhs, rhs, chars)
    }
}

impl CompareCharsEqualUnsigned<u16> for *const u8 {
    #[inline(always)]
    unsafe fn compare_chars_equal_unsigned(lhs: Self, rhs: *const u16, chars: usize) -> bool {
        compare_chars_equal_unsigned_u8_u16(lhs, rhs, chars)
    }
}

impl CompareCharsEqualUnsigned<u8> for *const u16 {
    #[inline(always)]
    unsafe fn compare_chars_equal_unsigned(lhs: Self, rhs: *const u8, chars: usize) -> bool {
        compare_chars_equal_unsigned_u16_u8(lhs, rhs, chars)
    }
}

impl CompareCharsEqualUnsigned<u16> for *const u16 {
    #[inline(always)]
    unsafe fn compare_chars_equal_unsigned(lhs: Self, rhs: Self, chars: usize) -> bool {
        compare_chars_equal_unsigned_u16_u16(lhs, rhs, chars)
    }
}

#[inline]
pub unsafe fn compare_chars_equal_i8_2<rchar: Copy>(lhs: *const i8, rhs: *const rchar, chars: usize) -> bool
where
    *const u8: CompareCharsEqualUnsigned<rchar>,
{
    <*const u8 as CompareCharsEqualUnsigned<rchar>>::compare_chars_equal_unsigned(lhs as *const u8, rhs, chars)
}

#[inline]
pub unsafe fn compare_chars_equal_i8<lchar: Copy>(lhs: *const lchar, rhs: *const i8, chars: usize) -> bool
where
    *const lchar: CompareCharsEqualUnsigned<u8>,
{
    <*const lchar as CompareCharsEqualUnsigned<u8>>::compare_chars_equal_unsigned(lhs, rhs as *const u8, chars)
}

pub trait CompareCharsEqual<rchar>: Sized {
    unsafe fn compare_chars_equal(lhs: Self, rhs: *const rchar, chars: usize) -> bool;
}

#[inline]
pub unsafe fn compare_chars_equal<lchar: Copy, rchar: Copy>(lhs: *const lchar, rhs: *const rchar, chars: usize) -> bool
where
    *const lchar: CompareCharsEqualUnsigned<rchar>,
{
    <*const lchar as CompareCharsEqualUnsigned<rchar>>::compare_chars_equal_unsigned(lhs, rhs, chars)
}

impl<lchar: Copy> CompareCharsEqual<i8> for *const lchar
where
    Self: CompareCharsEqualUnsigned<u8>,
{
    #[inline(always)]
    unsafe fn compare_chars_equal(lhs: Self, rhs: *const i8, chars: usize) -> bool {
        compare_chars_equal_i8::<lchar>(lhs, rhs, chars)
    }
}

impl<T: Copy> CompareCharsEqual<u8> for *const T
where
    Self: CompareCharsEqualUnsigned<u8>,
{
    #[inline(always)]
    unsafe fn compare_chars_equal(lhs: Self, rhs: *const u8, chars: usize) -> bool {
        compare_chars_equal::<T, u8>(lhs, rhs, chars)
    }
}

impl<T: Copy> CompareCharsEqual<u16> for *const T
where
    Self: CompareCharsEqualUnsigned<u16>,
{
    #[inline(always)]
    unsafe fn compare_chars_equal(lhs: Self, rhs: *const u16, chars: usize) -> bool {
        compare_chars_equal::<T, u16>(lhs, rhs, chars)
    }
}

pub trait CompareCharsUnsigned<rchar>: Sized {
    unsafe fn compare_chars_unsigned(lhs: Self, rhs: *const rchar, chars: usize) -> i32;
}

/// Compare 8bit/16bit chars to 8bit/16bit chars.
#[inline]
pub unsafe fn compare_chars_unsigned_u8_u8(mut lhs: *const u8, mut rhs: *const u8, chars: usize) -> i32 {
    if size_of::<u8>() == size_of::<i8>() && size_of::<u8>() == size_of::<i8>() {
        // memcmp compares byte-by-byte, yielding wrong results for two-byte
        // strings on little-endian systems.
        return rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars);
    }
    let limit = lhs.add(chars);
    while lhs < limit {
        let r = *lhs as i32 - *rhs as i32;
        if r != 0 {
            return r;
        }
        lhs = lhs.add(1);
        rhs = rhs.add(1);
    }
    0
}

#[inline]
pub unsafe fn compare_chars_unsigned_u8_u16(mut lhs: *const u8, mut rhs: *const u16, chars: usize) -> i32 {
    if size_of::<u8>() == size_of::<i8>() && size_of::<u16>() == size_of::<i8>() {
        // memcmp compares byte-by-byte, yielding wrong results for two-byte
        // strings on little-endian systems.
        return rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars);
    }
    let limit = lhs.add(chars);
    while lhs < limit {
        let r = *lhs as i32 - *rhs as i32;
        if r != 0 {
            return r;
        }
        lhs = lhs.add(1);
        rhs = rhs.add(1);
    }
    0
}

#[inline]
pub unsafe fn compare_chars_unsigned_u16_u8(mut lhs: *const u16, mut rhs: *const u8, chars: usize) -> i32 {
    if size_of::<u16>() == size_of::<i8>() && size_of::<u8>() == size_of::<i8>() {
        // memcmp compares byte-by-byte, yielding wrong results for two-byte
        // strings on little-endian systems.
        return rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars);
    }
    let limit = lhs.add(chars);
    while lhs < limit {
        let r = *lhs as i32 - *rhs as i32;
        if r != 0 {
            return r;
        }
        lhs = lhs.add(1);
        rhs = rhs.add(1);
    }
    0
}

#[inline]
pub unsafe fn compare_chars_unsigned_u16_u16(mut lhs: *const u16, mut rhs: *const u16, chars: usize) -> i32 {
    if size_of::<u16>() == size_of::<i8>() && size_of::<u16>() == size_of::<i8>() {
        // memcmp compares byte-by-byte, yielding wrong results for two-byte
        // strings on little-endian systems.
        return rt::memcmp(lhs as *const rt::c_void, rhs as *const rt::c_void, chars);
    }
    let limit = lhs.add(chars);
    while lhs < limit {
        let r = *lhs as i32 - *rhs as i32;
        if r != 0 {
            return r;
        }
        lhs = lhs.add(1);
        rhs = rhs.add(1);
    }
    0
}

impl CompareCharsUnsigned<u8> for *const u8 {
    #[inline(always)]
    unsafe fn compare_chars_unsigned(lhs: Self, rhs: Self, chars: usize) -> i32 {
        compare_chars_unsigned_u8_u8(lhs, rhs, chars)
    }
}

impl CompareCharsUnsigned<u16> for *const u8 {
    #[inline(always)]
    unsafe fn compare_chars_unsigned(lhs: Self, rhs: *const u16, chars: usize) -> i32 {
        compare_chars_unsigned_u8_u16(lhs, rhs, chars)
    }
}

impl CompareCharsUnsigned<u8> for *const u16 {
    #[inline(always)]
    unsafe fn compare_chars_unsigned(lhs: Self, rhs: *const u8, chars: usize) -> i32 {
        compare_chars_unsigned_u16_u8(lhs, rhs, chars)
    }
}

impl CompareCharsUnsigned<u16> for *const u16 {
    #[inline(always)]
    unsafe fn compare_chars_unsigned(lhs: Self, rhs: Self, chars: usize) -> i32 {
        compare_chars_unsigned_u16_u16(lhs, rhs, chars)
    }
}

#[inline]
pub unsafe fn compare_chars<lchar: Copy, rchar: Copy>(lhs: *const lchar, rhs: *const rchar, chars: usize) -> i32
where
    *const lchar: CompareCharsUnsigned<rchar>,
{
    <*const lchar as CompareCharsUnsigned<rchar>>::compare_chars_unsigned(lhs, rhs, chars)
}

/// Check number width.
#[inline]
pub unsafe fn is_intn(x: isize, n: u32) -> bool {
    let limit: isize = 1isize.wrapping_shl(n.wrapping_sub(1));
    limit.wrapping_neg() <= x && x < limit
}

#[inline]
pub unsafe fn is_uintn(x: isize, n: u32) -> bool { x.wrapping_shr(n) == 0 }

#[inline]
pub unsafe fn truncate_to_intn(x: u8, n: u32) -> u8 { x & (1i32.wrapping_shl(n) as u8).wrapping_sub(1) }

#[inline]
pub unsafe fn is_int32(x: isize) -> bool { is_intn(x, 32) }

#[inline]
pub unsafe fn is_int8(x: isize) -> bool { is_intn(x, 8) }

#[inline]
pub unsafe fn is_uint16(x: i32) -> bool { is_uintn(x as isize, 16) }

#[inline]
pub unsafe fn is_uint31(x: usize) -> bool { is_uintn(x as isize, 31) }

#[inline]
pub unsafe fn is_uint32_i32(x: i32) -> bool { is_uintn(x as isize, 32) }

#[inline]
pub unsafe fn is_uint32_isize(x: isize) -> bool { is_uintn(x, 32) }

#[inline]
pub unsafe fn is_uint8(x: i32) -> bool { is_uintn(x as isize, 8) }

#[inline]
pub unsafe fn truncate_to_int3(x: u8) -> u8 { truncate_to_intn(x, 3) }

// clang-format on

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSlot {
    pub id: i32,
}

impl FeedbackSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { id: Self::INVALID_SLOT } }

    #[inline]
    pub unsafe fn with_id(id: i32) -> Self { Self { id } }

    #[inline]
    pub unsafe fn to_int(self) -> i32 { self.id }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { self.id == Self::INVALID_SLOT }

    #[inline]
    pub unsafe fn eq(self, that: Self) -> bool { self.id == that.id }
}

#[inline]
pub unsafe fn hash_value(slot: FeedbackSlot) -> usize { slot.to_int() as usize }

impl FeedbackSlot {
    #[inline]
    pub unsafe fn with_offset(self, offset: i32) -> Self { Self::with_id(self.id.wrapping_add(offset)) }

    pub const INVALID_SLOT: i32 = -1;
}

impl HashValue for FeedbackSlot {
    #[inline(always)]
    unsafe fn hash_value(slot: Self) -> usize { hash_value(slot) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOffset {
    pub id: i32,
}

impl BytecodeOffset {
    #[inline]
    pub unsafe fn new(id: i32) -> Self { Self { id } }

    #[inline]
    pub unsafe fn to_int(self) -> i32 { self.id }

    #[inline]
    pub unsafe fn none() -> Self { Self::new(Self::NONE_ID) }

    #[inline]
    pub unsafe fn is_none(self) -> bool { self.id == Self::NONE_ID }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.id == other.id }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.id != other.id }
}

#[inline(always)]
pub unsafe fn hash_value_bytecode_offset(id: BytecodeOffset) -> usize {
    let h = rt::room!(hash<i32>);
    h.call_i32(id.id)
}

impl BytecodeOffset {
    pub const NONE_ID: i32 = -1;

    /// Using 0 could disguise errors.
    /// Builtin continuations bailout ids start here. If you need to add a
    /// non-builtin BytecodeOffset, add it before this id so that this Id has the
    /// highest number.
    pub const FIRST_BUILTIN_CONTINUATION_ID: i32 = 1;
}

impl HashValue for BytecodeOffset {
    #[inline(always)]
    unsafe fn hash_value(id: Self) -> usize { hash_value_bytecode_offset(id) }
}

/// Zap the specified area with a specific byte pattern. This currently defaults
/// to int3 on x64 and ia32. On other architectures this will produce unspecified
/// instruction sequences.
/// TODO(jgruber): Better support for other architectures.
#[inline(always)]
pub unsafe fn zap_code(addr: usize, size_in_bytes: usize) {
    rt::memset(addr as *mut rt::c_void, ZAP_BYTE, size_in_bytes);
}

pub const ZAP_BYTE: i32 = 0xCC;

#[inline]
pub unsafe fn round_up_to_page_size(
    byte_length: usize,
    page_size: usize,
    max_allowed_byte_length: usize,
    pages: *mut usize,
) -> bool {
    // This check is needed, since the arithmetic in round_up only works when
    // byte_length is not too close to the size_t limit.
    if byte_length > max_allowed_byte_length {
        return false;
    }
    let bytes_wanted = round_up_usize(byte_length, page_size as isize);
    if bytes_wanted > max_allowed_byte_length {
        return false;
    }
    *pages = rt::div(bytes_wanted, page_size);
    true
}

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimedScope {
    pub start: f64,
    pub result: *mut f64,
}

impl TimedScope {
    #[inline]
    pub unsafe fn new(result: *mut f64) -> Self { Self { start: Self::timestamp_ms(), result } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).result = Self::timestamp_ms() - (*this).start; }

    #[inline]
    pub unsafe fn timestamp_ms() -> f64 {
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).monotonically_increasing_time)(object)
            * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }
}

impl rt::Destroy for TimedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimedScope) { TimedScope::destroy(this) }
}

pub unsafe fn try_add_array_index_char_u8(index: *mut u32, c: u8) -> bool {
    let d = c as i32 - b'0' as i32;
    // The maximum index is 4294967294; for the computation below to not
    // exceed that, the previous index value must be <= 429496729 if d <= 4,
    // or <= 429496728 if d >= 5. The (d+3)>>3 computation is a branch-free
    // way to express that.
    if *index > 429496729u32.wrapping_sub(((d + 3) >> 3) as u32) {
        return false;
    }
    *index = (*index).wrapping_mul(10).wrapping_add(d as u32);
    true
}

pub unsafe fn try_add_array_index_char_u32(index: *mut u32, c: u32) -> bool {
    let d = c.wrapping_sub(b'0' as u32) as i32;
    // The maximum index is 4294967294; for the computation below to not
    // exceed that, the previous index value must be <= 429496729 if d <= 4,
    // or <= 429496728 if d >= 5. The (d+3)>>3 computation is a branch-free
    // way to express that.
    if *index > 429496729u32.wrapping_sub((d.wrapping_add(3) >> 3) as u32) {
        return false;
    }
    *index = (*index).wrapping_mul(10).wrapping_add(d as u32);
    true
}

pub unsafe fn try_add_array_index_char_u16(index: *mut u32, c: u16) -> bool {
    let d = c as i32 - b'0' as i32;
    // The maximum index is 4294967294; for the computation below to not
    // exceed that, the previous index value must be <= 429496729 if d <= 4,
    // or <= 429496728 if d >= 5. The (d+3)>>3 computation is a branch-free
    // way to express that.
    if *index > 429496729u32.wrapping_sub(((d + 3) >> 3) as u32) {
        return false;
    }
    *index = (*index).wrapping_mul(10).wrapping_add(d as u32);
    true
}

pub unsafe fn try_add_integer_index_char(index: *mut usize, c: u32) -> bool {
    let d = c.wrapping_sub(b'0' as u32) as i32;
    *index = (*index).wrapping_mul(10).wrapping_add(d as usize);
    *index <= MAX_SAFE_INTEGER_UINT64
}

/// {index_t} is meant to be {uint32_t} or {size_t}.
pub unsafe fn string_to_index<Stream: Copy>(stream: *mut Stream, index: *mut u32) -> bool
where
    Stream: GetNext + HasMore,
{
    let ch = <Stream as GetNext>::get_next(stream);
    // If the string begins with a '0' character, it must only consist
    // of it to be a legal array index.
    if ch == b'0' as u16 {
        *index = 0;
        return !<Stream as HasMore>::has_more(stream);
    }
    // Convert string to uint32 array index; character by character.
    if !is_decimal_digit(ch as u32) {
        return false;
    }
    let d = ch as i32 - b'0' as i32;
    let mut result = d as u32;
    while <Stream as HasMore>::has_more(stream) {
        // Clang on Mac doesn't think that size_t and uint*_t should be
        // implicitly convertible.
        let c = <Stream as GetNext>::get_next(stream) as u32;
        if !is_decimal_digit(c) {
            return false;
        }
        if size_of::<u32>() == 8 {
            if !try_add_integer_index_char(&raw mut result as *mut usize, c) {
                return false;
            }
        } else {
            // Either mode is fine here.
            if !try_add_array_index_char_u32(&raw mut result, c) {
                return false;
            }
        }
    }
    *index = result;
    true
}

pub unsafe fn string_to_index_string_character_stream(stream: *mut StringCharacterStream, index: *mut usize) -> bool {
    let ch = StringCharacterStream::get_next(stream);
    // If the string begins with a '0' character, it must only consist
    // of it to be a legal array index.
    if ch == b'0' as u16 {
        *index = 0;
        return !StringCharacterStream::has_more(stream);
    }
    // Convert string to uint32 array index; character by character.
    if !is_decimal_digit(ch as u32) {
        return false;
    }
    let d = ch as i32 - b'0' as i32;
    let mut result = d as usize;
    while StringCharacterStream::has_more(stream) {
        // Clang on Mac doesn't think that size_t and uint*_t should be
        // implicitly convertible.
        let c = StringCharacterStream::get_next(stream) as u32;
        if !is_decimal_digit(c) {
            return false;
        }
        if size_of::<usize>() == 8 {
            if !try_add_integer_index_char(&raw mut result, c) {
                return false;
            }
        } else {
            // Either mode is fine here.
            if !try_add_array_index_char_u32(&raw mut result as *mut u32, c) {
                return false;
            }
        }
    }
    *index = result;
    true
}

pub unsafe fn print_feedback_slot(os: *mut basic_ostream, slot: FeedbackSlot) -> *mut basic_ostream {
    basic_ostream::shl_i32(print_str(os, c"#".as_ptr()), slot.id)
}

pub unsafe fn print_bytecode_offset(os: *mut basic_ostream, id: BytecodeOffset) -> *mut basic_ostream {
    basic_ostream::shl_i32(os, id.id)
}

pub unsafe fn print_f(format: *const i8, va_: rt::Varargs) {
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
}

pub unsafe fn print_f_io_file(out: *mut IOFILE, format: *const i8, va_: rt::Varargs) {
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::vf_print(out, format, &raw mut arguments as *mut __va_list_tag);
}

/// Prepends the current process ID to the output.
pub unsafe fn print_pid(format: *const i8, va_: rt::Varargs) {
    OS::print(c"[%d] ".as_ptr(), rt::va!(OS::get_current_process_id()));
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
}

/// Prepends the current process ID and given isolate pointer to the output.
pub unsafe fn print_isolate(isolate: *mut rt::c_void, format: *const i8, va_: rt::Varargs) {
    OS::print(c"[%d:%p] ".as_ptr(), rt::va!(OS::get_current_process_id(), isolate));
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
}

/// Read a line of characters after printing the prompt to stdout. The resulting
/// char* needs to be disposed off with delete_array by the caller.
pub unsafe fn read_line(prompt: *const i8) -> *mut i8 {
    let mut result: *mut i8 = std::ptr::null_mut::<i8>();
    rt::local!(line_buf, [i8; 256]);
    let mut offset: usize = 0;
    let mut keep_going = true;
    rt::fprintf(*stdout.p(), c"%s".as_ptr(), rt::va!(prompt));
    fflush(*stdout.p());
    while keep_going {
        if fgets(line_buf as *mut i8, size_of::<[i8; 256]>() as i32, *stdin.p()).is_null() {
            // fgets got an error. Just give up.
            if !result.is_null() {
                delete_array::<i8>(result);
            }
            return std::ptr::null_mut::<i8>();
        }
        let mut len: usize = rt::strlen(line_buf as *const i8);
        if len > 1 && *(line_buf as *mut i8).add(len - 2) == 92 && *(line_buf as *mut i8).add(len - 1) as u8 == b'\n' {
            // When we read a line that ends with a "\" we remove the escape and
            // append the remainder.
            *(line_buf as *mut i8).add(len - 2) = b'\n' as i8;
            *(line_buf as *mut i8).add(len - 1) = 0;
            len -= 1;
        } else if len > 0 && *(line_buf as *mut i8).add(len - 1) as u8 == b'\n' {
            // Since we read a new line we are done reading the line. This
            // will exit the loop after copying this buffer into the result.
            keep_going = false;
        }
        if result.is_null() {
            // Allocate the initial result and make room for the terminating '\0'
            result = new_array::<i8>(len.wrapping_add(1));
        } else {
            // Allocate a new result with enough room for the new addition.
            let new_len = offset.wrapping_add(len).wrapping_add(1);
            let new_result = new_array::<i8>(new_len);
            // Copy the existing input into the new array and set the new
            // array as the result.
            rt::memcpy(new_result as *mut rt::c_void, result as *const rt::c_void, offset * CHAR_SIZE as usize);
            delete_array::<i8>(result);
            result = new_result;
        }
        // Copy the newly read line into the result.
        rt::memcpy(result.add(offset) as *mut rt::c_void, line_buf as *const rt::c_void, len * CHAR_SIZE as usize);
        offset = offset.wrapping_add(len);
    }
    *result.add(offset) = 0;
    result
}

pub unsafe fn read_chars_from_file_io_file(
    ret: *mut VectorI8Allocator,
    file: *mut IOFILE,
    exists: *mut bool,
    verbose: bool,
    filename: *const i8,
) {
    if file.is_null() || fseek(file, 0, 2) != 0 {
        if verbose {
            OS::print_error(c"Cannot read from file %s.\n".as_ptr(), rt::va!(filename));
        }
        *exists = false;
        *ret = VectorI8Allocator::new();
        return;
    }
    // Get the size of the file and rewind it.
    let size = ftell(file);
    rewind(file);
    rt::object!(result = VectorI8Allocator::construct_from_usize(size as usize));
    let mut i: isize = 0;
    while i < size && feof(file) == 0 {
        let read =
            fread(VectorI8Allocator::data(result).offset(i) as *mut rt::c_void, 1, size.wrapping_sub(i) as usize, file)
                as isize;
        if read != size.wrapping_sub(i) && ferror(file) != 0 {
            fclose(file);
            *exists = false;
            *ret = VectorI8Allocator::new();
            return;
        }
        i = i.wrapping_add(read);
    }
    *exists = true;
    *ret = VectorI8Allocator::new_move(result);
}

pub unsafe fn read_chars_from_file(ret: *mut VectorI8Allocator, filename: *const i8, exists: *mut bool, verbose: bool) {
    let file = OS::f_open(filename, c"rb".as_ptr());
    read_chars_from_file_io_file(ret, file, exists, verbose, filename);
    let _result = rt::guard(ret);
    if !file.is_null() {
        fclose(file);
    }
    core::mem::forget(_result);
}

pub unsafe fn vector_to_string(ret: *mut basic_string<i8>, chars: *const VectorI8Allocator) {
    if VectorI8Allocator::empty(chars) {
        <basic_string<i8>>::construct(ret);
        return;
    }
    <basic_string<i8>>::construct_with_first::<__wrap_iter<*const i8>, ()>(
        ret,
        VectorI8Allocator::begin_const(chars),
        VectorI8Allocator::end_const(chars),
        rt::zeroed!(allocator<i8>),
    );
}

pub unsafe fn write_chars_to_file(mut str_: *const i8, size: i32, f: *mut IOFILE) -> i32 {
    let mut total: i32 = 0;
    while total < size {
        let write = fwrite(str_ as *const rt::c_void, 1, size.wrapping_sub(total) as usize, f) as i32;
        if write == 0 {
            return total;
        }
        total = total.wrapping_add(write);
        str_ = str_.offset(write as isize);
    }
    total
}

pub unsafe fn read_file(ret: *mut basic_string<i8>, filename: *const i8, exists: *mut bool, verbose: bool) {
    rt::object!(VectorI8Allocator, result = read_chars_from_file(filename, exists, verbose));
    vector_to_string(ret, result);
}

pub unsafe fn read_file_io_file(ret: *mut basic_string<i8>, file: *mut IOFILE, exists: *mut bool, verbose: bool) {
    rt::object!(VectorI8Allocator, result = read_chars_from_file_io_file(file, exists, verbose, rt::EMPTY.as_ptr()));
    vector_to_string(ret, result);
}

/// Write size chars from str to the file given by filename.
/// The file is overwritten. Returns the number of chars written.
pub unsafe fn write_chars(filename: *const i8, str_: *const i8, size: i32, verbose: bool) -> i32 {
    let f = OS::f_open(filename, c"wb".as_ptr());
    if f.is_null() {
        if verbose {
            OS::print_error(c"Cannot open file %s for writing.\n".as_ptr(), rt::va!(filename));
        }
        return 0;
    }
    let written = write_chars_to_file(str_, size, f);
    fclose(f);
    written
}

/// Write size bytes to the file given by filename.
/// The file is overwritten. Returns the number of bytes written.
pub unsafe fn write_bytes(filename: *const i8, bytes: *const u8, size: i32, verbose: bool) -> i32 {
    let str_ = bytes as *const i8;
    write_chars(filename, str_, size, verbose)
}

/// Returns false iff d is NaN, +0, or -0.
pub unsafe fn double_to_boolean(d: f64) -> bool {
    let u = IeeeDoubleLittleEndianArchType { d };
    if u.exp() == 2047 {
        // Detect NaN for IEEE double precision floating point.
        if (u.man_low() | u.man_high()) != 0 {
            return false;
        }
    }
    if u.exp() == 0 {
        // Detect +0, and -0 for IEEE double precision floating point.
        if (u.man_low() | u.man_high()) == 0 {
            return false;
        }
    }
    true
}

/// V8 forbids to inline it, so that the address is below the whole frame of the caller. Here it is somewhere in that frame. The limits that V8 compares it with leave tens of
/// kilobytes to the end of the stack, more than any of our frames has, and the parsers ask before each expression: a call would also cost the registers and all that was loaded.
#[inline(always)]
pub unsafe fn get_current_stack_position() -> usize {
    if cfg!(sanitizer) {
        return rt::frame_address().addr(); // AddressSanitizer has variables on a stack of its own
    }
    let here = std::mem::MaybeUninit::<usize>::uninit();
    (&raw const here).addr()
}

/// The filter is a pattern that matches function names in this way:
///   "*"      all; the default
///   "-"      all but the top-level function
///   "-name"  all but the function "name"
///   ""       only the top-level function
///   "name"   only the function "name"
///   "name*"  only functions starting with "name"
///   "~"      none; the tilde is not an identifier
pub unsafe fn passes_filter(
    name: basic_string_view<i8, CharTraitsI8>,
    filter: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    if filter.empty() {
        return name.empty();
    }
    let mut filter_it = filter.begin();
    let mut positive_filter = true;
    if *filter_it.deref() as u8 == b'-' {
        __wrap_iter::<*const i8>::inc(&raw mut filter_it);
        positive_filter = false;
    }
    if eq_wrap_iter_wrap_iter::<i8>(filter_it, filter.end()) {
        return !name.empty();
    }
    if *filter_it.deref() as u8 == b'*' {
        return positive_filter;
    }
    if *filter_it.deref() as u8 == b'~' {
        return !positive_filter;
    }
    let prefix_match = *filter.index(filter.size().wrapping_sub(1)) as u8 == b'*';
    let mut min_match_length = filter.size();
    if !positive_filter {
        min_match_length = min_match_length.wrapping_sub(1); // Subtract 1 for leading '-'.
    }
    if prefix_match {
        min_match_length = min_match_length.wrapping_sub(1); // Subtract 1 for trailing '*'.
    }
    if name.size() < min_match_length {
        return !positive_filter;
    }
    let res = mismatch(filter_it, filter.end(), name.begin(), name.end());
    if eq_wrap_iter_wrap_iter::<i8>(res.first, filter.end()) {
        if eq_wrap_iter_wrap_iter::<i8>(res.second, name.end()) {
            // The strings match, so {name} passes if we have a {positive_filter}.
            return positive_filter;
        }
        // {name} is longer than the filter, so {name} passes if we don't have a
        // {positive_filter}.
        return !positive_filter;
    }
    if *res.first.deref() as u8 == b'*' {
        // We matched up to the wildcard, so {name} passes if we have a
        // {positive_filter}.
        return positive_filter;
    }
    // We don't match, so {name} passes if we don't have a {positive_filter}.
    !positive_filter
}
