// Copyright 2014 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/numerics/safe_conversions.h

use crate::src::base::numerics::safe_conversions_impl::{
    COMMON_MAX_I32, COMMON_MAX_U16, COMMON_MAX_U32_I32, COMMON_MAX_U8_I32, COMMON_MAX_U8_ISIZE, COMMON_MAX_USIZE,
    COMMON_MIN_U8, Check, CheckOnFailure, DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplSigned,
    DstRangeRelationToSrcRangeImplUnsigned, DstRangeRelationToSrcRangeImplUnsignedUsize,
    DstRangeRelationToSrcRangeImpl_2, IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2, IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE,
    IntegerRepresentation, RangeCheck, as_unsigned_i32, as_unsigned_isize, common_max_or_min_u8,
    dst_range_relation_to_src_range, is_value_negative_i32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::numerics::safe_conversions;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::numerics::safe_conversions::{
    checked_cast_i32_f32, checked_cast_i32_f64, checked_cast_u32_f32, checked_cast_u32_f64,
    saturated_cast_impl_i16_i32, saturated_cast_impl_i16_isize, saturated_cast_impl_i8, saturated_cast_impl_u16,
    saturated_cast_impl_u32,
};

/// The following special case a few specific integer conversions where we can
/// eke out better performance than range checking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

pub const IS_SUPPORTED: bool = false;

impl<Dst: Copy, Src: Copy> IsValueInRangeFastOp<Dst, Src> {
    #[inline]
    pub unsafe fn do_(p1: Src) -> bool {
        // Force a compile failure if instantiated.
        CheckOnFailure::handle_failure::<bool>()
    }
}

pub trait Do_2<Src, const N: i32>: Sized {
    unsafe fn do_(p1: Src) -> bool;
}

impl<Src: Copy, Dst: Copy> Do_2<Src, 0> for IsValueInRangeFastOp<Dst, Src> {
    #[inline(always)]
    unsafe fn do_(p1: Src) -> bool { IsValueInRangeFastOp::<Dst, Src>::do_(p1) }
}

/// Signed to signed range comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_3<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

pub const IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED: bool = true;

impl IsValueInRangeFastOp_3<i32, isize> {
    #[inline]
    pub unsafe fn do_(value: isize) -> bool {
        // Just downcast to the smaller type, sign extend it back to the original
        // type, and then see if it matches the original value.
        value == value as i32 as isize
    }
}

impl Do_2<isize, 0> for IsValueInRangeFastOp_3<i32, isize> {
    #[inline(always)]
    unsafe fn do_(value: isize) -> bool { IsValueInRangeFastOp_3::<i32, isize>::do_(value) }
}

#[cfg(feature = "unittests")]
impl Do_2<i32, 0> for IsValueInRangeFastOp_3<i16, i32> {
    #[inline(always)]
    unsafe fn do_(value: i32) -> bool { IsValueInRangeFastOp_3::<i16, i32>::do_(value) }
}

#[cfg(feature = "unittests")]
impl Do_2<isize, 0> for IsValueInRangeFastOp_3<i16, isize> {
    #[inline(always)]
    unsafe fn do_(value: isize) -> bool { IsValueInRangeFastOp_3::<i16, isize>::do_(value) }
}

#[cfg(feature = "unittests")]
impl Do_2<i16, 0> for IsValueInRangeFastOp_3<i8, i16> {
    #[inline(always)]
    unsafe fn do_(value: i16) -> bool { IsValueInRangeFastOp_3::<i8, i16>::do_(value) }
}

/// Signed to unsigned range comparison.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValueInRangeFastOp_2<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

pub const IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2: bool = true;

impl<Dst: Copy> IsValueInRangeFastOp_2<Dst, i32> {
    #[inline]
    pub unsafe fn do_<const N: i32>(value: i32) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_i32(value) <= as_unsigned_i32(N)
    }
}

impl IsValueInRangeFastOp_2<u8, isize> {
    #[inline]
    pub unsafe fn do_isize(value: isize) -> bool {
        // We cast a signed as unsigned to overflow negative values to the top,
        // then compare against whichever maximum is smaller, as our upper bound.
        as_unsigned_isize(value) <= as_unsigned_isize(COMMON_MAX_U8_ISIZE)
    }
}

