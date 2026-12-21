// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.cc, src/compiler/turboshaft/typer.h

use crate::lib::math;
use crate::lib::algorithm::{CallWithValue, SortDispatch, __equal_to, unique};
use crate::lib::array::array;
use crate::lib::functional::{__policy_storage, function_2, function_4, function_5};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance};
use crate::lib::math::{abs_f64, isfinite, isfinite_f64, isnan, isnan_f64, modf};
use crate::lib::memory::allocator;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::type_traits::{
    CallWithF32, CallWithF32_2, CallWithF32_3, CallWithF32_4, CallWithF32_5, CallWithF32_6, CallWithF32_7,
};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::container_utils::{erase_if, sort};
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{
    ComparisonOp, ComparisonOpKind, ConstantOpKind, ConstantOpStorage, FloatBinopOpKind, Operation, OperationT,
    OverflowCheckedBinopOpKind, WordBinopOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, RegisterRepresentation, RegisterRepresentationEnum, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::type_parser::Range;
use crate::src::compiler::turboshaft::types::{
    FLOAT_TYPE_MAX_SET_SIZE, Float32Type, Float64Type, FloatType, FloatTypeSpecial, MAX_SET_SIZE, NAN_V_32, NAN_V_64,
    RangeFrom, RangeTo, ResolutionMode, Set, SubKind_2, TupleType, Type, TypeKind, Word32Type, Word64Type, WordType,
    is_minus_zero_f32, is_minus_zero_f64, next_larger, next_larger_u32, next_smaller_f32, next_smaller_f64,
    next_smaller_u32, print_type_kind,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::numbers::ieee754::pow;
use crate::src::zone::zone::Zone;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Returns the array's least element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_min_f64(a: Ptr<array<f64, 4>>) -> f64 {
    // DCHECK_NE(0, N);
    let mut x: f64 = f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*a.index(i)) {
            x = rt::min(*a.index(i), x);
        }
    }
    // DCHECK(!std::isnan(x));
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_min_f32(a: Ptr<array<f32, 4>>) -> f32 {
    // DCHECK_NE(0, N);
    let mut x: f32 = f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*a.index(i)) {
            x = rt::min(*a.index(i), x);
        }
    }
    // DCHECK(!std::isnan(x));
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

