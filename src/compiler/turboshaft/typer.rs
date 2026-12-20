// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.cc, src/compiler/turboshaft/typer.h

use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::core_::tunable;
use crate::lib::math;
use crate::lib::algorithm::{SortDispatch, Unique, unique};
use crate::lib::array::array;
use crate::lib::functional::{function_114, function_17, function_18, function_3, function_4};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance, distance_4};
use crate::lib::math::{Isnan, abs_f64, isfinite, isfinite_f64, isnan, isnan_f64, modf};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::ostream::basic_ostream;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorF32Allocator, VectorF64Allocator, vector};
use crate::src::base::container_utils::{erase_if, sort};
use crate::src::base::logging::{fatal, unreachable};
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
    Any, FLOAT_TYPE_MAX_SET_SIZE, FloatType, FloatTypeSpecial, MAX_SET_SIZE, NAN_V_32, NAN_V_64, RangeFrom, RangeTo,
    ResolutionMode, Set, SubKind_2, TupleType, Type, TypeKind, WordType, is_minus_zero_f32, is_minus_zero_f64,
    next_larger, next_larger_u32, next_smaller_f32, next_smaller_f64, next_smaller_u32, print_type_kind,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::numbers::ieee754::pow;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::zone::zone::Zone;
use rt::offset_of;