impl<Dst: Copy, const N: i32> Do_2<i32, N> for IsValueInRangeFastOp_2<Dst, i32> {
    #[inline(always)]
    unsafe fn do_(value: i32) -> bool { IsValueInRangeFastOp_2::<Dst, i32>::do_::<N>(value) }
}

impl Do_2<isize, 0> for IsValueInRangeFastOp_2<u8, isize> {
    #[inline(always)]
    unsafe fn do_(value: isize) -> bool { IsValueInRangeFastOp_2::<u8, isize>::do_isize(value) }
}

#[cfg(feature = "unittests")]
impl Do_2<i16, 0> for IsValueInRangeFastOp_2<u8, i16> {
    #[inline(always)]
    unsafe fn do_(value: i16) -> bool { IsValueInRangeFastOp_2::<u8, i16>::do_i16(value) }
}

/// Convenience function that returns true if the supplied value is in range
/// for the destination type.
#[inline]
pub unsafe fn is_value_in_range_for_numeric_type<Src: Copy, const N: bool, T: Copy, const M: i32, U: Copy>(
    value: Src,
) -> bool
where
    T: Do_2<Src, M>,
    U: Check<Src>,
{
    let underlying_value = value;
    if N {
        <T as Do_2<Src, M>>::do_(underlying_value)
    } else {
        dst_range_relation_to_src_range::<Src, U>(underlying_value).is_valid()
    }
}

pub trait CheckedCast<Dst>: Sized {
    unsafe fn checked_cast(value: Self) -> Dst;
}

/// checked_cast<> is analogous to static_cast<> for numeric types,
/// except that it CHECKs that the specified numeric conversion will not
/// overflow or underflow. NaN source will always trigger a CHECK.
#[inline]
pub unsafe fn checked_cast_i32_i32(value: i32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        i32,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<i32, i32>,
        0,
        DstRangeRelationToSrcRangeImpl_2<i32, { IntegerRepresentation::Signed as i32 }>,
    >(value)
    {
        return value;
    }
    CheckOnFailure::handle_failure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_i32_isize(value: isize) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        isize,
        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED },
        IsValueInRangeFastOp_3<i32, isize>,
        0,
        DstRangeRelationToSrcRangeImpl<i32, isize>,
    >(value)
    {
        return value as i32;
    }
    CheckOnFailure::handle_failure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_i32_u32(value: u32) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        u32,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<i32, u32>,
        0,
        DstRangeRelationToSrcRangeImplSigned<i32, u32>,
    >(value)
    {
        return value as i32;
    }
    CheckOnFailure::handle_failure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_i32_usize(value: usize) -> i32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        usize,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<i32, usize>,
        0,
        DstRangeRelationToSrcRangeImplSigned<i32, usize>,
    >(value)
    {
        return value as i32;
    }
    CheckOnFailure::handle_failure::<i32>()
}

#[inline]
pub unsafe fn checked_cast_isize(value: usize) -> isize {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        usize,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<isize, usize>,
        0,
        DstRangeRelationToSrcRangeImplSigned<isize, usize>,
    >(value)
    {
        return value as isize;
    }
    CheckOnFailure::handle_failure::<isize>()
}

#[inline]
pub unsafe fn checked_cast_u8_i32(value: i32) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        i32,
        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2 },
        IsValueInRangeFastOp_2<u8, i32>,
        { COMMON_MAX_U8_I32 },
        DstRangeRelationToSrcRangeImplUnsigned<u8, i32>,
    >(value)
    {
        return value as u8;
    }
    CheckOnFailure::handle_failure::<u8>()
}

#[inline]
pub unsafe fn checked_cast_u8_isize(value: isize) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        isize,
        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2 },
        IsValueInRangeFastOp_2<u8, isize>,
        0,
        DstRangeRelationToSrcRangeImplUnsigned<u8, isize>,
    >(value)
    {
        return value as u8;
    }
    CheckOnFailure::handle_failure::<u8>()
}

#[inline]
pub unsafe fn checked_cast_u8_usize(value: usize) -> u8 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        usize,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<u8, usize>,
        0,
        DstRangeRelationToSrcRangeImplUnsignedUsize<u8>,
    >(value)
    {
        return value as u8;
    }
    CheckOnFailure::handle_failure::<u8>()
}

