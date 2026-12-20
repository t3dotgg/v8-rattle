//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_pair_i32_i32_ptr, __wrap_iter_pair_u32_u32_ptr};
use crate::src::copies::lib::__memory::pointer_traits::__to_address_i8_ptr;
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::src::copies::lib::map::__map_iterator_51cf;
use crate::test_::common::copies::lib::__iterator::insert_iterator::{
    insert_iterator_unordered_set_string, insert_iterator_vector_string,
};
use crate::test_::common::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_TestInfo_ptr_ptr, reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Entry_ptr, __wrap_iter_Global_Context_ptr, __wrap_iter_TestInfo_ptr_ptr,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    __to_address_EditType, __to_address_Global_Context, __to_address_TestEventListener_ptr, __to_address_TestInfo_ptr,
    __to_address_TestSuite_ptr, __to_address_V8URLBreakpoint, __to_address___wrap_iter_Entry_ptr_0,
    __to_address___wrap_iter_Global_Context_ptr_0, __to_address___wrap_iter_TestInfo_ptr_ptr_0,
    __to_address___wrap_iter_pair_i32_i32_ptr_0, __to_address___wrap_iter_pair_u32_u32_ptr_0, __to_address_a5e6,
    __to_address_const_EditType, __to_address_const_V8URLBreakpoint, __to_address_const_pair_WasmValue_WasmValue,
    __to_address_const_path, __to_address_pair_WasmValue_WasmValue, __to_address_path,
    __to_address_variant_WasmValue_PrintSymbol,
};
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestEventListener, TestInfo, TestSuite};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_f5bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_e239 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_insert_iterator_vector_string_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_277b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9b40 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_e239 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: insert_iterator_unordered_set_string,
        __iter: insert_iterator_unordered_set_string,
    ) -> insert_iterator_unordered_set_string {
        __iter
    }
}

impl __unwrap_iter_impl_insert_iterator_vector_string_0 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: insert_iterator_vector_string,
        __iter: insert_iterator_vector_string,
    ) -> insert_iterator_vector_string {
        __iter
    }
}

impl __unwrap_iter_impl_277b {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
        __iter: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
    ) -> reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_9b40 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_TestInfo_ptr_ptr,
        __iter: reverse_iterator_TestInfo_ptr_ptr,
    ) -> reverse_iterator_TestInfo_ptr_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_f5bc {
    #[inline]
    pub unsafe fn __unwrap(__i: __map_iterator_51cf) -> __map_iterator_51cf { __i }
}

impl __unwrap_iter_impl_e239 {
    #[inline]
    pub unsafe fn __unwrap(__i: insert_iterator_unordered_set_string) -> insert_iterator_unordered_set_string { __i }
}

impl __unwrap_iter_impl_insert_iterator_vector_string_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: insert_iterator_vector_string) -> insert_iterator_vector_string { __i }
}

impl __unwrap_iter_impl_277b {
    #[inline]
    pub unsafe fn __unwrap(
        __i: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
    ) -> reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
        __i
    }
}

impl __unwrap_iter_impl_9b40 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_TestInfo_ptr_ptr) -> reverse_iterator_TestInfo_ptr_ptr { __i }
}

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_i8_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_path_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_16b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_7e93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_EditType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_V8URLBreakpoint_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_pair_i32_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_pair_u32_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_TestInfo_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Global_Context_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Entry_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_path_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_WasmValue_WasmValue_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_539b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TestEventListener_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TestInfo_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TestSuite_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_EditType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Global_Context_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_V8URLBreakpoint_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut i8, __unwrapped_iter: *mut *mut i8) -> *mut *mut i8 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_i8_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_7e93 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const variant_WasmValue_PrintSymbol,
        __unwrapped_iter: *const variant_WasmValue_PrintSymbol,
    ) -> *const variant_WasmValue_PrintSymbol {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_a5e6(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_EditType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const EditType, __unwrapped_iter: *const EditType) -> *const EditType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_EditType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_V8URLBreakpoint_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const V8URLBreakpoint,
        __unwrapped_iter: *const V8URLBreakpoint,
    ) -> *const V8URLBreakpoint {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_V8URLBreakpoint(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_TestInfo_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_TestInfo_ptr_ptr,
        __unwrapped_iter: *mut *mut TestInfo,
    ) -> __wrap_iter_TestInfo_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_TestInfo_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Global_Context_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Global_Context_ptr,
        __unwrapped_iter: *mut Global_Context,
    ) -> __wrap_iter_Global_Context_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Global_Context_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_path_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut path, __unwrapped_iter: *mut path) -> *mut path {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_path(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_WasmValue_WasmValue_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_WasmValue_WasmValue,
        __unwrapped_iter: *mut pair_WasmValue_WasmValue,
    ) -> *mut pair_WasmValue_WasmValue {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_WasmValue_WasmValue(__orig_iter)))
    }
}

