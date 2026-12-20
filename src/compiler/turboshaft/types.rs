// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/types.cc, src/compiler/turboshaft/types.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::nextafter;
use crate::lib::__algorithm::unique::{unique_f32_ptr, unique_f64_ptr, unique_u32_ptr, unique_usize_ptr};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_f178b;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_BigO, vector_ElementOfImplCorpusType, vector_f32, vector_f64};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec, hex};
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::container_utils::{
    base_sort_T_128_7d6e7, base_sort_T_128_7dbc3, sort_SmallVector_f32_16, sort_SmallVector_f64_16, vector_append,
};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_d7631, base_kInlineSize_ff5f3};
use crate::src::base::vector::{
    VectorOf_265, base_VectorOf_T_256_0bc23, base_VectorOf_T_256_63da7, base_Vector_02473, base_Vector_d161b,
};
use crate::src::common::globals::allocation_type;
use crate::src::compiler::turboshaft::type_parser::TypeParser;
use crate::src::copies::lib::__utility::pair::{op_eq_f32_f32_f32_f32, op_eq_f64_f64_f64_f64};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::IsMinusZero;
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftType, TurboshaftWord32RangeType,
    TurboshaftWord32SetType, TurboshaftWord64RangeType, TurboshaftWord64SetType,
};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use rt::offset_of;

pub unsafe fn uint64_to_high_low(value: usize) -> pair<u32, u32> {
    pair::<u32, u32>::__Cr_new_T_T_155_a811d((value >> 32) as u32, value as u32)
}

impl Type {
    /// Comparison
    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if *(*this).kind_() != *(*other).kind_() {
            return false;
        }
        match *(*this).kind_() {
            type_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            type_kind::kNone => return true,
            type_kind::kWord32 => return WordType::<32>::Equals(Self::AsWord32(this), Self::AsWord32(other)),
            type_kind::kWord64 => {
                return WordType::<64>::Equals_Word64Type_ref(Self::AsWord64(this), Self::AsWord64(other));
            }
            type_kind::kFloat32 => return FloatType::<32>::Equals(Self::AsFloat32(this), Self::AsFloat32(other)),
            type_kind::kFloat64 => {
                return FloatType::<64>::Equals_Float64Type_ref(Self::AsFloat64(this), Self::AsFloat64(other));
            }
            type_kind::kTuple => return TupleType::Equals(Self::AsTuple(this), Self::AsTuple(other)),
            type_kind::kAny => return true,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Self) -> bool {
        if Self::IsAny(other) || Self::IsNone(this) {
            return true;
        }
        if *(*this).kind_() != *(*other).kind_() {
            return false;
        }
        match *(*this).kind_() {
            type_kind::kInvalid | type_kind::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            type_kind::kWord32 => return WordType::<32>::IsSubtypeOf(Self::AsWord32(this), Self::AsWord32(other)),
            type_kind::kWord64 => {
                return WordType::<64>::IsSubtypeOf_Word64Type_ref(Self::AsWord64(this), Self::AsWord64(other));
            }
            type_kind::kFloat32 => return FloatType::<32>::IsSubtypeOf(Self::AsFloat32(this), Self::AsFloat32(other)),
            type_kind::kFloat64 => {
                return FloatType::<64>::IsSubtypeOf_Float64Type_ref(Self::AsFloat64(this), Self::AsFloat64(other));
            }
            type_kind::kTuple => return TupleType::IsSubtypeOf(Self::AsTuple(this), Self::AsTuple(other)),
            type_kind::kAny => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Printing
    pub unsafe fn PrintTo(this: *const Self, stream: *mut ostream) {
        match *(*this).kind_() {
            type_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            type_kind::kNone => {
                op_shl_char_traits_i8_i8_ptr(stream, c"None".as_ptr());
            }
            type_kind::kWord32 => {
                WordType::<32>::turboshaft_PrintTo_ostream_ref_const_77fad(Self::AsWord32(this), stream);
            }
            type_kind::kWord64 => {
                WordType::<64>::turboshaft_PrintTo_ostream_ref_const_13ee6(Self::AsWord64(this), stream);
            }
            type_kind::kFloat32 => {
                FloatType::<32>::turboshaft_PrintTo_ostream_ref_const_8ef02(Self::AsFloat32(this), stream);
            }
            type_kind::kFloat64 => {
                FloatType::<64>::turboshaft_PrintTo_ostream_ref_const_f495f(Self::AsFloat64(this), stream);
            }
            type_kind::kTuple => {
                TupleType::PrintTo(Self::AsTuple(this), stream);
            }
            type_kind::kAny => {
                op_shl_char_traits_i8_i8_ptr(stream, c"Any".as_ptr());
            }
            _ => {}
        }
    }

    pub unsafe fn Print(this: *const Self) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        Self::PrintTo(this, os as *mut ostream);
        op_shl_char_traits_i8(os as *mut ostream, b'\n' as i8);
    }

    /// Other functions
    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        if Self::IsAny(lhs) || Self::IsAny(rhs) {
            return Self::Any();
        }
        if Self::IsNone(lhs) {
            return *rhs;
        }
        if Self::IsNone(rhs) {
            return *lhs;
        }
        // TODO(nicohartmann@): We might use more precise types here but currently
        // there is not much benefit in that.
        if Self::kind(lhs) != Self::kind(rhs) {
            return Self::Any();
        }
        match Self::kind(lhs) {
            type_kind::kInvalid | type_kind::kNone | type_kind::kAny => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            type_kind::kWord32 => {
                return WordType::<32>::LeastUpperBound(Self::AsWord32(lhs), Self::AsWord32(rhs), zone).base;
            }
            type_kind::kWord64 => {
                return WordType::<64>::LeastUpperBound_Word64Type_ref(Self::AsWord64(lhs), Self::AsWord64(rhs), zone)
                    .base;
            }
            type_kind::kFloat32 => {
                return FloatType::<32>::LeastUpperBound(Self::AsFloat32(lhs), Self::AsFloat32(rhs), zone).base;
            }
            type_kind::kFloat64 => {
                return FloatType::<64>::LeastUpperBound_Float64Type_ref(
                    Self::AsFloat64(lhs),
                    Self::AsFloat64(rhs),
                    zone,
                )
                .base;
            }
            type_kind::kTuple => return TupleType::LeastUpperBound(Self::AsTuple(lhs), Self::AsTuple(rhs), zone),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ParseFromString(
        str_: *const basic_string_view<i8, char_traits_i8>,
        zone: *mut Zone,
    ) -> __Cr_optional_15d95<Self> {
        let mut parser = TypeParser::new(*str_, zone);
        TypeParser::Parse(&raw mut parser)
    }

    pub unsafe fn AllocateOnHeap(this: *const Self, factory: *mut Factory) -> Handle<TurboshaftType> {
        match *(*this).kind_() {
            type_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            type_kind::kNone => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            type_kind::kWord32 => {
                return WordType::<32>::turboshaft_AllocateOnHeap_Factory_ptr_const_2b882(Self::AsWord32(this), factory);
            }
            type_kind::kWord64 => {
                return WordType::<64>::turboshaft_AllocateOnHeap_Factory_ptr_const_b718f(Self::AsWord64(this), factory);
            }
            type_kind::kFloat32 => {
                return FloatType::<32>::turboshaft_AllocateOnHeap_Factory_ptr_const_a5985(
                    Self::AsFloat32(this),
                    factory,
                );
            }
            type_kind::kFloat64 => {
                return FloatType::<64>::turboshaft_AllocateOnHeap_Factory_ptr_const_ddd1c(
                    Self::AsFloat64(this),
                    factory,
                );
            }
            type_kind::kTuple => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            type_kind::kAny => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl WordType<32> {
    /// Misc
    pub unsafe fn Contains(this: *const Self, value: u32) -> bool {
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                if Self::turboshaft_is_wrapping_const_0242d(this) {
                    return Self::range_to::<u32>(this) >= value || Self::range_from::<u32>(this) <= value;
                }
                return Self::range_from::<u32>(this) <= value && value <= Self::range_to::<u32>(this);
            }
            word_type_sub_kind::kSet => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element::<u32>(this, i) == value {
                        return true;
                    }
                }
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                return (Self::range_from::<u32>(this) == Self::range_from::<u32>(other)
                    && Self::range_to::<u32>(this) == Self::range_to::<u32>(other))
                    || (Self::turboshaft_is_any_const_cd05c(this) && Self::turboshaft_is_any_const_cd05c(other));
            }
            word_type_sub_kind::kSet => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element::<u32>(this, i) != Self::set_element::<u32>(other, i) {
                        return false;
                    }
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Self) -> bool {
        if Self::turboshaft_is_any_const_cd05c(other) {
            return true;
        }
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                if Self::is_set(other) {
                    return false;
                }
                if Self::turboshaft_is_wrapping_const_0242d(this) == Self::turboshaft_is_wrapping_const_0242d(other) {
                    return Self::range_from::<u32>(this) >= Self::range_from::<u32>(other)
                        && Self::range_to::<u32>(this) <= Self::range_to::<u32>(other);
                }
                return !Self::turboshaft_is_wrapping_const_0242d(this)
                    && (Self::range_to::<u32>(this) <= Self::range_to::<u32>(other)
                        || Self::range_from::<u32>(this) >= Self::range_from::<u32>(other));
            }
            word_type_sub_kind::kSet => {
                if Self::is_set(other) && Self::set_size(this) > Self::set_size(other) {
                    return false;
                }
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if !Self::Contains(other, Self::set_element::<u32>(this, i)) {
                        return false;
                    }
                    i += 1;
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        if Self::is_set(lhs) {
            if !Self::is_set(rhs) {
                if Self::set_size(lhs) == 1 {
                    let e = Self::set_element::<u32>(lhs, 0);
                    if Self::turboshaft_is_wrapping_const_0242d(rhs) {
                        // If {rhs} already contains e, {rhs} is the upper bound.
                        if e <= Self::range_to::<u32>(rhs) || Self::range_from::<u32>(rhs) <= e {
                            return *rhs;
                        }
                        return if e.wrapping_sub(Self::range_to::<u32>(rhs))
                            < Self::range_from::<u32>(rhs).wrapping_sub(e)
                        {
                            Self::Range(Self::range_from::<u32>(rhs), e, zone)
                        } else {
                            Self::Range(e, Self::range_to::<u32>(rhs), zone)
                        };
                    }
                    return Self::Range(e.min(Self::range_from::<u32>(rhs)), e.max(Self::range_to::<u32>(rhs)), zone);
                }
                // TODO(nicohartmann@): A wrapping range may be a better fit in some
                // cases.
                return LeastUpperBoundFromRanges_32_u32(
                    Self::turboshaft_unsigned_min_const_90cd1(lhs),
                    Self::turboshaft_unsigned_max_const_65ada(lhs),
                    Self::range_from::<u32>(rhs),
                    Self::range_to::<u32>(rhs),
                    zone,
                );
            }
            // Both sides are sets. We try to construct the combined set.
            rt::local!(result_elements, base_SmallVector_fb147<u32, 16>);
            <base_SmallVector_fb147<u32, 16>>::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            vector_append::<u32>(result_elements, Self::set_elements::<u32>(lhs));
            vector_append::<u32>(result_elements, Self::set_elements::<u32>(rhs));
            base_sort_T_128_7d6e7::<16>(result_elements);
            let it = unique_u32_ptr(
                <base_SmallVector_fb147<u32, 16>>::begin(result_elements),
                <base_SmallVector_fb147<u32, 16>>::end(result_elements),
            );
            <base_SmallVector_fb147<u32, 16>>::base_pop_back_usize_7af63(
                result_elements,
                __Cr_distance_T_T_73_f178b::<u32>(it, <base_SmallVector_fb147<u32, 16>>::end(result_elements)) as usize,
            );
            if <base_SmallVector_fb147<u32, 16>>::size(result_elements) <= turboshaft_kMaxSetSize_e2510 as usize {
                return Self::turboshaft_Set_T_Zone_ptr_375_bf3e7::<16>(result_elements, zone);
            }
            // We have to construct a range instead.
            // TODO(nicohartmann@): A wrapping range may be a better fit in some cases.
            return Self::Range(
                *<base_SmallVector_fb147<u32, 16>>::front(result_elements),
                *<base_SmallVector_fb147<u32, 16>>::back(result_elements),
                zone,
            );
        } else if Self::is_set(rhs) {
            return Self::LeastUpperBound(rhs, lhs, zone);
        }
        // Both sides are ranges.
        LeastUpperBoundFromRanges_32_u32(
            Self::range_from::<u32>(lhs),
            Self::range_to::<u32>(lhs),
            Self::range_from::<u32>(rhs),
            Self::range_to::<u32>(rhs),
            zone,
        )
    }

    pub unsafe fn Intersect(
        lhs: *const Self,
        rhs: *const Self,
        resolution_mode: Type_ResolutionMode,
        zone: *mut Zone,
    ) -> Type {
        if Self::turboshaft_is_any_const_cd05c(lhs) {
            return (*rhs).base;
        }
        if Self::turboshaft_is_any_const_cd05c(rhs) {
            return (*lhs).base;
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::local!(result_elements, base_SmallVector_fb147<u32, 16>);
            <base_SmallVector_fb147<u32, 16>>::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element::<u32>(x, i);
                if Self::Contains(y, element) {
                    <base_SmallVector_fb147<u32, 16>>::base_push_back_T_935c9(result_elements, element);
                }
                i += 1;
            }
            if <base_SmallVector_fb147<u32, 16>>::empty(result_elements) {
                return Type::None_();
            }
            return Self::turboshaft_Set_T_Zone_ptr_375_bf3e7::<16>(result_elements, zone).base;
        }
        let lhs_wrapping = Self::turboshaft_is_wrapping_const_0242d(lhs);
        if !lhs_wrapping && !Self::turboshaft_is_wrapping_const_0242d(rhs) {
            let result_from = Self::range_from::<u32>(lhs).max(Self::range_from::<u32>(rhs));
            let result_to = Self::range_to::<u32>(lhs).min(Self::range_to::<u32>(rhs));
            return if result_to < result_from {
                Type::None_()
            } else {
                Self::Range(result_from, result_to, zone).base
            };
        }
        if lhs_wrapping && Self::turboshaft_is_wrapping_const_0242d(rhs) {
            // Intersection of wrapping ranges:
            // Case 1:
            // lhs: |-------|         |-------------|
            //           lhs_to    lhs_from
            //
            // rhs: |------------|         |--------|
            //                rhs_to    rhs_from
            //
            // res: |-------|              |--------|
            if Self::range_to::<u32>(lhs) < Self::range_from::<u32>(rhs)
                && Self::range_to::<u32>(rhs) < Self::range_from::<u32>(lhs)
            {
                let result_from = Self::range_from::<u32>(lhs).max(Self::range_from::<u32>(rhs));
                let result_to = Self::range_to::<u32>(lhs).min(Self::range_to::<u32>(rhs));
                let result = Self::Range(result_from, result_to, zone);
                // The result might be optimized to be a Set instead of Range, if it has
                // only a few elements. But if it's Range, then it's a wrapping range.
                return result.base;
            }
            // Case 2:
            // lhs: |-------------|         |-------|
            //                 lhs_to    lhs_from
            //
            // rhs: |----|      |-------------------|
            //        rhs_to rhs_from
            //
            // res: |----|      |-|         |-------|
            // (not reprensentable as a wrapped range)
            //
            // Case 3:
            // lhs: |----|         |----------------|
            //        lhs_to    lhs_from
            //
            // rhs: |------------------|      |-----|
            //                      rhs_to rhs_from
            //
            // res: |----|         |---|      |-----|
            // (not reprensentable as a wrapped range)

            match resolution_mode {
                type_resolution_mode::kPreciseOrInvalid => return Type::Invalid(),
                type_resolution_mode::kOverApproximate => {
                    // Both lhs and rhs are valid overapproximations. Pick the smaller one.
                    let lhs_size: u32 = u32::MAX
                        .wrapping_sub(Self::range_from::<u32>(lhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to::<u32>(lhs).wrapping_add(1));
                    let rhs_size: u32 = u32::MAX
                        .wrapping_sub(Self::range_from::<u32>(rhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to::<u32>(rhs).wrapping_add(1));
                    if lhs_size < rhs_size {
                        return (*lhs).base;
                    }
                    if rhs_size < lhs_size {
                        return (*rhs).base;
                    }
                    return (*if Self::range_from::<u32>(lhs) <= Self::range_from::<u32>(rhs) { lhs } else { rhs })
                        .base;
                }
                type_resolution_mode::kGreatestLowerBound => {
                    // The wrapping part [0, min(to1, to2)] U [max(from1, from2), max] is a
                    // valid maximal representable lower bound (under-approximation).
                    return Self::Range(
                        Self::range_from::<u32>(lhs).max(Self::range_from::<u32>(rhs)),
                        Self::range_to::<u32>(lhs).min(Self::range_to::<u32>(rhs)),
                        zone,
                    )
                    .base;
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let x: *const Self = if lhs_wrapping { lhs } else { rhs };
        let y: *const Self = if lhs_wrapping { rhs } else { lhs };
        let subrange_low = Self::Intersect(
            y,
            &Self::Range(0, Self::range_to::<u32>(x), zone),
            type_resolution_mode::kPreciseOrInvalid,
            zone,
        );
        let subrange_high = Self::Intersect(
            y,
            &Self::Range(Self::range_from::<u32>(x), u32::MAX, zone),
            type_resolution_mode::kPreciseOrInvalid,
            zone,
        );
        if Type::IsNone(&raw const subrange_low) {
            return subrange_high;
        }
        if Type::IsNone(&raw const subrange_high) {
            return subrange_low;
        }
        let mut s_l = *Type::AsWord_32(&raw const subrange_low);
        let mut s_h = *Type::AsWord_32(&raw const subrange_high);
        match resolution_mode {
            type_resolution_mode::kPreciseOrInvalid => return Type::Invalid(),
            type_resolution_mode::kOverApproximate => {
                return Self::LeastUpperBound(&raw const s_l, &raw const s_h, zone).base;
            }
            type_resolution_mode::kGreatestLowerBound => {
                return (*if Self::turboshaft_unsigned_max_const_65ada(&raw const s_l)
                    .wrapping_sub(Self::turboshaft_unsigned_min_const_90cd1(&raw const s_l))
                    < Self::turboshaft_unsigned_max_const_65ada(&raw const s_h)
                        .wrapping_sub(Self::turboshaft_unsigned_min_const_90cd1(&raw const s_h))
                {
                    &raw mut s_h
                } else {
                    &raw mut s_l
                })
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn turboshaft_PrintTo_ostream_ref_const_77fad(this: *const Self, stream: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(stream, c"Word32".as_ptr());
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::__Cr_op_shl_fn_912af(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    ostream::__Cr_op_shl_fn_912af(
                                        op_shl_char_traits_i8_i8_ptr(stream, c"[0x".as_ptr()),
                                        Some(hex),
                                    ),
                                    Self::range_from::<u32>(this),
                                ),
                                c", 0x".as_ptr(),
                            ),
                            Self::range_to::<u32>(this),
                        ),
                        Some(dec),
                    ),
                    c"]".as_ptr(),
                );
            }
            word_type_sub_kind::kSet => {
                ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(stream, c"{".as_ptr()), Some(hex));
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, if i == 0 { c"0x".as_ptr() } else { c", 0x".as_ptr() });
                    ostream::op_shl_u32(stream, Self::set_element::<u32>(this, i));
                    i += 1;
                }
                op_shl_char_traits_i8_i8_ptr(ostream::__Cr_op_shl_fn_912af(stream, Some(dec)), c"}".as_ptr());
            }
            _ => {}
        }
    }