#[inline]
pub unsafe fn checked_cast_u32_i32(value: i32) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        i32,
        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2 },
        IsValueInRangeFastOp_2<u32, i32>,
        { COMMON_MAX_U32_I32 },
        DstRangeRelationToSrcRangeImplUnsigned<u32, i32>,
    >(value)
    {
        return value as u32;
    }
    CheckOnFailure::handle_failure::<u32>()
}

#[inline]
pub unsafe fn checked_cast_u32_usize(value: usize) -> u32 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        usize,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<u32, usize>,
        0,
        DstRangeRelationToSrcRangeImplUnsignedUsize<u32>,
    >(value)
    {
        return value as u32;
    }
    CheckOnFailure::handle_failure::<u32>()
}

#[inline]
pub unsafe fn checked_cast_usize(value: i32) -> usize {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        i32,
        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2 },
        IsValueInRangeFastOp_2<usize, i32>,
        { COMMON_MAX_USIZE },
        DstRangeRelationToSrcRangeImplUnsigned<usize, i32>,
    >(value)
    {
        return value as usize;
    }
    CheckOnFailure::handle_failure::<usize>()
}

#[inline]
pub unsafe fn checked_cast(value: i32) -> u16 {
    // This throws a compile-time error on evaluating the constexpr if it can be
    // determined at compile-time as failing, otherwise it will CHECK at runtime.
    if is_value_in_range_for_numeric_type::<
        i32,
        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2 },
        IsValueInRangeFastOp_2<u16, i32>,
        { COMMON_MAX_U16 },
        DstRangeRelationToSrcRangeImplUnsigned<u16, i32>,
    >(value)
    {
        return value as u16;
    }
    CheckOnFailure::handle_failure::<u16>()
}

#[cfg(feature = "unittests")]
impl CheckedCast<i32> for f64 {
    #[inline(always)]
    unsafe fn checked_cast(value: Self) -> i32 { checked_cast_i32_f64(value) }
}

#[cfg(feature = "unittests")]
impl CheckedCast<i32> for f32 {
    #[inline(always)]
    unsafe fn checked_cast(value: Self) -> i32 { checked_cast_i32_f32(value) }
}

#[cfg(feature = "unittests")]
impl CheckedCast<u32> for f64 {
    #[inline(always)]
    unsafe fn checked_cast(value: Self) -> u32 { checked_cast_u32_f64(value) }
}

#[cfg(feature = "unittests")]
impl CheckedCast<u32> for f32 {
    #[inline(always)]
    unsafe fn checked_cast(value: Self) -> u32 { checked_cast_u32_f32(value) }
}

/// Default boundaries for integral/float: max/infinity, lowest/-infinity, 0/NaN.
/// You may provide your own limits (e.g. to saturated_cast) so long as you
/// implement all of the static constexpr member functions in the class below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturationDefaultLimits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl SaturationDefaultLimits<i32> {
    #[inline]
    pub unsafe fn nan() -> i32 { 0 }

    #[inline]
    pub unsafe fn overflow() -> i32 { i32::MAX }

    #[inline]
    pub unsafe fn underflow() -> i32 { i32::MIN }
}

impl SaturationDefaultLimits<isize> {
    #[inline]
    pub unsafe fn nan() -> isize { 0 }

    #[inline]
    pub unsafe fn overflow() -> isize { isize::MAX }

    #[inline]
    pub unsafe fn underflow() -> isize { isize::MIN }
}

impl SaturationDefaultLimits<usize> {
    #[inline]
    pub unsafe fn nan() -> usize { 0 }

    #[inline]
    pub unsafe fn overflow() -> usize { usize::MAX }

    #[inline]
    pub unsafe fn underflow() -> usize { usize::MIN }
}

impl SaturationDefaultLimits<u8> {
    #[inline]
    pub unsafe fn overflow() -> u8 { u8::MAX }

    #[inline]
    pub unsafe fn underflow() -> u8 { u8::MIN }
}

impl SaturationDefaultLimits<u32> {
    #[inline]
    pub unsafe fn overflow() -> u32 { u32::MAX }