impl __unwrap_iter_impl_539b {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut variant_WasmValue_PrintSymbol,
        __unwrapped_iter: *mut variant_WasmValue_PrintSymbol,
    ) -> *mut variant_WasmValue_PrintSymbol {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_variant_WasmValue_PrintSymbol(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TestEventListener_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut TestEventListener,
        __unwrapped_iter: *mut *mut TestEventListener,
    ) -> *mut *mut TestEventListener {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TestEventListener_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TestInfo_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut TestInfo,
        __unwrapped_iter: *mut *mut TestInfo,
    ) -> *mut *mut TestInfo {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TestInfo_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TestSuite_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut TestSuite,
        __unwrapped_iter: *mut *mut TestSuite,
    ) -> *mut *mut TestSuite {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TestSuite_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_EditType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut EditType, __unwrapped_iter: *mut EditType) -> *mut EditType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_EditType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Global_Context_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut Global_Context,
        __unwrapped_iter: *mut Global_Context,
    ) -> *mut Global_Context {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Global_Context(__orig_iter)))
    }
}

impl __unwrap_iter_impl_V8URLBreakpoint_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut V8URLBreakpoint,
        __unwrapped_iter: *mut V8URLBreakpoint,
    ) -> *mut V8URLBreakpoint {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_V8URLBreakpoint(__orig_iter)))
    }
}

impl __unwrap_iter_impl_i8_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut i8) -> *mut *mut i8 { __to_address_i8_ptr(__i) }
}

impl __unwrap_iter_impl_const_path_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const path) -> *const path { __to_address_const_path(__i) }
}

impl __unwrap_iter_impl_16b3 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_WasmValue_WasmValue) -> *const pair_WasmValue_WasmValue {
        __to_address_const_pair_WasmValue_WasmValue(__i)
    }
}

impl __unwrap_iter_impl_7e93 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const variant_WasmValue_PrintSymbol) -> *const variant_WasmValue_PrintSymbol {
        __to_address_a5e6(__i)
    }
}

impl __unwrap_iter_impl_const_EditType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const EditType) -> *const EditType { __to_address_const_EditType(__i) }
}

impl __unwrap_iter_impl_const_V8URLBreakpoint_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const V8URLBreakpoint) -> *const V8URLBreakpoint {
        __to_address_const_V8URLBreakpoint(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_pair_i32_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_i32_i32_ptr) -> *mut pair_i32_i32 {
        __to_address___wrap_iter_pair_i32_i32_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_pair_u32_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_u32_u32_ptr) -> *mut pair_u32_u32 {
        __to_address___wrap_iter_pair_u32_u32_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_TestInfo_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_TestInfo_ptr_ptr) -> *mut *mut TestInfo {
        __to_address___wrap_iter_TestInfo_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Global_Context_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Global_Context_ptr) -> *mut Global_Context {
        __to_address___wrap_iter_Global_Context_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Entry_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Entry_ptr) -> *mut InstructionStatistics_Entry {
        __to_address___wrap_iter_Entry_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_path_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut path) -> *mut path { __to_address_path(__i) }
}

impl __unwrap_iter_impl_pair_WasmValue_WasmValue_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_WasmValue_WasmValue) -> *mut pair_WasmValue_WasmValue {
        __to_address_pair_WasmValue_WasmValue(__i)
    }
}

impl __unwrap_iter_impl_539b {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut variant_WasmValue_PrintSymbol) -> *mut variant_WasmValue_PrintSymbol {
        __to_address_variant_WasmValue_PrintSymbol(__i)
    }
}

impl __unwrap_iter_impl_TestEventListener_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut TestEventListener) -> *mut *mut TestEventListener {
        __to_address_TestEventListener_ptr(__i)
    }
}