    pub unsafe fn turboshaft_AllocateOnHeap_Factory_ptr_const_2b882(
        this: *const Self,
        factory: *mut Factory,
    ) -> Handle<TurboshaftType> {
        if Self::is_range(this) {
            Handle::<TurboshaftType>::new_T_172::<TurboshaftWord32RangeType>(Factory::NewTurboshaftWord32RangeType(
                factory,
                Self::range_from::<u32>(this),
                Self::range_to::<u32>(this),
                allocation_type::kYoung,
            ))
        } else {
            let result =
                Factory::NewTurboshaftWord32SetType(factory, Self::set_size(this) as u32, allocation_type::kYoung);
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                TurboshaftWord32SetType::set_elements(
                    result.internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    Self::set_element::<u32>(this, i),
                );
                i += 1;
            }
            Handle::<TurboshaftType>::new_T_172::<TurboshaftWord32SetType>(result)
        }
    }

    /// Constructors
    #[inline]
    pub unsafe fn turboshaft_Any_a89b2() -> Self { Self::Range(0, u32::MAX, std::ptr::null_mut::<Zone>()) }

    #[inline]
    pub unsafe fn Range(from: u32, to: u32, zone: *mut Zone) -> Self {
        // Normalize ranges smaller than {kMaxSetSize} to sets.
        if to >= from {
            // (to - from + 1) <= kMaxSetSize
            if to.wrapping_sub(from) <= (turboshaft_kMaxSetSize_e2510 - 1) as u32 {
                // Normalizing non-wrapping ranges to a Set.
                rt::local!(elements, base_SmallVector_fb147<u32, 8>);
                <base_SmallVector_fb147<u32, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(elements);
                let _elements = rt::guard(elements);
                for i in from..to {
                    <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(elements, i);
                }
                <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(elements, to);
                return Self::turboshaft_Set_T_Zone_ptr_375_bf3e7::<8>(elements, zone);
            }
        } else {
            // (max - from + 1) + (to + 1) <= kMaxSetSize
            if u32::MAX.wrapping_sub(from).wrapping_add(to) <= (turboshaft_kMaxSetSize_e2510 - 2) as u32 {
                // Normalizing wrapping ranges to a Set.
                rt::local!(elements, base_SmallVector_fb147<u32, 8>);
                <base_SmallVector_fb147<u32, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(elements);
                let _elements_2 = rt::guard(elements);
                for i in from..u32::MAX {
                    <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(elements, i);
                }
                <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(elements, u32::MAX);
                for i in 0..to {
                    <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(elements, i);
                }
                <base_SmallVector_fb147<u32, 8>>::base_push_back_T_935c9(elements, to);
                base_sort_T_128_7d6e7::<8>(elements);
                return Self::turboshaft_Set_T_Zone_ptr_375_bf3e7::<8>(elements, zone);
            }
        }
        {
            let mut t_2 = rt::room!(Payload_Range<u32>);
            {
                rt::local!(v_1, Self);
                t_2 = Payload_Range::<u32> { min: from, max: to };
                Self::ctor::<Payload_Range<u32>, { Self::turboshaft_KIND_79325 }>(
                    v_1,
                    word_type_sub_kind::kRange,
                    0,
                    &raw const t_2,
                );
                *v_1
            }
        }
    }

    #[inline]
    pub unsafe fn Set(elements: *const vector_BigO, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_u32(base_VectorOf_T_256_0bc23::<u32>(elements), zone)
    }

    #[inline]
    pub unsafe fn Set_initializer_list_u32_ref(elements: initializer_list<u32>, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_u32(VectorOf_265::<u32>(elements), zone)
    }

    #[inline]
    pub unsafe fn Set_Vector_const_u32(elements: base_Vector_d161b<u32>, zone: *mut Zone) -> Self {
        if elements.size() <= turboshaft_kMaxInlineSetSize_02b89 as usize {
            // Use inline storage.
            let mut p = rt::room!(Payload_InlineSet<u32>);
            p.elements[0] = *elements.op_index(0);
            if elements.size() > 1 {
                p.elements[1] = *elements.op_index(1);
            }
            {
                rt::local!(v_1, Self);
                Self::ctor::<Payload_InlineSet<u32>, { Self::turboshaft_KIND_79325 }>(
                    v_1,
                    word_type_sub_kind::kSet,
                    elements.size() as u8,
                    &raw const p,
                );
                *v_1
            }
        } else {
            let mut p = rt::room!(Payload_OutlineSet<u32>);
            p.array = Zone::internal_AllocateArray_usize_115_76b27::<u32>(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.op_index(i);
            }
            {
                rt::local!(v_2, Self);
                Self::ctor::<Payload_OutlineSet<u32>, { Self::turboshaft_KIND_79325 }>(
                    v_2,
                    word_type_sub_kind::kSet,
                    elements.size() as u8,
                    &raw const p,
                );
                *v_2
            }
        }
    }

    #[inline]
    pub unsafe fn Constant(constant: u32) -> Self {
        Self::Set_initializer_list_u32_ref(
            initializer_list::<u32> { __begin_: &[constant] as *const [u32; 1] as *const u32, __size_: 1 },
            std::ptr::null_mut::<Zone>(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_is_any_const_cd05c(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_to::<u32>(this).wrapping_add(1) == Self::range_from::<u32>(this)
    }

    #[inline]
    pub unsafe fn turboshaft_is_wrapping_const_0242d(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_from::<u32>(this) > Self::range_to::<u32>(this)
    }

    #[inline]
    pub unsafe fn turboshaft_try_get_constant_const_34f31(this: *const Self) -> __Cr_optional_15d95<u32> {
        if !Self::is_constant(this) {
            return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
        }
        __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(Self::set_element::<u32>(this, 0))
    }

    #[inline]
    pub unsafe fn is_constant_u32(this: *const Self, value: u32) -> bool {
        let mut c = Self::turboshaft_try_get_constant_const_34f31(this);
        if c.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut c) == value;
        }
        false
    }

    #[inline]
    pub unsafe fn turboshaft_unsigned_min_const_90cd1(this: *const Self) -> u32 {
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                return if Self::turboshaft_is_wrapping_const_0242d(this) { 0 } else { Self::range_from::<u32>(this) };
            }
            word_type_sub_kind::kSet => return Self::set_element::<u32>(this, 0),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_unsigned_max_const_65ada(this: *const Self) -> u32 {
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                return if Self::turboshaft_is_wrapping_const_0242d(this) {
                    u32::MAX
                } else {
                    Self::range_to::<u32>(this)
                };
            }
            word_type_sub_kind::kSet => return Self::set_element::<u32>(this, Self::set_size(this).wrapping_sub(1)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub const turboshaft_KIND_79325: Type_Kind = type_kind::kWord32;
}

impl WordType<64> {
    pub unsafe fn Contains_usize(this: *const Self, value: usize) -> bool {
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                if Self::turboshaft_is_wrapping_const_7711f(this) {
                    return Self::range_to::<usize>(this) >= value || Self::range_from::<usize>(this) <= value;
                }
                return Self::range_from::<usize>(this) <= value && value <= Self::range_to::<usize>(this);
            }
            word_type_sub_kind::kSet => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element::<usize>(this, i) == value {
                        return true;
                    }
                }
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Equals_Word64Type_ref(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                return (Self::range_from::<usize>(this) == Self::range_from::<usize>(other)
                    && Self::range_to::<usize>(this) == Self::range_to::<usize>(other))
                    || (Self::turboshaft_is_any_const_28c95(this) && Self::turboshaft_is_any_const_28c95(other));
            }
            word_type_sub_kind::kSet => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element::<usize>(this, i) != Self::set_element::<usize>(other, i) {
                        return false;
                    }
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn IsSubtypeOf_Word64Type_ref(this: *const Self, other: *const Self) -> bool {
        if Self::turboshaft_is_any_const_28c95(other) {
            return true;
        }
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                if Self::is_set(other) {
                    return false;
                }
                if Self::turboshaft_is_wrapping_const_7711f(this) == Self::turboshaft_is_wrapping_const_7711f(other) {
                    return Self::range_from::<usize>(this) >= Self::range_from::<usize>(other)
                        && Self::range_to::<usize>(this) <= Self::range_to::<usize>(other);
                }
                return !Self::turboshaft_is_wrapping_const_7711f(this)
                    && (Self::range_to::<usize>(this) <= Self::range_to::<usize>(other)
                        || Self::range_from::<usize>(this) >= Self::range_from::<usize>(other));
            }
            word_type_sub_kind::kSet => {
                if Self::is_set(other) && Self::set_size(this) > Self::set_size(other) {
                    return false;
                }
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if !Self::Contains_usize(other, Self::set_element::<usize>(this, i)) {
                        return false;
                    }
                    i += 1;
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LeastUpperBound_Word64Type_ref(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        if Self::is_set(lhs) {
            if !Self::is_set(rhs) {
                if Self::set_size(lhs) == 1 {
                    let e = Self::set_element::<usize>(lhs, 0);
                    if Self::turboshaft_is_wrapping_const_7711f(rhs) {
                        // If {rhs} already contains e, {rhs} is the upper bound.
                        if e <= Self::range_to::<usize>(rhs) || Self::range_from::<usize>(rhs) <= e {
                            return *rhs;
                        }
                        return if e.wrapping_sub(Self::range_to::<usize>(rhs))
                            < Self::range_from::<usize>(rhs).wrapping_sub(e)
                        {
                            Self::Range_usize(Self::range_from::<usize>(rhs), e, zone)
                        } else {
                            Self::Range_usize(e, Self::range_to::<usize>(rhs), zone)
                        };
                    }
                    return Self::Range_usize(
                        e.min(Self::range_from::<usize>(rhs)),
                        e.max(Self::range_to::<usize>(rhs)),
                        zone,
                    );
                }
                // TODO(nicohartmann@): A wrapping range may be a better fit in some
                // cases.
                return LeastUpperBoundFromRanges_64_usize(
                    Self::turboshaft_unsigned_min_const_22619(lhs),
                    Self::turboshaft_unsigned_max_const_214a0(lhs),
                    Self::range_from::<usize>(rhs),
                    Self::range_to::<usize>(rhs),
                    zone,
                );
            }
            // Both sides are sets. We try to construct the combined set.
            rt::local!(result_elements, base_SmallVector_fb147<usize, 16>);
            <base_SmallVector_fb147<usize, 16>>::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            vector_append::<usize>(result_elements, Self::set_elements::<usize>(lhs));
            vector_append::<usize>(result_elements, Self::set_elements::<usize>(rhs));
            base_sort_T_128_7dbc3::<16>(result_elements);
            let it = unique_usize_ptr(
                <base_SmallVector_fb147<usize, 16>>::begin(result_elements),
                <base_SmallVector_fb147<usize, 16>>::end(result_elements),
            );
            <base_SmallVector_fb147<usize, 16>>::base_pop_back_usize_7af63(
                result_elements,
                __Cr_distance_T_T_73_f178b::<usize>(it, <base_SmallVector_fb147<usize, 16>>::end(result_elements))
                    as usize,
            );
            if <base_SmallVector_fb147<usize, 16>>::size(result_elements) <= turboshaft_kMaxSetSize_e2510 as usize {
                return Self::turboshaft_Set_T_Zone_ptr_375_f9aa7::<16>(result_elements, zone);
            }
            // We have to construct a range instead.
            // TODO(nicohartmann@): A wrapping range may be a better fit in some cases.
            return Self::Range_usize(
                *<base_SmallVector_fb147<usize, 16>>::front(result_elements),
                *<base_SmallVector_fb147<usize, 16>>::back(result_elements),
                zone,
            );
        } else if Self::is_set(rhs) {
            return Self::LeastUpperBound_Word64Type_ref(rhs, lhs, zone);
        }
        // Both sides are ranges.
        LeastUpperBoundFromRanges_64_usize(
            Self::range_from::<usize>(lhs),
            Self::range_to::<usize>(lhs),
            Self::range_from::<usize>(rhs),
            Self::range_to::<usize>(rhs),
            zone,
        )
    }

    pub unsafe fn Intersect_Word64Type_ref(
        lhs: *const Self,
        rhs: *const Self,
        resolution_mode: Type_ResolutionMode,
        zone: *mut Zone,
    ) -> Type {
        if Self::turboshaft_is_any_const_28c95(lhs) {
            return (*rhs).base;
        }
        if Self::turboshaft_is_any_const_28c95(rhs) {
            return (*lhs).base;
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::local!(result_elements, base_SmallVector_fb147<usize, 16>);
            <base_SmallVector_fb147<usize, 16>>::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element::<usize>(x, i);
                if Self::Contains_usize(y, element) {
                    <base_SmallVector_fb147<usize, 16>>::base_push_back_T_935c9(result_elements, element);
                }
                i += 1;
            }
            if <base_SmallVector_fb147<usize, 16>>::empty(result_elements) {
                return Type::None_();
            }
            return Self::turboshaft_Set_T_Zone_ptr_375_f9aa7::<16>(result_elements, zone).base;
        }
        let lhs_wrapping = Self::turboshaft_is_wrapping_const_7711f(lhs);
        if !lhs_wrapping && !Self::turboshaft_is_wrapping_const_7711f(rhs) {
            let result_from = Self::range_from::<usize>(lhs).max(Self::range_from::<usize>(rhs));
            let result_to = Self::range_to::<usize>(lhs).min(Self::range_to::<usize>(rhs));
            return if result_to < result_from {
                Type::None_()
            } else {
                Self::Range_usize(result_from, result_to, zone).base
            };
        }
        if lhs_wrapping && Self::turboshaft_is_wrapping_const_7711f(rhs) {
            // Intersection of wrapping ranges:
            // Case 1:
            // lhs: |-------|         |-------------|
            //           lhs_to    lhs_from
            //
            // rhs: |------------|         |--------|
            //                rhs_to    rhs_from
            //
            // res: |-------|              |--------|
            if Self::range_to::<usize>(lhs) < Self::range_from::<usize>(rhs)
                && Self::range_to::<usize>(rhs) < Self::range_from::<usize>(lhs)
            {
                let result_from = Self::range_from::<usize>(lhs).max(Self::range_from::<usize>(rhs));
                let result_to = Self::range_to::<usize>(lhs).min(Self::range_to::<usize>(rhs));
                let result = Self::Range_usize(result_from, result_to, zone);
                // The result might be optimized to be a Set instead of Range, if it has
                // only a few elements. But if it's Range, then it's a wrapping range.
                return result.base;
            }
            // Case 2:
            // lhs: |-------------|         |-------|
            //                 lhs_to    lhs_from
            //
            // rhs: |----|      |-------------------|
            //        rhs_to rhs_from
            //
            // res: |----|      |-|         |-------|
            // (not reprensentable as a wrapped range)
            //
            // Case 3:
            // lhs: |----|         |----------------|
            //        lhs_to    lhs_from
            //
            // rhs: |------------------|      |-----|
            //                      rhs_to rhs_from
            //
            // res: |----|         |---|      |-----|
            // (not reprensentable as a wrapped range)

            match resolution_mode {
                type_resolution_mode::kPreciseOrInvalid => return Type::Invalid(),
                type_resolution_mode::kOverApproximate => {
                    // Both lhs and rhs are valid overapproximations. Pick the smaller one.
                    let lhs_size: usize = usize::MAX
                        .wrapping_sub(Self::range_from::<usize>(lhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to::<usize>(lhs).wrapping_add(1));
                    let rhs_size: usize = usize::MAX
                        .wrapping_sub(Self::range_from::<usize>(rhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to::<usize>(rhs).wrapping_add(1));
                    if lhs_size < rhs_size {
                        return (*lhs).base;
                    }
                    if rhs_size < lhs_size {
                        return (*rhs).base;
                    }
                    return (*if Self::range_from::<usize>(lhs) <= Self::range_from::<usize>(rhs) { lhs } else { rhs })
                        .base;
                }
                type_resolution_mode::kGreatestLowerBound => {
                    // The wrapping part [0, min(to1, to2)] U [max(from1, from2), max] is a
                    // valid maximal representable lower bound (under-approximation).
                    return Self::Range_usize(
                        Self::range_from::<usize>(lhs).max(Self::range_from::<usize>(rhs)),
                        Self::range_to::<usize>(lhs).min(Self::range_to::<usize>(rhs)),
                        zone,
                    )
                    .base;
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        let x: *const Self = if lhs_wrapping { lhs } else { rhs };
        let y: *const Self = if lhs_wrapping { rhs } else { lhs };
        let subrange_low = Self::Intersect_Word64Type_ref(
            y,
            &Self::Range_usize(0, Self::range_to::<usize>(x), zone),
            type_resolution_mode::kPreciseOrInvalid,
            zone,
        );
        let subrange_high = Self::Intersect_Word64Type_ref(
            y,
            &Self::Range_usize(Self::range_from::<usize>(x), usize::MAX, zone),
            type_resolution_mode::kPreciseOrInvalid,
            zone,
        );
        if Type::IsNone(&raw const subrange_low) {
            return subrange_high;
        }
        if Type::IsNone(&raw const subrange_high) {
            return subrange_low;
        }
        let mut s_l = *Type::AsWord_64(&raw const subrange_low);
        let mut s_h = *Type::AsWord_64(&raw const subrange_high);
        match resolution_mode {
            type_resolution_mode::kPreciseOrInvalid => return Type::Invalid(),
            type_resolution_mode::kOverApproximate => {
                return Self::LeastUpperBound_Word64Type_ref(&raw const s_l, &raw const s_h, zone).base;
            }
            type_resolution_mode::kGreatestLowerBound => {
                return (*if Self::turboshaft_unsigned_max_const_214a0(&raw const s_l)
                    .wrapping_sub(Self::turboshaft_unsigned_min_const_22619(&raw const s_l))
                    < Self::turboshaft_unsigned_max_const_214a0(&raw const s_h)
                        .wrapping_sub(Self::turboshaft_unsigned_min_const_22619(&raw const s_h))
                {
                    &raw mut s_h
                } else {
                    &raw mut s_l
                })
                .base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn turboshaft_PrintTo_ostream_ref_const_13ee6(this: *const Self, stream: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(stream, c"Word64".as_ptr());
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::__Cr_op_shl_fn_912af(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    ostream::__Cr_op_shl_fn_912af(
                                        op_shl_char_traits_i8_i8_ptr(stream, c"[0x".as_ptr()),
                                        Some(hex),
                                    ),
                                    Self::range_from::<usize>(this),
                                ),
                                c", 0x".as_ptr(),
                            ),
                            Self::range_to::<usize>(this),
                        ),
                        Some(dec),
                    ),
                    c"]".as_ptr(),
                );
            }
            word_type_sub_kind::kSet => {
                ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(stream, c"{".as_ptr()), Some(hex));
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, if i == 0 { c"0x".as_ptr() } else { c", 0x".as_ptr() });
                    ostream::op_shl_usize(stream, Self::set_element::<usize>(this, i));
                    i += 1;
                }
                op_shl_char_traits_i8_i8_ptr(ostream::__Cr_op_shl_fn_912af(stream, Some(dec)), c"}".as_ptr());
            }
            _ => {}
        }
    }

    pub unsafe fn turboshaft_AllocateOnHeap_Factory_ptr_const_b718f(
        this: *const Self,
        factory: *mut Factory,
    ) -> Handle<TurboshaftType> {
        if Self::is_range(this) {
            let pair { first: from_high, second: from_low } = uint64_to_high_low(Self::range_from::<usize>(this));
            let pair { first: to_high, second: to_low } = uint64_to_high_low(Self::range_to::<usize>(this));
            Handle::<TurboshaftType>::new_T_172::<TurboshaftWord64RangeType>(Factory::NewTurboshaftWord64RangeType(
                factory,
                from_high,
                from_low,
                to_high,
                to_low,
                allocation_type::kYoung,
            ))
        } else {
            let result =
                Factory::NewTurboshaftWord64SetType(factory, Self::set_size(this) as u32, allocation_type::kYoung);
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                let pair { first: high, second: low } = uint64_to_high_low(Self::set_element::<usize>(this, i));
                TurboshaftWord64SetType::set_elements_high(result.internal_op_arrow_const_e867b().op_arrow(), i, high);
                TurboshaftWord64SetType::set_elements_low(result.internal_op_arrow_const_e867b().op_arrow(), i, low);
                i += 1;
            }
            Handle::<TurboshaftType>::new_T_172::<TurboshaftWord64SetType>(result)
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Any_2fdb6() -> Self { Self::Range_usize(0, usize::MAX, std::ptr::null_mut::<Zone>()) }

    #[inline]
    pub unsafe fn Range_usize(from: usize, to: usize, zone: *mut Zone) -> Self {
        // Normalize ranges smaller than {kMaxSetSize} to sets.
        if to >= from {
            // (to - from + 1) <= kMaxSetSize
            if to.wrapping_sub(from) <= (turboshaft_kMaxSetSize_e2510 - 1) as usize {
                // Normalizing non-wrapping ranges to a Set.
                rt::local!(elements, base_SmallVector_fb147<usize, 8>);
                <base_SmallVector_fb147<usize, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(elements);
                let _elements = rt::guard(elements);
                for i in from..to {
                    <base_SmallVector_fb147<usize, 8>>::base_push_back_T_935c9(elements, i);
                }
                <base_SmallVector_fb147<usize, 8>>::base_push_back_T_935c9(elements, to);
                return Self::turboshaft_Set_T_Zone_ptr_375_f9aa7::<8>(elements, zone);
            }
        } else {
            // (max - from + 1) + (to + 1) <= kMaxSetSize
            if usize::MAX.wrapping_sub(from).wrapping_add(to) <= (turboshaft_kMaxSetSize_e2510 - 2) as usize {
                // Normalizing wrapping ranges to a Set.
                rt::local!(elements, base_SmallVector_fb147<usize, 8>);
                <base_SmallVector_fb147<usize, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(elements);
                let _elements_2 = rt::guard(elements);
                for i in from..usize::MAX {
                    <base_SmallVector_fb147<usize, 8>>::base_push_back_T_935c9(elements, i);
                }
                <base_SmallVector_fb147<usize, 8>>::base_push_back_T_935c9(elements, usize::MAX);
                for i in 0..to {
                    <base_SmallVector_fb147<usize, 8>>::base_push_back_T_935c9(elements, i);
                }
                <base_SmallVector_fb147<usize, 8>>::base_push_back_T_935c9(elements, to);
                base_sort_T_128_7dbc3::<8>(elements);
                return Self::turboshaft_Set_T_Zone_ptr_375_f9aa7::<8>(elements, zone);
            }
        }
        Self::new::<Payload_Range<usize>>(word_type_sub_kind::kRange, 0, &Payload_Range::<usize> { min: from, max: to })
    }

    #[inline]
    pub unsafe fn Set_vector_usize_ref(elements: *const vector_ElementOfImplCorpusType, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_usize(base_VectorOf_T_256_0bc23::<usize>(elements), zone)
    }

    #[inline]
    pub unsafe fn Set_initializer_list_usize_ref(elements: initializer_list<usize>, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_usize(VectorOf_265::<usize>(elements), zone)
    }

    #[inline]
    pub unsafe fn Set_Vector_const_usize(elements: base_Vector_d161b<usize>, zone: *mut Zone) -> Self {
        if elements.size() <= turboshaft_kMaxInlineSetSize_02b89 as usize {
            // Use inline storage.
            let mut p = rt::room!(Payload_InlineSet<usize>);
            p.elements[0] = *elements.op_index(0);
            if elements.size() > 1 {
                p.elements[1] = *elements.op_index(1);
            }
            Self::new::<Payload_InlineSet<usize>>(word_type_sub_kind::kSet, elements.size() as u8, &raw const p)
        } else {
            let mut p = rt::room!(Payload_OutlineSet<usize>);
            p.array = Zone::internal_AllocateArray_usize_115_76b27::<usize>(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.op_index(i);
            }
            {
                rt::local!(v_1, Self);
                Self::ctor::<Payload_OutlineSet<usize>, { Self::turboshaft_KIND_99ce3 }>(
                    v_1,
                    word_type_sub_kind::kSet,
                    elements.size() as u8,
                    &raw const p,
                );
                *v_1
            }
        }
    }

    #[inline]
    pub unsafe fn Constant_usize(constant: usize) -> Self {
        Self::Set_initializer_list_usize_ref(
            initializer_list::<usize> { __begin_: &[constant] as *const [usize; 1] as *const usize, __size_: 1 },
            std::ptr::null_mut::<Zone>(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_is_any_const_28c95(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_to::<usize>(this).wrapping_add(1) == Self::range_from::<usize>(this)
    }

    #[inline]
    pub unsafe fn turboshaft_is_wrapping_const_7711f(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_from::<usize>(this) > Self::range_to::<usize>(this)
    }

    #[inline]
    pub unsafe fn turboshaft_try_get_constant_const_73286(this: *const Self) -> __Cr_optional_15d95<usize> {
        if !Self::is_constant(this) {
            return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        }
        __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(Self::set_element::<usize>(this, 0))
    }

    #[inline]
    pub unsafe fn is_constant_usize(this: *const Self, value: usize) -> bool {
        let mut c = Self::turboshaft_try_get_constant_const_73286(this);
        if c.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut c) == value;
        }
        false
    }

    #[inline]
    pub unsafe fn turboshaft_unsigned_min_const_22619(this: *const Self) -> usize {
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                return if Self::turboshaft_is_wrapping_const_7711f(this) { 0 } else { Self::range_from::<usize>(this) };
            }
            word_type_sub_kind::kSet => return Self::set_element::<usize>(this, 0),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_unsigned_max_const_214a0(this: *const Self) -> usize {
        match Self::sub_kind(this) {
            word_type_sub_kind::kRange => {
                return if Self::turboshaft_is_wrapping_const_7711f(this) {
                    usize::MAX
                } else {
                    Self::range_to::<usize>(this)
                };
            }
            word_type_sub_kind::kSet => return Self::set_element::<usize>(this, Self::set_size(this).wrapping_sub(1)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub const turboshaft_KIND_99ce3: Type_Kind = type_kind::kWord64;
}

pub unsafe fn LeastUpperBoundFromRanges_32_u32(
    l_from: u32,
    l_to: u32,
    r_from: u32,
    r_to: u32,
    zone: *mut Zone,
) -> WordType<32> {
    let lhs_wrapping = l_to < l_from;
    let rhs_wrapping = r_to < r_from;
    // Case 1: Both ranges non-wrapping
    // lhs ---|XXX|--  --|XXX|---  -|XXXXXX|-  ---|XX|--- -|XX|------
    // rhs -|XXX|----  ----|XXX|-  ---|XX|---  -|XXXXXX|- ------|XX|-
    // ==> -|XXXXX|--  --|XXXXX|-  -|XXXXXX|-  -|XXXXXX|- -|XXXXXXX|-
    if !lhs_wrapping && !rhs_wrapping {
        return WordType::<32>::Range(l_from.min(r_from), l_to.max(r_to), zone);
    }
    // Case 2: Both ranges wrapping
    // lhs XXX|----|XXX   X|---|XXXXXX   XXXXXX|---|X   XX|--|XXXXXX
    // rhs X|---|XXXXXX   XXX|----|XXX   XX|--|XXXXXX   XXXXXX|--|XX
    // ==> XXX|-|XXXXXX   XXX|-|XXXXXX   XXXXXXXXXXXX   XXXXXXXXXXXX
    if lhs_wrapping && rhs_wrapping {
        let from = l_from.min(r_from);
        let to = l_to.max(r_to);
        if to >= from {
            return WordType::<32>::turboshaft_Any_a89b2();
        }
        let result = WordType::<32>::Range(from, to, zone);
        return result;
    }
    if rhs_wrapping {
        return LeastUpperBoundFromRanges_32_u32(r_from, r_to, l_from, l_to, zone);
    }
    // Case 3 & 4: lhs is wrapping, rhs is not
    // lhs XXX|----|XXX   XXX|----|XXX   XXXXX|--|XXX   X|-------|XX
    // rhs -------|XX|-   -|XX|-------   ----|XXXXX|-   ---|XX|-----
    // ==> XXX|---|XXXX   XXXX|---|XXX   XXXXXXXXXXXX   XXXXXX|--|XX
    if r_from <= l_to {
        if r_to <= l_to {
            // y covered by x
            return WordType::<32>::Range(l_from, l_to, zone);
        }
        if r_to >= l_from {
            // ex3
            return WordType::<32>::turboshaft_Any_a89b2();
        }
        let result = WordType::<32>::Range(l_from, r_to, zone); // ex 1
        result
    } else if r_to >= l_from {
        if r_from >= l_from {
            // y covered by x
            return WordType::<32>::Range(l_from, l_to, zone);
        }
        let result = WordType::<32>::Range(r_from, l_to, zone); // ex 2
        result
    } else {
        let df = r_from.wrapping_sub(l_to);
        let dt = l_from.wrapping_sub(r_to);
        // ex 4
        let result: WordType<32> =
            if df > dt { WordType::<32>::Range(r_from, l_to, zone) } else { WordType::<32>::Range(l_from, r_to, zone) };
        result
    }
}

pub unsafe fn LeastUpperBoundFromRanges_64_usize(
    l_from: usize,
    l_to: usize,
    r_from: usize,
    r_to: usize,
    zone: *mut Zone,
) -> WordType<64> {
    let lhs_wrapping = l_to < l_from;
    let rhs_wrapping = r_to < r_from;
    // Case 1: Both ranges non-wrapping
    // lhs ---|XXX|--  --|XXX|---  -|XXXXXX|-  ---|XX|--- -|XX|------
    // rhs -|XXX|----  ----|XXX|-  ---|XX|---  -|XXXXXX|- ------|XX|-
    // ==> -|XXXXX|--  --|XXXXX|-  -|XXXXXX|-  -|XXXXXX|- -|XXXXXXX|-
    if !lhs_wrapping && !rhs_wrapping {
        return WordType::<64>::Range_usize(l_from.min(r_from), l_to.max(r_to), zone);
    }
    // Case 2: Both ranges wrapping
    // lhs XXX|----|XXX   X|---|XXXXXX   XXXXXX|---|X   XX|--|XXXXXX
    // rhs X|---|XXXXXX   XXX|----|XXX   XX|--|XXXXXX   XXXXXX|--|XX
    // ==> XXX|-|XXXXXX   XXX|-|XXXXXX   XXXXXXXXXXXX   XXXXXXXXXXXX
    if lhs_wrapping && rhs_wrapping {
        let from = l_from.min(r_from);
        let to = l_to.max(r_to);
        if to >= from {
            return WordType::<64>::turboshaft_Any_2fdb6();
        }
        let result = WordType::<64>::Range_usize(from, to, zone);
        return result;
    }
    if rhs_wrapping {
        return LeastUpperBoundFromRanges_64_usize(r_from, r_to, l_from, l_to, zone);
    }
    // Case 3 & 4: lhs is wrapping, rhs is not
    // lhs XXX|----|XXX   XXX|----|XXX   XXXXX|--|XXX   X|-------|XX
    // rhs -------|XX|-   -|XX|-------   ----|XXXXX|-   ---|XX|-----
    // ==> XXX|---|XXXX   XXXX|---|XXX   XXXXXXXXXXXX   XXXXXX|--|XX
    if r_from <= l_to {
        if r_to <= l_to {
            // y covered by x
            return WordType::<64>::Range_usize(l_from, l_to, zone);
        }
        if r_to >= l_from {
            // ex3
            return WordType::<64>::turboshaft_Any_2fdb6();
        }
        let result = WordType::<64>::Range_usize(l_from, r_to, zone); // ex 1
        result
    } else if r_to >= l_from {
        if r_from >= l_from {
            // y covered by x
            return WordType::<64>::Range_usize(l_from, l_to, zone);
        }
        let result = WordType::<64>::Range_usize(r_from, l_to, zone); // ex 2
        result
    } else {
        let df = r_from.wrapping_sub(l_to);
        let dt = l_from.wrapping_sub(r_to);
        // ex 4
        let result: WordType<64> = if df > dt {
            WordType::<64>::Range_usize(r_from, l_to, zone)
        } else {
            WordType::<64>::Range_usize(l_from, r_to, zone)
        };
        result
    }
}

impl FloatType<32> {
    /// Misc
    pub unsafe fn Contains(this: *const Self, value: f32) -> bool {
        if IsMinusZero(value as f64) {
            return Self::has_minus_zero(this);
        }
        if isnan(value) {
            return Self::has_nan(this);
        }
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => return false,
            float_type_sub_kind::kRange => {
                return Self::range_min::<f32>(this) <= value && value <= Self::range_max::<f32>(this);
            }
            float_type_sub_kind::kSet => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element::<f32>(this, i) == value {
                        return true;
                    }
                }
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        if Self::special_values(this) != Self::special_values(other) {
            return false;
        }
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => return true,
            float_type_sub_kind::kRange => {
                return op_eq_f32_f32_f32_f32(Self::range::<f32>(this), Self::range::<f32>(other));
            }
            float_type_sub_kind::kSet => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element::<f32>(this, i) != Self::set_element::<f32>(other, i) {
                        return false;
                    }
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Self) -> bool {
        if (Self::special_values(this) & !Self::special_values(other)) != 0 {
            return false;
        }
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => return true,
            float_type_sub_kind::kRange => {
                if !Self::is_range(other) {
                    // This relies on the fact that we don't have singleton ranges.
                    return false;
                }
                return Self::range_min::<f32>(other) <= Self::range_min::<f32>(this)
                    && Self::range_max::<f32>(this) <= Self::range_max::<f32>(other);
            }
            float_type_sub_kind::kSet => {
                match Self::sub_kind(other) {
                    float_type_sub_kind::kOnlySpecialValues => return false,
                    float_type_sub_kind::kRange => {
                        return Self::range_min::<f32>(other) <= Self::turboshaft_min_const_d994f(this)
                            && Self::turboshaft_max_const_fb7b5(this) <= Self::range_max::<f32>(other);
                    }
                    float_type_sub_kind::kSet => {
                        let mut i: i32 = 0;
                        while i < Self::set_size(this) {
                            if !Self::Contains(other, Self::set_element::<f32>(this, i)) {
                                return false;
                            }
                            i += 1;
                        }
                        return true;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        let special_values = Self::special_values(lhs) | Self::special_values(rhs);
        if Self::turboshaft_is_any_const_5e3a1(lhs) || Self::turboshaft_is_any_const_5e3a1(rhs) {
            return Self::turboshaft_Any_u32_8dcbf(special_values);
        }
        let lhs_finite = Self::is_set(lhs) || Self::is_only_special_values(lhs);
        let rhs_finite = Self::is_set(rhs) || Self::is_only_special_values(rhs);
        if lhs_finite && rhs_finite {
            rt::local!(result_elements, base_SmallVector_fb147<f32, 16>);
            <base_SmallVector_fb147<f32, 16>>::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            if Self::is_set(lhs) {
                vector_append::<f32>(result_elements, Self::set_elements::<f32>(lhs));
            }
            if Self::is_set(rhs) {
                vector_append::<f32>(result_elements, Self::set_elements::<f32>(rhs));
            }
            if <base_SmallVector_fb147<f32, 16>>::empty(result_elements) {
                return Self::OnlySpecialValues::<{ Self::turboshaft_KIND_e2278 }>(special_values);
            }
            sort_SmallVector_f32_16(result_elements);
            let it = unique_f32_ptr(
                <base_SmallVector_fb147<f32, 16>>::begin(result_elements),
                <base_SmallVector_fb147<f32, 16>>::end(result_elements),
            );
            <base_SmallVector_fb147<f32, 16>>::base_pop_back_usize_7af63(
                result_elements,
                __Cr_distance_T_T_73_f178b::<f32>(it, <base_SmallVector_fb147<f32, 16>>::end(result_elements)) as usize,
            );
            if <base_SmallVector_fb147<f32, 16>>::size(result_elements) <= turboshaft_kMaxSetSize_a5b73 as usize {
                return Self::Set_16(result_elements, special_values, zone);
            }
            return Self::Range_u32(
                *<base_SmallVector_fb147<f32, 16>>::front(result_elements),
                *<base_SmallVector_fb147<f32, 16>>::back(result_elements),
                special_values,
                zone,
            );
        } else if Self::is_only_special_values(lhs) {
            return *Type::AsFloat_32(&Self::ReplacedSpecialValues(rhs, special_values));
        } else if Self::is_only_special_values(rhs) {
            return *Type::AsFloat_32(&Self::ReplacedSpecialValues(lhs, special_values));
        }
        // We need to construct a range.
        let result_min: f32 = rt::min(Self::range_or_set_min::<f32>(lhs), Self::range_or_set_min::<f32>(rhs));
        let result_max: f32 = rt::max(Self::range_or_set_max::<f32>(lhs), Self::range_or_set_max::<f32>(rhs));
        Self::Range_u32(result_min, result_max, special_values, zone)
    }

    pub unsafe fn Intersect(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        let special_values = Self::special_values(lhs) & Self::special_values(rhs);
        if Self::turboshaft_is_any_const_5e3a1(lhs) {
            return Self::ReplacedSpecialValues(rhs, special_values);
        }
        if Self::turboshaft_is_any_const_5e3a1(rhs) {
            return Self::ReplacedSpecialValues(lhs, special_values);
        }
        if Self::is_only_special_values(lhs) || Self::is_only_special_values(rhs) {
            return if special_values != 0 {
                Self::OnlySpecialValues::<{ Self::turboshaft_KIND_e2278 }>(special_values).base
            } else {
                Type::None_()
            };
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::local!(result_elements, base_SmallVector_fb147<f32, 16>);
            <base_SmallVector_fb147<f32, 16>>::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element::<f32>(x, i);
                if Self::Contains(y, element) {
                    <base_SmallVector_fb147<f32, 16>>::base_push_back_T_935c9(result_elements, element);
                }
                i += 1;
            }
            if <base_SmallVector_fb147<f32, 16>>::empty(result_elements) {
                return if special_values != 0 {
                    Self::OnlySpecialValues::<{ Self::turboshaft_KIND_e2278 }>(special_values).base
                } else {
                    Type::None_()
                };
            }
            return Self::Set_16(result_elements, special_values, zone).base;
        }
        let result_min: f32 = rt::max(Self::turboshaft_min_const_d994f(lhs), Self::turboshaft_min_const_d994f(rhs));
        let result_max: f32 = rt::min(Self::turboshaft_max_const_fb7b5(lhs), Self::turboshaft_max_const_fb7b5(rhs));
        if result_min < result_max {
            return Self::Range_u32(result_min, result_max, special_values, zone).base;
        } else if result_min == result_max {
            return Self::Set_initializer_list_f32_ref(
                initializer_list::<f32> { __begin_: &[result_min] as *const [f32; 1] as *const f32, __size_: 1 },
                special_values,
                zone,
            )
            .base;
        }
        if special_values != 0 {
            Self::OnlySpecialValues::<{ Self::turboshaft_KIND_e2278 }>(special_values).base
        } else {
            Type::None_()
        }
    }

    pub unsafe fn turboshaft_PrintTo_ostream_ref_const_8ef02(this: *const Self, stream: *mut ostream) {
        let PrintSpecials = FloatType_PrintTo_Lambda::<32> { this_: this };
        op_shl_char_traits_i8_i8_ptr(stream, c"Float32".as_ptr());
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => {
                FloatType_PrintTo_Lambda::<32>::call(&raw const PrintSpecials, stream);
            }
            float_type_sub_kind::kRange => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_f32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_f32(
                                op_shl_char_traits_i8_i8_ptr(stream, c"[".as_ptr()),
                                Self::range_min::<f32>(this),
                            ),
                            c", ".as_ptr(),
                        ),
                        Self::range_max::<f32>(this),
                    ),
                    c"]".as_ptr(),
                );
                if Self::has_special_values(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, c"|".as_ptr());
                    FloatType_PrintTo_Lambda::<32>::call(&raw const PrintSpecials, stream);
                }
            }
            float_type_sub_kind::kSet => {
                op_shl_char_traits_i8_i8_ptr(stream, c"{".as_ptr());
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if i != 0 {
                        op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
                    }
                    ostream::op_shl_f32(stream, Self::set_element::<f32>(this, i));
                    i += 1;
                }
                if Self::has_special_values(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, c"}|".as_ptr());
                    FloatType_PrintTo_Lambda::<32>::call(&raw const PrintSpecials, stream);
                } else {
                    op_shl_char_traits_i8_i8_ptr(stream, c"}".as_ptr());
                }
            }
            _ => {}
        }
    }

    pub unsafe fn turboshaft_AllocateOnHeap_Factory_ptr_const_a5985(
        this: *const Self,
        factory: *mut Factory,
    ) -> Handle<TurboshaftType> {
        let padding: u32 = 0;
        let min: f32;
        let max: f32;
        if Self::is_only_special_values(this) {
            min = f32::INFINITY;
            max = -f32::INFINITY;
            Handle::<TurboshaftType>::new_T_172::<TurboshaftFloat64RangeType>(Factory::NewTurboshaftFloat64RangeType(
                factory,
                Self::special_values(this),
                padding,
                min as f64,
                max as f64,
                allocation_type::kYoung,
            ))
        } else if Self::is_range(this) {
            pair { first: min, second: max } = Self::turboshaft_minmax_const_fac19(this);
            Handle::<TurboshaftType>::new_T_172::<TurboshaftFloat64RangeType>(Factory::NewTurboshaftFloat64RangeType(
                factory,
                Self::special_values(this),
                padding,
                min as f64,
                max as f64,
                allocation_type::kYoung,
            ))
        } else {
            let result = Factory::NewTurboshaftFloat64SetType(
                factory,
                Self::special_values(this),
                Self::set_size(this) as u32,
                allocation_type::kYoung,
            );
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                TurboshaftFloat64SetType::set_elements(
                    result.internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    Self::set_element::<f32>(this, i) as f64,
                );
                i += 1;
            }
            Handle::<TurboshaftType>::new_T_172::<TurboshaftFloat64SetType>(result)
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Any_u32_8dcbf(special_values: u32) -> Self {
        Self::Range_u32(-f32::INFINITY, f32::INFINITY, special_values, std::ptr::null_mut::<Zone>())
    }

    #[inline]
    pub unsafe fn Range(min: f32, max: f32, zone: *mut Zone) -> Self {
        Self::Range_u32(min, max, kNoSpecialValues, zone)
    }

    #[inline]
    pub unsafe fn Range_u32(mut min: f32, mut max: f32, mut special_values: u32, zone: *mut Zone) -> Self {
        special_values |= Self::IdentifyMinusZero(&raw mut min);
        special_values |= Self::IdentifyMinusZero(&raw mut max);
        if min == max {
            return Self::Set_initializer_list_f32_ref(
                initializer_list::<f32> { __begin_: &[min] as *const [f32; 1] as *const f32, __size_: 1 },
                special_values,
                zone,
            );
        }
        {
            let mut t_2 = rt::room!(Payload_Range<f32>);
            {
                rt::local!(v_1, Self);
                Self::ctor::<Payload_Range<f32>, { Self::turboshaft_KIND_e2278 }>(
                    v_1,
                    float_type_sub_kind::kRange,
                    0,
                    special_values,
                    {
                        t_2 = Payload_Range::<f32> { min, max };
                        &raw const t_2
                    },
                );
                *v_1
            }
        }
    }

    #[inline]
    pub unsafe fn Set_16(
        elements: *const base_SmallVector_fb147<f32, 16>,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        Self::Set_Vector_const_f32(base_VectorOf_T_256_63da7::<f32, 16>(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn Set_initializer_list_f32_ref(
        elements: initializer_list<f32>,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        Self::Set_Vector_const_f32(VectorOf_265::<f32>(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn Set(elements: *const vector_f32, zone: *mut Zone) -> Self {
        Self::Set_u32(elements, kNoSpecialValues, zone)
    }

    #[inline]
    pub unsafe fn Set_u32(elements: *const vector_f32, special_values: u32, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_f32(base_VectorOf_T_256_0bc23::<f32>(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn Set_Vector_const_f32(
        elements: base_Vector_d161b<f32>,
        mut special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        // NaN should be passed via {special_values} rather than {elements}.
        if elements.size() <= turboshaft_kMaxInlineSetSize_db271 as usize {
            // Use inline storage.
            let mut p = rt::room!(Payload_InlineSet<f32>);
            p.elements[0] = *elements.op_index(0);
            special_values |= Self::IdentifyMinusZero(&raw mut p.elements[0]);
            if elements.size() > 1 {
                p.elements[1] = *elements.op_index(1);
                special_values |= Self::IdentifyMinusZero(&raw mut p.elements[1]);
            }
            {
                rt::local!(v_1, Self);
                Self::ctor::<Payload_InlineSet<f32>, { Self::turboshaft_KIND_e2278 }>(
                    v_1,
                    float_type_sub_kind::kSet,
                    elements.size() as u8,
                    special_values,
                    &raw const p,
                );
                *v_1
            }
        } else {
            // Allocate storage in the zone.
            let mut p = rt::room!(Payload_OutlineSet<f32>);
            p.array = Zone::internal_AllocateArray_usize_115_76b27::<f32>(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.op_index(i);
                special_values |= Self::IdentifyMinusZero(p.array.add(i));
            }
            {
                rt::local!(v_2, Self);
                Self::ctor::<Payload_OutlineSet<f32>, { Self::turboshaft_KIND_e2278 }>(
                    v_2,
                    float_type_sub_kind::kSet,
                    elements.size() as u8,
                    special_values,
                    &raw const p,
                );
                *v_2
            }
        }
    }

    #[inline]
    pub unsafe fn Constant(constant: f32) -> Self {
        Self::Set_initializer_list_f32_ref(
            initializer_list::<f32> { __begin_: &[constant] as *const [f32; 1] as *const f32, __size_: 1 },
            0,
            std::ptr::null_mut::<Zone>(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_is_any_const_5e3a1(this: *const Self) -> bool {
        Self::is_range(this)
            && Self::range_min::<f32>(this) == -f32::INFINITY
            && Self::range_max::<f32>(this) == f32::INFINITY
    }

    #[inline]
    pub unsafe fn turboshaft_min_const_d994f(this: *const Self) -> f32 {
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0f64 as f32;
                }
                return nan_v_32;
            }
            float_type_sub_kind::kRange => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64 as f32, Self::range_min::<f32>(this));
                }
                return Self::range_min::<f32>(this);
            }
            float_type_sub_kind::kSet => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64 as f32, Self::set_element::<f32>(this, 0));
                }
                return Self::set_element::<f32>(this, 0);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_max_const_fb7b5(this: *const Self) -> f32 {
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0f64 as f32;
                }
                return nan_v_32;
            }
            float_type_sub_kind::kRange => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64 as f32, Self::range_max::<f32>(this));
                }
                return Self::range_max::<f32>(this);
            }
            float_type_sub_kind::kSet => {
                if Self::has_minus_zero(this) {
                    return rt::max(
                        -0.0f64 as f32,
                        Self::set_element::<f32>(this, Self::set_size(this).wrapping_sub(1)),
                    );
                }
                return Self::set_element::<f32>(this, Self::set_size(this).wrapping_sub(1));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_minmax_const_fac19(this: *const Self) -> pair<f32, f32> {
        pair::<f32, f32>::__Cr_new_T_T_155_a811d(
            Self::turboshaft_min_const_d994f(this),
            Self::turboshaft_max_const_fb7b5(this),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_try_get_constant_const_dae0f(this: *const Self) -> __Cr_optional_15d95<f32> {
        if !Self::is_constant(this) {
            return __Cr_optional_15d95::<f32>::__Cr_new_nullopt_t_29bda(nullopt);
        }
        __Cr_optional_15d95::<f32>::__Cr_new_T_389_124fd(Self::set_element::<f32>(this, 0))
    }

    #[inline]
    pub unsafe fn is_constant_f32(this: *const Self, value: f32) -> bool {
        if isnan(value) {
            return Self::is_only_nan(this);
        }
        if IsMinusZero(value as f64) {
            return Self::is_only_minus_zero(this);
        }
        let mut c = Self::turboshaft_try_get_constant_const_dae0f(this);
        if c.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<f32>::__Cr_op_deref_67575(&raw mut c) == value;
        }
        false
    }

    /// This helper turns a -0 into a 0 in {value} and returns the
    /// Special::kMinusZero flag in that case. Otherwise the {value} is unchanged
    /// and Special::kNoSpecialValues is returned.
    #[inline]
    pub unsafe fn IdentifyMinusZero(value: *mut f32) -> u32 {
        if is_minus_zero_f32(*value) {
            *value = 0.0;
            return kMinusZero;
        }
        kNoSpecialValues
    }

    pub const turboshaft_KIND_e2278: Type_Kind = type_kind::kFloat32;
}

impl FloatType<64> {
    pub unsafe fn Contains_f64(this: *const Self, value: f64) -> bool {
        if IsMinusZero(value) {
            return Self::has_minus_zero(this);
        }
        if isnan_f64(value) {
            return Self::has_nan(this);
        }
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => return false,
            float_type_sub_kind::kRange => {
                return Self::range_min::<f64>(this) <= value && value <= Self::range_max::<f64>(this);
            }
            float_type_sub_kind::kSet => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element::<f64>(this, i) == value {
                        return true;
                    }
                }
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Equals_Float64Type_ref(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        if Self::special_values(this) != Self::special_values(other) {
            return false;
        }
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => return true,
            float_type_sub_kind::kRange => {
                return op_eq_f64_f64_f64_f64(Self::range::<f64>(this), Self::range::<f64>(other));
            }
            float_type_sub_kind::kSet => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element::<f64>(this, i) != Self::set_element::<f64>(other, i) {
                        return false;
                    }
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn IsSubtypeOf_Float64Type_ref(this: *const Self, other: *const Self) -> bool {
        if (Self::special_values(this) & !Self::special_values(other)) != 0 {
            return false;
        }
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => return true,
            float_type_sub_kind::kRange => {
                if !Self::is_range(other) {
                    // This relies on the fact that we don't have singleton ranges.
                    return false;
                }
                return Self::range_min::<f64>(other) <= Self::range_min::<f64>(this)
                    && Self::range_max::<f64>(this) <= Self::range_max::<f64>(other);
            }
            float_type_sub_kind::kSet => {
                match Self::sub_kind(other) {
                    float_type_sub_kind::kOnlySpecialValues => return false,
                    float_type_sub_kind::kRange => {
                        return Self::range_min::<f64>(other) <= Self::turboshaft_min_const_00d79(this)
                            && Self::turboshaft_max_const_08dc9(this) <= Self::range_max::<f64>(other);
                    }
                    float_type_sub_kind::kSet => {
                        let mut i: i32 = 0;
                        while i < Self::set_size(this) {
                            if !Self::Contains_f64(other, Self::set_element::<f64>(this, i)) {
                                return false;
                            }
                            i += 1;
                        }
                        return true;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn LeastUpperBound_Float64Type_ref(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        let special_values = Self::special_values(lhs) | Self::special_values(rhs);
        if Self::turboshaft_is_any_const_ba60d(lhs) || Self::turboshaft_is_any_const_ba60d(rhs) {
            return Self::turboshaft_Any_u32_09bcf(special_values);
        }
        let lhs_finite = Self::is_set(lhs) || Self::is_only_special_values(lhs);
        let rhs_finite = Self::is_set(rhs) || Self::is_only_special_values(rhs);
        if lhs_finite && rhs_finite {
            rt::local!(result_elements, base_SmallVector_fb147<f64, 16>);
            <base_SmallVector_fb147<f64, 16>>::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            if Self::is_set(lhs) {
                vector_append::<f64>(result_elements, Self::set_elements::<f64>(lhs));
            }
            if Self::is_set(rhs) {
                vector_append::<f64>(result_elements, Self::set_elements::<f64>(rhs));
            }
            if <base_SmallVector_fb147<f64, 16>>::empty(result_elements) {
                return Self::OnlySpecialValues::<{ Self::turboshaft_KIND_275ea }>(special_values);
            }
            sort_SmallVector_f64_16(result_elements);
            let it = unique_f64_ptr(
                <base_SmallVector_fb147<f64, 16>>::begin(result_elements),
                <base_SmallVector_fb147<f64, 16>>::end(result_elements),
            );
            <base_SmallVector_fb147<f64, 16>>::base_pop_back_usize_7af63(
                result_elements,
                __Cr_distance_T_T_73_f178b::<f64>(it, <base_SmallVector_fb147<f64, 16>>::end(result_elements)) as usize,
            );
            if <base_SmallVector_fb147<f64, 16>>::size(result_elements) <= turboshaft_kMaxSetSize_a5b73 as usize {
                return Self::Set_16_SmallVector_f64_16_ref(result_elements, special_values, zone);
            }
            return Self::Range_f64_f64_u32_Zone_ptr(
                *<base_SmallVector_fb147<f64, 16>>::front(result_elements),
                *<base_SmallVector_fb147<f64, 16>>::back(result_elements),
                special_values,
                zone,
            );
        } else if Self::is_only_special_values(lhs) {
            return *Type::AsFloat_64(&Self::ReplacedSpecialValues(rhs, special_values));
        } else if Self::is_only_special_values(rhs) {
            return *Type::AsFloat_64(&Self::ReplacedSpecialValues(lhs, special_values));
        }
        // We need to construct a range.
        let result_min: f64 = rt::min(Self::range_or_set_min::<f64>(lhs), Self::range_or_set_min::<f64>(rhs));
        let result_max: f64 = rt::max(Self::range_or_set_max::<f64>(lhs), Self::range_or_set_max::<f64>(rhs));
        Self::Range_f64_f64_u32_Zone_ptr(result_min, result_max, special_values, zone)
    }

    pub unsafe fn Intersect_Float64Type_ref(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        let special_values = Self::special_values(lhs) & Self::special_values(rhs);
        if Self::turboshaft_is_any_const_ba60d(lhs) {
            return Self::ReplacedSpecialValues(rhs, special_values);
        }
        if Self::turboshaft_is_any_const_ba60d(rhs) {
            return Self::ReplacedSpecialValues(lhs, special_values);
        }
        if Self::is_only_special_values(lhs) || Self::is_only_special_values(rhs) {
            return if special_values != 0 {
                Self::OnlySpecialValues::<{ Self::turboshaft_KIND_275ea }>(special_values).base
            } else {
                Type::None_()
            };
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::local!(result_elements, base_SmallVector_fb147<f64, 16>);
            <base_SmallVector_fb147<f64, 16>>::ctor::<{ base_kInlineSize_d7631 }>(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element::<f64>(x, i);
                if Self::Contains_f64(y, element) {
                    <base_SmallVector_fb147<f64, 16>>::base_push_back_T_935c9(result_elements, element);
                }
                i += 1;
            }
            if <base_SmallVector_fb147<f64, 16>>::empty(result_elements) {
                return if special_values != 0 {
                    Self::OnlySpecialValues::<{ Self::turboshaft_KIND_275ea }>(special_values).base
                } else {
                    Type::None_()
                };
            }
            return Self::Set_16_SmallVector_f64_16_ref(result_elements, special_values, zone).base;
        }
        let result_min: f64 = rt::max(Self::turboshaft_min_const_00d79(lhs), Self::turboshaft_min_const_00d79(rhs));
        let result_max: f64 = rt::min(Self::turboshaft_max_const_08dc9(lhs), Self::turboshaft_max_const_08dc9(rhs));
        if result_min < result_max {
            return Self::Range_f64_f64_u32_Zone_ptr(result_min, result_max, special_values, zone).base;
        } else if result_min == result_max {
            return Self::Set_initializer_list_f64_ref(
                initializer_list::<f64> { __begin_: &[result_min] as *const [f64; 1] as *const f64, __size_: 1 },
                special_values,
                zone,
            )
            .base;
        }
        if special_values != 0 {
            Self::OnlySpecialValues::<{ Self::turboshaft_KIND_275ea }>(special_values).base
        } else {
            Type::None_()
        }
    }

    pub unsafe fn turboshaft_PrintTo_ostream_ref_const_f495f(this: *const Self, stream: *mut ostream) {
        let PrintSpecials = FloatType_PrintTo_Lambda::<64> { this_: this };
        op_shl_char_traits_i8_i8_ptr(stream, c"Float64".as_ptr());
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => {
                FloatType_PrintTo_Lambda::<64>::call(&raw const PrintSpecials, stream);
            }
            float_type_sub_kind::kRange => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_f64(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_f64(
                                op_shl_char_traits_i8_i8_ptr(stream, c"[".as_ptr()),
                                Self::range_min::<f64>(this),
                            ),
                            c", ".as_ptr(),
                        ),
                        Self::range_max::<f64>(this),
                    ),
                    c"]".as_ptr(),
                );
                if Self::has_special_values(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, c"|".as_ptr());
                    FloatType_PrintTo_Lambda::<64>::call(&raw const PrintSpecials, stream);
                }
            }
            float_type_sub_kind::kSet => {
                op_shl_char_traits_i8_i8_ptr(stream, c"{".as_ptr());
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if i != 0 {
                        op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
                    }
                    ostream::op_shl_f64(stream, Self::set_element::<f64>(this, i));
                    i += 1;
                }
                if Self::has_special_values(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, c"}|".as_ptr());
                    FloatType_PrintTo_Lambda::<64>::call(&raw const PrintSpecials, stream);
                } else {
                    op_shl_char_traits_i8_i8_ptr(stream, c"}".as_ptr());
                }
            }
            _ => {}
        }
    }

    pub unsafe fn turboshaft_AllocateOnHeap_Factory_ptr_const_ddd1c(
        this: *const Self,
        factory: *mut Factory,
    ) -> Handle<TurboshaftType> {
        let padding: u32 = 0;
        let min: f64;
        let max: f64;
        if Self::is_only_special_values(this) {
            min = f64::INFINITY;
            max = -f64::INFINITY;
            Handle::<TurboshaftType>::new_T_172::<TurboshaftFloat64RangeType>(Factory::NewTurboshaftFloat64RangeType(
                factory,
                Self::special_values(this),
                padding,
                min,
                max,
                allocation_type::kYoung,
            ))
        } else if Self::is_range(this) {
            pair { first: min, second: max } = Self::turboshaft_minmax_const_c4a08(this);
            Handle::<TurboshaftType>::new_T_172::<TurboshaftFloat64RangeType>(Factory::NewTurboshaftFloat64RangeType(
                factory,
                Self::special_values(this),
                padding,
                min,
                max,
                allocation_type::kYoung,
            ))
        } else {
            let result = Factory::NewTurboshaftFloat64SetType(
                factory,
                Self::special_values(this),
                Self::set_size(this) as u32,
                allocation_type::kYoung,
            );
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                TurboshaftFloat64SetType::set_elements(
                    result.internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    Self::set_element::<f64>(this, i),
                );
                i += 1;
            }
            Handle::<TurboshaftType>::new_T_172::<TurboshaftFloat64SetType>(result)
        }
    }

    #[inline]
    pub unsafe fn turboshaft_Any_u32_09bcf(special_values: u32) -> Self {
        Self::Range_f64_f64_u32_Zone_ptr(-f64::INFINITY, f64::INFINITY, special_values, std::ptr::null_mut::<Zone>())
    }

    #[inline]
    pub unsafe fn Range_f64_f64_Zone_ptr(min: f64, max: f64, zone: *mut Zone) -> Self {
        Self::Range_f64_f64_u32_Zone_ptr(min, max, kNoSpecialValues, zone)
    }

    #[inline]
    pub unsafe fn Range_f64_f64_u32_Zone_ptr(
        mut min: f64,
        mut max: f64,
        mut special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        special_values |= Self::IdentifyMinusZero_f64_ref(&raw mut min);
        special_values |= Self::IdentifyMinusZero_f64_ref(&raw mut max);
        if min == max {
            return Self::Set_initializer_list_f64_ref(
                initializer_list::<f64> { __begin_: &[min] as *const [f64; 1] as *const f64, __size_: 1 },
                special_values,
                zone,
            );
        }
        Self::new::<Payload_Range<f64>>(
            float_type_sub_kind::kRange,
            0,
            special_values,
            &Payload_Range::<f64> { min, max },
        )
    }

    #[inline]
    pub unsafe fn Set_16_SmallVector_f64_16_ref(
        elements: *const base_SmallVector_fb147<f64, 16>,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        Self::Set_Vector_const_f64(base_VectorOf_T_256_63da7::<f64, 16>(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn Set_initializer_list_f64_ref(
        elements: initializer_list<f64>,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        Self::Set_Vector_const_f64(VectorOf_265::<f64>(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn Set_vector_f64_ref_Zone_ptr(elements: *const vector_f64, zone: *mut Zone) -> Self {
        Self::Set_vector_f64_ref_u32_Zone_ptr(elements, kNoSpecialValues, zone)
    }

    #[inline]
    pub unsafe fn Set_vector_f64_ref_u32_Zone_ptr(
        elements: *const vector_f64,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        Self::Set_Vector_const_f64(base_VectorOf_T_256_0bc23::<f64>(elements), special_values, zone)
    }

    #[inline]
    pub unsafe fn Set_Vector_const_f64(
        elements: base_Vector_d161b<f64>,
        mut special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        // NaN should be passed via {special_values} rather than {elements}.
        if elements.size() <= turboshaft_kMaxInlineSetSize_db271 as usize {
            // Use inline storage.
            let mut p = rt::room!(Payload_InlineSet<f64>);
            p.elements[0] = *elements.op_index(0);
            special_values |= Self::IdentifyMinusZero_f64_ref(&raw mut p.elements[0]);
            if elements.size() > 1 {
                p.elements[1] = *elements.op_index(1);
                special_values |= Self::IdentifyMinusZero_f64_ref(&raw mut p.elements[1]);
            }
            Self::new::<Payload_InlineSet<f64>>(
                float_type_sub_kind::kSet,
                elements.size() as u8,
                special_values,
                &raw const p,
            )
        } else {
            // Allocate storage in the zone.
            let mut p = rt::room!(Payload_OutlineSet<f64>);
            p.array = Zone::internal_AllocateArray_usize_115_76b27::<f64>(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.op_index(i);
                special_values |= Self::IdentifyMinusZero_f64_ref(p.array.add(i));
            }
            {
                rt::local!(v_1, Self);
                Self::ctor::<Payload_OutlineSet<f64>, { Self::turboshaft_KIND_275ea }>(
                    v_1,
                    float_type_sub_kind::kSet,
                    elements.size() as u8,
                    special_values,
                    &raw const p,
                );
                *v_1
            }
        }
    }

    #[inline]
    pub unsafe fn Constant_f64(constant: f64) -> Self {
        Self::Set_initializer_list_f64_ref(
            initializer_list::<f64> { __begin_: &[constant] as *const [f64; 1] as *const f64, __size_: 1 },
            0,
            std::ptr::null_mut::<Zone>(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_is_any_const_ba60d(this: *const Self) -> bool {
        Self::is_range(this)
            && Self::range_min::<f64>(this) == -f64::INFINITY
            && Self::range_max::<f64>(this) == f64::INFINITY
    }

    #[inline]
    pub unsafe fn turboshaft_min_const_00d79(this: *const Self) -> f64 {
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0;
                }
                return nan_v_64;
            }
            float_type_sub_kind::kRange => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64, Self::range_min::<f64>(this));
                }
                return Self::range_min::<f64>(this);
            }
            float_type_sub_kind::kSet => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64, Self::set_element::<f64>(this, 0));
                }
                return Self::set_element::<f64>(this, 0);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_max_const_08dc9(this: *const Self) -> f64 {
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0;
                }
                return nan_v_64;
            }
            float_type_sub_kind::kRange => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64, Self::range_max::<f64>(this));
                }
                return Self::range_max::<f64>(this);
            }
            float_type_sub_kind::kSet => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64, Self::set_element::<f64>(this, Self::set_size(this).wrapping_sub(1)));
                }
                return Self::set_element::<f64>(this, Self::set_size(this).wrapping_sub(1));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_minmax_const_c4a08(this: *const Self) -> pair<f64, f64> {
        pair::<f64, f64>::__Cr_new_T_T_155_a811d(
            Self::turboshaft_min_const_00d79(this),
            Self::turboshaft_max_const_08dc9(this),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_try_get_constant_const_31d8d(this: *const Self) -> __Cr_optional_15d95<f64> {
        if !Self::is_constant(this) {
            return __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt);
        }
        __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Self::set_element::<f64>(this, 0))
    }

    #[inline]
    pub unsafe fn is_constant_f64(this: *const Self, value: f64) -> bool {
        if isnan_f64(value) {
            return Self::is_only_nan(this);
        }
        if IsMinusZero(value) {
            return Self::is_only_minus_zero(this);
        }
        let mut c = Self::turboshaft_try_get_constant_const_31d8d(this);
        if c.__Cr_to_bool_const_b2e93() {
            return *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut c) == value;
        }
        false
    }

    #[inline]
    pub unsafe fn IdentifyMinusZero_f64_ref(value: *mut f64) -> u32 {
        if is_minus_zero_f64(*value) {
            *value = 0.0;
            return kMinusZero;
        }
        kNoSpecialValues
    }

    pub const turboshaft_KIND_275ea: Type_Kind = type_kind::kFloat64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatType_PrintTo_Lambda<const Bits: usize> {
    pub this_: *const FloatType<Bits>,
}