    #[inline]
    pub unsafe fn underflow() -> u32 { u32::MIN }
}

pub trait Overflow<T>: Sized {
    unsafe fn overflow() -> T;
}

impl Overflow<u32> for SaturationDefaultLimits<u32> {
    #[inline(always)]
    unsafe fn overflow() -> u32 { SaturationDefaultLimits::<u32>::overflow() }
}

impl Overflow<usize> for SaturationDefaultLimits<usize> {
    #[inline(always)]
    unsafe fn overflow() -> usize { SaturationDefaultLimits::<usize>::overflow() }
}

pub trait Underflow<T>: Sized {
    unsafe fn underflow() -> T;
}

impl Underflow<u32> for SaturationDefaultLimits<u32> {
    #[inline(always)]
    unsafe fn underflow() -> u32 { SaturationDefaultLimits::<u32>::underflow() }
}

impl Underflow<usize> for SaturationDefaultLimits<usize> {
    #[inline(always)]
    unsafe fn underflow() -> usize { SaturationDefaultLimits::<usize>::underflow() }
}

pub trait SaturatedCastImpl<Dst>: Sized {
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> Dst;
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_f64(value: f64, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() {
            rt::f64_to_i32(value)
        } else {
            SaturationDefaultLimits::<i32>::underflow()
        }
    } else if !constraint.is_underflow_flag_set() {
        SaturationDefaultLimits::<i32>::overflow()
    } else {
        SaturationDefaultLimits::<i32>::nan()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_u32(value: u32, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() { value as i32 } else { SaturationDefaultLimits::<i32>::underflow() }
    } else {
        SaturationDefaultLimits::<i32>::overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_i32_usize(value: usize, constraint: RangeCheck) -> i32 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() { value as i32 } else { SaturationDefaultLimits::<i32>::underflow() }
    } else {
        SaturationDefaultLimits::<i32>::overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_isize(value: f64, constraint: RangeCheck) -> isize {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() {
            rt::f64_to_isize(value)
        } else {
            SaturationDefaultLimits::<isize>::underflow()
        }
    } else if !constraint.is_underflow_flag_set() {
        SaturationDefaultLimits::<isize>::overflow()
    } else {
        SaturationDefaultLimits::<isize>::nan()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_u8(value: i32, constraint: RangeCheck) -> u8 {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() { value as u8 } else { SaturationDefaultLimits::<u8>::underflow() }
    } else {
        SaturationDefaultLimits::<u8>::overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl<Dst: Copy>(value: Dst, constraint: RangeCheck) -> Dst
where
    SaturationDefaultLimits<Dst>: Underflow<Dst> + Overflow<Dst>,
{
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() {
            value
        } else {
            <SaturationDefaultLimits<Dst> as Underflow<Dst>>::underflow()
        }
    } else {
        <SaturationDefaultLimits<Dst> as Overflow<Dst>>::overflow()
    }
}

#[inline]
pub unsafe fn saturated_cast_impl_usize(value: f64, constraint: RangeCheck) -> usize {
    // For some reason clang generates much better code when the branch is
    // structured exactly this way, rather than a sequence of checks.
    // Skip this check for integral Src, which cannot be NaN.
    if !constraint.is_overflow_flag_set() {
        if !constraint.is_underflow_flag_set() {
            rt::f64_to_usize(value)
        } else {
            SaturationDefaultLimits::<usize>::underflow()
        }
    } else if !constraint.is_underflow_flag_set() {
        SaturationDefaultLimits::<usize>::overflow()
    } else {
        SaturationDefaultLimits::<usize>::nan()
    }
}

impl SaturatedCastImpl<i32> for f64 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> i32 {
        saturated_cast_impl_i32_f64(value, constraint)
    }
}

impl SaturatedCastImpl<i32> for u32 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> i32 {
        saturated_cast_impl_i32_u32(value, constraint)
    }
}

impl SaturatedCastImpl<i32> for usize {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> i32 {
        saturated_cast_impl_i32_usize(value, constraint)
    }
}

impl SaturatedCastImpl<isize> for f64 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> isize {
        saturated_cast_impl_isize(value, constraint)
    }
}

#[cfg(feature = "unittests")]
impl SaturatedCastImpl<i16> for i32 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> i16 {
        saturated_cast_impl_i16_i32(value, constraint)
    }
}

