// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.cc, src/compiler/turboshaft/typer.h

use crate::lib::__algorithm::unique::{
    unique___wrap_iter_f32_ptr, unique___wrap_iter_f64_ptr, unique_u32_ptr, unique_usize_ptr,
};
use crate::lib::__iterator::distance::{
    distance___wrap_iter_f32_ptr, distance___wrap_iter_f64_ptr, distance_u32_ptr, distance_usize_ptr,
};
use crate::lib::__math::abs::abs_f64;
use crate::lib::__math::modulo::modf;
use crate::lib::__math::traits::{isfinite, isfinite_f64, isnan, isnan_f64};
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::container_utils::{
    base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_3358a,
    base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_53534,
    base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_548c6,
    base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_c96d0,
    base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_0dd8c,
    base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_67a30,
    base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_734f0,
    base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_bfc19, sort_SmallVector_u32_16,
    sort_SmallVector_usize_16, sort_vector_f32, sort_vector_f64,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_Type_4, SmallVector_u32_16, SmallVector_usize_16};
use crate::src::base::vector::{
    VectorOf_SmallVector_Type_4_ref, Vector_const_RegisterRepresentation, Vector_const_u32, Vector_const_usize,
    base_VectorOf_SmallVector_u32_16_ref_SmallVector_u32_16_ref_256_6127c,
    base_VectorOf_SmallVector_usize_16_ref_SmallVector_usize_16_ref_256_7ac6f,
};
use crate::src::compiler::turboshaft::operations::{
    ComparisonOp, ComparisonOp_Kind, ConstantOp_Kind, ConstantOp_Storage, FloatBinopOp_Kind, Operation,
    OverflowCheckedBinopOp_Kind, WordBinopOp_Kind, comparison_op_kind, constant_op_kind, float_binop_op_kind,
    overflow_checked_binop_op_kind, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::types::{
    Float32Type, Float64Type, TupleType, Type, Type_Kind, Word32Type, Word64Type, is_minus_zero_f32, is_minus_zero_f64,
    nan_v_32, nan_v_64, next_larger_f64, next_larger_u32, next_smaller_f32, next_smaller_f64, next_smaller_u32, op_shl,
    type_kind, type_resolution_mode,
};
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_1fac5, __Cr_function_fn_8287d, __Cr_function_fn_99a6c, __Cr_function_fn_ab5d5,
};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_f32_ptr, __wrap_iter_const_f64_ptr};
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__utility::pair::{
    get_0_f32_f32, get_0_f64_f64, get_1_f32_f32, get_1_f64_f64, pair_Type_Type, pair_u32_u32,
};
use crate::src::copies::lib::__vector::vector::{vector_f32, vector_f64};
use crate::src::copies::lib::array::{array_f32_4, array_f64_4};
use crate::src::copies::lib::initializer_list::{initializer_list_f32, initializer_list_f64, initializer_list_u32};
use crate::src::copies::lib::tuple::{tie_Type_Type, tuple_Type_ref_Type_ref};
use crate::src::numbers::conversions::IsMinusZero;
use crate::src::numbers::ieee754::pow;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::zone::zone::Zone;