impl<const Bits: usize> FloatType_PrintTo_Lambda<Bits> {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream) {
        if FloatType::<Bits>::has_nan((*this).this_) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(stream, c"NaN".as_ptr()),
                if FloatType::<Bits>::has_minus_zero((*this).this_) {
                    c"|MinusZero".as_ptr()
                } else {
                    rt::EMPTY.as_ptr()
                },
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(stream, c"MinusZero".as_ptr());
        }
    }
}

impl TupleType {
    /// Misc
    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if Self::size(this) != Self::size(other) {
            return false;
        }
        let mut i: i32 = 0;
        while i < Self::size(this) {
            if !Type::Equals(Self::element(this, i), Self::element(other, i)) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Self) -> bool {
        if Self::size(this) != Self::size(other) {
            return false;
        }
        let mut i: i32 = 0;
        while i < Self::size(this) {
            if !Type::IsSubtypeOf(Self::element(this, i), Self::element(other, i)) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        if Self::size(lhs) != Self::size(rhs) {
            return Type::Any();
        }
        let mut p = rt::room!(Payload_OutlineSet<Type>);
        p.array = Zone::internal_AllocateArray_usize_115_76b27::<Type>(zone, Self::size(lhs) as usize);
        let mut i: i32 = 0;
        while i < Self::size(lhs) {
            *p.array.offset(i as isize) = Type::LeastUpperBound(Self::element(lhs, i), Self::element(rhs, i), zone);
            i += 1;
        }
        {
            rt::local!(t_1, Self);
            Self::ctor(t_1, Self::size(lhs) as u8, &raw const p);
            (*t_1).base
        }
    }

    pub unsafe fn PrintTo(this: *const Self, stream: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(stream, c"(".as_ptr());
        let mut i: i32 = 0;
        while i < Self::size(this) {
            if i != 0 {
                op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
            }
            Type::PrintTo(Self::element(this, i), stream);
            i += 1;
        }
        op_shl_char_traits_i8_i8_ptr(stream, c")".as_ptr());
    }
}

#[inline]
pub unsafe fn is_minus_zero_f64(value: f64) -> bool { IsMinusZero(value) }

#[inline]
pub unsafe fn is_minus_zero_f32(value: f32) -> bool { IsMinusZero(value as f64) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeForBits_32 {
    pub _empty: u8,
}

impl TypeForBits_32 {
    pub const nan: f32 = f32::NAN;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeForBits_64 {
    pub _empty: u8,
}

impl TypeForBits_64 {
    pub const nan: f64 = f64::NAN;
}

/// gcc versions < 9 may produce the following compilation error:
/// > '<anonymous>' is used uninitialized in this function
/// if Payload_Empty is initialized without any data, link to a relevant bug:
/// https://gcc.gnu.org/bugzilla/show_bug.cgi?id=86465
/// A workaround is to add a dummy value which is zero initialized by default.
/// More information as well as a sample reproducible code can be found at the
/// comment section of this CL crrev.com/c/4057111
/// TODO(nicohartmann@): Remove dummy once all platforms are using gcc >= 9.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_Empty {
    pub dummy: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_Range<T> {
    pub min: T,
    pub max: T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_InlineSet<T> {
    pub elements: [T; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_OutlineSet<T> {
    pub array: *mut T,
}

pub unsafe fn next_smaller_f64(v: f64) -> f64 { nextafter(v, -f64::INFINITY) }

pub unsafe fn next_smaller_f32(v: f32) -> f32 { crate::lib::__math::rounding_functions::nextafter(v, -f32::INFINITY) }

pub unsafe fn next_larger_f64(v: f64) -> f64 { nextafter(v, f64::INFINITY) }

pub unsafe fn next_smaller_u32(v: u32) -> u32 { v.wrapping_sub(1) }

pub unsafe fn next_larger_u32(v: u32) -> u32 { v.wrapping_add(1) }

pub const nan_v_32: f32 = TypeForBits_32::nan;

pub const nan_v_64: f64 = TypeForBits_64::nan;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Type {
    /// {header_} can be  used for faster hashing or comparison.
    pub header_: usize,
    /// Access through get_payload<>().
    /// Type specific data
    pub payload_: [usize; 2],
}

impl Type {
    #[inline(always)]
    pub unsafe fn kind_(&self) -> *mut Type_Kind { &raw const self.header_ as *mut Type_Kind }

    #[inline(always)]
    pub unsafe fn sub_kind_(&self) -> *mut u8 { (&raw const self.header_ as *mut u8).add(1) }

    #[inline(always)]
    pub unsafe fn set_size_(&self) -> *mut u8 { (&raw const self.header_ as *mut u8).add(2) }

    #[inline(always)]
    pub unsafe fn reserved_(&self) -> *mut u8 { (&raw const self.header_ as *mut u8).add(3) }

    #[inline(always)]
    pub unsafe fn bitfield_(&self) -> *mut u32 { (&raw const self.header_ as *mut u8).add(4) as *mut u32 }
}

pub type Type_Kind = u8;
pub mod type_kind {
    pub const kInvalid: u8 = 0;
    pub const kNone: u8 = 1;
    pub const kWord32: u8 = 2;
    pub const kWord64: u8 = 3;
    pub const kFloat32: u8 = 4;
    pub const kFloat64: u8 = 5;
    pub const kTuple: u8 = 6;
    pub const kAny: u8 = 7;
}

/// Some operations cannot express the result precisely in a type, e.g. when an
/// intersection with a wrapping range may produce to disconnect subranges,
/// which cannot be represented. {ResolutionMode} allows to specify what the
/// operation should do when the result cannot be represented precisely.
pub type Type_ResolutionMode = i32;
pub mod type_resolution_mode {
    /// Return Type::Invalid().
    pub const kPreciseOrInvalid: i32 = 0;
    /// Return a safe over approximation.
    pub const kOverApproximate: i32 = 1;
    /// Return the greatest lower bound that can be represented.
    pub const kGreatestLowerBound: i32 = 2;
}

impl Type {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Kind(this, type_kind::kInvalid); }

    /// Type constructors
    #[inline]
    pub unsafe fn Invalid() -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1);
        *v_1
    }

    #[inline]
    pub unsafe fn None_() -> Self {
        rt::local!(v_1, Self);
        Self::ctor_Kind(v_1, type_kind::kNone);
        *v_1
    }

    #[inline]
    pub unsafe fn Any() -> Self {
        rt::local!(v_1, Self);
        Self::ctor_Kind(v_1, type_kind::kAny);
        *v_1
    }

    /// Checks and casts
    #[inline]
    pub unsafe fn kind(this: *const Self) -> Type_Kind { *(*this).kind_() }

    #[inline]
    pub unsafe fn IsInvalid(this: *const Self) -> bool { *(*this).kind_() == type_kind::kInvalid }

    #[inline]
    pub unsafe fn IsNone(this: *const Self) -> bool { *(*this).kind_() == type_kind::kNone }

    #[inline]
    pub unsafe fn IsWord32(this: *const Self) -> bool { *(*this).kind_() == type_kind::kWord32 }

    #[inline]
    pub unsafe fn IsWord64(this: *const Self) -> bool { *(*this).kind_() == type_kind::kWord64 }

    #[inline]
    pub unsafe fn IsTuple(this: *const Self) -> bool { *(*this).kind_() == type_kind::kTuple }

    #[inline]
    pub unsafe fn IsAny(this: *const Self) -> bool { *(*this).kind_() == type_kind::kAny }

    #[inline]
    pub unsafe fn AsWord_32(this: *const Self) -> *const WordType<32> { Self::AsWord32(this) }

    #[inline]
    pub unsafe fn AsWord_64(this: *const Self) -> *const WordType<64> { Self::AsWord64(this) }

    #[inline]
    pub unsafe fn AsFloat_32(this: *const Self) -> *const FloatType<32> { Self::AsFloat32(this) }

    #[inline]
    pub unsafe fn AsFloat_64(this: *const Self) -> *const FloatType<64> { Self::AsFloat64(this) }

    #[inline]
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        Self::PrintTo(this, (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream);
        stringstream::str__const(ret, stream);
    }

    #[inline]
    pub unsafe fn ctor_Payload_Empty(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_Empty,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        rt::memcpy_inline(
            &raw mut (*this).payload_[0] as *mut rt::c_void,
            payload as *const rt::c_void,
            size_of::<Payload_Empty>(),
        );
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_Empty>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_Empty>(),
        );
    }

    #[inline]
    pub unsafe fn new<Payload: Copy>(
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload,
    ) -> Self {
        let mut this = Self { header_: 0, payload_: rt::room!([usize; 2]) };
        *this.kind_() = kind;
        *this.sub_kind_() = sub_kind;
        *this.set_size_() = set_size;
        *this.reserved_() = reserved;
        *this.bitfield_() = bitfield;
        rt::memcpy_inline(
            &raw mut this.payload_[0] as *mut rt::c_void,
            payload as *const rt::c_void,
            size_of::<Payload>(),
        );
        this
    }

    #[inline]
    pub unsafe fn ctor_Kind_u8_u8_u32_u8_T_282<Payload: Copy>(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload>(),
        );
    }

    #[inline]
    pub unsafe fn get_payload<Payload: Copy>(this: *const Self) -> *const Payload {
        &raw const (*this).payload_[0] as *const Payload
    }

    #[inline]
    pub unsafe fn ctor_Kind(this: *mut Self, kind: Type_Kind) {
        Self::ctor_Payload_Empty(this, kind, 0, 0, 0, 0, &Payload_Empty { dummy: 0 });
    }
}

const _: () = assert!(size_of::<Type>() == 24);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordType<const Bits: usize> {
    pub base: Type,
}

pub const turboshaft_kMaxInlineSetSize_02b89: i32 = 2;

pub type WordType_SubKind = u8;
pub mod word_type_sub_kind {
    pub const kRange: u8 = 0;
    pub const kSet: u8 = 1;
}

pub const turboshaft_kMaxSetSize_e2510: i32 = 8;

impl WordType<32> {
    #[inline]
    pub unsafe fn turboshaft_Set_T_Zone_ptr_375_bf3e7<const N: usize>(
        elements: *const base_SmallVector_fb147<u32, N>,
        zone: *mut Zone,
    ) -> Self {
        WordType::<32>::Set_Vector_const_u32(base_VectorOf_T_256_63da7::<u32, N>(elements), zone)
    }
}

impl WordType<64> {
    #[inline]
    pub unsafe fn turboshaft_Set_T_Zone_ptr_375_f9aa7<const N: usize>(
        elements: *const base_SmallVector_fb147<usize, N>,
        zone: *mut Zone,
    ) -> Self {
        WordType::<64>::Set_Vector_const_usize(base_VectorOf_T_256_63da7::<usize, N>(elements), zone)
    }