#[cfg(feature = "unittests")]
impl SaturatedCastImpl<i16> for isize {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> i16 {
        saturated_cast_impl_i16_isize(value, constraint)
    }
}

#[cfg(feature = "unittests")]
impl SaturatedCastImpl<i8> for i16 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> i8 {
        saturated_cast_impl_i8(value, constraint)
    }
}

impl SaturatedCastImpl<u8> for i32 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> u8 {
        saturated_cast_impl_u8(value, constraint)
    }
}

#[cfg(feature = "unittests")]
impl SaturatedCastImpl<u8> for i16 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> u8 {
        safe_conversions::saturated_cast_impl_u8(value, constraint)
    }
}

#[cfg(feature = "unittests")]
impl SaturatedCastImpl<u32> for f64 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> u32 {
        saturated_cast_impl_u32(value, constraint)
    }
}

impl SaturatedCastImpl<u32> for u32 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> Self {
        saturated_cast_impl::<u32>(value, constraint)
    }
}

impl SaturatedCastImpl<usize> for usize {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> Self {
        saturated_cast_impl::<usize>(value, constraint)
    }
}

impl SaturatedCastImpl<usize> for f64 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> usize {
        saturated_cast_impl_usize(value, constraint)
    }
}

#[cfg(feature = "unittests")]
impl SaturatedCastImpl<u16> for i32 {
    #[inline(always)]
    unsafe fn saturated_cast_impl(value: Self, constraint: RangeCheck) -> u16 {
        saturated_cast_impl_u16(value, constraint)
    }
}

/// We can reduce the number of conditions and get slightly better performance
/// for normal signed and unsigned integer ranges. And in the specific case of
/// Arm, we can use the optimized saturation instructions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOpF64<Dst> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Dst>,
}

pub const SATURATE_FAST_OP_IS_SUPPORTED: bool = false;

impl<Dst: Copy> SaturateFastOpF64<Dst> {
    #[inline]
    pub unsafe fn do_(p1: f64) -> Dst {
        // Force a compile failure if instantiated.
        CheckOnFailure::handle_failure::<Dst>()
    }
}

pub trait Do<Src, Dst>: Sized {
    unsafe fn do_(p1: Src) -> Dst;
}

impl<Dst: Copy> Do<f64, Dst> for SaturateFastOpF64<Dst> {
    #[inline(always)]
    unsafe fn do_(p1: f64) -> Dst { SaturateFastOpF64::<Dst>::do_(p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaturateFastOp<Dst, Src> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Dst, Src)>,
}

pub const SATURATE_FAST_OP_IS_SUPPORTED_2: bool = true;

impl SaturateFastOp<i32, u32> {
    #[inline]
    pub unsafe fn do_(value: u32) -> i32 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated: i32 = i32::MAX;
        if is_value_in_range_for_numeric_type::<
            u32,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, u32>,
            0,
            DstRangeRelationToSrcRangeImplSigned<i32, u32>,
        >(value)
        {
            return value as i32;
        }
        saturated
    }
}

impl SaturateFastOp<i32, usize> {
    #[inline]
    pub unsafe fn do_(value: usize) -> i32 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated: i32 = i32::MAX;
        if is_value_in_range_for_numeric_type::<
            usize,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, usize>,
            0,
            DstRangeRelationToSrcRangeImplSigned<i32, usize>,
        >(value)
        {
            return value as i32;
        }
        saturated
    }
}

impl SaturateFastOp<u8, i32> {
    #[inline]
    pub unsafe fn do_(value: i32) -> u8 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated = common_max_or_min_u8::<{ COMMON_MIN_U8 }, { COMMON_MAX_I32 }>(
            IS_MAX_IN_RANGE_FOR_NUMERIC_TYPE_2 || (!IS_MIN_IN_RANGE_FOR_NUMERIC_TYPE && is_value_negative_i32(value)),
        );
        if is_value_in_range_for_numeric_type::<
            i32,
            { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED_2 },
            IsValueInRangeFastOp_2<u8, i32>,
            { COMMON_MAX_U8_I32 },
            DstRangeRelationToSrcRangeImplUnsigned<u8, i32>,
        >(value)
        {
            return value as u8;
        }
        saturated
    }
}

