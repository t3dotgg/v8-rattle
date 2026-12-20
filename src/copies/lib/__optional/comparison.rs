//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::include::v8_isolate::Isolate_Priority;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{optional_i32, optional_usize};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit_Value, temporal_rs_Unit,
};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::common::globals::GarbageCollector;
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_Type_50ef7, __Cr_optional_Type_d4014, optional_AtomicMemoryOrder, optional_CFunctionWithSignature,
    optional_CodeKind, optional_EmbedderStackStateOrigin, optional_GarbageCollector, optional_Priority,
    optional_Tagged_NativeContext, optional_Unit, optional_bool, optional_isize, optional_u32,
};
use crate::src::heap::heap::EmbedderStackStateOrigin;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::tagged::Tagged_NativeContext;

#[inline]
pub unsafe fn op_eq_bool_bool_0(__x: *const optional_bool, __y: *const optional_bool) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional_bool::op_deref_const(__x) == *optional_bool::op_deref_const(__y)
}

#[inline]
pub unsafe fn op_eq_6cbd(__x: *const optional_AtomicMemoryOrder, __y: *const optional_AtomicMemoryOrder) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    *optional_AtomicMemoryOrder::op_deref_const(__x) == *optional_AtomicMemoryOrder::op_deref_const(__y)
}

#[inline]
pub unsafe fn op_eq_Type_Type_0(__x: *const __Cr_optional_Type_d4014, __y: *const __Cr_optional_Type_d4014) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return false;
    }
    if !(*__x).to_bool() {
        return true;
    }
    (*__Cr_optional_Type_d4014::op_deref_const(__x)).op_eq(*__Cr_optional_Type_d4014::op_deref_const(__y))
}

#[inline]
pub unsafe fn op_ne_bool_bool_0_optional_bool_ref(__x: *const optional_bool, __y: *const optional_bool) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return true;
    }
    if !(*__x).to_bool() {
        return false;
    }
    *optional_bool::op_deref_const(__x) != *optional_bool::op_deref_const(__y)
}

#[inline]
pub unsafe fn op_ne_u32_u32_0(__x: *const optional_u32, __y: *const optional_u32) -> bool {
    if (*__x).to_bool() != (*__y).to_bool() {
        return true;
    }
    if !(*__x).to_bool() {
        return false;
    }
    *optional_u32::op_deref_const(__x) != *optional_u32::op_deref_const(__y)
}

#[inline]
pub unsafe fn op_eq_CFunctionWithSignature(__x: *const optional_CFunctionWithSignature, p2: nullopt_t) -> bool {
    !optional_CFunctionWithSignature::to_bool(__x)
}

#[inline]
pub unsafe fn op_eq_Type(__x: *const __Cr_optional_Type_50ef7, p2: nullopt_t) -> bool {
    !__Cr_optional_Type_50ef7::to_bool(__x)
}

#[inline]
pub unsafe fn op_eq_i32_i32_0_optional_i32_ref(__x: *const optional_i32, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_aec2f() {
        return *optional_i32::__Cr_op_deref_const_d203b(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_Unit_Unit_0(__x: *const optional_Unit, __v: *const temporal_rs_Unit) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional_Unit::op_deref(__x)).to_Value() as i32 == (*__v).to_Value() as i32;
    }
    false
}

#[inline]
pub unsafe fn op_eq_Unit_Value_0(__x: *const optional_Unit, __v: *const Unit_Value) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional_Unit::op_deref(__x)).to_Value() as i32 == *__v as i32;
    }
    false
}

#[inline]
pub unsafe fn op_eq_Priority_Priority_0(__x: *const optional_Priority, __v: *const Isolate_Priority) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_Priority::op_deref(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_9d3a(__x: *const optional_AtomicMemoryOrder, __v: *const AtomicMemoryOrder) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_AtomicMemoryOrder::op_deref_const(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_CodeKind_CodeKind_0(__x: *const optional_CodeKind, __v: *const CodeKind) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_CodeKind::op_deref(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_GarbageCollector_3db1(__x: *const optional_GarbageCollector, __v: *const GarbageCollector) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_GarbageCollector::op_deref(__x) == *__v;
    }
    false
}

#[inline]
pub unsafe fn op_eq_f679(__x: *const optional_Tagged_NativeContext, __v: *const Tagged_NativeContext) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional_Tagged_NativeContext::op_deref_const(__x)).base.base.op_eq_1_usize((*__v).base.base);
    }
    false
}

#[inline]
pub unsafe fn op_eq_i32_i32_0(__v: *const i32, __x: *const optional_i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_aec2f() {
        return *__v == *optional_i32::__Cr_op_deref_const_d203b(__x);
    }
    false
}

#[inline]
pub unsafe fn op_ne_bool_bool_0(__x: *const optional_bool, __v: *const bool) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_bool::op_deref_const(__x) != *__v;
    }
    true
}

#[inline]
pub unsafe fn op_ne_CodeKind_CodeKind_0(__x: *const optional_CodeKind, __v: *const CodeKind) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_CodeKind::op_deref(__x) != *__v;
    }
    true
}

#[inline]
pub unsafe fn op_ne_d9c7(__x: *const optional_EmbedderStackStateOrigin, __v: *const EmbedderStackStateOrigin) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_EmbedderStackStateOrigin::op_deref(__x) != *__v;
    }
    true
}

#[inline]
pub unsafe fn op_ne_i32_i32_0(__v: *const i32, __x: *const optional_i32) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_aec2f() {
        return *__v != *optional_i32::__Cr_op_deref_const_d203b(__x);
    }
    true
}

#[inline]
pub unsafe fn op_lt_isize_i32_0(__x: *const optional_isize, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_isize::op_deref_const(__x) < *__v as isize;
    }
    true
}

#[inline]
pub unsafe fn op_lt_usize_usize_0(__x: *const optional_usize, __v: *const usize) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_914d6() {
        return *optional_usize::__Cr_op_deref_const_fee27(__x) < *__v;
    }
    true
}

#[inline]
pub unsafe fn op_le_isize_i32_0(__x: *const optional_isize, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_isize::op_deref_const(__x) <= *__v as isize;
    }
    true
}

#[inline]
pub unsafe fn op_ge_isize_i32_0(__x: *const optional_isize, __v: *const i32) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_isize::op_deref_const(__x) >= *__v as isize;
    }
    false
}

#[inline]
pub unsafe fn op_ge_CodeKind_CodeKind_0(__x: *const optional_CodeKind, __v: *const CodeKind) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return *optional_CodeKind::op_deref(__x) >= *__v;
    }
    false
}