    #[inline]
    pub unsafe fn new<Payload: Copy>(sub_kind: WordType_SubKind, set_size: u8, payload: *const Payload) -> Self {
        Self { base: Type::new::<Payload>(WordType::<64>::turboshaft_KIND_99ce3, sub_kind, set_size, 0, 0, payload) }
    }
}

impl<const Bits: usize> WordType<Bits> {
    /// Checks
    #[inline]
    pub unsafe fn is_range(this: *const Self) -> bool { Self::sub_kind(this) == word_type_sub_kind::kRange }

    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { Self::sub_kind(this) == word_type_sub_kind::kSet }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool { *(*this).base.set_size_() == 1 }

    /// Accessors
    #[inline]
    pub unsafe fn range_from<T: Copy>(this: *const Self) -> T {
        (*Type::get_payload::<Payload_Range<T>>(this as *const Type)).min
    }

    #[inline]
    pub unsafe fn range_to<T: Copy>(this: *const Self) -> T {
        (*Type::get_payload::<Payload_Range<T>>(this as *const Type)).max
    }

    #[inline]
    pub unsafe fn range<T: Copy>(this: *const Self) -> pair<T, T> {
        pair::<T, T>::__Cr_new_T_T_155_a811d(Self::range_from::<T>(this), Self::range_to::<T>(this))
    }