/// Returns the array's greatest element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_max_f64(a: Ptr<array<f64, 4>>) -> f64 {
    // DCHECK_NE(0, N);
    let mut x: f64 = -f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*a.index(i)) {
            x = rt::max(*a.index(i), x);
        }
    }
    // DCHECK(!std::isnan(x));
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_max_f32(a: Ptr<array<f32, 4>>) -> f32 {
    // DCHECK_NE(0, N);
    let mut x: f32 = -f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*a.index(i)) {
            x = rt::max(*a.index(i), x);
        }
    }
    // DCHECK(!std::isnan(x));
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

    /// This function tries to find a somewhat reasonable range for a given set of
    /// values. If the elements span no more than half of the range, we just
    /// construct the range from min(elements) to max(elements) Otherwise, we
    /// consider a wrapping range because it is likely that there is a larger gap
    /// in the middle of the elements. For that, we start with a wrapping range
    /// from max(elements) to min(elements) and then incrementally add another
    /// element either by increasing the 'to' or decreasing the 'from' of the
    /// range, whichever leads to a smaller range.
    #[inline]
    pub unsafe fn make_range_vector(elements: Vector<u32>) -> pair<u32, u32> {
        // DCHECK(!elements.empty());
        // DCHECK(detail::is_unique_and_sorted(elements));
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
        if Self::is_wrapping_from(from, to) {
            Self::MAX.wrapping_sub(from).wrapping_add(to)
        } else {
            to.wrapping_sub(from)
        }
    }

    #[inline]
    pub unsafe fn is_wrapping_from(from: u32, to: u32) -> bool { from > to }

    #[inline]
    pub unsafe fn add(lhs: Ptr<Word32Type>, rhs: Ptr<Word32Type>, zone: Ptr<Zone>) -> Word32Type {
        if lhs.is_any() || rhs.is_any() {
            return Word32Type::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if lhs.is_set() && rhs.is_set() {
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct());
            let mut i: i32 = 0;
            while i < lhs.set_size() {
                let mut j: i32 = 0;
                while j < rhs.set_size() {
                    result_elements.push_back(lhs.set_element(i).wrapping_add(rhs.set_element(j)));
                    j += 1;
                }
                i += 1;
            }
            rt::object!(SmallVector<u32, 16>, t = <SmallVector<u32, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(result_elements));
            return Self::from_elements(t, zone);
        }
        // Otherwise just construct a range.
        let x = Self::make_range::<u32>(lhs);
        let y = Self::make_range::<u32>(rhs);
        // If the result would not be a complete range, we compute it.
        // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
        // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
        // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
        if Self::distance(x).wrapping_add(1) < Self::MAX.wrapping_sub(Self::distance(y)) {
            return Word32Type::range_with_from(x.first.wrapping_add(y.first), x.second.wrapping_add(y.second), zone);
        }
        Word32Type::any()
    }

    #[inline]
    pub unsafe fn subtract(lhs: Ptr<Word32Type>, rhs: Ptr<Word32Type>, zone: Ptr<Zone>) -> Word32Type {
        if lhs.is_any() || rhs.is_any() {
            return Word32Type::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if lhs.is_set() && rhs.is_set() {
            rt::object!(SmallVector<u32, 16>, result_elements = <SmallVector<u32, 16>>::construct());
            let mut i: i32 = 0;
            while i < lhs.set_size() {
                let mut j: i32 = 0;
                while j < rhs.set_size() {
                    result_elements.push_back(lhs.set_element(i).wrapping_sub(rhs.set_element(j)));
                    j += 1;
                }
                i += 1;
            }
            rt::object!(SmallVector<u32, 16>, t = <SmallVector<u32, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(result_elements));
            return Self::from_elements(t, zone);
        }
        // Otherwise just construct a range.
        let x = Self::make_range::<u32>(lhs);
        let y = Self::make_range::<u32>(rhs);
        if !Self::is_wrapping(x) && !Self::is_wrapping(y) {
            // If the result would not be a complete range, we compute it.
            // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
            // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
            // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
            if Self::distance(x).wrapping_add(1) < Self::MAX.wrapping_sub(Self::distance(y)) {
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
    pub unsafe fn unsigned_less_than(lhs: Ptr<Word32Type>, rhs: Ptr<Word32Type>, zone: Ptr<Zone>) -> Word32Type {
        let can_be_true = lhs.unsigned_min() < rhs.unsigned_max();
        let can_be_false = lhs.unsigned_max() >= rhs.unsigned_min();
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
        lhs: Ptr<Word32Type>,
        rhs: Ptr<Word32Type>,
        zone: Ptr<Zone>,
    ) -> Word32Type {
        let can_be_true = lhs.unsigned_min() <= rhs.unsigned_max();
        let can_be_false = lhs.unsigned_max() > rhs.unsigned_min();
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
        lhs: Ptr<Word32Type>,
        rhs: Ptr<Word32Type>,
        zone: Ptr<Zone>,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if rhs.unsigned_max() == 0 {
            // There is no value for lhs that could make (lhs < 0) true.
            *restrict_lhs.m() = Type::none();
        } else {
            *restrict_lhs.m() = Word32Type::range_with_from(0, next_smaller_u32(rhs.unsigned_max()), zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if lhs.unsigned_min() == Self::MAX {
            // There is no value for rhs that could make (max < rhs) true.
            *restrict_rhs.m() = Type::none();
        } else {
            *restrict_rhs.m() = Word32Type::range_with_from(next_larger_u32(lhs.unsigned_min()), Self::MAX, zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <
    /// rhs) can be restricted when the comparison is false. When the comparison is
    /// false, we learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_false(
        lhs: Ptr<Word32Type>,
        rhs: Ptr<Word32Type>,
        zone: Ptr<Zone>,
    ) -> pair<Type, Type> {
        pair::<Type, Type>::with_u1_type_word32_type(
            Ptr::to(&mut Word32Type::range_with_from(rhs.unsigned_min(), Self::MAX, zone)),
            Ptr::to(&mut Word32Type::range_with_from(0, lhs.unsigned_max(), zone)),
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <=
    /// rhs) can be restricted when the comparison is true. When the comparison is
    /// true, we learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_or_equal_true(
        lhs: Ptr<Word32Type>,
        rhs: Ptr<Word32Type>,
        zone: Ptr<Zone>,
    ) -> pair<Type, Type> {
        pair::<Type, Type>::with_u1_type_word32_type(
            Ptr::to(&mut Word32Type::range_with_from(0, rhs.unsigned_max(), zone)),
            Ptr::to(&mut Word32Type::range_with_from(lhs.unsigned_min(), Self::MAX, zone)),
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <=
    /// rhs) can be restricted when the comparison is false. When the comparison is
    /// false, we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn restriction_for_unsigned_less_than_or_equal_false(
        lhs: Ptr<Word32Type>,
        rhs: Ptr<Word32Type>,
        zone: Ptr<Zone>,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if rhs.unsigned_min() == Self::MAX {
            // There is no value for lhs that could make (lhs <= max) false.
            *restrict_lhs.m() = Type::none();
        } else {
            *restrict_lhs.m() = Word32Type::range_with_from(next_larger_u32(rhs.unsigned_min()), Self::MAX, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if lhs.unsigned_max() == 0 {
            // There is no value for rhs that could make (0 <= rhs) false.
            *restrict_rhs.m() = Type::none();
        } else {
            *restrict_rhs.m() = Word32Type::range_with_from(0, next_smaller_u32(lhs.unsigned_max()), zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }

    /// widen_maximal widens one of the boundary to the extreme immediately.
    #[inline]
    pub unsafe fn widen_maximal(old_type: Ptr<Word32Type>, new_type: Ptr<Word32Type>, zone: Ptr<Zone>) -> Word32Type {
        if new_type.is_any() {
            return *new_type;
        }
        if old_type.is_wrapping() || new_type.is_wrapping() {
            return Word32Type::any();
        }
        let mut result_from = new_type.unsigned_min();
        if result_from < old_type.unsigned_min() {
            result_from = 0;
        }
        let mut result_to = new_type.unsigned_max();
        if result_to > old_type.unsigned_max() {
            result_to = u32::MAX;
        }
        Word32Type::range_with_from(result_from, result_to, zone)
    }
}

impl WordOperationTyper<64> {
    pub const MAX: usize = usize::MAX;

    #[inline]
    pub unsafe fn make_range_vector(elements: Vector<usize>) -> pair<usize, usize> {
        // DCHECK(!elements.empty());
        // DCHECK(detail::is_unique_and_sorted(elements));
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
        if Self::is_wrapping_from(from, to) {
            Self::MAX.wrapping_sub(from).wrapping_add(to)
        } else {
            to.wrapping_sub(from)
        }
    }

    #[inline]
    pub unsafe fn is_wrapping_from(from: usize, to: usize) -> bool { from > to }

    #[inline]
    pub unsafe fn add(lhs: Ptr<Word64Type>, rhs: Ptr<Word64Type>, zone: Ptr<Zone>) -> Word64Type {
        if lhs.is_any() || rhs.is_any() {
            return Word64Type::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if lhs.is_set() && rhs.is_set() {
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct());
            let mut i: i32 = 0;
            while i < lhs.set_size() {
                let mut j: i32 = 0;
                while j < rhs.set_size() {
                    result_elements.push_back(lhs.set_element(i).wrapping_add(rhs.set_element(j)));
                    j += 1;
                }
                i += 1;
            }
            rt::object!(SmallVector<usize, 16>, t = <SmallVector<usize, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(result_elements));
            return Self::from_elements(t, zone);
        }
        // Otherwise just construct a range.
        let x = Self::make_range::<usize>(lhs);
        let y = Self::make_range::<usize>(rhs);
        // If the result would not be a complete range, we compute it.
        // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
        // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
        // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
        if Self::distance(x).wrapping_add(1) < Self::MAX.wrapping_sub(Self::distance(y)) {
            return Word64Type::range_with_from(x.first.wrapping_add(y.first), x.second.wrapping_add(y.second), zone);
        }
        Word64Type::any()
    }

    #[inline]
    pub unsafe fn subtract(lhs: Ptr<Word64Type>, rhs: Ptr<Word64Type>, zone: Ptr<Zone>) -> Word64Type {
        if lhs.is_any() || rhs.is_any() {
            return Word64Type::any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if lhs.is_set() && rhs.is_set() {
            rt::object!(SmallVector<usize, 16>, result_elements = <SmallVector<usize, 16>>::construct());
            let mut i: i32 = 0;
            while i < lhs.set_size() {
                let mut j: i32 = 0;
                while j < rhs.set_size() {
                    result_elements.push_back(lhs.set_element(i).wrapping_sub(rhs.set_element(j)));
                    j += 1;
                }
                i += 1;
            }
            rt::object!(SmallVector<usize, 16>, t = <SmallVector<usize, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(result_elements));
            return Self::from_elements(t, zone);
        }
        // Otherwise just construct a range.
        let x = Self::make_range::<usize>(lhs);
        let y = Self::make_range::<usize>(rhs);
        if !Self::is_wrapping(x) && !Self::is_wrapping(y) {
            // If the result would not be a complete range, we compute it.
            // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
            // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
            // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
            if Self::distance(x).wrapping_add(1) < Self::MAX.wrapping_sub(Self::distance(y)) {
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
    pub unsafe fn unsigned_less_than(lhs: Ptr<Word64Type>, rhs: Ptr<Word64Type>, zone: Ptr<Zone>) -> Word32Type {
        let can_be_true = lhs.unsigned_min() < rhs.unsigned_max();
        let can_be_false = lhs.unsigned_max() >= rhs.unsigned_min();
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
        lhs: Ptr<Word64Type>,
        rhs: Ptr<Word64Type>,
        zone: Ptr<Zone>,
    ) -> Word32Type {
        let can_be_true = lhs.unsigned_min() <= rhs.unsigned_max();
        let can_be_false = lhs.unsigned_max() > rhs.unsigned_min();
        if !can_be_true {
            return Word32Type::constant(0);
        }
        if !can_be_false {
            return Word32Type::constant(1);
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone)
    }

    #[inline]
    pub unsafe fn widen_maximal(old_type: Ptr<Word64Type>, new_type: Ptr<Word64Type>, zone: Ptr<Zone>) -> Word64Type {
        if new_type.is_any() {
            return *new_type;
        }
        if old_type.is_wrapping() || new_type.is_wrapping() {
            return Word64Type::any();
        }
        let mut result_from = new_type.unsigned_min();
        if result_from < old_type.unsigned_min() {
            result_from = 0;
        }
        let mut result_to = new_type.unsigned_max();
        if result_to > old_type.unsigned_max() {
            result_to = usize::MAX;
        }
        Word64Type::range_with_from(result_from, result_to, zone)
    }
}

impl<const BITS: usize> WordOperationTyper<BITS> {
    #[inline]
    pub unsafe fn from_elements<T: Copy>(elements: Ptr<SmallVector<T, 16>>, zone: Ptr<Zone>) -> WordType<BITS>
    where
        Ptr<T>: SortDispatch,
        __equal_to: CallWithValue<T, T, T, T>,
        WordType<BITS>: Set<T> + Range<T>,
        Self: MakeRange<T>,
    {
        sort::<_, Ptr<T>>(elements);
        let it = unique(elements.begin_mut(), elements.end_mut());
        elements.pop_back(distance(it, elements.end_mut()) as usize);
        // DCHECK(!elements.empty());
        if elements.size() <= MAX_SET_SIZE as usize {
            return WordType::<BITS>::set::<16, T>(elements, zone);
        }
        let range = <Self as MakeRange<T>>::make_range(vector_of::<_, T, SmallVector<T, 16>>(elements).to_vector());
        let result = <WordType<BITS> as Range<T>>::range(range.first, range.second, zone);
        // DCHECK(base::all_of(elements, [&](word_t e) { return result.Contains(e); }));
        result
    }

    #[inline]
    pub unsafe fn make_range<T: Copy>(t: Ptr<WordType<BITS>>) -> pair<T, T>
    where
        WordType<BITS>: SubKind_2 + RangeFrom<T> + RangeTo<T>,
        Self: MakeRange<T>,
    {
        if t.is_range() {
            return t.range::<T>();
        }
        // DCHECK(t.is_set());
        <Self as MakeRange<T>>::make_range(t.set_elements::<T>())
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

pub trait MakeRange<T>: Sized {
    unsafe fn make_range(elements: Vector<T>) -> pair<T, T>;
}

rt::forward!(WordOperationTyper<32> as MakeRange<u32>: make_range(elements: Vector<u32>) -> pair<u32, u32> = Self::make_range_vector);
rt::forward!(WordOperationTyper<64> as MakeRange<usize>: make_range(elements: Vector<usize>) -> pair<usize, usize> = Self::make_range_vector);

pub trait Distance<T>: Sized {
    unsafe fn distance(from: T, to: T) -> T;
}

rt::forward!(WordOperationTyper<32> as Distance<u32>: distance(from: u32, to: u32) -> u32 = Self::distance_from);
rt::forward!(WordOperationTyper<64> as Distance<usize>: distance(from: usize, to: usize) -> usize = Self::distance_from);

pub trait IsWrapping<T>: Sized {
    unsafe fn is_wrapping(from: T, to: T) -> bool;
}

rt::forward!(WordOperationTyper<32> as IsWrapping<u32>: is_wrapping(from: u32, to: u32) -> bool = Self::is_wrapping_from);
rt::forward!(WordOperationTyper<64> as IsWrapping<usize>: is_wrapping(from: usize, to: usize) -> bool = Self::is_wrapping_from);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper<const BITS: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper<32> {
    pub const INF: f32 = f32::INFINITY;

    pub const SET_THRESHOLD: i32 = FLOAT_TYPE_MAX_SET_SIZE;

    #[inline]
    pub unsafe fn range(min: f32, max: f32, special_values: u32, zone: Ptr<Zone>) -> Float32Type {
        // DCHECK_LE(min, max);
        // DCHECK_IMPLIES(detail::is_minus_zero(min), (special_values & type_t::kMinusZero));
        // DCHECK_IMPLIES(detail::is_minus_zero(max), (special_values & type_t::kMinusZero));
        if min == max {
            return Self::set(
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[min + 0.0]))).0),
                special_values,
                zone,
            );
        }
        Float32Type::range_with_min_u32(min, max, special_values, zone)
    }

    #[inline]
    pub unsafe fn set(
        elements: Ptr<vector<f32, allocator<f32>>>,
        mut special_values: u32,
        zone: Ptr<Zone>,
    ) -> Float32Type {
        if erase_if(elements, |v: f32| isnan(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if(elements, |v: f32| is_minus_zero(v as f64)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort(elements);
        elements.erase_wrap_iter(
            __wrap_iter::from_ptr(unique(elements.begin_mut(), elements.end_mut())),
            __wrap_iter::from_ptr(elements.end_mut()),
        );
        if elements.empty() {
            // DCHECK_NE(0, special_values);
            return Float32Type::only_special_values::<{ Float32Type::KIND as u8 }>(special_values);
        }
        if elements.size() > FLOAT_TYPE_MAX_SET_SIZE as usize {
            return Self::range(*elements.front_mut(), *elements.back_mut(), special_values, zone);
        }
        Float32Type::set_u32(elements, special_values, zone)
    }

    /// Check if the elements in the set are all integers. This ignores special
    /// values (NaN, -0)!
    #[inline]
    pub unsafe fn is_integer_set(t: Ptr<Float32Type>) -> bool {
        if !t.is_set() {
            return false;
        }
        let size = t.set_size();
        // DCHECK_LT(0, size);
        let mut unused_ipart = 0.0f32;
        let min = t.set_element(0);
        if modf(min, unused_ipart.p()) as f64 != 0.0 {
            return false;
        }
        if min == -Self::INF {
            return false;
        }
        let max = t.set_element(size.wrapping_sub(1));
        if modf(max, unused_ipart.p()) as f64 != 0.0 {
            return false;
        }
        if max == Self::INF {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if modf(t.set_element(i), unused_ipart.p()) as f64 != 0.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_zeroish(l: Ptr<Float32Type>) -> bool { l.has_nan() || l.has_minus_zero() || l.contains(0.0) }

    /// Tries to construct the product of two sets where values are generated using
    /// {combine}. Returns Type::invalid() if a set cannot be constructed (e.g.
    /// because the result exceeds the maximal number of set elements).
    #[inline]
    pub unsafe fn product_set(
        l: Ptr<Float32Type>,
        r: Ptr<Float32Type>,
        mut special_values: u32,
        zone: Ptr<Zone>,
        combine: Ptr<function_4<f32, f32, f32>>,
    ) -> Type {
        // DCHECK(l.is_set());
        // DCHECK(r.is_set());
        rt::scoped!(vector<f32, allocator<f32>>, results = vector::<f32, allocator<f32>>::new());
        let combine_with_left = {
            let results = results.p();
            move |left: f32| {
                let mut j: i32 = 0;
                while j < r.set_size() {
                    results.push_back_move(combine.call_2(left, r.set_element(j)));
                    j += 1;
                }
                if r.has_minus_zero() {
                    results.push_back_move(combine.call_2(left, -0.0f64 as f32));
                }
                if r.has_nan() {
                    results.push_back_move(combine.call_2(left, NAN_V_32));
                }
            }
        };
        let mut i: i32 = 0;
        while i < l.set_size() {
            combine_with_left(l.set_element(i));
            i += 1;
        }
        if l.has_minus_zero() {
            combine_with_left(-0.0f64 as f32);
        }
        if l.has_nan() {
            combine_with_left(NAN_V_32);
        }
        if erase_if(results.p(), |v: f32| isnan(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if(results.p(), |v: f32| is_minus_zero(v as f64)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort(results.p());
        let it = unique(results.begin_mut(), results.end_mut());
        if distance(results.begin_mut(), it) > Self::SET_THRESHOLD as isize {
            return Type::invalid();
        }
        results.erase_wrap_iter(__wrap_iter::from_ptr(it), __wrap_iter::from_ptr(results.end_mut()));
        if results.empty() {
            return Float32Type::only_special_values::<{ Float32Type::KIND as u8 }>(special_values).base;
        }
        Self::set(Ptr::to(&mut rt::scoped(vector::new_move(results.p())).0), special_values, zone).base
    }

    #[inline]
    pub unsafe fn add(mut l: Float32Type, mut r: Float32Type, zone: Ptr<Zone>) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if l.is_only_nan() || r.is_only_nan() {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || r.has_nan();
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if l.has_minus_zero() {
            l = Float32Type::least_upper_bound(l.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        } else {
            maybe_minuszero = false;
        }
        if r.has_minus_zero() {
            r = Float32Type::least_upper_bound(r.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = AddClosure::<32> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f32, f32, f32>, t = function_4::<f32, f32, f32>::construct::<AddClosure<32>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let results = rt::room!(array<f32, 4>);
        *results.index_mut(0).m() = l_min + r_min;
        *results.index_mut(1).m() = l_min + r_max;
        *results.index_mut(2).m() = l_max + r_min;
        *results.index_mut(3).m() = l_max + r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*results.index_mut(i as usize)) {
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
        let result_min = array_min_f32(results.p());
        let result_max = array_max_f32(results.p());
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn subtract(mut l: Float32Type, mut r: Float32Type, zone: Ptr<Zone>) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if l.is_only_nan() || r.is_only_nan() {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || r.has_nan();
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if l.has_minus_zero() {
            l = Float32Type::least_upper_bound(l.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
            maybe_minuszero = r.contains(0.0);
        }
        if r.has_minus_zero() {
            r = Float32Type::least_upper_bound(r.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = SubtractClosure::<32> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f32, f32, f32>, t = function_4::<f32, f32, f32>::construct::<SubtractClosure<32>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let results = rt::room!(array<f32, 4>);
        *results.index_mut(0).m() = l_min - r_min;
        *results.index_mut(1).m() = l_min - r_max;
        *results.index_mut(2).m() = l_max - r_min;
        *results.index_mut(3).m() = l_max - r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*results.index_mut(i as usize)) {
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
        let result_min = array_min_f32(results.p());
        let result_max = array_max_f32(results.p());
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn multiply(mut l: Float32Type, mut r: Float32Type, zone: Ptr<Zone>) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if l.is_only_nan() || r.is_only_nan() {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan()
            || r.has_nan()
            || (Self::is_zeroish(l.p()) && (r.min() == -Self::INF || r.max() == Self::INF))
            || (Self::is_zeroish(r.p()) && (l.min() == -Self::INF || r.max() == Self::INF));
        // Try to rule out -0.
        let maybe_minuszero = l.has_minus_zero()
            || r.has_minus_zero()
            || (Self::is_zeroish(l.p()) && (r.min() as f64) < 0.0)
            || (Self::is_zeroish(r.p()) && (l.min() as f64) < 0.0);
        if l.has_minus_zero() {
            l = Float32Type::least_upper_bound(l.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        if r.has_minus_zero() {
            r = Float32Type::least_upper_bound(r.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MultiplyClosure::<32> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f32, f32, f32>, t = function_4::<f32, f32, f32>::construct::<MultiplyClosure<32>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let results = rt::room!(array<f32, 4>);
        *results.index_mut(0).m() = l_min * r_min;
        *results.index_mut(1).m() = l_min * r_max;
        *results.index_mut(2).m() = l_max * r_min;
        *results.index_mut(3).m() = l_max * r_max;
        for i in 0..4i32 {
            if isnan(*results.index_mut(i as usize)) {
                return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
            }
        }
        let mut result_min = array_min_f32(results.p());
        let mut result_max = array_max_f32(results.p());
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
    pub unsafe fn divide(l: Ptr<Float32Type>, r: Ptr<Float32Type>, zone: Ptr<Zone>) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if l.is_only_nan() || r.is_only_nan() {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = DivideClosure::<32> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f32, f32, f32>, t = function_4::<f32, f32, f32>::construct::<DivideClosure<32>>(combine));
                Self::product_set(l, r, 0, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let maybe_nan = l.has_nan()
            || Self::is_zeroish(r)
            || ((l_min == -Self::INF || l_max == Self::INF) && (r_min == -Self::INF || r_max == Self::INF));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero = (l.has_minus_zero() && r_max > 0.0) || (l.contains(0.0) && r_min < 0.0);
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
        let r_all_positive = r_min >= 0.0 && !r.has_minus_zero();
        let r_all_negative = r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if r_min > 0.0 && !r.has_minus_zero() {
                let results = rt::room!(array<f32, 4>);
                *results.index_mut(0).m() = l_min / r_min;
                *results.index_mut(1).m() = l_min / r_max;
                *results.index_mut(2).m() = l_max / r_min;
                *results.index_mut(3).m() = l_max / r_max;
                for res in rt::values(results.begin_mut().__i, results.end_mut().__i) {
                    if isnan(res) {
                        return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)
                            .base;
                    }
                }
                let result_min = array_min_f32(results.p());
                let result_max = array_max_f32(results.p());
                return Self::range(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f32(0.0), special_values, zone).base;
                } else {
                    // DCHECK(r_all_negative);
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                }
            } else if l_min >= 0.0 && !l.has_minus_zero() {
                if r_all_positive {
                    // All values are positive.
                    // DCHECK_EQ(special_values & type_t::kMinusZero, 0);
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                } else {
                    // DCHECK(r_all_negative);
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f32(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        Float32Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn modulus(mut l: Float32Type, mut r: Float32Type, zone: Ptr<Zone>) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if l.is_only_nan() || r.is_only_nan() {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || Self::is_zeroish(r.p()) || l.min() == -Self::INF || l.max() == Self::INF;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = l.min() < 0.0;
        if l.has_minus_zero() {
            maybe_minuszero = true;
            l = Float32Type::least_upper_bound(l.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        if r.has_minus_zero() {
            r = Float32Type::least_upper_bound(r.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::is_integer_set(l.p()) && Self::is_integer_set(r.p()) {
            let pair { first: l_min, second: l_max } = l.minmax();
            let pair { first: r_min, second: r_max } = r.minmax();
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
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[min]))).0),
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
    pub unsafe fn min(mut l: Float32Type, mut r: Float32Type, zone: Ptr<Zone>) -> Type {
        if l.is_only_nan() || r.is_only_nan() {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || r.has_nan();
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if l.has_minus_zero() && !((r.max() as f64) < 0.0) {
            maybe_minuszero = true;
            l = Float32Type::least_upper_bound(l.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        if r.has_minus_zero() && !((l.max() as f64) < 0.0) {
            maybe_minuszero = true;
            r = Float32Type::least_upper_bound(r.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MinClosure::<32> { _empty: 0 };
        if l.is_set() && r.is_set() {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::object!(function_4<f32, f32, f32>, t = function_4::<f32, f32, f32>::construct::<MinClosure<32>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let min: f32 = rt::min(l_min, r_min);
        let max: f32 = rt::min(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn max(mut l: Float32Type, mut r: Float32Type, zone: Ptr<Zone>) -> Type {
        if l.is_only_nan() || r.is_only_nan() {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || r.has_nan();
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if l.has_minus_zero() && !(r.min() as f64 > 0.0) {
            maybe_minuszero = true;
            l = Float32Type::least_upper_bound(l.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        if r.has_minus_zero() && !(l.min() as f64 > 0.0) {
            maybe_minuszero = true;
            r = Float32Type::least_upper_bound(r.p(), Ptr::to(&mut Float32Type::constant(0.0)), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MaxClosure::<32> { _empty: 0 };
        if l.is_set() && r.is_set() {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::object!(function_4<f32, f32, f32>, t = function_4::<f32, f32, f32>::construct::<MaxClosure<32>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let min: f32 = rt::max(l_min, r_min);
        let max: f32 = rt::max(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn power(l: Ptr<Float32Type>, r: Ptr<Float32Type>, zone: Ptr<Zone>) -> Type {
        // x ** NaN => Nan.
        if r.is_only_nan() {
            return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
        }
        // x ** +-0 => 1.
        if r.is_constant_with_value(0.0) || r.is_only_minus_zero() {
            return Float32Type::constant(1.0).base;
        }
        if l.is_only_nan() {
            // NaN ** 0 => 1.
            if r.contains(0.0) || r.has_minus_zero() {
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
        let mut maybe_nan = l.has_nan() || r.has_nan();
        // +-1 ** +-Infinity => NaN.
        if r.contains(-Self::INF) || r.contains(Self::INF) {
            if l.contains(1.0) || l.contains(-1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if (l.min() as f64) < 0.0 && !Self::is_integer_set(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero = (l.min() as f64) < 0.0 || l.has_minus_zero();
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minus_zero { FloatTypeSpecial::MinusZero as u32 } else { 0 }
            | l.special_values();
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = PowerClosure::<32> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f32, f32, f32>, t = function_4::<f32, f32, f32>::construct::<PowerClosure<32>>(combine));
                Self::product_set(l, r, special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float32Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn less_than(lhs: Ptr<Float32Type>, rhs: Ptr<Float32Type>, zone: Ptr<Zone>) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if lhs.is_only_special_values() {
            if lhs.has_minus_zero() {
                can_be_true = !rhs.is_only_special_values() && rhs.max() as f64 > 0.0;
                can_be_false = rhs.min() as f64 <= 0.0;
                // DCHECK(lhs.is_only_nan());
            }
        } else if rhs.is_only_special_values() {
            if rhs.has_minus_zero() {
                can_be_true = (lhs.min() as f64) < 0.0;
                can_be_false = lhs.max() as f64 >= 0.0;
                // DCHECK(rhs.is_only_nan());
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = lhs.min() < rhs.max();
            can_be_false = lhs.max() >= rhs.min();
        }
        // Consider NaN.
        can_be_false = can_be_false || lhs.has_nan() || rhs.has_nan();
        if !can_be_true {
            return Word32Type::constant(0).base;
        }
        if !can_be_false {
            return Word32Type::constant(1).base;
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
    }

    #[inline]
    pub unsafe fn less_than_or_equal(lhs: Ptr<Float32Type>, rhs: Ptr<Float32Type>, zone: Ptr<Zone>) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if lhs.is_only_special_values() {
            if lhs.has_minus_zero() {
                can_be_true = (!rhs.is_only_special_values() && rhs.max() as f64 >= 0.0) || rhs.has_minus_zero();
                can_be_false = (rhs.min() as f64) < 0.0;
                // DCHECK(lhs.is_only_nan());
            }
        } else if rhs.is_only_special_values() {
            if rhs.has_minus_zero() {
                can_be_true = (!lhs.is_only_special_values() && lhs.min() as f64 <= 0.0) || lhs.has_minus_zero();
                can_be_false = lhs.max() as f64 > 0.0;
                // DCHECK(rhs.is_only_nan());
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = can_be_true || lhs.min() <= rhs.max();
            can_be_false = can_be_false || lhs.max() > rhs.min();
        }
        // Consider NaN.
        can_be_false = can_be_false || lhs.has_nan() || rhs.has_nan();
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
    pub unsafe fn range(min: f64, max: f64, special_values: u32, zone: Ptr<Zone>) -> Float64Type {
        // DCHECK_LE(min, max);
        // DCHECK_IMPLIES(detail::is_minus_zero(min), (special_values & type_t::kMinusZero));
        // DCHECK_IMPLIES(detail::is_minus_zero(max), (special_values & type_t::kMinusZero));
        if min == max {
            return Self::set(
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[min + 0.0]))).0),
                special_values,
                zone,
            );
        }
        Float64Type::range_with_min_u32(min, max, special_values, zone)
    }

    #[inline]
    pub unsafe fn set(
        elements: Ptr<vector<f64, allocator<f64>>>,
        mut special_values: u32,
        zone: Ptr<Zone>,
    ) -> Float64Type {
        if erase_if(elements, |v: f64| isnan_f64(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if(elements, |v: f64| is_minus_zero(v)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort(elements);
        elements.erase_wrap_iter(
            __wrap_iter::from_ptr(unique(elements.begin_mut(), elements.end_mut())),
            __wrap_iter::from_ptr(elements.end_mut()),
        );
        if elements.empty() {
            // DCHECK_NE(0, special_values);
            return Float64Type::only_special_values::<{ Float64Type::KIND as u8 }>(special_values);
        }
        if elements.size() > FLOAT_TYPE_MAX_SET_SIZE as usize {
            return Self::range(*elements.front_mut(), *elements.back_mut(), special_values, zone);
        }
        Float64Type::set_u32(elements, special_values, zone)
    }

    #[inline]
    pub unsafe fn is_integer_set(t: Ptr<Float64Type>) -> bool {
        if !t.is_set() {
            return false;
        }
        let size = t.set_size();
        // DCHECK_LT(0, size);
        let mut unused_ipart = 0.0f64;
        let min = t.set_element(0);
        if rt::math::modf(min, unused_ipart.p().raw()) != 0.0 {
            return false;
        }
        if min == -Self::INF {
            return false;
        }
        let max = t.set_element(size.wrapping_sub(1));
        if rt::math::modf(max, unused_ipart.p().raw()) != 0.0 {
            return false;
        }
        if max == Self::INF {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if rt::math::modf(t.set_element(i), unused_ipart.p().raw()) != 0.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn is_zeroish(l: Ptr<Float64Type>) -> bool { l.has_nan() || l.has_minus_zero() || l.contains(0.0) }

    #[inline]
    pub unsafe fn product_set(
        l: Ptr<Float64Type>,
        r: Ptr<Float64Type>,
        mut special_values: u32,
        zone: Ptr<Zone>,
        combine: Ptr<function_4<f64, f64, f64>>,
    ) -> Type {
        // DCHECK(l.is_set());
        // DCHECK(r.is_set());
        rt::scoped!(vector<f64, allocator<f64>>, results = vector::<f64, allocator<f64>>::new());
        let combine_with_left = {
            let results = results.p();
            move |left: f64| {
                let mut j: i32 = 0;
                while j < r.set_size() {
                    results.push_back_move(combine.call_2(left, r.set_element(j)));
                    j += 1;
                }
                if r.has_minus_zero() {
                    results.push_back_move(combine.call_2(left, -0.0));
                }
                if r.has_nan() {
                    results.push_back_move(combine.call_2(left, NAN_V_64));
                }
            }
        };
        let mut i: i32 = 0;
        while i < l.set_size() {
            combine_with_left(l.set_element(i));
            i += 1;
        }
        if l.has_minus_zero() {
            combine_with_left(-0.0);
        }
        if l.has_nan() {
            combine_with_left(NAN_V_64);
        }
        if erase_if(results.p(), |v: f64| isnan_f64(v)) > 0 {
            special_values |= FloatTypeSpecial::NaN as u32;
        }
        if erase_if(results.p(), |v: f64| is_minus_zero(v)) > 0 {
            special_values |= FloatTypeSpecial::MinusZero as u32;
        }
        sort(results.p());
        let it = unique(results.begin_mut(), results.end_mut());
        if distance(results.begin_mut(), it) > Self::SET_THRESHOLD as isize {
            return Type::invalid();
        }
        results.erase_wrap_iter(__wrap_iter::from_ptr(it), __wrap_iter::from_ptr(results.end_mut()));
        if results.empty() {
            return Float64Type::only_special_values::<{ Float64Type::KIND as u8 }>(special_values).base;
        }
        Self::set(Ptr::to(&mut rt::scoped(vector::new_move(results.p())).0), special_values, zone).base
    }

    #[inline]
    pub unsafe fn add(mut l: Float64Type, mut r: Float64Type, zone: Ptr<Zone>) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if l.is_only_nan() || r.is_only_nan() {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || r.has_nan();
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if l.has_minus_zero() {
            l = Float64Type::least_upper_bound(l.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        } else {
            maybe_minuszero = false;
        }
        if r.has_minus_zero() {
            r = Float64Type::least_upper_bound(r.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = AddClosure::<64> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f64, f64, f64>, t = function_4::<f64, f64, f64>::construct::<AddClosure<64>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let results = rt::room!(array<f64, 4>);
        *results.index_mut(0).m() = l_min + r_min;
        *results.index_mut(1).m() = l_min + r_max;
        *results.index_mut(2).m() = l_max + r_min;
        *results.index_mut(3).m() = l_max + r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*results.index_mut(i as usize)) {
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
        let result_min = array_min_f64(results.p());
        let result_max = array_max_f64(results.p());
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn subtract(mut l: Float64Type, mut r: Float64Type, zone: Ptr<Zone>) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if l.is_only_nan() || r.is_only_nan() {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || r.has_nan();
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if l.has_minus_zero() {
            l = Float64Type::least_upper_bound(l.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
            maybe_minuszero = r.contains(0.0);
        }
        if r.has_minus_zero() {
            r = Float64Type::least_upper_bound(r.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = SubtractClosure::<64> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f64, f64, f64>, t = function_4::<f64, f64, f64>::construct::<SubtractClosure<64>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let results = rt::room!(array<f64, 4>);
        *results.index_mut(0).m() = l_min - r_min;
        *results.index_mut(1).m() = l_min - r_max;
        *results.index_mut(2).m() = l_max - r_min;
        *results.index_mut(3).m() = l_max - r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*results.index_mut(i as usize)) {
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
        let result_min = array_min_f64(results.p());
        let result_max = array_max_f64(results.p());
        Self::range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn multiply(mut l: Float64Type, mut r: Float64Type, zone: Ptr<Zone>) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if l.is_only_nan() || r.is_only_nan() {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan()
            || r.has_nan()
            || (Self::is_zeroish(l.p()) && (r.min() == -Self::INF || r.max() == Self::INF))
            || (Self::is_zeroish(r.p()) && (l.min() == -Self::INF || r.max() == Self::INF));
        // Try to rule out -0.
        let maybe_minuszero = l.has_minus_zero()
            || r.has_minus_zero()
            || (Self::is_zeroish(l.p()) && r.min() < 0.0)
            || (Self::is_zeroish(r.p()) && l.min() < 0.0);
        if l.has_minus_zero() {
            l = Float64Type::least_upper_bound(l.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        if r.has_minus_zero() {
            r = Float64Type::least_upper_bound(r.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        let mut special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MultiplyClosure::<64> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f64, f64, f64>, t = function_4::<f64, f64, f64>::construct::<MultiplyClosure<64>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let results = rt::room!(array<f64, 4>);
        *results.index_mut(0).m() = l_min * r_min;
        *results.index_mut(1).m() = l_min * r_max;
        *results.index_mut(2).m() = l_max * r_min;
        *results.index_mut(3).m() = l_max * r_max;
        for i in 0..4i32 {
            if isnan_f64(*results.index_mut(i as usize)) {
                return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
            }
        }
        let mut result_min = array_min_f64(results.p());
        let mut result_max = array_max_f64(results.p());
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
    pub unsafe fn divide(l: Ptr<Float64Type>, r: Ptr<Float64Type>, zone: Ptr<Zone>) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if l.is_only_nan() || r.is_only_nan() {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = DivideClosure::<64> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f64, f64, f64>, t = function_4::<f64, f64, f64>::construct::<DivideClosure<64>>(combine));
                Self::product_set(l, r, 0, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let maybe_nan = l.has_nan()
            || Self::is_zeroish(r)
            || ((l_min == -Self::INF || l_max == Self::INF) && (r_min == -Self::INF || r_max == Self::INF));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero = (l.has_minus_zero() && r_max > 0.0) || (l.contains(0.0) && r_min < 0.0);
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
        let r_all_positive = r_min >= 0.0 && !r.has_minus_zero();
        let r_all_negative = r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if r_min > 0.0 && !r.has_minus_zero() {
                let results = rt::room!(array<f64, 4>);
                *results.index_mut(0).m() = l_min / r_min;
                *results.index_mut(1).m() = l_min / r_max;
                *results.index_mut(2).m() = l_max / r_min;
                *results.index_mut(3).m() = l_max / r_max;
                for res in rt::values(results.begin_mut().__i, results.end_mut().__i) {
                    if isnan_f64(res) {
                        return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32)
                            .base;
                    }
                }
                let result_min = array_min_f64(results.p());
                let result_max = array_max_f64(results.p());
                return Self::range(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f64(0.0), special_values, zone).base;
                } else {
                    // DCHECK(r_all_negative);
                    // All values are positive.
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                }
            } else if l_min >= 0.0 && !l.has_minus_zero() {
                if r_all_positive {
                    // All values are positive.
                    // DCHECK_EQ(special_values & type_t::kMinusZero, 0);
                    return Self::range(0.0, Self::INF, special_values, zone).base;
                } else {
                    // DCHECK(r_all_negative);
                    // All values are negative.
                    return Self::range(-Self::INF, next_smaller_f64(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        Float64Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn modulus(mut l: Float64Type, mut r: Float64Type, zone: Ptr<Zone>) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if l.is_only_nan() || r.is_only_nan() {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || Self::is_zeroish(r.p()) || l.min() == -Self::INF || l.max() == Self::INF;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = l.min() < 0.0;
        if l.has_minus_zero() {
            maybe_minuszero = true;
            l = Float64Type::least_upper_bound(l.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        if r.has_minus_zero() {
            r = Float64Type::least_upper_bound(r.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::is_integer_set(l.p()) && Self::is_integer_set(r.p()) {
            let pair { first: l_min, second: l_max } = l.minmax();
            let pair { first: r_min, second: r_max } = r.minmax();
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
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[min]))).0),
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
    pub unsafe fn min(mut l: Float64Type, mut r: Float64Type, zone: Ptr<Zone>) -> Type {
        if l.is_only_nan() || r.is_only_nan() {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || r.has_nan();
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if l.has_minus_zero() && !(r.max() < 0.0) {
            maybe_minuszero = true;
            l = Float64Type::least_upper_bound(l.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        if r.has_minus_zero() && !(l.max() < 0.0) {
            maybe_minuszero = true;
            r = Float64Type::least_upper_bound(r.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MinClosure::<64> { _empty: 0 };
        if l.is_set() && r.is_set() {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::object!(function_4<f64, f64, f64>, t = function_4::<f64, f64, f64>::construct::<MinClosure<64>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let min: f64 = rt::min(l_min, r_min);
        let max: f64 = rt::min(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn max(mut l: Float64Type, mut r: Float64Type, zone: Ptr<Zone>) -> Type {
        if l.is_only_nan() || r.is_only_nan() {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        let maybe_nan = l.has_nan() || r.has_nan();
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if l.has_minus_zero() && !(r.min() > 0.0) {
            maybe_minuszero = true;
            l = Float64Type::least_upper_bound(l.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        if r.has_minus_zero() && !(l.min() > 0.0) {
            maybe_minuszero = true;
            r = Float64Type::least_upper_bound(r.p(), Ptr::to(&mut Float64Type::constant(0.0)), zone);
        }
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minuszero { FloatTypeSpecial::MinusZero as u32 } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = MaxClosure::<64> { _empty: 0 };
        if l.is_set() && r.is_set() {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::object!(function_4<f64, f64, f64>, t = function_4::<f64, f64, f64>::construct::<MaxClosure<64>>(combine));
                Self::product_set(l.p(), r.p(), special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // Otherwise just construct a range.
        let pair { first: l_min, second: l_max } = l.minmax();
        let pair { first: r_min, second: r_max } = r.minmax();
        let min: f64 = rt::max(l_min, r_min);
        let max: f64 = rt::max(l_max, r_max);
        Self::range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn power(l: Ptr<Float64Type>, r: Ptr<Float64Type>, zone: Ptr<Zone>) -> Type {
        // x ** NaN => Nan.
        if r.is_only_nan() {
            return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        }
        // x ** +-0 => 1.
        if r.is_constant_with_value(0.0) || r.is_only_minus_zero() {
            return Float64Type::constant(1.0).base;
        }
        if l.is_only_nan() {
            // NaN ** 0 => 1.
            if r.contains(0.0) || r.has_minus_zero() {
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
        let mut maybe_nan = l.has_nan() || r.has_nan();
        // +-1 ** +-Infinity => NaN.
        if r.contains(-Self::INF) || r.contains(Self::INF) {
            if l.contains(1.0) || l.contains(-1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if l.min() < 0.0 && !Self::is_integer_set(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero = l.min() < 0.0 || l.has_minus_zero();
        let special_values: u32 = if maybe_nan { FloatTypeSpecial::NaN as u32 } else { 0 }
            | if maybe_minus_zero { FloatTypeSpecial::MinusZero as u32 } else { 0 }
            | l.special_values();
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = PowerClosure::<64> { _empty: 0 };
        if l.is_set() && r.is_set() {
            let result: Type = {
                rt::object!(function_4<f64, f64, f64>, t = function_4::<f64, f64, f64>::construct::<PowerClosure<64>>(combine));
                Self::product_set(l, r, special_values, zone, t)
            };
            if !result.is_invalid() {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float64Type::any(special_values).base
    }

    #[inline]
    pub unsafe fn less_than(lhs: Ptr<Float64Type>, rhs: Ptr<Float64Type>, zone: Ptr<Zone>) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if lhs.is_only_special_values() {
            if lhs.has_minus_zero() {
                can_be_true = !rhs.is_only_special_values() && rhs.max() > 0.0;
                can_be_false = rhs.min() <= 0.0;
                // DCHECK(lhs.is_only_nan());
            }
        } else if rhs.is_only_special_values() {
            if rhs.has_minus_zero() {
                can_be_true = lhs.min() < 0.0;
                can_be_false = lhs.max() >= 0.0;
                // DCHECK(rhs.is_only_nan());
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = lhs.min() < rhs.max();
            can_be_false = lhs.max() >= rhs.min();
        }
        // Consider NaN.
        can_be_false = can_be_false || lhs.has_nan() || rhs.has_nan();
        if !can_be_true {
            return Word32Type::constant(0).base;
        }
        if !can_be_false {
            return Word32Type::constant(1).base;
        }
        Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
    }

    #[inline]
    pub unsafe fn less_than_or_equal(lhs: Ptr<Float64Type>, rhs: Ptr<Float64Type>, zone: Ptr<Zone>) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if lhs.is_only_special_values() {
            if lhs.has_minus_zero() {
                can_be_true = (!rhs.is_only_special_values() && rhs.max() >= 0.0) || rhs.has_minus_zero();
                can_be_false = rhs.min() < 0.0;
                // DCHECK(lhs.is_only_nan());
            }
        } else if rhs.is_only_special_values() {
            if rhs.has_minus_zero() {
                can_be_true = (!lhs.is_only_special_values() && lhs.min() <= 0.0) || lhs.has_minus_zero();
                can_be_false = lhs.max() > 0.0;
                // DCHECK(rhs.is_only_nan());
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = can_be_true || lhs.min() <= rhs.max();
            can_be_false = can_be_false || lhs.max() > rhs.min();
        }
        // Consider NaN.
        can_be_false = can_be_false || lhs.has_nan() || rhs.has_nan();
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
        lhs: Ptr<Float64Type>,
        rhs: Ptr<Float64Type>,
        zone: Ptr<Zone>,
    ) -> pair<Type, Type> {
        // If either side is only NaN, this comparison can never be true.
        if lhs.is_only_nan() || rhs.is_only_nan() {
            return pair::with_u1_8(Ptr::to(&mut Type::none()), Ptr::to(&mut Type::none()));
        }
        rt::local!(restrict_lhs = Type::construct());
        if rhs.max() == -Self::INF {
            // There is no value for lhs that could make (lhs < -inf) true.
            *restrict_lhs.m() = Type::none();
        } else {
            let max = next_smaller_f64(rhs.max());
            let sv = if max >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_lhs.m() = Float64Type::range_with_min_u32(-Self::INF, max, sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if lhs.min() == Self::INF {
            // There is no value for rhs that could make (inf < rhs) true.
            *restrict_rhs.m() = Type::none();
        } else {
            let min = next_larger(lhs.min());
            let sv = if min <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_rhs.m() = Float64Type::range_with_min_u32(min, Self::INF, sv, zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    /// restricted when the comparison is false. When the comparison is false, we
    /// learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn restriction_for_less_than_false(
        lhs: Ptr<Float64Type>,
        rhs: Ptr<Float64Type>,
        zone: Ptr<Zone>,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if rhs.has_nan() {
            *restrict_lhs.m() =
                Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else {
            let lhs_sv = FloatTypeSpecial::NaN as u32
                | if rhs.min() <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_lhs.m() = Float64Type::range_with_min_u32(rhs.min(), Self::INF, lhs_sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if lhs.has_nan() {
            *restrict_rhs.m() =
                Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else {
            let rhs_sv = FloatTypeSpecial::NaN as u32
                | if lhs.max() >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_rhs.m() = Float64Type::range_with_min_u32(-Self::INF, lhs.max(), rhs_sv, zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    /// be restricted when the comparison is true. When the comparison is true, we
    /// learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min and neither can
    /// be NaN.
    #[inline]
    pub unsafe fn restriction_for_less_than_or_equal_true(
        lhs: Ptr<Float64Type>,
        rhs: Ptr<Float64Type>,
        zone: Ptr<Zone>,
    ) -> pair<Type, Type> {
        // If either side is only NaN, this comparison can never be true.
        if lhs.is_only_nan() || rhs.is_only_nan() {
            return pair::with_u1_8(Ptr::to(&mut Type::none()), Ptr::to(&mut Type::none()));
        }
        let lhs_sv =
            if rhs.max() >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
        let rhs_sv =
            if lhs.min() <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
        pair::<Type, Type>::with_u1_type_float64_type(
            Ptr::to(&mut Float64Type::range_with_min_u32(-Self::INF, rhs.max(), lhs_sv, zone)),
            Ptr::to(&mut Float64Type::range_with_min_u32(lhs.min(), Self::INF, rhs_sv, zone)),
        )
    }

    /// Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    /// be restricted when the comparison is false. When the comparison is false,
    /// we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn restriction_for_less_than_or_equal_false(
        lhs: Ptr<Float64Type>,
        rhs: Ptr<Float64Type>,
        zone: Ptr<Zone>,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs = Type::construct());
        if rhs.has_nan() {
            *restrict_lhs.m() =
                Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else if rhs.min() == Self::INF {
            // The only value for lhs that could make (lhs <= inf) false is NaN.
            *restrict_lhs.m() = Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        } else {
            let min = next_larger(rhs.min());
            let sv = FloatTypeSpecial::NaN as u32
                | if min <= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_lhs.m() = Float64Type::range_with_min_u32(min, Self::INF, sv, zone).base;
        }
        rt::local!(restrict_rhs = Type::construct());
        if lhs.has_nan() {
            *restrict_rhs.m() =
                Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        } else if lhs.max() == -Self::INF {
            // The only value for rhs that could make (-inf <= rhs) false is NaN.
            *restrict_rhs.m() = Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
        } else {
            let max = next_smaller_f64(lhs.max());
            let sv = FloatTypeSpecial::NaN as u32
                | if max >= 0.0 { FloatTypeSpecial::MinusZero } else { FloatTypeSpecial::NoSpecialValues } as u32;
            *restrict_rhs.m() = Float64Type::range_with_min_u32(-Self::INF, max, sv, zone).base;
        }
        pair::with_u1_8(restrict_lhs, restrict_rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddClosure<const BITS: usize> {
    pub _empty: u8,
}

impl AddClosure<32> {
    #[inline]
    pub unsafe fn call(&self, a: f32, b: f32) -> f32 { a + b }
}

impl AddClosure<64> {
    #[inline]
    pub unsafe fn call(&self, a: f64, b: f64) -> f64 { a + b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractClosure<const BITS: usize> {
    pub _empty: u8,
}

impl SubtractClosure<32> {
    #[inline]
    pub unsafe fn call(&self, a: f32, b: f32) -> f32 { a - b }
}

impl SubtractClosure<64> {
    #[inline]
    pub unsafe fn call(&self, a: f64, b: f64) -> f64 { a - b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyClosure<const BITS: usize> {
    pub _empty: u8,
}

impl MultiplyClosure<32> {
    #[inline]
    pub unsafe fn call(&self, a: f32, b: f32) -> f32 { a * b }
}

impl MultiplyClosure<64> {
    #[inline]
    pub unsafe fn call(&self, a: f64, b: f64) -> f64 { a * b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideClosure<const BITS: usize> {
    pub _empty: u8,
}

impl DivideClosure<32> {
    #[inline]
    pub unsafe fn call(&self, a: f32, b: f32) -> f32 {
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
    pub unsafe fn call(&self, a: f64, b: f64) -> f64 {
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
    pub unsafe fn call(&self, a: f32, b: f32) -> f32 { rt::min(a, b) }
}

impl MinClosure<64> {
    #[inline]
    pub unsafe fn call(&self, a: f64, b: f64) -> f64 { rt::min(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxClosure<const BITS: usize> {
    pub _empty: u8,
}

impl MaxClosure<32> {
    #[inline]
    pub unsafe fn call(&self, a: f32, b: f32) -> f32 { rt::max(a, b) }
}

impl MaxClosure<64> {
    #[inline]
    pub unsafe fn call(&self, a: f64, b: f64) -> f64 { rt::max(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PowerClosure<const BITS: usize> {
    pub _empty: u8,
}

impl PowerClosure<32> {
    #[inline]
    pub unsafe fn call(&self, a: f32, b: f32) -> f32 { pow(a as f64, b as f64) as f32 }
}

impl PowerClosure<64> {
    #[inline]
    pub unsafe fn call(&self, a: f64, b: f64) -> f64 { pow(a, b) }
}

impl<const BITS: usize> FloatOperationTyper<BITS> {
    #[inline]
    pub unsafe fn atan2(l: Ptr<FloatType<BITS>>, r: Ptr<FloatType<BITS>>, zone: Ptr<Zone>) -> Type
    where
        FloatType<BITS>: Any,
    {
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        <FloatType<BITS> as Any>::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base
    }
}

rt::forward!(AddClosure<32> as CallWithF32<f32>: call(&self, a: f32, b: f32) -> f32 = Self::call);
rt::forward!(AddClosure<64> as CallWithF32<f64>: call(&self, a: f64, b: f64) -> f64 = Self::call);
rt::forward!(SubtractClosure<32> as CallWithF32_7<f32>: call(&self, a: f32, b: f32) -> f32 = Self::call);
rt::forward!(SubtractClosure<64> as CallWithF32_7<f64>: call(&self, a: f64, b: f64) -> f64 = Self::call);
rt::forward!(MultiplyClosure<32> as CallWithF32_5<f32>: call(&self, a: f32, b: f32) -> f32 = Self::call);
rt::forward!(MultiplyClosure<64> as CallWithF32_5<f64>: call(&self, a: f64, b: f64) -> f64 = Self::call);
rt::forward!(DivideClosure<32> as CallWithF32_2<f32>: call(&self, a: f32, b: f32) -> f32 = Self::call);
rt::forward!(DivideClosure<64> as CallWithF32_2<f64>: call(&self, a: f64, b: f64) -> f64 = Self::call);
rt::forward!(MinClosure<32> as CallWithF32_4<f32>: call(&self, a: f32, b: f32) -> f32 = Self::call);
rt::forward!(MinClosure<64> as CallWithF32_4<f64>: call(&self, a: f64, b: f64) -> f64 = Self::call);
rt::forward!(MaxClosure<32> as CallWithF32_3<f32>: call(&self, a: f32, b: f32) -> f32 = Self::call);
rt::forward!(MaxClosure<64> as CallWithF32_3<f64>: call(&self, a: f64, b: f64) -> f64 = Self::call);
rt::forward!(PowerClosure<32> as CallWithF32_6<f32>: call(&self, a: f32, b: f32) -> f32 = Self::call);
rt::forward!(PowerClosure<64> as CallWithF32_6<f64>: call(&self, a: f64, b: f64) -> f64 = Self::call);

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
    pub type_getter: function_2<*mut OpIndex, Type>,
    pub type_refiner: function_5<*const __policy_storage, *mut OpIndex, *const Type>,
}

impl BranchRefinements {
    #[inline]
    pub unsafe fn construct(
        &self,
        type_getter: Ptr<function_2<*mut OpIndex, Type>>,
        type_refiner: Ptr<function_5<*const __policy_storage, *mut OpIndex, *const Type>>,
    ) {
        self.m().type_getter = function_2::new_copy(type_getter);
        self.m().type_refiner = function_5::new_copy(type_refiner);
        // DCHECK(type_getter);
        // DCHECK(type_refiner);
    }

    #[inline]
    pub unsafe fn refine_word32_type(&self, type_: Ptr<Type>, refinement: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        // If refinement is Type::None(), the operation/branch is unreachable.
        if refinement.is_none() {
            return Type::none();
        }
        // DCHECK(refinement.is_word32());
        // Turboshaft allows implicit trunction of Word64 values to Word32. When
        // an operation on Word32 representation computes a refinement type,
        // this is going to be a Type::word32() even if the actual {type} was
        // Word64 before truncation. To correctly refine this type, we need to
        // extend the {refinement} to Word64 such that it reflects the
        // corresponding values in the original type (before truncation) before
        // we intersect.
        if type_.is_word64() {
            return Word64Type::intersect(
                type_.as_word64(),
                Ptr::to(&mut Typer::extend_word32_to_word64(refinement.as_word32(), zone)),
                ResolutionMode::OverApproximate,
                zone,
            );
        }
        // We limit the values of {type} to those in {refinement}.
        Word32Type::intersect(type_.as_word32(), refinement.as_word32(), ResolutionMode::OverApproximate, zone)
    }
}

impl rt::Destroy for BranchRefinements {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchRefinements) { BranchRefinements::destroy(&*this) }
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
    pub unsafe fn type_for_representation_vector(reps: Vector<RegisterRepresentation>, zone: Ptr<Zone>) -> Type {
        // DCHECK_LT(0, reps.size());
        if reps.size() == 1 {
            return Self::type_for_representation(*reps.index(0));
        }
        rt::object!(SmallVector<Type, 4>, tuple_types = <SmallVector<Type, 4>>::construct());
        for rep in rt::values(reps.begin(), reps.end()) {
            tuple_types.push_back(Self::type_for_representation(rep));
        }
        TupleType::tuple(vector_of::<_, _, SmallVector<Type, 4>>(tuple_types), zone).base
    }

    #[inline]
    pub unsafe fn type_constant(kind: ConstantOpKind, value: ConstantOpStorage) -> Type {
        match kind {
            ConstantOpKind::Float32 => {
                if value.float32().is_nan() {
                    return Float32Type::nan::<{ Float32Type::KIND as u8 }>().base;
                }
                if is_minus_zero(value.float32().get_scalar() as f64) {
                    return Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>().base;
                }
                Float32Type::constant(value.float32().get_scalar()).base
            }
            ConstantOpKind::Float64 => {
                if value.float64().is_nan() {
                    return Float64Type::nan::<{ Float64Type::KIND as u8 }>().base;
                }
                if is_minus_zero(value.float64().get_scalar()) {
                    return Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>().base;
                }
                Float64Type::constant(value.float64().get_scalar()).base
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
    pub unsafe fn type_projection(input: Ptr<Type>, idx: u16) -> Type {
        if input.is_none() {
            return Type::none();
        }
        if !input.is_tuple() {
            return Type::any();
        }
        let tuple = input.as_tuple();
        rt::dcheck!((idx as i32) < tuple.size());
        *tuple.element(idx as i32)
    }

    #[inline]
    pub unsafe fn type_word_binop(
        left_type: Type,
        right_type: Type,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
        zone: Ptr<Zone>,
    ) -> Type {
        rt::dcheck!(!left_type.is_invalid());
        rt::dcheck!(!right_type.is_invalid());
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            match kind {
                WordBinopOpKind::Add => Self::type_word32_add(left_type.p(), right_type.p(), zone),
                WordBinopOpKind::Sub => Self::type_word32_sub(left_type.p(), right_type.p(), zone),
                _ => {
                    // TODO(nicohartmann@): Support remaining {kind}s.
                    Word32Type::any().base
                }
            }
        } else {
            rt::dcheck!(eq(rep.base.base, WordRepresentation::word64().base.base));
            match kind {
                WordBinopOpKind::Add => Self::type_word64_add(left_type.p(), right_type.p(), zone),
                WordBinopOpKind::Sub => Self::type_word64_sub(left_type.p(), right_type.p(), zone),
                _ => {
                    // TODO(nicohartmann@): Support remaining {kind}s.
                    Word64Type::any().base
                }
            }
        }
    }

    #[inline]
    pub unsafe fn type_word32_add(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let l = Self::truncate_word32_input(lhs, true, zone);
        let r = Self::truncate_word32_input(rhs, true, zone);
        WordOperationTyper::<32>::add(l.p(), r.p(), zone).base
    }

    #[inline]
    pub unsafe fn type_word32_sub(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let l = Self::truncate_word32_input(lhs, true, zone);
        let r = Self::truncate_word32_input(rhs, true, zone);
        WordOperationTyper::<32>::subtract(l.p(), r.p(), zone).base
    }

    #[inline]
    pub unsafe fn type_word64_add(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Word64) || !Self::input_is(rhs, TypeKind::Word64) {
            return Word64Type::any().base;
        }
        let l = lhs.as_word64();
        let r = rhs.as_word64();
        WordOperationTyper::<64>::add(l, r, zone).base
    }

    #[inline]
    pub unsafe fn type_word64_sub(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Word64) || !Self::input_is(rhs, TypeKind::Word64) {
            return Word64Type::any().base;
        }
        let l = lhs.as_word64();
        let r = rhs.as_word64();
        WordOperationTyper::<64>::subtract(l, r, zone).base
    }

    #[inline]
    pub unsafe fn type_float_binop(
        left_type: Type,
        right_type: Type,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
        zone: Ptr<Zone>,
    ) -> Type {
        rt::dcheck!(!left_type.is_invalid());
        rt::dcheck!(!right_type.is_invalid());
        if eq(rep.base.base, FloatRepresentation::float32().base.base) {
            match kind {
                FloatBinopOpKind::Add => Self::type_float32_add(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Sub => Self::type_float32_sub(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Mul => Self::type_float32_mul(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Div => Self::type_float32_div(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Mod => Self::type_float32_mod(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Min => Self::type_float32_min(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Max => Self::type_float32_max(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Power => Self::type_float32_power(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Atan2 => Self::type_float32_atan2(left_type.p(), right_type.p(), zone),
            }
        } else {
            rt::dcheck!(eq(rep.base.base, FloatRepresentation::float64().base.base));
            match kind {
                FloatBinopOpKind::Add => Self::type_float64_add(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Sub => Self::type_float64_sub(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Mul => Self::type_float64_mul(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Div => Self::type_float64_div(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Mod => Self::type_float64_mod(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Min => Self::type_float64_min(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Max => Self::type_float64_max(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Power => Self::type_float64_power(left_type.p(), right_type.p(), zone),
                FloatBinopOpKind::Atan2 => Self::type_float64_atan2(left_type.p(), right_type.p(), zone),
            }
        }
    }

    /// Float32 operations
    #[inline]
    pub unsafe fn type_float32_add(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        // Float32 operations
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::<32>::add(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_sub(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::<32>::subtract(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_mul(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::<32>::multiply(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_div(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::<32>::divide(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_mod(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::<32>::modulus(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_min(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::<32>::min(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_max(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::<32>::max(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_power(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::<32>::power(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_float32_atan2(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float32) || !Self::input_is(rhs, TypeKind::Float32) {
            return Float32Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float32();
        let r = rhs.as_float32();
        FloatOperationTyper::atan2(l, r, zone)
    }

    /// Float64 operations
    #[inline]
    pub unsafe fn type_float64_add(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        // Float64 operations
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::<64>::add(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_sub(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::<64>::subtract(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_mul(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::<64>::multiply(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_div(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::<64>::divide(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_mod(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::<64>::modulus(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_min(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::<64>::min(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_max(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::<64>::max(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_power(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::<64>::power(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_float64_atan2(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        if !Self::input_is(lhs, TypeKind::Float64) || !Self::input_is(rhs, TypeKind::Float64) {
            return Float64Type::any(FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32).base;
        }
        let l = lhs.as_float64();
        let r = rhs.as_float64();
        FloatOperationTyper::atan2(l, r, zone)
    }

    #[inline]
    pub unsafe fn type_overflow_checked_binop(
        left_type: Ptr<Type>,
        right_type: Ptr<Type>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
        zone: Ptr<Zone>,
    ) -> Type {
        rt::dcheck!(!left_type.is_invalid());
        rt::dcheck!(!right_type.is_invalid());
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            match kind {
                OverflowCheckedBinopOpKind::SignedAdd => {
                    Self::type_word32_overflow_checked_add(left_type, right_type, zone)
                }
                OverflowCheckedBinopOpKind::SignedSub | OverflowCheckedBinopOpKind::SignedMul => {
                    // TODO(nicohartmann@): Support these.
                    TupleType::tuple_type(
                        Ptr::to(&mut Word32Type::any().base),
                        Ptr::to(&mut Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base),
                        zone,
                    )
                    .base
                }
            }
        } else {
            rt::dcheck!(eq(rep.base.base, WordRepresentation::word64().base.base));
            match kind {
                OverflowCheckedBinopOpKind::SignedAdd
                | OverflowCheckedBinopOpKind::SignedSub
                | OverflowCheckedBinopOpKind::SignedMul => {
                    // TODO(nicohartmann@): Support these.
                    TupleType::tuple_type(
                        Ptr::to(&mut Word64Type::any().base),
                        Ptr::to(&mut Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base),
                        zone,
                    )
                    .base
                }
            }
        }
    }

    #[inline]
    pub unsafe fn type_word32_overflow_checked_add(lhs: Ptr<Type>, rhs: Ptr<Type>, zone: Ptr<Zone>) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let l = Self::truncate_word32_input(lhs, true, zone);
        let r = Self::truncate_word32_input(rhs, true, zone);
        let value = WordOperationTyper::<32>::add(l.p(), r.p(), zone);
        // We check for signed overflow and if the topmost bits of both opperands
        // are 0, we know that the result cannot overflow.
        if (0xC0000000 & l.unsigned_max()) == 0 && (0xC0000000 & r.unsigned_max()) == 0 {
            // Cannot overflow.
            return TupleType::tuple_type(value.base.p(), Ptr::to(&mut Word32Type::constant(0).base), zone).base;
        }
        // Special case for two constant inputs to figure out the overflow.
        if l.is_constant() && r.is_constant() {
            let msb_mask: u32 = 0x80000000;
            // DCHECK(value.is_constant());
            let l_msb = *(*Ptr::to(&mut l.try_get_constant::<u32>())).deref_move() & msb_mask;
            let r_msb = *(*Ptr::to(&mut r.try_get_constant::<u32>())).deref_move() & msb_mask;
            if l_msb != r_msb {
                // Different sign bits can never lead to an overflow.
                return TupleType::tuple_type(value.base.p(), Ptr::to(&mut Word32Type::constant(0).base), zone).base;
            }
            let value_msb = *(*Ptr::to(&mut value.try_get_constant::<u32>())).deref_move() & msb_mask;
            let overflow = if value_msb == l_msb { 0i32 } else { 1i32 } as u32;
            return TupleType::tuple_type(value.base.p(), Ptr::to(&mut Word32Type::constant(overflow).base), zone).base;
        }
        // Otherwise we accept some imprecision.
        TupleType::tuple_type(
            value.base.p(),
            Ptr::to(&mut Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base),
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn type_comparison(
        lhs: Ptr<Type>,
        rhs: Ptr<Type>,
        rep: RegisterRepresentation,
        kind: ComparisonOpKind,
        zone: Ptr<Zone>,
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
                if lhs.is_none() || rhs.is_none() {
                    return Type::none();
                }
                // TODO(nicohartmann@): Support those cases.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
        }
    }

    #[inline]
    pub unsafe fn type_word32_comparison(
        lhs: Ptr<Type>,
        rhs: Ptr<Type>,
        kind: ComparisonOpKind,
        zone: Ptr<Zone>,
    ) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        let l = Self::truncate_word32_input(lhs, true, zone);
        let r = Self::truncate_word32_input(rhs, true, zone);
        match kind {
            ComparisonOpKind::Equal | ComparisonOpKind::SignedLessThan | ComparisonOpKind::SignedLessThanOrEqual => {
                // TODO(nicohartmann@): Support this.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
            ComparisonOpKind::UnsignedLessThan => WordOperationTyper::<32>::unsigned_less_than(l.p(), r.p(), zone).base,
            ComparisonOpKind::UnsignedLessThanOrEqual => {
                WordOperationTyper::<32>::unsigned_less_than_or_equal(l.p(), r.p(), zone).base
            }
        }
    }

    #[inline]
    pub unsafe fn type_word64_comparison(
        lhs: Ptr<Type>,
        rhs: Ptr<Type>,
        kind: ComparisonOpKind,
        zone: Ptr<Zone>,
    ) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        match kind {
            ComparisonOpKind::Equal | ComparisonOpKind::SignedLessThan | ComparisonOpKind::SignedLessThanOrEqual => {
                // TODO(nicohartmann@): Support this.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
            ComparisonOpKind::UnsignedLessThan => {
                WordOperationTyper::<64>::unsigned_less_than(lhs.as_word64(), rhs.as_word64(), zone).base
            }
            ComparisonOpKind::UnsignedLessThanOrEqual => {
                WordOperationTyper::<64>::unsigned_less_than_or_equal(lhs.as_word64(), rhs.as_word64(), zone).base
            }
        }
    }

    #[inline]
    pub unsafe fn type_float32_comparison(
        lhs: Ptr<Type>,
        rhs: Ptr<Type>,
        kind: ComparisonOpKind,
        zone: Ptr<Zone>,
    ) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        match kind {
            ComparisonOpKind::Equal => {
                // TODO(nicohartmann@): Support this.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
            ComparisonOpKind::SignedLessThan => {
                FloatOperationTyper::<32>::less_than(lhs.as_float32(), rhs.as_float32(), zone)
            }
            ComparisonOpKind::SignedLessThanOrEqual => {
                FloatOperationTyper::<32>::less_than_or_equal(lhs.as_float32(), rhs.as_float32(), zone)
            }
            ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::UnsignedLessThanOrEqual => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn type_float64_comparison(
        lhs: Ptr<Type>,
        rhs: Ptr<Type>,
        kind: ComparisonOpKind,
        zone: Ptr<Zone>,
    ) -> Type {
        if lhs.is_none() || rhs.is_none() {
            return Type::none();
        }
        match kind {
            ComparisonOpKind::Equal => {
                // TODO(nicohartmann@): Support this.
                Word32Type::set_initializer_list(initializer_list::<u32>::of(&[0, 1]), zone).base
            }
            ComparisonOpKind::SignedLessThan => {
                FloatOperationTyper::<64>::less_than(lhs.as_float64(), rhs.as_float64(), zone)
            }
            ComparisonOpKind::SignedLessThanOrEqual => {
                FloatOperationTyper::<64>::less_than_or_equal(lhs.as_float64(), rhs.as_float64(), zone)
            }
            ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::UnsignedLessThanOrEqual => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn extend_word32_to_word64(t: Ptr<Word32Type>, zone: Ptr<Zone>) -> Word64Type {
        // We cannot infer much, but the lower bound of the word32 is also the lower
        // bound of the word64 type.
        if t.is_wrapping() {
            return Word64Type::any();
        }
        Word64Type::range_with_from(t.unsigned_min() as usize, usize::MAX, zone)
    }

    #[inline]
    pub unsafe fn truncate_word32_input(
        input: Ptr<Type>,
        implicit_word64_narrowing: bool,
        zone: Ptr<Zone>,
    ) -> Word32Type {
        rt::dcheck!(!input.is_invalid());
        rt::dcheck!(!input.is_none());
        if input.is_any() {
            if Self::allow_invalid_inputs() {
                return Word32Type::any();
            }
        } else if input.is_word32() {
            return *input.as_word32();
        } else if input.is_word64() && implicit_word64_narrowing {
            // The input is implicitly converted to word32.
            let w64 = input.as_word64();
            if w64.is_set() {
                rt::object!(SmallVector<u32, 16>, elements = <SmallVector<u32, 16>>::construct());
                let range = w64.set_elements::<usize>();
                for e in rt::values(range.begin(), range.end()) {
                    elements.push_back(e as u32);
                }
                rt::object!(SmallVector<u32, 16>, t = <SmallVector<u32, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(elements));
                return WordOperationTyper::from_elements(t, zone);
            }
            if w64.is_any() || w64.is_wrapping() {
                return Word32Type::any();
            }
            if w64.range_to() <= u32::MAX as usize {
                rt::dcheck!(w64.range_from() <= u32::MAX as usize);
                return Word32Type::range_with_from(w64.range_from() as u32, w64.range_to() as u32, zone);
            }
            // TODO(nicohartmann@): Might compute a more precise range here.
            return Word32Type::any();
        }
        {
            rt::temp!(t, string);
            input.to_string(t.p());
            v8_fatal(c"Missing proper type for TruncateWord32Input. Type is: %s".p(), rt::va!(t.live().c_str()))
        }
    }
}

impl BranchRefinements {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.type_refiner.destroy();
        self.type_getter.destroy();
    }
}

impl Typer {
    #[inline]
    pub unsafe fn input_is(input: Ptr<Type>, expected: TypeKind) -> bool {
        if input.is_invalid() {
            if Self::allow_invalid_inputs() {
                return false;
            }
        } else if input.kind() == expected {
            return true;
        } else if input.is_any() {
            if Self::allow_invalid_inputs() {
                return false;
            }
        }
        rt::object!(s = stringstream::construct());
        print_type_kind(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), expected);
        {
            rt::temp!(t, string);
            s.str(t.p());
            let a = t.live().c_str();
            rt::temp!(t_2, string);
            input.to_string(t_2.p());
            v8_fatal(c"Missing proper type (%s). Type is: %s".p(), rt::va!(a, t_2.live().c_str()))
        }
    }

    /// For now we allow invalid inputs (which will then just lead to very generic
    /// typing). Once all operations are implemented, we are going to disable this.
    #[inline]
    pub unsafe fn allow_invalid_inputs() -> bool { true }
}

impl BranchRefinements {
    pub unsafe fn refine_types(&self, condition: Ptr<Operation>, then_branch: bool, zone: Ptr<Zone>) {
        let comparison = condition.try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>();
        if !comparison.is_null() {
            let lhs = self.type_getter.call(comparison.left::<index::Any>().base);
            let rhs = self.type_getter.call(comparison.right::<index::Any>().base);
            let is_signed: bool;
            let is_less_than: bool;
            match comparison.kind {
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
            if lhs.is_none() || rhs.is_none() {
                self.type_refiner.call_4(comparison.left::<index::Any>().base, Ptr::to(&mut Type::none()));
                self.type_refiner.call_4(comparison.right::<index::Any>().base, Ptr::to(&mut Type::none()));
                return;
            } else if lhs.is_any() || rhs.is_any() {
                // If either side has any type, there is not much we can do.
                return;
            }
            match comparison.rep.value() {
                RegisterRepresentationEnum::Word32 => {
                    if is_signed {
                        // TODO(nicohartmann@): Support signed comparison.
                        return;
                    }
                    let l = *Type::as_word32(&Typer::truncate_word32_input(lhs.p(), true, zone));
                    let r = *Type::as_word32(&Typer::truncate_word32_input(rhs.p(), true, zone));
                    rt::local!(l_restrict = Type::construct());
                    rt::local!(r_restrict = Type::construct());
                    if is_less_than {
                        pair { first: *l_restrict.m(), second: *r_restrict.m() } = if then_branch {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_true(l.p(), r.p(), zone)
                        } else {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_false(l.p(), r.p(), zone)
                        };
                    } else {
                        pair { first: *l_restrict.m(), second: *r_restrict.m() } = if then_branch {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_or_equal_true(
                                l.p(),
                                r.p(),
                                zone,
                            )
                        } else {
                            WordOperationTyper::<32>::restriction_for_unsigned_less_than_or_equal_false(
                                l.p(),
                                r.p(),
                                zone,
                            )
                        };
                    }
                    // Special handling for word32 restriction, because the inputs might
                    // have been truncated from word64 implicitly.
                    *l_refined.m() = self.refine_word32_type(lhs.p(), l_restrict, zone);
                    *r_refined.m() = self.refine_word32_type(rhs.p(), r_restrict, zone);
                }
                RegisterRepresentationEnum::Float64 => {
                    let l = *lhs.as_float64();
                    let r = *rhs.as_float64();
                    rt::local!(l_restrict = Type::construct());
                    rt::local!(r_restrict = Type::construct());
                    if is_less_than {
                        pair { first: *l_restrict.m(), second: *r_restrict.m() } = if then_branch {
                            FloatOperationTyper::<64>::restriction_for_less_than_true(l.p(), r.p(), zone)
                        } else {
                            FloatOperationTyper::<64>::restriction_for_less_than_false(l.p(), r.p(), zone)
                        };
                    } else {
                        pair { first: *l_restrict.m(), second: *r_restrict.m() } = if then_branch {
                            FloatOperationTyper::<64>::restriction_for_less_than_or_equal_true(l.p(), r.p(), zone)
                        } else {
                            FloatOperationTyper::<64>::restriction_for_less_than_or_equal_false(l.p(), r.p(), zone)
                        };
                    }
                    *l_refined.m() = if l_restrict.is_none() {
                        Type::none()
                    } else {
                        Float64Type::intersect(l.p(), l_restrict.as_float64(), zone)
                    };
                    *r_refined.m() = if r_restrict.is_none() {
                        Type::none()
                    } else {
                        Float64Type::intersect(r.p(), r_restrict.as_float64(), zone)
                    };
                }
                _ => return,
            }
            // In some cases, the refined type is not a subtype of the old type,
            // because it cannot be represented precisely. In this case we keep the
            // old type to be stable.
            if l_refined.is_subtype_of(lhs.p()) {
                self.type_refiner.call_4(comparison.left::<index::Any>().base, l_refined);
            }
            if r_refined.is_subtype_of(rhs.p()) {
                self.type_refiner.call_4(comparison.right::<index::Any>().base, r_refined);
            }
        }
    }
}