impl __unwrap_iter_impl_TestInfo_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut TestInfo) -> *mut *mut TestInfo { __to_address_TestInfo_ptr(__i) }
}

impl __unwrap_iter_impl_TestSuite_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut TestSuite) -> *mut *mut TestSuite { __to_address_TestSuite_ptr(__i) }
}

impl __unwrap_iter_impl_EditType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut EditType) -> *mut EditType { __to_address_EditType(__i) }
}

impl __unwrap_iter_impl_Global_Context_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Global_Context) -> *mut Global_Context { __to_address_Global_Context(__i) }
}

impl __unwrap_iter_impl_V8URLBreakpoint_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut V8URLBreakpoint) -> *mut V8URLBreakpoint { __to_address_V8URLBreakpoint(__i) }
}

#[inline]
pub unsafe fn __unwrap_iter_i8_ptr_ptr_ef16(__i: *mut *mut i8) -> *mut *mut i8 {
    __unwrap_iter_impl_i8_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_path_ptr_ca0c(__i: *const path) -> *const path {
    __unwrap_iter_impl_const_path_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7a84(__i: *const pair_WasmValue_WasmValue) -> *const pair_WasmValue_WasmValue {
    __unwrap_iter_impl_16b3::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4c5c(__i: *const variant_WasmValue_PrintSymbol) -> *const variant_WasmValue_PrintSymbol {
    __unwrap_iter_impl_7e93::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1128(__i: *const EditType) -> *const EditType {
    __unwrap_iter_impl_const_EditType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_85b2(__i: *const V8URLBreakpoint) -> *const V8URLBreakpoint {
    __unwrap_iter_impl_const_V8URLBreakpoint_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3c30(__i: __map_iterator_51cf) -> __map_iterator_51cf {
    __unwrap_iter_impl_f5bc::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_23d3(__i: __wrap_iter_pair_i32_i32_ptr) -> *mut pair_i32_i32 {
    __unwrap_iter_impl___wrap_iter_pair_i32_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eab0(__i: __wrap_iter_pair_u32_u32_ptr) -> *mut pair_u32_u32 {
    __unwrap_iter_impl___wrap_iter_pair_u32_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ba72(__i: __wrap_iter_TestInfo_ptr_ptr) -> *mut *mut TestInfo {
    __unwrap_iter_impl___wrap_iter_TestInfo_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8ce5(__i: __wrap_iter_Global_Context_ptr) -> *mut Global_Context {
    __unwrap_iter_impl___wrap_iter_Global_Context_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e64b(__i: __wrap_iter_Entry_ptr) -> *mut InstructionStatistics_Entry {
    __unwrap_iter_impl___wrap_iter_Entry_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_path_ptr_c2e7(__i: *mut path) -> *mut path { __unwrap_iter_impl_path_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_16d0(__i: insert_iterator_unordered_set_string) -> insert_iterator_unordered_set_string {
    __unwrap_iter_impl_e239::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5d43(__i: insert_iterator_vector_string) -> insert_iterator_vector_string {
    __unwrap_iter_impl_insert_iterator_vector_string_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_205a(__i: *mut pair_WasmValue_WasmValue) -> *mut pair_WasmValue_WasmValue {
    __unwrap_iter_impl_pair_WasmValue_WasmValue_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2166(
    __i: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
) -> reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
    __unwrap_iter_impl_277b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_bd47(__i: reverse_iterator_TestInfo_ptr_ptr) -> reverse_iterator_TestInfo_ptr_ptr {
    __unwrap_iter_impl_9b40::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_57eb(__i: *mut variant_WasmValue_PrintSymbol) -> *mut variant_WasmValue_PrintSymbol {
    __unwrap_iter_impl_539b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7b3b(__i: *mut *mut TestEventListener) -> *mut *mut TestEventListener {
    __unwrap_iter_impl_TestEventListener_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_TestInfo_ptr_ptr_b1cb(__i: *mut *mut TestInfo) -> *mut *mut TestInfo {
    __unwrap_iter_impl_TestInfo_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1b64(__i: *mut *mut TestSuite) -> *mut *mut TestSuite {
    __unwrap_iter_impl_TestSuite_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_EditType_ptr_ef63(__i: *mut EditType) -> *mut EditType {
    __unwrap_iter_impl_EditType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_fe7e(__i: *mut Global_Context) -> *mut Global_Context {
    __unwrap_iter_impl_Global_Context_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4768(__i: *mut V8URLBreakpoint) -> *mut V8URLBreakpoint {
    __unwrap_iter_impl_V8URLBreakpoint_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_i8_ptr_ptr_2fb9(__orig_iter: *mut *mut i8, __iter: *mut *mut i8) -> *mut *mut i8 {
    __unwrap_iter_impl_i8_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e87b(
    __orig_iter: *const variant_WasmValue_PrintSymbol,
    __iter: *const variant_WasmValue_PrintSymbol,
) -> *const variant_WasmValue_PrintSymbol {
    __unwrap_iter_impl_7e93::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_373c(__orig_iter: *const EditType, __iter: *const EditType) -> *const EditType {
    __unwrap_iter_impl_const_EditType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_25a6(
    __orig_iter: *const V8URLBreakpoint,
    __iter: *const V8URLBreakpoint,
) -> *const V8URLBreakpoint {
    __unwrap_iter_impl_const_V8URLBreakpoint_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_23e3(
    __orig_iter: __wrap_iter_TestInfo_ptr_ptr,
    __iter: *mut *mut TestInfo,
) -> __wrap_iter_TestInfo_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_TestInfo_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4cd7(
    __orig_iter: __wrap_iter_Global_Context_ptr,
    __iter: *mut Global_Context,
) -> __wrap_iter_Global_Context_ptr {
    __unwrap_iter_impl___wrap_iter_Global_Context_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_path_ptr_4917(__orig_iter: *mut path, __iter: *mut path) -> *mut path {
    __unwrap_iter_impl_path_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_06f8(
    __orig_iter: insert_iterator_unordered_set_string,
    __iter: insert_iterator_unordered_set_string,
) -> insert_iterator_unordered_set_string {
    __unwrap_iter_impl_e239::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_51f9(
    __orig_iter: insert_iterator_vector_string,
    __iter: insert_iterator_vector_string,
) -> insert_iterator_vector_string {
    __unwrap_iter_impl_insert_iterator_vector_string_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_63a4(
    __orig_iter: *mut pair_WasmValue_WasmValue,
    __iter: *mut pair_WasmValue_WasmValue,
) -> *mut pair_WasmValue_WasmValue {
    __unwrap_iter_impl_pair_WasmValue_WasmValue_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ebea(
    __orig_iter: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
    __iter: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
) -> reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
    __unwrap_iter_impl_277b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_07c5(
    __orig_iter: reverse_iterator_TestInfo_ptr_ptr,
    __iter: reverse_iterator_TestInfo_ptr_ptr,
) -> reverse_iterator_TestInfo_ptr_ptr {
    __unwrap_iter_impl_9b40::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_47ba(
    __orig_iter: *mut variant_WasmValue_PrintSymbol,
    __iter: *mut variant_WasmValue_PrintSymbol,
) -> *mut variant_WasmValue_PrintSymbol {
    __unwrap_iter_impl_539b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a84a(
    __orig_iter: *mut *mut TestEventListener,
    __iter: *mut *mut TestEventListener,
) -> *mut *mut TestEventListener {
    __unwrap_iter_impl_TestEventListener_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_TestInfo_ptr_ptr_5943(
    __orig_iter: *mut *mut TestInfo,
    __iter: *mut *mut TestInfo,
) -> *mut *mut TestInfo {
    __unwrap_iter_impl_TestInfo_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7cee(__orig_iter: *mut *mut TestSuite, __iter: *mut *mut TestSuite) -> *mut *mut TestSuite {
    __unwrap_iter_impl_TestSuite_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_EditType_ptr_c2d3(__orig_iter: *mut EditType, __iter: *mut EditType) -> *mut EditType {
    __unwrap_iter_impl_EditType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d358(__orig_iter: *mut Global_Context, __iter: *mut Global_Context) -> *mut Global_Context {
    __unwrap_iter_impl_Global_Context_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_93bf(
    __orig_iter: *mut V8URLBreakpoint,
    __iter: *mut V8URLBreakpoint,
) -> *mut V8URLBreakpoint {
    __unwrap_iter_impl_V8URLBreakpoint_ptr_1::__rewrap(__orig_iter, __iter)
}