    #[inline]
    pub unsafe fn set_size(this: *const Self) -> i32 { *(*this).base.set_size_() as i32 }

    #[inline]
    pub unsafe fn set_element<T: Copy>(this: *const Self, index: i32) -> T {
        *Self::set_elements::<T>(this).op_index(index as usize)
    }

    #[inline]
    pub unsafe fn set_elements<T: Copy>(this: *const Self) -> base_Vector_d161b<T> {
        if Self::set_size(this) <= turboshaft_kMaxInlineSetSize_02b89 {
            base_Vector_d161b::<T>::new_T_usize(
                &raw const (*Type::get_payload::<Payload_InlineSet<T>>(this as *const Type)).elements as *const T,
                Self::set_size(this) as usize,
            )
        } else {
            base_Vector_d161b::<T>::new_T_usize(
                (*Type::get_payload::<Payload_OutlineSet<T>>(this as *const Type)).array,
                Self::set_size(this) as usize,
            )
        }
    }

    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> WordType_SubKind { *(*this).base.sub_kind_() }

    #[inline]
    pub unsafe fn ctor<Payload: Copy, const N: u8>(
        this: *mut Self,
        sub_kind: WordType_SubKind,
        set_size: u8,
        payload: *const Payload,
    ) {
        Type::ctor_Kind_u8_u8_u32_u8_T_282::<Payload>(this as *mut Type, N, sub_kind, set_size, 0, 0, payload);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatType<const Bits: usize> {
    pub base: Type,
}

pub const turboshaft_kMaxInlineSetSize_db271: i32 = 2;

pub type FloatType_SubKind = u8;
pub mod float_type_sub_kind {
    pub const kRange: u8 = 0;
    pub const kSet: u8 = 1;
    pub const kOnlySpecialValues: u8 = 2;
}

pub const turboshaft_kMaxSetSize_a5b73: i32 = 8;

pub type FloatType_Special = u32;
pub const kNoSpecialValues: FloatType_Special = 0;
pub const kNaN: FloatType_Special = 1;
pub const kMinusZero: FloatType_Special = 2;

impl<const Bits: usize> FloatType<Bits> {
    /// Constructors
    #[inline]
    pub unsafe fn OnlySpecialValues<const N: u8>(special_values: u32) -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            rt::local!(v_1, Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty_ref::<N>(
                v_1,
                float_type_sub_kind::kOnlySpecialValues,
                0,
                special_values,
                &raw const t_2,
            );
            *v_1
        }
    }

    #[inline]
    pub unsafe fn NaN<const N: u8>() -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            rt::local!(v_1, Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty_ref::<N>(v_1, float_type_sub_kind::kOnlySpecialValues, 0, kNaN, &raw const t_2);
            *v_1
        }
    }

