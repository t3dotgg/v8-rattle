// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::lib::__bit::invert_if::{__invert_if_0_usize, __invert_if_1_usize};
use crate::lib::__bit_reference::{__middle_mask_usize, __trailing_mask_usize};
use crate::lib::__functional::identity::__identity;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__algorithm::find::__find_i32_i32___identity_0;
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_4c5d, __rewrap_iter_Node_ptr_ptr_c16f, __rewrap_iter_i32_ptr_i32_ptr_1eb3, __unwrap_iter_0f73,
    __unwrap_iter_0ffa, __unwrap_iter_Node_ptr_ptr_d11b, __unwrap_iter_f92a, __unwrap_iter_i32_ptr_75bc,
};
use crate::src::copies::lib::__bit::countr::__countr_zero_usize;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_BasePage_ptr_ptr, __wrap_iter_const_HeapBase_ptr_ptr, __wrap_iter_const_i32_ptr,
    __wrap_iter_const_u32_ptr, __wrap_iter_void_ptr_ptr,
};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::wasm::value_type::{GenericKind, Nullability};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::include::cppgc::member::{BasicMember_GCed_50b4, op_eq_GCed_a9de};
use crate::test_::unittests::copies::lib::__algorithm::find_if::{
    __find_if_1573, __find_if_BasePage_ptr_ptr_039e, __find_if_BasePage_ptr_ptr_6a36, __find_if_BasePage_ptr_ptr_dd6f,
    __find_if_Node_ptr_ptr_1607, __find_if_d3d2, __find_if_void_ptr_ptr_37dc, __find_if_void_ptr_ptr_77ca,
    __find_if_void_ptr_ptr_a74c, __find_if_void_ptr_ptr_e73b, __find_if_void_ptr_ptr_f6e2,
};
use crate::test_::unittests::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_1128, __rewrap_iter_17db, __rewrap_iter_1c30, __rewrap_iter_1f74, __rewrap_iter_3448,
    __rewrap_iter_4402, __rewrap_iter_4e05, __rewrap_iter_55fc, __rewrap_iter_8454, __rewrap_iter_9abb,
    __rewrap_iter_a803, __rewrap_iter_b672, __rewrap_iter_c052, __rewrap_iter_d509, __rewrap_iter_e1bd,
    __rewrap_iter_e503, __unwrap_iter_0b8b, __unwrap_iter_3078, __unwrap_iter_4040, __unwrap_iter_44f5,
    __unwrap_iter_5ab0, __unwrap_iter_63ec, __unwrap_iter_6a3a, __unwrap_iter_7451, __unwrap_iter_9c93,
    __unwrap_iter_a1db, __unwrap_iter_cbef, __unwrap_iter_d7e4, __unwrap_iter_dfb2, __unwrap_iter_e6fc,
};
use crate::test_::unittests::copies::lib::__bit_reference::{__bit_iterator_vector_bool_1, op_sub};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_b997, __wrap_iter_const_DefaultExportKind_ptr, __wrap_iter_const_DriverActionKind_ptr,
    __wrap_iter_const_EdgeKind_ptr, __wrap_iter_const_GenericKind_ptr, __wrap_iter_const_Nullability_ptr,
    __wrap_iter_const_OpKind_ptr, __wrap_iter_const_SyntheticModuleKind_ptr, __wrap_iter_const_ThenSettleKind_ptr,
    __wrap_iter_const_WasmOpcode_ptr, __wrap_iter_const_WrapperKind_ptr,
};
use crate::test_::unittests::copies::lib::__string::constexpr_c_functions::{
    __constexpr_memchr_8270, __constexpr_memchr_8826, __constexpr_memchr_ba51,
    __constexpr_memchr_const_EdgeKind_EdgeKind, __constexpr_memchr_const_Nullability_Nullability,
    __constexpr_memchr_const_OpKind_OpKind, __constexpr_memchr_const_WrapperKind_WrapperKind, __constexpr_memchr_f1e3,
};
use crate::test_::unittests::copies::lib::cwchar::{
    __constexpr_wmemchr_const_GenericKind_GenericKind, __constexpr_wmemchr_const_WasmOpcode_WasmOpcode,
    __constexpr_wmemchr_const_i32_i32, __constexpr_wmemchr_const_u32_u32,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{LargeSampledObject, SampledObject};
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;

// generic implementation
#[inline]
pub unsafe fn __find_generic_571b(
    __first: *const BasicMember_GCed_50b4,
    __last: *const BasicMember_GCed_50b4,
    __value: *const *const GCed,
    __proj: *mut __identity,
) -> *const BasicMember_GCed_50b4 {
    __find_if_1573(__first, __last, &mut __find_generic_571b_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_BasePage_ptr_ptr_7dbc(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut BasePage,
    __proj: *mut __identity,
) -> *mut *mut BasePage {
    __find_if_BasePage_ptr_ptr_dd6f(
        __first,
        __last,
        &mut __find_generic_BasePage_ptr_ptr_7dbc_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_BasePage_ptr_ptr_4ce4(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut LargePage,
    __proj: *mut __identity,
) -> *mut *mut BasePage {
    __find_if_BasePage_ptr_ptr_6a36(
        __first,
        __last,
        &mut __find_generic_BasePage_ptr_ptr_4ce4_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_BasePage_ptr_ptr_f176(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut NormalPage,
    __proj: *mut __identity,
) -> *mut *mut BasePage {
    __find_if_BasePage_ptr_ptr_039e(
        __first,
        __last,
        &mut __find_generic_BasePage_ptr_ptr_f176_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_dab2(
    __first: *const *mut HeapBase,
    __last: *const *mut HeapBase,
    __value: *const *const HeapBase,
    __proj: *mut __identity,
) -> *const *mut HeapBase {
    __find_if_d3d2(__first, __last, &mut __find_generic_dab2_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_Node_ptr_ptr_e911(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __value: *const *mut Node,
    __proj: *mut __identity,
) -> *mut *mut Node {
    __find_if_Node_ptr_ptr_1607(__first, __last, &mut __find_generic_Node_ptr_ptr_e911_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_void_ptr_ptr_71be(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *const rt::c_void,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __find_if_void_ptr_ptr_37dc(__first, __last, &mut __find_generic_void_ptr_ptr_71be_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_void_ptr_ptr_3062(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut LargeSampledObject,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __find_if_void_ptr_ptr_a74c(__first, __last, &mut __find_generic_void_ptr_ptr_3062_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_void_ptr_ptr_0bb7(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut SampledObject,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __find_if_void_ptr_ptr_f6e2(__first, __last, &mut __find_generic_void_ptr_ptr_0bb7_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_void_ptr_ptr_b4aa(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut u8,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __find_if_void_ptr_ptr_e73b(__first, __last, &mut __find_generic_void_ptr_ptr_b4aa_Lambda { __value }, __proj)
}

#[inline]
pub unsafe fn __find_generic_void_ptr_ptr_f9db(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut rt::c_void,
    __proj: *mut __identity,
) -> *mut *mut rt::c_void {
    __find_if_void_ptr_ptr_77ca(__first, __last, &mut __find_generic_void_ptr_ptr_f9db_Lambda { __value }, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_571b_Lambda {
    pub __value: *const *const GCed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_dab2_Lambda {
    pub __value: *const *const HeapBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_void_ptr_ptr_71be_Lambda {
    pub __value: *const *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_BasePage_ptr_ptr_7dbc_Lambda {
    pub __value: *const *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_void_ptr_ptr_3062_Lambda {
    pub __value: *const *mut LargeSampledObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_Node_ptr_ptr_e911_Lambda {
    pub __value: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_void_ptr_ptr_0bb7_Lambda {
    pub __value: *const *mut SampledObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_BasePage_ptr_ptr_4ce4_Lambda {
    pub __value: *const *mut LargePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_BasePage_ptr_ptr_f176_Lambda {
    pub __value: *const *mut NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_void_ptr_ptr_f9db_Lambda {
    pub __value: *const *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_void_ptr_ptr_b4aa_Lambda {
    pub __value: *const *mut u8,
}

impl __find_generic_571b_Lambda {
    #[inline]
    pub unsafe fn call_352f(this: *const Self, __val: *const BasicMember_GCed_50b4) -> bool {
        op_eq_GCed_a9de(__val, *(*this).__value)
    }
}

impl __find_generic_BasePage_ptr_ptr_7dbc_Lambda {
    #[inline]
    pub unsafe fn call_BasePage_ptr_ref(this: *const Self, __val: *mut BasePage) -> bool { __val == *(*this).__value }
}

impl __find_generic_BasePage_ptr_ptr_4ce4_Lambda {
    #[inline]
    pub unsafe fn call_BasePage_ptr_ref(this: *const Self, __val: *mut BasePage) -> bool {
        __val == *(*this).__value as *mut BasePage
    }
}

impl __find_generic_BasePage_ptr_ptr_f176_Lambda {
    #[inline]
    pub unsafe fn call_BasePage_ptr_ref(this: *const Self, __val: *mut BasePage) -> bool {
        __val == *(*this).__value as *mut BasePage
    }
}

impl __find_generic_dab2_Lambda {
    #[inline]
    pub unsafe fn call_HeapBase_ptr_ref(this: *const Self, __val: *mut HeapBase) -> bool {
        __val as *const HeapBase == *(*this).__value
    }
}

impl __find_generic_Node_ptr_ptr_e911_Lambda {
    #[inline]
    pub unsafe fn call_Node_ptr_ref(this: *const Self, __val: *mut Node) -> bool { __val == *(*this).__value }
}

impl __find_generic_void_ptr_ptr_71be_Lambda {
    #[inline]
    pub unsafe fn call_void_ptr_ref(this: *const Self, __val: *mut rt::c_void) -> bool {
        __val as *const rt::c_void == *(*this).__value
    }
}

impl __find_generic_void_ptr_ptr_3062_Lambda {
    #[inline]
    pub unsafe fn call_void_ptr_ref(this: *const Self, __val: *mut rt::c_void) -> bool {
        __val == *(*this).__value as *mut rt::c_void
    }
}

impl __find_generic_void_ptr_ptr_0bb7_Lambda {
    #[inline]
    pub unsafe fn call_void_ptr_ref(this: *const Self, __val: *mut rt::c_void) -> bool {
        __val == *(*this).__value as *mut rt::c_void
    }
}

impl __find_generic_void_ptr_ptr_b4aa_Lambda {
    #[inline]
    pub unsafe fn call_void_ptr_ref(this: *const Self, __val: *mut rt::c_void) -> bool {
        __val == *(*this).__value as *mut rt::c_void
    }
}

impl __find_generic_void_ptr_ptr_f9db_Lambda {
    #[inline]
    pub unsafe fn call_void_ptr_ref(this: *const Self, __val: *mut rt::c_void) -> bool { __val == *(*this).__value }
}

#[inline]
pub unsafe fn __find_8ed3(
    __first: *const BasicMember_GCed_50b4,
    __last: *const BasicMember_GCed_50b4,
    __value: *const *const GCed,
    __proj: *mut __identity,
) -> *const BasicMember_GCed_50b4 {
    __find_generic_571b(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_BasePage_ptr_ptr_1195(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut LargePage,
    __proj: *mut __identity,
) -> *mut *mut BasePage {
    __find_generic_BasePage_ptr_ptr_4ce4(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_BasePage_ptr_ptr_04fe(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut NormalPage,
    __proj: *mut __identity,
) -> *mut *mut BasePage {
    __find_generic_BasePage_ptr_ptr_f176(__first, __last, __value, __proj)
}

// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_const_i32_i32___identity_0(
    __first: *const i32,
    __last: *const i32,
    __value: i32,
    p4: __identity,
) -> *const i32 {
    let ret_ = __constexpr_wmemchr_const_i32_i32(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_const_u32_u32___identity_0(
    __first: *const u32,
    __last: *const u32,
    __value: u32,
    p4: __identity,
) -> *const u32 {
    let ret_ = __constexpr_wmemchr_const_u32_u32(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_b21f(
    __first: *const DefaultExportKind,
    __last: *const DefaultExportKind,
    __value: DefaultExportKind,
    p4: __identity,
) -> *const DefaultExportKind {
    let ret_ = __constexpr_memchr_8826(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_a8a5(
    __first: *const DriverActionKind,
    __last: *const DriverActionKind,
    __value: DriverActionKind,
    p4: __identity,
) -> *const DriverActionKind {
    let ret_ = __constexpr_memchr_f1e3(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_const_EdgeKind_9f38(
    __first: *const EdgeKind,
    __last: *const EdgeKind,
    __value: EdgeKind,
    p4: __identity,
) -> *const EdgeKind {
    let ret_ = __constexpr_memchr_const_EdgeKind_EdgeKind(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_const_OpKind_OpKind___identity_0(
    __first: *const OpKind,
    __last: *const OpKind,
    __value: OpKind,
    p4: __identity,
) -> *const OpKind {
    let ret_ = __constexpr_memchr_const_OpKind_OpKind(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_bfa3(
    __first: *const SyntheticModuleKind,
    __last: *const SyntheticModuleKind,
    __value: SyntheticModuleKind,
    p4: __identity,
) -> *const SyntheticModuleKind {
    let ret_ = __constexpr_memchr_ba51(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_bbfc(
    __first: *const ThenSettleKind,
    __last: *const ThenSettleKind,
    __value: ThenSettleKind,
    p4: __identity,
) -> *const ThenSettleKind {
    let ret_ = __constexpr_memchr_8270(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_571c(
    __first: *const WrapperKind,
    __last: *const WrapperKind,
    __value: WrapperKind,
    p4: __identity,
) -> *const WrapperKind {
    let ret_ =
        __constexpr_memchr_const_WrapperKind_WrapperKind(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_a214(
    __first: *const GenericKind,
    __last: *const GenericKind,
    __value: GenericKind,
    p4: __identity,
) -> *const GenericKind {
    let ret_ =
        __constexpr_wmemchr_const_GenericKind_GenericKind(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_377d(
    __first: *const Nullability,
    __last: *const Nullability,
    __value: Nullability,
    p4: __identity,
) -> *const Nullability {
    let ret_ =
        __constexpr_memchr_const_Nullability_Nullability(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_const_WasmOpcode_8175(
    __first: *const WasmOpcode,
    __last: *const WasmOpcode,
    __value: WasmOpcode,
    p4: __identity,
) -> *const WasmOpcode {
    let ret_ =
        __constexpr_wmemchr_const_WasmOpcode_WasmOpcode(__first, __value, rt::ptr_diff(__last, __first) as usize);
    if !ret_.is_null() {
        return ret_;
    }
    __last
}

#[inline]
pub unsafe fn __find_BasePage_ptr_d5b2(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __value: *const *mut BasePage,
    p4: __identity,
) -> *mut *mut BasePage {
    let mut proj = rt::room!(__identity);
    __find_generic_BasePage_ptr_ptr_7dbc(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_a0f7(
    __first: *const *mut HeapBase,
    __last: *const *mut HeapBase,
    __value: *const *const HeapBase,
    p4: __identity,
) -> *const *mut HeapBase {
    let mut proj = rt::room!(__identity);
    __find_generic_dab2(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_Node_ptr_Node_ptr___identity_0(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __value: *const *mut Node,
    p4: __identity,
) -> *mut *mut Node {
    let mut proj = rt::room!(__identity);
    __find_generic_Node_ptr_ptr_e911(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_void_ptr_db43(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *const rt::c_void,
    p4: __identity,
) -> *mut *mut rt::c_void {
    let mut proj = rt::room!(__identity);
    __find_generic_void_ptr_ptr_71be(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_void_ptr_2ee1(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut LargeSampledObject,
    p4: __identity,
) -> *mut *mut rt::c_void {
    let mut proj = rt::room!(__identity);
    __find_generic_void_ptr_ptr_3062(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_void_ptr_dde7(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut SampledObject,
    p4: __identity,
) -> *mut *mut rt::c_void {
    let mut proj = rt::room!(__identity);
    __find_generic_void_ptr_ptr_0bb7(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_void_ptr_u8_ptr___identity_0(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut u8,
    p4: __identity,
) -> *mut *mut rt::c_void {
    let mut proj = rt::room!(__identity);
    __find_generic_void_ptr_ptr_b4aa(__first, __last, __value, &raw mut proj)
}

#[inline]
pub unsafe fn __find_void_ptr_void_ptr___identity_0(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __value: *const *mut rt::c_void,
    p4: __identity,
) -> *mut *mut rt::c_void {
    let mut proj = rt::room!(__identity);
    __find_generic_void_ptr_ptr_f9db(__first, __last, __value, &raw mut proj)
}

// __bit_iterator implementation
#[inline]
pub unsafe fn __find_bool_0_vector_bool_1(
    mut __first: __bit_iterator_vector_bool_1,
    mut __n: usize,
) -> __bit_iterator_vector_bool_1 {
    let bits_per_word: i32 = 64;
    // do first partial word
    if __first.__ctz_ != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
        let dn: usize = clz_f.min(__n);
        let m = __middle_mask_usize(clz_f.wrapping_sub(dn) as u32, __first.__ctz_);
        let b: usize = __invert_if_1_usize(*__first.__seg_) & m;
        if b != 0 {
            return __bit_iterator_vector_bool_1::new(__first.__seg_, __countr_zero_usize(b) as u32);
        }
        if __n == dn {
            return __first.op_add(__n as isize);
        }
        __n = __n.wrapping_sub(dn);
        __first.__seg_ = __first.__seg_.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        let b_2 = __invert_if_1_usize(*__first.__seg_);
        if b_2 != 0 {
            return __bit_iterator_vector_bool_1::new(__first.__seg_, __countr_zero_usize(b_2) as u32);
        }
        __first.__seg_ = __first.__seg_.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m_2 = __trailing_mask_usize((bits_per_word as usize).wrapping_sub(__n) as u32);
        let b_3: usize = __invert_if_1_usize(*__first.__seg_) & m_2;
        if b_3 != 0 {
            return __bit_iterator_vector_bool_1::new(__first.__seg_, __countr_zero_usize(b_3) as u32);
        }
    }
    __bit_iterator_vector_bool_1::new(__first.__seg_, __n as u32)
}

#[inline]
pub unsafe fn __find_bool_1_vector_bool_1(
    mut __first: __bit_iterator_vector_bool_1,
    mut __n: usize,
) -> __bit_iterator_vector_bool_1 {
    let bits_per_word: i32 = 64;
    // do first partial word
    if __first.__ctz_ != 0 {
        let clz_f = (bits_per_word as u32).wrapping_sub(__first.__ctz_) as usize;
        let dn: usize = clz_f.min(__n);
        let m = __middle_mask_usize(clz_f.wrapping_sub(dn) as u32, __first.__ctz_);
        let b: usize = __invert_if_0_usize(*__first.__seg_) & m;
        if b != 0 {
            return __bit_iterator_vector_bool_1::new(__first.__seg_, __countr_zero_usize(b) as u32);
        }
        if __n == dn {
            return __first.op_add(__n as isize);
        }
        __n = __n.wrapping_sub(dn);
        __first.__seg_ = __first.__seg_.add(1);
    }
    // do middle whole words
    while __n >= bits_per_word as usize {
        let b_2 = __invert_if_0_usize(*__first.__seg_);
        if b_2 != 0 {
            return __bit_iterator_vector_bool_1::new(__first.__seg_, __countr_zero_usize(b_2) as u32);
        }
        __first.__seg_ = __first.__seg_.add(1);
        __n = __n.wrapping_sub(bits_per_word as usize);
    }
    // do last partial word
    if __n > 0 {
        let m_2 = __trailing_mask_usize((bits_per_word as usize).wrapping_sub(__n) as u32);
        let b_3: usize = __invert_if_0_usize(*__first.__seg_) & m_2;
        if b_3 != 0 {
            return __bit_iterator_vector_bool_1::new(__first.__seg_, __countr_zero_usize(b_3) as u32);
        }
    }
    __bit_iterator_vector_bool_1::new(__first.__seg_, __n as u32)
}

#[inline]
pub unsafe fn __find_vector_bool_1_bool___identity_0(
    __first: __bit_iterator_vector_bool_1,
    __last: __bit_iterator_vector_bool_1,
    __value: bool,
    p4: __identity,
) -> __bit_iterator_vector_bool_1 {
    if __value {
        return __find_bool_1_vector_bool_1(__first, op_sub(__last, __first) as usize);
    }
    __find_bool_0_vector_bool_1(__first, op_sub(__last, __first) as usize)
}

// public API
#[inline]
pub unsafe fn find_i32_ptr_i32(__first: *mut i32, __last: *mut i32, __value: i32) -> *mut i32 {
    let proj = rt::room!(__identity);
    __rewrap_iter_i32_ptr_i32_ptr_1eb3(
        __first,
        __find_i32_i32___identity_0(
            __unwrap_iter_i32_ptr_75bc(__first),
            __unwrap_iter_i32_ptr_75bc(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn find_36eb(
    __first: __bit_iterator_vector_bool_1,
    __last: __bit_iterator_vector_bool_1,
    __value: bool,
) -> __bit_iterator_vector_bool_1 {
    let proj = rt::room!(__identity);
    __rewrap_iter_e503(
        __first,
        __find_vector_bool_1_bool___identity_0(__unwrap_iter_cbef(__first), __unwrap_iter_cbef(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_4e11(
    __first: __wrap_iter_b997,
    __last: __wrap_iter_b997,
    __value: *const *const GCed,
) -> __wrap_iter_b997 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_e1bd(
        __first,
        __find_8ed3(__unwrap_iter_44f5(__first), __unwrap_iter_44f5(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_const_i32_ptr_i32(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __value: i32,
) -> __wrap_iter_const_i32_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_1128(
        __first,
        __find_const_i32_i32___identity_0(__unwrap_iter_f92a(__first), __unwrap_iter_f92a(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_const_u32_ptr_u32(
    __first: __wrap_iter_const_u32_ptr,
    __last: __wrap_iter_const_u32_ptr,
    __value: u32,
) -> __wrap_iter_const_u32_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_4402(
        __first,
        __find_const_u32_u32___identity_0(__unwrap_iter_0ffa(__first), __unwrap_iter_0ffa(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_4f18(
    __first: __wrap_iter_const_DefaultExportKind_ptr,
    __last: __wrap_iter_const_DefaultExportKind_ptr,
    __value: DefaultExportKind,
) -> __wrap_iter_const_DefaultExportKind_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_4e05(__first, __find_b21f(__unwrap_iter_e6fc(__first), __unwrap_iter_e6fc(__last), __value, proj))
}

#[inline]
pub unsafe fn find_99cb(
    __first: __wrap_iter_const_DriverActionKind_ptr,
    __last: __wrap_iter_const_DriverActionKind_ptr,
    __value: DriverActionKind,
) -> __wrap_iter_const_DriverActionKind_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_a803(__first, __find_a8a5(__unwrap_iter_d7e4(__first), __unwrap_iter_d7e4(__last), __value, proj))
}

#[inline]
pub unsafe fn find_8371(
    __first: __wrap_iter_const_EdgeKind_ptr,
    __last: __wrap_iter_const_EdgeKind_ptr,
    __value: EdgeKind,
) -> __wrap_iter_const_EdgeKind_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_c052(
        __first,
        __find_const_EdgeKind_9f38(__unwrap_iter_7451(__first), __unwrap_iter_7451(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_aa48(
    __first: __wrap_iter_const_OpKind_ptr,
    __last: __wrap_iter_const_OpKind_ptr,
    __value: OpKind,
) -> __wrap_iter_const_OpKind_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_1c30(
        __first,
        __find_const_OpKind_OpKind___identity_0(__unwrap_iter_dfb2(__first), __unwrap_iter_dfb2(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_f57d(
    __first: __wrap_iter_const_SyntheticModuleKind_ptr,
    __last: __wrap_iter_const_SyntheticModuleKind_ptr,
    __value: SyntheticModuleKind,
) -> __wrap_iter_const_SyntheticModuleKind_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_d509(__first, __find_bfa3(__unwrap_iter_5ab0(__first), __unwrap_iter_5ab0(__last), __value, proj))
}

#[inline]
pub unsafe fn find_209e(
    __first: __wrap_iter_const_ThenSettleKind_ptr,
    __last: __wrap_iter_const_ThenSettleKind_ptr,
    __value: ThenSettleKind,
) -> __wrap_iter_const_ThenSettleKind_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_3448(__first, __find_bbfc(__unwrap_iter_63ec(__first), __unwrap_iter_63ec(__last), __value, proj))
}

#[inline]
pub unsafe fn find_0efd(
    __first: __wrap_iter_const_WrapperKind_ptr,
    __last: __wrap_iter_const_WrapperKind_ptr,
    __value: WrapperKind,
) -> __wrap_iter_const_WrapperKind_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_55fc(__first, __find_571c(__unwrap_iter_a1db(__first), __unwrap_iter_a1db(__last), __value, proj))
}

#[inline]
pub unsafe fn find_ac6d(
    __first: __wrap_iter_const_GenericKind_ptr,
    __last: __wrap_iter_const_GenericKind_ptr,
    __value: GenericKind,
) -> __wrap_iter_const_GenericKind_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_17db(__first, __find_a214(__unwrap_iter_3078(__first), __unwrap_iter_3078(__last), __value, proj))
}

#[inline]
pub unsafe fn find_de62(
    __first: __wrap_iter_const_Nullability_ptr,
    __last: __wrap_iter_const_Nullability_ptr,
    __value: Nullability,
) -> __wrap_iter_const_Nullability_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_b672(__first, __find_377d(__unwrap_iter_6a3a(__first), __unwrap_iter_6a3a(__last), __value, proj))
}

#[inline]
pub unsafe fn find_2a3f(
    __first: __wrap_iter_const_WasmOpcode_ptr,
    __last: __wrap_iter_const_WasmOpcode_ptr,
    __value: WasmOpcode,
) -> __wrap_iter_const_WasmOpcode_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_9abb(
        __first,
        __find_const_WasmOpcode_8175(__unwrap_iter_4040(__first), __unwrap_iter_4040(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_813d(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
    __value: *const *mut BasePage,
) -> __wrap_iter_BasePage_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_4c5d(
        __first,
        __find_BasePage_ptr_d5b2(__unwrap_iter_0f73(__first), __unwrap_iter_0f73(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_7e09(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
    __value: *const *mut LargePage,
) -> __wrap_iter_BasePage_ptr_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_4c5d(
        __first,
        __find_BasePage_ptr_ptr_1195(__unwrap_iter_0f73(__first), __unwrap_iter_0f73(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_4c13(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
    __value: *const *mut NormalPage,
) -> __wrap_iter_BasePage_ptr_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_4c5d(
        __first,
        __find_BasePage_ptr_ptr_04fe(__unwrap_iter_0f73(__first), __unwrap_iter_0f73(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_b676(
    __first: __wrap_iter_const_HeapBase_ptr_ptr,
    __last: __wrap_iter_const_HeapBase_ptr_ptr,
    __value: *const *const HeapBase,
) -> __wrap_iter_const_HeapBase_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_1f74(__first, __find_a0f7(__unwrap_iter_9c93(__first), __unwrap_iter_9c93(__last), __value, proj))
}

#[inline]
pub unsafe fn find_51e2(
    __first: __wrap_iter_void_ptr_ptr,
    __last: __wrap_iter_void_ptr_ptr,
    __value: *const *const rt::c_void,
) -> __wrap_iter_void_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_8454(
        __first,
        __find_void_ptr_db43(__unwrap_iter_0b8b(__first), __unwrap_iter_0b8b(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_daf6(
    __first: __wrap_iter_void_ptr_ptr,
    __last: __wrap_iter_void_ptr_ptr,
    __value: *const *mut LargeSampledObject,
) -> __wrap_iter_void_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_8454(
        __first,
        __find_void_ptr_2ee1(__unwrap_iter_0b8b(__first), __unwrap_iter_0b8b(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_cf4c(
    __first: __wrap_iter_void_ptr_ptr,
    __last: __wrap_iter_void_ptr_ptr,
    __value: *const *mut SampledObject,
) -> __wrap_iter_void_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_8454(
        __first,
        __find_void_ptr_dde7(__unwrap_iter_0b8b(__first), __unwrap_iter_0b8b(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find___wrap_iter_void_ptr_ptr_u8_ptr(
    __first: __wrap_iter_void_ptr_ptr,
    __last: __wrap_iter_void_ptr_ptr,
    __value: *const *mut u8,
) -> __wrap_iter_void_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_8454(
        __first,
        __find_void_ptr_u8_ptr___identity_0(__unwrap_iter_0b8b(__first), __unwrap_iter_0b8b(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_0f37(
    __first: __wrap_iter_void_ptr_ptr,
    __last: __wrap_iter_void_ptr_ptr,
    __value: *const *mut rt::c_void,
) -> __wrap_iter_void_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_8454(
        __first,
        __find_void_ptr_void_ptr___identity_0(__unwrap_iter_0b8b(__first), __unwrap_iter_0b8b(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_Node_ptr_ptr_Node_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __value: *const *mut Node,
) -> *mut *mut Node {
    let proj = rt::room!(__identity);
    __rewrap_iter_Node_ptr_ptr_c16f(
        __first,
        __find_Node_ptr_Node_ptr___identity_0(
            __unwrap_iter_Node_ptr_ptr_d11b(__first),
            __unwrap_iter_Node_ptr_ptr_d11b(__last),
            __value,
            proj,
        ),
    )
}
