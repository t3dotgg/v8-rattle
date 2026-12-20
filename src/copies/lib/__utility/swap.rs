//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::lib::__functional::hash::__Cr_hash_1c9ed;
use crate::src::base::unique_array::UniqueArray;
use crate::src::bigint::bigint::Digits;
use crate::src::compiler::node_matchers::{Float64Matcher, FloatMatcher, HeapObjectMatcher};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
use crate::src::execution::frames::FrameSummary;
use crate::src::handles::handles::DirectHandleVector;
use crate::src::heap::list::List;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::struct_::AccessorPair;
use crate::src::regexp::regexp_ast::CharacterRange;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;
use crate::src::wasm::wasm_module::CallSiteFeedback;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    flat_hash_map_Isolate_ptr_8510, flat_hash_map_Isolate_ptr_9a48,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_c5c4;

#[inline]
pub unsafe fn swap_aa6b(__x: *mut flat_hash_map_Isolate_ptr_8510, __y: *mut flat_hash_map_Isolate_ptr_8510) {
    let mut t = flat_hash_map_Isolate_ptr_8510::new_T::<false>(__x);
    let ___t = rt::guard(&raw mut t);
    flat_hash_map_Isolate_ptr_8510::op_assign_flat_hash_map_Isolate_ptr_8510_ref(__x, __y);
    flat_hash_map_Isolate_ptr_8510::op_assign_flat_hash_map_Isolate_ptr_8510_ref(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_b8d8(__x: *mut flat_hash_map_Isolate_ptr_9a48, __y: *mut flat_hash_map_Isolate_ptr_9a48) {
    let mut t = flat_hash_map_Isolate_ptr_9a48::new_T::<false>(__x);
    let ___t = rt::guard(&raw mut t);
    flat_hash_map_Isolate_ptr_9a48::op_assign_flat_hash_map_Isolate_ptr_9a48_ref(__x, __y);
    flat_hash_map_Isolate_ptr_9a48::op_assign_flat_hash_map_Isolate_ptr_9a48_ref(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_1038(__x: *mut flat_hash_set_c5c4, __y: *mut flat_hash_set_c5c4) {
    let mut t = flat_hash_set_c5c4::absl_new_T_46921(__x);
    let ___t = rt::guard(&raw mut t);
    flat_hash_set_c5c4::op_assign(__x, __y);
    flat_hash_set_c5c4::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_hash_NativeModule_ptr(
    __x: *mut __Cr_hash_1c9ed<*mut NativeModule>,
    __y: *mut __Cr_hash_1c9ed<*mut NativeModule>,
) {
    let t = *__x;
    __Cr_hash_1c9ed::<*mut NativeModule>::op_assign(__x, *__y);
    __Cr_hash_1c9ed::<*mut NativeModule>::op_assign(__y, t);
}

#[inline]
pub unsafe fn swap_UniqueArray_CallSiteFeedback(
    __x: *mut UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>,
    __y: *mut UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>,
) {
    rt::local!(t, UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>);
    UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::ctor_CallSiteFeedback(t, __x);
    let ___t = rt::guard(t);
    UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_assign_T_85_e5aff(__x, __y);
    UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_assign_T_85_e5aff(__y, t);
}

#[inline]
pub unsafe fn swap_Digits(__x: *mut Digits, __y: *mut Digits) {
    let mut t = *__x;
    Digits::op_assign(__x, __y);
    Digits::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_SharedFunctionInfoAndCount(
    __x: *mut SharedFunctionInfoAndCount,
    __y: *mut SharedFunctionInfoAndCount,
) {
    let mut t = *__x;
    SharedFunctionInfoAndCount::op_assign(__x, __y);
    SharedFunctionInfoAndCount::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_BreakLocation(__x: *mut BreakLocation, __y: *mut BreakLocation) {
    let mut t = *__x;
    BreakLocation::op_assign(__x, __y);
    BreakLocation::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_DirectHandleVector_AccessorPair(
    __x: *mut DirectHandleVector<AccessorPair>,
    __y: *mut DirectHandleVector<AccessorPair>,
) {
    let mut t = DirectHandleVector::<AccessorPair>::new(__x);
    let ___t = rt::guard(&raw mut t);
    DirectHandleVector::<AccessorPair>::op_assign(__x, __y);
    DirectHandleVector::<AccessorPair>::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_FrameSummary(__x: *mut FrameSummary, __y: *mut FrameSummary) {
    let mut t = *__x;
    let ___t = rt::guard(&raw mut t);
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ZoneList_CharacterRange(__x: *mut ZoneList<CharacterRange>, __y: *mut ZoneList<CharacterRange>) {
    rt::local!(t, ZoneList<CharacterRange>);
    ZoneList::<CharacterRange>::ctor(t, __x);
    ZoneList::<CharacterRange>::op_assign(__x, __y);
    ZoneList::<CharacterRange>::op_assign(__y, t);
}

#[inline]
pub unsafe fn swap_Float64Matcher(__x: *mut Float64Matcher, __y: *mut Float64Matcher) {
    let mut t = *__x;
    Float64Matcher::op_assign(__x, __y);
    Float64Matcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Float32Matcher(__x: *mut FloatMatcher<f32, 30>, __y: *mut FloatMatcher<f32, 30>) {
    let mut t = *__x;
    FloatMatcher::<f32, 30>::op_assign(__x, __y);
    FloatMatcher::<f32, 30>::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_HeapObjectMatcher(__x: *mut HeapObjectMatcher, __y: *mut HeapObjectMatcher) {
    let mut t = *__x;
    HeapObjectMatcher::op_assign(__x, __y);
    HeapObjectMatcher::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_List_MutablePage(__x: *mut List<MutablePage>, __y: *mut List<MutablePage>) {
    let mut t = List::<MutablePage>::new_List_MutablePage_ref(__x);
    List::<MutablePage>::op_assign(__x, __y);
    List::<MutablePage>::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_CachedDebuggingCode(
    __x: *mut DebugInfoImpl_CachedDebuggingCode,
    __y: *mut DebugInfoImpl_CachedDebuggingCode,
) {
    rt::local!(t, DebugInfoImpl_CachedDebuggingCode);
    DebugInfoImpl_CachedDebuggingCode::ctor(t, __x);
    let ___t = rt::guard(t);
    DebugInfoImpl_CachedDebuggingCode::op_assign(__x, __y);
    DebugInfoImpl_CachedDebuggingCode::op_assign(__y, t);
}