    #[inline]
    pub unsafe fn MinusZero<const N: u8>() -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            rt::local!(v_1, Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty_ref::<N>(
                v_1,
                float_type_sub_kind::kOnlySpecialValues,
                0,
                kMinusZero,
                &raw const t_2,
            );
            *v_1
        }
    }

    /// Checks
    #[inline]
    pub unsafe fn is_only_special_values(this: *const Self) -> bool {
        Self::sub_kind(this) == float_type_sub_kind::kOnlySpecialValues
    }

    #[inline]
    pub unsafe fn is_only_nan(this: *const Self) -> bool {
        Self::is_only_special_values(this) && Self::special_values(this) == kNaN
    }

    #[inline]
    pub unsafe fn is_only_minus_zero(this: *const Self) -> bool {
        Self::is_only_special_values(this) && Self::special_values(this) == kMinusZero
    }

    #[inline]
    pub unsafe fn is_range(this: *const Self) -> bool { Self::sub_kind(this) == float_type_sub_kind::kRange }

    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { Self::sub_kind(this) == float_type_sub_kind::kSet }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        *(*this).base.set_size_() == 1 && !Self::has_special_values(this)
    }

    #[inline]
    pub unsafe fn special_values(this: *const Self) -> u32 { *(*this).base.bitfield_() }

    #[inline]
    pub unsafe fn has_special_values(this: *const Self) -> bool { Self::special_values(this) != 0 }

    #[inline]
    pub unsafe fn has_nan(this: *const Self) -> bool { (Self::special_values(this) & kNaN) != 0 }

    #[inline]
    pub unsafe fn has_minus_zero(this: *const Self) -> bool { (Self::special_values(this) & kMinusZero) != 0 }

    /// Accessors
    #[inline]
    pub unsafe fn range_min<T: Copy>(this: *const Self) -> T {
        (*Type::get_payload::<Payload_Range<T>>(this as *const Type)).min
    }

    #[inline]
    pub unsafe fn range_max<T: Copy>(this: *const Self) -> T {
        (*Type::get_payload::<Payload_Range<T>>(this as *const Type)).max
    }

    #[inline]
    pub unsafe fn range<T: Copy>(this: *const Self) -> pair<T, T> {
        pair::<T, T>::__Cr_new_T_T_155_a811d(Self::range_min::<T>(this), Self::range_max::<T>(this))
    }

    #[inline]
    pub unsafe fn set_size(this: *const Self) -> i32 { *(*this).base.set_size_() as i32 }

    #[inline]
    pub unsafe fn set_element<T: Copy>(this: *const Self, index: i32) -> T {
        *Self::set_elements::<T>(this).op_index(index as usize)
    }

    #[inline]
    pub unsafe fn set_elements<T: Copy>(this: *const Self) -> base_Vector_d161b<T> {
        if Self::set_size(this) <= turboshaft_kMaxInlineSetSize_db271 {
            base_Vector_d161b::<T>::new_T_usize(
                &raw const (*Type::get_payload::<Payload_InlineSet<T>>(this as *const Type)).elements as *const T,
                Self::set_size(this) as usize,
            )
        } else {
            base_Vector_d161b::<T>::new_T_usize(
                (*Type::get_payload::<Payload_OutlineSet<T>>(this as *const Type)).array,
                Self::set_size(this) as usize,
            )
        }
    }

    /// Returns the minimium value of a range or set, ignoring any special values
    /// (in contrast to min() above).
    #[inline]
    pub unsafe fn range_or_set_min<T: Copy>(this: *const Self) -> T {
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            float_type_sub_kind::kRange => return Self::range_min::<T>(this),
            float_type_sub_kind::kSet => return Self::set_element::<T>(this, 0),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns the maximum value of a range or set, ignoring any special values
    /// (in contrast to max() above).
    #[inline]
    pub unsafe fn range_or_set_max<T: Copy>(this: *const Self) -> T {
        match Self::sub_kind(this) {
            float_type_sub_kind::kOnlySpecialValues => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            float_type_sub_kind::kRange => return Self::range_max::<T>(this),
            float_type_sub_kind::kSet => return Self::set_element::<T>(this, Self::set_size(this).wrapping_sub(1)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn range_or_set_minmax<T: Copy>(this: *const Self) -> pair<T, T> {
        pair::<T, T>::__Cr_new_T_T_155_a811d(Self::range_or_set_min::<T>(this), Self::range_or_set_max::<T>(this))
    }

    #[inline]
    pub unsafe fn ReplacedSpecialValues(t: *const Self, special_values: u32) -> Type {
        if special_values == 0 && Self::is_only_special_values(t) {
            return Type::None_();
        }
        let mut result = *t;
        *result.base.bitfield_() = special_values;
        result.base
    }

    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> FloatType_SubKind { *(*this).base.sub_kind_() }

    #[inline]
    pub unsafe fn ctor_Payload_Empty_ref<const N: u8>(
        this: *mut Self,
        sub_kind: FloatType_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_Empty,
    ) {
        Type::ctor_Payload_Empty(this as *mut Type, N, sub_kind, set_size, special_values, 0, payload);
    }

    #[inline]
    pub unsafe fn ctor<Payload: Copy, const N: u8>(
        this: *mut Self,
        sub_kind: FloatType_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload,
    ) {
        Type::ctor_Kind_u8_u8_u32_u8_T_282::<Payload>(
            this as *mut Type,
            N,
            sub_kind,
            set_size,
            special_values,
            0,
            payload,
        );
    }
}

impl FloatType<64> {
    #[inline]
    pub unsafe fn new<Payload: Copy>(
        sub_kind: FloatType_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload,
    ) -> Self {
        Self {
            base: Type::new::<Payload>(
                FloatType::<64>::turboshaft_KIND_275ea,
                sub_kind,
                set_size,
                special_values,
                0,
                payload,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleType {
    pub base: Type,
}

impl TupleType {
    /// Constructors
    #[inline]
    pub unsafe fn Tuple_Type_ref(element0: *const Type, element1: *const Type, zone: *mut Zone) -> Self {
        let mut p = rt::room!(Payload_OutlineSet<Type>);
        p.array = Zone::internal_AllocateArray_usize_115_76b27::<Type>(zone, 2);
        *p.array.add(0) = *element0;
        *p.array.add(1) = *element1;
        {
            rt::local!(v_1, Self);
            Self::ctor(v_1, 2, &raw const p);
            *v_1
        }
    }

    #[inline]
    pub unsafe fn Tuple(elements: base_Vector_02473<Type>, zone: *mut Zone) -> Self {
        let mut p = rt::room!(Payload_OutlineSet<Type>);
        p.array = Zone::internal_AllocateArray_usize_115_76b27::<Type>(zone, elements.size());
        for i in 0..elements.size() {
            *p.array.add(i) = *elements.op_index(i);
        }
        {
            rt::local!(v_1, Self);
            Self::ctor(v_1, elements.size() as u8, &raw const p);
            *v_1
        }
    }

    /// Accessors
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { *(*this).base.set_size_() as i32 }

    #[inline]
    pub unsafe fn element(this: *const Self, index: i32) -> *const Type {
        (*Type::get_payload::<Payload_OutlineSet<Type>>(this as *const Type)).array.offset(index as isize)
    }

    pub const KIND: Type_Kind = type_kind::kTuple;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, tuple_size: u8, payload: *const Payload_OutlineSet<Type>) {
        Type::ctor_Kind_u8_u8_u32_u8_T_282::<Payload_OutlineSet<Type>>(
            this as *mut Type,
            Self::KIND,
            0,
            tuple_size,
            0,
            0,
            payload,
        );
    }
}

impl Type {
    /// Casts
    #[inline]
    pub unsafe fn AsWord32(this: *const Self) -> *const WordType<32> { this as *const WordType<32> }

    #[inline]
    pub unsafe fn AsWord64(this: *const Self) -> *const WordType<64> { this as *const WordType<64> }

    #[inline]
    pub unsafe fn AsFloat32(this: *const Self) -> *const FloatType<32> { this as *const FloatType<32> }

    #[inline]
    pub unsafe fn AsFloat64(this: *const Self) -> *const FloatType<64> { this as *const FloatType<64> }

    #[inline]
    pub unsafe fn AsTuple(this: *const Self) -> *const TupleType { this as *const TupleType }
}

#[inline]
pub unsafe fn op_shl(stream: *mut ostream, kind: Type_Kind) -> *mut ostream {
    match kind {
        type_kind::kInvalid => return op_shl_char_traits_i8_i8_ptr(stream, c"Invalid".as_ptr()),
        type_kind::kNone => return op_shl_char_traits_i8_i8_ptr(stream, c"None".as_ptr()),
        type_kind::kWord32 => return op_shl_char_traits_i8_i8_ptr(stream, c"Word32".as_ptr()),
        type_kind::kWord64 => return op_shl_char_traits_i8_i8_ptr(stream, c"Word64".as_ptr()),
        type_kind::kFloat32 => return op_shl_char_traits_i8_i8_ptr(stream, c"Float32".as_ptr()),
        type_kind::kFloat64 => return op_shl_char_traits_i8_i8_ptr(stream, c"Float64".as_ptr()),
        type_kind::kTuple => return op_shl_char_traits_i8_i8_ptr(stream, c"Tuple".as_ptr()),
        type_kind::kAny => return op_shl_char_traits_i8_i8_ptr(stream, c"Any".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn op_shl_Type_ref(stream: *mut ostream, type_: *const Type) -> *mut ostream {
    Type::PrintTo(type_, stream);
    stream
}

#[inline]
pub unsafe fn op_eq(lhs: *const Type, rhs: *const Type) -> bool { Type::Equals(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Type {
    pub _empty: u8,
}

impl fast_hash_Type {
    #[inline]
    pub unsafe fn call(self, v: *const Type) -> usize {
        // TODO(nicohartmann@): Fix fast_hash for outline payload once this is
        // required.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}