impl SaturateFastOp<u32, u32> {
    #[inline]
    pub unsafe fn do_(value: u32) -> u32 {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated: u32 = 0;
        if is_value_in_range_for_numeric_type::<
            u32,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<u32, u32>,
            0,
            DstRangeRelationToSrcRangeImpl_2<u32, { IntegerRepresentation::Unsigned as i32 }>,
        >(value)
        {
            return value;
        }
        saturated
    }
}

impl SaturateFastOp<usize, usize> {
    #[inline]
    pub unsafe fn do_(value: usize) -> usize {
        // The exact order of the following is structured to hit the correct
        // optimization heuristics across compilers. Do not change without
        // checking the emitted code.
        let saturated: usize = 0;
        if is_value_in_range_for_numeric_type::<
            usize,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<usize, usize>,
            0,
            DstRangeRelationToSrcRangeImpl_2<usize, { IntegerRepresentation::Unsigned as i32 }>,
        >(value)
        {
            return value;
        }
        saturated
    }
}

impl Do<u32, i32> for SaturateFastOp<i32, u32> {
    #[inline(always)]
    unsafe fn do_(value: u32) -> i32 { SaturateFastOp::<i32, u32>::do_(value) }
}

impl Do<usize, i32> for SaturateFastOp<i32, usize> {
    #[inline(always)]
    unsafe fn do_(value: usize) -> i32 { SaturateFastOp::<i32, usize>::do_(value) }
}

#[cfg(feature = "unittests")]
impl Do<i32, i16> for SaturateFastOp<i16, i32> {
    #[inline(always)]
    unsafe fn do_(value: i32) -> i16 { SaturateFastOp::<i16, i32>::do_(value) }
}

#[cfg(feature = "unittests")]
impl Do<isize, i16> for SaturateFastOp<i16, isize> {
    #[inline(always)]
    unsafe fn do_(value: isize) -> i16 { SaturateFastOp::<i16, isize>::do_(value) }
}

#[cfg(feature = "unittests")]
impl Do<i16, i8> for SaturateFastOp<i8, i16> {
    #[inline(always)]
    unsafe fn do_(value: i16) -> i8 { SaturateFastOp::<i8, i16>::do_(value) }
}

impl Do<i32, u8> for SaturateFastOp<u8, i32> {
    #[inline(always)]
    unsafe fn do_(value: i32) -> u8 { SaturateFastOp::<u8, i32>::do_(value) }
}

#[cfg(feature = "unittests")]
impl Do<i16, u8> for SaturateFastOp<u8, i16> {
    #[inline(always)]
    unsafe fn do_(value: i16) -> u8 { SaturateFastOp::<u8, i16>::do_(value) }
}

impl Do<u32, u32> for SaturateFastOp<u32, u32> {
    #[inline(always)]
    unsafe fn do_(value: u32) -> u32 { SaturateFastOp::<u32, u32>::do_(value) }
}

impl Do<usize, usize> for SaturateFastOp<usize, usize> {
    #[inline(always)]
    unsafe fn do_(value: usize) -> usize { SaturateFastOp::<usize, usize>::do_(value) }
}

#[cfg(feature = "unittests")]
impl Do<i32, u16> for SaturateFastOp<u16, i32> {
    #[inline(always)]
    unsafe fn do_(value: i32) -> u16 { SaturateFastOp::<u16, i32>::do_(value) }
}

/// saturated_cast<> is analogous to static_cast<> for numeric types, except
/// that the specified numeric conversion will saturate by default rather than
/// overflow or underflow, and NaN assignment to an integral will return 0.
/// All boundary condition behaviors can be overridden with a custom handler.
#[inline]
pub unsafe fn saturated_cast<Src: Copy, Dst: Copy, const N: bool, T: Copy, U: Copy>(value: Src) -> Dst
where
    T: Do<Src, Dst>,
    Src: SaturatedCastImpl<Dst>,
    U: Check<Src>,
{
    let underlying_value = value;
    if N {
        <T as Do<Src, Dst>>::do_(underlying_value)
    } else {
        <Src as SaturatedCastImpl<Dst>>::saturated_cast_impl(
            underlying_value,
            dst_range_relation_to_src_range::<Src, U>(underlying_value),
        )
    }
}

