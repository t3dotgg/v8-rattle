// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.cc, src/compiler/turboshaft/typer.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__algorithm::unique::{
    unique___wrap_iter_f32_ptr, unique___wrap_iter_f64_ptr, unique_u32_ptr, unique_usize_ptr,
};
use crate::lib::__functional::function::{
    __Cr_function_3d7ed, __Cr_function_8eaa9, __Cr_function_fn_1fac5, __Cr_function_fn_8287d, __Cr_function_fn_99a6c,
};
use crate::lib::__iterator::distance::{__Cr_distance_T_T_73_d2a2d, __Cr_distance_T_T_73_f178b};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__math::abs::abs_f64;
use crate::lib::__math::modulo::modf;
use crate::lib::__math::traits::{isfinite, isfinite_f64, isnan, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_f32, vector_f64};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple_Type_ref_Type_ref;
use crate::src::base::container_utils::{
    base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_3358a,
    base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_53534,
    base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_548c6,
    base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_c96d0,
    base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_0dd8c,
    base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_67a30,
    base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_734f0,
    base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_bfc19, base_sort_T_128_7d6e7, base_sort_T_128_7dbc3,
    sort_vector_f32, sort_vector_f64,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{
    SmallVector_Type_4, SmallVector_u32_16, SmallVector_usize_16, base_kInlineSize_b0ac7, base_kInlineSize_d7631,
};
use crate::src::base::vector::{base_VectorOf_T_256_5c07f, base_Vector_d161b};
use crate::src::compiler::turboshaft::index::{Any, OpIndex};
use crate::src::compiler::turboshaft::operations::{
    ComparisonOp, ComparisonOp_Kind, ConstantOp_Kind, ConstantOp_Storage, FloatBinopOp_Kind, Operation, OperationT,
    OverflowCheckedBinopOp_Kind, WordBinopOp_Kind, comparison_op_kind, constant_op_kind, float_binop_op_kind,
    overflow_checked_binop_op_kind, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::types::{
    FloatType, TupleType, Type, Type_Kind, WordType, is_minus_zero_f32, is_minus_zero_f64, kMinusZero, kNaN,
    kNoSpecialValues, nan_v_32, nan_v_64, next_larger_f64, next_larger_u32, next_smaller_f32, next_smaller_f64,
    next_smaller_u32, op_shl, turboshaft_kMaxSetSize_a5b73, turboshaft_kMaxSetSize_e2510, type_kind,
    type_resolution_mode,
};
use crate::src::copies::lib::tuple::tie_Type_Type;
use crate::src::numbers::conversions::IsMinusZero;
use crate::src::numbers::ieee754::pow;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::zone::zone::Zone;

impl Typer_BranchRefinements {
    pub unsafe fn RefineTypes(this: *mut Self, condition: *const Operation, then_branch: bool, zone: *mut Zone) {
        let comparison = Operation::turboshaft_TryCast_const_1024_c504d::<
            ComparisonOp,
            { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f },
        >(condition);
        if !comparison.is_null() {
            let lhs = __Cr_function_8eaa9::<*mut OpIndex, Type>::__Cr_call_T_const_bc355(
                &raw const (*this).type_getter_,
                ComparisonOp::left::<Any>(comparison).base,
            );
            let rhs = __Cr_function_8eaa9::<*mut OpIndex, Type>::__Cr_call_T_const_bc355(
                &raw const (*this).type_getter_,
                ComparisonOp::right::<Any>(comparison).base,
            );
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
            rt::local!(l_refined, Type);
            Type::ctor(l_refined);
            rt::local!(r_refined, Type);
            Type::ctor(r_refined);
            if Type::IsNone(&raw const lhs) || Type::IsNone(&raw const rhs) {
                __Cr_function_fn_99a6c::__Cr_call_T_T_const_383b1(
                    &raw const (*this).type_refiner_,
                    ComparisonOp::left::<Any>(comparison).base,
                    &Type::None_(),
                );
                __Cr_function_fn_99a6c::__Cr_call_T_T_const_383b1(
                    &raw const (*this).type_refiner_,
                    ComparisonOp::right::<Any>(comparison).base,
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
                    rt::local!(l_restrict, Type);
                    Type::ctor(l_restrict);
                    rt::local!(r_restrict, Type);
                    Type::ctor(r_restrict);
                    if is_less_than {
                        let mut t_2: pair<Type, Type> = if then_branch {
                            WordOperationTyper::<32>::RestrictionForUnsignedLessThan_True(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            WordOperationTyper::<32>::RestrictionForUnsignedLessThan_False(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                        tuple_Type_ref_Type_ref::op_assign_Type_Type_0(
                            &mut tie_Type_Type(l_restrict, r_restrict),
                            &raw mut t_2,
                        );
                    } else {
                        let mut t_4: pair<Type, Type> = if then_branch {
                            WordOperationTyper::<32>::RestrictionForUnsignedLessThanOrEqual_True(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            WordOperationTyper::<32>::RestrictionForUnsignedLessThanOrEqual_False(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                        tuple_Type_ref_Type_ref::op_assign_Type_Type_0(
                            &mut tie_Type_Type(l_restrict, r_restrict),
                            &raw mut t_4,
                        );
                    }
                    // Special handling for word32 restriction, because the inputs might
                    // have been truncated from word64 implicitly.
                    *l_refined = Self::RefineWord32Type_1(this, &raw const lhs, l_restrict, zone);
                    *r_refined = Self::RefineWord32Type_1(this, &raw const rhs, r_restrict, zone);
                }
                3 => {
                    let l = *Type::AsFloat64(&raw const lhs);
                    let r = *Type::AsFloat64(&raw const rhs);
                    rt::local!(l_restrict, Type);
                    Type::ctor(l_restrict);
                    rt::local!(r_restrict, Type);
                    Type::ctor(r_restrict);
                    if is_less_than {
                        let mut t_6: pair<Type, Type> = if then_branch {
                            FloatOperationTyper::<64>::RestrictionForLessThan_True(&raw const l, &raw const r, zone)
                        } else {
                            FloatOperationTyper::<64>::RestrictionForLessThan_False(&raw const l, &raw const r, zone)
                        };
                        tuple_Type_ref_Type_ref::op_assign_Type_Type_0(
                            &mut tie_Type_Type(l_restrict, r_restrict),
                            &raw mut t_6,
                        );
                    } else {
                        let mut t_8: pair<Type, Type> = if then_branch {
                            FloatOperationTyper::<64>::RestrictionForLessThanOrEqual_True(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        } else {
                            FloatOperationTyper::<64>::RestrictionForLessThanOrEqual_False(
                                &raw const l,
                                &raw const r,
                                zone,
                            )
                        };
                        tuple_Type_ref_Type_ref::op_assign_Type_Type_0(
                            &mut tie_Type_Type(l_restrict, r_restrict),
                            &raw mut t_8,
                        );
                    }
                    *l_refined = if Type::IsNone(l_restrict) {
                        Type::None_()
                    } else {
                        FloatType::<64>::Intersect_Float64Type_ref(&raw const l, Type::AsFloat64(l_restrict), zone)
                    };
                    *r_refined = if Type::IsNone(r_restrict) {
                        Type::None_()
                    } else {
                        FloatType::<64>::Intersect_Float64Type_ref(&raw const r, Type::AsFloat64(r_restrict), zone)
                    };
                }
                _ => return,
            }
            // In some cases, the refined type is not a subtype of the old type,
            // because it cannot be represented precisely. In this case we keep the
            // old type to be stable.
            if Type::IsSubtypeOf(l_refined, &raw const lhs) {
                __Cr_function_fn_99a6c::__Cr_call_T_T_const_383b1(
                    &raw const (*this).type_refiner_,
                    ComparisonOp::left::<Any>(comparison).base,
                    l_refined,
                );
            }
            if Type::IsSubtypeOf(r_refined, &raw const rhs) {
                __Cr_function_fn_99a6c::__Cr_call_T_T_const_383b1(
                    &raw const (*this).type_refiner_,
                    ComparisonOp::right::<Any>(comparison).base,
                    r_refined,
                );
            }
        }
    }
}

/// Returns the array's least element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_min_f64_4(a: *const __Cr_array_b7f31<f64, 4>) -> f64 {
    let mut x: f64 = f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*__Cr_array_b7f31::<f64, 4>::op_index_const(a, i)) {
            x = rt::min(*__Cr_array_b7f31::<f64, 4>::op_index_const(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_min_f32_4(a: *const __Cr_array_b7f31<f32, 4>) -> f32 {
    let mut x: f32 = f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*__Cr_array_b7f31::<f32, 4>::op_index_const(a, i)) {
            x = rt::min(*__Cr_array_b7f31::<f32, 4>::op_index_const(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

/// Returns the array's greatest element, ignoring NaN.
/// There must be at least one non-NaN element.
/// Any -0 is converted to 0.
pub unsafe fn array_max_f64_4(a: *const __Cr_array_b7f31<f64, 4>) -> f64 {
    let mut x: f64 = -f64::INFINITY;
    for i in 0..4usize {
        if !isnan_f64(*__Cr_array_b7f31::<f64, 4>::op_index_const(a, i)) {
            x = rt::max(*__Cr_array_b7f31::<f64, 4>::op_index_const(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

pub unsafe fn array_max_f32_4(a: *const __Cr_array_b7f31<f32, 4>) -> f32 {
    let mut x: f32 = -f32::INFINITY;
    for i in 0..4usize {
        if !isnan(*__Cr_array_b7f31::<f32, 4>::op_index_const(a, i)) {
            x = rt::max(*__Cr_array_b7f31::<f32, 4>::op_index_const(a, i), x);
        }
    }
    // -0 -> 0
    if x == 0.0 { 0.0 } else { x }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordOperationTyper<const Bits: usize> {
    pub _empty: u8,
}

impl WordOperationTyper<32> {
    pub const turboshaft_max_695d0: u32 = u32::MAX;

    #[inline]
    pub unsafe fn FromElements(elements: *mut SmallVector_u32_16, zone: *mut Zone) -> WordType<32> {
        base_sort_T_128_7d6e7::<16, 64>(elements);
        let it = unique_u32_ptr(SmallVector_u32_16::begin(elements), SmallVector_u32_16::end(elements));
        SmallVector_u32_16::base_pop_back_usize_7af63(
            elements,
            __Cr_distance_T_T_73_f178b::<u32>(it, SmallVector_u32_16::end(elements)) as usize,
        );
        if SmallVector_u32_16::size(elements) <= turboshaft_kMaxSetSize_e2510 as usize {
            return WordType::<32>::turboshaft_Set_T_Zone_ptr_375_bf3e7::<16, 64>(elements, zone);
        }
        let range = Self::MakeRange_Vector_const_u32(
            base_VectorOf_T_256_5c07f::<u32, 16, 64>(elements).to_Vector_const_u32_u32(),
        );
        let result = WordType::<32>::Range(range.first, range.second, zone);
        result
    }

    #[inline]
    pub unsafe fn MakeRange(t: *const WordType<32>) -> pair<u32, u32> {
        if WordType::<32>::is_range(t) {
            return WordType::<32>::range::<u32>(t);
        }
        Self::MakeRange_Vector_const_u32(WordType::<32>::set_elements::<u32>(t))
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
    pub unsafe fn MakeRange_Vector_const_u32(elements: base_Vector_d161b<u32>) -> pair<u32, u32> {
        if (*elements.op_index(elements.size().wrapping_sub(1))).wrapping_sub(*elements.op_index(0))
            <= Self::turboshaft_max_695d0 / 2
        {
            // Construct a non-wrapping range.
            return pair::<u32, u32>::__Cr_new_T_T_141_d5787(
                *elements.op_index(0),
                *elements.op_index(elements.size().wrapping_sub(1)),
            );
        }
        // Construct a wrapping range.
        let mut from_index = elements.size().wrapping_sub(1);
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
        pair::<u32, u32>::__Cr_new_T_T_141_d5787(*elements.op_index(from_index), *elements.op_index(to_index))
    }

    #[inline]
    pub unsafe fn distance(range: pair<u32, u32>) -> u32 { Self::distance_u32(range.first, range.second) }

    #[inline]
    pub unsafe fn distance_u32(from: u32, to: u32) -> u32 {
        if Self::is_wrapping_u32(from, to) {
            Self::turboshaft_max_695d0.wrapping_sub(from).wrapping_add(to)
        } else {
            to.wrapping_sub(from)
        }
    }

    #[inline]
    pub unsafe fn is_wrapping(range: pair<u32, u32>) -> bool { Self::is_wrapping_u32(range.first, range.second) }

    #[inline]
    pub unsafe fn is_wrapping_u32(from: u32, to: u32) -> bool { from > to }

    #[inline]
    pub unsafe fn Add(lhs: *const WordType<32>, rhs: *const WordType<32>, zone: *mut Zone) -> WordType<32> {
        if WordType::<32>::turboshaft_is_any_const_cd05c(lhs) || WordType::<32>::turboshaft_is_any_const_cd05c(rhs) {
            return WordType::<32>::turboshaft_Any_a89b2();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if WordType::<32>::is_set(lhs) && WordType::<32>::is_set(rhs) {
            rt::local!(result_elements, SmallVector_u32_16);
            SmallVector_u32_16::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < WordType::<32>::set_size(lhs) {
                let mut j: i32 = 0;
                while j < WordType::<32>::set_size(rhs) {
                    SmallVector_u32_16::push_back(
                        result_elements,
                        WordType::<32>::set_element::<u32>(lhs, i)
                            .wrapping_add(WordType::<32>::set_element::<u32>(rhs, j)),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            return {
                rt::temp!(t_1, SmallVector_u32_16);
                SmallVector_u32_16::base_ctor_T_7725f::<{ base_kInlineSize_d7631 }>(t_1.p(), result_elements);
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
        if Self::distance(x).wrapping_add(1) < Self::turboshaft_max_695d0.wrapping_sub(Self::distance(y)) {
            return WordType::<32>::Range(x.first.wrapping_add(y.first), x.second.wrapping_add(y.second), zone);
        }
        WordType::<32>::turboshaft_Any_a89b2()
    }

    #[inline]
    pub unsafe fn Subtract(lhs: *const WordType<32>, rhs: *const WordType<32>, zone: *mut Zone) -> WordType<32> {
        if WordType::<32>::turboshaft_is_any_const_cd05c(lhs) || WordType::<32>::turboshaft_is_any_const_cd05c(rhs) {
            return WordType::<32>::turboshaft_Any_a89b2();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if WordType::<32>::is_set(lhs) && WordType::<32>::is_set(rhs) {
            rt::local!(result_elements, SmallVector_u32_16);
            SmallVector_u32_16::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < WordType::<32>::set_size(lhs) {
                let mut j: i32 = 0;
                while j < WordType::<32>::set_size(rhs) {
                    SmallVector_u32_16::push_back(
                        result_elements,
                        WordType::<32>::set_element::<u32>(lhs, i)
                            .wrapping_sub(WordType::<32>::set_element::<u32>(rhs, j)),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            return {
                rt::temp!(t_1, SmallVector_u32_16);
                SmallVector_u32_16::base_ctor_T_7725f::<{ base_kInlineSize_d7631 }>(t_1.p(), result_elements);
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
            if Self::distance(x).wrapping_add(1) < Self::turboshaft_max_695d0.wrapping_sub(Self::distance(y)) {
                return WordType::<32>::Range(x.first.wrapping_sub(y.second), x.second.wrapping_sub(y.first), zone);
            }
        }
        // TODO(nicohartmann@): Improve the wrapping cases.
        WordType::<32>::turboshaft_Any_a89b2()
    }

    #[inline]
    pub unsafe fn UnsignedLessThan(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> WordType<32> {
        let can_be_true = WordType::<32>::turboshaft_unsigned_min_const_90cd1(lhs)
            < WordType::<32>::turboshaft_unsigned_max_const_65ada(rhs);
        let can_be_false = WordType::<32>::turboshaft_unsigned_max_const_65ada(lhs)
            >= WordType::<32>::turboshaft_unsigned_min_const_90cd1(rhs);
        if !can_be_true {
            return WordType::<32>::Constant(0);
        }
        if !can_be_false {
            return WordType::<32>::Constant(1);
        }
        WordType::<32>::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
    }

    #[inline]
    pub unsafe fn UnsignedLessThanOrEqual(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> WordType<32> {
        let can_be_true = WordType::<32>::turboshaft_unsigned_min_const_90cd1(lhs)
            <= WordType::<32>::turboshaft_unsigned_max_const_65ada(rhs);
        let can_be_false = WordType::<32>::turboshaft_unsigned_max_const_65ada(lhs)
            > WordType::<32>::turboshaft_unsigned_min_const_90cd1(rhs);
        if !can_be_true {
            return WordType::<32>::Constant(0);
        }
        if !can_be_false {
            return WordType::<32>::Constant(1);
        }
        WordType::<32>::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <
    /// rhs) can be restricted when the comparison is true. When the comparison is
    /// true, we learn: lhs cannot be >= rhs.max and rhs cannot be <= lhs.min.
    #[inline]
    pub unsafe fn RestrictionForUnsignedLessThan_True(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs, Type);
        Type::ctor(restrict_lhs);
        if WordType::<32>::turboshaft_unsigned_max_const_65ada(rhs) == 0 {
            // There is no value for lhs that could make (lhs < 0) true.
            *restrict_lhs = Type::None_();
        } else {
            *restrict_lhs = WordType::<32>::Range(
                0,
                next_smaller_u32(WordType::<32>::turboshaft_unsigned_max_const_65ada(rhs)),
                zone,
            )
            .base;
        }
        rt::local!(restrict_rhs, Type);
        Type::ctor(restrict_rhs);
        if WordType::<32>::turboshaft_unsigned_min_const_90cd1(lhs) == Self::turboshaft_max_695d0 {
            // There is no value for rhs that could make (max < rhs) true.
            *restrict_rhs = Type::None_();
        } else {
            *restrict_rhs = WordType::<32>::Range(
                next_larger_u32(WordType::<32>::turboshaft_unsigned_min_const_90cd1(lhs)),
                Self::turboshaft_max_695d0,
                zone,
            )
            .base;
        }
        pair::<Type, Type>::__Cr_new_T_T_155_70917(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <
    /// rhs) can be restricted when the comparison is false. When the comparison is
    /// false, we learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn RestrictionForUnsignedLessThan_False(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        pair::<Type, Type>::new_Word32Type_Word32Type_0(
            &mut WordType::<32>::Range(
                WordType::<32>::turboshaft_unsigned_min_const_90cd1(rhs),
                Self::turboshaft_max_695d0,
                zone,
            ),
            &mut WordType::<32>::Range(0, WordType::<32>::turboshaft_unsigned_max_const_65ada(lhs), zone),
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <=
    /// rhs) can be restricted when the comparison is true. When the comparison is
    /// true, we learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min.
    #[inline]
    pub unsafe fn RestrictionForUnsignedLessThanOrEqual_True(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        pair::<Type, Type>::new_Word32Type_Word32Type_0(
            &mut WordType::<32>::Range(0, WordType::<32>::turboshaft_unsigned_max_const_65ada(rhs), zone),
            &mut WordType::<32>::Range(
                WordType::<32>::turboshaft_unsigned_min_const_90cd1(lhs),
                Self::turboshaft_max_695d0,
                zone,
            ),
        )
    }

    /// Computes the ranges to which the sides of the unsigned comparison (lhs <=
    /// rhs) can be restricted when the comparison is false. When the comparison is
    /// false, we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn RestrictionForUnsignedLessThanOrEqual_False(
        lhs: *const WordType<32>,
        rhs: *const WordType<32>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs, Type);
        Type::ctor(restrict_lhs);
        if WordType::<32>::turboshaft_unsigned_min_const_90cd1(rhs) == Self::turboshaft_max_695d0 {
            // There is no value for lhs that could make (lhs <= max) false.
            *restrict_lhs = Type::None_();
        } else {
            *restrict_lhs = WordType::<32>::Range(
                next_larger_u32(WordType::<32>::turboshaft_unsigned_min_const_90cd1(rhs)),
                Self::turboshaft_max_695d0,
                zone,
            )
            .base;
        }
        rt::local!(restrict_rhs, Type);
        Type::ctor(restrict_rhs);
        if WordType::<32>::turboshaft_unsigned_max_const_65ada(lhs) == 0 {
            // There is no value for rhs that could make (0 <= rhs) false.
            *restrict_rhs = Type::None_();
        } else {
            *restrict_rhs = WordType::<32>::Range(
                0,
                next_smaller_u32(WordType::<32>::turboshaft_unsigned_max_const_65ada(lhs)),
                zone,
            )
            .base;
        }
        pair::<Type, Type>::__Cr_new_T_T_155_70917(restrict_lhs, restrict_rhs)
    }

    /// WidenMaximal widens one of the boundary to the extreme immediately.
    #[inline]
    pub unsafe fn WidenMaximal(
        old_type: *const WordType<32>,
        new_type: *const WordType<32>,
        zone: *mut Zone,
    ) -> WordType<32> {
        if WordType::<32>::turboshaft_is_any_const_cd05c(new_type) {
            return *new_type;
        }
        if WordType::<32>::turboshaft_is_wrapping_const_0242d(old_type)
            || WordType::<32>::turboshaft_is_wrapping_const_0242d(new_type)
        {
            return WordType::<32>::turboshaft_Any_a89b2();
        }
        let mut result_from = WordType::<32>::turboshaft_unsigned_min_const_90cd1(new_type);
        if result_from < WordType::<32>::turboshaft_unsigned_min_const_90cd1(old_type) {
            result_from = 0;
        }
        let mut result_to = WordType::<32>::turboshaft_unsigned_max_const_65ada(new_type);
        if result_to > WordType::<32>::turboshaft_unsigned_max_const_65ada(old_type) {
            result_to = u32::MAX;
        }
        WordType::<32>::Range(result_from, result_to, zone)
    }
}

impl WordOperationTyper<64> {
    pub const turboshaft_max_7c439: usize = usize::MAX;

    #[inline]
    pub unsafe fn FromElements_SmallVector_usize_16(
        elements: *mut SmallVector_usize_16,
        zone: *mut Zone,
    ) -> WordType<64> {
        base_sort_T_128_7dbc3::<16, 128>(elements);
        let it = unique_usize_ptr(SmallVector_usize_16::begin(elements), SmallVector_usize_16::end(elements));
        SmallVector_usize_16::base_pop_back_usize_7af63(
            elements,
            __Cr_distance_T_T_73_f178b::<usize>(it, SmallVector_usize_16::end(elements)) as usize,
        );
        if SmallVector_usize_16::size(elements) <= turboshaft_kMaxSetSize_e2510 as usize {
            return WordType::<64>::turboshaft_Set_T_Zone_ptr_375_f9aa7::<16, 128>(elements, zone);
        }
        let range = Self::MakeRange_Vector_const_usize(
            base_VectorOf_T_256_5c07f::<usize, 16, 128>(elements).to_Vector_const_usize_usize(),
        );
        let result = WordType::<64>::Range_usize(range.first, range.second, zone);
        result
    }

    #[inline]
    pub unsafe fn MakeRange_Word64Type_ref(t: *const WordType<64>) -> pair<usize, usize> {
        if WordType::<64>::is_range(t) {
            return WordType::<64>::range::<usize>(t);
        }
        Self::MakeRange_Vector_const_usize(WordType::<64>::set_elements::<usize>(t))
    }

    #[inline]
    pub unsafe fn MakeRange_Vector_const_usize(elements: base_Vector_d161b<usize>) -> pair<usize, usize> {
        if (*elements.op_index(elements.size().wrapping_sub(1))).wrapping_sub(*elements.op_index(0))
            <= Self::turboshaft_max_7c439 / 2
        {
            // Construct a non-wrapping range.
            return pair::<usize, usize>::__Cr_new_T_T_141_d5787(
                *elements.op_index(0),
                *elements.op_index(elements.size().wrapping_sub(1)),
            );
        }
        // Construct a wrapping range.
        let mut from_index = elements.size().wrapping_sub(1);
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
        pair::<usize, usize>::__Cr_new_T_T_141_d5787(*elements.op_index(from_index), *elements.op_index(to_index))
    }

    #[inline]
    pub unsafe fn distance_pair_usize_usize_ref(range: pair<usize, usize>) -> usize {
        Self::distance_usize(range.first, range.second)
    }

    #[inline]
    pub unsafe fn distance_usize(from: usize, to: usize) -> usize {
        if Self::is_wrapping_usize(from, to) {
            Self::turboshaft_max_7c439.wrapping_sub(from).wrapping_add(to)
        } else {
            to.wrapping_sub(from)
        }
    }

    #[inline]
    pub unsafe fn is_wrapping_pair_usize_usize_ref(range: pair<usize, usize>) -> bool {
        Self::is_wrapping_usize(range.first, range.second)
    }

    #[inline]
    pub unsafe fn is_wrapping_usize(from: usize, to: usize) -> bool { from > to }

    #[inline]
    pub unsafe fn Add_Word64Type_ref(
        lhs: *const WordType<64>,
        rhs: *const WordType<64>,
        zone: *mut Zone,
    ) -> WordType<64> {
        if WordType::<64>::turboshaft_is_any_const_28c95(lhs) || WordType::<64>::turboshaft_is_any_const_28c95(rhs) {
            return WordType::<64>::turboshaft_Any_2fdb6();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if WordType::<64>::is_set(lhs) && WordType::<64>::is_set(rhs) {
            rt::local!(result_elements, SmallVector_usize_16);
            SmallVector_usize_16::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < WordType::<64>::set_size(lhs) {
                let mut j: i32 = 0;
                while j < WordType::<64>::set_size(rhs) {
                    SmallVector_usize_16::push_back(
                        result_elements,
                        WordType::<64>::set_element::<usize>(lhs, i)
                            .wrapping_add(WordType::<64>::set_element::<usize>(rhs, j)),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            return {
                rt::temp!(t_1, SmallVector_usize_16);
                SmallVector_usize_16::base_ctor_T_7725f::<{ base_kInlineSize_d7631 }>(t_1.p(), result_elements);
                Self::FromElements_SmallVector_usize_16(t_1.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::MakeRange_Word64Type_ref(lhs);
        let y = Self::MakeRange_Word64Type_ref(rhs);
        // If the result would not be a complete range, we compute it.
        // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
        // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
        // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
        if Self::distance_pair_usize_usize_ref(x).wrapping_add(1)
            < Self::turboshaft_max_7c439.wrapping_sub(Self::distance_pair_usize_usize_ref(y))
        {
            return WordType::<64>::Range_usize(x.first.wrapping_add(y.first), x.second.wrapping_add(y.second), zone);
        }
        WordType::<64>::turboshaft_Any_2fdb6()
    }

    #[inline]
    pub unsafe fn Subtract_Word64Type_ref(
        lhs: *const WordType<64>,
        rhs: *const WordType<64>,
        zone: *mut Zone,
    ) -> WordType<64> {
        if WordType::<64>::turboshaft_is_any_const_28c95(lhs) || WordType::<64>::turboshaft_is_any_const_28c95(rhs) {
            return WordType::<64>::turboshaft_Any_2fdb6();
        }
        // If both sides are decently small sets, we produce the product set (which
        // we convert to a range if it exceeds the set limit).
        if WordType::<64>::is_set(lhs) && WordType::<64>::is_set(rhs) {
            rt::local!(result_elements, SmallVector_usize_16);
            SmallVector_usize_16::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < WordType::<64>::set_size(lhs) {
                let mut j: i32 = 0;
                while j < WordType::<64>::set_size(rhs) {
                    SmallVector_usize_16::push_back(
                        result_elements,
                        WordType::<64>::set_element::<usize>(lhs, i)
                            .wrapping_sub(WordType::<64>::set_element::<usize>(rhs, j)),
                    );
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            return {
                rt::temp!(t_1, SmallVector_usize_16);
                SmallVector_usize_16::base_ctor_T_7725f::<{ base_kInlineSize_d7631 }>(t_1.p(), result_elements);
                Self::FromElements_SmallVector_usize_16(t_1.live(), zone)
            };
        }
        // Otherwise just construct a range.
        let x = Self::MakeRange_Word64Type_ref(lhs);
        let y = Self::MakeRange_Word64Type_ref(rhs);
        if !Self::is_wrapping_pair_usize_usize_ref(x) && !Self::is_wrapping_pair_usize_usize_ref(y) {
            // If the result would not be a complete range, we compute it.
            // Check: (lhs.to - lhs.from + 1) + rhs.to - rhs.from < max
            // =====> (lhs.to - lhs.from + 1) < max - rhs.to + rhs.from
            // =====> (lhs.to - lhs.from + 1) < max - (rhs.to - rhs.from)
            if Self::distance_pair_usize_usize_ref(x).wrapping_add(1)
                < Self::turboshaft_max_7c439.wrapping_sub(Self::distance_pair_usize_usize_ref(y))
            {
                return WordType::<64>::Range_usize(
                    x.first.wrapping_sub(y.second),
                    x.second.wrapping_sub(y.first),
                    zone,
                );
            }
        }
        // TODO(nicohartmann@): Improve the wrapping cases.
        WordType::<64>::turboshaft_Any_2fdb6()
    }

    #[inline]
    pub unsafe fn UnsignedLessThan_Word64Type_ref(
        lhs: *const WordType<64>,
        rhs: *const WordType<64>,
        zone: *mut Zone,
    ) -> WordType<32> {
        let can_be_true = WordType::<64>::turboshaft_unsigned_min_const_22619(lhs)
            < WordType::<64>::turboshaft_unsigned_max_const_214a0(rhs);
        let can_be_false = WordType::<64>::turboshaft_unsigned_max_const_214a0(lhs)
            >= WordType::<64>::turboshaft_unsigned_min_const_22619(rhs);
        if !can_be_true {
            return WordType::<32>::Constant(0);
        }
        if !can_be_false {
            return WordType::<32>::Constant(1);
        }
        WordType::<32>::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
    }

    #[inline]
    pub unsafe fn UnsignedLessThanOrEqual_Word64Type_ref(
        lhs: *const WordType<64>,
        rhs: *const WordType<64>,
        zone: *mut Zone,
    ) -> WordType<32> {
        let can_be_true = WordType::<64>::turboshaft_unsigned_min_const_22619(lhs)
            <= WordType::<64>::turboshaft_unsigned_max_const_214a0(rhs);
        let can_be_false = WordType::<64>::turboshaft_unsigned_max_const_214a0(lhs)
            > WordType::<64>::turboshaft_unsigned_min_const_22619(rhs);
        if !can_be_true {
            return WordType::<32>::Constant(0);
        }
        if !can_be_false {
            return WordType::<32>::Constant(1);
        }
        WordType::<32>::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
    }

    #[inline]
    pub unsafe fn WidenMaximal_Word64Type_ref(
        old_type: *const WordType<64>,
        new_type: *const WordType<64>,
        zone: *mut Zone,
    ) -> WordType<64> {
        if WordType::<64>::turboshaft_is_any_const_28c95(new_type) {
            return *new_type;
        }
        if WordType::<64>::turboshaft_is_wrapping_const_7711f(old_type)
            || WordType::<64>::turboshaft_is_wrapping_const_7711f(new_type)
        {
            return WordType::<64>::turboshaft_Any_2fdb6();
        }
        let mut result_from = WordType::<64>::turboshaft_unsigned_min_const_22619(new_type);
        if result_from < WordType::<64>::turboshaft_unsigned_min_const_22619(old_type) {
            result_from = 0;
        }
        let mut result_to = WordType::<64>::turboshaft_unsigned_max_const_214a0(new_type);
        if result_to > WordType::<64>::turboshaft_unsigned_max_const_214a0(old_type) {
            result_to = usize::MAX;
        }
        WordType::<64>::Range_usize(result_from, result_to, zone)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper<32> {
    pub const turboshaft_inf_140f8: f32 = f32::INFINITY;

    pub const turboshaft_kSetThreshold_20ef0: i32 = turboshaft_kMaxSetSize_a5b73;

    #[inline]
    pub unsafe fn Range(min: f32, max: f32, special_values: u32, zone: *mut Zone) -> FloatType<32> {
        if min == max {
            return {
                let mut t_2 = rt::room!([f32; 1]);
                rt::temp!(t_1, vector_f32);
                vector_f32::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<f32> {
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
        FloatType::<32>::Range_u32(min, max, special_values, zone)
    }

    #[inline]
    pub unsafe fn Set(elements: *mut vector_f32, mut special_values: u32, zone: *mut Zone) -> FloatType<32> {
        if base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_c96d0(
            elements,
            &FloatOperationTyper_Set_Lambda_427::<32> { _empty: 0 },
        ) > 0
        {
            special_values |= kNaN;
        }
        if base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_548c6(
            elements,
            &FloatOperationTyper_Set_Lambda_430::<32> { _empty: 0 },
        ) > 0
        {
            special_values |= kMinusZero;
        }
        sort_vector_f32(elements);
        vector_f32::__Cr_erase_T_T_dadc1(
            elements,
            __wrap_iter::<*const f32>::new_T_56(unique___wrap_iter_f32_ptr(
                vector_f32::begin(elements),
                vector_f32::end(elements),
            )),
            __wrap_iter::<*const f32>::new_T_56(vector_f32::end(elements)),
        );
        if vector_f32::empty(elements) {
            return FloatType::<32>::OnlySpecialValues::<{ FloatType::<32>::turboshaft_KIND_e2278 }>(special_values);
        }
        if vector_f32::size(elements) > turboshaft_kMaxSetSize_a5b73 as usize {
            return Self::Range(*vector_f32::front(elements), *vector_f32::back(elements), special_values, zone);
        }
        FloatType::<32>::Set_u32(elements, special_values, zone)
    }

    /// Check if the elements in the set are all integers. This ignores special
    /// values (NaN, -0)!
    #[inline]
    pub unsafe fn IsIntegerSet(t: *const FloatType<32>) -> bool {
        if !FloatType::<32>::is_set(t) {
            return false;
        }
        let size = FloatType::<32>::set_size(t);
        let mut unused_ipart = 0.0f32;
        let min = FloatType::<32>::set_element::<f32>(t, 0);
        if modf(min, &raw mut unused_ipart) as f64 != 0.0 {
            return false;
        }
        if min == -Self::turboshaft_inf_140f8 {
            return false;
        }
        let max = FloatType::<32>::set_element::<f32>(t, size.wrapping_sub(1));
        if modf(max, &raw mut unused_ipart) as f64 != 0.0 {
            return false;
        }
        if max == Self::turboshaft_inf_140f8 {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if modf(FloatType::<32>::set_element::<f32>(t, i), &raw mut unused_ipart) as f64 != 0.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn IsZeroish(l: *const FloatType<32>) -> bool {
        FloatType::<32>::has_nan(l) || FloatType::<32>::has_minus_zero(l) || FloatType::<32>::Contains(l, 0.0)
    }

    /// Tries to construct the product of two sets where values are generated using
    /// {combine}. Returns Type::Invalid() if a set cannot be constructed (e.g.
    /// because the result exceeds the maximal number of set elements).
    #[inline]
    pub unsafe fn ProductSet(
        l: *const FloatType<32>,
        r: *const FloatType<32>,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut __Cr_function_fn_8287d,
    ) -> Type {
        let mut results = vector_f32::new();
        let _results = rt::guard(&raw mut results);
        let CombineWithLeft =
            FloatOperationTyper_ProductSet_Lambda_482::<32, f32> { r, results: &raw mut results, combine };
        let mut i: i32 = 0;
        while i < FloatType::<32>::set_size(l) {
            <FloatOperationTyper_ProductSet_Lambda_482<32>>::call(
                &raw const CombineWithLeft,
                FloatType::<32>::set_element::<f32>(l, i),
            );
            i = i.wrapping_add(1);
        }
        if FloatType::<32>::has_minus_zero(l) {
            <FloatOperationTyper_ProductSet_Lambda_482<32>>::call(&raw const CombineWithLeft, -0.0f64 as f32);
        }
        if FloatType::<32>::has_nan(l) {
            <FloatOperationTyper_ProductSet_Lambda_482<32>>::call(&raw const CombineWithLeft, nan_v_32);
        }
        if base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_3358a(
            &raw mut results,
            &FloatOperationTyper_ProductSet_Lambda_496::<32> { _empty: 0 },
        ) > 0
        {
            special_values |= kNaN;
        }
        if base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_53534(
            &raw mut results,
            &FloatOperationTyper_ProductSet_Lambda_499::<32> { _empty: 0 },
        ) > 0
        {
            special_values |= kMinusZero;
        }
        sort_vector_f32(&raw mut results);
        let it = unique___wrap_iter_f32_ptr(vector_f32::begin(&raw mut results), vector_f32::end(&raw mut results));
        if __Cr_distance_T_T_73_d2a2d::<f32>(vector_f32::begin(&raw mut results), it)
            > Self::turboshaft_kSetThreshold_20ef0 as isize
        {
            return Type::Invalid();
        }
        vector_f32::__Cr_erase_T_T_dadc1(
            &raw mut results,
            __wrap_iter::<*const f32>::new_T_56(it),
            __wrap_iter::<*const f32>::new_T_56(vector_f32::end(&raw mut results)),
        );
        if vector_f32::empty(&raw const results) {
            return FloatType::<32>::OnlySpecialValues::<{ FloatType::<32>::turboshaft_KIND_e2278 }>(special_values)
                .base;
        }
        Self::Set(&mut rt::scoped(vector_f32::__Cr_new_T_8c437(&raw mut results)).0, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Add(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l) || FloatType::<32>::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if FloatType::<32>::has_minus_zero(&raw const l) {
            l = FloatType::<32>::LeastUpperBound(&raw const l, &FloatType::<32>::Constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        if FloatType::<32>::has_minus_zero(&raw const r) {
            r = FloatType::<32>::LeastUpperBound(&raw const r, &FloatType::<32>::Constant(0.0), zone);
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Add_Lambda::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_8287d);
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
        let mut parts = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts);
        let mut parts_2 = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts_2);
        let mut results = rt::room!(__Cr_array_b7f31<f32, 4>);
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 0) = *l_min + *r_min;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 1) = *l_min + *r_max;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 2) = *l_max + *r_min;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 3) = *l_max + *r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= kNaN;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return FloatType::<32>::OnlySpecialValues::<{ FloatType::<32>::turboshaft_KIND_e2278 }>(
                    special_values,
                )
                .base;
            }
        }
        let result_min = array_min_f32_4(&raw const results);
        let result_max = array_max_f32_4(&raw const results);
        Self::Range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Subtract(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l) || FloatType::<32>::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if FloatType::<32>::has_minus_zero(&raw const l) {
            l = FloatType::<32>::LeastUpperBound(&raw const l, &FloatType::<32>::Constant(0.0), zone);
            maybe_minuszero = FloatType::<32>::Contains(&raw const r, 0.0);
        }
        if FloatType::<32>::has_minus_zero(&raw const r) {
            r = FloatType::<32>::LeastUpperBound(&raw const r, &FloatType::<32>::Constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Subtract_Lambda::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_8287d);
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
        let mut parts = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts);
        let mut parts_2 = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts_2);
        let mut results = rt::room!(__Cr_array_b7f31<f32, 4>);
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 0) = *l_min - *r_min;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 1) = *l_min - *r_max;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 2) = *l_max - *r_min;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 3) = *l_max - *r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan(*__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= kNaN;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
            }
        }
        let result_min = array_min_f32_4(&raw const results);
        let result_max = array_max_f32_4(&raw const results);
        Self::Range(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Multiply(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l)
            || FloatType::<32>::has_nan(&raw const r)
            || (Self::IsZeroish(&raw const l)
                && (FloatType::<32>::turboshaft_min_const_d994f(&raw const r) == -Self::turboshaft_inf_140f8
                    || FloatType::<32>::turboshaft_max_const_fb7b5(&raw const r) == Self::turboshaft_inf_140f8))
            || (Self::IsZeroish(&raw const r)
                && (FloatType::<32>::turboshaft_min_const_d994f(&raw const l) == -Self::turboshaft_inf_140f8
                    || FloatType::<32>::turboshaft_max_const_fb7b5(&raw const r) == Self::turboshaft_inf_140f8));
        // Try to rule out -0.
        let maybe_minuszero = FloatType::<32>::has_minus_zero(&raw const l)
            || FloatType::<32>::has_minus_zero(&raw const r)
            || (Self::IsZeroish(&raw const l)
                && (FloatType::<32>::turboshaft_min_const_d994f(&raw const r) as f64) < 0.0)
            || (Self::IsZeroish(&raw const r)
                && (FloatType::<32>::turboshaft_min_const_d994f(&raw const l) as f64) < 0.0);
        if FloatType::<32>::has_minus_zero(&raw const l) {
            l = FloatType::<32>::LeastUpperBound(&raw const l, &FloatType::<32>::Constant(0.0), zone);
        }
        if FloatType::<32>::has_minus_zero(&raw const r) {
            r = FloatType::<32>::LeastUpperBound(&raw const r, &FloatType::<32>::Constant(0.0), zone);
        }
        let mut special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Multiply_Lambda::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_8287d);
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
        let mut parts = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts);
        let mut parts_2 = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts_2);
        let mut results = rt::room!(__Cr_array_b7f31<f32, 4>);
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 0) = *l_min * *r_min;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 1) = *l_min * *r_max;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 2) = *l_max * *r_min;
        *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 3) = *l_max * *r_max;
        for i in 0..4i32 {
            if isnan(*__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, i as usize)) {
                return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
            }
        }
        let mut result_min = array_min_f32_4(&raw const results);
        let mut result_max = array_max_f32_4(&raw const results);
        if result_min as f64 <= 0.0 && 0.0 <= result_max as f64 && ((*l_min as f64) < 0.0 || (*r_min as f64) < 0.0) {
            special_values |= kMinusZero;
            // Remove -0.
            result_min = (result_min as f64 + 0.0) as f32;
            result_max = (result_max as f64 + 0.0) as f32;
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((*l_min == -Self::turboshaft_inf_140f8 || *l_max == Self::turboshaft_inf_140f8)
            && (*r_min as f64 <= 0.0 && 0.0 <= *r_max as f64))
            || ((*r_min == -Self::turboshaft_inf_140f8 || *r_max == Self::turboshaft_inf_140f8)
                && (*l_min as f64 <= 0.0 && 0.0 <= *l_max as f64))
        {
            special_values |= kNaN;
        }
        let type_ = Self::Range(result_min, result_max, special_values, zone);
        type_.base
    }

    #[inline]
    pub unsafe fn Divide(l: *const FloatType<32>, r: *const FloatType<32>, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if FloatType::<32>::is_only_nan(l) || FloatType::<32>::is_only_nan(r) {
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Divide_Lambda::<32> { _empty: 0 };
        if FloatType::<32>::is_set(l) && FloatType::<32>::is_set(r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_8287d);
                __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_146b1(t_1.p(), combine);
                Self::ProductSet(l, r, 0, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        let mut parts = FloatType::<32>::turboshaft_minmax_const_fac19(l);
        let l_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts);
        let mut parts_2 = FloatType::<32>::turboshaft_minmax_const_fac19(r);
        let r_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts_2);
        let maybe_nan = FloatType::<32>::has_nan(l)
            || Self::IsZeroish(r)
            || ((*l_min == -Self::turboshaft_inf_140f8 || *l_max == Self::turboshaft_inf_140f8)
                && (*r_min == -Self::turboshaft_inf_140f8 || *r_max == Self::turboshaft_inf_140f8));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero =
            (FloatType::<32>::has_minus_zero(l) && *r_max > 0.0) || (FloatType::<32>::Contains(l, 0.0) && *r_min < 0.0);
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
        let special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        let r_all_positive = *r_min >= 0.0 && !FloatType::<32>::has_minus_zero(r);
        let r_all_negative = *r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if *r_min > 0.0 && !FloatType::<32>::has_minus_zero(r) {
                let mut results = rt::room!(__Cr_array_b7f31<f32, 4>);
                *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 0) = *l_min / *r_min;
                *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 1) = *l_min / *r_max;
                *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 2) = *l_max / *r_min;
                *__Cr_array_b7f31::<f32, 4>::op_index(&raw mut results, 3) = *l_max / *r_max;
                for res in rt::values(
                    __Cr_array_b7f31::<f32, 4>::begin(&raw mut results).__i_,
                    __Cr_array_b7f31::<f32, 4>::end(&raw mut results).__i_,
                ) {
                    if isnan(res) {
                        return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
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
                    return Self::Range(-Self::turboshaft_inf_140f8, next_smaller_f32(0.0), special_values, zone).base;
                } else {
                    // All values are positive.
                    return Self::Range(0.0, Self::turboshaft_inf_140f8, special_values, zone).base;
                }
            } else if *l_min >= 0.0 && !FloatType::<32>::has_minus_zero(l) {
                if r_all_positive {
                    // All values are positive.
                    return Self::Range(0.0, Self::turboshaft_inf_140f8, special_values, zone).base;
                } else {
                    // All values are negative.
                    return Self::Range(-Self::turboshaft_inf_140f8, next_smaller_f32(0.0), special_values, zone).base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        FloatType::<32>::turboshaft_Any_u32_8dcbf(special_values).base
    }

    #[inline]
    pub unsafe fn Modulus(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l)
            || Self::IsZeroish(&raw const r)
            || FloatType::<32>::turboshaft_min_const_d994f(&raw const l) == -Self::turboshaft_inf_140f8
            || FloatType::<32>::turboshaft_max_const_fb7b5(&raw const l) == Self::turboshaft_inf_140f8;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = FloatType::<32>::turboshaft_min_const_d994f(&raw const l) < 0.0;
        if FloatType::<32>::has_minus_zero(&raw const l) {
            maybe_minuszero = true;
            l = FloatType::<32>::LeastUpperBound(&raw const l, &FloatType::<32>::Constant(0.0), zone);
        }
        if FloatType::<32>::has_minus_zero(&raw const r) {
            r = FloatType::<32>::LeastUpperBound(&raw const r, &FloatType::<32>::Constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::IsIntegerSet(&raw const l) && Self::IsIntegerSet(&raw const r) {
            let mut parts = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const l);
            let l_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts);
            let l_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts);
            let mut parts_2 = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const r);
            let r_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts_2);
            let r_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts_2);
            // l % r is:
            // - never greater than abs(l)
            // - never greater than abs(r) - 1
            let l_abs: f32 = rt::max(crate::lib::__math::abs::abs(*l_min), crate::lib::__math::abs::abs(*l_max));
            let mut r_abs: f32 = rt::max(crate::lib::__math::abs::abs(*r_min), crate::lib::__math::abs::abs(*r_max));
            // If rhs is 0, we can only produce NaN.
            if r_abs == 0.0 {
                return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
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
                    vector_f32::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<f32> {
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
        FloatType::<32>::turboshaft_Any_u32_8dcbf(special_values).base
    }

    #[inline]
    pub unsafe fn Min(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l) || FloatType::<32>::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if FloatType::<32>::has_minus_zero(&raw const l)
            && !((FloatType::<32>::turboshaft_max_const_fb7b5(&raw const r) as f64) < 0.0)
        {
            maybe_minuszero = true;
            l = FloatType::<32>::LeastUpperBound(&raw const l, &FloatType::<32>::Constant(0.0), zone);
        }
        if FloatType::<32>::has_minus_zero(&raw const r)
            && !((FloatType::<32>::turboshaft_max_const_fb7b5(&raw const l) as f64) < 0.0)
        {
            maybe_minuszero = true;
            r = FloatType::<32>::LeastUpperBound(&raw const r, &FloatType::<32>::Constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Min_Lambda::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_8287d);
                __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_1545c(t_1.p(), combine);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts);
        let mut parts_2 = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts_2);
        let min: f32 = rt::min(*l_min, *r_min);
        let max: f32 = rt::min(*l_max, *r_max);
        Self::Range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Max(mut l: FloatType<32>, mut r: FloatType<32>, zone: *mut Zone) -> Type {
        if FloatType::<32>::is_only_nan(&raw const l) || FloatType::<32>::is_only_nan(&raw const r) {
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        let maybe_nan = FloatType::<32>::has_nan(&raw const l) || FloatType::<32>::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if FloatType::<32>::has_minus_zero(&raw const l)
            && !(FloatType::<32>::turboshaft_min_const_d994f(&raw const r) as f64 > 0.0)
        {
            maybe_minuszero = true;
            l = FloatType::<32>::LeastUpperBound(&raw const l, &FloatType::<32>::Constant(0.0), zone);
        }
        if FloatType::<32>::has_minus_zero(&raw const r)
            && !(FloatType::<32>::turboshaft_min_const_d994f(&raw const l) as f64 > 0.0)
        {
            maybe_minuszero = true;
            r = FloatType::<32>::LeastUpperBound(&raw const r, &FloatType::<32>::Constant(0.0), zone);
        }
        let special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Max_Lambda::<32> { _empty: 0 };
        if FloatType::<32>::is_set(&raw const l) && FloatType::<32>::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_8287d);
                __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_7f9b6(t_1.p(), combine);
                Self::ProductSet(&raw const l, &raw const r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts);
        let mut parts_2 = FloatType::<32>::turboshaft_minmax_const_fac19(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f32, f32>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f32, f32>(&raw mut parts_2);
        let min: f32 = rt::max(*l_min, *r_min);
        let max: f32 = rt::max(*l_max, *r_max);
        Self::Range(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Power(l: *const FloatType<32>, r: *const FloatType<32>, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if FloatType::<32>::is_only_nan(r) {
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        // x ** +-0 => 1.
        if FloatType::<32>::is_constant_f32(r, 0.0) || FloatType::<32>::is_only_minus_zero(r) {
            return FloatType::<32>::Constant(1.0).base;
        }
        if FloatType::<32>::is_only_nan(l) {
            // NaN ** 0 => 1.
            if FloatType::<32>::Contains(r, 0.0) || FloatType::<32>::has_minus_zero(r) {
                return FloatType::<32>::Set_initializer_list_f32_ref(
                    initializer_list::<f32> { __begin_: &[1.0f32] as *const [f32; 1] as *const f32, __size_: 1 },
                    kNaN,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
        }
        let mut maybe_nan = FloatType::<32>::has_nan(l) || FloatType::<32>::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if FloatType::<32>::Contains(r, -Self::turboshaft_inf_140f8)
            || FloatType::<32>::Contains(r, Self::turboshaft_inf_140f8)
        {
            if FloatType::<32>::Contains(l, 1.0) || FloatType::<32>::Contains(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if (FloatType::<32>::turboshaft_min_const_d994f(l) as f64) < 0.0 && !Self::IsIntegerSet(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero =
            (FloatType::<32>::turboshaft_min_const_d994f(l) as f64) < 0.0 || FloatType::<32>::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { kNaN } else { 0 }
            | if maybe_minus_zero { kMinusZero } else { 0 }
            | FloatType::<32>::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = FloatOperationTyper_Power_Lambda::<32> { _empty: 0 };
        if FloatType::<32>::is_set(l) && FloatType::<32>::is_set(r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_8287d);
                __Cr_function_fn_8287d::__Cr_ctor_Lambda_void_Lambda_647_f65c4(t_1.p(), combine);
                Self::ProductSet(l, r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        FloatType::<32>::turboshaft_Any_u32_8dcbf(special_values).base
    }

    #[inline]
    pub unsafe fn Atan2(l: *const FloatType<32>, r: *const FloatType<32>, zone: *mut Zone) -> Type {
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base
    }

    #[inline]
    pub unsafe fn LessThan(lhs: *const FloatType<32>, rhs: *const FloatType<32>, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if FloatType::<32>::is_only_special_values(lhs) {
            if FloatType::<32>::has_minus_zero(lhs) {
                can_be_true = !FloatType::<32>::is_only_special_values(rhs)
                    && FloatType::<32>::turboshaft_max_const_fb7b5(rhs) as f64 > 0.0;
                can_be_false = FloatType::<32>::turboshaft_min_const_d994f(rhs) as f64 <= 0.0;
            }
        } else if FloatType::<32>::is_only_special_values(rhs) {
            if FloatType::<32>::has_minus_zero(rhs) {
                can_be_true = (FloatType::<32>::turboshaft_min_const_d994f(lhs) as f64) < 0.0;
                can_be_false = FloatType::<32>::turboshaft_max_const_fb7b5(lhs) as f64 >= 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true =
                FloatType::<32>::turboshaft_min_const_d994f(lhs) < FloatType::<32>::turboshaft_max_const_fb7b5(rhs);
            can_be_false =
                FloatType::<32>::turboshaft_max_const_fb7b5(lhs) >= FloatType::<32>::turboshaft_min_const_d994f(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || FloatType::<32>::has_nan(lhs) || FloatType::<32>::has_nan(rhs);
        if !can_be_true {
            return WordType::<32>::Constant(0).base;
        }
        if !can_be_false {
            return WordType::<32>::Constant(1).base;
        }
        WordType::<32>::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn LessThanOrEqual(lhs: *const FloatType<32>, rhs: *const FloatType<32>, zone: *mut Zone) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if FloatType::<32>::is_only_special_values(lhs) {
            if FloatType::<32>::has_minus_zero(lhs) {
                can_be_true = (!FloatType::<32>::is_only_special_values(rhs)
                    && FloatType::<32>::turboshaft_max_const_fb7b5(rhs) as f64 >= 0.0)
                    || FloatType::<32>::has_minus_zero(rhs);
                can_be_false = (FloatType::<32>::turboshaft_min_const_d994f(rhs) as f64) < 0.0;
            }
        } else if FloatType::<32>::is_only_special_values(rhs) {
            if FloatType::<32>::has_minus_zero(rhs) {
                can_be_true = (!FloatType::<32>::is_only_special_values(lhs)
                    && FloatType::<32>::turboshaft_min_const_d994f(lhs) as f64 <= 0.0)
                    || FloatType::<32>::has_minus_zero(lhs);
                can_be_false = FloatType::<32>::turboshaft_max_const_fb7b5(lhs) as f64 > 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = can_be_true
                || FloatType::<32>::turboshaft_min_const_d994f(lhs) <= FloatType::<32>::turboshaft_max_const_fb7b5(rhs);
            can_be_false = can_be_false
                || FloatType::<32>::turboshaft_max_const_fb7b5(lhs) > FloatType::<32>::turboshaft_min_const_d994f(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || FloatType::<32>::has_nan(lhs) || FloatType::<32>::has_nan(rhs);
        if !can_be_true {
            return WordType::<32>::Constant(0).base;
        }
        if !can_be_false {
            return WordType::<32>::Constant(1).base;
        }
        WordType::<32>::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
        .base
    }
}

impl FloatOperationTyper<64> {
    pub const turboshaft_inf_ec858: f64 = f64::INFINITY;

    pub const turboshaft_kSetThreshold_5d899: i32 = turboshaft_kMaxSetSize_a5b73;

    #[inline]
    pub unsafe fn Range_f64(min: f64, max: f64, special_values: u32, zone: *mut Zone) -> FloatType<64> {
        if min == max {
            return {
                let mut t_2 = rt::room!([f64; 1]);
                rt::temp!(t_1, vector_f64);
                vector_f64::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<f64> {
                        __begin_: {
                            t_2 = [min + 0.0];
                            &raw const t_2
                        } as *const f64,
                        __size_: 1,
                    },
                );
                Self::Set_vector_f64(t_1.live(), special_values, zone)
            };
        }
        FloatType::<64>::Range_f64_f64_u32_Zone_ptr(min, max, special_values, zone)
    }

    #[inline]
    pub unsafe fn Set_vector_f64(elements: *mut vector_f64, mut special_values: u32, zone: *mut Zone) -> FloatType<64> {
        if base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_0dd8c(
            elements,
            &FloatOperationTyper_Set_Lambda_427::<64> { _empty: 0 },
        ) > 0
        {
            special_values |= kNaN;
        }
        if base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_bfc19(
            elements,
            &FloatOperationTyper_Set_Lambda_430::<64> { _empty: 0 },
        ) > 0
        {
            special_values |= kMinusZero;
        }
        sort_vector_f64(elements);
        vector_f64::__Cr_erase_T_T_dadc1(
            elements,
            __wrap_iter::<*const f64>::new_T_56(unique___wrap_iter_f64_ptr(
                vector_f64::begin(elements),
                vector_f64::end(elements),
            )),
            __wrap_iter::<*const f64>::new_T_56(vector_f64::end(elements)),
        );
        if vector_f64::empty(elements) {
            return FloatType::<64>::OnlySpecialValues::<{ FloatType::<64>::turboshaft_KIND_275ea }>(special_values);
        }
        if vector_f64::size(elements) > turboshaft_kMaxSetSize_a5b73 as usize {
            return Self::Range_f64(*vector_f64::front(elements), *vector_f64::back(elements), special_values, zone);
        }
        FloatType::<64>::Set_vector_f64_ref_u32_Zone_ptr(elements, special_values, zone)
    }

    #[inline]
    pub unsafe fn IsIntegerSet_Float64Type_ref(t: *const FloatType<64>) -> bool {
        if !FloatType::<64>::is_set(t) {
            return false;
        }
        let size = FloatType::<64>::set_size(t);
        let mut unused_ipart = 0.0f64;
        let min = FloatType::<64>::set_element::<f64>(t, 0);
        if rt::math::modf(min, &raw mut unused_ipart) != 0.0 {
            return false;
        }
        if min == -Self::turboshaft_inf_ec858 {
            return false;
        }
        let max = FloatType::<64>::set_element::<f64>(t, size.wrapping_sub(1));
        if rt::math::modf(max, &raw mut unused_ipart) != 0.0 {
            return false;
        }
        if max == Self::turboshaft_inf_ec858 {
            return false;
        }
        for i in 1..size.wrapping_sub(1) {
            if rt::math::modf(FloatType::<64>::set_element::<f64>(t, i), &raw mut unused_ipart) != 0.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn IsZeroish_Float64Type_ref(l: *const FloatType<64>) -> bool {
        FloatType::<64>::has_nan(l) || FloatType::<64>::has_minus_zero(l) || FloatType::<64>::Contains_f64(l, 0.0)
    }

    #[inline]
    pub unsafe fn ProductSet_Float64Type_ref(
        l: *const FloatType<64>,
        r: *const FloatType<64>,
        mut special_values: u32,
        zone: *mut Zone,
        combine: *mut __Cr_function_fn_1fac5,
    ) -> Type {
        let mut results = vector_f64::new();
        let _results = rt::guard(&raw mut results);
        let CombineWithLeft =
            FloatOperationTyper_ProductSet_Lambda_482::<64, f64> { r, results: &raw mut results, combine };
        let mut i: i32 = 0;
        while i < FloatType::<64>::set_size(l) {
            FloatOperationTyper_ProductSet_Lambda_482::<64, f64>::call_f64(
                &raw const CombineWithLeft,
                FloatType::<64>::set_element::<f64>(l, i),
            );
            i = i.wrapping_add(1);
        }
        if FloatType::<64>::has_minus_zero(l) {
            FloatOperationTyper_ProductSet_Lambda_482::<64, f64>::call_f64(&raw const CombineWithLeft, -0.0);
        }
        if FloatType::<64>::has_nan(l) {
            FloatOperationTyper_ProductSet_Lambda_482::<64, f64>::call_f64(&raw const CombineWithLeft, nan_v_64);
        }
        if base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_734f0(
            &raw mut results,
            &FloatOperationTyper_ProductSet_Lambda_496::<64> { _empty: 0 },
        ) > 0
        {
            special_values |= kNaN;
        }
        if base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_67a30(
            &raw mut results,
            &FloatOperationTyper_ProductSet_Lambda_499::<64> { _empty: 0 },
        ) > 0
        {
            special_values |= kMinusZero;
        }
        sort_vector_f64(&raw mut results);
        let it = unique___wrap_iter_f64_ptr(vector_f64::begin(&raw mut results), vector_f64::end(&raw mut results));
        if __Cr_distance_T_T_73_d2a2d::<f64>(vector_f64::begin(&raw mut results), it)
            > Self::turboshaft_kSetThreshold_5d899 as isize
        {
            return Type::Invalid();
        }
        vector_f64::__Cr_erase_T_T_dadc1(
            &raw mut results,
            __wrap_iter::<*const f64>::new_T_56(it),
            __wrap_iter::<*const f64>::new_T_56(vector_f64::end(&raw mut results)),
        );
        if vector_f64::empty(&raw const results) {
            return FloatType::<64>::OnlySpecialValues::<{ FloatType::<64>::turboshaft_KIND_275ea }>(special_values)
                .base;
        }
        Self::Set_vector_f64(&mut rt::scoped(vector_f64::__Cr_new_T_8c437(&raw mut results)).0, special_values, zone)
            .base
    }

    #[inline]
    pub unsafe fn Add_Float64Type(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        // Addition can return NaN if either input can be NaN or we try to compute
        // the sum of two infinities of opposite sign.
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l) || FloatType::<64>::has_nan(&raw const r);
        // Addition can yield minus zero only if both inputs can be minus zero.
        let mut maybe_minuszero = true;
        if FloatType::<64>::has_minus_zero(&raw const l) {
            l = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const l,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        } else {
            maybe_minuszero = false;
        }
        if FloatType::<64>::has_minus_zero(&raw const r) {
            r = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const r,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        } else {
            maybe_minuszero = false;
        }
        let mut special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Add_Lambda::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_1fac5);
                Self::ProductSet_Float64Type_ref(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_df0ed(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts);
        let mut parts_2 = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts_2);
        let mut results = rt::room!(__Cr_array_b7f31<f64, 4>);
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 0) = *l_min + *r_min;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 1) = *l_min + *r_max;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 2) = *l_max + *r_min;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 3) = *l_max + *r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= kNaN;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return FloatType::<64>::OnlySpecialValues::<{ FloatType::<64>::turboshaft_KIND_275ea }>(
                    special_values,
                )
                .base;
            }
        }
        let result_min = array_min_f64_4(&raw const results);
        let result_max = array_max_f64_4(&raw const results);
        Self::Range_f64(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Subtract_Float64Type(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        // Subtraction can return NaN if either input can be NaN or we try to
        // compute the sum of two infinities of opposite sign.
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l) || FloatType::<64>::has_nan(&raw const r);
        // Subtraction can yield minus zero if {lhs} can be minus zero and {rhs}
        // can be zero.
        let mut maybe_minuszero = false;
        if FloatType::<64>::has_minus_zero(&raw const l) {
            l = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const l,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
            maybe_minuszero = FloatType::<64>::Contains_f64(&raw const r, 0.0);
        }
        if FloatType::<64>::has_minus_zero(&raw const r) {
            r = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const r,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        let mut special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Subtract_Lambda::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_1fac5);
                Self::ProductSet_Float64Type_ref(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_a4ad9(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts);
        let mut parts_2 = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts_2);
        let mut results = rt::room!(__Cr_array_b7f31<f64, 4>);
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 0) = *l_min - *r_min;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 1) = *l_min - *r_max;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 2) = *l_max - *r_min;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 3) = *l_max - *r_max;
        let mut nans: i32 = 0;
        for i in 0..4i32 {
            if isnan_f64(*__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, i as usize)) {
                nans = nans.wrapping_add(1);
            }
        }
        if nans > 0 {
            special_values |= kNaN;
            if nans >= 4 {
                // All combinations of inputs produce NaN.
                return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
            }
        }
        let result_min = array_min_f64_4(&raw const results);
        let result_max = array_max_f64_4(&raw const results);
        Self::Range_f64(result_min, result_max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Multiply_Float64Type(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        // Multiplication propagates NaN:
        //   NaN * x = NaN         (regardless of sign of x)
        //   0 * Infinity = NaN    (regardless of signs)
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l)
            || FloatType::<64>::has_nan(&raw const r)
            || (Self::IsZeroish_Float64Type_ref(&raw const l)
                && (FloatType::<64>::turboshaft_min_const_00d79(&raw const r) == -Self::turboshaft_inf_ec858
                    || FloatType::<64>::turboshaft_max_const_08dc9(&raw const r) == Self::turboshaft_inf_ec858))
            || (Self::IsZeroish_Float64Type_ref(&raw const r)
                && (FloatType::<64>::turboshaft_min_const_00d79(&raw const l) == -Self::turboshaft_inf_ec858
                    || FloatType::<64>::turboshaft_max_const_08dc9(&raw const r) == Self::turboshaft_inf_ec858));
        // Try to rule out -0.
        let maybe_minuszero = FloatType::<64>::has_minus_zero(&raw const l)
            || FloatType::<64>::has_minus_zero(&raw const r)
            || (Self::IsZeroish_Float64Type_ref(&raw const l)
                && FloatType::<64>::turboshaft_min_const_00d79(&raw const r) < 0.0)
            || (Self::IsZeroish_Float64Type_ref(&raw const r)
                && FloatType::<64>::turboshaft_min_const_00d79(&raw const l) < 0.0);
        if FloatType::<64>::has_minus_zero(&raw const l) {
            l = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const l,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        if FloatType::<64>::has_minus_zero(&raw const r) {
            r = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const r,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        let mut special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Multiply_Lambda::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_1fac5);
                Self::ProductSet_Float64Type_ref(&raw const l, &raw const r, special_values, zone, {
                    __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_60c95(t_1.p(), combine);
                    t_1.live()
                })
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts);
        let mut parts_2 = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts_2);
        let mut results = rt::room!(__Cr_array_b7f31<f64, 4>);
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 0) = *l_min * *r_min;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 1) = *l_min * *r_max;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 2) = *l_max * *r_min;
        *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 3) = *l_max * *r_max;
        for i in 0..4i32 {
            if isnan_f64(*__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, i as usize)) {
                return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
            }
        }
        let mut result_min = array_min_f64_4(&raw const results);
        let mut result_max = array_max_f64_4(&raw const results);
        if result_min <= 0.0 && 0.0 <= result_max && (*l_min < 0.0 || *r_min < 0.0) {
            special_values |= kMinusZero;
            // Remove -0.
            result_min += 0.0;
            result_max += 0.0;
        }
        // 0 * V8_INFINITY is NaN, regardless of sign
        if ((*l_min == -Self::turboshaft_inf_ec858 || *l_max == Self::turboshaft_inf_ec858)
            && (*r_min <= 0.0 && 0.0 <= *r_max))
            || ((*r_min == -Self::turboshaft_inf_ec858 || *r_max == Self::turboshaft_inf_ec858)
                && (*l_min <= 0.0 && 0.0 <= *l_max))
        {
            special_values |= kNaN;
        }
        let type_ = Self::Range_f64(result_min, result_max, special_values, zone);
        type_.base
    }

    #[inline]
    pub unsafe fn Divide_Float64Type_ref(l: *const FloatType<64>, r: *const FloatType<64>, zone: *mut Zone) -> Type {
        // Division is tricky, so all we do is try ruling out -0 and NaN.
        if FloatType::<64>::is_only_nan(l) || FloatType::<64>::is_only_nan(r) {
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Divide_Lambda::<64> { _empty: 0 };
        if FloatType::<64>::is_set(l) && FloatType::<64>::is_set(r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_1fac5);
                __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_325dc(t_1.p(), combine);
                Self::ProductSet_Float64Type_ref(l, r, 0, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        let mut parts = FloatType::<64>::turboshaft_minmax_const_c4a08(l);
        let l_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts);
        let mut parts_2 = FloatType::<64>::turboshaft_minmax_const_c4a08(r);
        let r_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts_2);
        let maybe_nan = FloatType::<64>::has_nan(l)
            || Self::IsZeroish_Float64Type_ref(r)
            || ((*l_min == -Self::turboshaft_inf_ec858 || *l_max == Self::turboshaft_inf_ec858)
                && (*r_min == -Self::turboshaft_inf_ec858 || *r_max == Self::turboshaft_inf_ec858));
        // Try to rule out -0.
        // -0 / r (r > 0)
        // 0 / r (r < 0)
        let mut maybe_minuszero = (FloatType::<64>::has_minus_zero(l) && *r_max > 0.0)
            || (FloatType::<64>::Contains_f64(l, 0.0) && *r_min < 0.0);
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
        let special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        let r_all_positive = *r_min >= 0.0 && !FloatType::<64>::has_minus_zero(r);
        let r_all_negative = *r_max < 0.0;
        // If r doesn't span 0, we can try to compute a more precise type.
        if r_all_positive || r_all_negative {
            // If r does not contain 0 or -0, we can compute a range.
            if *r_min > 0.0 && !FloatType::<64>::has_minus_zero(r) {
                let mut results = rt::room!(__Cr_array_b7f31<f64, 4>);
                *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 0) = *l_min / *r_min;
                *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 1) = *l_min / *r_max;
                *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 2) = *l_max / *r_min;
                *__Cr_array_b7f31::<f64, 4>::op_index(&raw mut results, 3) = *l_max / *r_max;
                for res in rt::values(
                    __Cr_array_b7f31::<f64, 4>::begin(&raw mut results).__i_,
                    __Cr_array_b7f31::<f64, 4>::end(&raw mut results).__i_,
                ) {
                    if isnan_f64(res) {
                        return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
                    }
                }
                let result_min = array_min_f64_4(&raw const results);
                let result_max = array_max_f64_4(&raw const results);
                return Self::Range_f64(result_min, result_max, special_values, zone).base;
            }
            // Otherwise we try to check for the sign of the result.
            if *l_max < 0.0 {
                if r_all_positive {
                    // All values are negative.
                    return Self::Range_f64(-Self::turboshaft_inf_ec858, next_smaller_f64(0.0), special_values, zone)
                        .base;
                } else {
                    // All values are positive.
                    return Self::Range_f64(0.0, Self::turboshaft_inf_ec858, special_values, zone).base;
                }
            } else if *l_min >= 0.0 && !FloatType::<64>::has_minus_zero(l) {
                if r_all_positive {
                    // All values are positive.
                    return Self::Range_f64(0.0, Self::turboshaft_inf_ec858, special_values, zone).base;
                } else {
                    // All values are negative.
                    return Self::Range_f64(-Self::turboshaft_inf_ec858, next_smaller_f64(0.0), special_values, zone)
                        .base;
                }
            }
        }
        // Otherwise we give up on a precise type.
        FloatType::<64>::turboshaft_Any_u32_09bcf(special_values).base
    }

    #[inline]
    pub unsafe fn Modulus_Float64Type(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        // Modulus can yield NaN if either {lhs} or {rhs} are NaN, or
        // {lhs} is not finite, or the {rhs} is a zero value.
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l)
            || Self::IsZeroish_Float64Type_ref(&raw const r)
            || FloatType::<64>::turboshaft_min_const_00d79(&raw const l) == -Self::turboshaft_inf_ec858
            || FloatType::<64>::turboshaft_max_const_08dc9(&raw const l) == Self::turboshaft_inf_ec858;
        // Deal with -0 inputs, only the signbit of {lhs} matters for the result.
        let mut maybe_minuszero = FloatType::<64>::turboshaft_min_const_00d79(&raw const l) < 0.0;
        if FloatType::<64>::has_minus_zero(&raw const l) {
            maybe_minuszero = true;
            l = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const l,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        if FloatType::<64>::has_minus_zero(&raw const r) {
            r = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const r,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        let special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // For integer inputs {l} and {r} we can infer a precise type.
        if Self::IsIntegerSet_Float64Type_ref(&raw const l) && Self::IsIntegerSet_Float64Type_ref(&raw const r) {
            let mut parts = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const l);
            let l_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts);
            let l_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts);
            let mut parts_2 = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const r);
            let r_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts_2);
            let r_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts_2);
            // l % r is:
            // - never greater than abs(l)
            // - never greater than abs(r) - 1
            let l_abs: f64 = rt::max(abs_f64(*l_min), abs_f64(*l_max));
            let mut r_abs: f64 = rt::max(abs_f64(*r_min), abs_f64(*r_max));
            // If rhs is 0, we can only produce NaN.
            if r_abs == 0.0 {
                return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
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
                    vector_f64::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<f64> {
                            __begin_: {
                                t_2 = [min];
                                &raw const t_2
                            } as *const f64,
                            __size_: 1,
                        },
                    );
                    Self::Set_vector_f64(t_1.live(), special_values, zone).base
                };
            }
            return Self::Range_f64(min, max, special_values, zone).base;
        }
        // Otherwise, we give up.
        FloatType::<64>::turboshaft_Any_u32_09bcf(special_values).base
    }

    #[inline]
    pub unsafe fn Min_Float64Type(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l) || FloatType::<64>::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if FloatType::<64>::has_minus_zero(&raw const l)
            && !(FloatType::<64>::turboshaft_max_const_08dc9(&raw const r) < 0.0)
        {
            maybe_minuszero = true;
            l = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const l,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        if FloatType::<64>::has_minus_zero(&raw const r)
            && !(FloatType::<64>::turboshaft_max_const_08dc9(&raw const l) < 0.0)
        {
            maybe_minuszero = true;
            r = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const r,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        let special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Min_Lambda::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_1fac5);
                __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_3a25c(t_1.p(), combine);
                Self::ProductSet_Float64Type_ref(&raw const l, &raw const r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts);
        let mut parts_2 = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts_2);
        let min: f64 = rt::min(*l_min, *r_min);
        let max: f64 = rt::min(*l_max, *r_max);
        Self::Range_f64(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Max_Float64Type(mut l: FloatType<64>, mut r: FloatType<64>, zone: *mut Zone) -> Type {
        if FloatType::<64>::is_only_nan(&raw const l) || FloatType::<64>::is_only_nan(&raw const r) {
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        let maybe_nan = FloatType::<64>::has_nan(&raw const l) || FloatType::<64>::has_nan(&raw const r);
        // In order to ensure monotonicity of the computation below, we additionally
        // pretend +0 is present (for simplicity on both sides).
        let mut maybe_minuszero = false;
        if FloatType::<64>::has_minus_zero(&raw const l)
            && !(FloatType::<64>::turboshaft_min_const_00d79(&raw const r) > 0.0)
        {
            maybe_minuszero = true;
            l = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const l,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        if FloatType::<64>::has_minus_zero(&raw const r)
            && !(FloatType::<64>::turboshaft_min_const_00d79(&raw const l) > 0.0)
        {
            maybe_minuszero = true;
            r = FloatType::<64>::LeastUpperBound_Float64Type_ref(
                &raw const r,
                &FloatType::<64>::Constant_f64(0.0),
                zone,
            );
        }
        let special_values: u32 = if maybe_nan { kNaN } else { 0 } | if maybe_minuszero { kMinusZero } else { 0 };
        // If both sides are decently small sets, we produce the product set.
        let combine = FloatOperationTyper_Max_Lambda::<64> { _empty: 0 };
        if FloatType::<64>::is_set(&raw const l) && FloatType::<64>::is_set(&raw const r) {
            // TODO(nicohartmann@): There is a faster way to compute this set.
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_1fac5);
                __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_b6ab4(t_1.p(), combine);
                Self::ProductSet_Float64Type_ref(&raw const l, &raw const r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // Otherwise just construct a range.
        let mut parts = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const l);
        let l_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts);
        let l_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts);
        let mut parts_2 = FloatType::<64>::turboshaft_minmax_const_c4a08(&raw const r);
        let r_min = __Cr_get_T_610_8d36b::<f64, f64>(&raw mut parts_2);
        let r_max = __Cr_get_T_610_04e97::<f64, f64>(&raw mut parts_2);
        let min: f64 = rt::max(*l_min, *r_min);
        let max: f64 = rt::max(*l_max, *r_max);
        Self::Range_f64(min, max, special_values, zone).base
    }

    #[inline]
    pub unsafe fn Power_Float64Type_ref(l: *const FloatType<64>, r: *const FloatType<64>, zone: *mut Zone) -> Type {
        // x ** NaN => Nan.
        if FloatType::<64>::is_only_nan(r) {
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        // x ** +-0 => 1.
        if FloatType::<64>::is_constant_f64(r, 0.0) || FloatType::<64>::is_only_minus_zero(r) {
            return FloatType::<64>::Constant_f64(1.0).base;
        }
        if FloatType::<64>::is_only_nan(l) {
            // NaN ** 0 => 1.
            if FloatType::<64>::Contains_f64(r, 0.0) || FloatType::<64>::has_minus_zero(r) {
                return FloatType::<64>::Set_initializer_list_f64_ref(
                    initializer_list::<f64> { __begin_: &[1.0f64] as *const [f64; 1] as *const f64, __size_: 1 },
                    kNaN,
                    zone,
                )
                .base;
            }
            // NaN ** x => NaN (x != +-0).
            return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        }
        let mut maybe_nan = FloatType::<64>::has_nan(l) || FloatType::<64>::has_nan(r);
        // +-1 ** +-Infinity => NaN.
        if FloatType::<64>::Contains_f64(r, -Self::turboshaft_inf_ec858)
            || FloatType::<64>::Contains_f64(r, Self::turboshaft_inf_ec858)
        {
            if FloatType::<64>::Contains_f64(l, 1.0) || FloatType::<64>::Contains_f64(l, -1.0) {
                maybe_nan = true;
            }
        }
        // a ** b produces NaN if a < 0 && b is fraction.
        if FloatType::<64>::turboshaft_min_const_00d79(l) < 0.0 && !Self::IsIntegerSet_Float64Type_ref(r) {
            maybe_nan = true;
        }
        // Precise checks for when the result can be -0 is difficult, because of
        // large (negative) exponents. To be safe we add -0 whenever the left hand
        // side can be negative. We might refine this when necessary.
        let maybe_minus_zero =
            FloatType::<64>::turboshaft_min_const_00d79(l) < 0.0 || FloatType::<64>::has_minus_zero(l);
        let special_values: u32 = if maybe_nan { kNaN } else { 0 }
            | if maybe_minus_zero { kMinusZero } else { 0 }
            | FloatType::<64>::special_values(l);
        // If both sides are decently small sets, we produce the product set.
        // Use the same pow implementation as the runtime and constant folding.
        let combine = FloatOperationTyper_Power_Lambda::<64> { _empty: 0 };
        if FloatType::<64>::is_set(l) && FloatType::<64>::is_set(r) {
            let result: Type = {
                rt::temp!(t_1, __Cr_function_fn_1fac5);
                __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_224b1(t_1.p(), combine);
                Self::ProductSet_Float64Type_ref(l, r, special_values, zone, t_1.live())
            };
            if !Type::IsInvalid(&raw const result) {
                return result;
            }
        }
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        FloatType::<64>::turboshaft_Any_u32_09bcf(special_values).base
    }

    #[inline]
    pub unsafe fn Atan2_Float64Type_ref(l: *const FloatType<64>, r: *const FloatType<64>, zone: *mut Zone) -> Type {
        // TODO(nicohartmann@): Maybe we can produce a more precise range here.
        FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base
    }

    #[inline]
    pub unsafe fn LessThan_Float64Type_ref(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if FloatType::<64>::is_only_special_values(lhs) {
            if FloatType::<64>::has_minus_zero(lhs) {
                can_be_true = !FloatType::<64>::is_only_special_values(rhs)
                    && FloatType::<64>::turboshaft_max_const_08dc9(rhs) > 0.0;
                can_be_false = FloatType::<64>::turboshaft_min_const_00d79(rhs) <= 0.0;
            }
        } else if FloatType::<64>::is_only_special_values(rhs) {
            if FloatType::<64>::has_minus_zero(rhs) {
                can_be_true = FloatType::<64>::turboshaft_min_const_00d79(lhs) < 0.0;
                can_be_false = FloatType::<64>::turboshaft_max_const_08dc9(lhs) >= 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true =
                FloatType::<64>::turboshaft_min_const_00d79(lhs) < FloatType::<64>::turboshaft_max_const_08dc9(rhs);
            can_be_false =
                FloatType::<64>::turboshaft_max_const_08dc9(lhs) >= FloatType::<64>::turboshaft_min_const_00d79(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || FloatType::<64>::has_nan(lhs) || FloatType::<64>::has_nan(rhs);
        if !can_be_true {
            return WordType::<32>::Constant(0).base;
        }
        if !can_be_false {
            return WordType::<32>::Constant(1).base;
        }
        WordType::<32>::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
        .base
    }

    #[inline]
    pub unsafe fn LessThanOrEqual_Float64Type_ref(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> Type {
        let mut can_be_true = false;
        let mut can_be_false = false;
        if FloatType::<64>::is_only_special_values(lhs) {
            if FloatType::<64>::has_minus_zero(lhs) {
                can_be_true = (!FloatType::<64>::is_only_special_values(rhs)
                    && FloatType::<64>::turboshaft_max_const_08dc9(rhs) >= 0.0)
                    || FloatType::<64>::has_minus_zero(rhs);
                can_be_false = FloatType::<64>::turboshaft_min_const_00d79(rhs) < 0.0;
            }
        } else if FloatType::<64>::is_only_special_values(rhs) {
            if FloatType::<64>::has_minus_zero(rhs) {
                can_be_true = (!FloatType::<64>::is_only_special_values(lhs)
                    && FloatType::<64>::turboshaft_min_const_00d79(lhs) <= 0.0)
                    || FloatType::<64>::has_minus_zero(lhs);
                can_be_false = FloatType::<64>::turboshaft_max_const_08dc9(lhs) > 0.0;
            }
        } else {
            // Both sides have at least one non-special value. We don't have to treat
            // special values here, because nan has been taken care of already and
            // -0.0 is included in min/max.
            can_be_true = can_be_true
                || FloatType::<64>::turboshaft_min_const_00d79(lhs) <= FloatType::<64>::turboshaft_max_const_08dc9(rhs);
            can_be_false = can_be_false
                || FloatType::<64>::turboshaft_max_const_08dc9(lhs) > FloatType::<64>::turboshaft_min_const_00d79(rhs);
        }
        // Consider NaN.
        can_be_false = can_be_false || FloatType::<64>::has_nan(lhs) || FloatType::<64>::has_nan(rhs);
        if !can_be_true {
            return WordType::<32>::Constant(0).base;
        }
        if !can_be_false {
            return WordType::<32>::Constant(1).base;
        }
        WordType::<32>::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
            zone,
        )
        .base
    }

    /// Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    /// restricted when the comparison is true. When the comparison is true, we
    /// learn: lhs cannot be >= rhs.max and rhs cannot be <= lhs.min and neither
    /// can be NaN.
    #[inline]
    pub unsafe fn RestrictionForLessThan_True(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        // If either side is only NaN, this comparison can never be true.
        if FloatType::<64>::is_only_nan(lhs) || FloatType::<64>::is_only_nan(rhs) {
            return pair::<Type, Type>::__Cr_new_T_T_155_70917(&mut Type::None_(), &mut Type::None_());
        }
        rt::local!(restrict_lhs, Type);
        Type::ctor(restrict_lhs);
        if FloatType::<64>::turboshaft_max_const_08dc9(rhs) == -Self::turboshaft_inf_ec858 {
            // There is no value for lhs that could make (lhs < -inf) true.
            *restrict_lhs = Type::None_();
        } else {
            let max = next_smaller_f64(FloatType::<64>::turboshaft_max_const_08dc9(rhs));
            let sv: u32 = if max >= 0.0 { kMinusZero } else { kNoSpecialValues };
            *restrict_lhs =
                FloatType::<64>::Range_f64_f64_u32_Zone_ptr(-Self::turboshaft_inf_ec858, max, sv, zone).base;
        }
        rt::local!(restrict_rhs, Type);
        Type::ctor(restrict_rhs);
        if FloatType::<64>::turboshaft_min_const_00d79(lhs) == Self::turboshaft_inf_ec858 {
            // There is no value for rhs that could make (inf < rhs) true.
            *restrict_rhs = Type::None_();
        } else {
            let min = next_larger_f64(FloatType::<64>::turboshaft_min_const_00d79(lhs));
            let sv: u32 = if min <= 0.0 { kMinusZero } else { kNoSpecialValues };
            *restrict_rhs = FloatType::<64>::Range_f64_f64_u32_Zone_ptr(min, Self::turboshaft_inf_ec858, sv, zone).base;
        }
        pair::<Type, Type>::__Cr_new_T_T_155_70917(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the comparison (lhs < rhs) can be
    /// restricted when the comparison is false. When the comparison is false, we
    /// learn: lhs cannot be < rhs.min and rhs cannot be > lhs.max.
    #[inline]
    pub unsafe fn RestrictionForLessThan_False(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs, Type);
        Type::ctor(restrict_lhs);
        if FloatType::<64>::has_nan(rhs) {
            *restrict_lhs = FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        } else {
            let lhs_sv = kNaN
                | if FloatType::<64>::turboshaft_min_const_00d79(rhs) <= 0.0 { kMinusZero } else { kNoSpecialValues };
            *restrict_lhs = FloatType::<64>::Range_f64_f64_u32_Zone_ptr(
                FloatType::<64>::turboshaft_min_const_00d79(rhs),
                Self::turboshaft_inf_ec858,
                lhs_sv,
                zone,
            )
            .base;
        }
        rt::local!(restrict_rhs, Type);
        Type::ctor(restrict_rhs);
        if FloatType::<64>::has_nan(lhs) {
            *restrict_rhs = FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        } else {
            let rhs_sv = kNaN
                | if FloatType::<64>::turboshaft_max_const_08dc9(lhs) >= 0.0 { kMinusZero } else { kNoSpecialValues };
            *restrict_rhs = FloatType::<64>::Range_f64_f64_u32_Zone_ptr(
                -Self::turboshaft_inf_ec858,
                FloatType::<64>::turboshaft_max_const_08dc9(lhs),
                rhs_sv,
                zone,
            )
            .base;
        }
        pair::<Type, Type>::__Cr_new_T_T_155_70917(restrict_lhs, restrict_rhs)
    }

    /// Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    /// be restricted when the comparison is true. When the comparison is true, we
    /// learn: lhs cannot be > rhs.max and rhs cannot be < lhs.min and neither can
    /// be NaN.
    #[inline]
    pub unsafe fn RestrictionForLessThanOrEqual_True(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        // If either side is only NaN, this comparison can never be true.
        if FloatType::<64>::is_only_nan(lhs) || FloatType::<64>::is_only_nan(rhs) {
            return pair::<Type, Type>::__Cr_new_T_T_155_70917(&mut Type::None_(), &mut Type::None_());
        }
        let lhs_sv: u32 =
            if FloatType::<64>::turboshaft_max_const_08dc9(rhs) >= 0.0 { kMinusZero } else { kNoSpecialValues };
        let rhs_sv: u32 =
            if FloatType::<64>::turboshaft_min_const_00d79(lhs) <= 0.0 { kMinusZero } else { kNoSpecialValues };
        pair::<Type, Type>::new_Float64Type_Float64Type_0(
            &mut FloatType::<64>::Range_f64_f64_u32_Zone_ptr(
                -Self::turboshaft_inf_ec858,
                FloatType::<64>::turboshaft_max_const_08dc9(rhs),
                lhs_sv,
                zone,
            ),
            &mut FloatType::<64>::Range_f64_f64_u32_Zone_ptr(
                FloatType::<64>::turboshaft_min_const_00d79(lhs),
                Self::turboshaft_inf_ec858,
                rhs_sv,
                zone,
            ),
        )
    }

    /// Computes the ranges to which the sides of the comparison (lhs <= rhs) can
    /// be restricted when the comparison is false. When the comparison is false,
    /// we learn: lhs cannot be <= rhs.min and rhs cannot be >= lhs.max.
    #[inline]
    pub unsafe fn RestrictionForLessThanOrEqual_False(
        lhs: *const FloatType<64>,
        rhs: *const FloatType<64>,
        zone: *mut Zone,
    ) -> pair<Type, Type> {
        rt::local!(restrict_lhs, Type);
        Type::ctor(restrict_lhs);
        if FloatType::<64>::has_nan(rhs) {
            *restrict_lhs = FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        } else if FloatType::<64>::turboshaft_min_const_00d79(rhs) == Self::turboshaft_inf_ec858 {
            // The only value for lhs that could make (lhs <= inf) false is NaN.
            *restrict_lhs = FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        } else {
            let min = next_larger_f64(FloatType::<64>::turboshaft_min_const_00d79(rhs));
            let sv = kNaN | if min <= 0.0 { kMinusZero } else { kNoSpecialValues };
            *restrict_lhs = FloatType::<64>::Range_f64_f64_u32_Zone_ptr(min, Self::turboshaft_inf_ec858, sv, zone).base;
        }
        rt::local!(restrict_rhs, Type);
        Type::ctor(restrict_rhs);
        if FloatType::<64>::has_nan(lhs) {
            *restrict_rhs = FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        } else if FloatType::<64>::turboshaft_max_const_08dc9(lhs) == -Self::turboshaft_inf_ec858 {
            // The only value for rhs that could make (-inf <= rhs) false is NaN.
            *restrict_rhs = FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
        } else {
            let max = next_smaller_f64(FloatType::<64>::turboshaft_max_const_08dc9(lhs));
            let sv = kNaN | if max >= 0.0 { kMinusZero } else { kNoSpecialValues };
            *restrict_rhs =
                FloatType::<64>::Range_f64_f64_u32_Zone_ptr(-Self::turboshaft_inf_ec858, max, sv, zone).base;
        }
        pair::<Type, Type>::__Cr_new_T_T_155_70917(restrict_lhs, restrict_rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Set_Lambda_427<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Set_Lambda_427<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { isnan(v) }
}

impl FloatOperationTyper_Set_Lambda_427<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, v: f64) -> bool { isnan_f64(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Set_Lambda_430<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Set_Lambda_430<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { IsMinusZero(v as f64) }
}

impl FloatOperationTyper_Set_Lambda_430<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, v: f64) -> bool { IsMinusZero(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_ProductSet_Lambda_482<const Bits: usize, T = f32> {
    pub r: *const FloatType<Bits>,
    pub results: *mut __Cr_vector_a38e9<T, allocator<T>>,
    pub combine: *mut __Cr_function_3d7ed<T, T, T>,
}

impl FloatOperationTyper_ProductSet_Lambda_482<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, left: f32) {
        let mut j: i32 = 0;
        while j < FloatType::<32>::set_size((*this).r) {
            vector_f32::__Cr_push_back_T_780bf(
                (*this).results,
                __Cr_function_fn_8287d::__Cr_call_T_T_const_041fd(
                    (*this).combine,
                    left,
                    FloatType::<32>::set_element::<f32>((*this).r, j),
                ),
            );
            j = j.wrapping_add(1);
        }
        if FloatType::<32>::has_minus_zero((*this).r) {
            vector_f32::__Cr_push_back_T_780bf(
                (*this).results,
                __Cr_function_fn_8287d::__Cr_call_T_T_const_041fd((*this).combine, left, -0.0f64 as f32),
            );
        }
        if FloatType::<32>::has_nan((*this).r) {
            vector_f32::__Cr_push_back_T_780bf(
                (*this).results,
                __Cr_function_fn_8287d::__Cr_call_T_T_const_041fd((*this).combine, left, nan_v_32),
            );
        }
    }
}

impl FloatOperationTyper_ProductSet_Lambda_482<64, f64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, left: f64) {
        let mut j: i32 = 0;
        while j < FloatType::<64>::set_size((*this).r) {
            vector_f64::__Cr_push_back_T_780bf(
                (*this).results,
                __Cr_function_fn_1fac5::__Cr_call_T_T_const_041fd(
                    (*this).combine,
                    left,
                    FloatType::<64>::set_element::<f64>((*this).r, j),
                ),
            );
            j = j.wrapping_add(1);
        }
        if FloatType::<64>::has_minus_zero((*this).r) {
            vector_f64::__Cr_push_back_T_780bf(
                (*this).results,
                __Cr_function_fn_1fac5::__Cr_call_T_T_const_041fd((*this).combine, left, -0.0),
            );
        }
        if FloatType::<64>::has_nan((*this).r) {
            vector_f64::__Cr_push_back_T_780bf(
                (*this).results,
                __Cr_function_fn_1fac5::__Cr_call_T_T_const_041fd((*this).combine, left, nan_v_64),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_ProductSet_Lambda_496<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_ProductSet_Lambda_496<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { isnan(v) }
}

impl FloatOperationTyper_ProductSet_Lambda_496<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, v: f64) -> bool { isnan_f64(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_ProductSet_Lambda_499<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_ProductSet_Lambda_499<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f32) -> bool { IsMinusZero(v as f64) }
}

impl FloatOperationTyper_ProductSet_Lambda_499<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, v: f64) -> bool { IsMinusZero(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Add_Lambda<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Add_Lambda<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a + b }
}

impl FloatOperationTyper_Add_Lambda<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, a: f64, b: f64) -> f64 { a + b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Subtract_Lambda<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Subtract_Lambda<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a - b }
}

impl FloatOperationTyper_Subtract_Lambda<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, a: f64, b: f64) -> f64 { a - b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Multiply_Lambda<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Multiply_Lambda<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { a * b }
}

impl FloatOperationTyper_Multiply_Lambda<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, a: f64, b: f64) -> f64 { a * b }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Divide_Lambda<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Divide_Lambda<32> {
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
            return if a > 0.0 {
                -FloatOperationTyper::<32>::turboshaft_inf_140f8
            } else {
                FloatOperationTyper::<32>::turboshaft_inf_140f8
            };
        }
        if b == 0.0 {
            // +-0 / 0 ==> NaN
            if a == 0.0 || isnan(a) {
                return nan_v_32;
            }
            return if a > 0.0 {
                FloatOperationTyper::<32>::turboshaft_inf_140f8
            } else {
                -FloatOperationTyper::<32>::turboshaft_inf_140f8
            };
        }
        a / b
    }
}

impl FloatOperationTyper_Divide_Lambda<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, a: f64, b: f64) -> f64 {
        if !isfinite_f64(a) && !isfinite_f64(b) {
            return nan_v_64;
        }
        if IsMinusZero(b) {
            // +-0 / -0 ==> NaN
            if a == 0.0 || isnan_f64(a) {
                return nan_v_64;
            }
            return if a > 0.0 {
                -FloatOperationTyper::<64>::turboshaft_inf_ec858
            } else {
                FloatOperationTyper::<64>::turboshaft_inf_ec858
            };
        }
        if b == 0.0 {
            // +-0 / 0 ==> NaN
            if a == 0.0 || isnan_f64(a) {
                return nan_v_64;
            }
            return if a > 0.0 {
                FloatOperationTyper::<64>::turboshaft_inf_ec858
            } else {
                -FloatOperationTyper::<64>::turboshaft_inf_ec858
            };
        }
        a / b
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Min_Lambda<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Min_Lambda<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { rt::min(a, b) }
}

impl FloatOperationTyper_Min_Lambda<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, a: f64, b: f64) -> f64 { rt::min(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Max_Lambda<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Max_Lambda<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { rt::max(a, b) }
}

impl FloatOperationTyper_Max_Lambda<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, a: f64, b: f64) -> f64 { rt::max(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatOperationTyper_Power_Lambda<const Bits: usize> {
    pub _empty: u8,
}

impl FloatOperationTyper_Power_Lambda<32> {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f32, b: f32) -> f32 { pow(a as f64, b as f64) as f32 }
}

impl FloatOperationTyper_Power_Lambda<64> {
    #[inline]
    pub unsafe fn call_f64(this: *const Self, a: f64, b: f64) -> f64 { pow(a, b) }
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
            0 => return WordType::<32>::turboshaft_Any_a89b2().base,
            1 => return WordType::<64>::turboshaft_Any_2fdb6().base,
            2 => return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base,
            3 => return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base,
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
        reps: base_Vector_d161b<RegisterRepresentation>,
        zone: *mut Zone,
    ) -> Type {
        if reps.size() == 1 {
            return Self::TypeForRepresentation(*reps.op_index(0));
        }
        rt::local!(tuple_types, SmallVector_Type_4);
        SmallVector_Type_4::ctor::<{ base_kInlineSize_b0ac7 }>(tuple_types);
        let _tuple_types = rt::guard(tuple_types);
        for rep in rt::values(reps.begin(), reps.end()) {
            SmallVector_Type_4::push_back(tuple_types, Self::TypeForRepresentation(rep));
        }
        TupleType::Tuple(base_VectorOf_T_256_5c07f::<Type, 4, 96>(tuple_types), zone).base
    }

    #[inline]
    pub unsafe fn TypeConstant(kind: ConstantOp_Kind, mut value: ConstantOp_Storage) -> Type {
        match kind {
            constant_op_kind::kFloat32 => {
                if Float32::is_nan(value.float32()) {
                    return FloatType::<32>::NaN::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
                }
                if IsMinusZero(Float32::get_scalar(value.float32()) as f64) {
                    return FloatType::<32>::MinusZero::<{ FloatType::<32>::turboshaft_KIND_e2278 }>().base;
                }
                FloatType::<32>::Constant(Float32::get_scalar(value.float32())).base
            }
            constant_op_kind::kFloat64 => {
                if Float64::is_nan(value.float64()) {
                    return FloatType::<64>::NaN::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
                }
                if IsMinusZero(Float64::get_scalar(value.float64())) {
                    return FloatType::<64>::MinusZero::<{ FloatType::<64>::turboshaft_KIND_275ea }>().base;
                }
                FloatType::<64>::Constant_f64(Float64::get_scalar(value.float64())).base
            }
            constant_op_kind::kWord32 => WordType::<32>::Constant(value.integral as u32).base,
            constant_op_kind::kWord64 => WordType::<64>::Constant_usize(value.integral).base,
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
        let tuple = Type::AsTuple(input);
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
                    WordType::<32>::turboshaft_Any_a89b2().base
                }
            }
        } else {
            match kind {
                word_binop_op_kind::kAdd => Self::TypeWord64Add(&raw const left_type, &raw const right_type, zone),
                word_binop_op_kind::kSub => Self::TypeWord64Sub(&raw const left_type, &raw const right_type, zone),
                _ => {
                    // TODO(nicohartmann@): Support remaining {kind}s.
                    WordType::<64>::turboshaft_Any_2fdb6().base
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
        WordOperationTyper::<32>::Add(&raw const l, &raw const r, zone).base
    }

    #[inline]
    pub unsafe fn TypeWord32Sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        let l = Self::TruncateWord32Input(lhs, true, zone);
        let r = Self::TruncateWord32Input(rhs, true, zone);
        WordOperationTyper::<32>::Subtract(&raw const l, &raw const r, zone).base
    }

    #[inline]
    pub unsafe fn TypeWord64Add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kWord64) || !Self::InputIs(rhs, type_kind::kWord64) {
            return WordType::<64>::turboshaft_Any_2fdb6().base;
        }
        let l = Type::AsWord64(lhs);
        let r = Type::AsWord64(rhs);
        WordOperationTyper::<64>::Add_Word64Type_ref(l, r, zone).base
    }

    #[inline]
    pub unsafe fn TypeWord64Sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kWord64) || !Self::InputIs(rhs, type_kind::kWord64) {
            return WordType::<64>::turboshaft_Any_2fdb6().base;
        }
        let l = Type::AsWord64(lhs);
        let r = Type::AsWord64(rhs);
        WordOperationTyper::<64>::Subtract_Word64Type_ref(l, r, zone).base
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

    /// Float32 operations
    #[inline]
    pub unsafe fn TypeFloat32Add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        // Float32 operations
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Add(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Subtract(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Mul(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Multiply(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Div(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Divide(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Mod(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Modulus(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Min(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Min(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Max(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Max(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Power(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Power(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat32Atan2(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat32) || !Self::InputIs(rhs, type_kind::kFloat32) {
            return FloatType::<32>::turboshaft_Any_u32_8dcbf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat32(lhs);
        let r = Type::AsFloat32(rhs);
        FloatOperationTyper::<32>::Atan2(l, r, zone)
    }

    /// Float64 operations
    #[inline]
    pub unsafe fn TypeFloat64Add(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        // Float64 operations
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Add_Float64Type(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Sub(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Subtract_Float64Type(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Mul(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Multiply_Float64Type(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Div(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Divide_Float64Type_ref(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Mod(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Modulus_Float64Type(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Min(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Min_Float64Type(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Max(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Max_Float64Type(*l, *r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Power(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Power_Float64Type_ref(l, r, zone)
    }

    #[inline]
    pub unsafe fn TypeFloat64Atan2(lhs: *const Type, rhs: *const Type, zone: *mut Zone) -> Type {
        if Type::IsNone(lhs) || Type::IsNone(rhs) {
            return Type::None_();
        }
        if !Self::InputIs(lhs, type_kind::kFloat64) || !Self::InputIs(rhs, type_kind::kFloat64) {
            return FloatType::<64>::turboshaft_Any_u32_09bcf(kNaN | kMinusZero).base;
        }
        let l = Type::AsFloat64(lhs);
        let r = Type::AsFloat64(rhs);
        FloatOperationTyper::<64>::Atan2_Float64Type_ref(l, r, zone)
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
                        &WordType::<32>::turboshaft_Any_a89b2().base,
                        &WordType::<32>::Set_initializer_list_u32_ref(
                            initializer_list::<u32> {
                                __begin_: &[0u32, 1] as *const [u32; 2] as *const u32,
                                __size_: 2,
                            },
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
                        &WordType::<64>::turboshaft_Any_2fdb6().base,
                        &WordType::<32>::Set_initializer_list_u32_ref(
                            initializer_list::<u32> {
                                __begin_: &[0u32, 1] as *const [u32; 2] as *const u32,
                                __size_: 2,
                            },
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
        let value = WordOperationTyper::<32>::Add(&raw const l, &raw const r, zone);
        // We check for signed overflow and if the topmost bits of both opperands
        // are 0, we know that the result cannot overflow.
        if (0xC0000000 & WordType::<32>::turboshaft_unsigned_max_const_65ada(&raw const l)) == 0
            && (0xC0000000 & WordType::<32>::turboshaft_unsigned_max_const_65ada(&raw const r)) == 0
        {
            // Cannot overflow.
            return TupleType::Tuple_Type_ref(&raw const value.base, &WordType::<32>::Constant(0).base, zone).base;
        }
        // Special case for two constant inputs to figure out the overflow.
        if WordType::<32>::is_constant(&raw const l) && WordType::<32>::is_constant(&raw const r) {
            let msb_mask: u32 = 0x80000000;
            let l_msb = *__Cr_optional_15d95::<u32>::__Cr_op_deref_cb595(
                &mut WordType::<32>::turboshaft_try_get_constant_const_34f31(&raw const l),
            ) & msb_mask;
            let r_msb = *__Cr_optional_15d95::<u32>::__Cr_op_deref_cb595(
                &mut WordType::<32>::turboshaft_try_get_constant_const_34f31(&raw const r),
            ) & msb_mask;
            if l_msb != r_msb {
                // Different sign bits can never lead to an overflow.
                return TupleType::Tuple_Type_ref(&raw const value.base, &WordType::<32>::Constant(0).base, zone).base;
            }
            let value_msb = *__Cr_optional_15d95::<u32>::__Cr_op_deref_cb595(
                &mut WordType::<32>::turboshaft_try_get_constant_const_34f31(&raw const value),
            ) & msb_mask;
            let overflow = if value_msb == l_msb { 0i32 } else { 1i32 } as u32;
            return TupleType::Tuple_Type_ref(&raw const value.base, &WordType::<32>::Constant(overflow).base, zone)
                .base;
        }
        // Otherwise we accept some imprecision.
        TupleType::Tuple_Type_ref(
            &raw const value.base,
            &WordType::<32>::Set_initializer_list_u32_ref(
                initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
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
                return WordType::<32>::Set_initializer_list_u32_ref(
                    initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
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
                return WordType::<32>::Set_initializer_list_u32_ref(
                    initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            comparison_op_kind::kUnsignedLessThan => {
                return WordOperationTyper::<32>::UnsignedLessThan(&raw const l, &raw const r, zone).base;
            }
            comparison_op_kind::kUnsignedLessThanOrEqual => {
                return WordOperationTyper::<32>::UnsignedLessThanOrEqual(&raw const l, &raw const r, zone).base;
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
                return WordType::<32>::Set_initializer_list_u32_ref(
                    initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            comparison_op_kind::kUnsignedLessThan => {
                return WordOperationTyper::<64>::UnsignedLessThan_Word64Type_ref(
                    Type::AsWord64(lhs),
                    Type::AsWord64(rhs),
                    zone,
                )
                .base;
            }
            comparison_op_kind::kUnsignedLessThanOrEqual => {
                return WordOperationTyper::<64>::UnsignedLessThanOrEqual_Word64Type_ref(
                    Type::AsWord64(lhs),
                    Type::AsWord64(rhs),
                    zone,
                )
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
                return WordType::<32>::Set_initializer_list_u32_ref(
                    initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            comparison_op_kind::kSignedLessThan => {
                return FloatOperationTyper::<32>::LessThan(Type::AsFloat32(lhs), Type::AsFloat32(rhs), zone);
            }
            comparison_op_kind::kSignedLessThanOrEqual => {
                return FloatOperationTyper::<32>::LessThanOrEqual(Type::AsFloat32(lhs), Type::AsFloat32(rhs), zone);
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
                return WordType::<32>::Set_initializer_list_u32_ref(
                    initializer_list::<u32> { __begin_: &[0u32, 1] as *const [u32; 2] as *const u32, __size_: 2 },
                    zone,
                )
                .base;
            }
            comparison_op_kind::kSignedLessThan => {
                return FloatOperationTyper::<64>::LessThan_Float64Type_ref(
                    Type::AsFloat64(lhs),
                    Type::AsFloat64(rhs),
                    zone,
                );
            }
            comparison_op_kind::kSignedLessThanOrEqual => {
                return FloatOperationTyper::<64>::LessThanOrEqual_Float64Type_ref(
                    Type::AsFloat64(lhs),
                    Type::AsFloat64(rhs),
                    zone,
                );
            }
            comparison_op_kind::kUnsignedLessThan | comparison_op_kind::kUnsignedLessThanOrEqual => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ExtendWord32ToWord64(t: *const WordType<32>, zone: *mut Zone) -> WordType<64> {
        // We cannot infer much, but the lower bound of the word32 is also the lower
        // bound of the word64 type.
        if WordType::<32>::turboshaft_is_wrapping_const_0242d(t) {
            return WordType::<64>::turboshaft_Any_2fdb6();
        }
        WordType::<64>::Range_usize(WordType::<32>::turboshaft_unsigned_min_const_90cd1(t) as usize, usize::MAX, zone)
    }

    #[inline]
    pub unsafe fn TruncateWord32Input(
        input: *const Type,
        implicit_word64_narrowing: bool,
        zone: *mut Zone,
    ) -> WordType<32> {
        if Type::IsAny(input) {
            if Self::allow_invalid_inputs() {
                return WordType::<32>::turboshaft_Any_a89b2();
            }
        } else if Type::IsWord32(input) {
            return *Type::AsWord32(input);
        } else if Type::IsWord64(input) && implicit_word64_narrowing {
            // The input is implicitly converted to word32.
            let w64 = Type::AsWord64(input);
            if WordType::<64>::is_set(w64) {
                rt::local!(elements, SmallVector_u32_16);
                SmallVector_u32_16::ctor::<{ base_kInlineSize_d7631 }>(elements);
                let _elements = rt::guard(elements);
                let range_1 = WordType::<64>::set_elements::<usize>(w64);
                for e in rt::values(range_1.begin(), range_1.end()) {
                    SmallVector_u32_16::push_back(elements, e as u32);
                }
                return {
                    rt::temp!(t_1, SmallVector_u32_16);
                    SmallVector_u32_16::base_ctor_T_7725f::<{ base_kInlineSize_d7631 }>(t_1.p(), elements);
                    WordOperationTyper::<32>::FromElements(t_1.live(), zone)
                };
            }
            if WordType::<64>::turboshaft_is_any_const_28c95(w64)
                || WordType::<64>::turboshaft_is_wrapping_const_7711f(w64)
            {
                return WordType::<32>::turboshaft_Any_a89b2();
            }
            if WordType::<64>::range_to::<usize>(w64) <= u32::MAX as usize {
                return WordType::<32>::Range(
                    WordType::<64>::range_from::<usize>(w64) as u32,
                    WordType::<64>::range_to::<usize>(w64) as u32,
                    zone,
                );
            }
            // TODO(nicohartmann@): Might compute a more precise range here.
            return WordType::<32>::turboshaft_Any_a89b2();
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            V8_Fatal(
                c"Missing proper type for TruncateWord32Input. Type is: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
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
    pub type_getter_: __Cr_function_8eaa9<*mut OpIndex, Type>,
    pub type_refiner_: __Cr_function_fn_99a6c,
}

impl rt::Destroy for Typer_BranchRefinements {
    #[inline(always)]
    unsafe fn destroy(this: *mut Typer_BranchRefinements) { Typer_BranchRefinements::dtor(this) }
}

impl Typer_BranchRefinements {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_99a6c::__Cr_dtor_e91d8(&raw mut (*this).type_refiner_);
        __Cr_function_8eaa9::<*mut OpIndex, Type>::__Cr_dtor_330ec(&raw mut (*this).type_getter_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        type_getter: *mut __Cr_function_8eaa9<*mut OpIndex, Type>,
        type_refiner: *mut __Cr_function_fn_99a6c,
    ) {
        (*this).type_getter_ = __Cr_function_8eaa9::<*mut OpIndex, Type>::__Cr_new_function_fn_ref_ced01(type_getter);
        (*this).type_refiner_ = __Cr_function_fn_99a6c::__Cr_new_function_fn_ref_91421(type_refiner);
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
            return WordType::<64>::Intersect_Word64Type_ref(
                Type::AsWord64(type_),
                &Typer::ExtendWord32ToWord64(Type::AsWord32(refinement), zone),
                type_resolution_mode::kOverApproximate,
                zone,
            );
        }
        // We limit the values of {type} to those in {refinement}.
        WordType::<32>::Intersect(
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
        rt::local!(s, stringstream);
        stringstream::ctor(s);
        let _s = rt::guard(s);
        op_shl((s as *mut u8).add(16) as *mut ostream, expected);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            V8_Fatal(
                c"Missing proper type (%s). Type is: %s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        stringstream::str__const(t_1.p(), s);
                        t_1.live()
                    }),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        Type::ToString(t_2.p(), input);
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
