// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/types.cc, src/compiler/turboshaft/types.h

use crate::imports::nextafter;
use crate::lib::__algorithm::unique::{unique_f32_ptr, unique_f64_ptr, unique_u32_ptr, unique_usize_ptr};
use crate::lib::__iterator::distance::{distance_f32_ptr, distance_f64_ptr, distance_u32_ptr, distance_usize_ptr};
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::ios::{dec, hex};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::container_utils::{
    sort_SmallVector_f32_16, sort_SmallVector_f64_16, sort_SmallVector_u32_16, sort_SmallVector_u32_8,
    sort_SmallVector_usize_16, sort_SmallVector_usize_8, vector_append_21dd, vector_append_25aa, vector_append_be14,
    vector_append_cf11,
};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::small_vector::{
    SmallVector_f32_16, SmallVector_f64_16, SmallVector_u32_16, SmallVector_u32_8, SmallVector_usize_16,
    SmallVector_usize_8,
};
use crate::src::base::vector::{
    VectorOf_SmallVector_f32_16_ref, VectorOf_SmallVector_f64_16_ref, VectorOf_SmallVector_u32_8_ref,
    VectorOf_SmallVector_usize_8_ref, VectorOf_f32, VectorOf_f64, VectorOf_u32, VectorOf_usize,
    VectorOf_vector_f32_ref, VectorOf_vector_f64_ref, VectorOf_vector_u32_ref, VectorOf_vector_usize_ref, Vector_Type,
    Vector_const_f32, Vector_const_f64, Vector_const_u32, Vector_const_usize,
    base_VectorOf_SmallVector_u32_16_ref_SmallVector_u32_16_ref_256_1768d,
    base_VectorOf_SmallVector_usize_16_ref_SmallVector_usize_16_ref_256_29bdd,
};
use crate::src::common::globals::allocation_type;
use crate::src::compiler::turboshaft::type_parser::TypeParser;
use crate::src::copies::lib::__optional::optional::{__Cr_optional_Type_50ef7, optional_f32, optional_f64, optional_u32};
use crate::src::copies::lib::__utility::pair::{
    get_0_u32_u32_616, get_1_u32_u32_616, op_eq_f32_f32_f32_f32, op_eq_f64_f64_f64_f64, pair_f32_f32, pair_f64_f64,
    pair_u32_u32,
};
use crate::src::copies::lib::__vector::vector::{vector_f32, vector_f64, vector_u32};
use crate::src::copies::lib::initializer_list::{
    initializer_list_f32, initializer_list_f64, initializer_list_u32, initializer_list_usize,
};
use crate::src::copies::lib::tuple::{tie_f32_f32, tie_f64_f64, tuple_f32_ref_f32_ref, tuple_f64_ref_f64_ref};
use crate::src::handles::handles::Handle_TurboshaftType;
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::IsMinusZero;
use crate::src::objects::turboshaft_types::{TurboshaftFloat64SetType, TurboshaftWord32SetType, TurboshaftWord64SetType};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;

pub unsafe fn uint64_to_high_low(value: usize) -> pair_u32_u32 {
    pair_u32_u32::new_u32_u32_0((value >> 32) as u32, value as u32)
}