impl Typer_BranchRefinements {
    pub unsafe fn RefineTypes(this: *mut Self, condition: *const Operation, then_branch: bool, zone: *mut Zone) {
        let comparison = Operation::TryCast_ComparisonOp(condition);
        if !comparison.is_null() {
            let lhs =
                __Cr_function_fn_ab5d5::call(&raw const (*this).type_getter_, ComparisonOp::left_Any(comparison).base);
            let rhs =
                __Cr_function_fn_ab5d5::call(&raw const (*this).type_getter_, ComparisonOp::right_Any(comparison).base);
            let mut is_signed = false;
            let mut is_less_than = false;
            match (*comparison).kind {
                comparison_op_kind::kEqual => {
                    // TODO(nicohartmann@): Add support for equality.
                    return;
                }
                comparison_op_kind::kSignedLessThan => {
                    is_signed = true;
                    is_less_than = true;
                }
                comparison_op_kind::kSignedLessThanOrEqual => {
                    is_signed = true;
                    is_less_than = false;
                }
                comparison_op_kind::kUnsignedLessThan => {
                    is_signed = false;
                    is_less_than = true;
                }
                comparison_op_kind::kUnsignedLessThanOrEqual => {
                    is_signed = false;
                    is_less_than = false;
                }
                _ => {}
            }
            let mut l_refined = rt::room!(Type);
            Type::ctor(&raw mut l_refined);
            let mut r_refined = rt::room!(Type);
            Type::ctor(&raw mut r_refined);
            if Type::IsNone(&raw const lhs) || Type::IsNone(&raw const rhs) {
                __Cr_function_fn_99a6c::call(
                    &raw const (*this).type_refiner_,
                    ComparisonOp::left_Any(comparison).base,
                    &Type::None_(),
                );
                __Cr_function_fn_99a6c::call(
                    &raw const (*this).type_refiner_,
                    ComparisonOp::right_Any(comparison).base,
                    &Type::None_(),
                );
                return;
            } else if Type::IsAny(&raw const lhs) || Type::IsAny(&raw const rhs) {
                // If either side has any type, there is not much we can do.
                return;
            }
            match (*comparison).rep.value() {
                0 => {
                    if is_signed {
                        // TODO(nicohartmann@): Support signed comparison.
                        return;
                    }
                    let l = *Type::AsWord32(&Typer::TruncateWord32Input(&raw const lhs, true, zone).base);
                    let r = *Type::AsWord32(&Typer::TruncateWord32Input(&raw const rhs, true, zone).base);
                    let mut l_restrict = rt::room!(Type);
                    Type::ctor(&raw mut l_restrict);
                    let mut r_restrict = rt::room!(Type);
                    Type::ctor(&raw mut r_restrict);
                    if is_less_than {
                        let mut t_2: pair_Type_Type = if then_branch {
                            WordOperationTyper_32::RestrictionForUnsignedLessThan_True(&raw const l, &raw const r, zone)
                        } else {
                            WordOperationTyper_32::RestrictionForUnsignedLessThan_False(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                        tuple_Type_ref_Type_ref::op_assign_Type_Type_0(
                            &mut tie_Type_Type(&raw mut l_restrict, &raw mut r_restrict),
                            &raw mut t_2,
                        );
                    } else {
                        let mut t_4: pair_Type_Type = if then_branch {
                            WordOperationTyper_32::RestrictionForUnsignedLessThanOrEqual_True(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            WordOperationTyper_32::RestrictionForUnsignedLessThanOrEqual_False(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                        tuple_Type_ref_Type_ref::op_assign_Type_Type_0(
                            &mut tie_Type_Type(&raw mut l_restrict, &raw mut r_restrict),
                            &raw mut t_4,
                        );
                    }
                    // Special handling for word32 restriction, because the inputs might
                    // have been truncated from word64 implicitly.
                    l_refined = Self::RefineWord32Type_1(this, &raw const lhs, &raw const l_restrict, zone);
                    r_refined = Self::RefineWord32Type_1(this, &raw const rhs, &raw const r_restrict, zone);
                }
                3 => {
                    let l = *Type::AsFloat64(&raw const lhs);
                    let r = *Type::AsFloat64(&raw const rhs);
                    let mut l_restrict = rt::room!(Type);
                    Type::ctor(&raw mut l_restrict);
                    let mut r_restrict = rt::room!(Type);
                    Type::ctor(&raw mut r_restrict);
                    if is_less_than {
                        let mut t_6: pair_Type_Type = if then_branch {
                            FloatOperationTyper_64::RestrictionForLessThan_True(&raw const l, &raw const r, zone)
                        } else {
                            FloatOperationTyper_64::RestrictionForLessThan_False(&raw const l, &raw const r, zone)
                        };
                        tuple_Type_ref_Type_ref::op_assign_Type_Type_0(
                            &mut tie_Type_Type(&raw mut l_restrict, &raw mut r_restrict),
                            &raw mut t_6,
                        );
                    } else {
                        let mut t_8: pair_Type_Type = if then_branch {
                            FloatOperationTyper_64::RestrictionForLessThanOrEqual_True(&raw const l, &raw const r, zone)
                        } else {
                            FloatOperationTyper_64::RestrictionForLessThanOrEqual_False(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                        tuple_Type_ref_Type_ref::op_assign_Type_Type_0(
                            &mut tie_Type_Type(&raw mut l_restrict, &raw mut r_restrict),
                            &raw mut t_8,
                        );
                    }
                    l_refined = if Type::IsNone(&raw const l_restrict) {
                        Type::None_()
                    } else {
                        Float64Type::Intersect(&raw const l, Type::AsFloat64(&raw const l_restrict), zone)
                    };
                    r_refined = if Type::IsNone(&raw const r_restrict) {
                        Type::None_()
                    } else {
                        Float64Type::Intersect(&raw const r, Type::AsFloat64(&raw const r_restrict), zone)
                    };
                }
                _ => return,
            }
            // In some cases, the refined type is not a subtype of the old type,
            // because it cannot be represented precisely. In this case we keep the
            // old type to be stable.
            if Type::IsSubtypeOf(&raw const l_refined, &raw const lhs) {
                __Cr_function_fn_99a6c::call(
                    &raw const (*this).type_refiner_,
                    ComparisonOp::left_Any(comparison).base,
                    &raw const l_refined,
                );
            }
            if Type::IsSubtypeOf(&raw const r_refined, &raw const rhs) {
                __Cr_function_fn_99a6c::call(
                    &raw const (*this).type_refiner_,
                    ComparisonOp::right_Any(comparison).base,
                    &raw const r_refined,
                );
            }
        }
    }
}

// Returns the array's least element, ignoring NaN.
// There must be at least one non-NaN element.
// Any -0 is converted to 0.
pub unsafe fn array_min_f64_4(a: *const array_f64_4) -> f64 {
    let mut x: f64 = f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*array_f64_4::op_index_const(a, i)) {
            x = rt::min(*array_f64_4::op_index_const(a, i), x);
        }
    }
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_min_f32_4(a: *const array_f32_4) -> f32 {
    let mut x: f32 = f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*array_f32_4::op_index_const(a, i)) {
            x = rt::min(*array_f32_4::op_index_const(a, i), x);
        }
    }
    if x == 0.0 { 0.0 } else { x }
}

// Returns the array's greatest element, ignoring NaN.
// There must be at least one non-NaN element.
// Any -0 is converted to 0.
pub unsafe fn array_max_f64_4(a: *const array_f64_4) -> f64 {
    let mut x: f64 = -f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*array_f64_4::op_index_const(a, i)) {
            x = rt::max(*array_f64_4::op_index_const(a, i), x);
        }
    }
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_max_f32_4(a: *const array_f32_4) -> f32 {
    let mut x: f32 = -f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*array_f32_4::op_index_const(a, i)) {
            x = rt::max(*array_f32_4::op_index_const(a, i), x);
        }
    }
    if x == 0.0 { 0.0 } else { x }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordOperationTyper_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordOperationTyper_64 {
    pub _empty: u8,
}

impl WordOperationTyper_32 {
    pub const max: u32 = u32::MAX;
}

impl WordOperationTyper_64 {
    pub const max: usize = usize::MAX;
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn FromElements(elements: *mut SmallVector_u32_16, zone: *mut Zone) -> Word32Type {
        sort_SmallVector_u32_16(elements);
        let it = unique_u32_ptr(SmallVector_u32_16::begin(elements), SmallVector_u32_16::end(elements));
        SmallVector_u32_16::pop_back(elements, distance_u32_ptr(it, SmallVector_u32_16::end(elements)) as usize);
        if SmallVector_u32_16::size(elements) <= Word32Type::kMaxSetSize as usize {
            return Word32Type::Set_16(elements, zone);
        }
        let range = Self::MakeRange_Vector_const_u32(
            base_VectorOf_SmallVector_u32_16_ref_SmallVector_u32_16_ref_256_6127c(elements).to_Vector_const_u32_u32(),
        );
        let result = Word32Type::Range(range.first, range.second, zone);
        result
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn FromElements(elements: *mut SmallVector_usize_16, zone: *mut Zone) -> Word64Type {
        sort_SmallVector_usize_16(elements);
        let it = unique_usize_ptr(SmallVector_usize_16::begin(elements), SmallVector_usize_16::end(elements));
        SmallVector_usize_16::pop_back(elements, distance_usize_ptr(it, SmallVector_usize_16::end(elements)) as usize);
        if SmallVector_usize_16::size(elements) <= Word64Type::kMaxSetSize as usize {
            return Word64Type::Set_16(elements, zone);
        }
        let range = Self::MakeRange_Vector_const_usize(
            base_VectorOf_SmallVector_usize_16_ref_SmallVector_usize_16_ref_256_7ac6f(elements)
                .to_Vector_const_usize_usize(),
        );
        let result = Word64Type::Range(range.first, range.second, zone);
        result
    }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn MakeRange(t: *const Word32Type) -> pair_u32_u32 {
        if Word32Type::is_range(t) {
            return Word32Type::range(t);
        }
        Self::MakeRange_Vector_const_u32(Word32Type::set_elements(t))
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn MakeRange(t: *const Word64Type) -> pair_usize_usize {
        if Word64Type::is_range(t) {
            return Word64Type::range(t);
        }
        Self::MakeRange_Vector_const_usize(Word64Type::set_elements(t))
    }
}

impl WordOperationTyper_32 {
    // This function tries to find a somewhat reasonable range for a given set of
    // values. If the elements span no more than half of the range, we just
    // construct the range from min(elements) to max(elements) Otherwise, we
    // consider a wrapping range because it is likely that there is a larger gap
    // in the middle of the elements. For that, we start with a wrapping range
    // from max(elements) to min(elements) and then incrementally add another
    // element either by increasing the 'to' or decreasing the 'from' of the
    // range, whichever leads to a smaller range.
    #[inline]
    pub unsafe fn MakeRange_Vector_const_u32(elements: Vector_const_u32) -> pair_u32_u32 {
        if (*elements.op_index(elements.size().wrapping_sub(1))).wrapping_sub(*elements.op_index(0)) <= Self::max / 2 {
            // Construct a non-wrapping range.
            return pair_u32_u32::new_9df7(*elements.op_index(0), *elements.op_index(elements.size().wrapping_sub(1)));
        }
        // Construct a wrapping range.
        let mut from_index: usize = elements.size().wrapping_sub(1);
        let mut to_index: usize = 0;
        while to_index.wrapping_add(1) < from_index {
            if (*elements.op_index(to_index.wrapping_add(1))).wrapping_sub(*elements.op_index(to_index))
                < (*elements.op_index(from_index)).wrapping_sub(*elements.op_index(from_index.wrapping_sub(1)))
            {
                to_index = to_index.wrapping_add(1);
            } else {
                from_index = from_index.wrapping_sub(1);
            }
        }
        pair_u32_u32::new_9df7(*elements.op_index(from_index), *elements.op_index(to_index))
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn MakeRange_Vector_const_usize(elements: Vector_const_usize) -> pair_usize_usize {
        if (*elements.op_index(elements.size().wrapping_sub(1))).wrapping_sub(*elements.op_index(0)) <= Self::max / 2 {
            // Construct a non-wrapping range.
            return pair_usize_usize::new_f4e2(
                *elements.op_index(0),
                *elements.op_index(elements.size().wrapping_sub(1)),
            );
        }
        // Construct a wrapping range.
        let mut from_index: usize = elements.size().wrapping_sub(1);
        let mut to_index: usize = 0;
        while to_index.wrapping_add(1) < from_index {
            if (*elements.op_index(to_index.wrapping_add(1))).wrapping_sub(*elements.op_index(to_index))
                < (*elements.op_index(from_index)).wrapping_sub(*elements.op_index(from_index.wrapping_sub(1)))
            {
                to_index = to_index.wrapping_add(1);
            } else {
                from_index = from_index.wrapping_sub(1);
            }
        }
        pair_usize_usize::new_f4e2(*elements.op_index(from_index), *elements.op_index(to_index))
    }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn distance(range: pair_u32_u32) -> u32 { Self::distance_u32(range.first, range.second) }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn distance(range: pair_usize_usize) -> usize { Self::distance_usize(range.first, range.second) }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn distance_u32(from: u32, to: u32) -> u32 {
        if Self::is_wrapping_u32(from, to) {
            Self::max.wrapping_sub(from).wrapping_add(to)
        } else {
            to.wrapping_sub(from)
        }
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn distance_usize(from: usize, to: usize) -> usize {
        if Self::is_wrapping_usize(from, to) {
            Self::max.wrapping_sub(from).wrapping_add(to)
        } else {
            to.wrapping_sub(from)
        }
    }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn is_wrapping(range: pair_u32_u32) -> bool { Self::is_wrapping_u32(range.first, range.second) }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn is_wrapping(range: pair_usize_usize) -> bool { Self::is_wrapping_usize(range.first, range.second) }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn is_wrapping_u32(from: u32, to: u32) -> bool { from > to }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn is_wrapping_usize(from: usize, to: usize) -> bool { from > to }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn Add(lhs: *const Word32Type, rhs: *const Word32Type, zone: *mut Zone) -> Word32Type {
        if Word32Type::is_any(lhs) || Word32Type::is_any(rhs) {
            return Word32Type::Any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if Word32Type::is_set(lhs) && Word32Type::is_set(rhs) {
            rt::large!(result_elements, SmallVector_u32_16);
            SmallVector_u32_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Word32Type::set_size(lhs) {
                let mut j: i32 = 0;
                while j < Word32Type::set_size(rhs) {
                    SmallVector_u32_16::push_back(
                        result_elements,
                        Word32Type::set_element(lhs, i).wrapping_add(Word32Type::set_element(rhs, j)),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            return {
                rt::large_temp!(t_1, SmallVector_u32_16);
                SmallVector_u32_16::ctor_SmallVector_u32_16_ref(t_1.p(), result_elements);
                Self::FromElements(t_1.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::MakeRange(lhs);
        let y = Self::MakeRange(rhs);
        // If the result would not be a complete range, we compute it.
        // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
        // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
        // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
        if Self::distance(x).wrapping_add(1) < Self::max.wrapping_sub(Self::distance(y)) {
            return Word32Type::Range(x.first.wrapping_add(y.first), x.second.wrapping_add(y.second), zone);
        }
        Word32Type::Any()
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn Add(lhs: *const Word64Type, rhs: *const Word64Type, zone: *mut Zone) -> Word64Type {
        if Word64Type::is_any(lhs) || Word64Type::is_any(rhs) {
            return Word64Type::Any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if Word64Type::is_set(lhs) && Word64Type::is_set(rhs) {
            rt::large!(result_elements, SmallVector_usize_16);
            SmallVector_usize_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Word64Type::set_size(lhs) {
                let mut j: i32 = 0;
                while j < Word64Type::set_size(rhs) {
                    SmallVector_usize_16::push_back(
                        result_elements,
                        Word64Type::set_element(lhs, i).wrapping_add(Word64Type::set_element(rhs, j)),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            return {
                rt::large_temp!(t_1, SmallVector_usize_16);
                SmallVector_usize_16::ctor_SmallVector_usize_16_ref(t_1.p(), result_elements);
                Self::FromElements(t_1.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::MakeRange(lhs);
        let y = Self::MakeRange(rhs);
        // If the result would not be a complete range, we compute it.
        // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
        // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
        // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
        if Self::distance(x).wrapping_add(1) < Self::max.wrapping_sub(Self::distance(y)) {
            return Word64Type::Range(x.first.wrapping_add(y.first), x.second.wrapping_add(y.second), zone);
        }
        Word64Type::Any()
    }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn Subtract(lhs: *const Word32Type, rhs: *const Word32Type, zone: *mut Zone) -> Word32Type {
        if Word32Type::is_any(lhs) || Word32Type::is_any(rhs) {
            return Word32Type::Any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if Word32Type::is_set(lhs) && Word32Type::is_set(rhs) {
            rt::large!(result_elements, SmallVector_u32_16);
            SmallVector_u32_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Word32Type::set_size(lhs) {
                let mut j: i32 = 0;
                while j < Word32Type::set_size(rhs) {
                    SmallVector_u32_16::push_back(
                        result_elements,
                        Word32Type::set_element(lhs, i).wrapping_sub(Word32Type::set_element(rhs, j)),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            return {
                rt::large_temp!(t_1, SmallVector_u32_16);
                SmallVector_u32_16::ctor_SmallVector_u32_16_ref(t_1.p(), result_elements);
                Self::FromElements(t_1.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::MakeRange(lhs);
        let y = Self::MakeRange(rhs);
        if !Self::is_wrapping(x) && !Self::is_wrapping(y) {
            // If the result would not be a complete range, we compute it.
            // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
            // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
            // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
            if Self::distance(x).wrapping_add(1) < Self::max.wrapping_sub(Self::distance(y)) {
                return Word32Type::Range(x.first.wrapping_sub(y.second), x.second.wrapping_sub(y.first), zone);
            }
        }
        // TODO(nicohartmann@): Improve the wrapping cases.
        Word32Type::Any()
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn Subtract(lhs: *const Word64Type, rhs: *const Word64Type, zone: *mut Zone) -> Word64Type {
        if Word64Type::is_any(lhs) || Word64Type::is_any(rhs) {
            return Word64Type::Any();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if Word64Type::is_set(lhs) && Word64Type::is_set(rhs) {
            rt::large!(result_elements, SmallVector_usize_16);
            SmallVector_usize_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Word64Type::set_size(lhs) {
                let mut j: i32 = 0;
                while j < Word64Type::set_size(rhs) {
                    SmallVector_usize_16::push_back(
                        result_elements,
                        Word64Type::set_element(lhs, i).wrapping_sub(Word64Type::set_element(rhs, j)),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            return {
                rt::large_temp!(t_1, SmallVector_usize_16);
                SmallVector_usize_16::ctor_SmallVector_usize_16_ref(t_1.p(), result_elements);
                Self::FromElements(t_1.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::MakeRange(lhs);
        let y = Self::MakeRange(rhs);
        if !Self::is_wrapping(x) && !Self::is_wrapping(y) {
            // If the result would not be a complete range, we compute it.
            // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
            // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
            // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
            if Self::distance(x).wrapping_add(1) < Self::max.wrapping_sub(Self::distance(y)) {
                return Word64Type::Range(x.first.wrapping_sub(y.second), x.second.wrapping_sub(y.first), zone);
            }
        }
        // TODO(nicohartmann@): Improve the wrapping cases.
        Word64Type::Any()
    }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn UnsignedLessThan(lhs: *const Word32Type, rhs: *const Word32Type, zone: *mut Zone) -> Word32Type {
        let can_be_true: bool = Word32Type::unsigned_min(lhs) < Word32Type::unsigned_max(rhs);
        let can_be_false: bool = Word32Type::unsigned_max(lhs) >= Word32Type::unsigned_min(rhs);
        if !can_be_true {
            return Word32Type::Constant(0);
        }
        if !can_be_false {
            return Word32Type::Constant(1);
        }
        Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn UnsignedLessThan(lhs: *const Word64Type, rhs: *const Word64Type, zone: *mut Zone) -> Word32Type {
        let can_be_true: bool = Word64Type::unsigned_min(lhs) < Word64Type::unsigned_max(rhs);
        let can_be_false: bool = Word64Type::unsigned_max(lhs) >= Word64Type::unsigned_min(rhs);
        if !can_be_true {
            return Word32Type::Constant(0);
        }
        if !can_be_false {
            return Word32Type::Constant(1);
        }
        Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
    }
}

impl WordOperationTyper_32 {
    #[inline]
    pub unsafe fn UnsignedLessThanOrEqual(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> Word32Type {
        let can_be_true: bool = Word32Type::unsigned_min(lhs) <= Word32Type::unsigned_max(rhs);
        let can_be_false: bool = Word32Type::unsigned_max(lhs) > Word32Type::unsigned_min(rhs);
        if !can_be_true {
            return Word32Type::Constant(0);
        }
        if !can_be_false {
            return Word32Type::Constant(1);
        }
        Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn UnsignedLessThanOrEqual(
        lhs: *const Word64Type,
        rhs: *const Word64Type,
        zone: *mut Zone,
    ) -> Word32Type {
        let can_be_true: bool = Word64Type::unsigned_min(lhs) <= Word64Type::unsigned_max(rhs);
        let can_be_false: bool = Word64Type::unsigned_max(lhs) > Word64Type::unsigned_min(rhs);
        if !can_be_true {
            return Word32Type::Constant(0);
        }
        if !can_be_false {
            return Word32Type::Constant(1);
        }
        Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
    }
}

impl WordOperationTyper_32 {
    // Computes the ranges to which the sides of the unsigned comparison (lhs <
    // rhs) can be restricted when the comparison is true. When the comparison is
    // true, we learn: lhs cannot be >= rhs.max and rhs cannot be <= lhs.min.
    #[inline]
    pub unsafe fn RestrictionForUnsignedLessThan_True(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> pair_Type_Type {
        let mut restrict_lhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_lhs);
        if Word32Type::unsigned_max(rhs) == 0 {
            // There is no value for lhs that could make (lhs < 0) true.
            restrict_lhs = Type::None_();
        } else {
            restrict_lhs = Word32Type::Range(0, next_smaller_u32(Word32Type::unsigned_max(rhs)), zone).base;
        }
        let mut restrict_rhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_rhs);
        if Word32Type::unsigned_min(lhs) == Self::max {
            // There is no value for rhs that could make (max < rhs) true.
            restrict_rhs = Type::None_();
        } else {
            restrict_rhs = Word32Type::Range(next_larger_u32(Word32Type::unsigned_min(lhs)), Self::max, zone).base;
        }
        pair_Type_Type::new_Type_ref_Type_ref_0(&raw mut restrict_lhs, &raw mut restrict_rhs)
    }

    // Computes the ranges to which the sides of the unsigned comparison (lhs <
    // rhs) can be restricted when the comparison is false. When the comparison is
    // false, we learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn RestrictionForUnsignedLessThan_False(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> pair_Type_Type {
        pair_Type_Type::new_Word32Type_Word32Type_0(
            &mut Word32Type::Range(Word32Type::unsigned_min(rhs), Self::max, zone),
            &mut Word32Type::Range(0, Word32Type::unsigned_max(lhs), zone),
        )
    }

    // Computes the ranges to which the sides of the unsigned comparison (lhs <=
    // rhs) can be restricted when the comparison is true. When the comparison is
    // true, we learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min.
    #[inline]
    pub unsafe fn RestrictionForUnsignedLessThanOrEqual_True(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> pair_Type_Type {
        pair_Type_Type::new_Word32Type_Word32Type_0(
            &mut Word32Type::Range(0, Word32Type::unsigned_max(rhs), zone),
            &mut Word32Type::Range(Word32Type::unsigned_min(lhs), Self::max, zone),
        )
    }

    // Computes the ranges to which the sides of the unsigned comparison (lhs <=
    // rhs) can be restricted when the comparison is false. When the comparison is
    // false, we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn RestrictionForUnsignedLessThanOrEqual_False(
        lhs: *const Word32Type,
        rhs: *const Word32Type,
        zone: *mut Zone,
    ) -> pair_Type_Type {
        let mut restrict_lhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_lhs);
        if Word32Type::unsigned_min(rhs) == Self::max {
            // There is no value for lhs that could make (lhs <= max) false.
            restrict_lhs = Type::None_();
        } else {
            restrict_lhs = Word32Type::Range(next_larger_u32(Word32Type::unsigned_min(rhs)), Self::max, zone).base;
        }
        let mut restrict_rhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_rhs);
        if Word32Type::unsigned_max(lhs) == 0 {
            // There is no value for rhs that could make (0 <= rhs) false.
            restrict_rhs = Type::None_();
        } else {
            restrict_rhs = Word32Type::Range(0, next_smaller_u32(Word32Type::unsigned_max(lhs)), zone).base;
        }
        pair_Type_Type::new_Type_ref_Type_ref_0(&raw mut restrict_lhs, &raw mut restrict_rhs)
    }

    // WidenMaximal widens one of the boundary to the extreme immediately.
    #[inline]
    pub unsafe fn WidenMaximal(
        old_type: *const Word32Type,
        new_type: *const Word32Type,
        zone: *mut Zone,
    ) -> Word32Type {
        if Word32Type::is_any(new_type) {
            return *new_type;
        }
        if Word32Type::is_wrapping(old_type) || Word32Type::is_wrapping(new_type) {
            return Word32Type::Any();
        }
        let mut result_from = Word32Type::unsigned_min(new_type);
        if result_from < Word32Type::unsigned_min(old_type) {
            result_from = 0;
        }
        let mut result_to = Word32Type::unsigned_max(new_type);
        if result_to > Word32Type::unsigned_max(old_type) {
            result_to = u32::MAX;
        }
        Word32Type::Range(result_from, result_to, zone)
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn WidenMaximal(
        old_type: *const Word64Type,
        new_type: *const Word64Type,
        zone: *mut Zone,
    ) -> Word64Type {
        if Word64Type::is_any(new_type) {
            return *new_type;
        }
        if Word64Type::is_wrapping(old_type) || Word64Type::is_wrapping(new_type) {
            return Word64Type::Any();
        }
        let mut result_from = Word64Type::unsigned_min(new_type);
        if result_from < Word64Type::unsigned_min(old_type) {
            result_from = 0;
        }
        let mut result_to = Word64Type::unsigned_max(new_type);
        if result_to > Word64Type::unsigned_max(old_type) {
            result_to = usize::MAX;
        }
        Word64Type::Range(result_from, result_to, zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64 {
    pub _empty: u8,
}

impl FloatOperationTyper_32 {
    pub const inf: f32 = f32::INFINITY;
}

impl FloatOperationTyper_64 {
    pub const inf: f64 = f64::INFINITY;
}

impl FloatOperationTyper_32 {
    pub const kSetThreshold: i32 = Float32Type::kMaxSetSize;
}

impl FloatOperationTyper_64 {
    pub const kSetThreshold: i32 = Float64Type::kMaxSetSize;
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Range(min: f32, max: f32, special_values: u32, zone: *mut Zone) -> Float32Type {
        if min == max {
            return {
                let mut t_2 = rt::room!([f32; 1]);
                rt::temp!(t_1, vector_f32);
                vector_f32::ctor_initializer_list_f32(
                    t_1.p(),
                    initializer_list_f32 {
                        __begin_: {
                            t_2 = [min + 0.0];
                            &raw const t_2
                        } as *const f32,
                        __size_: 1,
                    },
                );
                Self::Set(t_1.live(), special_values, zone)
            };
        }
        Float32Type::Range_u32(min, max, special_values, zone)
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Range(min: f64, max: f64, special_values: u32, zone: *mut Zone) -> Float64Type {
        if min == max {
            return {
                let mut t_2 = rt::room!([f64; 1]);
                rt::temp!(t_1, vector_f64);
                vector_f64::ctor_initializer_list_f64(
                    t_1.p(),
                    initializer_list_f64 {
                        __begin_: {
                            t_2 = [min + 0.0];
                            &raw const t_2
                        } as *const f64,
                        __size_: 1,
                    },
                );
                Self::Set(t_1.live(), special_values, zone)
            };
        }
        Float64Type::Range_u32(min, max, special_values, zone)
    }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Set(elements: *mut vector_f32, mut special_values: u32, zone: *mut Zone) -> Float32Type {
        if base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_c96d0(
            elements,
            &FloatOperationTyper_32_Set_Lambda_427 { _empty: 0 },
        ) > 0
        {
            special_values |= Float32Type::kNaN;
        }
        if base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_548c6(
            elements,
            &FloatOperationTyper_32_Set_Lambda_430 { _empty: 0 },
        ) > 0
        {
            special_values |= Float32Type::kMinusZero;
        }
        sort_vector_f32(elements);
        vector_f32::erase(
            elements,
            __wrap_iter_const_f32_ptr::new_f32_ptr_0(unique___wrap_iter_f32_ptr(
                vector_f32::begin(elements),
                vector_f32::end(elements),
            )),
            __wrap_iter_const_f32_ptr::new_f32_ptr_0(vector_f32::end(elements)),
        );
        if vector_f32::empty(elements) {
            return Float32Type::OnlySpecialValues(special_values);
        }
        if vector_f32::size(elements) > Float32Type::kMaxSetSize as usize {
            return Self::Range(*vector_f32::front(elements), *vector_f32::back(elements), special_values, zone);
        }
        Float32Type::Set_u32(elements, special_values, zone)
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Set(elements: *mut vector_f64, mut special_values: u32, zone: *mut Zone) -> Float64Type {
        if base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_0dd8c(
            elements,
            &FloatOperationTyper_64_Set_Lambda_427 { _empty: 0 },
        ) > 0
        {
            special_values |= Float64Type::kNaN;
        }
        if base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_bfc19(
            elements,
            &FloatOperationTyper_64_Set_Lambda_430 { _empty: 0 },
        ) > 0
        {
            special_values |= Float64Type::kMinusZero;
        }
        sort_vector_f64(elements);
        vector_f64::erase(
            elements,
            __wrap_iter_const_f64_ptr::new_f64_ptr_0(unique___wrap_iter_f64_ptr(
                vector_f64::begin(elements),
                vector_f64::end(elements),
            )),
            __wrap_iter_const_f64_ptr::new_f64_ptr_0(vector_f64::end(elements)),
        );
        if vector_f64::empty(elements) {
            return Float64Type::OnlySpecialValues(special_values);
        }
        if vector_f64::size(elements) > Float64Type::kMaxSetSize as usize {
            return Self::Range(*vector_f64::front(elements), *vector_f64::back(elements), special_values, zone);
        }
        Float64Type::Set_u32(elements, special_values, zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Set_Lambda_427 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Set_Lambda_427 {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Set_Lambda_427 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { isnan(v) }
}

impl FloatOperationTyper_64_Set_Lambda_427 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f64) -> bool { isnan_f64(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Set_Lambda_430 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Set_Lambda_430 {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Set_Lambda_430 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { IsMinusZero(v as f64) }
}

impl FloatOperationTyper_64_Set_Lambda_430 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f64) -> bool { IsMinusZero(v) }
}

impl FloatOperationTyper_32 {
    // Check if the elements in the set are all integers. This ignores special
    // values (NaN, -0)!
    #[inline]
    pub unsafe fn IsIntegerSet(t: *const Float32Type) -> bool {
        if !Float32Type::is_set(t) {
            return false;
        }
        let size = Float32Type::set_size(t);
        let mut unused_ipart = 0.0f32;
        let min = Float32Type::set_element(t, 0);
        if modf(min, &raw mut unused_ipart) as f64 != 0.0 {
            return false;
        }
        if min == -Self::inf {
            return false;
        }
        let max = Float32Type::set_element(t, size.wrapping_sub(1));
        if modf(max, &raw mut unused_ipart) as f64 != 0.0 {
            return false;
        }
        if max == Self::inf {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if modf(Float32Type::set_element(t, i), &raw mut unused_ipart) as f64 != 0.0 {
                return false;
            }
        }
        true
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn IsIntegerSet(t: *const Float64Type) -> bool {
        if !Float64Type::is_set(t) {
            return false;
        }
        let size = Float64Type::set_size(t);
        let mut unused_ipart = 0.0f64;
        let min = Float64Type::set_element(t, 0);
        if rt::math::modf(min, &raw mut unused_ipart) != 0.0 {
            return false;
        }
        if min == -Self::inf {
            return false;
        }
        let max = Float64Type::set_element(t, size.wrapping_sub(1));
        if rt::math::modf(max, &raw mut unused_ipart) != 0.0 {
            return false;
        }
        if max == Self::inf {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if rt::math::modf(Float64Type::set_element(t, i), &raw mut unused_ipart) != 0.0 {
                return false;
            }
        }
        true
    }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn IsZeroish(l: *const Float32Type) -> bool {
        Float32Type::has_nan(l) || Float32Type::has_minus_zero(l) || Float32Type::Contains(l, 0.0)
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn IsZeroish(l: *const Float64Type) -> bool {
        Float64Type::has_nan(l) || Float64Type::has_minus_zero(l) || Float64Type::Contains(l, 0.0)
    }
}

impl FloatOperationTyper_32 {
    // Tries to construct the product of two sets where values are generated using
    // {combine}. Returns Type::Invalid() if a set cannot be constructed (e.g.
    // because the result exceeds the maximal number of set elements).
    #[inline]
    pub unsafe fn ProductSet(
        l: *const Float32Type,
        r: *const Float32Type,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut __Cr_function_fn_8287d,
    ) -> Type {
        let mut results = vector_f32::new();
        let _results = rt::guard(&raw mut results);
        let CombineWithLeft = FloatOperationTyper_32_ProductSet_Lambda_482 { r, results: &raw mut results, combine };
        let mut i: i32 = 0;
        while i < Float32Type::set_size(l) {
            FloatOperationTyper_32_ProductSet_Lambda_482::call(
                &raw const CombineWithLeft,
                Float32Type::set_element(l, i),
            );
            i = i.wrapping_add(1);
        }
        if Float32Type::has_minus_zero(l) {
            FloatOperationTyper_32_ProductSet_Lambda_482::call(&raw const CombineWithLeft, -0.0f64 as f32);
        }
        if Float32Type::has_nan(l) {
            FloatOperationTyper_32_ProductSet_Lambda_482::call(&raw const CombineWithLeft, nan_v_32);
        }
        if base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_3358a(
            &raw mut results,
            &FloatOperationTyper_32_ProductSet_Lambda_496 { _empty: 0 },
        ) > 0
        {
            special_values |= Float32Type::kNaN;
        }
        if base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_53534(
            &raw mut results,
            &FloatOperationTyper_32_ProductSet_Lambda_499 { _empty: 0 },
        ) > 0
        {
            special_values |= Float32Type::kMinusZero;
        }
        sort_vector_f32(&raw mut results);
        let it = unique___wrap_iter_f32_ptr(vector_f32::begin(&raw mut results), vector_f32::end(&raw mut results));
        if distance___wrap_iter_f32_ptr(vector_f32::begin(&raw mut results), it) > Self::kSetThreshold as isize {
            return Type::Invalid();
        }
        vector_f32::erase(
            &raw mut results,
            __wrap_iter_const_f32_ptr::new_f32_ptr_0(it),
            __wrap_iter_const_f32_ptr::new_f32_ptr_0(vector_f32::end(&raw mut results)),
        );
        if vector_f32::empty(&raw const results) {
            return Float32Type::OnlySpecialValues(special_values).base;
        }
        Self::Set(&mut rt::scoped(vector_f32::new_vector_f32_ref(&raw mut results)).0, special_values, zone).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn ProductSet(
        l: *const Float64Type,
        r: *const Float64Type,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut __Cr_function_fn_1fac5,
    ) -> Type {
        let mut results = vector_f64::new();
        let _results = rt::guard(&raw mut results);
        let CombineWithLeft = FloatOperationTyper_64_ProductSet_Lambda_482 { r, results: &raw mut results, combine };
        let mut i: i32 = 0;
        while i < Float64Type::set_size(l) {
            FloatOperationTyper_64_ProductSet_Lambda_482::call(
                &raw const CombineWithLeft,
                Float64Type::set_element(l, i),
            );
            i = i.wrapping_add(1);
        }
        if Float64Type::has_minus_zero(l) {
            FloatOperationTyper_64_ProductSet_Lambda_482::call(&raw const CombineWithLeft, -0.0);
        }
        if Float64Type::has_nan(l) {
            FloatOperationTyper_64_ProductSet_Lambda_482::call(&raw const CombineWithLeft, nan_v_64);
        }
        if base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_734f0(
            &raw mut results,
            &FloatOperationTyper_64_ProductSet_Lambda_496 { _empty: 0 },
        ) > 0
        {
            special_values |= Float64Type::kNaN;
        }
        if base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_67a30(
            &raw mut results,
            &FloatOperationTyper_64_ProductSet_Lambda_499 { _empty: 0 },
        ) > 0
        {
            special_values |= Float64Type::kMinusZero;
        }
        sort_vector_f64(&raw mut results);
        let it = unique___wrap_iter_f64_ptr(vector_f64::begin(&raw mut results), vector_f64::end(&raw mut results));
        if distance___wrap_iter_f64_ptr(vector_f64::begin(&raw mut results), it) > Self::kSetThreshold as isize {
            return Type::Invalid();
        }
        vector_f64::erase(
            &raw mut results,
            __wrap_iter_const_f64_ptr::new_f64_ptr_0(it),
            __wrap_iter_const_f64_ptr::new_f64_ptr_0(vector_f64::end(&raw mut results)),
        );
        if vector_f64::empty(&raw const results) {
            return Float64Type::OnlySpecialValues(special_values).base;
        }
        Self::Set(&mut rt::scoped(vector_f64::new_vector_f64_ref(&raw mut results)).0, special_values, zone).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_ProductSet_Lambda_482 {
    pub r: *const Float64Type,
    pub results: *mut vector_f64,
    pub combine: *mut __Cr_function_fn_1fac5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_ProductSet_Lambda_482 {
    pub r: *const Float32Type,
    pub results: *mut vector_f32,
    pub combine: *mut __Cr_function_fn_8287d,
}

impl FloatOperationTyper_32_ProductSet_Lambda_482 {
    #[inline]
    pub unsafe fn call(this: *const Self, left: f32) {
        let mut j: i32 = 0;
        while j < Float32Type::set_size((*this).r) {
            vector_f32::__Cr_push_back_f32_ref_591d1(
                (*this).results,
                &mut __Cr_function_fn_8287d::call((*this).combine, left, Float32Type::set_element((*this).r, j)),
            );
            j = j.wrapping_add(1);
        }
        if Float32Type::has_minus_zero((*this).r) {
            vector_f32::__Cr_push_back_f32_ref_591d1(
                (*this).results,
                &mut __Cr_function_fn_8287d::call((*this).combine, left, -0.0f64 as f32),
            );
        }
        if Float32Type::has_nan((*this).r) {
            vector_f32::__Cr_push_back_f32_ref_591d1(
                (*this).results,
                &mut __Cr_function_fn_8287d::call((*this).combine, left, nan_v_32),
            );
        }
    }
}

impl FloatOperationTyper_64_ProductSet_Lambda_482 {
    #[inline]
    pub unsafe fn call(this: *const Self, left: f64) {
        let mut j: i32 = 0;
        while j < Float64Type::set_size((*this).r) {
            vector_f64::__Cr_push_back_f64_ref_12cf7(
                (*this).results,
                &mut __Cr_function_fn_1fac5::call((*this).combine, left, Float64Type::set_element((*this).r, j)),
            );
            j = j.wrapping_add(1);
        }
        if Float64Type::has_minus_zero((*this).r) {
            vector_f64::__Cr_push_back_f64_ref_12cf7(
                (*this).results,
                &mut __Cr_function_fn_1fac5::call((*this).combine, left, -0.0),
            );
        }
        if Float64Type::has_nan((*this).r) {
            vector_f64::__Cr_push_back_f64_ref_12cf7(
                (*this).results,
                &mut __Cr_function_fn_1fac5::call((*this).combine, left, nan_v_64),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_ProductSet_Lambda_496 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_ProductSet_Lambda_496 {
    pub _empty: u8,
}

impl FloatOperationTyper_32_ProductSet_Lambda_496 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { isnan(v) }
}

impl FloatOperationTyper_64_ProductSet_Lambda_496 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f64) -> bool { isnan_f64(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_ProductSet_Lambda_499 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_ProductSet_Lambda_499 {
    pub _empty: u8,
}

impl FloatOperationTyper_32_ProductSet_Lambda_499 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { IsMinusZero(v as f64) }
}

impl FloatOperationTyper_64_ProductSet_Lambda_499 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f64) -> bool { IsMinusZero(v) }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Add(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::NaN().base;
        }
        let maybe_nan: bool = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero: bool = true;
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::LeastUpperBound(&raw const l, &Float32Type::Constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::LeastUpperBound(&raw const r, &Float32Type::Constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 =
            if maybe_nan { Float32Type::kNaN } else { 0 } | if maybe_minuszero { Float32Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_32_Add_Lambda { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_8287d);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_9522d(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float32Type::minmax(&raw const l);
        let l_min: *mut f32 = get_0_f32_f32(&raw mut parts);
        let l_max: *mut f32 = get_1_f32_f32(&raw mut parts);
        let mut parts_2 = Float32Type::minmax(&raw const r);
        let r_min: *mut f32 = get_0_f32_f32(&raw mut parts_2);
        let r_max: *mut f32 = get_1_f32_f32(&raw mut parts_2);
        let mut results = rt::room!(array_f32_4);
        *array_f32_4::op_index(&raw mut results, 0) = *l_min + *r_min;
        *array_f32_4::op_index(&raw mut results, 1) = *l_min + *r_max;
        *array_f32_4::op_index(&raw mut results, 2) = *l_max + *r_min;
        *array_f32_4::op_index(&raw mut results, 3) = *l_max + *r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*array_f32_4::op_index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= Float32Type::kNaN;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float32Type::OnlySpecialValues(special_values).base;
            }
        }
        let result_min = array_min_f32_4(&raw const results);
        let result_max = array_max_f32_4(&raw const results);
        Self::Range(result_min, result_max, special_values, zone).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Add(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::NaN().base;
        }
        let maybe_nan: bool = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero: bool = true;
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::LeastUpperBound(&raw const l, &Float64Type::Constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::LeastUpperBound(&raw const r, &Float64Type::Constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 =
            if maybe_nan { Float64Type::kNaN } else { 0 } | if maybe_minuszero { Float64Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_64_Add_Lambda { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_1fac5);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_df0ed(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float64Type::minmax(&raw const l);
        let l_min: *mut f64 = get_0_f64_f64(&raw mut parts);
        let l_max: *mut f64 = get_1_f64_f64(&raw mut parts);
        let mut parts_2 = Float64Type::minmax(&raw const r);
        let r_min: *mut f64 = get_0_f64_f64(&raw mut parts_2);
        let r_max: *mut f64 = get_1_f64_f64(&raw mut parts_2);
        let mut results = rt::room!(array_f64_4);
        *array_f64_4::op_index(&raw mut results, 0) = *l_min + *r_min;
        *array_f64_4::op_index(&raw mut results, 1) = *l_min + *r_max;
        *array_f64_4::op_index(&raw mut results, 2) = *l_max + *r_min;
        *array_f64_4::op_index(&raw mut results, 3) = *l_max + *r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*array_f64_4::op_index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= Float64Type::kNaN;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float64Type::OnlySpecialValues(special_values).base;
            }
        }
        let result_min = array_min_f64_4(&raw const results);
        let result_max = array_max_f64_4(&raw const results);
        Self::Range(result_min, result_max, special_values, zone).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Add_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Add_Lambda {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Add_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a + b }
}

impl FloatOperationTyper_64_Add_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a + b }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Subtract(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::NaN().base;
        }
        let maybe_nan: bool = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero: bool = false;
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::LeastUpperBound(&raw const l, &Float32Type::Constant(0.0), zone);
            maybe_minuszero = Float32Type::Contains(&raw const r, 0.0);
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::LeastUpperBound(&raw const r, &Float32Type::Constant(0.0), zone);
        }
        let mut special_values: u32 =
            if maybe_nan { Float32Type::kNaN } else { 0 } | if maybe_minuszero { Float32Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_32_Subtract_Lambda { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_8287d);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_25ddc(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float32Type::minmax(&raw const l);
        let l_min: *mut f32 = get_0_f32_f32(&raw mut parts);
        let l_max: *mut f32 = get_1_f32_f32(&raw mut parts);
        let mut parts_2 = Float32Type::minmax(&raw const r);
        let r_min: *mut f32 = get_0_f32_f32(&raw mut parts_2);
        let r_max: *mut f32 = get_1_f32_f32(&raw mut parts_2);
        let mut results = rt::room!(array_f32_4);
        *array_f32_4::op_index(&raw mut results, 0) = *l_min - *r_min;
        *array_f32_4::op_index(&raw mut results, 1) = *l_min - *r_max;
        *array_f32_4::op_index(&raw mut results, 2) = *l_max - *r_min;
        *array_f32_4::op_index(&raw mut results, 3) = *l_max - *r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*array_f32_4::op_index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= Float32Type::kNaN;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float32Type::NaN().base;
            }
        }
        let result_min = array_min_f32_4(&raw const results);
        let result_max = array_max_f32_4(&raw const results);
        Self::Range(result_min, result_max, special_values, zone).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Subtract(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::NaN().base;
        }
        let maybe_nan: bool = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero: bool = false;
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::LeastUpperBound(&raw const l, &Float64Type::Constant(0.0), zone);
            maybe_minuszero = Float64Type::Contains(&raw const r, 0.0);
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::LeastUpperBound(&raw const r, &Float64Type::Constant(0.0), zone);
        }
        let mut special_values: u32 =
            if maybe_nan { Float64Type::kNaN } else { 0 } | if maybe_minuszero { Float64Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_64_Subtract_Lambda { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_1fac5);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_a4ad9(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float64Type::minmax(&raw const l);
        let l_min: *mut f64 = get_0_f64_f64(&raw mut parts);
        let l_max: *mut f64 = get_1_f64_f64(&raw mut parts);
        let mut parts_2 = Float64Type::minmax(&raw const r);
        let r_min: *mut f64 = get_0_f64_f64(&raw mut parts_2);
        let r_max: *mut f64 = get_1_f64_f64(&raw mut parts_2);
        let mut results = rt::room!(array_f64_4);
        *array_f64_4::op_index(&raw mut results, 0) = *l_min - *r_min;
        *array_f64_4::op_index(&raw mut results, 1) = *l_min - *r_max;
        *array_f64_4::op_index(&raw mut results, 2) = *l_max - *r_min;
        *array_f64_4::op_index(&raw mut results, 3) = *l_max - *r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*array_f64_4::op_index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= Float64Type::kNaN;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return Float64Type::NaN().base;
            }
        }
        let result_min = array_min_f64_4(&raw const results);
        let result_max = array_max_f64_4(&raw const results);
        Self::Range(result_min, result_max, special_values, zone).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Subtract_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Subtract_Lambda {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Subtract_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a - b }
}

impl FloatOperationTyper_64_Subtract_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a - b }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Multiply(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::NaN().base;
        }
        let maybe_nan: bool = Float32Type::has_nan(&raw const l)
            || Float32Type::has_nan(&raw const r)
            || (Self::IsZeroish(&raw const l)
                && (Float32Type::min(&raw const r) == -Self::inf || Float32Type::max(&raw const r) == Self::inf))
            || (Self::IsZeroish(&raw const r)
                && (Float32Type::min(&raw const l) == -Self::inf || Float32Type::max(&raw const r) == Self::inf));
        // Try to rule out -0.
        let maybe_minuszero: bool = Float32Type::has_minus_zero(&raw const l)
            || Float32Type::has_minus_zero(&raw const r)
            || (Self::IsZeroish(&raw const l) && (Float32Type::min(&raw const r) as f64) < 0.0)
            || (Self::IsZeroish(&raw const r) && (Float32Type::min(&raw const l) as f64) < 0.0);
        if Float32Type::has_minus_zero(&raw const l) {
            l = Float32Type::LeastUpperBound(&raw const l, &Float32Type::Constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::LeastUpperBound(&raw const r, &Float32Type::Constant(0.0), zone);
        }
        let mut special_values: u32 =
            if maybe_nan { Float32Type::kNaN } else { 0 } | if maybe_minuszero { Float32Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_32_Multiply_Lambda { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_8287d);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_3bbb5(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float32Type::minmax(&raw const l);
        let l_min: *mut f32 = get_0_f32_f32(&raw mut parts);
        let l_max: *mut f32 = get_1_f32_f32(&raw mut parts);
        let mut parts_2 = Float32Type::minmax(&raw const r);
        let r_min: *mut f32 = get_0_f32_f32(&raw mut parts_2);
        let r_max: *mut f32 = get_1_f32_f32(&raw mut parts_2);
        let mut results = rt::room!(array_f32_4);
        *array_f32_4::op_index(&raw mut results, 0) = *l_min * *r_min;
        *array_f32_4::op_index(&raw mut results, 1) = *l_min * *r_max;
        *array_f32_4::op_index(&raw mut results, 2) = *l_max * *r_min;
        *array_f32_4::op_index(&raw mut results, 3) = *l_max * *r_max;
        for i in 0..4i32 {
            if isnan(*array_f32_4::op_index(&raw mut results, i as usize)) {
                return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
            }
        }
        let mut result_min = array_min_f32_4(&raw const results);
        let mut result_max = array_max_f32_4(&raw const results);
        if result_min as f64 <= 0.0 && 0.0 <= result_max as f64 && ((*l_min as f64) < 0.0 || (*r_min as f64) < 0.0) {
            special_values |= Float32Type::kMinusZero;
            // Remove -0.
            result_min = (result_min as f64 + 0.0) as f32;
            result_max = (result_max as f64 + 0.0) as f32;
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((*l_min == -Self::inf || *l_max == Self::inf) && (*r_min as f64 <= 0.0 && 0.0 <= *r_max as f64))
            || ((*r_min == -Self::inf || *r_max == Self::inf) && (*l_min as f64 <= 0.0 && 0.0 <= *l_max as f64))
        {
            special_values |= Float32Type::kNaN;
        }
        let type_ = Self::Range(result_min, result_max, special_values, zone);
        type_.base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Multiply(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::NaN().base;
        }
        let maybe_nan: bool = Float64Type::has_nan(&raw const l)
            || Float64Type::has_nan(&raw const r)
            || (Self::IsZeroish(&raw const l)
                && (Float64Type::min(&raw const r) == -Self::inf || Float64Type::max(&raw const r) == Self::inf))
            || (Self::IsZeroish(&raw const r)
                && (Float64Type::min(&raw const l) == -Self::inf || Float64Type::max(&raw const r) == Self::inf));
        // Try to rule out -0.
        let maybe_minuszero: bool = Float64Type::has_minus_zero(&raw const l)
            || Float64Type::has_minus_zero(&raw const r)
            || (Self::IsZeroish(&raw const l) && Float64Type::min(&raw const r) < 0.0)
            || (Self::IsZeroish(&raw const r) && Float64Type::min(&raw const l) < 0.0);
        if Float64Type::has_minus_zero(&raw const l) {
            l = Float64Type::LeastUpperBound(&raw const l, &Float64Type::Constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::LeastUpperBound(&raw const r, &Float64Type::Constant(0.0), zone);
        }
        let mut special_values: u32 =
            if maybe_nan { Float64Type::kNaN } else { 0 } | if maybe_minuszero { Float64Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_64_Multiply_Lambda { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_1fac5);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_60c95(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float64Type::minmax(&raw const l);
        let l_min: *mut f64 = get_0_f64_f64(&raw mut parts);
        let l_max: *mut f64 = get_1_f64_f64(&raw mut parts);
        let mut parts_2 = Float64Type::minmax(&raw const r);
        let r_min: *mut f64 = get_0_f64_f64(&raw mut parts_2);
        let r_max: *mut f64 = get_1_f64_f64(&raw mut parts_2);
        let mut results = rt::room!(array_f64_4);
        *array_f64_4::op_index(&raw mut results, 0) = *l_min * *r_min;
        *array_f64_4::op_index(&raw mut results, 1) = *l_min * *r_max;
        *array_f64_4::op_index(&raw mut results, 2) = *l_max * *r_min;
        *array_f64_4::op_index(&raw mut results, 3) = *l_max * *r_max;
        for i in 0..4i32 {
            if isnan_f64(*array_f64_4::op_index(&raw mut results, i as usize)) {
                return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
            }
        }
        let mut result_min = array_min_f64_4(&raw const results);
        let mut result_max = array_max_f64_4(&raw const results);
        if result_min <= 0.0 && 0.0 <= result_max && (*l_min < 0.0 || *r_min < 0.0) {
            special_values |= Float64Type::kMinusZero;
            // Remove -0.
            result_min += 0.0;
            result_max += 0.0;
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((*l_min == -Self::inf || *l_max == Self::inf) && (*r_min <= 0.0 && 0.0 <= *r_max))
            || ((*r_min == -Self::inf || *r_max == Self::inf) && (*l_min <= 0.0 && 0.0 <= *l_max))
        {
            special_values |= Float64Type::kNaN;
        }
        let type_ = Self::Range(result_min, result_max, special_values, zone);
        type_.base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Multiply_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Multiply_Lambda {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Multiply_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a * b }
}

impl FloatOperationTyper_64_Multiply_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a * b }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Divide(l: *const Float32Type, r: *const Float32Type, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if Float32Type::is_only_nan(l) || Float32Type::is_only_nan(r) {
            return Float32Type::NaN().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_32_Divide_Lambda { _empty: 0 };
        if Float32Type::is_set(l) && Float32Type::is_set(r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_8287d);
                __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_146b1(t_1.p(), combine);
                Self::ProductSet(l, r, 0, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        let mut parts = Float32Type::minmax(l);
        let l_min: *mut f32 = get_0_f32_f32(&raw mut parts);
        let l_max: *mut f32 = get_1_f32_f32(&raw mut parts);
        let mut parts_2 = Float32Type::minmax(r);
        let r_min: *mut f32 = get_0_f32_f32(&raw mut parts_2);
        let r_max: *mut f32 = get_1_f32_f32(&raw mut parts_2);
        let maybe_nan: bool = Float32Type::has_nan(l)
            || Self::IsZeroish(r)
            || ((*l_min == -Self::inf || *l_max == Self::inf) && (*r_min == -Self::inf || *r_max == Self::inf));
        // Try to rule out -0.
        let mut maybe_minuszero: bool =
            (Float32Type::has_minus_zero(l) && *r_max > 0.0) || (Float32Type::Contains(l, 0.0) && *r_min < 0.0);
        // if l can be negative and r can be positive, check if it can happen that
        // the division can produce a minus zero. by dividing a small negative
        // number by a large positive number.
        if !maybe_minuszero && *l_min < 0.0 && *r_max > 0.0 {
            let closest_neg: f32 = if *l_max < 0.0 { *l_max } else { -1e-45 };
            maybe_minuszero = is_minus_zero_f32(closest_neg / *r_max);
        }
        // Repeat the same for a small positive number and a large negative number.
        if !maybe_minuszero && *l_max > 0.0 && *r_min < 0.0 {
            let closest_pos: f32 = if *l_min > 0.0 { *l_min } else { 1e-45 };
            maybe_minuszero = is_minus_zero_f32(closest_pos / *r_min);
        }
        let special_values: u32 =
            if maybe_nan { Float32Type::kNaN } else { 0 } | if maybe_minuszero { Float32Type::kMinusZero } else { 0 };
        let r_all_positive: bool = *r_min >= 0.0 && !Float32Type::has_minus_zero(r);
        let r_all_negative: bool = *r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if *r_min > 0.0 && !Float32Type::has_minus_zero(r) {
                let mut results = rt::room!(array_f32_4);
                *array_f32_4::op_index(&raw mut results, 0) = *l_min / *r_min;
                *array_f32_4::op_index(&raw mut results, 1) = *l_min / *r_max;
                *array_f32_4::op_index(&raw mut results, 2) = *l_max / *r_min;
                *array_f32_4::op_index(&raw mut results, 3) = *l_max / *r_max;
                for res in
                    rt::values(array_f32_4::begin(&raw mut results).__i_, array_f32_4::end(&raw mut results).__i_)
                {
                    if isnan(res) {
                        return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
                    }
                }
                let result_min = array_min_f32_4(&raw const results);
                let result_max = array_max_f32_4(&raw const results);
                return Self::Range(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if *l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::Range(-Self::inf, next_smaller_f32(0.0), special_values, zone).base;
                } else {
                    // All values are positive.
                    return Self::Range(0.0, Self::inf, special_values, zone).base;
                }
            } else if *l_min >= 0.0 && !Float32Type::has_minus_zero(l) {
                if r_all_positive {
                    return Self::Range(0.0, Self::inf, special_values, zone).base;
                } else {
                    // All values are negative.
                    return Self::Range(-Self::inf, next_smaller_f32(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        Float32Type::Any(special_values).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Divide(l: *const Float64Type, r: *const Float64Type, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if Float64Type::is_only_nan(l) || Float64Type::is_only_nan(r) {
            return Float64Type::NaN().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_64_Divide_Lambda { _empty: 0 };
        if Float64Type::is_set(l) && Float64Type::is_set(r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_1fac5);
                __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_325dc(t_1.p(), combine);
                Self::ProductSet(l, r, 0, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        let mut parts = Float64Type::minmax(l);
        let l_min: *mut f64 = get_0_f64_f64(&raw mut parts);
        let l_max: *mut f64 = get_1_f64_f64(&raw mut parts);
        let mut parts_2 = Float64Type::minmax(r);
        let r_min: *mut f64 = get_0_f64_f64(&raw mut parts_2);
        let r_max: *mut f64 = get_1_f64_f64(&raw mut parts_2);
        let maybe_nan: bool = Float64Type::has_nan(l)
            || Self::IsZeroish(r)
            || ((*l_min == -Self::inf || *l_max == Self::inf) && (*r_min == -Self::inf || *r_max == Self::inf));
        // Try to rule out -0.
        let mut maybe_minuszero: bool =
            (Float64Type::has_minus_zero(l) && *r_max > 0.0) || (Float64Type::Contains(l, 0.0) && *r_min < 0.0);
        // if l can be negative and r can be positive, check if it can happen that
        // the division can produce a minus zero. by dividing a small negative
        // number by a large positive number.
        if !maybe_minuszero && *l_min < 0.0 && *r_max > 0.0 {
            let closest_neg: f64 = if *l_max < 0.0 { *l_max } else { -5e-324 };
            maybe_minuszero = is_minus_zero_f64(closest_neg / *r_max);
        }
        // Repeat the same for a small positive number and a large negative number.
        if !maybe_minuszero && *l_max > 0.0 && *r_min < 0.0 {
            let closest_pos: f64 = if *l_min > 0.0 { *l_min } else { 5e-324 };
            maybe_minuszero = is_minus_zero_f64(closest_pos / *r_min);
        }
        let special_values: u32 =
            if maybe_nan { Float64Type::kNaN } else { 0 } | if maybe_minuszero { Float64Type::kMinusZero } else { 0 };
        let r_all_positive: bool = *r_min >= 0.0 && !Float64Type::has_minus_zero(r);
        let r_all_negative: bool = *r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if *r_min > 0.0 && !Float64Type::has_minus_zero(r) {
                let mut results = rt::room!(array_f64_4);
                *array_f64_4::op_index(&raw mut results, 0) = *l_min / *r_min;
                *array_f64_4::op_index(&raw mut results, 1) = *l_min / *r_max;
                *array_f64_4::op_index(&raw mut results, 2) = *l_max / *r_min;
                *array_f64_4::op_index(&raw mut results, 3) = *l_max / *r_max;
                for res in
                    rt::values(array_f64_4::begin(&raw mut results).__i_, array_f64_4::end(&raw mut results).__i_)
                {
                    if isnan_f64(res) {
                        return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
                    }
                }
                let result_min = array_min_f64_4(&raw const results);
                let result_max = array_max_f64_4(&raw const results);
                return Self::Range(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if *l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::Range(-Self::inf, next_smaller_f64(0.0), special_values, zone).base;
                } else {
                    // All values are positive.
                    return Self::Range(0.0, Self::inf, special_values, zone).base;
                }
            } else if *l_min >= 0.0 && !Float64Type::has_minus_zero(l) {
                if r_all_positive {
                    return Self::Range(0.0, Self::inf, special_values, zone).base;
                } else {
                    // All values are negative.
                    return Self::Range(-Self::inf, next_smaller_f64(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        Float64Type::Any(special_values).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Divide_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Divide_Lambda {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Divide_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 {
        if !isfinite(a) && !isfinite(b) {
            return nan_v_32;
        }
        if IsMinusZero(b as f64) {
            // +-0 / -0 ==> NaN
            if a == 0.0 || isnan(a) {
                return nan_v_32;
            }
            return if a > 0.0 { -FloatOperationTyper_32::inf } else { FloatOperationTyper_32::inf };
        }
        if b == 0.0 {
            // +-0 / 0 ==> NaN
            if a == 0.0 || isnan(a) {
                return nan_v_32;
            }
            return if a > 0.0 { FloatOperationTyper_32::inf } else { -FloatOperationTyper_32::inf };
        }
        a / b
    }
}

impl FloatOperationTyper_64_Divide_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 {
        if !isfinite_f64(a) && !isfinite_f64(b) {
            return nan_v_64;
        }
        if IsMinusZero(b) {
            // +-0 / -0 ==> NaN
            if a == 0.0 || isnan_f64(a) {
                return nan_v_64;
            }
            return if a > 0.0 { -FloatOperationTyper_64::inf } else { FloatOperationTyper_64::inf };
        }
        if b == 0.0 {
            // +-0 / 0 ==> NaN
            if a == 0.0 || isnan_f64(a) {
                return nan_v_64;
            }
            return if a > 0.0 { FloatOperationTyper_64::inf } else { -FloatOperationTyper_64::inf };
        }
        a / b
    }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Modulus(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::NaN().base;
        }
        let maybe_nan: bool = Float32Type::has_nan(&raw const l)
            || Self::IsZeroish(&raw const r)
            || Float32Type::min(&raw const l) == -Self::inf
            || Float32Type::max(&raw const l) == Self::inf;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero: bool = Float32Type::min(&raw const l) < 0.0;
        if Float32Type::has_minus_zero(&raw const l) {
            maybe_minuszero = true;
            l = Float32Type::LeastUpperBound(&raw const l, &Float32Type::Constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) {
            r = Float32Type::LeastUpperBound(&raw const r, &Float32Type::Constant(0.0), zone);
        }
        let special_values: u32 =
            if maybe_nan { Float32Type::kNaN } else { 0 } | if maybe_minuszero { Float32Type::kMinusZero } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::IsIntegerSet(&raw const l) && Self::IsIntegerSet(&raw const r) {
            let mut parts = Float32Type::minmax(&raw const l);
            let l_min: *mut f32 = get_0_f32_f32(&raw mut parts);
            let l_max: *mut f32 = get_1_f32_f32(&raw mut parts);
            let mut parts_2 = Float32Type::minmax(&raw const r);
            let r_min: *mut f32 = get_0_f32_f32(&raw mut parts_2);
            let r_max: *mut f32 = get_1_f32_f32(&raw mut parts_2);
            // l % r is:
            // - never greater than abs(l)
            // - never greater than abs(r) - 1
            let l_abs: f32 = rt::max(crate::lib::__math::abs::abs(*l_min), crate::lib::__math::abs::abs(*l_max));
            let mut r_abs: f32 = rt::max(crate::lib::__math::abs::abs(*r_min), crate::lib::__math::abs::abs(*r_max));
            // If rhs is 0, we can only produce NaN.
            if r_abs == 0.0 {
                return Float32Type::NaN().base;
            }
            r_abs -= 1.0;
            let abs: f32 = rt::min(l_abs, r_abs);
            let mut min = 0.0f64 as f32;
            let mut max = 0.0f64 as f32;
            if *l_min as f64 >= 0.0 {
                // {l} positive.
                max = abs;
            } else if *l_max as f64 <= 0.0 {
                // {l} negative.
                min = (0.0 - abs as f64) as f32;
            } else {
                // {l} positive or negative.
                min = (0.0 - abs as f64) as f32;
                max = abs;
            }
            if min == max {
                return {
                    let mut t_2 = rt::room!([f32; 1]);
                    rt::temp!(t_1, vector_f32);
                    vector_f32::ctor_initializer_list_f32(
                        t_1.p(),
                        initializer_list_f32 {
                            __begin_: {
                                t_2 = [min];
                                &raw const t_2
                            } as *const f32,
                            __size_: 1,
                        },
                    );
                    Self::Set(t_1.live(), special_values, zone).base
                };
            }
            return Self::Range(min, max, special_values, zone).base;
        }
        // Otherwise, we give up.
        Float32Type::Any(special_values).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Modulus(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::NaN().base;
        }
        let maybe_nan: bool = Float64Type::has_nan(&raw const l)
            || Self::IsZeroish(&raw const r)
            || Float64Type::min(&raw const l) == -Self::inf
            || Float64Type::max(&raw const l) == Self::inf;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero: bool = Float64Type::min(&raw const l) < 0.0;
        if Float64Type::has_minus_zero(&raw const l) {
            maybe_minuszero = true;
            l = Float64Type::LeastUpperBound(&raw const l, &Float64Type::Constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) {
            r = Float64Type::LeastUpperBound(&raw const r, &Float64Type::Constant(0.0), zone);
        }
        let special_values: u32 =
            if maybe_nan { Float64Type::kNaN } else { 0 } | if maybe_minuszero { Float64Type::kMinusZero } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::IsIntegerSet(&raw const l) && Self::IsIntegerSet(&raw const r) {
            let mut parts = Float64Type::minmax(&raw const l);
            let l_min: *mut f64 = get_0_f64_f64(&raw mut parts);
            let l_max: *mut f64 = get_1_f64_f64(&raw mut parts);
            let mut parts_2 = Float64Type::minmax(&raw const r);
            let r_min: *mut f64 = get_0_f64_f64(&raw mut parts_2);
            let r_max: *mut f64 = get_1_f64_f64(&raw mut parts_2);
            // l % r is:
            // - never greater than abs(l)
            // - never greater than abs(r) - 1
            let l_abs: f64 = rt::max(abs_f64(*l_min), abs_f64(*l_max));
            let mut r_abs: f64 = rt::max(abs_f64(*r_min), abs_f64(*r_max));
            // If rhs is 0, we can only produce NaN.
            if r_abs == 0.0 {
                return Float64Type::NaN().base;
            }
            r_abs -= 1.0;
            let abs: f64 = rt::min(l_abs, r_abs);
            let mut min: f64 = 0.0;
            let mut max: f64 = 0.0;
            if *l_min >= 0.0 {
                // {l} positive.
                max = abs;
            } else if *l_max <= 0.0 {
                // {l} negative.
                min = 0.0 - abs;
            } else {
                // {l} positive or negative.
                min = 0.0 - abs;
                max = abs;
            }
            if min == max {
                return {
                    let mut t_2 = rt::room!([f64; 1]);
                    rt::temp!(t_1, vector_f64);
                    vector_f64::ctor_initializer_list_f64(
                        t_1.p(),
                        initializer_list_f64 {
                            __begin_: {
                                t_2 = [min];
                                &raw const t_2
                            } as *const f64,
                            __size_: 1,
                        },
                    );
                    Self::Set(t_1.live(), special_values, zone).base
                };
            }
            return Self::Range(min, max, special_values, zone).base;
        }
        // Otherwise, we give up.
        Float64Type::Any(special_values).base
    }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Min(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::NaN().base;
        }
        let maybe_nan: bool = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero: bool = false;
        if Float32Type::has_minus_zero(&raw const l) && !((Float32Type::max(&raw const r) as f64) < 0.0) {
            maybe_minuszero = true;
            l = Float32Type::LeastUpperBound(&raw const l, &Float32Type::Constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) && !((Float32Type::max(&raw const l) as f64) < 0.0) {
            maybe_minuszero = true;
            r = Float32Type::LeastUpperBound(&raw const r, &Float32Type::Constant(0.0), zone);
        }
        let special_values: u32 =
            if maybe_nan { Float32Type::kNaN } else { 0 } | if maybe_minuszero { Float32Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_32_Min_Lambda { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_8287d);
                __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_1545c(t_1.p(), combine);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float32Type::minmax(&raw const l);
        let l_min: *mut f32 = get_0_f32_f32(&raw mut parts);
        let l_max: *mut f32 = get_1_f32_f32(&raw mut parts);
        let mut parts_2 = Float32Type::minmax(&raw const r);
        let r_min: *mut f32 = get_0_f32_f32(&raw mut parts_2);
        let r_max: *mut f32 = get_1_f32_f32(&raw mut parts_2);
        let min: f32 = rt::min(*l_min, *r_min);
        let max: f32 = rt::min(*l_max, *r_max);
        Self::Range(min, max, special_values, zone).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Min(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::NaN().base;
        }
        let maybe_nan: bool = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero: bool = false;
        if Float64Type::has_minus_zero(&raw const l) && !(Float64Type::max(&raw const r) < 0.0) {
            maybe_minuszero = true;
            l = Float64Type::LeastUpperBound(&raw const l, &Float64Type::Constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) && !(Float64Type::max(&raw const l) < 0.0) {
            maybe_minuszero = true;
            r = Float64Type::LeastUpperBound(&raw const r, &Float64Type::Constant(0.0), zone);
        }
        let special_values: u32 =
            if maybe_nan { Float64Type::kNaN } else { 0 } | if maybe_minuszero { Float64Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_64_Min_Lambda { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_1fac5);
                __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_3a25c(t_1.p(), combine);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float64Type::minmax(&raw const l);
        let l_min: *mut f64 = get_0_f64_f64(&raw mut parts);
        let l_max: *mut f64 = get_1_f64_f64(&raw mut parts);
        let mut parts_2 = Float64Type::minmax(&raw const r);
        let r_min: *mut f64 = get_0_f64_f64(&raw mut parts_2);
        let r_max: *mut f64 = get_1_f64_f64(&raw mut parts_2);
        let min: f64 = rt::min(*l_min, *r_min);
        let max: f64 = rt::min(*l_max, *r_max);
        Self::Range(min, max, special_values, zone).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Min_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Min_Lambda {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Min_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { rt::min(a, b) }
}

impl FloatOperationTyper_64_Min_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { rt::min(a, b) }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Max(mut l: Float32Type, mut r: Float32Type, zone: *mut Zone) -> Type {
        if Float32Type::is_only_nan(&raw const l) || Float32Type::is_only_nan(&raw const r) {
            return Float32Type::NaN().base;
        }
        let maybe_nan: bool = Float32Type::has_nan(&raw const l) || Float32Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero: bool = false;
        if Float32Type::has_minus_zero(&raw const l) && !(Float32Type::min(&raw const r) as f64 > 0.0) {
            maybe_minuszero = true;
            l = Float32Type::LeastUpperBound(&raw const l, &Float32Type::Constant(0.0), zone);
        }
        if Float32Type::has_minus_zero(&raw const r) && !(Float32Type::min(&raw const l) as f64 > 0.0) {
            maybe_minuszero = true;
            r = Float32Type::LeastUpperBound(&raw const r, &Float32Type::Constant(0.0), zone);
        }
        let special_values: u32 =
            if maybe_nan { Float32Type::kNaN } else { 0 } | if maybe_minuszero { Float32Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_32_Max_Lambda { _empty: 0 };
        if Float32Type::is_set(&raw const l) && Float32Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_8287d);
                __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_7f9b6(t_1.p(), combine);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float32Type::minmax(&raw const l);
        let l_min: *mut f32 = get_0_f32_f32(&raw mut parts);
        let l_max: *mut f32 = get_1_f32_f32(&raw mut parts);
        let mut parts_2 = Float32Type::minmax(&raw const r);
        let r_min: *mut f32 = get_0_f32_f32(&raw mut parts_2);
        let r_max: *mut f32 = get_1_f32_f32(&raw mut parts_2);
        let min: f32 = rt::max(*l_min, *r_min);
        let max: f32 = rt::max(*l_max, *r_max);
        Self::Range(min, max, special_values, zone).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Max(mut l: Float64Type, mut r: Float64Type, zone: *mut Zone) -> Type {
        if Float64Type::is_only_nan(&raw const l) || Float64Type::is_only_nan(&raw const r) {
            return Float64Type::NaN().base;
        }
        let maybe_nan: bool = Float64Type::has_nan(&raw const l) || Float64Type::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero: bool = false;
        if Float64Type::has_minus_zero(&raw const l) && !(Float64Type::min(&raw const r) > 0.0) {
            maybe_minuszero = true;
            l = Float64Type::LeastUpperBound(&raw const l, &Float64Type::Constant(0.0), zone);
        }
        if Float64Type::has_minus_zero(&raw const r) && !(Float64Type::min(&raw const l) > 0.0) {
            maybe_minuszero = true;
            r = Float64Type::LeastUpperBound(&raw const r, &Float64Type::Constant(0.0), zone);
        }
        let special_values: u32 =
            if maybe_nan { Float64Type::kNaN } else { 0 } | if maybe_minuszero { Float64Type::kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_64_Max_Lambda { _empty: 0 };
        if Float64Type::is_set(&raw const l) && Float64Type::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_1fac5);
                __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_b6ab4(t_1.p(), combine);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = Float64Type::minmax(&raw const l);
        let l_min: *mut f64 = get_0_f64_f64(&raw mut parts);
        let l_max: *mut f64 = get_1_f64_f64(&raw mut parts);
        let mut parts_2 = Float64Type::minmax(&raw const r);
        let r_min: *mut f64 = get_0_f64_f64(&raw mut parts_2);
        let r_max: *mut f64 = get_1_f64_f64(&raw mut parts_2);
        let min: f64 = rt::max(*l_min, *r_min);
        let max: f64 = rt::max(*l_max, *r_max);
        Self::Range(min, max, special_values, zone).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Max_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Max_Lambda {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Max_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { rt::max(a, b) }
}

impl FloatOperationTyper_64_Max_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { rt::max(a, b) }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Power(l: *const Float32Type, r: *const Float32Type, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if Float32Type::is_only_nan(r) {
            return Float32Type::NaN().base;
        }
        // x ** +-0 => 1.
        if Float32Type::is_constant_f32(r, 0.0) || Float32Type::is_only_minus_zero(r) {
            return Float32Type::Constant(1.0).base;
        }
        if Float32Type::is_only_nan(l) {
            // NaN ** 0 => 1.
            if Float32Type::Contains(r, 0.0) || Float32Type::has_minus_zero(r) {
                return Float32Type::Set_initializer_list_f32_ref(
                    initializer_list_f32 { __begin_: &[1.0f32] as *const [f32; 1] as *const f32, __size_: 1 },
                    Float32Type::kNaN,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return Float32Type::NaN().base;
        }
        let mut maybe_nan: bool = Float32Type::has_nan(l) || Float32Type::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if Float32Type::Contains(r, -Self::inf) || Float32Type::Contains(r, Self::inf) {
            if Float32Type::Contains(l, 1.0) || Float32Type::Contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if (Float32Type::min(l) as f64) < 0.0 && !Self::IsIntegerSet(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero: bool = (Float32Type::min(l) as f64) < 0.0 || Float32Type::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { Float32Type::kNaN } else { 0 }
            | if maybe_minus_zero { Float32Type::kMinusZero } else { 0 }
            | Float32Type::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = FloatOperationTyper_32_Power_Lambda { _empty: 0 };
        if Float32Type::is_set(l) && Float32Type::is_set(r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_8287d);
                __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_f65c4(t_1.p(), combine);
                Self::ProductSet(l, r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float32Type::Any(special_values).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Power(l: *const Float64Type, r: *const Float64Type, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if Float64Type::is_only_nan(r) {
            return Float64Type::NaN().base;
        }
        // x ** +-0 => 1.
        if Float64Type::is_constant_f64(r, 0.0) || Float64Type::is_only_minus_zero(r) {
            return Float64Type::Constant(1.0).base;
        }
        if Float64Type::is_only_nan(l) {
            // NaN ** 0 => 1.
            if Float64Type::Contains(r, 0.0) || Float64Type::has_minus_zero(r) {
                return Float64Type::Set_initializer_list_f64_ref(
                    initializer_list_f64 { __begin_: &[1.0f64] as *const [f64; 1] as *const f64, __size_: 1 },
                    Float64Type::kNaN,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return Float64Type::NaN().base;
        }
        let mut maybe_nan: bool = Float64Type::has_nan(l) || Float64Type::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if Float64Type::Contains(r, -Self::inf) || Float64Type::Contains(r, Self::inf) {
            if Float64Type::Contains(l, 1.0) || Float64Type::Contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if Float64Type::min(l) < 0.0 && !Self::IsIntegerSet(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero: bool = Float64Type::min(l) < 0.0 || Float64Type::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { Float64Type::kNaN } else { 0 }
            | if maybe_minus_zero { Float64Type::kMinusZero } else { 0 }
            | Float64Type::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = FloatOperationTyper_64_Power_Lambda { _empty: 0 };
        if Float64Type::is_set(l) && Float64Type::is_set(r) {
            let result: Type = {
                rt::large_temp!(t_1, __Cr_function_fn_1fac5);
                __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_224b1(t_1.p(), combine);
                Self::ProductSet(l, r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float64Type::Any(special_values).base
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_64_Power_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_32_Power_Lambda {
    pub _empty: u8,
}

impl FloatOperationTyper_32_Power_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { pow(a as f64, b as f64) as f32 }
}

impl FloatOperationTyper_64_Power_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { pow(a, b) }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn Atan2(l: *const Float32Type, r: *const Float32Type, zone: *mut Zone) -> Type {
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn Atan2(l: *const Float64Type, r: *const Float64Type, zone: *mut Zone) -> Type {
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base
    }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn LessThan(lhs: *const Float32Type, rhs: *const Float32Type, zone: *mut Zone) -> Type {
        let mut can_be_true: bool = false;
        let mut can_be_false: bool = false;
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
            return Word32Type::Constant(0).base;
        }
        if !can_be_false {
            return Word32Type::Constant(1).base;
        }
        Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
        .base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn LessThan(lhs: *const Float64Type, rhs: *const Float64Type, zone: *mut Zone) -> Type {
        let mut can_be_true: bool = false;
        let mut can_be_false: bool = false;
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
            return Word32Type::Constant(0).base;
        }
        if !can_be_false {
            return Word32Type::Constant(1).base;
        }
        Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
        .base
    }
}

impl FloatOperationTyper_32 {
    #[inline]
    pub unsafe fn LessThanOrEqual(lhs: *const Float32Type, rhs: *const Float32Type, zone: *mut Zone) -> Type {
        let mut can_be_true: bool = false;
        let mut can_be_false: bool = false;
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
            return Word32Type::Constant(0).base;
        }
        if !can_be_false {
            return Word32Type::Constant(1).base;
        }
        Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
        .base
    }
}

impl FloatOperationTyper_64 {
    #[inline]
    pub unsafe fn LessThanOrEqual(lhs: *const Float64Type, rhs: *const Float64Type, zone: *mut Zone) -> Type {
        let mut can_be_true: bool = false;
        let mut can_be_false: bool = false;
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
            return Word32Type::Constant(0).base;
        }
        if !can_be_false {
            return Word32Type::Constant(1).base;
        }
        Word32Type::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
        .base
    }

    // Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    // restricted when the comparison is true. When the comparison is true, we
    // learn: lhs cannot be >= rhs.max and rhs cannot be <= lhs.min and neither
    // can be NaN.
    #[inline]
    pub unsafe fn RestrictionForLessThan_True(
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        zone: *mut Zone,
    ) -> pair_Type_Type {
        // If either side is only NaN, this comparison can never be true.
        if Float64Type::is_only_nan(lhs) || Float64Type::is_only_nan(rhs) {
            return pair_Type_Type::new_Type_Type_0(&mut Type::None_(), &mut Type::None_());
        }
        let mut restrict_lhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_lhs);
        if Float64Type::max(rhs) == -Self::inf {
            // There is no value for lhs that could make (lhs < -inf) true.
            restrict_lhs = Type::None_();
        } else {
            let max = next_smaller_f64(Float64Type::max(rhs));
            let sv: u32 = if max >= 0.0 { Float64Type::kMinusZero } else { Float64Type::kNoSpecialValues };
            restrict_lhs = Float64Type::Range_u32(-Self::inf, max, sv, zone).base;
        }
        let mut restrict_rhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_rhs);
        if Float64Type::min(lhs) == Self::inf {
            // There is no value for rhs that could make (inf < rhs) true.
            restrict_rhs = Type::None_();
        } else {
            let min = next_larger_f64(Float64Type::min(lhs));
            let sv: u32 = if min <= 0.0 { Float64Type::kMinusZero } else { Float64Type::kNoSpecialValues };
            restrict_rhs = Float64Type::Range_u32(min, Self::inf, sv, zone).base;
        }
        pair_Type_Type::new_Type_ref_Type_ref_0(&raw mut restrict_lhs, &raw mut restrict_rhs)
    }

    // Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    // restricted when the comparison is false. When the comparison is false, we
    // learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn RestrictionForLessThan_False(
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        zone: *mut Zone,
    ) -> pair_Type_Type {
        let mut restrict_lhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_lhs);
        if Float64Type::has_nan(rhs) {
            restrict_lhs = Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        } else {
            let lhs_sv: u32 = Float64Type::kNaN
                | if Float64Type::min(rhs) <= 0.0 { Float64Type::kMinusZero } else { Float64Type::kNoSpecialValues };
            restrict_lhs = Float64Type::Range_u32(Float64Type::min(rhs), Self::inf, lhs_sv, zone).base;
        }
        let mut restrict_rhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_rhs);
        if Float64Type::has_nan(lhs) {
            restrict_rhs = Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        } else {
            let rhs_sv: u32 = Float64Type::kNaN
                | if Float64Type::max(lhs) >= 0.0 { Float64Type::kMinusZero } else { Float64Type::kNoSpecialValues };
            restrict_rhs = Float64Type::Range_u32(-Self::inf, Float64Type::max(lhs), rhs_sv, zone).base;
        }
        pair_Type_Type::new_Type_ref_Type_ref_0(&raw mut restrict_lhs, &raw mut restrict_rhs)
    }

    // Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    // be restricted when the comparison is true. When the comparison is true, we
    // learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min and neither can
    // be NaN.
    #[inline]
    pub unsafe fn RestrictionForLessThanOrEqual_True(
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        zone: *mut Zone,
    ) -> pair_Type_Type {
        // If either side is only NaN, this comparison can never be true.
        if Float64Type::is_only_nan(lhs) || Float64Type::is_only_nan(rhs) {
            return pair_Type_Type::new_Type_Type_0(&mut Type::None_(), &mut Type::None_());
        }
        let lhs_sv: u32 =
            if Float64Type::max(rhs) >= 0.0 { Float64Type::kMinusZero } else { Float64Type::kNoSpecialValues };
        let rhs_sv: u32 =
            if Float64Type::min(lhs) <= 0.0 { Float64Type::kMinusZero } else { Float64Type::kNoSpecialValues };
        pair_Type_Type::new_Float64Type_Float64Type_0(
            &mut Float64Type::Range_u32(-Self::inf, Float64Type::max(rhs), lhs_sv, zone),
            &mut Float64Type::Range_u32(Float64Type::min(lhs), Self::inf, rhs_sv, zone),
        )
    }

    // Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    // be restricted when the comparison is false. When the comparison is false,
    // we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn RestrictionForLessThanOrEqual_False(
        lhs: *const Float64Type,
        rhs: *const Float64Type,
        zone: *mut Zone,
    ) -> pair_Type_Type {
        let mut restrict_lhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_lhs);
        if Float64Type::has_nan(rhs) {
            restrict_lhs = Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        } else if Float64Type::min(rhs) == Self::inf {
            // The only value for lhs that could make (lhs <= inf) false is NaN.
            restrict_lhs = Float64Type::NaN().base;
        } else {
            let min = next_larger_f64(Float64Type::min(rhs));
            let sv: u32 =
                Float64Type::kNaN | if min <= 0.0 { Float64Type::kMinusZero } else { Float64Type::kNoSpecialValues };
            restrict_lhs = Float64Type::Range_u32(min, Self::inf, sv, zone).base;
        }
        let mut restrict_rhs = rt::room!(Type);
        Type::ctor(&raw mut restrict_rhs);
        if Float64Type::has_nan(lhs) {
            restrict_rhs = Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        } else if Float64Type::max(lhs) == -Self::inf {
            // The only value for rhs that could make (-inf <= rhs) false is NaN.
            restrict_rhs = Float64Type::NaN().base;
        } else {
            let max = next_smaller_f64(Float64Type::max(lhs));
            let sv: u32 =
                Float64Type::kNaN | if max >= 0.0 { Float64Type::kMinusZero } else { Float64Type::kNoSpecialValues };
            restrict_rhs = Float64Type::Range_u32(-Self::inf, max, sv, zone).base;
        }
        pair_Type_Type::new_Type_ref_Type_ref_0(&raw mut restrict_lhs, &raw mut restrict_rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer {
    pub _empty: u8,
}

impl Typer {
    #[inline]
    pub unsafe fn TypeForRepresentation(rep: RegisterRepresentation) -> Type {
        match rep.value() {
            0 => return Word32Type::Any().base,
            1 => return Word64Type::Any().base,
            2 => return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base,
            3 => return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base,
            4 | 5 | 6 | 7 => {
                // TODO(nicohartmann@): Support these representations.
                return Type::Any();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeForRepresentation_Vector_const_RegisterRepresentation(
        reps: Vector_const_RegisterRepresentation,
        zone: *mut Zone,
    ) -> Type {
        if reps.size() == 1 {
            return Self::TypeForRepresentation(*reps.op_index(0));
        }
        rt::large!(tuple_types, SmallVector_Type_4);
        SmallVector_Type_4::ctor(tuple_types);
        let _tuple_types = rt::guard(tuple_types);
        for rep in rt::values(reps.begin(), reps.end()) {
            SmallVector_Type_4::push_back(tuple_types, Self::TypeForRepresentation(rep));
        }
        TupleType::Tuple(VectorOf_SmallVector_Type_4_ref(tuple_types), zone).base
    }

    #[inline]
    pub unsafe fn TypeConstant(kind: ConstantOp_Kind, mut value: ConstantOp_Storage) -> Type {
        match kind {
            constant_op_kind::kFloat32 => {
                if Float32::is_nan(value.float32()) {
                    return Float32Type::NaN().base;
                }
                if IsMinusZero(Float32::get_scalar(value.float32()) as f64) {
                    return Float32Type::MinusZero().base;
                }
                Float32Type::Constant(Float32::get_scalar(value.float32())).base
            }
            constant_op_kind::kFloat64 => {
                if Float64::is_nan(value.float64()) {
                    return Float64Type::NaN().base;
                }
                if IsMinusZero(Float64::get_scalar(value.float64())) {
                    return Float64Type::MinusZero().base;
                }
                Float64Type::Constant(Float64::get_scalar(value.float64())).base
            }
            constant_op_kind::kWord32 => Word32Type::Constant(value.integral as u32).base,
            constant_op_kind::kWord64 => Word64Type::Constant(value.integral).base,
            _ => {
                // TODO(nicohartmann@): Support remaining {kind}s.
                Type::Any()
            }
        }
    }

    #[inline]
    pub unsafe fn TypeProjection(input: *const Type, idx: u16) -> Type {
        if Type::IsNone(input) {
            return Type::None_();
        }
        if !Type::IsTuple(input) {
            return Type::Any();
        }
        let tuple: *const TupleType = Type::AsTuple(input);
        *TupleType::element(tuple, idx as i32)
    }

    #[inline]
    pub unsafe fn TypeWordBinop(
        left_type: Type,
        right_type: Type,
        kind: WordBinopOp_Kind,
        rep: WordRepresentation,
        zone: *mut Zone,
    ) -> Type {
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            match kind {
                word_binop_op_kind::kAdd => Self::TypeWord32Add(&raw const left_type, &raw const right_type, zone),
                word_binop_op_kind::kSub => Self::TypeWord32Sub(&raw const left_type, &raw const right_type, zone),
                _ => {
                    // TODO(nicohartmann@): Support remaining {kind}s.
                    Word32Type::Any().base
                }
            }
        } else {
            match kind {
                word_binop_op_kind::kAdd => Self::TypeWord64Add(&raw const left_type, &raw const right_type, zone),
                word_binop_op_kind::kSub => Self::TypeWord64Sub(&raw const left_type, &raw const right_type, zone),
                _ => {
                    // TODO(nicohartmann@): Support remaining {kind}s.
                    Word64Type::Any().base
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TypeWord32Add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        let l = Self::TruncateWord32Input(lhs, true, zone);
        let r = Self::TruncateWord32Input(rhs, true, zone);
        WordOperationTyper_32::Add(&raw const l, &raw const r, zone).base
    }

    #[inline]
    pub unsafe fn TypeWord32Sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        let l = Self::TruncateWord32Input(lhs, true, zone);
        let r = Self::TruncateWord32Input(rhs, true, zone);
        WordOperationTyper_32::Subtract(&raw const l, &raw const r, zone).base
    }

    #[inline]
    pub unsafe fn TypeWord64Add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kWord64) || !Self::InputIs(rhs, type_kind::kWord64) {
            return Word64Type::Any().base;
        }
        let l: *const Word64Type = Type::AsWord64(lhs);
        let r: *const Word64Type = Type::AsWord64(rhs);
        WordOperationTyper_64::Add(l, r, zone).base
    }

    #[inline]
    pub unsafe fn TypeWord64Sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kWord64) || !Self::InputIs(rhs, type_kind::kWord64) {
            return Word64Type::Any().base;
        }
        let l: *const Word64Type = Type::AsWord64(lhs);
        let r: *const Word64Type = Type::AsWord64(rhs);
        WordOperationTyper_64::Subtract(l, r, zone).base
    }

    #[inline]
    pub unsafe fn TypeFloatBinop(
        left_type: Type,
        right_type: Type,
        kind: FloatBinopOp_Kind,
        rep: FloatRepresentation,
        zone: *mut Zone,
    ) -> Type {
        if op_eq_MaybeRegisterRepresentation(rep.base.base, FloatRepresentation::Float32().base.base) {
            match kind {
                float_binop_op_kind::kAdd => {
                    return Self::TypeFloat32Add(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kSub => {
                    return Self::TypeFloat32Sub(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kMul => {
                    return Self::TypeFloat32Mul(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kDiv => {
                    return Self::TypeFloat32Div(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kMod => {
                    return Self::TypeFloat32Mod(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kMin => {
                    return Self::TypeFloat32Min(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kMax => {
                    return Self::TypeFloat32Max(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kPower => {
                    return Self::TypeFloat32Power(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kAtan2 => {
                    return Self::TypeFloat32Atan2(&raw const left_type, &raw const right_type, zone);
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code")
        } else {
            match kind {
                float_binop_op_kind::kAdd => {
                    return Self::TypeFloat64Add(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kSub => {
                    return Self::TypeFloat64Sub(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kMul => {
                    return Self::TypeFloat64Mul(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kDiv => {
                    return Self::TypeFloat64Div(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kMod => {
                    return Self::TypeFloat64Mod(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kMin => {
                    return Self::TypeFloat64Min(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kMax => {
                    return Self::TypeFloat64Max(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kPower => {
                    return Self::TypeFloat64Power(&raw const left_type, &raw const right_type, zone);
                }
                float_binop_op_kind::kAtan2 => {
                    return Self::TypeFloat64Atan2(&raw const left_type, &raw const right_type, zone);
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    #[inline]
    pub unsafe fn TypeFloat32Add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Add(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Subtract(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Mul(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Multiply(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Div(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Divide(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Mod(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Modulus(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Min(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Min(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Max(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Max(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Power(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Power(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Atan2(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return Float32Type::Any(Float32Type::kNaN | Float32Type::kMinusZero).base;
        }
        let l: *const Float32Type = Type::AsFloat32(lhs);
        let r: *const Float32Type = Type::AsFloat32(rhs);
        FloatOperationTyper_32::Atan2(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Add(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Subtract(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Mul(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Multiply(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Div(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Divide(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Mod(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Modulus(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Min(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Min(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Max(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Max(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Power(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Power(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Atan2(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return Float64Type::Any(Float64Type::kNaN | Float64Type::kMinusZero).base;
        }
        let l: *const Float64Type = Type::AsFloat64(lhs);
        let r: *const Float64Type = Type::AsFloat64(rhs);
        FloatOperationTyper_64::Atan2(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeOverflowCheckedBinop(
        left_type: *const Type,
        right_type: *const Type,
        kind: OverflowCheckedBinopOp_Kind,
        rep: WordRepresentation,
        zone: *mut Zone,
    ) -> Type {
        if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base) {
            match kind {
                overflow_checked_binop_op_kind::kSignedAdd => {
                    return Self::TypeWord32OverflowCheckedAdd(left_type, right_type, zone);
                }
                overflow_checked_binop_op_kind::kSignedSub | overflow_checked_binop_op_kind::kSignedMul => {
                    // TODO(nicohartmann@): Support these.
                    return TupleType::Tuple_Type_ref(
                        &Word32Type::Any().base,
                        &Word32Type::Set_initializer_list_u32_ref(
                            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                            zone,
                        )
                        .base,
                        zone,
                    )
                    .base;
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code")
        } else {
            match kind {
                overflow_checked_binop_op_kind::kSignedAdd
                | overflow_checked_binop_op_kind::kSignedSub
                | overflow_checked_binop_op_kind::kSignedMul => {
                    // TODO(nicohartmann@): Support these.
                    return TupleType::Tuple_Type_ref(
                        &Word64Type::Any().base,
                        &Word32Type::Set_initializer_list_u32_ref(
                            initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                            zone,
                        )
                        .base,
                        zone,
                    )
                    .base;
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    #[inline]
    pub unsafe fn TypeWord32OverflowCheckedAdd(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        let l = Self::TruncateWord32Input(lhs, true, zone);
        let r = Self::TruncateWord32Input(rhs, true, zone);
        let value = WordOperationTyper_32::Add(&raw const l, &raw const r, zone);
        // We check for signed overflow and if the topmost bits of both opperands
        // are 0, we know that the result cannot overflow.
        if (0xC0000000 & Word32Type::unsigned_max(&raw const l)) == 0
            && (0xC0000000 & Word32Type::unsigned_max(&raw const r)) == 0
        {
            // Cannot overflow.
            return TupleType::Tuple_Type_ref(&raw const value.base, &Word32Type::Constant(0).base, zone).base;
        }
        // Special case for two constant inputs to figure out the overflow.
        if Word32Type::is_constant(&raw const l) && Word32Type::is_constant(&raw const r) {
            let msb_mask: u32 = 0x80000000;
            let l_msb: u32 =
                *optional_u32::__Cr_op_deref_d5339(&mut Word32Type::try_get_constant(&raw const l)) & msb_mask;
            let r_msb: u32 =
                *optional_u32::__Cr_op_deref_d5339(&mut Word32Type::try_get_constant(&raw const r)) & msb_mask;
            if l_msb != r_msb {
                // Different sign bits can never lead to an overflow.
                return TupleType::Tuple_Type_ref(&raw const value.base, &Word32Type::Constant(0).base, zone).base;
            }
            let value_msb: u32 =
                *optional_u32::__Cr_op_deref_d5339(&mut Word32Type::try_get_constant(&raw const value)) & msb_mask;
            let overflow = if value_msb == l_msb { 0i32 } else { 1i32 } as u32;
            return TupleType::Tuple_Type_ref(&raw const value.base, &Word32Type::Constant(overflow).base, zone).base;
        }
        // Otherwise we accept some imprecision.
        TupleType::Tuple_Type_ref(
            &raw const value.base,
            &Word32Type::Set_initializer_list_u32_ref(
                initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                zone,
            )
            .base,
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn TypeComparison(
        lhs: *const Type,
        rhs: *const Type,
        rep: RegisterRepresentation,
        kind: ComparisonOp_Kind,
        zone: *mut Zone,
    ) -> Type {
        match rep.value() {
            0 => return Self::TypeWord32Comparison(lhs, rhs, kind, zone),
            1 => return Self::TypeWord64Comparison(lhs, rhs, kind, zone),
            2 => return Self::TypeFloat32Comparison(lhs, rhs, kind, zone),
            3 => return Self::TypeFloat64Comparison(lhs, rhs, kind, zone),
            4 | 5 | 6 | 7 => {
                if Type::IsNone(lhs) || Type::IsNone(rhs) {
                    return Type::None_();
                }
                // TODO(nicohartmann@): Support those cases.
                return Word32Type::Set_initializer_list_u32_ref(
                    initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeWord32Comparison(
        lhs: *const Type,
        rhs: *const Type,
        kind: ComparisonOp_Kind,
        zone: *mut Zone,
    ) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        let l = Self::TruncateWord32Input(lhs, true, zone);
        let r = Self::TruncateWord32Input(rhs, true, zone);
        match kind {
            comparison_op_kind::kEqual
            | comparison_op_kind::kSignedLessThan
            | comparison_op_kind::kSignedLessThanOrEqual => {
                // TODO(nicohartmann@): Support this.
                return Word32Type::Set_initializer_list_u32_ref(
                    initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            comparison_op_kind::kUnsignedLessThan => {
                return WordOperationTyper_32::UnsignedLessThan(&raw const l, &raw const r, zone).base;
            }
            comparison_op_kind::kUnsignedLessThanOrEqual => {
                return WordOperationTyper_32::UnsignedLessThanOrEqual(&raw const l, &raw const r, zone).base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeWord64Comparison(
        lhs: *const Type,
        rhs: *const Type,
        kind: ComparisonOp_Kind,
        zone: *mut Zone,
    ) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        match kind {
            comparison_op_kind::kEqual
            | comparison_op_kind::kSignedLessThan
            | comparison_op_kind::kSignedLessThanOrEqual => {
                // TODO(nicohartmann@): Support this.
                return Word32Type::Set_initializer_list_u32_ref(
                    initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            comparison_op_kind::kUnsignedLessThan => {
                return WordOperationTyper_64::UnsignedLessThan(Type::AsWord64(lhs), Type::AsWord64(rhs), zone).base;
            }
            comparison_op_kind::kUnsignedLessThanOrEqual => {
                return WordOperationTyper_64::UnsignedLessThanOrEqual(Type::AsWord64(lhs), Type::AsWord64(rhs), zone)
                    .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeFloat32Comparison(
        lhs: *const Type,
        rhs: *const Type,
        kind: ComparisonOp_Kind,
        zone: *mut Zone,
    ) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        match kind {
            comparison_op_kind::kEqual => {
                // TODO(nicohartmann@): Support this.
                return Word32Type::Set_initializer_list_u32_ref(
                    initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            comparison_op_kind::kSignedLessThan => {
                return FloatOperationTyper_32::LessThan(Type::AsFloat32(lhs), Type::AsFloat32(rhs), zone);
            }
            comparison_op_kind::kSignedLessThanOrEqual => {
                return FloatOperationTyper_32::LessThanOrEqual(Type::AsFloat32(lhs), Type::AsFloat32(rhs), zone);
            }
            comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kUnsignedLessThanOrEqual => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn TypeFloat64Comparison(
        lhs: *const Type,
        rhs: *const Type,
        kind: ComparisonOp_Kind,
        zone: *mut Zone,
    ) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        match kind {
            comparison_op_kind::kEqual => {
                // TODO(nicohartmann@): Support this.
                return Word32Type::Set_initializer_list_u32_ref(
                    initializer_list_u32 { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            comparison_op_kind::kSignedLessThan => {
                return FloatOperationTyper_64::LessThan(Type::AsFloat64(lhs), Type::AsFloat64(rhs), zone);
            }
            comparison_op_kind::kSignedLessThanOrEqual => {
                return FloatOperationTyper_64::LessThanOrEqual(Type::AsFloat64(lhs), Type::AsFloat64(rhs), zone);
            }
            comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kUnsignedLessThanOrEqual => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ExtendWord32ToWord64(t: *const Word32Type, zone: *mut Zone) -> Word64Type {
        // We cannot infer much, but the lower bound of the word32 is also the lower
        // bound of the word64 type.
        if Word32Type::is_wrapping(t) {
            return Word64Type::Any();
        }
        Word64Type::Range(Word32Type::unsigned_min(t) as usize, usize::MAX, zone)
    }

    #[inline]
    pub unsafe fn TruncateWord32Input(
        input: *const Type,
        implicit_word64_narrowing: bool,
        zone: *mut Zone,
    ) -> Word32Type {
        if Type::IsAny(input) {
            if Self::allow_invalid_inputs() {
                return Word32Type::Any();
            }
        } else if Type::IsWord32(input) {
            return *Type::AsWord32(input);
        } else if Type::IsWord64(input) && implicit_word64_narrowing {
            // The input is implicitly converted to word32.
            let w64: *const Word64Type = Type::AsWord64(input);
            if Word64Type::is_set(w64) {
                rt::large!(elements, SmallVector_u32_16);
                SmallVector_u32_16::ctor(elements);
                let _elements = rt::guard(elements);
                let range_1 = Word64Type::set_elements(w64);
                for e in rt::values(range_1.begin(), range_1.end()) {
                    SmallVector_u32_16::push_back(elements, e as u32);
                }
                return {
                    rt::large_temp!(t_1, SmallVector_u32_16);
                    SmallVector_u32_16::ctor_SmallVector_u32_16_ref(t_1.p(), elements);
                    WordOperationTyper_32::FromElements(t_1.live(), zone)
                };
            }
            if Word64Type::is_any(w64) || Word64Type::is_wrapping(w64) {
                return Word32Type::Any();
            }
            if Word64Type::range_to(w64) <= u32::MAX as usize {
                return Word32Type::Range(Word64Type::range_from(w64) as u32, Word64Type::range_to(w64) as u32, zone);
            }
            // TODO(nicohartmann@): Might compute a more precise range here.
            return Word32Type::Any();
        }
        {
            rt::temp!(t_2, string);
            V8_Fatal(
                c"Missing proper type for TruncateWord32Input. Type is: %s".as_ptr(),
                rt::va!(string::c_str({
                    Type::ToString(t_2.p(), input);
                    t_2.live()
                })),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Typer_BranchRefinements {
    pub type_getter_: __Cr_function_fn_ab5d5,
    pub type_refiner_: __Cr_function_fn_99a6c,
}

impl rt::Destroy for Typer_BranchRefinements {
    #[inline(always)]
    unsafe fn destroy(this: *mut Typer_BranchRefinements) { Typer_BranchRefinements::dtor(this) }
}

impl Typer_BranchRefinements {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_99a6c::dtor(&raw mut (*this).type_refiner_);
        __Cr_function_fn_ab5d5::dtor(&raw mut (*this).type_getter_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        type_getter: *mut __Cr_function_fn_ab5d5,
        type_refiner: *mut __Cr_function_fn_99a6c,
    ) {
        (*this).type_getter_ = __Cr_function_fn_ab5d5::new(type_getter);
        (*this).type_refiner_ = __Cr_function_fn_99a6c::new(type_refiner);
    }

    #[inline]
    pub unsafe fn RefineWord32Type_1(
        this: *mut Self,
        type_: *const Type,
        refinement: *const Type,
        zone: *mut Zone,
    ) -> Type {
        // If refinement is Type::None(), the operation/branch is unreachable.
        if Type::IsNone(refinement) {
            return Type::None_();
        }
        // Turboshaft allows implicit trunction of Word64 values to Word32. When
        // an operation on Word32 representation computes a refinement type,
        // this is going to be a Type::Word32() even if the actual {type} was
        // Word64 before truncation. To correctly refine this type, we need to
        // extend the {refinement} to Word64 such that it reflects the
        // corresponding values in the original type (before truncation) before
        // we intersect.
        if Type::IsWord64(type_) {
            return Word64Type::Intersect(
                Type::AsWord64(type_),
                &Typer::ExtendWord32ToWord64(Type::AsWord32(refinement), zone),
                type_resolution_mode::kOverApproximate,
                zone,
            );
        }
        // We limit the values of {type} to those in {refinement}.
        Word32Type::Intersect(
            Type::AsWord32(type_),
            Type::AsWord32(refinement),
            type_resolution_mode::kOverApproximate,
            zone,
        )
    }
}

impl Typer {
    #[inline]
    pub unsafe fn InputIs(input: *const Type, expected: Type_Kind) -> bool {
        if Type::IsInvalid(input) {
            if Self::allow_invalid_inputs() {
                return false;
            }
        } else if Type::kind(input) == expected {
            return true;
        } else if Type::IsAny(input) {
            if Self::allow_invalid_inputs() {
                return false;
            }
        }
        rt::large!(s, stringstream);
        stringstream::ctor(s);
        let _s = rt::guard(s);
        op_shl((s as *mut u8).add(16) as *mut ostream, expected);
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            V8_Fatal(
                c"Missing proper type (%s). Type is: %s".as_ptr(),
                rt::va!(
                    string::c_str({
                        stringstream::str__const(t_1.p(), s);
                        t_1.live()
                    }),
                    string::c_str({
                        Type::ToString(t_2.p(), input);
                        t_2.live()
                    })
                ),
            )
        }
    }

    // For now we allow invalid inputs (which will then just lead to very generic
    // typing). Once all operations are implemented, we are going to disable this.
    #[inline]
    pub unsafe fn allow_invalid_inputs() -> bool { true }
}