pub trait StrictCast_2: Sized {
    unsafe fn strict_cast(value: Self) -> f64;
}

/// strict_cast<> is analogous to static_cast<> for numeric types, except that
/// it will cause a compile failure if the destination type is not large enough
/// to contain any value in the source type. It performs no runtime checking.
#[inline]
pub unsafe fn strict_cast_f64(value: f64) -> f64 { value }

#[inline]
pub unsafe fn strict_cast_f32(value: f32) -> f64 { value as f64 }

#[inline]
pub unsafe fn strict_cast_u32(value: u32) -> f64 { value as f64 }

pub trait StrictCast: Sized {
    unsafe fn strict_cast(value: Self) -> i32;
}

#[inline]
pub unsafe fn strict_cast_i16(value: i16) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_i8(value: i8) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_u8(value: u8) -> i32 { value as i32 }

#[inline]
pub unsafe fn strict_cast_u16(value: u16) -> i32 { value as i32 }

impl StrictCast_2 for f64 {
    #[inline(always)]
    unsafe fn strict_cast(value: Self) -> Self { strict_cast_f64(value) }
}

impl StrictCast_2 for f32 {
    #[inline(always)]
    unsafe fn strict_cast(value: Self) -> f64 { strict_cast_f32(value) }
}

impl StrictCast_2 for u32 {
    #[inline(always)]
    unsafe fn strict_cast(value: Self) -> f64 { strict_cast_u32(value) }
}

impl StrictCast for i16 {
    #[inline(always)]
    unsafe fn strict_cast(value: Self) -> i32 { strict_cast_i16(value) }
}

impl StrictCast for i8 {
    #[inline(always)]
    unsafe fn strict_cast(value: Self) -> i32 { strict_cast_i8(value) }
}

impl StrictCast for u8 {
    #[inline(always)]
    unsafe fn strict_cast(value: Self) -> i32 { strict_cast_u8(value) }
}

impl StrictCast for u16 {
    #[inline(always)]
    unsafe fn strict_cast(value: Self) -> i32 { strict_cast_u16(value) }
}

/// StrictNumeric implements compile time range checking between numeric types by
/// wrapping assignment operations in a strict_cast. This class is intended to be
/// used for function arguments and return types, to ensure the destination type
/// can always contain the source type. This is essentially the same as enforcing
/// -Wconversion in gcc and C4302 warnings on MSVC, but it can be applied
/// incrementally at API boundaries, making it easier to convert code so that it
/// compiles cleanly with truncation warnings enabled.
/// This template should introduce no runtime overhead, but it also provides no
/// runtime checking of any of the associated mathematical operations. Use
/// CheckedNumeric for runtime range checks of the actual value being assigned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictNumeric<T> {
    pub value: T,
}

impl<T: Copy> StrictNumeric<T> {
    /// This is not an explicit constructor because we implicitly upgrade regular
    /// numerics to StrictNumerics to make them easier to use.
    #[inline]
    pub unsafe fn new(value: T) -> Self { Self { value } }
}

impl StrictNumeric<i32> {
    /// If you got here from a compiler error, it's because you tried to assign
    /// from a source type to a destination type that has insufficient range.
    /// The solution may be to change the destination type you're assigning to,
    /// and use one large enough to represent the source.
    /// If you're assigning from a CheckedNumeric<> class, you may be able to use
    /// the assign_if_valid() member function, specify a narrower destination type to
    /// the member value functions (e.g. val.template value_or_die<Dst>()), use one
    /// of the value helper functions (e.g. ValueOrDieForType<Dst>(val)).
    /// If you've encountered an _ambiguous overload you can use a static_cast<>
    /// to explicitly cast the result to the destination type.
    /// If none of that works, you may be better served with the checked_cast<> or
    /// saturated_cast<> template functions for your particular use case.
    #[inline]
    pub unsafe fn to_i32(self) -> i32 {
        // NOLINT(runtime/explicit)
        self.value
    }
}

impl StrictNumeric<usize> {
    #[inline]
    pub unsafe fn to_usize(self) -> usize {
        // NOLINT(runtime/explicit)
        self.value
    }
}
