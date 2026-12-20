// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.cc, src/compiler/turboshaft/typer.h

use crate::lib::math;
use crate::lib::algorithm::{CallWithContext, unique};
use crate::lib::array::array;
use crate::lib::functional::{__policy_storage, function_3, function_4, function_5};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance, distance_2};
use crate::lib::math::{abs_f64, isfinite, isfinite_f64, isnan, isnan_f64, modf};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::ostream;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::container_utils::{erase_if, erase_if_f32, sort};
use crate::src::base::logging::{fatal, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{
    ComparisonOp, ComparisonOpKind, ConstantOpKind, ConstantOpStorage, FloatBinopOpKind, Operation, OperationT,
    OverflowCheckedBinopOpKind, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, RegisterRepresentation, RegisterRepresentationEnum, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::types::{
    FLOAT_TYPE_MAX_SET_SIZE, Float32Type, Float64Type, FloatType, FloatTypeSpecial, MAX_SET_SIZE, NAN_V_32, NAN_V_64,
    RangeFrom, RangeTo, ResolutionMode, SubKind_2, TupleType, Type, TypeKind, Word32Type, Word64Type, WordType,
    is_minus_zero_f32, is_minus_zero_f64, next_larger, next_larger_u32, next_smaller_f32, next_smaller_f64,
    next_smaller_u32, print_type_kind,
};
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_4};
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::numbers::ieee754::pow;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::FromElements;
use rt::offset_of;

/// Returns the array's least element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_min_f64(a: *const array<f64, 4>) -> f64 {
    let mut x: f64 = f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*array::<f64, 4>::index(a, i)) {
            x = rt::min(*array::<f64, 4>::index(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_min_f32(a: *const array<f32, 4>) -> f32 {
    let mut x: f32 = f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*array::<f32, 4>::index(a, i)) {
            x = rt::min(*array::<f32, 4>::index(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

/// Returns the array's greatest element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_max_f64(a: *const array<f64, 4>) -> f64 {
    let mut x: f64 = -f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*array::<f64, 4>::index(a, i)) {
            x = rt::max(*array::<f64, 4>::index(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_max_f32(a: *const array<f32, 4>) -> f32 {
    let mut x: f32 = -f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*array::<f32, 4>::index(a, i)) {
            x = rt::max(*array::<f32, 4>::index(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordOperationTyper<const BITS: usize> {
    pub _empty: u8,
}

impl WordOperationTyper<32> {
    pub const MAX: u32 = u32::MAX;

    #[inline]
    pub unsafe fn from_elements(elements: *mut SmallVector<u32, 16>, zone: *mut Zone) -> Word32Type {
        sort::<SmallVector<u32, 16>, *mut u32>(elements);
        let it =
            unique::<*mut u32>(<SmallVector<u32, 16>>::begin_mut(elements), <SmallVector<u32, 16>>::end_mut(elements));
        <SmallVector<u32, 16>>::pop_back(
            elements,
            distance::<*mut u32>(it, <SmallVector<u32, 16>>::end_mut(elements)) as usize,
        );
        if <SmallVector<u32, 16>>::size(elements) <= MAX_SET_SIZE as usize {
            return Word32Type::set::<u32, 16>(elements, zone);
        }
        let range = Self::make_range_vector(vector_of::<SmallVector<u32, 16>, u32>(elements).to_u32_vector());
        let result = Word32Type::range_with_from(range.first, range.second, zone);
        result
    }

    /// This function tries to find a somewhat reasonable range for a given set of
    /// values. If the elements span no more than half of the range, we just
    /// construct the range from min(elements) to max(elements) Otherwise, we
    /// consider a wrapping range because it is likely that there is a larger gap
    /// in the middle of the elements. For that, we start with a wrapping range
    /// from max(elements) to min(elements) and then incrementally add another
    /// element either by increasing the 'to' or decreasing the 'from' of the
    /// range, whichever leads to a smaller range.
    #[inline]
    pub unsafe fn make_range_vector(elements: ConstVector<u32>) -> pair<u32, u32> {
        if (*elements.index(elements.size().wrapping_sub(1))).wrapping_sub(*elements.index(0)) <= Self::MAX / 2 {
            // Construct a non-wrapping range.
            return pair::with_t1(*elements.index(0), *elements.index(elements.size().wrapping_sub(1)));
        }
        // Construct a wrapping range.
        let mut from_index = elements.size().wrapping_sub(1);
        let mut to_index: usize = 0;
        while to_index.wrapping_add(1) < from_index {
            if (*elements.index(to_index.wrapping_add(1))).wrapping_sub(*elements.index(to_index))
                < (*elements.index(from_index)).wrapping_sub(*elements.index(from_index.wrapping_sub(1)))
            {
                to_index = to_index.wrapping_add(1);
            } else {
                from_index -= 1;
            }
        }
        pair::with_t1(*elements.index(from_index), *elements.index(to_index))
    }

    #[inline]
    pub unsafe fn distance_from(from: u32, to: u32) -> u32 {
        if Self::is_wrapping_from(from, to) { (Self::MAX - from).wrapping_add(to) } else { to.wrapping_sub(from) }
    }

    #[inline]
    pub unsafe fn is_wrapping_from(from: u32, to: u32) -> bool { from > to }

    #[inline]
    pub unsafe fn add(lhs: *const Word32Type, rhs: *const Word32Type, zone: *mut Zone) -> Word32Type {
        if Word32Type::is_any(lhs) || Word32Type::is_any(rhs) {
            return Word32Type::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if Word32Type::is_set(lhs) && Word32Type::is_set(rhs) {
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct::<{ INLINE_SIZE_16 }>());
            let mut i: i32 = 0;
            while i < Word32Type::set_size(lhs) {
                let mut j: i32 = 0;
                while j < Word32Type::set_size(rhs) {
                    <SmallVector<u32, 16>>::push_back(
                        result_elements,
                        Word32Type::set_element(lhs, i).wrapping_add(Word32Type::set_element(rhs, j)),
                    );
                    j += 1;
                }
                i += 1;
            }
            return {
                rt::temp!(t, SmallVector<u32, 16>);
                <SmallVector<u32, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(t.p(), result_elements);
                Self::from_elements(t.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::make_range::<u32>(lhs);
        let y = Self::make_range::<u32>(rhs);
        // If the result would not be a complete range, we compute it.
        // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
        // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
        // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
        if Self::distance::<u32>(x).wrapping_add(1) < Self::MAX - Self::distance::<u32>(y) {
            return Word32Type::range_with_from(x.first.wrapping_add(y.first), x.second.wrapping_add(y.second), zone);
        }
        Word32Type::any()
    }

    #[inline]
    pub unsafe fn subtract(lhs: *const Word32Type, rhs: *const Word32Type, zone: *mut Zone) -> Word32Type {
        if Word32Type::is_any(lhs) || Word32Type::is_any(rhs) {
            return Word32Type::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if Word32Type::is_set(lhs) && Word32Type::is_set(rhs) {
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct::<{ INLINE_SIZE_16 }>());
            let mut i: i32 = 0;
            while i < Word32Type::set_size(lhs) {
                let mut j: i32 = 0;
                while j < Word32Type::set_size(rhs) {
                    <SmallVector<u32, 16>>::push_back(
                        result_elements,
                        Word32Type::set_element(lhs, i).wrapping_sub(Word32Type::set_element(rhs, j)),
                    );
                    j += 1;
                }
                i += 1;
            }
            return {
                rt::temp!(t, SmallVector<u32, 16>);
                <SmallVector<u32, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(t.p(), result_elements);
                Self::from_elements(t.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::make_range::<u32>(lhs);
        let y = Self::make_range::<u32>(rhs);
        if !Self::is_wrapping::<u32>(x) && !Self::is_wrapping::<u32>(y) {
            // If the result would not be a complete range, we compute it.
            // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
            // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
            // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
            if Self::distance::<u32>(x).wrapping_add(1) < Self::MAX - Self::distance::<u32>(y) {
                return Word32Type::range_with_from(
                    x.first.wrapping_sub(y.second),
                    x.second.wrapping_sub(y.first),
                    zone,
                );
            }
        }
        // TODO(nicohartmann@): Improve the wrapping cases.
        Word32Type::any()
    }

    #[inline]
    pub unsafe fn unsigned_less_than(lhs: *const Word32Type, rhs: *const Word32Type, zone: *mut Zone) -> Word32Type {
        let can_be_true = Word32Type::unsigned_min(lhs) < Word32Type::unsigned_max(rhs);
        let can_be_false = Word32Type::unsigned_max(lhs) >= Word32Type::unsigned_min(rhs);
        if !can_be_true {
            return Word32Type::constant(0);
        }
        if !can_be_false {
            return Word32Type::constant(1);
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone)
    }

    #[inline]
    pub unsafe fn unsigned_less_than_or_equal(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> Word32Type {
        let can_be_true = Word32Type::unsigned_min(lhs) <= Word32Type::unsigned_max(rhs);
        let can_be_false = Word32Type::unsigned_max(lhs) > Word32Type::unsigned_min(rhs);
        if !can_be_true {
            return Word32Type::constant(0);
        }
        if !can_be_false {
            return Word32Type::constant(1);
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone)
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <
    /// rhs) can be restricted when the comparison is true. When the comparison is
    /// true, we learn: lhs cannot be >= rhs.max and rhs cannot be <= lhs.min.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_true(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if Word32Type::unsigned_max(rhs) == 0 {
            // There is no value for lhs that could make (lhs < 0) true.
            *restrict_lhs = Type::none();
        } else {
            *restrict_lhs = Word32Type::range_with_from(0, next_smaller_u32(Word32Type::unsigned_max(rhs)), zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if Word32Type::unsigned_min(lhs) == Self::MAX {
            // There is no value for rhs that could make (max < rhs) true.
            *restrict_rhs = Type::none();
        } else {
            *restrict_rhs =
                Word32Type::range_with_from(next_larger_u32(Word32Type::unsigned_min(lhs)), Self::MAX, zone).base;
        }
        pair::with_u1_6(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <
    /// rhs) can be restricted when the comparison is false. When the comparison is
    /// false, we learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_false(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        pair::<Type, Type>::with_u1_word32_type(
            &mut Word32Type::range_with_from(Word32Type::unsigned_min(rhs), Self::MAX, zone),
            &mut Word32Type::range_with_from(0, Word32Type::unsigned_max(lhs), zone),
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <=
    /// rhs) can be restricted when the comparison is true. When the comparison is
    /// true, we learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_or_equal_true(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        pair::<Type, Type>::with_u1_word32_type(
            &mut Word32Type::range_with_from(0, Word32Type::unsigned_max(rhs), zone),
            &mut Word32Type::range_with_from(Word32Type::unsigned_min(lhs), Self::MAX, zone),
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <=
    /// rhs) can be restricted when the comparison is false. When the comparison is
    /// false, we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_or_equal_false(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if Word32Type::unsigned_min(rhs) == Self::MAX {
            // There is no value for lhs that could make (lhs <= max) false.
            *restrict_lhs = Type::none();
        } else {
            *restrict_lhs =
                Word32Type::range_with_from(next_larger_u32(Word32Type::unsigned_min(rhs)), Self::MAX, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if Word32Type::unsigned_max(lhs) == 0 {
            // There is no value for rhs that could make (0 <= rhs) false.
            *restrict_rhs = Type::none();
        } else {
            *restrict_rhs = Word32Type::range_with_from(0, next_smaller_u32(Word32Type::unsigned_max(lhs)), zone).base;
        }
        pair::with_u1_6(restrict_lhs, restrict_rhs)
    }

    /// widen_maximal widens one of the boundary to the extreme immediately.
    #[inline]
    pub unsafe fn widen_maximal(
        old_type: *const Word32Type,
        new_type: *const Word32Type,
        zone: *mut Zone,
    ) -> Word32Type {
        if Word32Type::is_any(new_type) {
            return *new_type;
        }
        if Word32Type::is_wrapping(old_type) || Word32Type::is_wrapping(new_type) {
            return Word32Type::any();
        }
        let mut result_from = Word32Type::unsigned_min(new_type);
        if result_from < Word32Type::unsigned_min(old_type) {
            result_from = 0;
        }
        let mut result_to = Word32Type::unsigned_max(new_type);
        if result_to > Word32Type::unsigned_max(old_type) {
            result_to = u32::MAX;
        }
        Word32Type::range_with_from(result_from, result_to, zone)
    }
}

impl WordOperationTyper<64> {
    pub const MAX: usize = usize::MAX;

    #[inline]
    pub unsafe fn from_elements(elements: *mut SmallVector<usize, 16>, zone: *mut Zone) -> Word64Type {
        sort::<SmallVector<usize, 16>, *mut usize>(elements);
        let it = unique::<*mut usize>(
            <SmallVector<usize, 16>>::begin_mut(elements),
            <SmallVector<usize, 16>>::end_mut(elements),
        );
        <SmallVector<usize, 16>>::pop_back(
            elements,
            distance::<*mut usize>(it, <SmallVector<usize, 16>>::end_mut(elements)) as usize,
        );
        if <SmallVector<usize, 16>>::size(elements) <= MAX_SET_SIZE as usize {
            return Word64Type::set::<usize, 16>(elements, zone);
        }
        let range = Self::make_range_vector(vector_of::<SmallVector<usize, 16>, usize>(elements).to_usize_vector());
        let result = Word64Type::range_with_from(range.first, range.second, zone);
        result
    }

    #[inline]
    pub unsafe fn make_range_vector(elements: ConstVector<usize>) -> pair<usize, usize> {
        if (*elements.index(elements.size().wrapping_sub(1))).wrapping_sub(*elements.index(0)) <= Self::MAX / 2 {
            // Construct a non-wrapping range.
            return pair::with_t1(*elements.index(0), *elements.index(elements.size().wrapping_sub(1)));
        }
        // Construct a wrapping range.
        let mut from_index = elements.size().wrapping_sub(1);
        let mut to_index: usize = 0;
        while to_index.wrapping_add(1) < from_index {
            if (*elements.index(to_index.wrapping_add(1))).wrapping_sub(*elements.index(to_index))
                < (*elements.index(from_index)).wrapping_sub(*elements.index(from_index.wrapping_sub(1)))
            {
                to_index = to_index.wrapping_add(1);
            } else {
                from_index -= 1;
            }
        }
        pair::with_t1(*elements.index(from_index), *elements.index(to_index))
    }

    #[inline]
    pub unsafe fn distance_from(from: usize, to: usize) -> usize {
        if Self::is_wrapping_from(from, to) { (Self::MAX - from).wrapping_add(to) } else { to.wrapping_sub(from) }
    }

    #[inline]
    pub unsafe fn is_wrapping_from(from: usize, to: usize) -> bool { from > to }

    #[inline]
    pub unsafe fn add(lhs: *const Word64Type, rhs: *const Word64Type, zone: *mut Zone) -> Word64Type {
        if Word64Type::is_any(lhs) || Word64Type::is_any(rhs) {
            return Word64Type::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if Word64Type::is_set(lhs) && Word64Type::is_set(rhs) {
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct::<{ INLINE_SIZE_16 }>());
            let mut i: i32 = 0;
            while i < Word64Type::set_size(lhs) {
                let mut j: i32 = 0;
                while j < Word64Type::set_size(rhs) {
                    <SmallVector<usize, 16>>::push_back(
                        result_elements,
                        Word64Type::set_element(lhs, i).wrapping_add(Word64Type::set_element(rhs, j)),
                    );
                    j += 1;
                }
                i += 1;
            }
            return {
                rt::temp!(t, SmallVector<usize, 16>);
                <SmallVector<usize, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(
                    t.p(),
                    result_elements,
                );
                Self::from_elements(t.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::make_range::<usize>(lhs);
        let y = Self::make_range::<usize>(rhs);
        // If the result would not be a complete range, we compute it.
        // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
        // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
        // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
        if Self::distance::<usize>(x).wrapping_add(1) < Self::MAX - Self::distance::<usize>(y) {
            return Word64Type::range_with_from(x.first.wrapping_add(y.first), x.second.wrapping_add(y.second), zone);
        }
        Word64Type::any()
    }

    #[inline]
    pub unsafe fn subtract(lhs: *const Word64Type, rhs: *const Word64Type, zone: *mut Zone) -> Word64Type {
        if Word64Type::is_any(lhs) || Word64Type::is_any(rhs) {
            return Word64Type::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if Word64Type::is_set(lhs) && Word64Type::is_set(rhs) {
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct::<{ INLINE_SIZE_16 }>());
            let mut i: i32 = 0;
            while i < Word64Type::set_size(lhs) {
                let mut j: i32 = 0;
                while j < Word64Type::set_size(rhs) {
                    <SmallVector<usize, 16>>::push_back(
                        result_elements,
                        Word64Type::set_element(lhs, i).wrapping_sub(Word64Type::set_element(rhs, j)),
                    );
                    j += 1;
                }
                i += 1;
            }
            return {
                rt::temp!(t, SmallVector<usize, 16>);
                <SmallVector<usize, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(
                    t.p(),
                    result_elements,
                );
                Self::from_elements(t.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::make_range::<usize>(lhs);
        let y = Self::make_range::<usize>(rhs);
        if !Self::is_wrapping::<usize>(x) && !Self::is_wrapping::<usize>(y) {
            // If the result would not be a complete range, we compute it.
            // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
            // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
            // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
            if Self::distance::<usize>(x).wrapping_add(1) < Self::MAX - Self::distance::<usize>(y) {
                return Word64Type::range_with_from(
                    x.first.wrapping_sub(y.second),
                    x.second.wrapping_sub(y.first),
                    zone,
                );
            }
        }
        // TODO(nicohartmann@): Improve the wrapping cases.
        Word64Type::any()
    }

    #[inline]
    pub unsafe fn unsigned_less_than(lhs: *const Word64Type, rhs: *const Word64Type, zone: *mut Zone) -> Word32Type {
        let can_be_true = Word64Type::unsigned_min(lhs) < Word64Type::unsigned_max(rhs);
        let can_be_false = Word64Type::unsigned_max(lhs) >= Word64Type::unsigned_min(rhs);
        if !can_be_true {
            return Word32Type::constant(0);
        }
        if !can_be_false {
            return Word32Type::constant(1);
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone)
    }

    #[inline]
    pub unsafe fn unsigned_less_than_or_equal(
        lhs: *const Word64Type,
        rhs: *const Word64Type,
        zone: *mut Zone,
    ) -> Word32Type {
        let can_be_true = Word64Type::unsigned_min(lhs) <= Word64Type::unsigned_max(rhs);
        let can_be_false = Word64Type::unsigned_max(lhs) > Word64Type::unsigned_min(rhs);
        if !can_be_true {
            return Word32Type::constant(0);
        }
        if !can_be_false {
            return Word32Type::constant(1);
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone)
    }

    #[inline]
    pub unsafe fn widen_maximal(
        old_type: *const Word64Type,
        new_type: *const Word64Type,
        zone: *mut Zone,
    ) -> Word64Type {
        if Word64Type::is_any(new_type) {
            return *new_type;
        }
        if Word64Type::is_wrapping(old_type) || Word64Type::is_wrapping(new_type) {
            return Word64Type::any();
        }
        let mut result_from = Word64Type::unsigned_min(new_type);
        if result_from < Word64Type::unsigned_min(old_type) {
            result_from = 0;
        }
        let mut result_to = Word64Type::unsigned_max(new_type);
        if result_to > Word64Type::unsigned_max(old_type) {
            result_to = usize::MAX;
        }
        Word64Type::range_with_from(result_from, result_to, zone)
    }
}

impl<const BITS: usize> WordOperationTyper<BITS> {
    #[inline]
    pub unsafe fn make_range<T: Copy>(t: *const WordType<BITS>) -> pair<T, T>
    where
        WordType<BITS>: SubKind_2 + RangeFrom<T> + RangeTo<T>,
        Self: MakeRange<T>,
    {
        if WordType::<BITS>::is_range(t) {
            return WordType::<BITS>::range::<T>(t);
        }
        <Self as MakeRange<T>>::make_range(WordType::<BITS>::set_elements::<T>(t))
    }

    #[inline]
    pub unsafe fn distance<T: Copy>(range: pair<T, T>) -> T
    where
        Self: Distance<T>,
    {
        <Self as Distance<T>>::distance(range.first, range.second)
    }

    #[inline]
    pub unsafe fn is_wrapping<T: Copy>(range: pair<T, T>) -> bool
    where
        Self: IsWrapping<T>,
    {
        <Self as IsWrapping<T>>::is_wrapping(range.first, range.second)
    }
}

rt::forward!(WordOperationTyper<32> as FromElements<u32, 32>: from_elements(elements: *mut SmallVector<u32, 16>, zone: *mut Zone) -> Word32Type = WordOperationTyper::<32>::from_elements);
rt::forward!(WordOperationTyper<64> as FromElements<usize, 64>: from_elements(elements: *mut SmallVector<usize, 16>, zone: *mut Zone) -> Word64Type = WordOperationTyper::<64>::from_elements);

pub trait MakeRange<T>: Sized {
    unsafe fn make_range(elements: ConstVector<T>) -> pair<T, T>;
}

rt::forward!(WordOperationTyper<32> as MakeRange<u32>: make_range(elements: ConstVector<u32>) -> pair<u32, u32> = WordOperationTyper::<32>::make_range_vector);
rt::forward!(WordOperationTyper<64> as MakeRange<usize>: make_range(elements: ConstVector<usize>) -> pair<usize, usize> = WordOperationTyper::<64>::make_range_vector);

pub trait Distance<T>: Sized {
    unsafe fn distance(from: T, to: T) -> T;
}

rt::forward!(WordOperationTyper<32> as Distance<u32>: distance(from: u32, to: u32) -> u32 = WordOperationTyper::<32>::distance_from);
rt::forward!(WordOperationTyper<64> as Distance<usize>: distance(from: usize, to: usize) -> usize = WordOperationTyper::<64>::distance_from);

pub trait IsWrapping<T>: Sized {
    unsafe fn is_wrapping(from: T, to: T) -> bool;
}

rt::forward!(WordOperationTyper<32> as IsWrapping<u32>: is_wrapping(from: u32, to: u32) -> bool = WordOperationTyper::<32>::is_wrapping_from);
rt::forward!(WordOperationTyper<64> as IsWrapping<usize>: is_wrapping(from: usize, to: usize) -> bool = WordOperationTyper::<64>::is_wrapping_from);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper<const BITS: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper<32> {
    pub const INF: f32 = f32::INFINITY;

    pub const SET_THRESHOLD: i32 = FLOAT_TYPE_MAX_SET_SIZE;

    #[inline]
    pub unsafe fn range(min: f32, max: f32, special_values: u32, zone: *mut Zone) -> Float32Type {
        if min == max {
            return Self::set(
                &mut rt::scoped(vector::<f32, allocator<f32>>::from_initializer_list(initializer_list::of(&[
                    min + 0.0
                ])))
                .0,
                special_values,
                zone,
            );
        }
        Float32Type::range_with_min_u32(min, max, special_values, zone)
    }

    #[inline]
    pub unsafe fn set(
        elements: *mut vector<f32, allocator<f32>>,
        mut special_values: u32,
        zone: *mut Zone,
    ) -> Float32Type {
        if erase_if_f32(elements, |v: f32| isnan(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if_f32(elements, |v: f32| is_minus_zero(v as f64)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort::<vector<f32, allocator<f32>>, __wrap_iter<*mut f32>>(elements);
        vector::<f32, allocator<f32>>::erase_wrap_iter(
            elements,
            __wrap_iter::<*const f32>::from_ptr(unique::<__wrap_iter<*mut f32>>(
                vector::<f32, allocator<f32>>::begin_mut(elements),
                vector::<f32, allocator<f32>>::end_mut(elements),
            )),
            __wrap_iter::<*const f32>::from_ptr(vector::<f32, allocator<f32>>::end_mut(elements)),
        );
        if vector::<f32, allocator<f32>>::empty(elements) {
            return Float32Type::only_special_values::<{ Float32Type::KIND as u8 }>(special_values);
        }
        if vector::<f32, allocator<f32>>::size(elements) > FLOAT_TYPE_MAX_SET_SIZE as usize {
            return Self::range(
                *vector::<f32, allocator<f32>>::front_mut(elements),
                *vector::<f32, allocator<f32>>::back_mut(elements),
                special_values,
                zone,
            );
        }
        Float32Type::set_u32::<f32>(elements, special_values, zone)
    }

    /// Check if the elements in the set are all integers. This ignores special
    /// values (NaN, -0)!
    #[inline]
    pub unsafe fn is_integer_set(t: *const Float32Type) -> bool {
        if !Float32Type::is_set(t) {
            return false;
        }
        let size = Float32Type::set_size(t);
        let mut unused_ipart = 0.0f32;
        let min = Float32Type::set_element(t, 0);
        if modf(min, &raw mut unused_ipart) as f64 != 0.0 {
            return false;
        }
        if min == -Self::INF {
            return false;
        }
        let max = Float32Type::set_element(t, size.wrapping_sub(1));
        if modf(max, &raw mut unused_ipart) as f64 != 0.0 {
            return false;
        }
        if max == Self::INF {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if modf(Float32Type::set_element(t, i), &raw mut unused_ipart) as f64 != 0.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_zeroish(l: *const Float32Type) -> bool {
        Float32Type::has_nan(l) || Float32Type::has_minus_zero(l) || Float32Type::contains(l, 0.0)
    }

    /// Tries to construct the product of two sets where values are generated using
    /// {combine}. Returns Type::invalid() if a set cannot be constructed (e.g.
    /// because the result exceeds the maximal number of set elements).
    #[inline]
    pub unsafe fn product_set(
        l: *const Float32Type,
        r: *const Float32Type,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut function_4<f32, f32, f32>,
    ) -> Type {
        rt::scoped!(vector<f32, allocator<f32>>, results = vector::<f32, allocator<f32>>::new());
        let combine_with_left = {
            let results = &raw mut results;
            move |left: f32| {
                let mut j: i32 = 0;
                while j < Float32Type::set_size(r) {
                    vector::<f32, allocator<f32>>::push_back_move(
                        results,
                        function_4::<f32, f32, f32>::call_2(combine, left, Float32Type::set_element(r, j)),
                    );
                    j += 1;
                }
                if Float32Type::has_minus_zero(r) {
                    vector::<f32, allocator<f32>>::push_back_move(
                        results,
                        function_4::<f32, f32, f32>::call_2(combine, left, -0.0f64 as f32),
                    );
                }
                if Float32Type::has_nan(r) {
                    vector::<f32, allocator<f32>>::push_back_move(
                        results,
                        function_4::<f32, f32, f32>::call_2(combine, left, NAN_V_32),
                    );
                }
            }
        };
        let mut i: i32 = 0;
        while i < Float32Type::set_size(l) {
            combine_with_left(Float32Type::set_element(l, i));
            i += 1;
        }
        if Float32Type::has_minus_zero(l) {
            combine_with_left(-0.0f64 as f32);
        }
        if Float32Type::has_nan(l) {
            combine_with_left(NAN_V_32);
        }
        if erase_if_f32(&raw mut results, |v: f32| isnan(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if_f32(&raw mut results, |v: f32| is_minus_zero(v as f64)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort::<vector<f32, allocator<f32>>, __wrap_iter<*mut f32>>(&raw mut results);
        let it = unique::<__wrap_iter<*mut f32>>(
            vector::<f32, allocator<f32>>::begin_mut(&raw mut results),
            vector::<f32, allocator<f32>>::end_mut(&raw mut results),
        );
        if distance_2::<__wrap_iter<*mut f32>, *mut f32>(vector::<f32, allocator<f32>>::begin_mut(&raw mut results), it)
            > Self::SET_THRESHOLD as isize
        {
            return Type::invalid();
        }
        vector::<f32, allocator<f32>>::erase_wrap_iter(
            &raw mut results,
            __wrap_iter::<*const f32>::from_ptr(it),
            __wrap_iter::<*const f32>::from_ptr(vector::<f32, allocator<f32>>::end_mut(&raw mut results)),
        );
        if vector::<f32, allocator<f32>>::empty(&raw const results) {
            return Float32Type::only_special_values::<{ Float32Type::KIND as u8 }>(special_values).base;
        }
        Self::set(&mut rt::scoped(vector::<f32, allocator<f32>>::new_move(&raw mut results)).0, special_values, zone)
            .base
    }

    #[inline]
    pub unsafe fn add(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = AddClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_4<f32, f32, f32>);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_4::<f32, f32, f32>::construct::<AddClosure<32>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::<f32, 4>::index_mut(&raw mut results, 0) = l_min + r_min;
        *array::<f32, 4>::index_mut(&raw mut results, 1) = l_min + r_max;
        *array::<f32, 4>::index_mut(&raw mut results, 2) = l_max + r_min;
        *array::<f32, 4>::index_mut(&raw mut results, 3) = l_max + r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*array::<f32, 4>::index_mut(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float32Type::only_special_values::<{ Float32Type::KIND as u8 }>(special_values).base;
            }
        }
        let result_min = array_min_f32(&raw const results);
        let result_max = array_max_f32(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn subtract(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
            maybe_minuszero = Float32Type::contains(&raw const r, 0.0);
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = SubtractClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_4<f32, f32, f32>);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_4::<f32, f32, f32>::construct::<SubtractClosure<32>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::<f32, 4>::index_mut(&raw mut results, 0) = l_min - r_min;
        *array::<f32, 4>::index_mut(&raw mut results, 1) = l_min - r_max;
        *array::<f32, 4>::index_mut(&raw mut results, 2) = l_max - r_min;
        *array::<f32, 4>::index_mut(&raw mut results, 3) = l_max - r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*array::<f32, 4>::index_mut(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
            }
        }
        let result_min = array_min_f32(&raw const results);
        let result_max = array_max_f32(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn multiply(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l)
            || Float32Type::has_nan(&raw const r)
            || (Self::is_zeroish(&raw const l)
                && (Float32Type::min(&raw const r) == -Self::INF || Float32Type::max(&raw const r) == Self::INF))
            || (Self::is_zeroish(&raw const r)
                && (Float32Type::min(&raw const l) == -Self::INF || Float32Type::max(&raw const r) == Self::INF));
        // Try to rule out -0.
        let maybe_minuszero = Float32Type::has_minus_zero(&raw const l)
            || Float32Type::has_minus_zero(&raw const r)
            || (Self::is_zeroish(&raw const l) && (Float32Type::min(&raw const r) as f64) < 0.0)
            || (Self::is_zeroish(&raw const r) && (Float32Type::min(&raw const l) as f64) < 0.0);
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MultiplyClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_4<f32, f32, f32>);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_4::<f32, f32, f32>::construct::<MultiplyClosure<32>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::<f32, 4>::index_mut(&raw mut results, 0) = l_min * r_min;
        *array::<f32, 4>::index_mut(&raw mut results, 1) = l_min * r_max;
        *array::<f32, 4>::index_mut(&raw mut results, 2) = l_max * r_min;
        *array::<f32, 4>::index_mut(&raw mut results, 3) = l_max * r_max;
        for i in 0..4i32 {
            if isnan(*array::<f32, 4>::index_mut(&raw mut results, i as usize)) {
                return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
            }
        }
        let mut result_min = array_min_f32(&raw const results);
        let mut result_max = array_max_f32(&raw const results);
        if result_min as f64 <= 0.0 && 0.0 <= result_max as f64 && ((l_min as f64) < 0.0 || (r_min as f64) < 0.0) {
            special_values |= FloatTypeSpecial::MinusZero as u32;
            // Remove -0.
            result_min = (result_min as f64 + 0.0) as f32;
            result_max = (result_max as f64 + 0.0) as f32;
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((l_min == -Self::INF || l_max == Self::INF) && (r_min as f64 <= 0.0 && 0.0 <= r_max as f64))
            || ((r_min == -Self::INF || r_max == Self::INF) && (l_min as f64 <= 0.0 && 0.0 <= l_max as f64))
        {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        let type_ = Self::range(result_min, result_max, special_values, zone);
        type_.base
    }

    #[inline]
    pub unsafe fn divide(l: *const Float32Type, r: *const Float32Type, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if Float32Type::is_only_nan(l) || Float32Type::is_only_nan(r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = DivideClosure::<32> { _empty: 0 };
        if Float32Type::is_set(l) && Float32Type::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_4<f32, f32, f32>);
                function_4::<f32, f32, f32>::construct::<DivideClosure<32>>(t.p(), combine);
                Self::product_set(l, r, 0, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        let pair { first: l_min, second: l_max } = Float32Type::minmax(l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(r);
        let maybe_nan = Float32Type::has_nan(l)
            || Self::is_zeroish(r)
            || ((l_min == -Self::INF || l_max == Self::INF) && (r_min == -Self::INF || r_max == Self::INF));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero =
            (Float32Type::has_minus_zero(l) && r_max > 0.0) || (Float32Type::contains(l, 0.0) && r_min < 0.0);
        // if l can be negative and r can be positive, check if it can happen that
        // the division can produce a minus zero. by dividing a small negative
        // number by a large positive number.
        if !maybe_minuszero && l_min < 0.0 && r_max > 0.0 {
            let closest_neg: f32 = if l_max < 0.0 { l_max } else { -1e-45 };
            maybe_minuszero = is_minus_zero_f32(closest_neg / r_max);
        }
        // Repeat the same for a small positive number and a large negative number.
        if !maybe_minuszero && l_max > 0.0 && r_min < 0.0 {
            let closest_pos: f32 = if l_min > 0.0 { l_min } else { 1e-45 };
            maybe_minuszero = is_minus_zero_f32(closest_pos / r_min);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        let r_all_positive = r_min >= 0.0 && !Float32Type::has_minus_zero(r);
        let r_all_negative = r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if r_min > 0.0 && !Float32Type::has_minus_zero(r) {
                let mut results = rt::room!(array<f32, 4>);
                *array::<f32, 4>::index_mut(&raw mut results, 0) = l_min / r_min;
                *array::<f32, 4>::index_mut(&raw mut results, 1) = l_min / r_max;
                *array::<f32, 4>::index_mut(&raw mut results, 2) = l_max / r_min;
                *array::<f32, 4>::index_mut(&raw mut results, 3) = l_max / r_max;
                for res in rt::values(
                    array::<f32, 4>::begin_mut(&raw mut results).__i,
                    array::<f32, 4>::end_mut(&raw mut results).__i,
                ) {
                    if isnan(res) {
                        return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)
                            .base;
                    }
                }
                let result_min = array_min_f32(&raw const results);
                let result_max = array_max_f32(&raw const results);
                return Self::range(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f32(0.0), special_values, zone).base;
                } else {
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                }
            } else if l_min >= 0.0 && !Float32Type::has_minus_zero(l) {
                if r_all_positive {
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                } else {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f32(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        Float32Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn modulus(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l)
            || Self::is_zeroish(&raw const r)
            || Float32Type::min(&raw const l) == -Self::INF
            || Float32Type::max(&raw const l) == Self::INF;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = Float32Type::min(&raw const l) < 0.0;
        if Float32Type::has_minus_zero(&raw const l) {
            maybe_minuszero = true;
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::is_integer_set(&raw const l) && Self::is_integer_set(&raw const r) {
            let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
            let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
            // l % r is:
            // - never greater than abs(l)
            // - never greater than abs(r) - 1
            let l_abs: f32 = rt::max(math::abs(l_min), math::abs(l_max));
            let mut r_abs: f32 = rt::max(math::abs(r_min), math::abs(r_max));
            // If rhs is 0, we can only produce NaN.
            if r_abs == 0.0 {
                return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
            }
            r_abs -= 1.0;
            let abs: f32 = rt::min(l_abs, r_abs);
            let mut min = 0.0f64 as f32;
            let mut max = 0.0f64 as f32;
            if l_min as f64 >= 0.0 {
                // {l} positive.
                max = abs;
            } else if l_max as f64 <= 0.0 {
                // {l} negative.
                min = (0.0 - abs as f64) as f32;
            } else {
                // {l} positive or negative.
                min = (0.0 - abs as f64) as f32;
                max = abs;
            }
            if min == max {
                return Self::set(
                    &mut rt::scoped(vector::<f32, allocator<f32>>::from_initializer_list(initializer_list::of(&[min])))
                        .0,
                    special_values,
                    zone,
                )
                .base;
            }
            return Self::range(min, max, special_values, zone).base;
        }
        // Otherwise, we give up.
        Float32Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn min(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if Float32Type::has_minus_zero(&raw const l) && !((Float32Type::max(&raw const r) as f64) < 0.0) {
            maybe_minuszero = true;
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) && !((Float32Type::max(&raw const l) as f64) < 0.0) {
            maybe_minuszero = true;
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MinClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_4<f32, f32, f32>);
                function_4::<f32, f32, f32>::construct::<MinClosure<32>>(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let min: f32 = rt::min(l_min, r_min);
        let max: f32 = rt::min(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn max(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if Float32Type::has_minus_zero(&raw const l) && !(Float32Type::min(&raw const r) as f64 > 0.0) {
            maybe_minuszero = true;
            l = Float32Type::least_upper_bound(&raw const l, &Float32Type::constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) && !(Float32Type::min(&raw const l) as f64 > 0.0) {
            maybe_minuszero = true;
            r = Float32Type::least_upper_bound(&raw const r, &Float32Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MaxClosure::<32> { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_4<f32, f32, f32>);
                function_4::<f32, f32, f32>::construct::<MaxClosure<32>>(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float32Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float32Type::minmax(&raw const r);
        let min: f32 = rt::max(l_min, r_min);
        let max: f32 = rt::max(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn power(l: *const Float32Type, r: *const Float32Type, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if Float32Type::is_only_nan(r) {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        // x ** +-0 => 1.
        if Float32Type::is_constant_with_value(r, 0.0) || Float32Type::is_only_minus_zero(r) {
            return Float32Type::constant(1.0).base;
        }
        if Float32Type::is_only_nan(l) {
            // NaN ** 0 => 1.
            if Float32Type::contains(r, 0.0) || Float32Type::has_minus_zero(r) {
                return Float32Type::set_initializer_list(
                    initializer_list::<f32>::of(&[1.0]),
                    FloatTypeSpecial::NaN as u32,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let mut maybe_nan = Float32Type::has_nan(l) || Float32Type::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if Float32Type::contains(r, -Self::INF) || Float32Type::contains(r, Self::INF) {
            if Float32Type::contains(l, 1.0) || Float32Type::contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if (Float32Type::min(l) as f64) < 0.0 && !Self::is_integer_set(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero = (Float32Type::min(l) as f64) < 0.0 || Float32Type::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minus_zero { FloatTypeSpecial::MinusZero as u32 } else { 0 }
            | Float32Type::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = PowerClosure::<32> { _empty: 0 };
        if Float32Type::is_set(l) && Float32Type::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_4<f32, f32, f32>);
                function_4::<f32, f32, f32>::construct::<PowerClosure<32>>(t.p(), combine);
                Self::product_set(l, r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float32Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn less_than(lhs: *const Float32Type, rhs: *const Float32Type, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if Float32Type::is_only_special_values(lhs) {
            if Float32Type::has_minus_zero(lhs) {
                can_be_true = !Float32Type::is_only_special_values(rhs) && Float32Type::max(rhs) as f64 > 0.0;
                can_be_false = Float32Type::min(rhs) as f64 <= 0.0;
            }
        } else if Float32Type::is_only_special_values(rhs) {
            if Float32Type::has_minus_zero(rhs) {
                can_be_true = (Float32Type::min(lhs) as f64) < 0.0;
                can_be_false = Float32Type::max(lhs) as f64 >= 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = Float32Type::min(lhs) < Float32Type::max(rhs);
            can_be_false = Float32Type::max(lhs) >= Float32Type::min(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || Float32Type::has_nan(lhs) || Float32Type::has_nan(rhs);
        if !can_be_true {
            return Word32Type::constant(0).base;
        }
        if !can_be_false {
            return Word32Type::constant(1).base;
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
    }

    #[inline]
    pub unsafe fn less_than_or_equal(lhs: *const Float32Type, rhs: *const Float32Type, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if Float32Type::is_only_special_values(lhs) {
            if Float32Type::has_minus_zero(lhs) {
                can_be_true = (!Float32Type::is_only_special_values(rhs) && Float32Type::max(rhs) as f64 >= 0.0)
                    || Float32Type::has_minus_zero(rhs);
                can_be_false = (Float32Type::min(rhs) as f64) < 0.0;
            }
        } else if Float32Type::is_only_special_values(rhs) {
            if Float32Type::has_minus_zero(rhs) {
                can_be_true = (!Float32Type::is_only_special_values(lhs) && Float32Type::min(lhs) as f64 <= 0.0)
                    || Float32Type::has_minus_zero(lhs);
                can_be_false = Float32Type::max(lhs) as f64 > 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = can_be_true || Float32Type::min(lhs) <= Float32Type::max(rhs);
            can_be_false = can_be_false || Float32Type::max(lhs) > Float32Type::min(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || Float32Type::has_nan(lhs) || Float32Type::has_nan(rhs);
        if !can_be_true {
            return Word32Type::constant(0).base;
        }
        if !can_be_false {
            return Word32Type::constant(1).base;
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
    }
}

impl FloatOperationTyper<64> {
    pub const INF: f64 = f64::INFINITY;

    pub const SET_THRESHOLD: i32 = FLOAT_TYPE_MAX_SET_SIZE;

    #[inline]
    pub unsafe fn range(min: f64, max: f64, special_values: u32, zone: *mut Zone) -> Float64Type {
        if min == max {
            return Self::set(
                &mut rt::scoped(vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[
                    min + 0.0
                ])))
                .0,
                special_values,
                zone,
            );
        }
        Float64Type::range_with_min_u32(min, max, special_values, zone)
    }

    #[inline]
    pub unsafe fn set(
        elements: *mut vector<f64, allocator<f64>>,
        mut special_values: u32,
        zone: *mut Zone,
    ) -> Float64Type {
        if erase_if(elements, |v: f64| isnan_f64(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if(elements, |v: f64| is_minus_zero(v)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort::<vector<f64, allocator<f64>>, __wrap_iter<*mut f64>>(elements);
        vector::<f64, allocator<f64>>::erase_wrap_iter(
            elements,
            __wrap_iter::<*const f64>::from_ptr(unique::<__wrap_iter<*mut f64>>(
                vector::<f64, allocator<f64>>::begin_mut(elements),
                vector::<f64, allocator<f64>>::end_mut(elements),
            )),
            __wrap_iter::<*const f64>::from_ptr(vector::<f64, allocator<f64>>::end_mut(elements)),
        );
        if vector::<f64, allocator<f64>>::empty(elements) {
            return Float64Type::only_special_values::<{ Float64Type::KIND as u8 }>(special_values);
        }
        if vector::<f64, allocator<f64>>::size(elements) > FLOAT_TYPE_MAX_SET_SIZE as usize {
            return Self::range(
                *vector::<f64, allocator<f64>>::front_mut(elements),
                *vector::<f64, allocator<f64>>::back_mut(elements),
                special_values,
                zone,
            );
        }
        Float64Type::set_u32::<f64>(elements, special_values, zone)
    }

    #[inline]
    pub unsafe fn is_integer_set(t: *const Float64Type) -> bool {
        if !Float64Type::is_set(t) {
            return false;
        }
        let size = Float64Type::set_size(t);
        let mut unused_ipart = 0.0f64;
        let min = Float64Type::set_element(t, 0);
        if rt::math::modf(min, &raw mut unused_ipart) != 0.0 {
            return false;
        }
        if min == -Self::INF {
            return false;
        }
        let max = Float64Type::set_element(t, size.wrapping_sub(1));
        if rt::math::modf(max, &raw mut unused_ipart) != 0.0 {
            return false;
        }
        if max == Self::INF {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if rt::math::modf(Float64Type::set_element(t, i), &raw mut unused_ipart) != 0.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_zeroish(l: *const Float64Type) -> bool {
        Float64Type::has_nan(l) || Float64Type::has_minus_zero(l) || Float64Type::contains(l, 0.0)
    }

    #[inline]
    pub unsafe fn product_set(
        l: *const Float64Type,
        r: *const Float64Type,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut function_4<f64, f64, f64>,
    ) -> Type {
        rt::scoped!(vector<f64, allocator<f64>>, results = vector::<f64, allocator<f64>>::new());
        let combine_with_left = {
            let results = &raw mut results;
            move |left: f64| {
                let mut j: i32 = 0;
                while j < Float64Type::set_size(r) {
                    vector::<f64, allocator<f64>>::push_back_move(
                        results,
                        function_4::<f64, f64, f64>::call_2(combine, left, Float64Type::set_element(r, j)),
                    );
                    j += 1;
                }
                if Float64Type::has_minus_zero(r) {
                    vector::<f64, allocator<f64>>::push_back_move(
                        results,
                        function_4::<f64, f64, f64>::call_2(combine, left, -0.0),
                    );
                }
                if Float64Type::has_nan(r) {
                    vector::<f64, allocator<f64>>::push_back_move(
                        results,
                        function_4::<f64, f64, f64>::call_2(combine, left, NAN_V_64),
                    );
                }
            }
        };
        let mut i: i32 = 0;
        while i < Float64Type::set_size(l) {
            combine_with_left(Float64Type::set_element(l, i));
            i += 1;
        }
        if Float64Type::has_minus_zero(l) {
            combine_with_left(-0.0);
        }
        if Float64Type::has_nan(l) {
            combine_with_left(NAN_V_64);
        }
        if erase_if(&raw mut results, |v: f64| isnan_f64(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if(&raw mut results, |v: f64| is_minus_zero(v)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort::<vector<f64, allocator<f64>>, __wrap_iter<*mut f64>>(&raw mut results);
        let it = unique::<__wrap_iter<*mut f64>>(
            vector::<f64, allocator<f64>>::begin_mut(&raw mut results),
            vector::<f64, allocator<f64>>::end_mut(&raw mut results),
        );
        if distance_2::<__wrap_iter<*mut f64>, *mut f64>(vector::<f64, allocator<f64>>::begin_mut(&raw mut results), it)
            > Self::SET_THRESHOLD as isize
        {
            return Type::invalid();
        }
        vector::<f64, allocator<f64>>::erase_wrap_iter(
            &raw mut results,
            __wrap_iter::<*const f64>::from_ptr(it),
            __wrap_iter::<*const f64>::from_ptr(vector::<f64, allocator<f64>>::end_mut(&raw mut results)),
        );
        if vector::<f64, allocator<f64>>::empty(&raw const results) {
            return Float64Type::only_special_values::<{ Float64Type::KIND as u8 }>(special_values).base;
        }
        Self::set(&mut rt::scoped(vector::<f64, allocator<f64>>::new_move(&raw mut results)).0, special_values, zone)
            .base
    }

    #[inline]
    pub unsafe fn add(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = AddClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_4<f64, f64, f64>);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_4::<f64, f64, f64>::construct::<AddClosure<64>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::<f64, 4>::index_mut(&raw mut results, 0) = l_min + r_min;
        *array::<f64, 4>::index_mut(&raw mut results, 1) = l_min + r_max;
        *array::<f64, 4>::index_mut(&raw mut results, 2) = l_max + r_min;
        *array::<f64, 4>::index_mut(&raw mut results, 3) = l_max + r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*array::<f64, 4>::index_mut(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float64Type::only_special_values::<{ Float64Type::KIND as u8 }>(special_values).base;
            }
        }
        let result_min = array_min_f64(&raw const results);
        let result_max = array_max_f64(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn subtract(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
            maybe_minuszero = Float64Type::contains(&raw const r, 0.0);
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = SubtractClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_4<f64, f64, f64>);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_4::<f64, f64, f64>::construct::<SubtractClosure<64>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::<f64, 4>::index_mut(&raw mut results, 0) = l_min - r_min;
        *array::<f64, 4>::index_mut(&raw mut results, 1) = l_min - r_max;
        *array::<f64, 4>::index_mut(&raw mut results, 2) = l_max - r_min;
        *array::<f64, 4>::index_mut(&raw mut results, 3) = l_max - r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*array::<f64, 4>::index_mut(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
            }
        }
        let result_min = array_min_f64(&raw const results);
        let result_max = array_max_f64(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn multiply(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l)
            || Float64Type::has_nan(&raw const r)
            || (Self::is_zeroish(&raw const l)
                && (Float64Type::min(&raw const r) == -Self::INF || Float64Type::max(&raw const r) == Self::INF))
            || (Self::is_zeroish(&raw const r)
                && (Float64Type::min(&raw const l) == -Self::INF || Float64Type::max(&raw const r) == Self::INF));
        // Try to rule out -0.
        let maybe_minuszero = Float64Type::has_minus_zero(&raw const l)
            || Float64Type::has_minus_zero(&raw const r)
            || (Self::is_zeroish(&raw const l) && Float64Type::min(&raw const r) < 0.0)
            || (Self::is_zeroish(&raw const r) && Float64Type::min(&raw const l) < 0.0);
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MultiplyClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_4<f64, f64, f64>);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_4::<f64, f64, f64>::construct::<MultiplyClosure<64>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::<f64, 4>::index_mut(&raw mut results, 0) = l_min * r_min;
        *array::<f64, 4>::index_mut(&raw mut results, 1) = l_min * r_max;
        *array::<f64, 4>::index_mut(&raw mut results, 2) = l_max * r_min;
        *array::<f64, 4>::index_mut(&raw mut results, 3) = l_max * r_max;
        for i in 0..4i32 {
            if isnan_f64(*array::<f64, 4>::index_mut(&raw mut results, i as usize)) {
                return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
            }
        }
        let mut result_min = array_min_f64(&raw const results);
        let mut result_max = array_max_f64(&raw const results);
        if result_min <= 0.0 && 0.0 <= result_max && (l_min < 0.0 || r_min < 0.0) {
            special_values |= FloatTypeSpecial::MinusZero as u32;
            // Remove -0.
            result_min += 0.0;
            result_max += 0.0;
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((l_min == -Self::INF || l_max == Self::INF) && (r_min <= 0.0 && 0.0 <= r_max))
            || ((r_min == -Self::INF || r_max == Self::INF) && (l_min <= 0.0 && 0.0 <= l_max))
        {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        let type_ = Self::range(result_min, result_max, special_values, zone);
        type_.base
    }

    #[inline]
    pub unsafe fn divide(l: *const Float64Type, r: *const Float64Type, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if Float64Type::is_only_nan(l) || Float64Type::is_only_nan(r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = DivideClosure::<64> { _empty: 0 };
        if Float64Type::is_set(l) && Float64Type::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_4<f64, f64, f64>);
                function_4::<f64, f64, f64>::construct::<DivideClosure<64>>(t.p(), combine);
                Self::product_set(l, r, 0, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        let pair { first: l_min, second: l_max } = Float64Type::minmax(l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(r);
        let maybe_nan = Float64Type::has_nan(l)
            || Self::is_zeroish(r)
            || ((l_min == -Self::INF || l_max == Self::INF) && (r_min == -Self::INF || r_max == Self::INF));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero =
            (Float64Type::has_minus_zero(l) && r_max > 0.0) || (Float64Type::contains(l, 0.0) && r_min < 0.0);
        // if l can be negative and r can be positive, check if it can happen that
        // the division can produce a minus zero. by dividing a small negative
        // number by a large positive number.
        if !maybe_minuszero && l_min < 0.0 && r_max > 0.0 {
            let closest_neg: f64 = if l_max < 0.0 { l_max } else { -5e-324 };
            maybe_minuszero = is_minus_zero_f64(closest_neg / r_max);
        }
        // Repeat the same for a small positive number and a large negative number.
        if !maybe_minuszero && l_max > 0.0 && r_min < 0.0 {
            let closest_pos: f64 = if l_min > 0.0 { l_min } else { 5e-324 };
            maybe_minuszero = is_minus_zero_f64(closest_pos / r_min);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        let r_all_positive = r_min >= 0.0 && !Float64Type::has_minus_zero(r);
        let r_all_negative = r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if r_min > 0.0 && !Float64Type::has_minus_zero(r) {
                let mut results = rt::room!(array<f64, 4>);
                *array::<f64, 4>::index_mut(&raw mut results, 0) = l_min / r_min;
                *array::<f64, 4>::index_mut(&raw mut results, 1) = l_min / r_max;
                *array::<f64, 4>::index_mut(&raw mut results, 2) = l_max / r_min;
                *array::<f64, 4>::index_mut(&raw mut results, 3) = l_max / r_max;
                for res in rt::values(
                    array::<f64, 4>::begin_mut(&raw mut results).__i,
                    array::<f64, 4>::end_mut(&raw mut results).__i,
                ) {
                    if isnan_f64(res) {
                        return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)
                            .base;
                    }
                }
                let result_min = array_min_f64(&raw const results);
                let result_max = array_max_f64(&raw const results);
                return Self::range(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f64(0.0), special_values, zone).base;
                } else {
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                }
            } else if l_min >= 0.0 && !Float64Type::has_minus_zero(l) {
                if r_all_positive {
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                } else {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f64(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        Float64Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn modulus(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l)
            || Self::is_zeroish(&raw const r)
            || Float64Type::min(&raw const l) == -Self::INF
            || Float64Type::max(&raw const l) == Self::INF;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = Float64Type::min(&raw const l) < 0.0;
        if Float64Type::has_minus_zero(&raw const l) {
            maybe_minuszero = true;
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::is_integer_set(&raw const l) && Self::is_integer_set(&raw const r) {
            let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
            let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
            // l % r is:
            // - never greater than abs(l)
            // - never greater than abs(r) - 1
            let l_abs: f64 = rt::max(abs_f64(l_min), abs_f64(l_max));
            let mut r_abs: f64 = rt::max(abs_f64(r_min), abs_f64(r_max));
            // If rhs is 0, we can only produce NaN.
            if r_abs == 0.0 {
                return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
            }
            r_abs -= 1.0;
            let abs: f64 = rt::min(l_abs, r_abs);
            let mut min: f64 = 0.0;
            let mut max: f64 = 0.0;
            if l_min >= 0.0 {
                // {l} positive.
                max = abs;
            } else if l_max <= 0.0 {
                // {l} negative.
                min = 0.0 - abs;
            } else {
                // {l} positive or negative.
                min = 0.0 - abs;
                max = abs;
            }
            if min == max {
                return Self::set(
                    &mut rt::scoped(vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[min])))
                        .0,
                    special_values,
                    zone,
                )
                .base;
            }
            return Self::range(min, max, special_values, zone).base;
        }
        // Otherwise, we give up.
        Float64Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn min(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if Float64Type::has_minus_zero(&raw const l) && !(Float64Type::max(&raw const r) < 0.0) {
            maybe_minuszero = true;
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) && !(Float64Type::max(&raw const l) < 0.0) {
            maybe_minuszero = true;
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MinClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_4<f64, f64, f64>);
                function_4::<f64, f64, f64>::construct::<MinClosure<64>>(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let min: f64 = rt::min(l_min, r_min);
        let max: f64 = rt::min(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn max(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if Float64Type::has_minus_zero(&raw const l) && !(Float64Type::min(&raw const r) > 0.0) {
            maybe_minuszero = true;
            l = Float64Type::least_upper_bound(&raw const l, &Float64Type::constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) && !(Float64Type::min(&raw const l) > 0.0) {
            maybe_minuszero = true;
            r = Float64Type::least_upper_bound(&raw const r, &Float64Type::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MaxClosure::<64> { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_4<f64, f64, f64>);
                function_4::<f64, f64, f64>::construct::<MaxClosure<64>>(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = Float64Type::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = Float64Type::minmax(&raw const r);
        let min: f64 = rt::max(l_min, r_min);
        let max: f64 = rt::max(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn power(l: *const Float64Type, r: *const Float64Type, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if Float64Type::is_only_nan(r) {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        // x ** +-0 => 1.
        if Float64Type::is_constant_with_value(r, 0.0) || Float64Type::is_only_minus_zero(r) {
            return Float64Type::constant(1.0).base;
        }
        if Float64Type::is_only_nan(l) {
            // NaN ** 0 => 1.
            if Float64Type::contains(r, 0.0) || Float64Type::has_minus_zero(r) {
                return Float64Type::set_initializer_list(
                    initializer_list::<f64>::of(&[1.0]),
                    FloatTypeSpecial::NaN as u32,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let mut maybe_nan = Float64Type::has_nan(l) || Float64Type::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if Float64Type::contains(r, -Self::INF) || Float64Type::contains(r, Self::INF) {
            if Float64Type::contains(l, 1.0) || Float64Type::contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if Float64Type::min(l) < 0.0 && !Self::is_integer_set(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero = Float64Type::min(l) < 0.0 || Float64Type::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minus_zero { FloatTypeSpecial::MinusZero as u32 } else { 0 }
            | Float64Type::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = PowerClosure::<64> { _empty: 0 };
        if Float64Type::is_set(l) && Float64Type::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_4<f64, f64, f64>);
                function_4::<f64, f64, f64>::construct::<PowerClosure<64>>(t.p(), combine);
                Self::product_set(l, r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float64Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn less_than(lhs: *const Float64Type, rhs: *const Float64Type, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if Float64Type::is_only_special_values(lhs) {
            if Float64Type::has_minus_zero(lhs) {
                can_be_true = !Float64Type::is_only_special_values(rhs) && Float64Type::max(rhs) > 0.0;
                can_be_false = Float64Type::min(rhs) <= 0.0;
            }
        } else if Float64Type::is_only_special_values(rhs) {
            if Float64Type::has_minus_zero(rhs) {
                can_be_true = Float64Type::min(lhs) < 0.0;
                can_be_false = Float64Type::max(lhs) >= 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = Float64Type::min(lhs) < Float64Type::max(rhs);
            can_be_false = Float64Type::max(lhs) >= Float64Type::min(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || Float64Type::has_nan(lhs) || Float64Type::has_nan(rhs);
        if !can_be_true {
            return Word32Type::constant(0).base;
        }
        if !can_be_false {
            return Word32Type::constant(1).base;
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
    }

    #[inline]
    pub unsafe fn less_than_or_equal(lhs: *const Float64Type, rhs: *const Float64Type, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if Float64Type::is_only_special_values(lhs) {
            if Float64Type::has_minus_zero(lhs) {
                can_be_true = (!Float64Type::is_only_special_values(rhs) && Float64Type::max(rhs) >= 0.0)
                    || Float64Type::has_minus_zero(rhs);
                can_be_false = Float64Type::min(rhs) < 0.0;
            }
        } else if Float64Type::is_only_special_values(rhs) {
            if Float64Type::has_minus_zero(rhs) {
                can_be_true = (!Float64Type::is_only_special_values(lhs) && Float64Type::min(lhs) <= 0.0)
                    || Float64Type::has_minus_zero(lhs);
                can_be_false = Float64Type::max(lhs) > 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = can_be_true || Float64Type::min(lhs) <= Float64Type::max(rhs);
            can_be_false = can_be_false || Float64Type::max(lhs) > Float64Type::min(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || Float64Type::has_nan(lhs) || Float64Type::has_nan(rhs);
        if !can_be_true {
            return Word32Type::constant(0).base;
        }
        if !can_be_false {
            return Word32Type::constant(1).base;
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
    }

    /// Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    /// restricted when the comparison is true. When the comparison is true, we
    /// learn: lhs cannot be >= rhs.max and rhs cannot be <= lhs.min and neither
    /// can be NaN.
    #[inline]
    pub unsafe fn restriction_for_less_than_true(
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        // If either side is only NaN, this comparison can never be true.
        if Float64Type::is_only_nan(lhs) || Float64Type::is_only_nan(rhs) {
            return pair::with_u1_6(&mut Type::none(), &mut Type::none());
        }
        rt::local!(restrict_lhs = Type::construct());
        if Float64Type::max(rhs) == -Self::INF {
            // There is no value for lhs that could make (lhs < -inf) true.
            *restrict_lhs = Type::none();
        } else {
            let max = next_smaller_f64(Float64Type::max(rhs));
            let sv = if max >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_lhs = Float64Type::range_with_min_u32(-Self::INF, max, sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if Float64Type::min(lhs) == Self::INF {
            // There is no value for rhs that could make (inf < rhs) true.
            *restrict_rhs = Type::none();
        } else {
            let min = next_larger(Float64Type::min(lhs));
            let sv = if min <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_rhs = Float64Type::range_with_min_u32(min, Self::INF, sv, zone).base;
        }
        pair::with_u1_6(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    /// restricted when the comparison is false. When the comparison is false, we
    /// learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn restriction_for_less_than_false(
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if Float64Type::has_nan(rhs) {
            *restrict_lhs = Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else {
            let lhs_sv = FloatTypeSpecial::NaN as u32
                | if Float64Type::min(rhs) <= 0.0 {
                    FloatTypeSpecial::MinusZero
                } else {
                    FloatTypeSpecial::NoSpecialValues
                } as u32;
            *restrict_lhs = Float64Type::range_with_min_u32(Float64Type::min(rhs), Self::INF, lhs_sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if Float64Type::has_nan(lhs) {
            *restrict_rhs = Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else {
            let rhs_sv = FloatTypeSpecial::NaN as u32
                | if Float64Type::max(lhs) >= 0.0 {
                    FloatTypeSpecial::MinusZero
                } else {
                    FloatTypeSpecial::NoSpecialValues
                } as u32;
            *restrict_rhs = Float64Type::range_with_min_u32(-Self::INF, Float64Type::max(lhs), rhs_sv, zone).base;
        }
        pair::with_u1_6(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    /// be restricted when the comparison is true. When the comparison is true, we
    /// learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min and neither can
    /// be NaN.
    #[inline]
    pub unsafe fn restriction_for_less_than_or_equal_true(
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        // If either side is only NaN, this comparison can never be true.
        if Float64Type::is_only_nan(lhs) || Float64Type::is_only_nan(rhs) {
            return pair::with_u1_6(&mut Type::none(), &mut Type::none());
        }
        let lhs_sv =
            if Float64Type::max(rhs) >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues }
                as u32;
        let rhs_sv =
            if Float64Type::min(lhs) <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues }
                as u32;
        pair::<Type, Type>::with_u1_float64_type(
            &mut Float64Type::range_with_min_u32(-Self::INF, Float64Type::max(rhs), lhs_sv, zone),
            &mut Float64Type::range_with_min_u32(Float64Type::min(lhs), Self::INF, rhs_sv, zone),
        )
    }

    /// Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    /// be restricted when the comparison is false. When the comparison is false,
    /// we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn restriction_for_less_than_or_equal_false(
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if Float64Type::has_nan(rhs) {
            *restrict_lhs = Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else if Float64Type::min(rhs) == Self::INF {
            // The only value for lhs that could make (lhs <= inf) false is NaN.
            *restrict_lhs = Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        } else {
            let min = next_larger(Float64Type::min(rhs));
            let sv = FloatTypeSpecial::NaN as u32
                | if min <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_lhs = Float64Type::range_with_min_u32(min, Self::INF, sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if Float64Type::has_nan(lhs) {
            *restrict_rhs = Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else if Float64Type::max(lhs) == -Self::INF {
            // The only value for rhs that could make (-inf <= rhs) false is NaN.
            *restrict_rhs = Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        } else {
            let max = next_smaller_f64(Float64Type::max(lhs));
            let sv = FloatTypeSpecial::NaN as u32
                | if max >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_rhs = Float64Type::range_with_min_u32(-Self::INF, max, sv, zone).base;
        }
        pair::with_u1_6(restrict_lhs, restrict_rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddClosure<const BITS: usize> {
    pub _empty: u8,
}

impl AddClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a + b }
}

impl AddClosure<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a + b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractClosure<const BITS: usize> {
    pub _empty: u8,
}

impl SubtractClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a - b }
}

impl SubtractClosure<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a - b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyClosure<const BITS: usize> {
    pub _empty: u8,
}

impl MultiplyClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a * b }
}

impl MultiplyClosure<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a * b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideClosure<const BITS: usize> {
    pub _empty: u8,
}

impl DivideClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 {
        if !isfinite(a) && !isfinite(b) {
            return NAN_V_32;
        }
        if is_minus_zero(b as f64) {
            // +-0 / -0 ==> NaN
            if a == 0.0 || isnan(a) {
                return NAN_V_32;
            }
            return if a > 0.0 { -FloatOperationTyper::<32>::INF } else { FloatOperationTyper::<32>::INF };
        }
        if b == 0.0 {
            // +-0 / 0 ==> NaN
            if a == 0.0 || isnan(a) {
                return NAN_V_32;
            }
            return if a > 0.0 { FloatOperationTyper::<32>::INF } else { -FloatOperationTyper::<32>::INF };
        }
        a / b
    }
}

impl DivideClosure<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 {
        if !isfinite_f64(a) && !isfinite_f64(b) {
            return NAN_V_64;
        }
        if is_minus_zero(b) {
            // +-0 / -0 ==> NaN
            if a == 0.0 || isnan_f64(a) {
                return NAN_V_64;
            }
            return if a > 0.0 { -FloatOperationTyper::<64>::INF } else { FloatOperationTyper::<64>::INF };
        }
        if b == 0.0 {
            // +-0 / 0 ==> NaN
            if a == 0.0 || isnan_f64(a) {
                return NAN_V_64;
            }
            return if a > 0.0 { FloatOperationTyper::<64>::INF } else { -FloatOperationTyper::<64>::INF };
        }
        a / b
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinClosure<const BITS: usize> {
    pub _empty: u8,
}

impl MinClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { rt::min(a, b) }
}

impl MinClosure<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { rt::min(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxClosure<const BITS: usize> {
    pub _empty: u8,
}

impl MaxClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { rt::max(a, b) }
}

impl MaxClosure<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { rt::max(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PowerClosure<const BITS: usize> {
    pub _empty: u8,
}

impl PowerClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { pow(a as f64, b as f64) as f32 }
}

impl PowerClosure<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { pow(a, b) }
}

impl<const BITS: usize> FloatOperationTyper<BITS> {
    #[inline]
    pub unsafe fn atan2(l: *const FloatType<BITS>, r: *const FloatType<BITS>, zone: *mut Zone) -> Type
    where
        FloatType<BITS>: Any,
    {
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        <FloatType<BITS> as Any>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
    }
}

rt::forward!(AddClosure<32> as CallWithContext<f32, f32, f32>: call(this: *const Self, a: f32, b: f32) -> f32 = AddClosure::<32>::call);
rt::forward!(AddClosure<64> as CallWithContext<f64, f64, f64>: call(this: *const Self, a: f64, b: f64) -> f64 = AddClosure::<64>::call);
rt::forward!(SubtractClosure<32> as CallWithContext<f32, f32, f32>: call(this: *const Self, a: f32, b: f32) -> f32 = SubtractClosure::<32>::call);
rt::forward!(SubtractClosure<64> as CallWithContext<f64, f64, f64>: call(this: *const Self, a: f64, b: f64) -> f64 = SubtractClosure::<64>::call);
rt::forward!(MultiplyClosure<32> as CallWithContext<f32, f32, f32>: call(this: *const Self, a: f32, b: f32) -> f32 = MultiplyClosure::<32>::call);
rt::forward!(MultiplyClosure<64> as CallWithContext<f64, f64, f64>: call(this: *const Self, a: f64, b: f64) -> f64 = MultiplyClosure::<64>::call);
rt::forward!(DivideClosure<32> as CallWithContext<f32, f32, f32>: call(this: *const Self, a: f32, b: f32) -> f32 = DivideClosure::<32>::call);
rt::forward!(DivideClosure<64> as CallWithContext<f64, f64, f64>: call(this: *const Self, a: f64, b: f64) -> f64 = DivideClosure::<64>::call);
rt::forward!(MinClosure<32> as CallWithContext<f32, f32, f32>: call(this: *const Self, a: f32, b: f32) -> f32 = MinClosure::<32>::call);
rt::forward!(MinClosure<64> as CallWithContext<f64, f64, f64>: call(this: *const Self, a: f64, b: f64) -> f64 = MinClosure::<64>::call);
rt::forward!(MaxClosure<32> as CallWithContext<f32, f32, f32>: call(this: *const Self, a: f32, b: f32) -> f32 = MaxClosure::<32>::call);
rt::forward!(MaxClosure<64> as CallWithContext<f64, f64, f64>: call(this: *const Self, a: f64, b: f64) -> f64 = MaxClosure::<64>::call);
rt::forward!(PowerClosure<32> as CallWithContext<f32, f32, f32>: call(this: *const Self, a: f32, b: f32) -> f32 = PowerClosure::<32>::call);
rt::forward!(PowerClosure<64> as CallWithContext<f64, f64, f64>: call(this: *const Self, a: f64, b: f64) -> f64 = PowerClosure::<64>::call);

pub trait Any: Sized {
    unsafe fn any(special_values: u32) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchRefinements {
    pub type_getter: function_3<*mut OpIndex, Type>,
    pub type_refiner: function_5<*const __policy_storage, *mut OpIndex, *const Type>,
}

impl BranchRefinements {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_getter: *mut function_3<*mut OpIndex, Type>,
        type_refiner: *mut function_5<*const __policy_storage, *mut OpIndex, *const Type>,
    ) {
        (*this).type_getter = function_3::<*mut OpIndex, Type>::new_copy(type_getter);
        (*this).type_refiner = function_5::<*const __policy_storage, *mut OpIndex, *const Type>::new_copy(type_refiner);
    }

    #[inline]
    pub unsafe fn refine_word32_type(
        this: *mut Self,
        type_: *const Type,
        refinement: *const Type,
        zone: *mut Zone,
    ) -> Type {
        // If refinement is Type::None(), the operation/branch is unreachable.
        if Type::is_none(refinement) {
            return Type::none();
        }
        // Turboshaft allows implicit trunction of Word64 values to Word32. When
        // an operation on Word32 representation computes a refinement type,
        // this is going to be a Type::word32() even if the actual {type} was
        // Word64 before truncation. To correctly refine this type, we need to
        // extend the {refinement} to Word64 such that it reflects the
        // corresponding values in the original type (before truncation) before
        // we intersect.
        if Type::is_word64(type_) {
            return Word64Type::intersect(
                Type::as_word64(type_),
                &Typer::extend_word32_to_word64(Type::as_word32(refinement), zone),
                ResolutionMode::OverApproximate,
                zone,
            );
        }
        // We limit the values of {type} to those in {refinement}.
        Word32Type::intersect(
            Type::as_word32(type_),
            Type::as_word32(refinement),
            ResolutionMode::OverApproximate,
            zone,
        )
    }
}

impl rt::Destroy for BranchRefinements {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchRefinements) { BranchRefinements::destroy(this) }
}

impl Typer {
    #[inline]
    pub unsafe fn type_for_representation(rep: RegisterRepresentation) -> Type {
        match rep.value() {
            RegisterRepresentationEnum::Word32 => Word32Type::any().base,
            RegisterRepresentationEnum::Word64 => Word64Type::any().base,
            RegisterRepresentationEnum::Float32 => {
                Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
            }
            RegisterRepresentationEnum::Float64 => {
                Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
            }
            RegisterRepresentationEnum::Tagged
            | RegisterRepresentationEnum::Compressed
            | RegisterRepresentationEnum::Simd128
            | RegisterRepresentationEnum::Simd256 => {
                // TODO(nicohartmann@): Support these representations.
                Type::any()
            }
        }
    }

    #[inline]
    pub unsafe fn type_for_representation_vector(reps: ConstVector<RegisterRepresentation>, zone: *mut Zone) -> Type {
        if reps.size() == 1 {
            return Self::type_for_representation(*reps.index(0));
        }
        rt::object!(SmallVector<Type, 4>, tuple_types = <SmallVector<Type, 4>>::construct::<{ INLINE_SIZE_4 }>());
        for rep in rt::values(reps.begin(), reps.end()) {
            <SmallVector<Type, 4>>::push_back(tuple_types, Self::type_for_representation(rep));
        }
        TupleType::tuple(vector_of::<SmallVector<Type, 4>, Type>(tuple_types), zone).base
    }

    #[inline]
    pub unsafe fn type_constant(kind: ConstantOpKind, mut value: ConstantOpStorage) -> Type {
        match kind {
            ConstantOpKind::Float32 => {
                if Float32::is_nan(value.float32()) {
                    return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
                }
                if is_minus_zero(Float32::get_scalar(value.float32()) as f64) {
                    return Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>().base;
                }
                Float32Type::constant(Float32::get_scalar(value.float32())).base
            }
            ConstantOpKind::Float64 => {
                if Float64::is_nan(value.float64()) {
                    return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
                }
                if is_minus_zero(Float64::get_scalar(value.float64())) {
                    return Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>().base;
                }
                Float64Type::constant(Float64::get_scalar(value.float64())).base
            }
            ConstantOpKind::Word32 => Word32Type::constant(value.integral as u32).base,
            ConstantOpKind::Word64 => Word64Type::constant(value.integral).base,
            _ => {
                // TODO(nicohartmann@): Support remaining {kind}s.
                Type::any()
            }
        }
    }

    #[inline]
    pub unsafe fn type_projection(input: *const Type, idx: u16) -> Type {
        if Type::is_none(input) {
            return Type::none();
        }
        if !Type::is_tuple(input) {
            return Type::any();
        }
        let tuple = Type::as_tuple(input);
        *TupleType::element(tuple, idx as i32)
    }

    #[inline]
    pub unsafe fn type_word_binop(
        left_type: Type,
        right_type: Type,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
        zone: *mut Zone,
    ) -> Type {
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            match kind {
                WordBinopOpKind::Add => Self::type_word32_add(&raw const left_type, &raw const right_type, zone),
                WordBinopOpKind::Sub => Self::type_word32_sub(&raw const left_type, &raw const right_type, zone),
                _ => {
                    // TODO(nicohartmann@): Support remaining {kind}s.
                    Word32Type::any().base
                }
            }
        } else {
            match kind {
                WordBinopOpKind::Add => Self::type_word64_add(&raw const left_type, &raw const right_type, zone),
                WordBinopOpKind::Sub => Self::type_word64_sub(&raw const left_type, &raw const right_type, zone),
                _ => {
                    // TODO(nicohartmann@): Support remaining {kind}s.
                    Word64Type::any().base
                }
            }
        }
    }

    #[inline]
    pub unsafe fn type_word32_add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        let l = Self::truncate_word32_input(lhs, true, zone);
        let r = Self::truncate_word32_input(rhs, true, zone);
        WordOperationTyper::<32>::add(&raw const l, &raw const r, zone).base
    }

    #[inline]
    pub unsafe fn type_word32_sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        let l = Self::truncate_word32_input(lhs, true, zone);
        let r = Self::truncate_word32_input(rhs, true, zone);
        WordOperationTyper::<32>::subtract(&raw const l, &raw const r, zone).base
    }

    #[inline]
    pub unsafe fn type_word64_add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Word64) || !Self::input_is(rhs, TypeKind::Word64) {
            return Word64Type::any().base;
        }
        let l = Type::as_word64(lhs);
        let r = Type::as_word64(rhs);
        WordOperationTyper::<64>::add(l, r, zone).base
    }

    #[inline]
    pub unsafe fn type_word64_sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Word64) || !Self::input_is(rhs, TypeKind::Word64) {
            return Word64Type::any().base;
        }
        let l = Type::as_word64(lhs);
        let r = Type::as_word64(rhs);
        WordOperationTyper::<64>::subtract(l, r, zone).base
    }

    #[inline]
    pub unsafe fn type_float_binop(
        left_type: Type,
        right_type: Type,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
        zone: *mut Zone,
    ) -> Type {
        if eq(rep.base.base, FloatRepresentation::float32().base.base) {
            match kind {
                FloatBinopOpKind::Add => Self::type_float32_add(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Sub => Self::type_float32_sub(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Mul => Self::type_float32_mul(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Div => Self::type_float32_div(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Mod => Self::type_float32_mod(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Min => Self::type_float32_min(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Max => Self::type_float32_max(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Power => Self::type_float32_power(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Atan2 => Self::type_float32_atan2(&raw const left_type, &raw const right_type, zone),
            }
        } else {
            match kind {
                FloatBinopOpKind::Add => Self::type_float64_add(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Sub => Self::type_float64_sub(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Mul => Self::type_float64_mul(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Div => Self::type_float64_div(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Mod => Self::type_float64_mod(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Min => Self::type_float64_min(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Max => Self::type_float64_max(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Power => Self::type_float64_power(&raw const left_type, &raw const right_type, zone),
                FloatBinopOpKind::Atan2 => Self::type_float64_atan2(&raw const left_type, &raw const right_type, zone),
            }
        }
    }

    /// Float32 operations
    #[inline]
    pub unsafe fn type_float32_add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        // Float32 operations
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::add(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::subtract(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_mul(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::multiply(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_div(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::divide(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_mod(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::modulus(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_min(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::min(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_max(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::max(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_power(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::power(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_atan2(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float32(lhs);
        let r = Type::as_float32(rhs);
        FloatOperationTyper::<32>::atan2(l, r, zone)
    }

    /// Float64 operations
    #[inline]
    pub unsafe fn type_float64_add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        // Float64 operations
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::add(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::subtract(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_mul(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::multiply(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_div(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::divide(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_mod(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::modulus(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_min(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::min(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_max(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::max(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_power(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::power(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_atan2(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = Type::as_float64(lhs);
        let r = Type::as_float64(rhs);
        FloatOperationTyper::<64>::atan2(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_overflow_checked_binop(
        left_type: *const Type,
        right_type: *const Type,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
        zone: *mut Zone,
    ) -> Type {
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            match kind {
                OverflowCheckedBinopOpKind::SignedAdd => {
                    Self::type_word32_overflow_checked_add(left_type, right_type, zone)
                }
                OverflowCheckedBinopOpKind::SignedSub | OverflowCheckedBinopOpKind::SignedMul => {
                    // TODO(nicohartmann@): Support these.
                    TupleType::tuple_type(
                        &Word32Type::any().base,
                        &Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base,
                        zone,
                    )
                    .base
                }
            }
        } else {
            match kind {
                OverflowCheckedBinopOpKind::SignedAdd
                | OverflowCheckedBinopOpKind::SignedSub
                | OverflowCheckedBinopOpKind::SignedMul => {
                    // TODO(nicohartmann@): Support these.
                    TupleType::tuple_type(
                        &Word64Type::any().base,
                        &Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base,
                        zone,
                    )
                    .base
                }
            }
        }
    }

    #[inline]
    pub unsafe fn type_word32_overflow_checked_add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        let l = Self::truncate_word32_input(lhs, true, zone);
        let r = Self::truncate_word32_input(rhs, true, zone);
        let value = WordOperationTyper::<32>::add(&raw const l, &raw const r, zone);
        // We check for signed overflow and if the topmost bits of both opperands
        // are 0, we know that the result cannot overflow.
        if (0xC0000000 & Word32Type::unsigned_max(&raw const l)) == 0
            && (0xC0000000 & Word32Type::unsigned_max(&raw const r)) == 0
        {
            // Cannot overflow.
            return TupleType::tuple_type(&raw const value.base, &Word32Type::constant(0).base, zone).base;
        }
        // Special case for two constant inputs to figure out the overflow.
        if Word32Type::is_constant(&raw const l) && Word32Type::is_constant(&raw const r) {
            let msb_mask: u32 = 0x80000000;
            let l_msb = *optional::<u32>::deref_move(&mut Word32Type::try_get_constant(&raw const l)) & msb_mask;
            let r_msb = *optional::<u32>::deref_move(&mut Word32Type::try_get_constant(&raw const r)) & msb_mask;
            if l_msb != r_msb {
                // Different sign bits can never lead to an overflow.
                return TupleType::tuple_type(&raw const value.base, &Word32Type::constant(0).base, zone).base;
            }
            let value_msb =
                *optional::<u32>::deref_move(&mut Word32Type::try_get_constant(&raw const value)) & msb_mask;
            let overflow = if value_msb == l_msb { 0i32 } else { 1i32 } as u32;
            return TupleType::tuple_type(&raw const value.base, &Word32Type::constant(overflow).base, zone).base;
        }
        // Otherwise we accept some imprecision.
        TupleType::tuple_type(
            &raw const value.base,
            &Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base,
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn type_comparison(
        lhs: *const Type,
        rhs: *const Type,
        rep: RegisterRepresentation,
        kind: ComparisonOpKind,
        zone: *mut Zone,
    ) -> Type {
        match rep.value() {
            RegisterRepresentationEnum::Word32 => Self::type_word32_comparison(lhs, rhs, kind, zone),
            RegisterRepresentationEnum::Word64 => Self::type_word64_comparison(lhs, rhs, kind, zone),
            RegisterRepresentationEnum::Float32 => Self::type_float32_comparison(lhs, rhs, kind, zone),
            RegisterRepresentationEnum::Float64 => Self::type_float64_comparison(lhs, rhs, kind, zone),
            RegisterRepresentationEnum::Tagged
            | RegisterRepresentationEnum::Compressed
            | RegisterRepresentationEnum::Simd128
            | RegisterRepresentationEnum::Simd256 => {
                if Type::is_none(lhs) || Type::is_none(rhs) {
                    return Type::none();
                }
                // TODO(nicohartmann@): Support those cases.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
        }
    }

    #[inline]
    pub unsafe fn type_word32_comparison(
        lhs: *const Type,
        rhs: *const Type,
        kind: ComparisonOpKind,
        zone: *mut Zone,
    ) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        let l = Self::truncate_word32_input(lhs, true, zone);
        let r = Self::truncate_word32_input(rhs, true, zone);
        match kind {
            ComparisonOpKind::Equal | ComparisonOpKind::SignedLessThan | ComparisonOpKind::SignedLessThanOrEqual => {
                // TODO(nicohartmann@): Support this.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
            ComparisonOpKind::UnsignedLessThan => {
                WordOperationTyper::<32>::unsigned_less_than(&raw const l, &raw const r, zone).base
            }
            ComparisonOpKind::UnsignedLessThanOrEqual => {
                WordOperationTyper::<32>::unsigned_less_than_or_equal(&raw const l, &raw const r, zone).base
            }
        }
    }

    #[inline]
    pub unsafe fn type_word64_comparison(
        lhs: *const Type,
        rhs: *const Type,
        kind: ComparisonOpKind,
        zone: *mut Zone,
    ) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        match kind {
            ComparisonOpKind::Equal | ComparisonOpKind::SignedLessThan | ComparisonOpKind::SignedLessThanOrEqual => {
                // TODO(nicohartmann@): Support this.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
            ComparisonOpKind::UnsignedLessThan => {
                WordOperationTyper::<64>::unsigned_less_than(Type::as_word64(lhs), Type::as_word64(rhs), zone).base
            }
            ComparisonOpKind::UnsignedLessThanOrEqual => {
                WordOperationTyper::<64>::unsigned_less_than_or_equal(Type::as_word64(lhs), Type::as_word64(rhs), zone)
                    .base
            }
        }
    }

    #[inline]
    pub unsafe fn type_float32_comparison(
        lhs: *const Type,
        rhs: *const Type,
        kind: ComparisonOpKind,
        zone: *mut Zone,
    ) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        match kind {
            ComparisonOpKind::Equal => {
                // TODO(nicohartmann@): Support this.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
            ComparisonOpKind::SignedLessThan => {
                FloatOperationTyper::<32>::less_than(Type::as_float32(lhs), Type::as_float32(rhs), zone)
            }
            ComparisonOpKind::SignedLessThanOrEqual => {
                FloatOperationTyper::<32>::less_than_or_equal(Type::as_float32(lhs), Type::as_float32(rhs), zone)
            }
            ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::UnsignedLessThanOrEqual => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn type_float64_comparison(
        lhs: *const Type,
        rhs: *const Type,
        kind: ComparisonOpKind,
        zone: *mut Zone,
    ) -> Type {
        if Type::is_none(lhs) || Type::is_none(rhs) {
            return Type::none();
        }
        match kind {
            ComparisonOpKind::Equal => {
                // TODO(nicohartmann@): Support this.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
            ComparisonOpKind::SignedLessThan => {
                FloatOperationTyper::<64>::less_than(Type::as_float64(lhs), Type::as_float64(rhs), zone)
            }
            ComparisonOpKind::SignedLessThanOrEqual => {
                FloatOperationTyper::<64>::less_than_or_equal(Type::as_float64(lhs), Type::as_float64(rhs), zone)
            }
            ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::UnsignedLessThanOrEqual => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn extend_word32_to_word64(t: *const Word32Type, zone: *mut Zone) -> Word64Type {
        // We cannot infer much, but the lower bound of the word32 is also the lower
        // bound of the word64 type.
        if Word32Type::is_wrapping(t) {
            return Word64Type::any();
        }
        Word64Type::range_with_from(Word32Type::unsigned_min(t) as usize, usize::MAX, zone)
    }

    #[inline]
    pub unsafe fn truncate_word32_input(
        input: *const Type,
        implicit_word64_narrowing: bool,
        zone: *mut Zone,
    ) -> Word32Type {
        if Type::is_any(input) {
            if Self::allow_invalid_inputs() {
                return Word32Type::any();
            }
        } else if Type::is_word32(input) {
            return *Type::as_word32(input);
        } else if Type::is_word64(input) && implicit_word64_narrowing {
            // The input is implicitly converted to word32.
            let w64 = Type::as_word64(input);
            if Word64Type::is_set(w64) {
                rt::object!(SmallVector<u32, 16>, elements = <SmallVector<u32, 16>>::construct::<{ INLINE_SIZE_16 }>());
                let range = Word64Type::set_elements::<usize>(w64);
                for e in rt::values(range.begin(), range.end()) {
                    <SmallVector<u32, 16>>::push_back(elements, e as u32);
                }
                return {
                    rt::temp!(t, SmallVector<u32, 16>);
                    <SmallVector<u32, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(t.p(), elements);
                    WordOperationTyper::<32>::from_elements(t.live(), zone)
                };
            }
            if Word64Type::is_any(w64) || Word64Type::is_wrapping(w64) {
                return Word32Type::any();
            }
            if Word64Type::range_to(w64) <= u32::MAX as usize {
                return Word32Type::range_with_from(
                    Word64Type::range_from(w64) as u32,
                    Word64Type::range_to(w64) as u32,
                    zone,
                );
            }
            // TODO(nicohartmann@): Might compute a more precise range here.
            return Word32Type::any();
        }
        {
            rt::temp!(t, string);
            fatal!(
                c"Missing proper type for TruncateWord32Input. Type is: %s".as_ptr(),
                string::c_str({
                    Type::to_string(t.p(), input);
                    t.live()
                })
            )
        }
    }
}

impl BranchRefinements {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_5::<*const __policy_storage, *mut OpIndex, *const Type>::destroy(&raw mut (*this).type_refiner);
        function_3::<*mut OpIndex, Type>::destroy(&raw mut (*this).type_getter);
    }
}

impl Typer {
    #[inline]
    pub unsafe fn input_is(input: *const Type, expected: TypeKind) -> bool {
        if Type::is_invalid(input) {
            if Self::allow_invalid_inputs() {
                return false;
            }
        } else if Type::kind(input) == expected {
            return true;
        } else if Type::is_any(input) {
            if Self::allow_invalid_inputs() {
                return false;
            }
        }
        rt::object!(s = stringstream::construct());
        print_type_kind((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, expected);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            v8_fatal(
                c"Missing proper type (%s). Type is: %s".as_ptr(),
                rt::va!(
                    string::c_str({
                        stringstream::str(t.p(), s);
                        t.live()
                    }),
                    string::c_str({
                        Type::to_string(t_2.p(), input);
                        t_2.live()
                    })
                ),
            )
        }
    }

    /// For now we allow invalid inputs (which will then just lead to very generic
    /// typing). Once all operations are implemented, we are going to disable this.
    #[inline]
    pub unsafe fn allow_invalid_inputs() -> bool { true }
}

impl BranchRefinements {
    pub unsafe fn refine_types(this: *mut Self, condition: *const Operation, then_branch: bool, zone: *mut Zone) {
        let comparison = Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(condition);
        if !comparison.is_null() {
            let lhs = function_3::<*mut OpIndex, Type>::call_2(
                &raw const (*this).type_getter,
                ComparisonOp::left::<index::Any>(comparison).base,
            );
            let rhs = function_3::<*mut OpIndex, Type>::call_2(
                &raw const (*this).type_getter,
                ComparisonOp::right::<index::Any>(comparison).base,
            );
            let is_signed: bool;
            let is_less_than: bool;
            match (*comparison).kind {
                ComparisonOpKind::Equal => {
                    // TODO(nicohartmann@): Add support for equality.
                    return;
                }
                ComparisonOpKind::SignedLessThan => {
                    is_signed = true;
                    is_less_than = true;
                }
                ComparisonOpKind::SignedLessThanOrEqual => {
                    is_signed = true;
                    is_less_than = false;
                }
                ComparisonOpKind::UnsignedLessThan => {
                    is_signed = false;
                    is_less_than = true;
                }
                ComparisonOpKind::UnsignedLessThanOrEqual => {
                    is_signed = false;
                    is_less_than = false;
                }
            }
            rt::local!(l_refined = Type::construct());
            rt::local!(r_refined = Type::construct());
            if Type::is_none(&raw const lhs) || Type::is_none(&raw const rhs) {
                function_5::<*const __policy_storage, *mut OpIndex, *const Type>::call_3(
                    &raw const (*this).type_refiner,
                    ComparisonOp::left::<index::Any>(comparison).base,
                    &Type::none(),
                );
                function_5::<*const __policy_storage, *mut OpIndex, *const Type>::call_3(
                    &raw const (*this).type_refiner,
                    ComparisonOp::right::<index::Any>(comparison).base,
                    &Type::none(),
                );
                return;
            } else if Type::is_any(&raw const lhs) || Type::is_any(&raw const rhs) {
                // If either side has any type, there is not much we can do.
                return;
            }
            match (*comparison).rep.value() {
                RegisterRepresentationEnum::Word32 => {
                    if is_signed {
                        // TODO(nicohartmann@): Support signed comparison.
                        return;
                    }
                    let l = *Type::as_word32(&Typer::truncate_word32_input(&raw const lhs, true, zone).base);
                    let r = *Type::as_word32(&Typer::truncate_word32_input(&raw const rhs, true, zone).base);
                    rt::local!(l_restrict = Type::construct());
                    rt::local!(r_restrict = Type::construct());
                    if is_less_than {
                        pair { first: *l_restrict, second: *r_restrict } = if then_branch {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_true(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_false(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                    } else {
                        pair { first: *l_restrict, second: *r_restrict } = if then_branch {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_or_equal_true(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_or_equal_false(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                    }
                    // Special handling for word32 restriction, because the inputs might
                    // have been truncated from word64 implicitly.
                    *l_refined = Self::refine_word32_type(this, &raw const lhs, l_restrict, zone);
                    *r_refined = Self::refine_word32_type(this, &raw const rhs, r_restrict, zone);
                }
                RegisterRepresentationEnum::Float64 => {
                    let l = *Type::as_float64(&raw const lhs);
                    let r = *Type::as_float64(&raw const rhs);
                    rt::local!(l_restrict = Type::construct());
                    rt::local!(r_restrict = Type::construct());
                    if is_less_than {
                        pair { first: *l_restrict, second: *r_restrict } = if then_branch {
                            FloatOperationTyper::<64>::restriction_for_less_than_true(&raw const l, &raw const r, zone)
                        } else {
                            FloatOperationTyper::<64>::restriction_for_less_than_false(&raw const l, &raw const r, zone)
                        };
                    } else {
                        pair { first: *l_restrict, second: *r_restrict } = if then_branch {
                            FloatOperationTyper::<64>::restriction_for_less_than_or_equal_true(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            FloatOperationTyper::<64>::restriction_for_less_than_or_equal_false(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                    }
                    *l_refined = if Type::is_none(l_restrict) {
                        Type::none()
                    } else {
                        Float64Type::intersect(&raw const l, Type::as_float64(l_restrict), zone)
                    };
                    *r_refined = if Type::is_none(r_restrict) {
                        Type::none()
                    } else {
                        Float64Type::intersect(&raw const r, Type::as_float64(r_restrict), zone)
                    };
                }
                _ => return,
            }
            // In some cases, the refined type is not a subtype of the old type,
            // because it cannot be represented precisely. In this case we keep the
            // old type to be stable.
            if Type::is_subtype_of(l_refined, &raw const lhs) {
                function_5::<*const __policy_storage, *mut OpIndex, *const Type>::call_3(
                    &raw const (*this).type_refiner,
                    ComparisonOp::left::<index::Any>(comparison).base,
                    l_refined,
                );
            }
            if Type::is_subtype_of(r_refined, &raw const rhs) {
                function_5::<*const __policy_storage, *mut OpIndex, *const Type>::call_3(
                    &raw const (*this).type_refiner,
                    ComparisonOp::right::<index::Any>(comparison).base,
                    r_refined,
                );
            }
        }
    }
}