/// Returns the array's least element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_min_f64(a: *const array<f64, 4>) -> f64 {
    let mut x: f64 = f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*array::<f64, 4>::index_const(a, i)) {
            x = rt::min(*array::<f64, 4>::index_const(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_min_f32(a: *const array<f32, 4>) -> f32 {
    let mut x: f32 = f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*array::<f32, 4>::index_const(a, i)) {
            x = rt::min(*array::<f32, 4>::index_const(a, i), x);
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
        if !isnan_f64(*array::<f64, 4>::index_const(a, i)) {
            x = rt::max(*array::<f64, 4>::index_const(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_max_f32(a: *const array<f32, 4>) -> f32 {
    let mut x: f32 = -f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*array::<f32, 4>::index_const(a, i)) {
            x = rt::max(*array::<f32, 4>::index_const(a, i), x);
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
    pub unsafe fn from_elements(elements: *mut SmallVector<u32, 16>, zone: *mut Zone) -> WordType<32> {
        sort::<SmallVector<u32, 16>, *mut u32>(elements);
        let it = unique::<*mut u32>(<SmallVector<u32, 16>>::begin(elements), <SmallVector<u32, 16>>::end(elements));
        <SmallVector<u32, 16>>::pop_back(
            elements,
            distance::<*mut u32>(it, <SmallVector<u32, 16>>::end(elements)) as usize,
        );
        if <SmallVector<u32, 16>>::size(elements) <= MAX_SET_SIZE as usize {
            return WordType::<32>::set::<u32, 16>(elements, zone);
        }
        let range = Self::make_range_vector(vector_of::<SmallVector<u32, 16>, u32>(elements).to_u32_vector());
        let result = WordType::<32>::range_with_from(range.first, range.second, zone);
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
    pub unsafe fn add(lhs: *const WordType<32>, rhs: *const WordType<32>, zone: *mut Zone) -> WordType<32> {
        if WordType::<32>::is_any(lhs) || WordType::<32>::is_any(rhs) {
            return WordType::<32>::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if WordType::<32>::is_set(lhs) && WordType::<32>::is_set(rhs) {
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct());
            let mut i: i32 = 0;
            while i < WordType::<32>::set_size(lhs) {
                let mut j: i32 = 0;
                while j < WordType::<32>::set_size(rhs) {
                    <SmallVector<u32, 16>>::push_back(
                        result_elements,
                        WordType::<32>::set_element(lhs, i).wrapping_add(WordType::<32>::set_element(rhs, j)),
                    );
                    j += 1;
                }
                i += 1;
            }
            return {
                rt::temp!(t, SmallVector<u32, 16>);
                <SmallVector<u32, 16>>::construct_move::<{ INLINE_SIZE_16 }, 0>(t.p(), result_elements);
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
            return WordType::<32>::range_with_from(
                x.first.wrapping_add(y.first),
                x.second.wrapping_add(y.second),
                zone,
            );
        }
        WordType::<32>::any()
    }

    #[inline]
    pub unsafe fn subtract(lhs: *const WordType<32>, rhs: *const WordType<32>, zone: *mut Zone) -> WordType<32> {
        if WordType::<32>::is_any(lhs) || WordType::<32>::is_any(rhs) {
            return WordType::<32>::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if WordType::<32>::is_set(lhs) && WordType::<32>::is_set(rhs) {
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct());
            let mut i: i32 = 0;
            while i < WordType::<32>::set_size(lhs) {
                let mut j: i32 = 0;
                while j < WordType::<32>::set_size(rhs) {
                    <SmallVector<u32, 16>>::push_back(
                        result_elements,
                        WordType::<32>::set_element(lhs, i).wrapping_sub(WordType::<32>::set_element(rhs, j)),
                    );
                    j += 1;
                }
                i += 1;
            }
            return {
                rt::temp!(t, SmallVector<u32, 16>);
                <SmallVector<u32, 16>>::construct_move::<{ INLINE_SIZE_16 }, 0>(t.p(), result_elements);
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
                return WordType::<32>::range_with_from(
                    x.first.wrapping_sub(y.second),
                    x.second.wrapping_sub(y.first),
                    zone,
                );
            }
        }
        // TODO(nicohartmann@): Improve the wrapping cases.
        WordType::<32>::any()
    }

    #[inline]
    pub unsafe fn unsigned_less_than(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> WordType<32> {
        let can_be_true = WordType::<32>::unsigned_min(lhs) < WordType::<32>::unsigned_max(rhs);
        let can_be_false = WordType::<32>::unsigned_max(lhs) >= WordType::<32>::unsigned_min(rhs);
        if !can_be_true {
            return WordType::<32>::constant(0);
        }
        if !can_be_false {
            return WordType::<32>::constant(1);
        }
        WordType::<32>::set_initializer_list(
            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
            zone,
        )
    }

    #[inline]
    pub unsafe fn unsigned_less_than_or_equal(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> WordType<32> {
        let can_be_true = WordType::<32>::unsigned_min(lhs) <= WordType::<32>::unsigned_max(rhs);
        let can_be_false = WordType::<32>::unsigned_max(lhs) > WordType::<32>::unsigned_min(rhs);
        if !can_be_true {
            return WordType::<32>::constant(0);
        }
        if !can_be_false {
            return WordType::<32>::constant(1);
        }
        WordType::<32>::set_initializer_list(
            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
            zone,
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <
    /// rhs) can be restricted when the comparison is true. When the comparison is
    /// true, we learn: lhs cannot be >= rhs.max and rhs cannot be <= lhs.min.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_true(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if WordType::<32>::unsigned_max(rhs) == 0 {
            // There is no value for lhs that could make (lhs < 0) true.
            *restrict_lhs = Type::none();
        } else {
            *restrict_lhs =
                WordType::<32>::range_with_from(0, next_smaller_u32(WordType::<32>::unsigned_max(rhs)), zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if WordType::<32>::unsigned_min(lhs) == Self::MAX {
            // There is no value for rhs that could make (max < rhs) true.
            *restrict_rhs = Type::none();
        } else {
            *restrict_rhs =
                WordType::<32>::range_with_from(next_larger_u32(WordType::<32>::unsigned_min(lhs)), Self::MAX, zone)
                    .base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <
    /// rhs) can be restricted when the comparison is false. When the comparison is
    /// false, we learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_false(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        pair::<Type, Type>::with_u1_word32_type(
            &mut WordType::<32>::range_with_from(WordType::<32>::unsigned_min(rhs), Self::MAX, zone),
            &mut WordType::<32>::range_with_from(0, WordType::<32>::unsigned_max(lhs), zone),
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <=
    /// rhs) can be restricted when the comparison is true. When the comparison is
    /// true, we learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_or_equal_true(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        pair::<Type, Type>::with_u1_word32_type(
            &mut WordType::<32>::range_with_from(0, WordType::<32>::unsigned_max(rhs), zone),
            &mut WordType::<32>::range_with_from(WordType::<32>::unsigned_min(lhs), Self::MAX, zone),
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <=
    /// rhs) can be restricted when the comparison is false. When the comparison is
    /// false, we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_or_equal_false(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if WordType::<32>::unsigned_min(rhs) == Self::MAX {
            // There is no value for lhs that could make (lhs <= max) false.
            *restrict_lhs = Type::none();
        } else {
            *restrict_lhs =
                WordType::<32>::range_with_from(next_larger_u32(WordType::<32>::unsigned_min(rhs)), Self::MAX, zone)
                    .base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if WordType::<32>::unsigned_max(lhs) == 0 {
            // There is no value for rhs that could make (0 <= rhs) false.
            *restrict_rhs = Type::none();
        } else {
            *restrict_rhs =
                WordType::<32>::range_with_from(0, next_smaller_u32(WordType::<32>::unsigned_max(lhs)), zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }

    /// widen_maximal widens one of the boundary to the extreme immediately.
    #[inline]
    pub unsafe fn widen_maximal(
        old_type: *const WordType<32>,
        new_type: *const WordType<32>,
        zone: *mut Zone,
    ) -> WordType<32> {
        if WordType::<32>::is_any(new_type) {
            return *new_type;
        }
        if WordType::<32>::is_wrapping(old_type) || WordType::<32>::is_wrapping(new_type) {
            return WordType::<32>::any();
        }
        let mut result_from = WordType::<32>::unsigned_min(new_type);
        if result_from < WordType::<32>::unsigned_min(old_type) {
            result_from = 0;
        }
        let mut result_to = WordType::<32>::unsigned_max(new_type);
        if result_to > WordType::<32>::unsigned_max(old_type) {
            result_to = u32::MAX;
        }
        WordType::<32>::range_with_from(result_from, result_to, zone)
    }
}

impl WordOperationTyper<64> {
    pub const MAX: usize = usize::MAX;

    #[inline]
    pub unsafe fn from_elements(elements: *mut SmallVector<usize, 16>, zone: *mut Zone) -> WordType<64> {
        sort::<SmallVector<usize, 16>, *mut usize>(elements);
        let it =
            unique::<*mut usize>(<SmallVector<usize, 16>>::begin(elements), <SmallVector<usize, 16>>::end(elements));
        <SmallVector<usize, 16>>::pop_back(
            elements,
            distance::<*mut usize>(it, <SmallVector<usize, 16>>::end(elements)) as usize,
        );
        if <SmallVector<usize, 16>>::size(elements) <= MAX_SET_SIZE as usize {
            return WordType::<64>::set::<usize, 16>(elements, zone);
        }
        let range = Self::make_range_vector(vector_of::<SmallVector<usize, 16>, usize>(elements).to_usize_vector());
        let result = WordType::<64>::range_with_from(range.first, range.second, zone);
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
    pub unsafe fn add(lhs: *const WordType<64>, rhs: *const WordType<64>, zone: *mut Zone) -> WordType<64> {
        if WordType::<64>::is_any(lhs) || WordType::<64>::is_any(rhs) {
            return WordType::<64>::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if WordType::<64>::is_set(lhs) && WordType::<64>::is_set(rhs) {
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct());
            let mut i: i32 = 0;
            while i < WordType::<64>::set_size(lhs) {
                let mut j: i32 = 0;
                while j < WordType::<64>::set_size(rhs) {
                    <SmallVector<usize, 16>>::push_back(
                        result_elements,
                        WordType::<64>::set_element(lhs, i).wrapping_add(WordType::<64>::set_element(rhs, j)),
                    );
                    j += 1;
                }
                i += 1;
            }
            return {
                rt::temp!(t, SmallVector<usize, 16>);
                <SmallVector<usize, 16>>::construct_move::<{ INLINE_SIZE_16 }, 0>(t.p(), result_elements);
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
            return WordType::<64>::range_with_from(
                x.first.wrapping_add(y.first),
                x.second.wrapping_add(y.second),
                zone,
            );
        }
        WordType::<64>::any()
    }

    #[inline]
    pub unsafe fn subtract(lhs: *const WordType<64>, rhs: *const WordType<64>, zone: *mut Zone) -> WordType<64> {
        if WordType::<64>::is_any(lhs) || WordType::<64>::is_any(rhs) {
            return WordType::<64>::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if WordType::<64>::is_set(lhs) && WordType::<64>::is_set(rhs) {
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct());
            let mut i: i32 = 0;
            while i < WordType::<64>::set_size(lhs) {
                let mut j: i32 = 0;
                while j < WordType::<64>::set_size(rhs) {
                    <SmallVector<usize, 16>>::push_back(
                        result_elements,
                        WordType::<64>::set_element(lhs, i).wrapping_sub(WordType::<64>::set_element(rhs, j)),
                    );
                    j += 1;
                }
                i += 1;
            }
            return {
                rt::temp!(t, SmallVector<usize, 16>);
                <SmallVector<usize, 16>>::construct_move::<{ INLINE_SIZE_16 }, 0>(t.p(), result_elements);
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
                return WordType::<64>::range_with_from(
                    x.first.wrapping_sub(y.second),
                    x.second.wrapping_sub(y.first),
                    zone,
                );
            }
        }
        // TODO(nicohartmann@): Improve the wrapping cases.
        WordType::<64>::any()
    }

    #[inline]
    pub unsafe fn unsigned_less_than(
        lhs: *const WordType<64>,
        rhs: *const WordType<64>,
        zone: *mut Zone,
    ) -> WordType<32> {
        let can_be_true = WordType::<64>::unsigned_min(lhs) < WordType::<64>::unsigned_max(rhs);
        let can_be_false = WordType::<64>::unsigned_max(lhs) >= WordType::<64>::unsigned_min(rhs);
        if !can_be_true {
            return WordType::<32>::constant(0);
        }
        if !can_be_false {
            return WordType::<32>::constant(1);
        }
        WordType::<32>::set_initializer_list(
            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
            zone,
        )
    }

    #[inline]
    pub unsafe fn unsigned_less_than_or_equal(
        lhs: *const WordType<64>,
        rhs: *const WordType<64>,
        zone: *mut Zone,
    ) -> WordType<32> {
        let can_be_true = WordType::<64>::unsigned_min(lhs) <= WordType::<64>::unsigned_max(rhs);
        let can_be_false = WordType::<64>::unsigned_max(lhs) > WordType::<64>::unsigned_min(rhs);
        if !can_be_true {
            return WordType::<32>::constant(0);
        }
        if !can_be_false {
            return WordType::<32>::constant(1);
        }
        WordType::<32>::set_initializer_list(
            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
            zone,
        )
    }

    #[inline]
    pub unsafe fn widen_maximal(
        old_type: *const WordType<64>,
        new_type: *const WordType<64>,
        zone: *mut Zone,
    ) -> WordType<64> {
        if WordType::<64>::is_any(new_type) {
            return *new_type;
        }
        if WordType::<64>::is_wrapping(old_type) || WordType::<64>::is_wrapping(new_type) {
            return WordType::<64>::any();
        }
        let mut result_from = WordType::<64>::unsigned_min(new_type);
        if result_from < WordType::<64>::unsigned_min(old_type) {
            result_from = 0;
        }
        let mut result_to = WordType::<64>::unsigned_max(new_type);
        if result_to > WordType::<64>::unsigned_max(old_type) {
            result_to = usize::MAX;
        }
        WordType::<64>::range_with_from(result_from, result_to, zone)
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

pub trait FromElements<T, const BITS: usize>: Sized {
    unsafe fn from_elements(elements: *mut SmallVector<T, 16>, zone: *mut Zone) -> WordType<BITS>;
}

impl FromElements<u32, 32> for WordOperationTyper<32> {
    #[inline(always)]
    unsafe fn from_elements(elements: *mut SmallVector<u32, 16>, zone: *mut Zone) -> WordType<32> {
        WordOperationTyper::<32>::from_elements(elements, zone)
    }
}

impl FromElements<usize, 64> for WordOperationTyper<64> {
    #[inline(always)]
    unsafe fn from_elements(elements: *mut SmallVector<usize, 16>, zone: *mut Zone) -> WordType<64> {
        WordOperationTyper::<64>::from_elements(elements, zone)
    }
}

pub trait MakeRange<T>: Sized {
    unsafe fn make_range(elements: ConstVector<T>) -> pair<T, T>;
}

impl MakeRange<u32> for WordOperationTyper<32> {
    #[inline(always)]
    unsafe fn make_range(elements: ConstVector<u32>) -> pair<u32, u32> {
        WordOperationTyper::<32>::make_range_vector(elements)
    }
}

impl MakeRange<usize> for WordOperationTyper<64> {
    #[inline(always)]
    unsafe fn make_range(elements: ConstVector<usize>) -> pair<usize, usize> {
        WordOperationTyper::<64>::make_range_vector(elements)
    }
}

pub trait Distance<T>: Sized {
    unsafe fn distance(from: T, to: T) -> T;
}

impl Distance<u32> for WordOperationTyper<32> {
    #[inline(always)]
    unsafe fn distance(from: u32, to: u32) -> u32 { WordOperationTyper::<32>::distance_from(from, to) }
}

impl Distance<usize> for WordOperationTyper<64> {
    #[inline(always)]
    unsafe fn distance(from: usize, to: usize) -> usize { WordOperationTyper::<64>::distance_from(from, to) }
}

pub trait IsWrapping<T>: Sized {
    unsafe fn is_wrapping(from: T, to: T) -> bool;
}

impl IsWrapping<u32> for WordOperationTyper<32> {
    #[inline(always)]
    unsafe fn is_wrapping(from: u32, to: u32) -> bool { WordOperationTyper::<32>::is_wrapping_from(from, to) }
}

impl IsWrapping<usize> for WordOperationTyper<64> {
    #[inline(always)]
    unsafe fn is_wrapping(from: usize, to: usize) -> bool { WordOperationTyper::<64>::is_wrapping_from(from, to) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper<const BITS: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper<32> {
    pub const INF: f32 = f32::INFINITY;

    pub const SET_THRESHOLD: i32 = FLOAT_TYPE_MAX_SET_SIZE;

    #[inline]
    pub unsafe fn range(min: f32, max: f32, special_values: u32, zone: *mut Zone) -> FloatType<32> {
        if min == max {
            return {
                let mut t = rt::room!([f32; 1]);
                rt::temp!(t_2, VectorF32Allocator);
                VectorF32Allocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<f32> {
                        __begin: {
                            t = [min + 0.0];
                            &raw const t
                        } as *const f32,
                        __size: 1,
                    },
                );
                Self::set::<f32, { FloatType::<32>::KIND as u8 }>(t_2.live(), special_values, zone)
            };
        }
        FloatType::<32>::range_with_min_u32(min, max, special_values, zone)
    }

    /// Check if the elements in the set are all integers. This ignores special
    /// values (NaN, -0)!
    #[inline]
    pub unsafe fn is_integer_set(t: *const FloatType<32>) -> bool {
        if !FloatType::<32>::is_set(t) {
            return false;
        }
        let size = FloatType::<32>::set_size(t);
        let mut unused_ipart = 0.0f32;
        let min = FloatType::<32>::set_element(t, 0);
        if modf(min, &raw mut unused_ipart) as f64 != 0.0 {
            return false;
        }
        if min == -Self::INF {
            return false;
        }
        let max = FloatType::<32>::set_element(t, size.wrapping_sub(1));
        if modf(max, &raw mut unused_ipart) as f64 != 0.0 {
            return false;
        }
        if max == Self::INF {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if modf(FloatType::<32>::set_element(t, i), &raw mut unused_ipart) as f64 != 0.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_zeroish(l: *const FloatType<32>) -> bool {
        FloatType::<32>::has_nan(l) || FloatType::<32>::has_minus_zero(l) || FloatType::<32>::contains(l, 0.0)
    }

    /// Tries to construct the product of two sets where values are generated using
    /// {combine}. Returns Type::invalid() if a set cannot be constructed (e.g.
    /// because the result exceeds the maximal number of set elements).
    #[inline]
    pub unsafe fn product_set(
        l: *const FloatType<32>,
        r: *const FloatType<32>,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut function_18,
    ) -> Type {
        rt::scoped!(VectorF32Allocator, results = VectorF32Allocator::new());
        let combine_with_left =
            FloatOperationTyperProductSetClosure_3::<32, f32> { r, results: &raw mut results, combine };
        let mut i: i32 = 0;
        while i < FloatType::<32>::set_size(l) {
            <FloatOperationTyperProductSetClosure_3<32>>::call(
                &raw const combine_with_left,
                FloatType::<32>::set_element(l, i),
            );
            i += 1;
        }
        if FloatType::<32>::has_minus_zero(l) {
            <FloatOperationTyperProductSetClosure_3<32>>::call(&raw const combine_with_left, -0.0f64 as f32);
        }
        if FloatType::<32>::has_nan(l) {
            <FloatOperationTyperProductSetClosure_3<32>>::call(&raw const combine_with_left, NAN_V_32);
        }
        if erase_if::<f32, FloatOperationTyperProductSetClosure<32>>(
            &raw mut results,
            &FloatOperationTyperProductSetClosure::<32> { _empty: 0 },
        ) > 0
        {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if::<f32, FloatOperationTyperProductSetClosure_2<32>>(
            &raw mut results,
            &FloatOperationTyperProductSetClosure_2::<32> { _empty: 0 },
        ) > 0
        {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort::<VectorF32Allocator, __wrap_iter<*mut f32>>(&raw mut results);
        let it = unique::<__wrap_iter<*mut f32>>(
            VectorF32Allocator::begin(&raw mut results),
            VectorF32Allocator::end(&raw mut results),
        );
        if distance_4::<__wrap_iter<*mut f32>, *mut f32>(VectorF32Allocator::begin(&raw mut results), it)
            > Self::SET_THRESHOLD as isize
        {
            return Type::invalid();
        }
        VectorF32Allocator::erase_wrap_iter(
            &raw mut results,
            __wrap_iter::<*const f32>::from_ptr(it),
            __wrap_iter::<*const f32>::from_ptr(VectorF32Allocator::end(&raw mut results)),
        );
        if VectorF32Allocator::empty(&raw const results) {
            return FloatType::<32>::only_special_values::<{ FloatType::<32>::KIND as u8 }>(special_values).base;
        }
        Self::set::<f32, { FloatType::<32>::KIND as u8 }>(
            &mut rt::scoped(VectorF32Allocator::new_move(&raw mut results)).0,
            special_values,
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn add(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l) || FloatType::<32>::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if FloatType::<32>::has_minus_zero(&raw const l) {
            l = FloatType::<32>::least_upper_bound(&raw const l, &FloatType::<32>::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if FloatType::<32>::has_minus_zero(&raw const r) {
            r = FloatType::<32>::least_upper_bound(&raw const r, &FloatType::<32>::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyperAddClosure::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_18);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_18::construct::<FloatOperationTyperAddClosure<32>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<32>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<32>::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::<f32, 4>::index(&raw mut results, 0) = l_min + r_min;
        *array::<f32, 4>::index(&raw mut results, 1) = l_min + r_max;
        *array::<f32, 4>::index(&raw mut results, 2) = l_max + r_min;
        *array::<f32, 4>::index(&raw mut results, 3) = l_max + r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*array::<f32, 4>::index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return FloatType::<32>::only_special_values::<{ FloatType::<32>::KIND as u8 }>(special_values).base;
            }
        }
        let result_min = array_min_f32(&raw const results);
        let result_max = array_max_f32(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn subtract(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l) || FloatType::<32>::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if FloatType::<32>::has_minus_zero(&raw const l) {
            l = FloatType::<32>::least_upper_bound(&raw const l, &FloatType::<32>::constant(0.0), zone);
            maybe_minuszero = FloatType::<32>::contains(&raw const r, 0.0);
        }
        if FloatType::<32>::has_minus_zero(&raw const r) {
            r = FloatType::<32>::least_upper_bound(&raw const r, &FloatType::<32>::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = SubtractClosure::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_18);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_18::construct::<SubtractClosure<32>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<32>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<32>::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::<f32, 4>::index(&raw mut results, 0) = l_min - r_min;
        *array::<f32, 4>::index(&raw mut results, 1) = l_min - r_max;
        *array::<f32, 4>::index(&raw mut results, 2) = l_max - r_min;
        *array::<f32, 4>::index(&raw mut results, 3) = l_max - r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*array::<f32, 4>::index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
            }
        }
        let result_min = array_min_f32(&raw const results);
        let result_max = array_max_f32(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn multiply(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l)
            || FloatType::<32>::has_nan(&raw const r)
            || (Self::is_zeroish(&raw const l)
                && (FloatType::<32>::min(&raw const r) == -Self::INF
                    || FloatType::<32>::max(&raw const r) == Self::INF))
            || (Self::is_zeroish(&raw const r)
                && (FloatType::<32>::min(&raw const l) == -Self::INF
                    || FloatType::<32>::max(&raw const r) == Self::INF));
        // Try to rule out -0.
        let maybe_minuszero = FloatType::<32>::has_minus_zero(&raw const l)
            || FloatType::<32>::has_minus_zero(&raw const r)
            || (Self::is_zeroish(&raw const l) && (FloatType::<32>::min(&raw const r) as f64) < 0.0)
            || (Self::is_zeroish(&raw const r) && (FloatType::<32>::min(&raw const l) as f64) < 0.0);
        if FloatType::<32>::has_minus_zero(&raw const l) {
            l = FloatType::<32>::least_upper_bound(&raw const l, &FloatType::<32>::constant(0.0), zone);
        }
        if FloatType::<32>::has_minus_zero(&raw const r) {
            r = FloatType::<32>::least_upper_bound(&raw const r, &FloatType::<32>::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MultiplyClosure::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_18);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_18::construct::<MultiplyClosure<32>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<32>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<32>::minmax(&raw const r);
        let mut results = rt::room!(array<f32, 4>);
        *array::<f32, 4>::index(&raw mut results, 0) = l_min * r_min;
        *array::<f32, 4>::index(&raw mut results, 1) = l_min * r_max;
        *array::<f32, 4>::index(&raw mut results, 2) = l_max * r_min;
        *array::<f32, 4>::index(&raw mut results, 3) = l_max * r_max;
        for i in 0..4i32 {
            if isnan(*array::<f32, 4>::index(&raw mut results, i as usize)) {
                return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
    pub unsafe fn divide(l: *const FloatType<32>, r: *const FloatType<32>, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if FloatType::<32>::is_only_nan(l) || FloatType::<32>::is_only_nan(r) {
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = DivideClosure::<32> { _empty: 0 };
        if FloatType::<32>::is_set(l) && FloatType::<32>::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_18);
                function_18::construct::<DivideClosure<32>>(t.p(), combine);
                Self::product_set(l, r, 0, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        let pair { first: l_min, second: l_max } = FloatType::<32>::minmax(l);
        let pair { first: r_min, second: r_max } = FloatType::<32>::minmax(r);
        let maybe_nan = FloatType::<32>::has_nan(l)
            || Self::is_zeroish(r)
            || ((l_min == -Self::INF || l_max == Self::INF) && (r_min == -Self::INF || r_max == Self::INF));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero =
            (FloatType::<32>::has_minus_zero(l) && r_max > 0.0) || (FloatType::<32>::contains(l, 0.0) && r_min < 0.0);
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
        let r_all_positive = r_min >= 0.0 && !FloatType::<32>::has_minus_zero(r);
        let r_all_negative = r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if r_min > 0.0 && !FloatType::<32>::has_minus_zero(r) {
                let mut results = rt::room!(array<f32, 4>);
                *array::<f32, 4>::index(&raw mut results, 0) = l_min / r_min;
                *array::<f32, 4>::index(&raw mut results, 1) = l_min / r_max;
                *array::<f32, 4>::index(&raw mut results, 2) = l_max / r_min;
                *array::<f32, 4>::index(&raw mut results, 3) = l_max / r_max;
                for res in
                    rt::values(array::<f32, 4>::begin(&raw mut results).__i, array::<f32, 4>::end(&raw mut results).__i)
                {
                    if isnan(res) {
                        return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)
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
            } else if l_min >= 0.0 && !FloatType::<32>::has_minus_zero(l) {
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
        FloatType::<32>::any(special_values).base
    }

    #[inline]
    pub unsafe fn modulus(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l)
            || Self::is_zeroish(&raw const r)
            || FloatType::<32>::min(&raw const l) == -Self::INF
            || FloatType::<32>::max(&raw const l) == Self::INF;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = FloatType::<32>::min(&raw const l) < 0.0;
        if FloatType::<32>::has_minus_zero(&raw const l) {
            maybe_minuszero = true;
            l = FloatType::<32>::least_upper_bound(&raw const l, &FloatType::<32>::constant(0.0), zone);
        }
        if FloatType::<32>::has_minus_zero(&raw const r) {
            r = FloatType::<32>::least_upper_bound(&raw const r, &FloatType::<32>::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::is_integer_set(&raw const l) && Self::is_integer_set(&raw const r) {
            let pair { first: l_min, second: l_max } = FloatType::<32>::minmax(&raw const l);
            let pair { first: r_min, second: r_max } = FloatType::<32>::minmax(&raw const r);
            // l % r is:
            // - never greater than abs(l)
            // - never greater than abs(r) - 1
            let l_abs: f32 = rt::max(math::abs(l_min), math::abs(l_max));
            let mut r_abs: f32 = rt::max(math::abs(r_min), math::abs(r_max));
            // If rhs is 0, we can only produce NaN.
            if r_abs == 0.0 {
                return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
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
                return {
                    let mut t_4 = rt::room!([f32; 1]);
                    rt::temp!(t_3, VectorF32Allocator);
                    VectorF32Allocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<f32> {
                            __begin: {
                                t_4 = [min];
                                &raw const t_4
                            } as *const f32,
                            __size: 1,
                        },
                    );
                    Self::set::<f32, { FloatType::<32>::KIND as u8 }>(t_3.live(), special_values, zone).base
                };
            }
            return Self::range(min, max, special_values, zone).base;
        }
        // Otherwise, we give up.
        FloatType::<32>::any(special_values).base
    }

    #[inline]
    pub unsafe fn min(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l) || FloatType::<32>::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if FloatType::<32>::has_minus_zero(&raw const l) && !((FloatType::<32>::max(&raw const r) as f64) < 0.0) {
            maybe_minuszero = true;
            l = FloatType::<32>::least_upper_bound(&raw const l, &FloatType::<32>::constant(0.0), zone);
        }
        if FloatType::<32>::has_minus_zero(&raw const r) && !((FloatType::<32>::max(&raw const l) as f64) < 0.0) {
            maybe_minuszero = true;
            r = FloatType::<32>::least_upper_bound(&raw const r, &FloatType::<32>::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MinClosure::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_18);
                function_18::construct::<MinClosure<32>>(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<32>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<32>::minmax(&raw const r);
        let min: f32 = rt::min(l_min, r_min);
        let max: f32 = rt::min(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn max(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l) || FloatType::<32>::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if FloatType::<32>::has_minus_zero(&raw const l) && !(FloatType::<32>::min(&raw const r) as f64 > 0.0) {
            maybe_minuszero = true;
            l = FloatType::<32>::least_upper_bound(&raw const l, &FloatType::<32>::constant(0.0), zone);
        }
        if FloatType::<32>::has_minus_zero(&raw const r) && !(FloatType::<32>::min(&raw const l) as f64 > 0.0) {
            maybe_minuszero = true;
            r = FloatType::<32>::least_upper_bound(&raw const r, &FloatType::<32>::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MaxClosure::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_18);
                function_18::construct::<MaxClosure<32>>(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<32>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<32>::minmax(&raw const r);
        let min: f32 = rt::max(l_min, r_min);
        let max: f32 = rt::max(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn power(l: *const FloatType<32>, r: *const FloatType<32>, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if FloatType::<32>::is_only_nan(r) {
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        // x ** +-0 => 1.
        if FloatType::<32>::is_constant_with_value(r, 0.0) || FloatType::<32>::is_only_minus_zero(r) {
            return FloatType::<32>::constant(1.0).base;
        }
        if FloatType::<32>::is_only_nan(l) {
            // NaN ** 0 => 1.
            if FloatType::<32>::contains(r, 0.0) || FloatType::<32>::has_minus_zero(r) {
                return FloatType::<32>::set_initializer_list(
                    initializer_list::<f32> { __begin: &[1.0f32] as *const [f32; 1] as *const f32, __size: 1 },
                    FloatTypeSpecial::NaN as u32,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
        }
        let mut maybe_nan = FloatType::<32>::has_nan(l) || FloatType::<32>::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if FloatType::<32>::contains(r, -Self::INF) || FloatType::<32>::contains(r, Self::INF) {
            if FloatType::<32>::contains(l, 1.0) || FloatType::<32>::contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if (FloatType::<32>::min(l) as f64) < 0.0 && !Self::is_integer_set(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero = (FloatType::<32>::min(l) as f64) < 0.0 || FloatType::<32>::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minus_zero { FloatTypeSpecial::MinusZero as u32 } else { 0 }
            | FloatType::<32>::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = PowerClosure::<32> { _empty: 0 };
        if FloatType::<32>::is_set(l) && FloatType::<32>::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_18);
                function_18::construct::<PowerClosure<32>>(t.p(), combine);
                Self::product_set(l, r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        FloatType::<32>::any(special_values).base
    }

    #[inline]
    pub unsafe fn less_than(lhs: *const FloatType<32>, rhs: *const FloatType<32>, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if FloatType::<32>::is_only_special_values(lhs) {
            if FloatType::<32>::has_minus_zero(lhs) {
                can_be_true = !FloatType::<32>::is_only_special_values(rhs) && FloatType::<32>::max(rhs) as f64 > 0.0;
                can_be_false = FloatType::<32>::min(rhs) as f64 <= 0.0;
            }
        } else if FloatType::<32>::is_only_special_values(rhs) {
            if FloatType::<32>::has_minus_zero(rhs) {
                can_be_true = (FloatType::<32>::min(lhs) as f64) < 0.0;
                can_be_false = FloatType::<32>::max(lhs) as f64 >= 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = FloatType::<32>::min(lhs) < FloatType::<32>::max(rhs);
            can_be_false = FloatType::<32>::max(lhs) >= FloatType::<32>::min(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || FloatType::<32>::has_nan(lhs) || FloatType::<32>::has_nan(rhs);
        if !can_be_true {
            return WordType::<32>::constant(0).base;
        }
        if !can_be_false {
            return WordType::<32>::constant(1).base;
        }
        WordType::<32>::set_initializer_list(
            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn less_than_or_equal(lhs: *const FloatType<32>, rhs: *const FloatType<32>, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if FloatType::<32>::is_only_special_values(lhs) {
            if FloatType::<32>::has_minus_zero(lhs) {
                can_be_true = (!FloatType::<32>::is_only_special_values(rhs)
                    && FloatType::<32>::max(rhs) as f64 >= 0.0)
                    || FloatType::<32>::has_minus_zero(rhs);
                can_be_false = (FloatType::<32>::min(rhs) as f64) < 0.0;
            }
        } else if FloatType::<32>::is_only_special_values(rhs) {
            if FloatType::<32>::has_minus_zero(rhs) {
                can_be_true = (!FloatType::<32>::is_only_special_values(lhs)
                    && FloatType::<32>::min(lhs) as f64 <= 0.0)
                    || FloatType::<32>::has_minus_zero(lhs);
                can_be_false = FloatType::<32>::max(lhs) as f64 > 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = can_be_true || FloatType::<32>::min(lhs) <= FloatType::<32>::max(rhs);
            can_be_false = can_be_false || FloatType::<32>::max(lhs) > FloatType::<32>::min(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || FloatType::<32>::has_nan(lhs) || FloatType::<32>::has_nan(rhs);
        if !can_be_true {
            return WordType::<32>::constant(0).base;
        }
        if !can_be_false {
            return WordType::<32>::constant(1).base;
        }
        WordType::<32>::set_initializer_list(
            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
            zone,
        )
        .base
    }
}

impl FloatOperationTyper<64> {
    pub const INF: f64 = f64::INFINITY;

    pub const SET_THRESHOLD: i32 = FLOAT_TYPE_MAX_SET_SIZE;

    #[inline]
    pub unsafe fn range(min: f64, max: f64, special_values: u32, zone: *mut Zone) -> FloatType<64> {
        if min == max {
            return {
                let mut t = rt::room!([f64; 1]);
                rt::temp!(t_2, VectorF64Allocator);
                VectorF64Allocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<f64> {
                        __begin: {
                            t = [min + 0.0];
                            &raw const t
                        } as *const f64,
                        __size: 1,
                    },
                );
                Self::set::<f64, { FloatType::<64>::KIND as u8 }>(t_2.live(), special_values, zone)
            };
        }
        FloatType::<64>::range_with_min_u32(min, max, special_values, zone)
    }

    #[inline]
    pub unsafe fn is_integer_set(t: *const FloatType<64>) -> bool {
        if !FloatType::<64>::is_set(t) {
            return false;
        }
        let size = FloatType::<64>::set_size(t);
        let mut unused_ipart = 0.0f64;
        let min = FloatType::<64>::set_element(t, 0);
        if rt::math::modf(min, &raw mut unused_ipart) != 0.0 {
            return false;
        }
        if min == -Self::INF {
            return false;
        }
        let max = FloatType::<64>::set_element(t, size.wrapping_sub(1));
        if rt::math::modf(max, &raw mut unused_ipart) != 0.0 {
            return false;
        }
        if max == Self::INF {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if rt::math::modf(FloatType::<64>::set_element(t, i), &raw mut unused_ipart) != 0.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_zeroish(l: *const FloatType<64>) -> bool {
        FloatType::<64>::has_nan(l) || FloatType::<64>::has_minus_zero(l) || FloatType::<64>::contains(l, 0.0)
    }

    #[inline]
    pub unsafe fn product_set(
        l: *const FloatType<64>,
        r: *const FloatType<64>,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut function_17,
    ) -> Type {
        rt::scoped!(VectorF64Allocator, results = VectorF64Allocator::new());
        let combine_with_left =
            FloatOperationTyperProductSetClosure_3::<64, f64> { r, results: &raw mut results, combine };
        let mut i: i32 = 0;
        while i < FloatType::<64>::set_size(l) {
            FloatOperationTyperProductSetClosure_3::<64, f64>::call(
                &raw const combine_with_left,
                FloatType::<64>::set_element(l, i),
            );
            i += 1;
        }
        if FloatType::<64>::has_minus_zero(l) {
            FloatOperationTyperProductSetClosure_3::<64, f64>::call(&raw const combine_with_left, -0.0);
        }
        if FloatType::<64>::has_nan(l) {
            FloatOperationTyperProductSetClosure_3::<64, f64>::call(&raw const combine_with_left, NAN_V_64);
        }
        if erase_if::<f64, FloatOperationTyperProductSetClosure<64>>(
            &raw mut results,
            &FloatOperationTyperProductSetClosure::<64> { _empty: 0 },
        ) > 0
        {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if::<f64, FloatOperationTyperProductSetClosure_2<64>>(
            &raw mut results,
            &FloatOperationTyperProductSetClosure_2::<64> { _empty: 0 },
        ) > 0
        {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort::<VectorF64Allocator, __wrap_iter<*mut f64>>(&raw mut results);
        let it = unique::<__wrap_iter<*mut f64>>(
            VectorF64Allocator::begin(&raw mut results),
            VectorF64Allocator::end(&raw mut results),
        );
        if distance_4::<__wrap_iter<*mut f64>, *mut f64>(VectorF64Allocator::begin(&raw mut results), it)
            > Self::SET_THRESHOLD as isize
        {
            return Type::invalid();
        }
        VectorF64Allocator::erase_wrap_iter(
            &raw mut results,
            __wrap_iter::<*const f64>::from_ptr(it),
            __wrap_iter::<*const f64>::from_ptr(VectorF64Allocator::end(&raw mut results)),
        );
        if VectorF64Allocator::empty(&raw const results) {
            return FloatType::<64>::only_special_values::<{ FloatType::<64>::KIND as u8 }>(special_values).base;
        }
        Self::set::<f64, { FloatType::<64>::KIND as u8 }>(
            &mut rt::scoped(VectorF64Allocator::new_move(&raw mut results)).0,
            special_values,
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn add(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l) || FloatType::<64>::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if FloatType::<64>::has_minus_zero(&raw const l) {
            l = FloatType::<64>::least_upper_bound(&raw const l, &FloatType::<64>::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if FloatType::<64>::has_minus_zero(&raw const r) {
            r = FloatType::<64>::least_upper_bound(&raw const r, &FloatType::<64>::constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyperAddClosure::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_17);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_17::construct::<FloatOperationTyperAddClosure<64>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<64>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<64>::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::<f64, 4>::index(&raw mut results, 0) = l_min + r_min;
        *array::<f64, 4>::index(&raw mut results, 1) = l_min + r_max;
        *array::<f64, 4>::index(&raw mut results, 2) = l_max + r_min;
        *array::<f64, 4>::index(&raw mut results, 3) = l_max + r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*array::<f64, 4>::index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return FloatType::<64>::only_special_values::<{ FloatType::<64>::KIND as u8 }>(special_values).base;
            }
        }
        let result_min = array_min_f64(&raw const results);
        let result_max = array_max_f64(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn subtract(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l) || FloatType::<64>::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if FloatType::<64>::has_minus_zero(&raw const l) {
            l = FloatType::<64>::least_upper_bound(&raw const l, &FloatType::<64>::constant(0.0), zone);
            maybe_minuszero = FloatType::<64>::contains(&raw const r, 0.0);
        }
        if FloatType::<64>::has_minus_zero(&raw const r) {
            r = FloatType::<64>::least_upper_bound(&raw const r, &FloatType::<64>::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = SubtractClosure::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_17);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_17::construct::<SubtractClosure<64>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<64>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<64>::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::<f64, 4>::index(&raw mut results, 0) = l_min - r_min;
        *array::<f64, 4>::index(&raw mut results, 1) = l_min - r_max;
        *array::<f64, 4>::index(&raw mut results, 2) = l_max - r_min;
        *array::<f64, 4>::index(&raw mut results, 3) = l_max - r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*array::<f64, 4>::index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
            }
        }
        let result_min = array_min_f64(&raw const results);
        let result_max = array_max_f64(&raw const results);
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn multiply(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l)
            || FloatType::<64>::has_nan(&raw const r)
            || (Self::is_zeroish(&raw const l)
                && (FloatType::<64>::min(&raw const r) == -Self::INF
                    || FloatType::<64>::max(&raw const r) == Self::INF))
            || (Self::is_zeroish(&raw const r)
                && (FloatType::<64>::min(&raw const l) == -Self::INF
                    || FloatType::<64>::max(&raw const r) == Self::INF));
        // Try to rule out -0.
        let maybe_minuszero = FloatType::<64>::has_minus_zero(&raw const l)
            || FloatType::<64>::has_minus_zero(&raw const r)
            || (Self::is_zeroish(&raw const l) && FloatType::<64>::min(&raw const r) < 0.0)
            || (Self::is_zeroish(&raw const r) && FloatType::<64>::min(&raw const l) < 0.0);
        if FloatType::<64>::has_minus_zero(&raw const l) {
            l = FloatType::<64>::least_upper_bound(&raw const l, &FloatType::<64>::constant(0.0), zone);
        }
        if FloatType::<64>::has_minus_zero(&raw const r) {
            r = FloatType::<64>::least_upper_bound(&raw const r, &FloatType::<64>::constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MultiplyClosure::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t, function_17);
                Self::product_set(&raw const l, &raw const r, special_values, zone, {
                    function_17::construct::<MultiplyClosure<64>>(t.p(), combine);
                    t.live()
                })
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<64>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<64>::minmax(&raw const r);
        let mut results = rt::room!(array<f64, 4>);
        *array::<f64, 4>::index(&raw mut results, 0) = l_min * r_min;
        *array::<f64, 4>::index(&raw mut results, 1) = l_min * r_max;
        *array::<f64, 4>::index(&raw mut results, 2) = l_max * r_min;
        *array::<f64, 4>::index(&raw mut results, 3) = l_max * r_max;
        for i in 0..4i32 {
            if isnan_f64(*array::<f64, 4>::index(&raw mut results, i as usize)) {
                return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
    pub unsafe fn divide(l: *const FloatType<64>, r: *const FloatType<64>, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if FloatType::<64>::is_only_nan(l) || FloatType::<64>::is_only_nan(r) {
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = DivideClosure::<64> { _empty: 0 };
        if FloatType::<64>::is_set(l) && FloatType::<64>::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_17);
                function_17::construct::<DivideClosure<64>>(t.p(), combine);
                Self::product_set(l, r, 0, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        let pair { first: l_min, second: l_max } = FloatType::<64>::minmax(l);
        let pair { first: r_min, second: r_max } = FloatType::<64>::minmax(r);
        let maybe_nan = FloatType::<64>::has_nan(l)
            || Self::is_zeroish(r)
            || ((l_min == -Self::INF || l_max == Self::INF) && (r_min == -Self::INF || r_max == Self::INF));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero =
            (FloatType::<64>::has_minus_zero(l) && r_max > 0.0) || (FloatType::<64>::contains(l, 0.0) && r_min < 0.0);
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
        let r_all_positive = r_min >= 0.0 && !FloatType::<64>::has_minus_zero(r);
        let r_all_negative = r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if r_min > 0.0 && !FloatType::<64>::has_minus_zero(r) {
                let mut results = rt::room!(array<f64, 4>);
                *array::<f64, 4>::index(&raw mut results, 0) = l_min / r_min;
                *array::<f64, 4>::index(&raw mut results, 1) = l_min / r_max;
                *array::<f64, 4>::index(&raw mut results, 2) = l_max / r_min;
                *array::<f64, 4>::index(&raw mut results, 3) = l_max / r_max;
                for res in
                    rt::values(array::<f64, 4>::begin(&raw mut results).__i, array::<f64, 4>::end(&raw mut results).__i)
                {
                    if isnan_f64(res) {
                        return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)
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
            } else if l_min >= 0.0 && !FloatType::<64>::has_minus_zero(l) {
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
        FloatType::<64>::any(special_values).base
    }

    #[inline]
    pub unsafe fn modulus(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l)
            || Self::is_zeroish(&raw const r)
            || FloatType::<64>::min(&raw const l) == -Self::INF
            || FloatType::<64>::max(&raw const l) == Self::INF;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = FloatType::<64>::min(&raw const l) < 0.0;
        if FloatType::<64>::has_minus_zero(&raw const l) {
            maybe_minuszero = true;
            l = FloatType::<64>::least_upper_bound(&raw const l, &FloatType::<64>::constant(0.0), zone);
        }
        if FloatType::<64>::has_minus_zero(&raw const r) {
            r = FloatType::<64>::least_upper_bound(&raw const r, &FloatType::<64>::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::is_integer_set(&raw const l) && Self::is_integer_set(&raw const r) {
            let pair { first: l_min, second: l_max } = FloatType::<64>::minmax(&raw const l);
            let pair { first: r_min, second: r_max } = FloatType::<64>::minmax(&raw const r);
            // l % r is:
            // - never greater than abs(l)
            // - never greater than abs(r) - 1
            let l_abs: f64 = rt::max(abs_f64(l_min), abs_f64(l_max));
            let mut r_abs: f64 = rt::max(abs_f64(r_min), abs_f64(r_max));
            // If rhs is 0, we can only produce NaN.
            if r_abs == 0.0 {
                return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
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
                return {
                    let mut t_4 = rt::room!([f64; 1]);
                    rt::temp!(t_3, VectorF64Allocator);
                    VectorF64Allocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<f64> {
                            __begin: {
                                t_4 = [min];
                                &raw const t_4
                            } as *const f64,
                            __size: 1,
                        },
                    );
                    Self::set::<f64, { FloatType::<64>::KIND as u8 }>(t_3.live(), special_values, zone).base
                };
            }
            return Self::range(min, max, special_values, zone).base;
        }
        // Otherwise, we give up.
        FloatType::<64>::any(special_values).base
    }

    #[inline]
    pub unsafe fn min(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l) || FloatType::<64>::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if FloatType::<64>::has_minus_zero(&raw const l) && !(FloatType::<64>::max(&raw const r) < 0.0) {
            maybe_minuszero = true;
            l = FloatType::<64>::least_upper_bound(&raw const l, &FloatType::<64>::constant(0.0), zone);
        }
        if FloatType::<64>::has_minus_zero(&raw const r) && !(FloatType::<64>::max(&raw const l) < 0.0) {
            maybe_minuszero = true;
            r = FloatType::<64>::least_upper_bound(&raw const r, &FloatType::<64>::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MinClosure::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_17);
                function_17::construct::<MinClosure<64>>(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<64>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<64>::minmax(&raw const r);
        let min: f64 = rt::min(l_min, r_min);
        let max: f64 = rt::min(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn max(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l) || FloatType::<64>::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if FloatType::<64>::has_minus_zero(&raw const l) && !(FloatType::<64>::min(&raw const r) > 0.0) {
            maybe_minuszero = true;
            l = FloatType::<64>::least_upper_bound(&raw const l, &FloatType::<64>::constant(0.0), zone);
        }
        if FloatType::<64>::has_minus_zero(&raw const r) && !(FloatType::<64>::min(&raw const l) > 0.0) {
            maybe_minuszero = true;
            r = FloatType::<64>::least_upper_bound(&raw const r, &FloatType::<64>::constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MaxClosure::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t, function_17);
                function_17::construct::<MaxClosure<64>>(t.p(), combine);
                Self::product_set(&raw const l, &raw const r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = FloatType::<64>::minmax(&raw const l);
        let pair { first: r_min, second: r_max } = FloatType::<64>::minmax(&raw const r);
        let min: f64 = rt::max(l_min, r_min);
        let max: f64 = rt::max(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn power(l: *const FloatType<64>, r: *const FloatType<64>, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if FloatType::<64>::is_only_nan(r) {
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        // x ** +-0 => 1.
        if FloatType::<64>::is_constant_with_value(r, 0.0) || FloatType::<64>::is_only_minus_zero(r) {
            return FloatType::<64>::constant(1.0).base;
        }
        if FloatType::<64>::is_only_nan(l) {
            // NaN ** 0 => 1.
            if FloatType::<64>::contains(r, 0.0) || FloatType::<64>::has_minus_zero(r) {
                return FloatType::<64>::set_initializer_list(
                    initializer_list::<f64> { __begin: &[1.0f64] as *const [f64; 1] as *const f64, __size: 1 },
                    FloatTypeSpecial::NaN as u32,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        }
        let mut maybe_nan = FloatType::<64>::has_nan(l) || FloatType::<64>::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if FloatType::<64>::contains(r, -Self::INF) || FloatType::<64>::contains(r, Self::INF) {
            if FloatType::<64>::contains(l, 1.0) || FloatType::<64>::contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if FloatType::<64>::min(l) < 0.0 && !Self::is_integer_set(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero = FloatType::<64>::min(l) < 0.0 || FloatType::<64>::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minus_zero { FloatTypeSpecial::MinusZero as u32 } else { 0 }
            | FloatType::<64>::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = PowerClosure::<64> { _empty: 0 };
        if FloatType::<64>::is_set(l) && FloatType::<64>::is_set(r) {
            let result: Type = {
                rt::temp!(t, function_17);
                function_17::construct::<PowerClosure<64>>(t.p(), combine);
                Self::product_set(l, r, special_values, zone, t.live())
            };
            if !Type::is_invalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        FloatType::<64>::any(special_values).base
    }

    #[inline]
    pub unsafe fn less_than(lhs: *const FloatType<64>, rhs: *const FloatType<64>, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if FloatType::<64>::is_only_special_values(lhs) {
            if FloatType::<64>::has_minus_zero(lhs) {
                can_be_true = !FloatType::<64>::is_only_special_values(rhs) && FloatType::<64>::max(rhs) > 0.0;
                can_be_false = FloatType::<64>::min(rhs) <= 0.0;
            }
        } else if FloatType::<64>::is_only_special_values(rhs) {
            if FloatType::<64>::has_minus_zero(rhs) {
                can_be_true = FloatType::<64>::min(lhs) < 0.0;
                can_be_false = FloatType::<64>::max(lhs) >= 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = FloatType::<64>::min(lhs) < FloatType::<64>::max(rhs);
            can_be_false = FloatType::<64>::max(lhs) >= FloatType::<64>::min(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || FloatType::<64>::has_nan(lhs) || FloatType::<64>::has_nan(rhs);
        if !can_be_true {
            return WordType::<32>::constant(0).base;
        }
        if !can_be_false {
            return WordType::<32>::constant(1).base;
        }
        WordType::<32>::set_initializer_list(
            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn less_than_or_equal(lhs: *const FloatType<64>, rhs: *const FloatType<64>, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if FloatType::<64>::is_only_special_values(lhs) {
            if FloatType::<64>::has_minus_zero(lhs) {
                can_be_true = (!FloatType::<64>::is_only_special_values(rhs) && FloatType::<64>::max(rhs) >= 0.0)
                    || FloatType::<64>::has_minus_zero(rhs);
                can_be_false = FloatType::<64>::min(rhs) < 0.0;
            }
        } else if FloatType::<64>::is_only_special_values(rhs) {
            if FloatType::<64>::has_minus_zero(rhs) {
                can_be_true = (!FloatType::<64>::is_only_special_values(lhs) && FloatType::<64>::min(lhs) <= 0.0)
                    || FloatType::<64>::has_minus_zero(lhs);
                can_be_false = FloatType::<64>::max(lhs) > 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = can_be_true || FloatType::<64>::min(lhs) <= FloatType::<64>::max(rhs);
            can_be_false = can_be_false || FloatType::<64>::max(lhs) > FloatType::<64>::min(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || FloatType::<64>::has_nan(lhs) || FloatType::<64>::has_nan(rhs);
        if !can_be_true {
            return WordType::<32>::constant(0).base;
        }
        if !can_be_false {
            return WordType::<32>::constant(1).base;
        }
        WordType::<32>::set_initializer_list(
            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
            zone,
        )
        .base
    }

    /// Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    /// restricted when the comparison is true. When the comparison is true, we
    /// learn: lhs cannot be >= rhs.max and rhs cannot be <= lhs.min and neither
    /// can be NaN.
    #[inline]
    pub unsafe fn restriction_for_less_than_true(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        // If either side is only NaN, this comparison can never be true.
        if FloatType::<64>::is_only_nan(lhs) || FloatType::<64>::is_only_nan(rhs) {
            return pair::with_u1_8(&mut Type::none(), &mut Type::none());
        }
        rt::local!(restrict_lhs = Type::construct());
        if FloatType::<64>::max(rhs) == -Self::INF {
            // There is no value for lhs that could make (lhs < -inf) true.
            *restrict_lhs = Type::none();
        } else {
            let max = next_smaller_f64(FloatType::<64>::max(rhs));
            let sv = if max >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_lhs = FloatType::<64>::range_with_min_u32(-Self::INF, max, sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if FloatType::<64>::min(lhs) == Self::INF {
            // There is no value for rhs that could make (inf < rhs) true.
            *restrict_rhs = Type::none();
        } else {
            let min = next_larger(FloatType::<64>::min(lhs));
            let sv = if min <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_rhs = FloatType::<64>::range_with_min_u32(min, Self::INF, sv, zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    /// restricted when the comparison is false. When the comparison is false, we
    /// learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn restriction_for_less_than_false(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if FloatType::<64>::has_nan(rhs) {
            *restrict_lhs =
                FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else {
            let lhs_sv = FloatTypeSpecial::NaN as u32
                | if FloatType::<64>::min(rhs) <= 0.0 {
                    FloatTypeSpecial::MinusZero
                } else {
                    FloatTypeSpecial::NoSpecialValues
                } as u32;
            *restrict_lhs =
                FloatType::<64>::range_with_min_u32(FloatType::<64>::min(rhs), Self::INF, lhs_sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if FloatType::<64>::has_nan(lhs) {
            *restrict_rhs =
                FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else {
            let rhs_sv = FloatTypeSpecial::NaN as u32
                | if FloatType::<64>::max(lhs) >= 0.0 {
                    FloatTypeSpecial::MinusZero
                } else {
                    FloatTypeSpecial::NoSpecialValues
                } as u32;
            *restrict_rhs =
                FloatType::<64>::range_with_min_u32(-Self::INF, FloatType::<64>::max(lhs), rhs_sv, zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    /// be restricted when the comparison is true. When the comparison is true, we
    /// learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min and neither can
    /// be NaN.
    #[inline]
    pub unsafe fn restriction_for_less_than_or_equal_true(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        // If either side is only NaN, this comparison can never be true.
        if FloatType::<64>::is_only_nan(lhs) || FloatType::<64>::is_only_nan(rhs) {
            return pair::with_u1_8(&mut Type::none(), &mut Type::none());
        }
        let lhs_sv = if FloatType::<64>::max(rhs) >= 0.0 {
            FloatTypeSpecial::MinusZero
        } else {
            FloatTypeSpecial::NoSpecialValues
        } as u32;
        let rhs_sv = if FloatType::<64>::min(lhs) <= 0.0 {
            FloatTypeSpecial::MinusZero
        } else {
            FloatTypeSpecial::NoSpecialValues
        } as u32;
        pair::<Type, Type>::with_u1_float64_type(
            &mut FloatType::<64>::range_with_min_u32(-Self::INF, FloatType::<64>::max(rhs), lhs_sv, zone),
            &mut FloatType::<64>::range_with_min_u32(FloatType::<64>::min(lhs), Self::INF, rhs_sv, zone),
        )
    }

    /// Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    /// be restricted when the comparison is false. When the comparison is false,
    /// we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn restriction_for_less_than_or_equal_false(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if FloatType::<64>::has_nan(rhs) {
            *restrict_lhs =
                FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else if FloatType::<64>::min(rhs) == Self::INF {
            // The only value for lhs that could make (lhs <= inf) false is NaN.
            *restrict_lhs = FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        } else {
            let min = next_larger(FloatType::<64>::min(rhs));
            let sv = FloatTypeSpecial::NaN as u32
                | if min <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_lhs = FloatType::<64>::range_with_min_u32(min, Self::INF, sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if FloatType::<64>::has_nan(lhs) {
            *restrict_rhs =
                FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else if FloatType::<64>::max(lhs) == -Self::INF {
            // The only value for rhs that could make (-inf <= rhs) false is NaN.
            *restrict_rhs = FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
        } else {
            let max = next_smaller_f64(FloatType::<64>::max(lhs));
            let sv = FloatTypeSpecial::NaN as u32
                | if max >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_rhs = FloatType::<64>::range_with_min_u32(-Self::INF, max, sv, zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }
}

impl<const BITS: usize> FloatOperationTyper<BITS> {
    #[inline]
    pub unsafe fn set<T: Copy, const N: u8>(
        elements: *mut vector<T, allocator<T>>,
        mut special_values: u32,
        zone: *mut Zone,
    ) -> FloatType<BITS>
    where
        T: Isnan,
        FloatOperationTyperSetClosure<BITS>: Call<T, bool, 0, (), 0>,
        *mut T: SortDispatch,
        __wrap_iter<*mut T>: Unique,
        Self: Range<T, BITS>,
        FloatType<BITS>: Set<T>,
    {
        if erase_if::<T, FloatOperationTyperSetClosure_2<BITS>>(
            elements,
            &FloatOperationTyperSetClosure_2::<BITS> { _empty: 0 },
        ) > 0
        {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if::<T, FloatOperationTyperSetClosure<BITS>>(
            elements,
            &FloatOperationTyperSetClosure::<BITS> { _empty: 0 },
        ) > 0
        {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort::<vector<T, allocator<T>>, __wrap_iter<*mut T>>(elements);
        vector::<T, allocator<T>>::erase_wrap_iter(
            elements,
            __wrap_iter::<*const T>::from_ptr(unique::<__wrap_iter<*mut T>>(
                vector::<T, allocator<T>>::begin(elements),
                vector::<T, allocator<T>>::end(elements),
            )),
            __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end(elements)),
        );
        if vector::<T, allocator<T>>::empty(elements) {
            return FloatType::only_special_values::<N>(special_values);
        }
        if vector::<T, allocator<T>>::size(elements) > FLOAT_TYPE_MAX_SET_SIZE as usize {
            return <Self as Range<T, BITS>>::range(
                *vector::<T, allocator<T>>::front(elements),
                *vector::<T, allocator<T>>::back(elements),
                special_values,
                zone,
            );
        }
        FloatType::<BITS>::set_u32::<T>(elements, special_values, zone)
    }

    #[inline]
    pub unsafe fn atan2(l: *const FloatType<BITS>, r: *const FloatType<BITS>, zone: *mut Zone) -> Type
    where
        FloatType<BITS>: Any,
    {
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        <FloatType<BITS> as Any>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyperSetClosure_2<const BITS: usize> {
    pub _empty: u8,
}

impl<const BITS: usize> FloatOperationTyperSetClosure_2<BITS> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, v: T) -> bool
    where
        T: Isnan,
    {
        <T as Isnan>::isnan(v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyperSetClosure<const BITS: usize> {
    pub _empty: u8,
}

impl FloatOperationTyperSetClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { is_minus_zero(v as f64) }
}

impl FloatOperationTyperSetClosure<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f64) -> bool { is_minus_zero(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyperProductSetClosure_3<const BITS: usize, T = f32> {
    pub r: *const FloatType<BITS>,
    pub results: *mut vector<T, allocator<T>>,
    pub combine: *mut function_4<T, T, T>,
}

impl FloatOperationTyperProductSetClosure_3<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, left: f32) {
        let mut j: i32 = 0;
        while j < FloatType::<32>::set_size((*this).r) {
            VectorF32Allocator::push_back_move_move(
                (*this).results,
                function_18::call_2((*this).combine, left, FloatType::<32>::set_element((*this).r, j)),
            );
            j += 1;
        }
        if FloatType::<32>::has_minus_zero((*this).r) {
            VectorF32Allocator::push_back_move_move(
                (*this).results,
                function_18::call_2((*this).combine, left, -0.0f64 as f32),
            );
        }
        if FloatType::<32>::has_nan((*this).r) {
            VectorF32Allocator::push_back_move_move(
                (*this).results,
                function_18::call_2((*this).combine, left, NAN_V_32),
            );
        }
    }
}

impl FloatOperationTyperProductSetClosure_3<64, f64> {
    #[inline]
    pub unsafe fn call(this: *const Self, left: f64) {
        let mut j: i32 = 0;
        while j < FloatType::<64>::set_size((*this).r) {
            VectorF64Allocator::push_back_move_move(
                (*this).results,
                function_17::call_2((*this).combine, left, FloatType::<64>::set_element((*this).r, j)),
            );
            j += 1;
        }
        if FloatType::<64>::has_minus_zero((*this).r) {
            VectorF64Allocator::push_back_move_move((*this).results, function_17::call_2((*this).combine, left, -0.0));
        }
        if FloatType::<64>::has_nan((*this).r) {
            VectorF64Allocator::push_back_move_move(
                (*this).results,
                function_17::call_2((*this).combine, left, NAN_V_64),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyperProductSetClosure<const BITS: usize> {
    pub _empty: u8,
}

impl<const BITS: usize> FloatOperationTyperProductSetClosure<BITS> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, v: T) -> bool
    where
        T: Isnan,
    {
        <T as Isnan>::isnan(v)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyperProductSetClosure_2<const BITS: usize> {
    pub _empty: u8,
}

impl FloatOperationTyperProductSetClosure_2<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { is_minus_zero(v as f64) }
}

impl FloatOperationTyperProductSetClosure_2<64> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f64) -> bool { is_minus_zero(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyperAddClosure<const BITS: usize> {
    pub _empty: u8,
}

impl FloatOperationTyperAddClosure<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a + b }
}

impl FloatOperationTyperAddClosure<64> {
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

pub trait Range<T, const BITS: usize>: Sized {
    unsafe fn range(min: T, max: T, special_values: u32, zone: *mut Zone) -> FloatType<BITS>;
}

impl Range<f32, 32> for FloatOperationTyper<32> {
    #[inline(always)]
    unsafe fn range(min: f32, max: f32, special_values: u32, zone: *mut Zone) -> FloatType<32> {
        FloatOperationTyper::<32>::range(min, max, special_values, zone)
    }
}

impl Range<f64, 64> for FloatOperationTyper<64> {
    #[inline(always)]
    unsafe fn range(min: f64, max: f64, special_values: u32, zone: *mut Zone) -> FloatType<64> {
        FloatOperationTyper::<64>::range(min, max, special_values, zone)
    }
}

impl<T: Copy, const BITS: usize> Call<T, bool, 0, (), 0> for FloatOperationTyperSetClosure_2<BITS>
where
    T: Isnan,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, v: T) -> bool { FloatOperationTyperSetClosure_2::<BITS>::call::<T>(this, v) }
}

impl Call<f32, bool, 0, (), 0> for FloatOperationTyperSetClosure<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: f32) -> bool { FloatOperationTyperSetClosure::<32>::call(this, v) }
}

impl Call<f64, bool, 0, (), 0> for FloatOperationTyperSetClosure<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: f64) -> bool { FloatOperationTyperSetClosure::<64>::call(this, v) }
}

impl<T: Copy, const BITS: usize> Call<T, bool, 0, (), 0> for FloatOperationTyperProductSetClosure<BITS>
where
    T: Isnan,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, v: T) -> bool { FloatOperationTyperProductSetClosure::<BITS>::call::<T>(this, v) }
}

impl Call<f32, bool, 0, (), 0> for FloatOperationTyperProductSetClosure_2<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: f32) -> bool { FloatOperationTyperProductSetClosure_2::<32>::call(this, v) }
}

impl Call<f64, bool, 0, (), 0> for FloatOperationTyperProductSetClosure_2<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: f64) -> bool { FloatOperationTyperProductSetClosure_2::<64>::call(this, v) }
}

impl tunable::Call<f32, f32, f32> for FloatOperationTyperAddClosure<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { FloatOperationTyperAddClosure::<32>::call(this, a, b) }
}

impl tunable::Call<f64, f64, f64> for FloatOperationTyperAddClosure<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { FloatOperationTyperAddClosure::<64>::call(this, a, b) }
}

impl tunable::Call<f32, f32, f32> for SubtractClosure<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { SubtractClosure::<32>::call(this, a, b) }
}

impl tunable::Call<f64, f64, f64> for SubtractClosure<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { SubtractClosure::<64>::call(this, a, b) }
}

impl tunable::Call<f32, f32, f32> for MultiplyClosure<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { MultiplyClosure::<32>::call(this, a, b) }
}

impl tunable::Call<f64, f64, f64> for MultiplyClosure<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { MultiplyClosure::<64>::call(this, a, b) }
}

impl tunable::Call<f32, f32, f32> for DivideClosure<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { DivideClosure::<32>::call(this, a, b) }
}

impl tunable::Call<f64, f64, f64> for DivideClosure<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { DivideClosure::<64>::call(this, a, b) }
}

impl tunable::Call<f32, f32, f32> for MinClosure<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { MinClosure::<32>::call(this, a, b) }
}

impl tunable::Call<f64, f64, f64> for MinClosure<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { MinClosure::<64>::call(this, a, b) }
}

impl tunable::Call<f32, f32, f32> for MaxClosure<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { MaxClosure::<32>::call(this, a, b) }
}

impl tunable::Call<f64, f64, f64> for MaxClosure<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { MaxClosure::<64>::call(this, a, b) }
}

impl tunable::Call<f32, f32, f32> for PowerClosure<32> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { PowerClosure::<32>::call(this, a, b) }
}

impl tunable::Call<f64, f64, f64> for PowerClosure<64> {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { PowerClosure::<64>::call(this, a, b) }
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
    pub type_refiner: function_114,
}

impl BranchRefinements {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_getter: *mut function_3<*mut OpIndex, Type>,
        type_refiner: *mut function_114,
    ) {
        (*this).type_getter = function_3::<*mut OpIndex, Type>::new_copy(type_getter);
        (*this).type_refiner = function_114::new_copy(type_refiner);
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
            return WordType::<64>::intersect(
                Type::as_word64(type_),
                &Typer::extend_word32_to_word64(Type::as_word32(refinement), zone),
                ResolutionMode::OverApproximate,
                zone,
            );
        }
        // We limit the values of {type} to those in {refinement}.
        WordType::<32>::intersect(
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
            RegisterRepresentationEnum::Word32 => WordType::<32>::any().base,
            RegisterRepresentationEnum::Word64 => WordType::<64>::any().base,
            RegisterRepresentationEnum::Float32 => {
                FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
            }
            RegisterRepresentationEnum::Float64 => {
                FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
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
        rt::object!(SmallVector<Type, 4>, tuple_types = <SmallVector<Type, 4>>::construct_5());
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
                    return FloatType::<32>::nan::<{ FloatType::<32>::KIND as u8 }>().base;
                }
                if is_minus_zero(Float32::get_scalar(value.float32()) as f64) {
                    return FloatType::<32>::minus_zero::<{ FloatType::<32>::KIND as u8 }>().base;
                }
                FloatType::<32>::constant(Float32::get_scalar(value.float32())).base
            }
            ConstantOpKind::Float64 => {
                if Float64::is_nan(value.float64()) {
                    return FloatType::<64>::nan::<{ FloatType::<64>::KIND as u8 }>().base;
                }
                if is_minus_zero(Float64::get_scalar(value.float64())) {
                    return FloatType::<64>::minus_zero::<{ FloatType::<64>::KIND as u8 }>().base;
                }
                FloatType::<64>::constant(Float64::get_scalar(value.float64())).base
            }
            ConstantOpKind::Word32 => WordType::<32>::constant(value.integral as u32).base,
            ConstantOpKind::Word64 => WordType::<64>::constant(value.integral).base,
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
                    WordType::<32>::any().base
                }
            }
        } else {
            match kind {
                WordBinopOpKind::Add => Self::type_word64_add(&raw const left_type, &raw const right_type, zone),
                WordBinopOpKind::Sub => Self::type_word64_sub(&raw const left_type, &raw const right_type, zone),
                _ => {
                    // TODO(nicohartmann@): Support remaining {kind}s.
                    WordType::<64>::any().base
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
            return WordType::<64>::any().base;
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
            return WordType::<64>::any().base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<32>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
            return FloatType::<64>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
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
                        &WordType::<32>::any().base,
                        &WordType::<32>::set_initializer_list(
                            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
                            zone,
                        )
                        .base,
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
                        &WordType::<64>::any().base,
                        &WordType::<32>::set_initializer_list(
                            initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
                            zone,
                        )
                        .base,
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
        if (0xC0000000 & WordType::<32>::unsigned_max(&raw const l)) == 0
            && (0xC0000000 & WordType::<32>::unsigned_max(&raw const r)) == 0
        {
            // Cannot overflow.
            return TupleType::tuple_type(&raw const value.base, &WordType::<32>::constant(0).base, zone).base;
        }
        // Special case for two constant inputs to figure out the overflow.
        if WordType::<32>::is_constant(&raw const l) && WordType::<32>::is_constant(&raw const r) {
            let msb_mask: u32 = 0x80000000;
            let l_msb =
                *optional::<u32>::deref_mut_3(&mut WordType::<32>::try_get_constant::<u32>(&raw const l)) & msb_mask;
            let r_msb =
                *optional::<u32>::deref_mut_3(&mut WordType::<32>::try_get_constant::<u32>(&raw const r)) & msb_mask;
            if l_msb != r_msb {
                // Different sign bits can never lead to an overflow.
                return TupleType::tuple_type(&raw const value.base, &WordType::<32>::constant(0).base, zone).base;
            }
            let value_msb =
                *optional::<u32>::deref_mut_3(&mut WordType::<32>::try_get_constant::<u32>(&raw const value))
                    & msb_mask;
            let overflow = if value_msb == l_msb { 0i32 } else { 1i32 } as u32;
            return TupleType::tuple_type(&raw const value.base, &WordType::<32>::constant(overflow).base, zone).base;
        }
        // Otherwise we accept some imprecision.
        TupleType::tuple_type(
            &raw const value.base,
            &WordType::<32>::set_initializer_list(
                initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
                zone,
            )
            .base,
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
                WordType::<32>::set_initializer_list(
                    initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
                    zone,
                )
                .base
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
                WordType::<32>::set_initializer_list(
                    initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
                    zone,
                )
                .base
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
                WordType::<32>::set_initializer_list(
                    initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
                    zone,
                )
                .base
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
                WordType::<32>::set_initializer_list(
                    initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
                    zone,
                )
                .base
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
                WordType::<32>::set_initializer_list(
                    initializer_list::<u32> { __begin: &[0u32, 1] as *const [u32; 2] as *const u32, __size: 2 },
                    zone,
                )
                .base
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
    pub unsafe fn extend_word32_to_word64(t: *const WordType<32>, zone: *mut Zone) -> WordType<64> {
        // We cannot infer much, but the lower bound of the word32 is also the lower
        // bound of the word64 type.
        if WordType::<32>::is_wrapping(t) {
            return WordType::<64>::any();
        }
        WordType::<64>::range_with_from(WordType::<32>::unsigned_min(t) as usize, usize::MAX, zone)
    }

    #[inline]
    pub unsafe fn truncate_word32_input(
        input: *const Type,
        implicit_word64_narrowing: bool,
        zone: *mut Zone,
    ) -> WordType<32> {
        if Type::is_any(input) {
            if Self::allow_invalid_inputs() {
                return WordType::<32>::any();
            }
        } else if Type::is_word32(input) {
            return *Type::as_word32(input);
        } else if Type::is_word64(input) && implicit_word64_narrowing {
            // The input is implicitly converted to word32.
            let w64 = Type::as_word64(input);
            if WordType::<64>::is_set(w64) {
                rt::object!(SmallVector<u32, 16>, elements = <SmallVector<u32, 16>>::construct());
                let range = WordType::<64>::set_elements::<usize>(w64);
                for e in rt::values(range.begin(), range.end()) {
                    <SmallVector<u32, 16>>::push_back(elements, e as u32);
                }
                return {
                    rt::temp!(t, SmallVector<u32, 16>);
                    <SmallVector<u32, 16>>::construct_move::<{ INLINE_SIZE_16 }, 0>(t.p(), elements);
                    WordOperationTyper::<32>::from_elements(t.live(), zone)
                };
            }
            if WordType::<64>::is_any(w64) || WordType::<64>::is_wrapping(w64) {
                return WordType::<32>::any();
            }
            if WordType::<64>::range_to(w64) <= u32::MAX as usize {
                return WordType::<32>::range_with_from(
                    WordType::<64>::range_from(w64) as u32,
                    WordType::<64>::range_to(w64) as u32,
                    zone,
                );
            }
            // TODO(nicohartmann@): Might compute a more precise range here.
            return WordType::<32>::any();
        }
        {
            rt::temp!(t, basic_string<i8>);
            fatal!(
                c"Missing proper type for TruncateWord32Input. Type is: %s".as_ptr(),
                <basic_string<i8>>::c_str({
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
        function_114::destroy(&raw mut (*this).type_refiner);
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
        rt::object!(s = basic_stringstream::construct());
        print_type_kind((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, expected);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            fatal!(
                c"Missing proper type (%s). Type is: %s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), s);
                    t.live()
                }),
                <basic_string<i8>>::c_str({
                    Type::to_string(t_2.p(), input);
                    t_2.live()
                })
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
                function_114::call_5(
                    &raw const (*this).type_refiner,
                    ComparisonOp::left::<index::Any>(comparison).base,
                    &Type::none(),
                );
                function_114::call_5(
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
                        FloatType::<64>::intersect(&raw const l, Type::as_float64(l_restrict), zone)
                    };
                    *r_refined = if Type::is_none(r_restrict) {
                        Type::none()
                    } else {
                        FloatType::<64>::intersect(&raw const r, Type::as_float64(r_restrict), zone)
                    };
                }
                _ => return,
            }
            // In some cases, the refined type is not a subtype of the old type,
            // because it cannot be represented precisely. In this case we keep the
            // old type to be stable.
            if Type::is_subtype_of(l_refined, &raw const lhs) {
                function_114::call_5(
                    &raw const (*this).type_refiner,
                    ComparisonOp::left::<index::Any>(comparison).base,
                    l_refined,
                );
            }
            if Type::is_subtype_of(r_refined, &raw const rhs) {
                function_114::call_5(
                    &raw const (*this).type_refiner,
                    ComparisonOp::right::<index::Any>(comparison).base,
                    r_refined,
                );
            }
        }
    }
}