impl Type {
    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if *(*this).kind_() != *(*other).kind_() {
            return false;
        }
        match *(*this).kind_() {
            type_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            type_kind::kNone => return true,
            type_kind::kWord32 => return Word32Type::Equals(Self::AsWord32(this), Self::AsWord32(other)),
            type_kind::kWord64 => return Word64Type::Equals(Self::AsWord64(this), Self::AsWord64(other)),
            type_kind::kFloat32 => return Float32Type::Equals(Self::AsFloat32(this), Self::AsFloat32(other)),
            type_kind::kFloat64 => return Float64Type::Equals(Self::AsFloat64(this), Self::AsFloat64(other)),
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
            type_kind::kWord32 => return Word32Type::IsSubtypeOf(Self::AsWord32(this), Self::AsWord32(other)),
            type_kind::kWord64 => return Word64Type::IsSubtypeOf(Self::AsWord64(this), Self::AsWord64(other)),
            type_kind::kFloat32 => return Float32Type::IsSubtypeOf(Self::AsFloat32(this), Self::AsFloat32(other)),
            type_kind::kFloat64 => return Float64Type::IsSubtypeOf(Self::AsFloat64(this), Self::AsFloat64(other)),
            type_kind::kTuple => return TupleType::IsSubtypeOf(Self::AsTuple(this), Self::AsTuple(other)),
            type_kind::kAny => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn PrintTo(this: *const Self, stream: *mut ostream) {
        match *(*this).kind_() {
            type_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            type_kind::kNone => {
                op_shl_char_traits_i8_i8_ptr(stream, c"None".as_ptr());
            }
            type_kind::kWord32 => {
                Word32Type::PrintTo(Self::AsWord32(this), stream);
            }
            type_kind::kWord64 => {
                Word64Type::PrintTo(Self::AsWord64(this), stream);
            }
            type_kind::kFloat32 => {
                Float32Type::PrintTo(Self::AsFloat32(this), stream);
            }
            type_kind::kFloat64 => {
                Float64Type::PrintTo(Self::AsFloat64(this), stream);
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
        rt::large!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        Self::PrintTo(this, os as *mut ostream);
        op_shl_char_traits_i8(os as *mut ostream, b'\n' as i8);
    }

    // static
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
                return Word32Type::LeastUpperBound(Self::AsWord32(lhs), Self::AsWord32(rhs), zone).base;
            }
            type_kind::kWord64 => {
                return Word64Type::LeastUpperBound(Self::AsWord64(lhs), Self::AsWord64(rhs), zone).base;
            }
            type_kind::kFloat32 => {
                return Float32Type::LeastUpperBound(Self::AsFloat32(lhs), Self::AsFloat32(rhs), zone).base;
            }
            type_kind::kFloat64 => {
                return Float64Type::LeastUpperBound(Self::AsFloat64(lhs), Self::AsFloat64(rhs), zone).base;
            }
            type_kind::kTuple => return TupleType::LeastUpperBound(Self::AsTuple(lhs), Self::AsTuple(rhs), zone),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ParseFromString(str_: *const string_view, zone: *mut Zone) -> __Cr_optional_Type_50ef7 {
        let mut parser = TypeParser::new(*str_, zone);
        TypeParser::Parse(&raw mut parser)
    }

    pub unsafe fn AllocateOnHeap(this: *const Self, factory: *mut Factory) -> Handle_TurboshaftType {
        match *(*this).kind_() {
            type_kind::kInvalid => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            type_kind::kNone => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            type_kind::kWord32 => return Word32Type::AllocateOnHeap(Self::AsWord32(this), factory),
            type_kind::kWord64 => return Word64Type::AllocateOnHeap(Self::AsWord64(this), factory),
            type_kind::kFloat32 => return Float32Type::AllocateOnHeap(Self::AsFloat32(this), factory),
            type_kind::kFloat64 => return Float64Type::AllocateOnHeap(Self::AsFloat64(this), factory),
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

impl Word32Type {
    pub unsafe fn Contains(this: *const Self, value: u32) -> bool {
        match Self::sub_kind(this) {
            word32_type_sub_kind::kRange => {
                if Self::is_wrapping(this) {
                    return Self::range_to(this) >= value || Self::range_from(this) <= value;
                }
                return Self::range_from(this) <= value && value <= Self::range_to(this);
            }
            word32_type_sub_kind::kSet => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) == value {
                        return true;
                    }
                }
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word64Type {
    pub unsafe fn Contains(this: *const Self, value: usize) -> bool {
        match Self::sub_kind(this) {
            word64_type_sub_kind::kRange => {
                if Self::is_wrapping(this) {
                    return Self::range_to(this) >= value || Self::range_from(this) <= value;
                }
                return Self::range_from(this) <= value && value <= Self::range_to(this);
            }
            word64_type_sub_kind::kSet => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) == value {
                        return true;
                    }
                }
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word32Type {
    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        match Self::sub_kind(this) {
            word32_type_sub_kind::kRange => {
                return (Self::range_from(this) == Self::range_from(other)
                    && Self::range_to(this) == Self::range_to(other))
                    || (Self::is_any(this) && Self::is_any(other));
            }
            word32_type_sub_kind::kSet => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) != Self::set_element(other, i) {
                        return false;
                    }
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word64Type {
    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        match Self::sub_kind(this) {
            word64_type_sub_kind::kRange => {
                return (Self::range_from(this) == Self::range_from(other)
                    && Self::range_to(this) == Self::range_to(other))
                    || (Self::is_any(this) && Self::is_any(other));
            }
            word64_type_sub_kind::kSet => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) != Self::set_element(other, i) {
                        return false;
                    }
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word32Type {
    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Self) -> bool {
        if Self::is_any(other) {
            return true;
        }
        match Self::sub_kind(this) {
            word32_type_sub_kind::kRange => {
                if Self::is_set(other) {
                    return false;
                }
                if Self::is_wrapping(this) == Self::is_wrapping(other) {
                    return Self::range_from(this) >= Self::range_from(other)
                        && Self::range_to(this) <= Self::range_to(other);
                }
                return !Self::is_wrapping(this)
                    && (Self::range_to(this) <= Self::range_to(other)
                        || Self::range_from(this) >= Self::range_from(other));
            }
            word32_type_sub_kind::kSet => {
                if Self::is_set(other) && Self::set_size(this) > Self::set_size(other) {
                    return false;
                }
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if !Self::Contains(other, Self::set_element(this, i)) {
                        return false;
                    }
                    i = i.wrapping_add(1);
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word64Type {
    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Self) -> bool {
        if Self::is_any(other) {
            return true;
        }
        match Self::sub_kind(this) {
            word64_type_sub_kind::kRange => {
                if Self::is_set(other) {
                    return false;
                }
                if Self::is_wrapping(this) == Self::is_wrapping(other) {
                    return Self::range_from(this) >= Self::range_from(other)
                        && Self::range_to(this) <= Self::range_to(other);
                }
                return !Self::is_wrapping(this)
                    && (Self::range_to(this) <= Self::range_to(other)
                        || Self::range_from(this) >= Self::range_from(other));
            }
            word64_type_sub_kind::kSet => {
                if Self::is_set(other) && Self::set_size(this) > Self::set_size(other) {
                    return false;
                }
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if !Self::Contains(other, Self::set_element(this, i)) {
                        return false;
                    }
                    i = i.wrapping_add(1);
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn LeastUpperBoundFromRanges_32_u32(
    l_from: u32,
    l_to: u32,
    r_from: u32,
    r_to: u32,
    zone: *mut Zone,
) -> Word32Type {
    let lhs_wrapping: bool = l_to < l_from;
    let rhs_wrapping: bool = r_to < r_from;
    // Case 1: Both ranges non-wrapping
    // lhs ---|XXX|--  --|XXX|---  -|XXXXXX|-  ---|XX|--- -|XX|------
    // rhs -|XXX|----  ----|XXX|-  ---|XX|---  -|XXXXXX|- ------|XX|-
    // ==> -|XXXXX|--  --|XXXXX|-  -|XXXXXX|-  -|XXXXXX|- -|XXXXXXX|-
    if !lhs_wrapping && !rhs_wrapping {
        return Word32Type::Range(l_from.min(r_from), l_to.max(r_to), zone);
    }
    // Case 2: Both ranges wrapping
    // lhs XXX|----|XXX   X|---|XXXXXX   XXXXXX|---|X   XX|--|XXXXXX
    // rhs X|---|XXXXXX   XXX|----|XXX   XX|--|XXXXXX   XXXXXX|--|XX
    // ==> XXX|-|XXXXXX   XXX|-|XXXXXX   XXXXXXXXXXXX   XXXXXXXXXXXX
    if lhs_wrapping && rhs_wrapping {
        let from: u32 = l_from.min(r_from);
        let to: u32 = l_to.max(r_to);
        if to >= from {
            return Word32Type::Any();
        }
        let result = Word32Type::Range(from, to, zone);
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
            return Word32Type::Range(l_from, l_to, zone);
        }
        if r_to >= l_from {
            return Word32Type::Any();
        }
        let result = Word32Type::Range(l_from, r_to, zone);
        result
    } else if r_to >= l_from {
        if r_from >= l_from {
            return Word32Type::Range(l_from, l_to, zone);
        }
        let result = Word32Type::Range(r_from, l_to, zone);
        result
    } else {
        let df: u32 = r_from.wrapping_sub(l_to);
        let dt: u32 = l_from.wrapping_sub(r_to);
        let result: Word32Type =
            if df > dt { Word32Type::Range(r_from, l_to, zone) } else { Word32Type::Range(l_from, r_to, zone) };
        result
    }
}

pub unsafe fn LeastUpperBoundFromRanges_64_usize(
    l_from: usize,
    l_to: usize,
    r_from: usize,
    r_to: usize,
    zone: *mut Zone,
) -> Word64Type {
    let lhs_wrapping: bool = l_to < l_from;
    let rhs_wrapping: bool = r_to < r_from;
    // Case 1: Both ranges non-wrapping
    // lhs ---|XXX|--  --|XXX|---  -|XXXXXX|-  ---|XX|--- -|XX|------
    // rhs -|XXX|----  ----|XXX|-  ---|XX|---  -|XXXXXX|- ------|XX|-
    // ==> -|XXXXX|--  --|XXXXX|-  -|XXXXXX|-  -|XXXXXX|- -|XXXXXXX|-
    if !lhs_wrapping && !rhs_wrapping {
        return Word64Type::Range(l_from.min(r_from), l_to.max(r_to), zone);
    }
    // Case 2: Both ranges wrapping
    // lhs XXX|----|XXX   X|---|XXXXXX   XXXXXX|---|X   XX|--|XXXXXX
    // rhs X|---|XXXXXX   XXX|----|XXX   XX|--|XXXXXX   XXXXXX|--|XX
    // ==> XXX|-|XXXXXX   XXX|-|XXXXXX   XXXXXXXXXXXX   XXXXXXXXXXXX
    if lhs_wrapping && rhs_wrapping {
        let from: usize = l_from.min(r_from);
        let to: usize = l_to.max(r_to);
        if to >= from {
            return Word64Type::Any();
        }
        let result = Word64Type::Range(from, to, zone);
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
            return Word64Type::Range(l_from, l_to, zone);
        }
        if r_to >= l_from {
            return Word64Type::Any();
        }
        let result = Word64Type::Range(l_from, r_to, zone);
        result
    } else if r_to >= l_from {
        if r_from >= l_from {
            return Word64Type::Range(l_from, l_to, zone);
        }
        let result = Word64Type::Range(r_from, l_to, zone);
        result
    } else {
        let df: usize = r_from.wrapping_sub(l_to);
        let dt: usize = l_from.wrapping_sub(r_to);
        let result: Word64Type =
            if df > dt { Word64Type::Range(r_from, l_to, zone) } else { Word64Type::Range(l_from, r_to, zone) };
        result
    }
}

impl Word32Type {
    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        if Self::is_set(lhs) {
            if !Self::is_set(rhs) {
                if Self::set_size(lhs) == 1 {
                    let e = Self::set_element(lhs, 0);
                    if Self::is_wrapping(rhs) {
                        // If {rhs} already contains e, {rhs} is the upper bound.
                        if e <= Self::range_to(rhs) || Self::range_from(rhs) <= e {
                            return *rhs;
                        }
                        return if e.wrapping_sub(Self::range_to(rhs)) < Self::range_from(rhs).wrapping_sub(e) {
                            Self::Range(Self::range_from(rhs), e, zone)
                        } else {
                            Self::Range(e, Self::range_to(rhs), zone)
                        };
                    }
                    return Self::Range(e.min(Self::range_from(rhs)), e.max(Self::range_to(rhs)), zone);
                }
                // TODO(nicohartmann@): A wrapping range may be a better fit in some
                // cases.
                return LeastUpperBoundFromRanges_32_u32(
                    Self::unsigned_min(lhs),
                    Self::unsigned_max(lhs),
                    Self::range_from(rhs),
                    Self::range_to(rhs),
                    zone,
                );
            }
            // Both sides are sets. We try to construct the combined set.
            rt::large!(result_elements, SmallVector_u32_16);
            SmallVector_u32_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            vector_append_25aa(result_elements, Self::set_elements(lhs));
            vector_append_25aa(result_elements, Self::set_elements(rhs));
            sort_SmallVector_u32_16(result_elements);
            let it =
                unique_u32_ptr(SmallVector_u32_16::begin(result_elements), SmallVector_u32_16::end(result_elements));
            SmallVector_u32_16::pop_back(
                result_elements,
                distance_u32_ptr(it, SmallVector_u32_16::end(result_elements)) as usize,
            );
            if SmallVector_u32_16::size(result_elements) <= Self::kMaxSetSize as usize {
                return Self::Set_16(result_elements, zone);
            }
            // We have to construct a range instead.
            // TODO(nicohartmann@): A wrapping range may be a better fit in some cases.
            return Self::Range(
                *SmallVector_u32_16::front(result_elements),
                *SmallVector_u32_16::back(result_elements),
                zone,
            );
        } else if Self::is_set(rhs) {
            return Self::LeastUpperBound(rhs, lhs, zone);
        }
        // Both sides are ranges.
        LeastUpperBoundFromRanges_32_u32(
            Self::range_from(lhs),
            Self::range_to(lhs),
            Self::range_from(rhs),
            Self::range_to(rhs),
            zone,
        )
    }
}

impl Word64Type {
    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        if Self::is_set(lhs) {
            if !Self::is_set(rhs) {
                if Self::set_size(lhs) == 1 {
                    let e = Self::set_element(lhs, 0);
                    if Self::is_wrapping(rhs) {
                        // If {rhs} already contains e, {rhs} is the upper bound.
                        if e <= Self::range_to(rhs) || Self::range_from(rhs) <= e {
                            return *rhs;
                        }
                        return if e.wrapping_sub(Self::range_to(rhs)) < Self::range_from(rhs).wrapping_sub(e) {
                            Self::Range(Self::range_from(rhs), e, zone)
                        } else {
                            Self::Range(e, Self::range_to(rhs), zone)
                        };
                    }
                    return Self::Range(e.min(Self::range_from(rhs)), e.max(Self::range_to(rhs)), zone);
                }
                // TODO(nicohartmann@): A wrapping range may be a better fit in some
                // cases.
                return LeastUpperBoundFromRanges_64_usize(
                    Self::unsigned_min(lhs),
                    Self::unsigned_max(lhs),
                    Self::range_from(rhs),
                    Self::range_to(rhs),
                    zone,
                );
            }
            // Both sides are sets. We try to construct the combined set.
            rt::large!(result_elements, SmallVector_usize_16);
            SmallVector_usize_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            vector_append_be14(result_elements, Self::set_elements(lhs));
            vector_append_be14(result_elements, Self::set_elements(rhs));
            sort_SmallVector_usize_16(result_elements);
            let it = unique_usize_ptr(
                SmallVector_usize_16::begin(result_elements),
                SmallVector_usize_16::end(result_elements),
            );
            SmallVector_usize_16::pop_back(
                result_elements,
                distance_usize_ptr(it, SmallVector_usize_16::end(result_elements)) as usize,
            );
            if SmallVector_usize_16::size(result_elements) <= Self::kMaxSetSize as usize {
                return Self::Set_16(result_elements, zone);
            }
            // We have to construct a range instead.
            // TODO(nicohartmann@): A wrapping range may be a better fit in some cases.
            return Self::Range(
                *SmallVector_usize_16::front(result_elements),
                *SmallVector_usize_16::back(result_elements),
                zone,
            );
        } else if Self::is_set(rhs) {
            return Self::LeastUpperBound(rhs, lhs, zone);
        }
        // Both sides are ranges.
        LeastUpperBoundFromRanges_64_usize(
            Self::range_from(lhs),
            Self::range_to(lhs),
            Self::range_from(rhs),
            Self::range_to(rhs),
            zone,
        )
    }
}

impl Word32Type {
    pub unsafe fn Intersect(
        lhs: *const Self,
        rhs: *const Self,
        resolution_mode: Type_ResolutionMode,
        zone: *mut Zone,
    ) -> Type {
        if Self::is_any(lhs) {
            return (*rhs).base;
        }
        if Self::is_any(rhs) {
            return (*lhs).base;
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::large!(result_elements, SmallVector_u32_16);
            SmallVector_u32_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element(x, i);
                if Self::Contains(y, element) {
                    SmallVector_u32_16::push_back(result_elements, element);
                }
                i = i.wrapping_add(1);
            }
            if SmallVector_u32_16::empty(result_elements) {
                return Type::None_();
            }
            return Self::Set_16(result_elements, zone).base;
        }
        let lhs_wrapping = Self::is_wrapping(lhs);
        if !lhs_wrapping && !Self::is_wrapping(rhs) {
            let result_from: u32 = Self::range_from(lhs).max(Self::range_from(rhs));
            let result_to: u32 = Self::range_to(lhs).min(Self::range_to(rhs));
            return if result_to < result_from {
                Type::None_()
            } else {
                Self::Range(result_from, result_to, zone).base
            };
        }
        if lhs_wrapping && Self::is_wrapping(rhs) {
            // Intersection of wrapping ranges:
            // Case 1:
            // lhs: |-------|         |-------------|
            //           lhs_to    lhs_from
            //
            // rhs: |------------|         |--------|
            //                rhs_to    rhs_from
            //
            // res: |-------|              |--------|
            if Self::range_to(lhs) < Self::range_from(rhs) && Self::range_to(rhs) < Self::range_from(lhs) {
                let result_from: u32 = Self::range_from(lhs).max(Self::range_from(rhs));
                let result_to: u32 = Self::range_to(lhs).min(Self::range_to(rhs));
                let result = Self::Range(result_from, result_to, zone);
                return result.base;
            }
            match resolution_mode {
                type_resolution_mode::kPreciseOrInvalid => return Type::Invalid(),
                type_resolution_mode::kOverApproximate => {
                    // Both lhs and rhs are valid overapproximations. Pick the smaller one.
                    let lhs_size: u32 = u32::MAX
                        .wrapping_sub(Self::range_from(lhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to(lhs).wrapping_add(1));
                    let rhs_size: u32 = u32::MAX
                        .wrapping_sub(Self::range_from(rhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to(rhs).wrapping_add(1));
                    if lhs_size < rhs_size {
                        return (*lhs).base;
                    }
                    if rhs_size < lhs_size {
                        return (*rhs).base;
                    }
                    return (*if Self::range_from(lhs) <= Self::range_from(rhs) { lhs } else { rhs }).base;
                }
                type_resolution_mode::kGreatestLowerBound => {
                    // The wrapping part [0, min(to1, to2)] U [max(from1, from2), max] is a
                    // valid maximal representable lower bound (under-approximation).
                    return Self::Range(
                        Self::range_from(lhs).max(Self::range_from(rhs)),
                        Self::range_to(lhs).min(Self::range_to(rhs)),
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
        let subrange_low =
            Self::Intersect(y, &Self::Range(0, Self::range_to(x), zone), type_resolution_mode::kPreciseOrInvalid, zone);
        let subrange_high = Self::Intersect(
            y,
            &Self::Range(Self::range_from(x), u32::MAX, zone),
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
                return (*if Self::unsigned_max(&raw const s_l).wrapping_sub(Self::unsigned_min(&raw const s_l))
                    < Self::unsigned_max(&raw const s_h).wrapping_sub(Self::unsigned_min(&raw const s_h))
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
}

impl Word64Type {
    pub unsafe fn Intersect(
        lhs: *const Self,
        rhs: *const Self,
        resolution_mode: Type_ResolutionMode,
        zone: *mut Zone,
    ) -> Type {
        if Self::is_any(lhs) {
            return (*rhs).base;
        }
        if Self::is_any(rhs) {
            return (*lhs).base;
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::large!(result_elements, SmallVector_usize_16);
            SmallVector_usize_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element(x, i);
                if Self::Contains(y, element) {
                    SmallVector_usize_16::push_back(result_elements, element);
                }
                i = i.wrapping_add(1);
            }
            if SmallVector_usize_16::empty(result_elements) {
                return Type::None_();
            }
            return Self::Set_16(result_elements, zone).base;
        }
        let lhs_wrapping = Self::is_wrapping(lhs);
        if !lhs_wrapping && !Self::is_wrapping(rhs) {
            let result_from: usize = Self::range_from(lhs).max(Self::range_from(rhs));
            let result_to: usize = Self::range_to(lhs).min(Self::range_to(rhs));
            return if result_to < result_from {
                Type::None_()
            } else {
                Self::Range(result_from, result_to, zone).base
            };
        }
        if lhs_wrapping && Self::is_wrapping(rhs) {
            // Intersection of wrapping ranges:
            // Case 1:
            // lhs: |-------|         |-------------|
            //           lhs_to    lhs_from
            //
            // rhs: |------------|         |--------|
            //                rhs_to    rhs_from
            //
            // res: |-------|              |--------|
            if Self::range_to(lhs) < Self::range_from(rhs) && Self::range_to(rhs) < Self::range_from(lhs) {
                let result_from: usize = Self::range_from(lhs).max(Self::range_from(rhs));
                let result_to: usize = Self::range_to(lhs).min(Self::range_to(rhs));
                let result = Self::Range(result_from, result_to, zone);
                return result.base;
            }
            match resolution_mode {
                type_resolution_mode::kPreciseOrInvalid => return Type::Invalid(),
                type_resolution_mode::kOverApproximate => {
                    // Both lhs and rhs are valid overapproximations. Pick the smaller one.
                    let lhs_size: usize = usize::MAX
                        .wrapping_sub(Self::range_from(lhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to(lhs).wrapping_add(1));
                    let rhs_size: usize = usize::MAX
                        .wrapping_sub(Self::range_from(rhs))
                        .wrapping_add(1)
                        .wrapping_add(Self::range_to(rhs).wrapping_add(1));
                    if lhs_size < rhs_size {
                        return (*lhs).base;
                    }
                    if rhs_size < lhs_size {
                        return (*rhs).base;
                    }
                    return (*if Self::range_from(lhs) <= Self::range_from(rhs) { lhs } else { rhs }).base;
                }
                type_resolution_mode::kGreatestLowerBound => {
                    // The wrapping part [0, min(to1, to2)] U [max(from1, from2), max] is a
                    // valid maximal representable lower bound (under-approximation).
                    return Self::Range(
                        Self::range_from(lhs).max(Self::range_from(rhs)),
                        Self::range_to(lhs).min(Self::range_to(rhs)),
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
        let subrange_low =
            Self::Intersect(y, &Self::Range(0, Self::range_to(x), zone), type_resolution_mode::kPreciseOrInvalid, zone);
        let subrange_high = Self::Intersect(
            y,
            &Self::Range(Self::range_from(x), usize::MAX, zone),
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
                return Self::LeastUpperBound(&raw const s_l, &raw const s_h, zone).base;
            }
            type_resolution_mode::kGreatestLowerBound => {
                return (*if Self::unsigned_max(&raw const s_l).wrapping_sub(Self::unsigned_min(&raw const s_l))
                    < Self::unsigned_max(&raw const s_h).wrapping_sub(Self::unsigned_min(&raw const s_h))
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
}

impl Word32Type {
    pub unsafe fn PrintTo(this: *const Self, stream: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(stream, c"Word32".as_ptr());
        match Self::sub_kind(this) {
            word32_type_sub_kind::kRange => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::__Cr_op_shl_fn_912af(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_u32(
                                    ostream::__Cr_op_shl_fn_912af(
                                        op_shl_char_traits_i8_i8_ptr(stream, c"[0x".as_ptr()),
                                        Some(hex),
                                    ),
                                    Self::range_from(this),
                                ),
                                c", 0x".as_ptr(),
                            ),
                            Self::range_to(this),
                        ),
                        Some(dec),
                    ),
                    c"]".as_ptr(),
                );
            }
            word32_type_sub_kind::kSet => {
                ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(stream, c"{".as_ptr()), Some(hex));
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, if i == 0 { c"0x".as_ptr() } else { c", 0x".as_ptr() });
                    ostream::op_shl_u32(stream, Self::set_element(this, i));
                    i = i.wrapping_add(1);
                }
                op_shl_char_traits_i8_i8_ptr(ostream::__Cr_op_shl_fn_912af(stream, Some(dec)), c"}".as_ptr());
            }
            _ => {}
        }
    }
}

impl Word64Type {
    pub unsafe fn PrintTo(this: *const Self, stream: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(stream, c"Word64".as_ptr());
        match Self::sub_kind(this) {
            word64_type_sub_kind::kRange => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::__Cr_op_shl_fn_912af(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    ostream::__Cr_op_shl_fn_912af(
                                        op_shl_char_traits_i8_i8_ptr(stream, c"[0x".as_ptr()),
                                        Some(hex),
                                    ),
                                    Self::range_from(this),
                                ),
                                c", 0x".as_ptr(),
                            ),
                            Self::range_to(this),
                        ),
                        Some(dec),
                    ),
                    c"]".as_ptr(),
                );
            }
            word64_type_sub_kind::kSet => {
                ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(stream, c"{".as_ptr()), Some(hex));
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, if i == 0 { c"0x".as_ptr() } else { c", 0x".as_ptr() });
                    ostream::op_shl_usize(stream, Self::set_element(this, i));
                    i = i.wrapping_add(1);
                }
                op_shl_char_traits_i8_i8_ptr(ostream::__Cr_op_shl_fn_912af(stream, Some(dec)), c"}".as_ptr());
            }
            _ => {}
        }
    }
}

impl Word32Type {
    pub unsafe fn AllocateOnHeap(this: *const Self, factory: *mut Factory) -> Handle_TurboshaftType {
        if Self::is_range(this) {
            Handle_TurboshaftType::new_TurboshaftWord32RangeType(Factory::NewTurboshaftWord32RangeType(
                factory,
                Self::range_from(this),
                Self::range_to(this),
                allocation_type::kYoung,
            ))
        } else {
            let result =
                Factory::NewTurboshaftWord32SetType(factory, Self::set_size(this) as u32, allocation_type::kYoung);
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                TurboshaftWord32SetType::set_elements(result.op_arrow().op_arrow(), i, Self::set_element(this, i));
                i = i.wrapping_add(1);
            }
            Handle_TurboshaftType::new_TurboshaftWord32SetType(result)
        }
    }
}

impl Word64Type {
    pub unsafe fn AllocateOnHeap(this: *const Self, factory: *mut Factory) -> Handle_TurboshaftType {
        if Self::is_range(this) {
            let parts = uint64_to_high_low(Self::range_from(this));
            let from_high: *const u32 = get_0_u32_u32_616(&raw const parts);
            let from_low: *const u32 = get_1_u32_u32_616(&raw const parts);
            let parts_2 = uint64_to_high_low(Self::range_to(this));
            let to_high: *const u32 = get_0_u32_u32_616(&raw const parts_2);
            let to_low: *const u32 = get_1_u32_u32_616(&raw const parts_2);
            Handle_TurboshaftType::new_TurboshaftWord64RangeType(Factory::NewTurboshaftWord64RangeType(
                factory,
                *from_high,
                *from_low,
                *to_high,
                *to_low,
                allocation_type::kYoung,
            ))
        } else {
            let result =
                Factory::NewTurboshaftWord64SetType(factory, Self::set_size(this) as u32, allocation_type::kYoung);
            let mut i: i32 = 0;
            while i < Self::set_size(this) {
                let parts_3 = uint64_to_high_low(Self::set_element(this, i));
                let high: *const u32 = get_0_u32_u32_616(&raw const parts_3);
                let low: *const u32 = get_1_u32_u32_616(&raw const parts_3);
                TurboshaftWord64SetType::set_elements_high(result.op_arrow().op_arrow(), i, *high);
                TurboshaftWord64SetType::set_elements_low(result.op_arrow().op_arrow(), i, *low);
                i = i.wrapping_add(1);
            }
            Handle_TurboshaftType::new_TurboshaftWord64SetType(result)
        }
    }
}

impl Float32Type {
    pub unsafe fn Contains(this: *const Self, value: f32) -> bool {
        if IsMinusZero(value as f64) {
            return Self::has_minus_zero(this);
        }
        if isnan(value) {
            return Self::has_nan(this);
        }
        match Self::sub_kind(this) {
            float32_type_sub_kind::kOnlySpecialValues => return false,
            float32_type_sub_kind::kRange => return Self::range_min(this) <= value && value <= Self::range_max(this),
            float32_type_sub_kind::kSet => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) == value {
                        return true;
                    }
                }
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float64Type {
    pub unsafe fn Contains(this: *const Self, value: f64) -> bool {
        if IsMinusZero(value) {
            return Self::has_minus_zero(this);
        }
        if isnan_f64(value) {
            return Self::has_nan(this);
        }
        match Self::sub_kind(this) {
            float64_type_sub_kind::kOnlySpecialValues => return false,
            float64_type_sub_kind::kRange => return Self::range_min(this) <= value && value <= Self::range_max(this),
            float64_type_sub_kind::kSet => {
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) == value {
                        return true;
                    }
                }
                return false;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float32Type {
    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        if Self::special_values(this) != Self::special_values(other) {
            return false;
        }
        match Self::sub_kind(this) {
            float32_type_sub_kind::kOnlySpecialValues => return true,
            float32_type_sub_kind::kRange => return op_eq_f32_f32_f32_f32(Self::range(this), Self::range(other)),
            float32_type_sub_kind::kSet => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) != Self::set_element(other, i) {
                        return false;
                    }
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float64Type {
    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if Self::sub_kind(this) != Self::sub_kind(other) {
            return false;
        }
        if Self::special_values(this) != Self::special_values(other) {
            return false;
        }
        match Self::sub_kind(this) {
            float64_type_sub_kind::kOnlySpecialValues => return true,
            float64_type_sub_kind::kRange => return op_eq_f64_f64_f64_f64(Self::range(this), Self::range(other)),
            float64_type_sub_kind::kSet => {
                if Self::set_size(this) != Self::set_size(other) {
                    return false;
                }
                for i in 0..Self::set_size(this) {
                    if Self::set_element(this, i) != Self::set_element(other, i) {
                        return false;
                    }
                }
                return true;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float32Type {
    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Self) -> bool {
        if (Self::special_values(this) & !Self::special_values(other)) != 0 {
            return false;
        }
        match Self::sub_kind(this) {
            float32_type_sub_kind::kOnlySpecialValues => return true,
            float32_type_sub_kind::kRange => {
                if !Self::is_range(other) {
                    return false;
                }
                return Self::range_min(other) <= Self::range_min(this)
                    && Self::range_max(this) <= Self::range_max(other);
            }
            float32_type_sub_kind::kSet => {
                match Self::sub_kind(other) {
                    float32_type_sub_kind::kOnlySpecialValues => return false,
                    float32_type_sub_kind::kRange => {
                        return Self::range_min(other) <= Self::min(this) && Self::max(this) <= Self::range_max(other);
                    }
                    float32_type_sub_kind::kSet => {
                        let mut i: i32 = 0;
                        while i < Self::set_size(this) {
                            if !Self::Contains(other, Self::set_element(this, i)) {
                                return false;
                            }
                            i = i.wrapping_add(1);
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
}

impl Float64Type {
    pub unsafe fn IsSubtypeOf(this: *const Self, other: *const Self) -> bool {
        if (Self::special_values(this) & !Self::special_values(other)) != 0 {
            return false;
        }
        match Self::sub_kind(this) {
            float64_type_sub_kind::kOnlySpecialValues => return true,
            float64_type_sub_kind::kRange => {
                if !Self::is_range(other) {
                    return false;
                }
                return Self::range_min(other) <= Self::range_min(this)
                    && Self::range_max(this) <= Self::range_max(other);
            }
            float64_type_sub_kind::kSet => {
                match Self::sub_kind(other) {
                    float64_type_sub_kind::kOnlySpecialValues => return false,
                    float64_type_sub_kind::kRange => {
                        return Self::range_min(other) <= Self::min(this) && Self::max(this) <= Self::range_max(other);
                    }
                    float64_type_sub_kind::kSet => {
                        let mut i: i32 = 0;
                        while i < Self::set_size(this) {
                            if !Self::Contains(other, Self::set_element(this, i)) {
                                return false;
                            }
                            i = i.wrapping_add(1);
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
}

impl Float32Type {
    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        let special_values: u32 = Self::special_values(lhs) | Self::special_values(rhs);
        if Self::is_any(lhs) || Self::is_any(rhs) {
            return Self::Any(special_values);
        }
        let lhs_finite: bool = Self::is_set(lhs) || Self::is_only_special_values(lhs);
        let rhs_finite: bool = Self::is_set(rhs) || Self::is_only_special_values(rhs);
        if lhs_finite && rhs_finite {
            rt::large!(result_elements, SmallVector_f32_16);
            SmallVector_f32_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            if Self::is_set(lhs) {
                vector_append_cf11(result_elements, Self::set_elements(lhs));
            }
            if Self::is_set(rhs) {
                vector_append_cf11(result_elements, Self::set_elements(rhs));
            }
            if SmallVector_f32_16::empty(result_elements) {
                return Self::OnlySpecialValues(special_values);
            }
            sort_SmallVector_f32_16(result_elements);
            let it =
                unique_f32_ptr(SmallVector_f32_16::begin(result_elements), SmallVector_f32_16::end(result_elements));
            SmallVector_f32_16::pop_back(
                result_elements,
                distance_f32_ptr(it, SmallVector_f32_16::end(result_elements)) as usize,
            );
            if SmallVector_f32_16::size(result_elements) <= Self::kMaxSetSize as usize {
                return Self::Set_16(result_elements, special_values, zone);
            }
            return Self::Range_u32(
                *SmallVector_f32_16::front(result_elements),
                *SmallVector_f32_16::back(result_elements),
                special_values,
                zone,
            );
        } else if Self::is_only_special_values(lhs) {
            return *Type::AsFloat_32(&Self::ReplacedSpecialValues(rhs, special_values));
        } else if Self::is_only_special_values(rhs) {
            return *Type::AsFloat_32(&Self::ReplacedSpecialValues(lhs, special_values));
        }
        // We need to construct a range.
        let result_min: f32 = rt::min(Self::range_or_set_min(lhs), Self::range_or_set_min(rhs));
        let result_max: f32 = rt::max(Self::range_or_set_max(lhs), Self::range_or_set_max(rhs));
        Self::Range_u32(result_min, result_max, special_values, zone)
    }
}

impl Float64Type {
    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Self {
        let special_values: u32 = Self::special_values(lhs) | Self::special_values(rhs);
        if Self::is_any(lhs) || Self::is_any(rhs) {
            return Self::Any(special_values);
        }
        let lhs_finite: bool = Self::is_set(lhs) || Self::is_only_special_values(lhs);
        let rhs_finite: bool = Self::is_set(rhs) || Self::is_only_special_values(rhs);
        if lhs_finite && rhs_finite {
            rt::large!(result_elements, SmallVector_f64_16);
            SmallVector_f64_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            if Self::is_set(lhs) {
                vector_append_21dd(result_elements, Self::set_elements(lhs));
            }
            if Self::is_set(rhs) {
                vector_append_21dd(result_elements, Self::set_elements(rhs));
            }
            if SmallVector_f64_16::empty(result_elements) {
                return Self::OnlySpecialValues(special_values);
            }
            sort_SmallVector_f64_16(result_elements);
            let it =
                unique_f64_ptr(SmallVector_f64_16::begin(result_elements), SmallVector_f64_16::end(result_elements));
            SmallVector_f64_16::pop_back(
                result_elements,
                distance_f64_ptr(it, SmallVector_f64_16::end(result_elements)) as usize,
            );
            if SmallVector_f64_16::size(result_elements) <= Self::kMaxSetSize as usize {
                return Self::Set_16(result_elements, special_values, zone);
            }
            return Self::Range_u32(
                *SmallVector_f64_16::front(result_elements),
                *SmallVector_f64_16::back(result_elements),
                special_values,
                zone,
            );
        } else if Self::is_only_special_values(lhs) {
            return *Type::AsFloat_64(&Self::ReplacedSpecialValues(rhs, special_values));
        } else if Self::is_only_special_values(rhs) {
            return *Type::AsFloat_64(&Self::ReplacedSpecialValues(lhs, special_values));
        }
        // We need to construct a range.
        let result_min: f64 = rt::min(Self::range_or_set_min(lhs), Self::range_or_set_min(rhs));
        let result_max: f64 = rt::max(Self::range_or_set_max(lhs), Self::range_or_set_max(rhs));
        Self::Range_u32(result_min, result_max, special_values, zone)
    }
}

impl Float32Type {
    pub unsafe fn Intersect(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        let special_values: u32 = Self::special_values(lhs) & Self::special_values(rhs);
        if Self::is_any(lhs) {
            return Self::ReplacedSpecialValues(rhs, special_values);
        }
        if Self::is_any(rhs) {
            return Self::ReplacedSpecialValues(lhs, special_values);
        }
        if Self::is_only_special_values(lhs) || Self::is_only_special_values(rhs) {
            return if special_values != 0 { Self::OnlySpecialValues(special_values).base } else { Type::None_() };
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::large!(result_elements, SmallVector_f32_16);
            SmallVector_f32_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element(x, i);
                if Self::Contains(y, element) {
                    SmallVector_f32_16::push_back(result_elements, element);
                }
                i = i.wrapping_add(1);
            }
            if SmallVector_f32_16::empty(result_elements) {
                return if special_values != 0 { Self::OnlySpecialValues(special_values).base } else { Type::None_() };
            }
            return Self::Set_16(result_elements, special_values, zone).base;
        }
        let result_min: f32 = rt::max(Self::min(lhs), Self::min(rhs));
        let result_max: f32 = rt::min(Self::max(lhs), Self::max(rhs));
        if result_min < result_max {
            return Self::Range_u32(result_min, result_max, special_values, zone).base;
        } else if result_min == result_max {
            return Self::Set_initializer_list_f32_ref(
                initializer_list_f32 { __begin_: &[result_min] as *const [f32; 1] as *const f32, __size_: 1 },
                special_values,
                zone,
            )
            .base;
        }
        if special_values != 0 { Self::OnlySpecialValues(special_values).base } else { Type::None_() }
    }
}

impl Float64Type {
    pub unsafe fn Intersect(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        let special_values: u32 = Self::special_values(lhs) & Self::special_values(rhs);
        if Self::is_any(lhs) {
            return Self::ReplacedSpecialValues(rhs, special_values);
        }
        if Self::is_any(rhs) {
            return Self::ReplacedSpecialValues(lhs, special_values);
        }
        if Self::is_only_special_values(lhs) || Self::is_only_special_values(rhs) {
            return if special_values != 0 { Self::OnlySpecialValues(special_values).base } else { Type::None_() };
        }
        if Self::is_set(lhs) || Self::is_set(rhs) {
            let x: *const Self = if Self::is_set(lhs) { lhs } else { rhs };
            let y: *const Self = if Self::is_set(lhs) { rhs } else { lhs };
            rt::large!(result_elements, SmallVector_f64_16);
            SmallVector_f64_16::ctor(result_elements);
            let _result_elements = rt::guard(result_elements);
            let mut i: i32 = 0;
            while i < Self::set_size(x) {
                let element = Self::set_element(x, i);
                if Self::Contains(y, element) {
                    SmallVector_f64_16::push_back(result_elements, element);
                }
                i = i.wrapping_add(1);
            }
            if SmallVector_f64_16::empty(result_elements) {
                return if special_values != 0 { Self::OnlySpecialValues(special_values).base } else { Type::None_() };
            }
            return Self::Set_16(result_elements, special_values, zone).base;
        }
        let result_min: f64 = rt::max(Self::min(lhs), Self::min(rhs));
        let result_max: f64 = rt::min(Self::max(lhs), Self::max(rhs));
        if result_min < result_max {
            return Self::Range_u32(result_min, result_max, special_values, zone).base;
        } else if result_min == result_max {
            return Self::Set_initializer_list_f64_ref(
                initializer_list_f64 { __begin_: &[result_min] as *const [f64; 1] as *const f64, __size_: 1 },
                special_values,
                zone,
            )
            .base;
        }
        if special_values != 0 { Self::OnlySpecialValues(special_values).base } else { Type::None_() }
    }
}

impl Float32Type {
    pub unsafe fn PrintTo(this: *const Self, stream: *mut ostream) {
        let PrintSpecials = Float32Type_PrintTo_Lambda { this_: this };
        op_shl_char_traits_i8_i8_ptr(stream, c"Float32".as_ptr());
        match Self::sub_kind(this) {
            float32_type_sub_kind::kOnlySpecialValues => {
                Float32Type_PrintTo_Lambda::call_ostream(&raw const PrintSpecials, stream);
            }
            float32_type_sub_kind::kRange => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_f32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_f32(
                                op_shl_char_traits_i8_i8_ptr(stream, c"[".as_ptr()),
                                Self::range_min(this),
                            ),
                            c", ".as_ptr(),
                        ),
                        Self::range_max(this),
                    ),
                    c"]".as_ptr(),
                );
                if Self::has_special_values(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, c"|".as_ptr());
                    Float32Type_PrintTo_Lambda::call_ostream(&raw const PrintSpecials, stream);
                }
            }
            float32_type_sub_kind::kSet => {
                op_shl_char_traits_i8_i8_ptr(stream, c"{".as_ptr());
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if i != 0 {
                        op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
                    }
                    ostream::op_shl_f32(stream, Self::set_element(this, i));
                    i = i.wrapping_add(1);
                }
                if Self::has_special_values(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, c"}|".as_ptr());
                    Float32Type_PrintTo_Lambda::call_ostream(&raw const PrintSpecials, stream);
                } else {
                    op_shl_char_traits_i8_i8_ptr(stream, c"}".as_ptr());
                }
            }
            _ => {}
        }
    }
}

impl Float64Type {
    pub unsafe fn PrintTo(this: *const Self, stream: *mut ostream) {
        let PrintSpecials = Float64Type_PrintTo_Lambda { this_: this };
        op_shl_char_traits_i8_i8_ptr(stream, c"Float64".as_ptr());
        match Self::sub_kind(this) {
            float64_type_sub_kind::kOnlySpecialValues => {
                Float64Type_PrintTo_Lambda::call_ostream(&raw const PrintSpecials, stream);
            }
            float64_type_sub_kind::kRange => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_f64(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_f64(
                                op_shl_char_traits_i8_i8_ptr(stream, c"[".as_ptr()),
                                Self::range_min(this),
                            ),
                            c", ".as_ptr(),
                        ),
                        Self::range_max(this),
                    ),
                    c"]".as_ptr(),
                );
                if Self::has_special_values(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, c"|".as_ptr());
                    Float64Type_PrintTo_Lambda::call_ostream(&raw const PrintSpecials, stream);
                }
            }
            float64_type_sub_kind::kSet => {
                op_shl_char_traits_i8_i8_ptr(stream, c"{".as_ptr());
                let mut i: i32 = 0;
                while i < Self::set_size(this) {
                    if i != 0 {
                        op_shl_char_traits_i8_i8_ptr(stream, c", ".as_ptr());
                    }
                    ostream::op_shl_f64(stream, Self::set_element(this, i));
                    i = i.wrapping_add(1);
                }
                if Self::has_special_values(this) {
                    op_shl_char_traits_i8_i8_ptr(stream, c"}|".as_ptr());
                    Float64Type_PrintTo_Lambda::call_ostream(&raw const PrintSpecials, stream);
                } else {
                    op_shl_char_traits_i8_i8_ptr(stream, c"}".as_ptr());
                }
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Type_PrintTo_Lambda {
    pub this_: *const Float64Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32Type_PrintTo_Lambda {
    pub this_: *const Float32Type,
}

impl Float32Type_PrintTo_Lambda {
    #[inline]
    pub unsafe fn call_ostream(this: *const Self, stream: *mut ostream) {
        if Float32Type::has_nan((*this).this_) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(stream, c"NaN".as_ptr()),
                if Float32Type::has_minus_zero((*this).this_) { c"|MinusZero".as_ptr() } else { rt::EMPTY.as_ptr() },
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(stream, c"MinusZero".as_ptr());
        }
    }
}

impl Float64Type_PrintTo_Lambda {
    #[inline]
    pub unsafe fn call_ostream(this: *const Self, stream: *mut ostream) {
        if Float64Type::has_nan((*this).this_) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(stream, c"NaN".as_ptr()),
                if Float64Type::has_minus_zero((*this).this_) { c"|MinusZero".as_ptr() } else { rt::EMPTY.as_ptr() },
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(stream, c"MinusZero".as_ptr());
        }
    }
}

impl Float32Type {
    pub unsafe fn AllocateOnHeap(this: *const Self, factory: *mut Factory) -> Handle_TurboshaftType {
        let mut min: f32 = 0.0;
        let mut max: f32 = 0.0;
        let padding: u32 = 0;
        if Self::is_only_special_values(this) {
            min = f32::INFINITY;
            max = -f32::INFINITY;
            Handle_TurboshaftType::new_TurboshaftFloat64RangeType(Factory::NewTurboshaftFloat64RangeType(
                factory,
                Self::special_values(this),
                padding,
                min as f64,
                max as f64,
                allocation_type::kYoung,
            ))
        } else if Self::is_range(this) {
            tuple_f32_ref_f32_ref::op_assign_f32_f32_0(
                &mut tie_f32_f32(&raw mut min, &raw mut max),
                &mut Self::minmax(this),
            );
            Handle_TurboshaftType::new_TurboshaftFloat64RangeType(Factory::NewTurboshaftFloat64RangeType(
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
                    result.op_arrow().op_arrow(),
                    i,
                    Self::set_element(this, i) as f64,
                );
                i = i.wrapping_add(1);
            }
            Handle_TurboshaftType::new_TurboshaftFloat64SetType(result)
        }
    }
}

impl Float64Type {
    pub unsafe fn AllocateOnHeap(this: *const Self, factory: *mut Factory) -> Handle_TurboshaftType {
        let mut min = 0.0f32 as f64;
        let mut max = 0.0f32 as f64;
        let padding: u32 = 0;
        if Self::is_only_special_values(this) {
            min = f64::INFINITY;
            max = -f64::INFINITY;
            Handle_TurboshaftType::new_TurboshaftFloat64RangeType(Factory::NewTurboshaftFloat64RangeType(
                factory,
                Self::special_values(this),
                padding,
                min,
                max,
                allocation_type::kYoung,
            ))
        } else if Self::is_range(this) {
            tuple_f64_ref_f64_ref::op_assign_f64_f64_0(
                &mut tie_f64_f64(&raw mut min, &raw mut max),
                &mut Self::minmax(this),
            );
            Handle_TurboshaftType::new_TurboshaftFloat64RangeType(Factory::NewTurboshaftFloat64RangeType(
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
                TurboshaftFloat64SetType::set_elements(result.op_arrow().op_arrow(), i, Self::set_element(this, i));
                i = i.wrapping_add(1);
            }
            Handle_TurboshaftType::new_TurboshaftFloat64SetType(result)
        }
    }
}

impl TupleType {
    pub unsafe fn Equals(this: *const Self, other: *const Self) -> bool {
        if Self::size(this) != Self::size(other) {
            return false;
        }
        let mut i: i32 = 0;
        while i < Self::size(this) {
            if !Type::Equals(Self::element(this, i), Self::element(other, i)) {
                return false;
            }
            i = i.wrapping_add(1);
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
            i = i.wrapping_add(1);
        }
        true
    }

    // static
    pub unsafe fn LeastUpperBound(lhs: *const Self, rhs: *const Self, zone: *mut Zone) -> Type {
        if Self::size(lhs) != Self::size(rhs) {
            return Type::Any();
        }
        let mut p = rt::room!(Payload_OutlineSet_Type);
        p.array = Zone::internal_AllocateArray_Type_Type_array_usize_115_02b55(zone, Self::size(lhs) as usize);
        let mut i: i32 = 0;
        while i < Self::size(lhs) {
            *p.array.offset(i as isize) = Type::LeastUpperBound(Self::element(lhs, i), Self::element(rhs, i), zone);
            i = i.wrapping_add(1);
        }
        {
            let mut t_1 = rt::room!(Self);
            Self::ctor(&raw mut t_1, Self::size(lhs) as u8, &raw const p);
            t_1.base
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
            i = i.wrapping_add(1);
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

// gcc versions < 9 may produce the following compilation error:
// > '<anonymous>' is used uninitialized in this function
// if Payload_Empty is initialized without any data, link to a relevant bug:
// https://gcc.gnu.org/bugzilla/show_bug.cgi?id=86465
// A workaround is to add a dummy value which is zero initialized by default.
// More information as well as a sample reproducible code can be found at the
// comment section of this CL crrev.com/c/4057111
// TODO(nicohartmann@): Remove dummy once all platforms are using gcc >= 9.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_Empty {
    pub dummy: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_Range_f64 {
    pub min: f64,
    pub max: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_Range_f32 {
    pub min: f32,
    pub max: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_Range_u32 {
    pub min: u32,
    pub max: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_Range_usize {
    pub min: usize,
    pub max: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_InlineSet_f64 {
    pub elements: [f64; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_InlineSet_f32 {
    pub elements: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_InlineSet_u32 {
    pub elements: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_InlineSet_usize {
    pub elements: [usize; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_OutlineSet_f64 {
    pub array: *mut f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_OutlineSet_f32 {
    pub array: *mut f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_OutlineSet_u32 {
    pub array: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_OutlineSet_usize {
    pub array: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload_OutlineSet_Type {
    pub array: *mut Type,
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
    // {header_} can be  used for faster hashing or comparison.
    pub header_: usize,
    // Access through get_payload<>().
    pub payload_: [usize; 2],
}

impl Type {
    #[inline(always)]
    pub unsafe fn kind_(&self) -> *mut Type_Kind { &raw const *self as *mut Type_Kind }

    #[inline(always)]
    pub unsafe fn sub_kind_(&self) -> *mut u8 { (&raw const *self as *mut u8).add(1) }

    #[inline(always)]
    pub unsafe fn set_size_(&self) -> *mut u8 { (&raw const *self as *mut u8).add(2) }

    #[inline(always)]
    pub unsafe fn reserved_(&self) -> *mut u8 { (&raw const *self as *mut u8).add(3) }

    #[inline(always)]
    pub unsafe fn bitfield_(&self) -> *mut u32 { (&raw const *self as *mut u8).add(4) as *mut u32 }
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

// Some operations cannot express the result precisely in a type, e.g. when an
// intersection with a wrapping range may produce to disconnect subranges,
// which cannot be represented. {ResolutionMode} allows to specify what the
// operation should do when the result cannot be represented precisely.
pub type Type_ResolutionMode = i32;
pub mod type_resolution_mode {
    pub const kPreciseOrInvalid: i32 = 0;
    pub const kOverApproximate: i32 = 1;
    pub const kGreatestLowerBound: i32 = 2;
}

impl Type {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Self::ctor_Kind(this, type_kind::kInvalid); }

    // Type constructors
    #[inline]
    pub unsafe fn Invalid() -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor(&raw mut v_1);
        v_1
    }

    #[inline]
    pub unsafe fn None_() -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor_Kind(&raw mut v_1, type_kind::kNone);
        v_1
    }

    #[inline]
    pub unsafe fn Any() -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor_Kind(&raw mut v_1, type_kind::kAny);
        v_1
    }

    // Checks and casts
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
    pub unsafe fn AsWord_32(this: *const Self) -> *const Word32Type { Self::AsWord32(this) }

    #[inline]
    pub unsafe fn AsWord_64(this: *const Self) -> *const Word64Type { Self::AsWord64(this) }

    #[inline]
    pub unsafe fn AsFloat_32(this: *const Self) -> *const Float32Type { Self::AsFloat32(this) }

    #[inline]
    pub unsafe fn AsFloat_64(this: *const Self) -> *const Float64Type { Self::AsFloat64(this) }

    #[inline]
    pub unsafe fn ToString(ret: *mut string, this: *const Self) {
        rt::large!(stream, stringstream);
        stringstream::ctor(stream);
        let _stream = rt::guard(stream);
        Self::PrintTo(this, (stream as *mut u8).add(16) as *mut ostream);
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
    pub unsafe fn new_Payload_InlineSet_f64(
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_InlineSet_f64,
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
            size_of::<Payload_InlineSet_f64>(),
        );
        this
    }

    #[inline]
    pub unsafe fn ctor_Payload_InlineSet_f32(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_InlineSet_f32,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_InlineSet_f32>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_InlineSet_f32>(),
        );
    }

    #[inline]
    pub unsafe fn ctor_Payload_InlineSet_u32(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_InlineSet_u32,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_InlineSet_u32>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_InlineSet_u32>(),
        );
    }

    #[inline]
    pub unsafe fn new_Payload_InlineSet_usize(
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_InlineSet_usize,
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
            size_of::<Payload_InlineSet_usize>(),
        );
        this
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_f64(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_OutlineSet_f64,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_OutlineSet_f64>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_OutlineSet_f64>(),
        );
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_f32(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_OutlineSet_f32,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_OutlineSet_f32>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_OutlineSet_f32>(),
        );
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_u32(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_OutlineSet_u32,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_OutlineSet_u32>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_OutlineSet_u32>(),
        );
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_usize(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_OutlineSet_usize,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_OutlineSet_usize>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_OutlineSet_usize>(),
        );
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_Type(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_OutlineSet_Type,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_OutlineSet_Type>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_OutlineSet_Type>(),
        );
    }

    #[inline]
    pub unsafe fn new_Payload_Range_f64(
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_Range_f64,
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
            size_of::<Payload_Range_f64>(),
        );
        this
    }

    #[inline]
    pub unsafe fn ctor_Payload_Range_f32(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_Range_f32,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_Range_f32>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_Range_f32>(),
        );
    }

    #[inline]
    pub unsafe fn ctor_Payload_Range_u32(
        this: *mut Self,
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_Range_u32,
    ) {
        *(*this).kind_() = kind;
        *(*this).sub_kind_() = sub_kind;
        *(*this).set_size_() = set_size;
        *(*this).reserved_() = reserved;
        *(*this).bitfield_() = bitfield;
        (*this).payload_[0] = (payload as *const usize).read_unaligned();
        rt::memset_inline(
            (&raw mut (*this).payload_[0] as *mut u8).add(size_of::<Payload_Range_u32>()) as *mut rt::c_void,
            0i32,
            size_of::<[usize; 2]>() - size_of::<Payload_Range_u32>(),
        );
    }

    #[inline]
    pub unsafe fn new_Payload_Range_usize(
        kind: Type_Kind,
        sub_kind: u8,
        set_size: u8,
        bitfield: u32,
        reserved: u8,
        payload: *const Payload_Range_usize,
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
            size_of::<Payload_Range_usize>(),
        );
        this
    }

    #[inline]
    pub unsafe fn get_payload_Payload_InlineSet_f64(this: *const Self) -> *const Payload_InlineSet_f64 {
        &raw const (*this).payload_[0] as *const Payload_InlineSet_f64
    }

    #[inline]
    pub unsafe fn get_payload_Payload_InlineSet_f32(this: *const Self) -> *const Payload_InlineSet_f32 {
        &raw const (*this).payload_[0] as *const Payload_InlineSet_f32
    }

    #[inline]
    pub unsafe fn get_payload_Payload_InlineSet_u32(this: *const Self) -> *const Payload_InlineSet_u32 {
        &raw const (*this).payload_[0] as *const Payload_InlineSet_u32
    }

    #[inline]
    pub unsafe fn get_payload_Payload_InlineSet_usize(this: *const Self) -> *const Payload_InlineSet_usize {
        &raw const (*this).payload_[0] as *const Payload_InlineSet_usize
    }

    #[inline]
    pub unsafe fn get_payload_Payload_OutlineSet_f64(this: *const Self) -> *const Payload_OutlineSet_f64 {
        &raw const (*this).payload_[0] as *const Payload_OutlineSet_f64
    }

    #[inline]
    pub unsafe fn get_payload_Payload_OutlineSet_f32(this: *const Self) -> *const Payload_OutlineSet_f32 {
        &raw const (*this).payload_[0] as *const Payload_OutlineSet_f32
    }

    #[inline]
    pub unsafe fn get_payload_Payload_OutlineSet_u32(this: *const Self) -> *const Payload_OutlineSet_u32 {
        &raw const (*this).payload_[0] as *const Payload_OutlineSet_u32
    }

    #[inline]
    pub unsafe fn get_payload_Payload_OutlineSet_usize(this: *const Self) -> *const Payload_OutlineSet_usize {
        &raw const (*this).payload_[0] as *const Payload_OutlineSet_usize
    }

    #[inline]
    pub unsafe fn get_payload_Payload_OutlineSet_Type(this: *const Self) -> *const Payload_OutlineSet_Type {
        &raw const (*this).payload_[0] as *const Payload_OutlineSet_Type
    }

    #[inline]
    pub unsafe fn get_payload_Payload_Range_f64(this: *const Self) -> *const Payload_Range_f64 {
        &raw const (*this).payload_[0] as *const Payload_Range_f64
    }

    #[inline]
    pub unsafe fn get_payload_Payload_Range_f32(this: *const Self) -> *const Payload_Range_f32 {
        &raw const (*this).payload_[0] as *const Payload_Range_f32
    }

    #[inline]
    pub unsafe fn get_payload_Payload_Range_u32(this: *const Self) -> *const Payload_Range_u32 {
        &raw const (*this).payload_[0] as *const Payload_Range_u32
    }

    #[inline]
    pub unsafe fn get_payload_Payload_Range_usize(this: *const Self) -> *const Payload_Range_usize {
        &raw const (*this).payload_[0] as *const Payload_Range_usize
    }

    #[inline]
    pub unsafe fn ctor_Kind(this: *mut Self, kind: Type_Kind) {
        Self::ctor_Payload_Empty(this, kind, 0, 0, 0, 0, &Payload_Empty { dummy: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word32Type {
    pub base: Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word64Type {
    pub base: Type,
}

impl Word32Type {
    pub const kMaxInlineSetSize: i32 = 2;
}

impl Word64Type {
    pub const kMaxInlineSetSize: i32 = 2;
}

pub type Word32Type_SubKind = u8;
pub mod word32_type_sub_kind {
    pub const kRange: u8 = 0;
    pub const kSet: u8 = 1;
}

pub type Word64Type_SubKind = u8;
pub mod word64_type_sub_kind {
    pub const kRange: u8 = 0;
    pub const kSet: u8 = 1;
}

impl Word32Type {
    pub const kMaxSetSize: i32 = 8;
}

impl Word64Type {
    pub const kMaxSetSize: i32 = 8;
}

impl Word32Type {
    // Constructors
    #[inline]
    pub unsafe fn Any() -> Self { Self::Range(0, u32::MAX, std::ptr::null_mut::<Zone>()) }
}

impl Word64Type {
    #[inline]
    pub unsafe fn Any() -> Self { Self::Range(0, usize::MAX, std::ptr::null_mut::<Zone>()) }
}

impl Word32Type {
    #[inline]
    pub unsafe fn Range(from: u32, to: u32, zone: *mut Zone) -> Self {
        // Normalize ranges smaller than {kMaxSetSize} to sets.
        if to >= from {
            // (to - from + 1) <= kMaxSetSize
            if to.wrapping_sub(from) <= (Self::kMaxSetSize - 1) as u32 {
                // Normalizing non-wrapping ranges to a Set.
                rt::large!(elements, SmallVector_u32_8);
                SmallVector_u32_8::ctor(elements);
                let _elements = rt::guard(elements);
                for i in from..to {
                    SmallVector_u32_8::push_back(elements, i);
                }
                SmallVector_u32_8::push_back(elements, to);
                return Self::Set_8(elements, zone);
            }
        } else {
            // (max - from + 1) + (to + 1) <= kMaxSetSize
            if u32::MAX.wrapping_sub(from).wrapping_add(to) <= (Self::kMaxSetSize - 2) as u32 {
                // Normalizing wrapping ranges to a Set.
                rt::large!(elements, SmallVector_u32_8);
                SmallVector_u32_8::ctor(elements);
                let _elements_2 = rt::guard(elements);
                for i in from..u32::MAX {
                    SmallVector_u32_8::push_back(elements, i);
                }
                SmallVector_u32_8::push_back(elements, u32::MAX);
                for i in 0..to {
                    SmallVector_u32_8::push_back(elements, i);
                }
                SmallVector_u32_8::push_back(elements, to);
                sort_SmallVector_u32_8(elements);
                return Self::Set_8(elements, zone);
            }
        }
        {
            let mut t_2 = rt::room!(Payload_Range_u32);
            {
                let mut v_1 = rt::room!(Self);
                t_2 = Payload_Range_u32 { min: from, max: to };
                Self::ctor_Payload_Range_u32(&raw mut v_1, word32_type_sub_kind::kRange, 0, &raw const t_2);
                v_1
            }
        }
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn Range(from: usize, to: usize, zone: *mut Zone) -> Self {
        // Normalize ranges smaller than {kMaxSetSize} to sets.
        if to >= from {
            // (to - from + 1) <= kMaxSetSize
            if to.wrapping_sub(from) <= (Self::kMaxSetSize - 1) as usize {
                // Normalizing non-wrapping ranges to a Set.
                rt::large!(elements, SmallVector_usize_8);
                SmallVector_usize_8::ctor(elements);
                let _elements = rt::guard(elements);
                for i in from..to {
                    SmallVector_usize_8::push_back(elements, i);
                }
                SmallVector_usize_8::push_back(elements, to);
                return Self::Set_8(elements, zone);
            }
        } else {
            // (max - from + 1) + (to + 1) <= kMaxSetSize
            if usize::MAX.wrapping_sub(from).wrapping_add(to) <= (Self::kMaxSetSize - 2) as usize {
                // Normalizing wrapping ranges to a Set.
                rt::large!(elements, SmallVector_usize_8);
                SmallVector_usize_8::ctor(elements);
                let _elements_2 = rt::guard(elements);
                for i in from..usize::MAX {
                    SmallVector_usize_8::push_back(elements, i);
                }
                SmallVector_usize_8::push_back(elements, usize::MAX);
                for i in 0..to {
                    SmallVector_usize_8::push_back(elements, i);
                }
                SmallVector_usize_8::push_back(elements, to);
                sort_SmallVector_usize_8(elements);
                return Self::Set_8(elements, zone);
            }
        }
        Self::new_Payload_Range_usize(word64_type_sub_kind::kRange, 0, &Payload_Range_usize { min: from, max: to })
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn Set_16(elements: *const SmallVector_u32_16, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_u32(
            base_VectorOf_SmallVector_u32_16_ref_SmallVector_u32_16_ref_256_1768d(elements),
            zone,
        )
    }

    #[inline]
    pub unsafe fn Set_8(elements: *const SmallVector_u32_8, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_u32(VectorOf_SmallVector_u32_8_ref(elements), zone)
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn Set_16(elements: *const SmallVector_usize_16, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_usize(
            base_VectorOf_SmallVector_usize_16_ref_SmallVector_usize_16_ref_256_29bdd(elements),
            zone,
        )
    }

    #[inline]
    pub unsafe fn Set_8(elements: *const SmallVector_usize_8, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_usize(VectorOf_SmallVector_usize_8_ref(elements), zone)
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn Set(elements: *const vector_u32, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_u32(VectorOf_vector_u32_ref(elements), zone)
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn Set(elements: *const vector_usize, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_usize(VectorOf_vector_usize_ref(elements), zone)
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn Set_initializer_list_u32_ref(elements: initializer_list_u32, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_u32(VectorOf_u32(elements), zone)
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn Set_initializer_list_usize_ref(elements: initializer_list_usize, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_usize(VectorOf_usize(elements), zone)
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn Set_Vector_const_u32(elements: Vector_const_u32, zone: *mut Zone) -> Self {
        if elements.size() <= Self::kMaxInlineSetSize as usize {
            // Use inline storage.
            let mut p = rt::room!(Payload_InlineSet_u32);
            p.elements[0] = *elements.op_index(0);
            if elements.size() > 1 {
                p.elements[1] = *elements.op_index(1);
            }
            {
                let mut v_1 = rt::room!(Self);
                Self::ctor_Payload_InlineSet_u32(
                    &raw mut v_1,
                    word32_type_sub_kind::kSet,
                    elements.size() as u8,
                    &raw const p,
                );
                v_1
            }
        } else {
            let mut p = rt::room!(Payload_OutlineSet_u32);
            p.array = Zone::AllocateArray_u32_u32_array(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.op_index(i);
            }
            {
                let mut v_2 = rt::room!(Self);
                Self::ctor_Payload_OutlineSet_u32(
                    &raw mut v_2,
                    word32_type_sub_kind::kSet,
                    elements.size() as u8,
                    &raw const p,
                );
                v_2
            }
        }
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn Set_Vector_const_usize(elements: Vector_const_usize, zone: *mut Zone) -> Self {
        if elements.size() <= Self::kMaxInlineSetSize as usize {
            // Use inline storage.
            let mut p = rt::room!(Payload_InlineSet_usize);
            p.elements[0] = *elements.op_index(0);
            if elements.size() > 1 {
                p.elements[1] = *elements.op_index(1);
            }
            Self::new_Payload_InlineSet_usize(word64_type_sub_kind::kSet, elements.size() as u8, &raw const p)
        } else {
            let mut p = rt::room!(Payload_OutlineSet_usize);
            p.array = Zone::AllocateArray_usize_usize_array(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.op_index(i);
            }
            {
                let mut v_1 = rt::room!(Self);
                Self::ctor_Payload_OutlineSet_usize(
                    &raw mut v_1,
                    word64_type_sub_kind::kSet,
                    elements.size() as u8,
                    &raw const p,
                );
                v_1
            }
        }
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn Constant(constant: u32) -> Self {
        Self::Set_initializer_list_u32_ref(
            initializer_list_u32 { __begin_: &[constant] as *const [u32; 1] as *const u32, __size_: 1 },
            std::ptr::null_mut::<Zone>(),
        )
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn Constant(constant: usize) -> Self {
        Self::Set_initializer_list_usize_ref(
            initializer_list_usize { __begin_: &[constant] as *const [usize; 1] as *const usize, __size_: 1 },
            std::ptr::null_mut::<Zone>(),
        )
    }
}

impl Word32Type {
    // Checks
    #[inline]
    pub unsafe fn is_range(this: *const Self) -> bool { Self::sub_kind(this) == word32_type_sub_kind::kRange }
}

impl Word64Type {
    #[inline]
    pub unsafe fn is_range(this: *const Self) -> bool { Self::sub_kind(this) == word64_type_sub_kind::kRange }
}

impl Word32Type {
    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { Self::sub_kind(this) == word32_type_sub_kind::kSet }
}

impl Word64Type {
    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { Self::sub_kind(this) == word64_type_sub_kind::kSet }
}

impl Word32Type {
    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_to(this).wrapping_add(1) == Self::range_from(this)
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_to(this).wrapping_add(1) == Self::range_from(this)
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool { *(*this).base.set_size_() == 1 }
}

impl Word64Type {
    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool { *(*this).base.set_size_() == 1 }
}

impl Word32Type {
    #[inline]
    pub unsafe fn is_wrapping(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_from(this) > Self::range_to(this)
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn is_wrapping(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_from(this) > Self::range_to(this)
    }
}

impl Word32Type {
    // Accessors
    #[inline]
    pub unsafe fn range_from(this: *const Self) -> u32 {
        (*Type::get_payload_Payload_Range_u32(this as *const Type)).min
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn range_from(this: *const Self) -> usize {
        (*Type::get_payload_Payload_Range_usize(this as *const Type)).min
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn range_to(this: *const Self) -> u32 { (*Type::get_payload_Payload_Range_u32(this as *const Type)).max }
}

impl Word64Type {
    #[inline]
    pub unsafe fn range_to(this: *const Self) -> usize {
        (*Type::get_payload_Payload_Range_usize(this as *const Type)).max
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> pair_u32_u32 {
        pair_u32_u32::new_u32_u32_0(Self::range_from(this), Self::range_to(this))
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> pair_usize_usize {
        pair_usize_usize::__Cr_new_usize_usize_0_usize_ref_usize_ref_155_3a6e2(
            Self::range_from(this),
            Self::range_to(this),
        )
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn set_size(this: *const Self) -> i32 { *(*this).base.set_size_() as i32 }
}

impl Word64Type {
    #[inline]
    pub unsafe fn set_size(this: *const Self) -> i32 { *(*this).base.set_size_() as i32 }
}

impl Word32Type {
    #[inline]
    pub unsafe fn set_element(this: *const Self, index: i32) -> u32 {
        *Self::set_elements(this).op_index(index as usize)
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn set_element(this: *const Self, index: i32) -> usize {
        *Self::set_elements(this).op_index(index as usize)
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn set_elements(this: *const Self) -> Vector_const_u32 {
        if Self::set_size(this) <= Self::kMaxInlineSetSize {
            Vector_const_u32::new(
                &raw const (*Type::get_payload_Payload_InlineSet_u32(this as *const Type)).elements as *const u32,
                Self::set_size(this) as usize,
            )
        } else {
            Vector_const_u32::new(
                (*Type::get_payload_Payload_OutlineSet_u32(this as *const Type)).array,
                Self::set_size(this) as usize,
            )
        }
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn set_elements(this: *const Self) -> Vector_const_usize {
        if Self::set_size(this) <= Self::kMaxInlineSetSize {
            Vector_const_usize::new(
                &raw const (*Type::get_payload_Payload_InlineSet_usize(this as *const Type)).elements as *const usize,
                Self::set_size(this) as usize,
            )
        } else {
            Vector_const_usize::new(
                (*Type::get_payload_Payload_OutlineSet_usize(this as *const Type)).array,
                Self::set_size(this) as usize,
            )
        }
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn try_get_constant(this: *const Self) -> optional_u32 {
        if !Self::is_constant(this) {
            return optional_u32::new_nullopt_t(nullopt);
        }
        optional_u32::new_u32_0(Self::set_element(this, 0))
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn try_get_constant(this: *const Self) -> optional_usize {
        if !Self::is_constant(this) {
            return optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        }
        optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(Self::set_element(this, 0))
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn is_constant_u32(this: *const Self, value: u32) -> bool {
        let mut c = Self::try_get_constant(this);
        if c.to_bool() {
            return *optional_u32::__Cr_op_deref_7b1ba(&raw mut c) == value;
        }
        false
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn is_constant_usize(this: *const Self, value: usize) -> bool {
        let mut c = Self::try_get_constant(this);
        if c.__Cr_to_bool_const_8ddb6() {
            return *optional_usize::__Cr_op_deref_ab5e7(&raw mut c) == value;
        }
        false
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn unsigned_min(this: *const Self) -> u32 {
        match Self::sub_kind(this) {
            word32_type_sub_kind::kRange => return if Self::is_wrapping(this) { 0 } else { Self::range_from(this) },
            word32_type_sub_kind::kSet => return Self::set_element(this, 0),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn unsigned_min(this: *const Self) -> usize {
        match Self::sub_kind(this) {
            word64_type_sub_kind::kRange => return if Self::is_wrapping(this) { 0 } else { Self::range_from(this) },
            word64_type_sub_kind::kSet => return Self::set_element(this, 0),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word32Type {
    #[inline]
    pub unsafe fn unsigned_max(this: *const Self) -> u32 {
        match Self::sub_kind(this) {
            word32_type_sub_kind::kRange => {
                return if Self::is_wrapping(this) { u32::MAX } else { Self::range_to(this) };
            }
            word32_type_sub_kind::kSet => return Self::set_element(this, Self::set_size(this).wrapping_sub(1)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn unsigned_max(this: *const Self) -> usize {
        match Self::sub_kind(this) {
            word64_type_sub_kind::kRange => {
                return if Self::is_wrapping(this) { usize::MAX } else { Self::range_to(this) };
            }
            word64_type_sub_kind::kSet => return Self::set_element(this, Self::set_size(this).wrapping_sub(1)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Word32Type {
    pub const KIND: Type_Kind = type_kind::kWord32;
}

impl Word64Type {
    pub const KIND: Type_Kind = type_kind::kWord64;
}

impl Word32Type {
    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> Word32Type_SubKind { *(*this).base.sub_kind_() }
}

impl Word64Type {
    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> Word64Type_SubKind { *(*this).base.sub_kind_() }
}

impl Word32Type {
    #[inline]
    pub unsafe fn ctor_Payload_InlineSet_u32(
        this: *mut Self,
        sub_kind: Word32Type_SubKind,
        set_size: u8,
        payload: *const Payload_InlineSet_u32,
    ) {
        Type::ctor_Payload_InlineSet_u32(this as *mut Type, Self::KIND, sub_kind, set_size, 0, 0, payload);
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_u32(
        this: *mut Self,
        sub_kind: Word32Type_SubKind,
        set_size: u8,
        payload: *const Payload_OutlineSet_u32,
    ) {
        Type::ctor_Payload_OutlineSet_u32(this as *mut Type, Self::KIND, sub_kind, set_size, 0, 0, payload);
    }

    #[inline]
    pub unsafe fn ctor_Payload_Range_u32(
        this: *mut Self,
        sub_kind: Word32Type_SubKind,
        set_size: u8,
        payload: *const Payload_Range_u32,
    ) {
        Type::ctor_Payload_Range_u32(this as *mut Type, Self::KIND, sub_kind, set_size, 0, 0, payload);
    }
}

impl Word64Type {
    #[inline]
    pub unsafe fn new_Payload_InlineSet_usize(
        sub_kind: Word64Type_SubKind,
        set_size: u8,
        payload: *const Payload_InlineSet_usize,
    ) -> Self {
        Self { base: Type::new_Payload_InlineSet_usize(Self::KIND, sub_kind, set_size, 0, 0, payload) }
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_usize(
        this: *mut Self,
        sub_kind: Word64Type_SubKind,
        set_size: u8,
        payload: *const Payload_OutlineSet_usize,
    ) {
        Type::ctor_Payload_OutlineSet_usize(this as *mut Type, Self::KIND, sub_kind, set_size, 0, 0, payload);
    }

    #[inline]
    pub unsafe fn new_Payload_Range_usize(
        sub_kind: Word64Type_SubKind,
        set_size: u8,
        payload: *const Payload_Range_usize,
    ) -> Self {
        Self { base: Type::new_Payload_Range_usize(Self::KIND, sub_kind, set_size, 0, 0, payload) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32Type {
    pub base: Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Type {
    pub base: Type,
}

impl Float32Type {
    pub const kMaxInlineSetSize: i32 = 2;
}

impl Float64Type {
    pub const kMaxInlineSetSize: i32 = 2;
}

pub type Float32Type_SubKind = u8;
pub mod float32_type_sub_kind {
    pub const kRange: u8 = 0;
    pub const kSet: u8 = 1;
    pub const kOnlySpecialValues: u8 = 2;
}

pub type Float64Type_SubKind = u8;
pub mod float64_type_sub_kind {
    pub const kRange: u8 = 0;
    pub const kSet: u8 = 1;
    pub const kOnlySpecialValues: u8 = 2;
}

impl Float32Type {
    pub const kMaxSetSize: i32 = 8;
}

impl Float64Type {
    pub const kMaxSetSize: i32 = 8;
}

pub type Float32Type_Special = u32;
impl Float32Type {
    pub const kNoSpecialValues: Float32Type_Special = 0;
    pub const kNaN: Float32Type_Special = 1;
    pub const kMinusZero: Float32Type_Special = 2;
}

pub type Float64Type_Special = u32;
impl Float64Type {
    pub const kNoSpecialValues: Float64Type_Special = 0;
    pub const kNaN: Float64Type_Special = 1;
    pub const kMinusZero: Float64Type_Special = 2;
}

impl Float32Type {
    // Constructors
    #[inline]
    pub unsafe fn OnlySpecialValues(special_values: u32) -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            let mut v_1 = rt::room!(Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty(
                &raw mut v_1,
                float32_type_sub_kind::kOnlySpecialValues,
                0,
                special_values,
                &raw const t_2,
            );
            v_1
        }
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn OnlySpecialValues(special_values: u32) -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            let mut v_1 = rt::room!(Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty(
                &raw mut v_1,
                float64_type_sub_kind::kOnlySpecialValues,
                0,
                special_values,
                &raw const t_2,
            );
            v_1
        }
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn NaN() -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            let mut v_1 = rt::room!(Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty(
                &raw mut v_1,
                float32_type_sub_kind::kOnlySpecialValues,
                0,
                Self::kNaN,
                &raw const t_2,
            );
            v_1
        }
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn NaN() -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            let mut v_1 = rt::room!(Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty(
                &raw mut v_1,
                float64_type_sub_kind::kOnlySpecialValues,
                0,
                Self::kNaN,
                &raw const t_2,
            );
            v_1
        }
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn MinusZero() -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            let mut v_1 = rt::room!(Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty(
                &raw mut v_1,
                float32_type_sub_kind::kOnlySpecialValues,
                0,
                Self::kMinusZero,
                &raw const t_2,
            );
            v_1
        }
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn MinusZero() -> Self {
        let mut t_2 = rt::room!(Payload_Empty);
        {
            let mut v_1 = rt::room!(Self);
            t_2 = Payload_Empty { dummy: 0 };
            Self::ctor_Payload_Empty(
                &raw mut v_1,
                float64_type_sub_kind::kOnlySpecialValues,
                0,
                Self::kMinusZero,
                &raw const t_2,
            );
            v_1
        }
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Any(special_values: u32) -> Self {
        Self::Range_u32(-f32::INFINITY, f32::INFINITY, special_values, std::ptr::null_mut::<Zone>())
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Any(special_values: u32) -> Self {
        Self::Range_u32(-f64::INFINITY, f64::INFINITY, special_values, std::ptr::null_mut::<Zone>())
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Range(min: f32, max: f32, zone: *mut Zone) -> Self {
        Self::Range_u32(min, max, Self::kNoSpecialValues, zone)
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Range(min: f64, max: f64, zone: *mut Zone) -> Self {
        Self::Range_u32(min, max, Self::kNoSpecialValues, zone)
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Range_u32(mut min: f32, mut max: f32, mut special_values: u32, zone: *mut Zone) -> Self {
        special_values |= Self::IdentifyMinusZero(&raw mut min);
        special_values |= Self::IdentifyMinusZero(&raw mut max);
        if min == max {
            return Self::Set_initializer_list_f32_ref(
                initializer_list_f32 { __begin_: &[min] as *const [f32; 1] as *const f32, __size_: 1 },
                special_values,
                zone,
            );
        }
        {
            let mut t_2 = rt::room!(Payload_Range_f32);
            {
                let mut v_1 = rt::room!(Self);
                Self::ctor_Payload_Range_f32(&raw mut v_1, float32_type_sub_kind::kRange, 0, special_values, {
                    t_2 = Payload_Range_f32 { min, max };
                    &raw const t_2
                });
                v_1
            }
        }
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Range_u32(mut min: f64, mut max: f64, mut special_values: u32, zone: *mut Zone) -> Self {
        special_values |= Self::IdentifyMinusZero(&raw mut min);
        special_values |= Self::IdentifyMinusZero(&raw mut max);
        if min == max {
            return Self::Set_initializer_list_f64_ref(
                initializer_list_f64 { __begin_: &[min] as *const [f64; 1] as *const f64, __size_: 1 },
                special_values,
                zone,
            );
        }
        Self::new_Payload_Range_f64(float64_type_sub_kind::kRange, 0, special_values, &Payload_Range_f64 { min, max })
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Set_16(elements: *const SmallVector_f32_16, special_values: u32, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_f32(VectorOf_SmallVector_f32_16_ref(elements), special_values, zone)
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Set_16(elements: *const SmallVector_f64_16, special_values: u32, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_f64(VectorOf_SmallVector_f64_16_ref(elements), special_values, zone)
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Set_initializer_list_f32_ref(
        elements: initializer_list_f32,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        Self::Set_Vector_const_f32(VectorOf_f32(elements), special_values, zone)
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Set_initializer_list_f64_ref(
        elements: initializer_list_f64,
        special_values: u32,
        zone: *mut Zone,
    ) -> Self {
        Self::Set_Vector_const_f64(VectorOf_f64(elements), special_values, zone)
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Set(elements: *const vector_f32, zone: *mut Zone) -> Self {
        Self::Set_u32(elements, Self::kNoSpecialValues, zone)
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Set(elements: *const vector_f64, zone: *mut Zone) -> Self {
        Self::Set_u32(elements, Self::kNoSpecialValues, zone)
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Set_u32(elements: *const vector_f32, special_values: u32, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_f32(VectorOf_vector_f32_ref(elements), special_values, zone)
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Set_u32(elements: *const vector_f64, special_values: u32, zone: *mut Zone) -> Self {
        Self::Set_Vector_const_f64(VectorOf_vector_f64_ref(elements), special_values, zone)
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Set_Vector_const_f32(elements: Vector_const_f32, mut special_values: u32, zone: *mut Zone) -> Self {
        if elements.size() <= Self::kMaxInlineSetSize as usize {
            // Use inline storage.
            let mut p = rt::room!(Payload_InlineSet_f32);
            p.elements[0] = *elements.op_index(0);
            special_values |= Self::IdentifyMinusZero(&raw mut p.elements[0]);
            if elements.size() > 1 {
                p.elements[1] = *elements.op_index(1);
                special_values |= Self::IdentifyMinusZero(&raw mut p.elements[1]);
            }
            {
                let mut v_1 = rt::room!(Self);
                Self::ctor_Payload_InlineSet_f32(
                    &raw mut v_1,
                    float32_type_sub_kind::kSet,
                    elements.size() as u8,
                    special_values,
                    &raw const p,
                );
                v_1
            }
        } else {
            // Allocate storage in the zone.
            let mut p = rt::room!(Payload_OutlineSet_f32);
            p.array = Zone::AllocateArray_f32_f32_array(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.op_index(i);
                special_values |= Self::IdentifyMinusZero(p.array.add(i));
            }
            {
                let mut v_2 = rt::room!(Self);
                Self::ctor_Payload_OutlineSet_f32(
                    &raw mut v_2,
                    float32_type_sub_kind::kSet,
                    elements.size() as u8,
                    special_values,
                    &raw const p,
                );
                v_2
            }
        }
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Set_Vector_const_f64(elements: Vector_const_f64, mut special_values: u32, zone: *mut Zone) -> Self {
        if elements.size() <= Self::kMaxInlineSetSize as usize {
            // Use inline storage.
            let mut p = rt::room!(Payload_InlineSet_f64);
            p.elements[0] = *elements.op_index(0);
            special_values |= Self::IdentifyMinusZero(&raw mut p.elements[0]);
            if elements.size() > 1 {
                p.elements[1] = *elements.op_index(1);
                special_values |= Self::IdentifyMinusZero(&raw mut p.elements[1]);
            }
            Self::new_Payload_InlineSet_f64(
                float64_type_sub_kind::kSet,
                elements.size() as u8,
                special_values,
                &raw const p,
            )
        } else {
            // Allocate storage in the zone.
            let mut p = rt::room!(Payload_OutlineSet_f64);
            p.array = Zone::AllocateArray_f64_f64_array(zone, elements.size());
            for i in 0..elements.size() {
                *p.array.add(i) = *elements.op_index(i);
                special_values |= Self::IdentifyMinusZero(p.array.add(i));
            }
            {
                let mut v_1 = rt::room!(Self);
                Self::ctor_Payload_OutlineSet_f64(
                    &raw mut v_1,
                    float64_type_sub_kind::kSet,
                    elements.size() as u8,
                    special_values,
                    &raw const p,
                );
                v_1
            }
        }
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn Constant(constant: f32) -> Self {
        Self::Set_initializer_list_f32_ref(
            initializer_list_f32 { __begin_: &[constant] as *const [f32; 1] as *const f32, __size_: 1 },
            0,
            std::ptr::null_mut::<Zone>(),
        )
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn Constant(constant: f64) -> Self {
        Self::Set_initializer_list_f64_ref(
            initializer_list_f64 { __begin_: &[constant] as *const [f64; 1] as *const f64, __size_: 1 },
            0,
            std::ptr::null_mut::<Zone>(),
        )
    }
}

impl Float32Type {
    // Checks
    #[inline]
    pub unsafe fn is_only_special_values(this: *const Self) -> bool {
        Self::sub_kind(this) == float32_type_sub_kind::kOnlySpecialValues
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn is_only_special_values(this: *const Self) -> bool {
        Self::sub_kind(this) == float64_type_sub_kind::kOnlySpecialValues
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn is_only_nan(this: *const Self) -> bool {
        Self::is_only_special_values(this) && Self::special_values(this) == Self::kNaN
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn is_only_nan(this: *const Self) -> bool {
        Self::is_only_special_values(this) && Self::special_values(this) == Self::kNaN
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn is_only_minus_zero(this: *const Self) -> bool {
        Self::is_only_special_values(this) && Self::special_values(this) == Self::kMinusZero
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn is_only_minus_zero(this: *const Self) -> bool {
        Self::is_only_special_values(this) && Self::special_values(this) == Self::kMinusZero
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn is_range(this: *const Self) -> bool { Self::sub_kind(this) == float32_type_sub_kind::kRange }
}

impl Float64Type {
    #[inline]
    pub unsafe fn is_range(this: *const Self) -> bool { Self::sub_kind(this) == float64_type_sub_kind::kRange }
}

impl Float32Type {
    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { Self::sub_kind(this) == float32_type_sub_kind::kSet }
}

impl Float64Type {
    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { Self::sub_kind(this) == float64_type_sub_kind::kSet }
}

impl Float32Type {
    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_min(this) == -f32::INFINITY && Self::range_max(this) == f32::INFINITY
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn is_any(this: *const Self) -> bool {
        Self::is_range(this) && Self::range_min(this) == -f64::INFINITY && Self::range_max(this) == f64::INFINITY
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        *(*this).base.set_size_() == 1 && !Self::has_special_values(this)
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        *(*this).base.set_size_() == 1 && !Self::has_special_values(this)
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn special_values(this: *const Self) -> u32 { *(*this).base.bitfield_() }
}

impl Float64Type {
    #[inline]
    pub unsafe fn special_values(this: *const Self) -> u32 { *(*this).base.bitfield_() }
}

impl Float32Type {
    #[inline]
    pub unsafe fn has_special_values(this: *const Self) -> bool { Self::special_values(this) != 0 }
}

impl Float64Type {
    #[inline]
    pub unsafe fn has_special_values(this: *const Self) -> bool { Self::special_values(this) != 0 }
}

impl Float32Type {
    #[inline]
    pub unsafe fn has_nan(this: *const Self) -> bool { (Self::special_values(this) & Self::kNaN) != 0 }
}

impl Float64Type {
    #[inline]
    pub unsafe fn has_nan(this: *const Self) -> bool { (Self::special_values(this) & Self::kNaN) != 0 }
}

impl Float32Type {
    #[inline]
    pub unsafe fn has_minus_zero(this: *const Self) -> bool { (Self::special_values(this) & Self::kMinusZero) != 0 }
}

impl Float64Type {
    #[inline]
    pub unsafe fn has_minus_zero(this: *const Self) -> bool { (Self::special_values(this) & Self::kMinusZero) != 0 }
}

impl Float32Type {
    // Accessors
    #[inline]
    pub unsafe fn range_min(this: *const Self) -> f32 {
        (*Type::get_payload_Payload_Range_f32(this as *const Type)).min
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn range_min(this: *const Self) -> f64 {
        (*Type::get_payload_Payload_Range_f64(this as *const Type)).min
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn range_max(this: *const Self) -> f32 {
        (*Type::get_payload_Payload_Range_f32(this as *const Type)).max
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn range_max(this: *const Self) -> f64 {
        (*Type::get_payload_Payload_Range_f64(this as *const Type)).max
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> pair_f32_f32 {
        pair_f32_f32::new_f32_f32_0(Self::range_min(this), Self::range_max(this))
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn range(this: *const Self) -> pair_f64_f64 {
        pair_f64_f64::new_f64_f64_0(Self::range_min(this), Self::range_max(this))
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn set_size(this: *const Self) -> i32 { *(*this).base.set_size_() as i32 }
}

impl Float64Type {
    #[inline]
    pub unsafe fn set_size(this: *const Self) -> i32 { *(*this).base.set_size_() as i32 }
}

impl Float32Type {
    #[inline]
    pub unsafe fn set_element(this: *const Self, index: i32) -> f32 {
        *Self::set_elements(this).op_index(index as usize)
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn set_element(this: *const Self, index: i32) -> f64 {
        *Self::set_elements(this).op_index(index as usize)
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn set_elements(this: *const Self) -> Vector_const_f32 {
        if Self::set_size(this) <= Self::kMaxInlineSetSize {
            Vector_const_f32::new(
                &raw const (*Type::get_payload_Payload_InlineSet_f32(this as *const Type)).elements as *const f32,
                Self::set_size(this) as usize,
            )
        } else {
            Vector_const_f32::new(
                (*Type::get_payload_Payload_OutlineSet_f32(this as *const Type)).array,
                Self::set_size(this) as usize,
            )
        }
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn set_elements(this: *const Self) -> Vector_const_f64 {
        if Self::set_size(this) <= Self::kMaxInlineSetSize {
            Vector_const_f64::new(
                &raw const (*Type::get_payload_Payload_InlineSet_f64(this as *const Type)).elements as *const f64,
                Self::set_size(this) as usize,
            )
        } else {
            Vector_const_f64::new(
                (*Type::get_payload_Payload_OutlineSet_f64(this as *const Type)).array,
                Self::set_size(this) as usize,
            )
        }
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn min(this: *const Self) -> f32 {
        match Self::sub_kind(this) {
            float32_type_sub_kind::kOnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0f64 as f32;
                }
                return nan_v_32;
            }
            float32_type_sub_kind::kRange => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64 as f32, Self::range_min(this));
                }
                return Self::range_min(this);
            }
            float32_type_sub_kind::kSet => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64 as f32, Self::set_element(this, 0));
                }
                return Self::set_element(this, 0);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn min(this: *const Self) -> f64 {
        match Self::sub_kind(this) {
            float64_type_sub_kind::kOnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0;
                }
                return nan_v_64;
            }
            float64_type_sub_kind::kRange => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64, Self::range_min(this));
                }
                return Self::range_min(this);
            }
            float64_type_sub_kind::kSet => {
                if Self::has_minus_zero(this) {
                    return rt::min(-0.0f64, Self::set_element(this, 0));
                }
                return Self::set_element(this, 0);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn max(this: *const Self) -> f32 {
        match Self::sub_kind(this) {
            float32_type_sub_kind::kOnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0f64 as f32;
                }
                return nan_v_32;
            }
            float32_type_sub_kind::kRange => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64 as f32, Self::range_max(this));
                }
                return Self::range_max(this);
            }
            float32_type_sub_kind::kSet => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64 as f32, Self::set_element(this, Self::set_size(this).wrapping_sub(1)));
                }
                return Self::set_element(this, Self::set_size(this).wrapping_sub(1));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn max(this: *const Self) -> f64 {
        match Self::sub_kind(this) {
            float64_type_sub_kind::kOnlySpecialValues => {
                if Self::has_minus_zero(this) {
                    return -0.0;
                }
                return nan_v_64;
            }
            float64_type_sub_kind::kRange => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64, Self::range_max(this));
                }
                return Self::range_max(this);
            }
            float64_type_sub_kind::kSet => {
                if Self::has_minus_zero(this) {
                    return rt::max(-0.0f64, Self::set_element(this, Self::set_size(this).wrapping_sub(1)));
                }
                return Self::set_element(this, Self::set_size(this).wrapping_sub(1));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn minmax(this: *const Self) -> pair_f32_f32 {
        pair_f32_f32::new_f32_f32_0(Self::min(this), Self::max(this))
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn minmax(this: *const Self) -> pair_f64_f64 {
        pair_f64_f64::new_f64_f64_0(Self::min(this), Self::max(this))
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn try_get_constant(this: *const Self) -> optional_f32 {
        if !Self::is_constant(this) {
            return optional_f32::new_nullopt_t(nullopt);
        }
        optional_f32::new_f32_0(Self::set_element(this, 0))
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn try_get_constant(this: *const Self) -> optional_f64 {
        if !Self::is_constant(this) {
            return optional_f64::new_nullopt_t(nullopt);
        }
        optional_f64::new_f64_0(Self::set_element(this, 0))
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn is_constant_f32(this: *const Self, value: f32) -> bool {
        if isnan(value) {
            return Self::is_only_nan(this);
        }
        if IsMinusZero(value as f64) {
            return Self::is_only_minus_zero(this);
        }
        let mut c = Self::try_get_constant(this);
        if c.to_bool() {
            return *optional_f32::op_deref(&raw mut c) == value;
        }
        false
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn is_constant_f64(this: *const Self, value: f64) -> bool {
        if isnan_f64(value) {
            return Self::is_only_nan(this);
        }
        if IsMinusZero(value) {
            return Self::is_only_minus_zero(this);
        }
        let mut c = Self::try_get_constant(this);
        if c.to_bool() {
            return *optional_f64::__Cr_op_deref_d173e(&raw mut c) == value;
        }
        false
    }
}

impl Float32Type {
    // Returns the minimium value of a range or set, ignoring any special values
    // (in contrast to min() above).
    #[inline]
    pub unsafe fn range_or_set_min(this: *const Self) -> f32 {
        match Self::sub_kind(this) {
            float32_type_sub_kind::kOnlySpecialValues => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            float32_type_sub_kind::kRange => return Self::range_min(this),
            float32_type_sub_kind::kSet => return Self::set_element(this, 0),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn range_or_set_min(this: *const Self) -> f64 {
        match Self::sub_kind(this) {
            float64_type_sub_kind::kOnlySpecialValues => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            float64_type_sub_kind::kRange => return Self::range_min(this),
            float64_type_sub_kind::kSet => return Self::set_element(this, 0),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float32Type {
    // Returns the maximum value of a range or set, ignoring any special values
    // (in contrast to max() above).
    #[inline]
    pub unsafe fn range_or_set_max(this: *const Self) -> f32 {
        match Self::sub_kind(this) {
            float32_type_sub_kind::kOnlySpecialValues => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            float32_type_sub_kind::kRange => return Self::range_max(this),
            float32_type_sub_kind::kSet => return Self::set_element(this, Self::set_size(this).wrapping_sub(1)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn range_or_set_max(this: *const Self) -> f64 {
        match Self::sub_kind(this) {
            float64_type_sub_kind::kOnlySpecialValues => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            float64_type_sub_kind::kRange => return Self::range_max(this),
            float64_type_sub_kind::kSet => return Self::set_element(this, Self::set_size(this).wrapping_sub(1)),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn range_or_set_minmax(this: *const Self) -> pair_f32_f32 {
        pair_f32_f32::new_f32_f32_0(Self::range_or_set_min(this), Self::range_or_set_max(this))
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn range_or_set_minmax(this: *const Self) -> pair_f64_f64 {
        pair_f64_f64::new_f64_f64_0(Self::range_or_set_min(this), Self::range_or_set_max(this))
    }
}

impl Float32Type {
    // This helper turns a -0 into a 0 in {value} and returns the
    // Special::kMinusZero flag in that case. Otherwise the {value} is unchanged
    // and Special::kNoSpecialValues is returned.
    #[inline]
    pub unsafe fn IdentifyMinusZero(value: *mut f32) -> u32 {
        if is_minus_zero_f32(*value) {
            *value = 0.0;
            return Self::kMinusZero;
        }
        Self::kNoSpecialValues
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn IdentifyMinusZero(value: *mut f64) -> u32 {
        if is_minus_zero_f64(*value) {
            *value = 0.0;
            return Self::kMinusZero;
        }
        Self::kNoSpecialValues
    }
}

impl Float32Type {
    #[inline]
    pub unsafe fn ReplacedSpecialValues(t: *const Self, special_values: u32) -> Type {
        if special_values == 0 && Self::is_only_special_values(t) {
            return Type::None_();
        }
        let mut result = *t;
        *result.base.bitfield_() = special_values;
        result.base
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn ReplacedSpecialValues(t: *const Self, special_values: u32) -> Type {
        if special_values == 0 && Self::is_only_special_values(t) {
            return Type::None_();
        }
        let mut result = *t;
        *result.base.bitfield_() = special_values;
        result.base
    }
}

impl Float32Type {
    pub const KIND: Type_Kind = type_kind::kFloat32;
}

impl Float64Type {
    pub const KIND: Type_Kind = type_kind::kFloat64;
}

impl Float32Type {
    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> Float32Type_SubKind { *(*this).base.sub_kind_() }
}

impl Float64Type {
    #[inline]
    pub unsafe fn sub_kind(this: *const Self) -> Float64Type_SubKind { *(*this).base.sub_kind_() }
}

impl Float32Type {
    #[inline]
    pub unsafe fn ctor_Payload_Empty(
        this: *mut Self,
        sub_kind: Float32Type_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_Empty,
    ) {
        Type::ctor_Payload_Empty(this as *mut Type, Self::KIND, sub_kind, set_size, special_values, 0, payload);
    }

    #[inline]
    pub unsafe fn ctor_Payload_InlineSet_f32(
        this: *mut Self,
        sub_kind: Float32Type_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_InlineSet_f32,
    ) {
        Type::ctor_Payload_InlineSet_f32(this as *mut Type, Self::KIND, sub_kind, set_size, special_values, 0, payload);
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_f32(
        this: *mut Self,
        sub_kind: Float32Type_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_OutlineSet_f32,
    ) {
        Type::ctor_Payload_OutlineSet_f32(
            this as *mut Type,
            Self::KIND,
            sub_kind,
            set_size,
            special_values,
            0,
            payload,
        );
    }

    #[inline]
    pub unsafe fn ctor_Payload_Range_f32(
        this: *mut Self,
        sub_kind: Float32Type_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_Range_f32,
    ) {
        Type::ctor_Payload_Range_f32(this as *mut Type, Self::KIND, sub_kind, set_size, special_values, 0, payload);
    }
}

impl Float64Type {
    #[inline]
    pub unsafe fn ctor_Payload_Empty(
        this: *mut Self,
        sub_kind: Float64Type_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_Empty,
    ) {
        Type::ctor_Payload_Empty(this as *mut Type, Self::KIND, sub_kind, set_size, special_values, 0, payload);
    }

    #[inline]
    pub unsafe fn new_Payload_InlineSet_f64(
        sub_kind: Float64Type_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_InlineSet_f64,
    ) -> Self {
        Self { base: Type::new_Payload_InlineSet_f64(Self::KIND, sub_kind, set_size, special_values, 0, payload) }
    }

    #[inline]
    pub unsafe fn ctor_Payload_OutlineSet_f64(
        this: *mut Self,
        sub_kind: Float64Type_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_OutlineSet_f64,
    ) {
        Type::ctor_Payload_OutlineSet_f64(
            this as *mut Type,
            Self::KIND,
            sub_kind,
            set_size,
            special_values,
            0,
            payload,
        );
    }

    #[inline]
    pub unsafe fn new_Payload_Range_f64(
        sub_kind: Float64Type_SubKind,
        set_size: u8,
        special_values: u32,
        payload: *const Payload_Range_f64,
    ) -> Self {
        Self { base: Type::new_Payload_Range_f64(Self::KIND, sub_kind, set_size, special_values, 0, payload) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleType {
    pub base: Type,
}

impl TupleType {
    // Constructors
    #[inline]
    pub unsafe fn Tuple_Type_ref(element0: *const Type, element1: *const Type, zone: *mut Zone) -> Self {
        let mut p = rt::room!(Payload_OutlineSet_Type);
        p.array = Zone::internal_AllocateArray_Type_Type_array_usize_115_02b55(zone, 2);
        *p.array.add(0) = *element0;
        *p.array.add(1) = *element1;
        {
            let mut v_1 = rt::room!(Self);
            Self::ctor(&raw mut v_1, 2, &raw const p);
            v_1
        }
    }

    #[inline]
    pub unsafe fn Tuple(elements: Vector_Type, zone: *mut Zone) -> Self {
        let mut p = rt::room!(Payload_OutlineSet_Type);
        p.array = Zone::internal_AllocateArray_Type_Type_array_usize_115_02b55(zone, elements.size());
        for i in 0..elements.size() {
            *p.array.add(i) = *elements.op_index(i);
        }
        {
            let mut v_1 = rt::room!(Self);
            Self::ctor(&raw mut v_1, elements.size() as u8, &raw const p);
            v_1
        }
    }

    // Accessors
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { *(*this).base.set_size_() as i32 }

    #[inline]
    pub unsafe fn element(this: *const Self, index: i32) -> *const Type {
        (*Type::get_payload_Payload_OutlineSet_Type(this as *const Type)).array.offset(index as isize)
    }

    pub const KIND: Type_Kind = type_kind::kTuple;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, tuple_size: u8, payload: *const Payload_OutlineSet_Type) {
        Type::ctor_Payload_OutlineSet_Type(this as *mut Type, Self::KIND, 0, tuple_size, 0, 0, payload);
    }
}

impl Type {
    #[inline]
    pub unsafe fn AsWord32(this: *const Self) -> *const Word32Type { this as *const Word32Type }

    #[inline]
    pub unsafe fn AsWord64(this: *const Self) -> *const Word64Type { this as *const Word64Type }

    #[inline]
    pub unsafe fn AsFloat32(this: *const Self) -> *const Float32Type { this as *const Float32Type }

    #[inline]
    pub unsafe fn AsFloat64(this: *const Self) -> *const Float64Type { this as *const Float64Type }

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
    pub unsafe fn call(self, v: *const Type) -> usize { rt::fatal!(V8_Fatal, c"unreachable code") }
}
