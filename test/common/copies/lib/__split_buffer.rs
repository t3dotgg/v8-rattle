// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::move_iterator::move_iterator_string_ptr;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__split_buffer::{
    __split_buffer_size_layout_fe78, __split_buffer_string_a8b6, __split_buffer_string_a8b6__ConstructTransaction,
};
use crate::lib::__type_traits::integral_constant::false_type;
use crate::lib::__utility::swap::swap_usize;
use crate::lib::string::string;
use crate::src::copies::lib::__algorithm::move_::move__string_ptr_string_ptr;
use crate::src::copies::lib::__memory::allocator::allocator_V8URLBreakpoint;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_V8URLBreakpoint;
use crate::src::copies::lib::__utility::swap::swap_string_ptr;
use crate::test_::common::copies::lib::__algorithm::move_::move__e7b6;
use crate::test_::common::copies::lib::__iterator::distance::{
    distance_move_iterator_TestSuite_ptr_ptr, distance_move_iterator_string_ptr,
};
use crate::test_::common::copies::lib::__iterator::move_iterator::move_iterator_TestSuite_ptr_ptr;
use crate::test_::common::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_1735, __allocate_at_least_1dcc, __allocate_at_least_4d08, __allocate_at_least_5990,
    __allocate_at_least_6619, __allocate_at_least_78fe, __allocate_at_least_7e04, __allocate_at_least_7f03,
    __allocate_at_least_a1d8, __allocate_at_least_allocator_Entry_1add, __allocate_at_least_allocator_path_bee5,
    __allocate_at_least_b70b, __allocate_at_least_baa9, __allocate_at_least_dd38, __allocate_at_least_e08b,
    __allocate_at_least_e22a, __allocate_at_least_e995, __allocate_at_least_f8b3,
};
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_EditType, allocator_Entry, allocator_Environment_ptr, allocator_ExpectationBase_ptr,
    allocator_Global_Context, allocator_TestEventListener_ptr, allocator_TestInfo_ptr, allocator_TestPartResult,
    allocator_TestProperty, allocator_TestSuite_ptr, allocator_TraceInfo, allocator_const_ExpectationBase_ptr,
    allocator_pair_WasmValue_WasmValue, allocator_path, allocator_unique_ptr_SetupGlobalTask,
    allocator_variant_WasmValue_PrintSymbol, allocator_variant_i32_string,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_1adb, allocator_traits_49ff, allocator_traits_5655, allocator_traits_allocator_EditType,
    allocator_traits_allocator_Entry, allocator_traits_allocator_Environment_ptr,
    allocator_traits_allocator_ExpectationBase_ptr, allocator_traits_allocator_Global_Context,
    allocator_traits_allocator_TestEventListener_ptr, allocator_traits_allocator_TestInfo_ptr,
    allocator_traits_allocator_TestPartResult, allocator_traits_allocator_TestProperty,
    allocator_traits_allocator_TestSuite_ptr, allocator_traits_allocator_TraceInfo, allocator_traits_allocator_path,
    allocator_traits_allocator_variant_i32_string, allocator_traits_dcf4,
};
use crate::test_::common::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_1d11, __uninitialized_allocator_relocate_2230,
    __uninitialized_allocator_relocate_2787, __uninitialized_allocator_relocate_2d9d,
    __uninitialized_allocator_relocate_3582, __uninitialized_allocator_relocate_3af3,
    __uninitialized_allocator_relocate_4923, __uninitialized_allocator_relocate_71ab,
    __uninitialized_allocator_relocate_88e2, __uninitialized_allocator_relocate_8e35,
    __uninitialized_allocator_relocate_a319, __uninitialized_allocator_relocate_ab21,
    __uninitialized_allocator_relocate_allocator_EditType_EditType_ptr,
    __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr,
    __uninitialized_allocator_relocate_allocator_path_path_ptr, __uninitialized_allocator_relocate_c633,
    __uninitialized_allocator_relocate_f719, __uninitialized_allocator_relocate_ffb0,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::__utility::swap::{
    __Cr_swap_ExpectationBase_ptr_ptr_ExpectationBase_ptr_ptr_ref_ExpectationBase_ptr_169b2,
    __Cr_swap_ExpectationBase_ptr_ptr_ExpectationBase_ptr_ptr_ref_ExpectationBase_ptr_a7227, swap_044d,
    swap_EditType_ptr, swap_Entry_ptr, swap_Environment_ptr_ptr, swap_Global_Context_ptr,
    swap_TestEventListener_ptr_ptr, swap_TestInfo_ptr_ptr, swap_TestPartResult_ptr, swap_TestProperty_ptr,
    swap_TestSuite_ptr_ptr, swap_TraceInfo_ptr, swap_V8URLBreakpoint_ptr, swap_pair_WasmValue_WasmValue_ptr,
    swap_path_ptr, swap_unique_ptr_SetupGlobalTask_ptr, swap_variant_i32_string_ptr,
};
use crate::test_::common::copies::lib::variant::{variant_WasmValue_PrintSymbol, variant_i32_string};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_3311 {
    pub __front_cap_: *mut *const ExpectationBase,
    pub __begin_: *mut *const ExpectationBase,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_61b9 {
    pub __front_cap_: *mut path,
    pub __begin_: *mut path,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_4e20 {
    pub __front_cap_: *mut pair_WasmValue_WasmValue,
    pub __begin_: *mut pair_WasmValue_WasmValue,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_1cef {
    pub __front_cap_: *mut unique_ptr_SetupGlobalTask,
    pub __begin_: *mut unique_ptr_SetupGlobalTask,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5d90 {
    pub __front_cap_: *mut variant_i32_string,
    pub __begin_: *mut variant_i32_string,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_6d6d {
    pub __front_cap_: *mut variant_WasmValue_PrintSymbol,
    pub __begin_: *mut variant_WasmValue_PrintSymbol,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7588 {
    pub __front_cap_: *mut *mut Environment,
    pub __begin_: *mut *mut Environment,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8acc {
    pub __front_cap_: *mut *mut TestEventListener,
    pub __begin_: *mut *mut TestEventListener,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7e8f {
    pub __front_cap_: *mut *mut TestInfo,
    pub __begin_: *mut *mut TestInfo,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_b65a {
    pub __front_cap_: *mut TestPartResult,
    pub __begin_: *mut TestPartResult,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8155 {
    pub __front_cap_: *mut TestProperty,
    pub __begin_: *mut TestProperty,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_21e4 {
    pub __front_cap_: *mut *mut TestSuite,
    pub __begin_: *mut *mut TestSuite,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ac8c {
    pub __front_cap_: *mut *mut ExpectationBase,
    pub __begin_: *mut *mut ExpectationBase,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d2d1 {
    pub __front_cap_: *mut TraceInfo,
    pub __begin_: *mut TraceInfo,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_fbce {
    pub __front_cap_: *mut EditType,
    pub __begin_: *mut EditType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_f5c7 {
    pub __front_cap_: *mut Global_Context,
    pub __begin_: *mut Global_Context,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_a9dd {
    pub __front_cap_: *mut InstructionStatistics_Entry,
    pub __begin_: *mut InstructionStatistics_Entry,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_123a {
    pub __front_cap_: *mut V8URLBreakpoint,
    pub __begin_: *mut V8URLBreakpoint,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_ExpectationBase_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const ExpectationBase>(),
            __begin_: std::ptr::null_mut::<*const ExpectationBase>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_path) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<path>(),
            __begin_: std::ptr::null_mut::<path>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_WasmValue_WasmValue) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_WasmValue_WasmValue>(),
            __begin_: std::ptr::null_mut::<pair_WasmValue_WasmValue>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_SetupGlobalTask) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_SetupGlobalTask>(),
            __begin_: std::ptr::null_mut::<unique_ptr_SetupGlobalTask>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_variant_i32_string) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<variant_i32_string>(),
            __begin_: std::ptr::null_mut::<variant_i32_string>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn new(__alloc: allocator_variant_WasmValue_PrintSymbol) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<variant_WasmValue_PrintSymbol>(),
            __begin_: std::ptr::null_mut::<variant_WasmValue_PrintSymbol>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Environment_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Environment>(),
            __begin_: std::ptr::null_mut::<*mut Environment>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TestEventListener_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut TestEventListener>(),
            __begin_: std::ptr::null_mut::<*mut TestEventListener>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TestInfo_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut TestInfo>(),
            __begin_: std::ptr::null_mut::<*mut TestInfo>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TestPartResult) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TestPartResult>(),
            __begin_: std::ptr::null_mut::<TestPartResult>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TestProperty) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TestProperty>(),
            __begin_: std::ptr::null_mut::<TestProperty>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TestSuite_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut TestSuite>(),
            __begin_: std::ptr::null_mut::<*mut TestSuite>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ExpectationBase_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut ExpectationBase>(),
            __begin_: std::ptr::null_mut::<*mut ExpectationBase>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TraceInfo) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TraceInfo>(),
            __begin_: std::ptr::null_mut::<TraceInfo>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn new(__alloc: allocator_EditType) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<EditType>(),
            __begin_: std::ptr::null_mut::<EditType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Global_Context) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Global_Context>(),
            __begin_: std::ptr::null_mut::<Global_Context>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Entry) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<InstructionStatistics_Entry>(),
            __begin_: std::ptr::null_mut::<InstructionStatistics_Entry>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_V8URLBreakpoint) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<V8URLBreakpoint>(),
            __begin_: std::ptr::null_mut::<V8URLBreakpoint>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const ExpectationBase { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut path { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_WasmValue_WasmValue { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_SetupGlobalTask { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut variant_i32_string { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut variant_WasmValue_PrintSymbol { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Environment { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut TestEventListener { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut TestInfo { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TestPartResult { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TestProperty { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut TestSuite { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut ExpectationBase { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TraceInfo { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut EditType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Global_Context { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut InstructionStatistics_Entry { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut V8URLBreakpoint { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const ExpectationBase { (*this).__begin_ }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut path { (*this).__begin_ }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_WasmValue_WasmValue { (*this).__begin_ }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr_begin_be8ae(this: *mut Self) -> *mut string { (*this).__begin_ }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_SetupGlobalTask { (*this).__begin_ }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut variant_i32_string { (*this).__begin_ }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut variant_WasmValue_PrintSymbol { (*this).__begin_ }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Environment { (*this).__begin_ }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut TestEventListener { (*this).__begin_ }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut TestInfo { (*this).__begin_ }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TestPartResult { (*this).__begin_ }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TestProperty { (*this).__begin_ }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut TestSuite { (*this).__begin_ }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut ExpectationBase { (*this).__begin_ }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TraceInfo { (*this).__begin_ }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut EditType { (*this).__begin_ }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Global_Context { (*this).__begin_ }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut InstructionStatistics_Entry { (*this).__begin_ }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut V8URLBreakpoint { (*this).__begin_ }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const ExpectationBase { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut path { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_WasmValue_WasmValue { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_SetupGlobalTask { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut variant_i32_string { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut variant_WasmValue_PrintSymbol { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Environment { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut TestEventListener { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut TestInfo { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TestPartResult { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TestProperty { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut TestSuite { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut ExpectationBase { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TraceInfo { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut EditType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Global_Context { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut InstructionStatistics_Entry { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut V8URLBreakpoint { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr_capacity_const_cfafd(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_ExpectationBase_ptr {
        this as *mut allocator_const_ExpectationBase_ptr
    }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_path { this as *mut allocator_path }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_WasmValue_WasmValue {
        this as *mut allocator_pair_WasmValue_WasmValue
    }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_SetupGlobalTask {
        this as *mut allocator_unique_ptr_SetupGlobalTask
    }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_variant_i32_string {
        this as *mut allocator_variant_i32_string
    }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_variant_WasmValue_PrintSymbol {
        this as *mut allocator_variant_WasmValue_PrintSymbol
    }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Environment_ptr {
        this as *mut allocator_Environment_ptr
    }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TestEventListener_ptr {
        this as *mut allocator_TestEventListener_ptr
    }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TestInfo_ptr {
        this as *mut allocator_TestInfo_ptr
    }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TestPartResult {
        this as *mut allocator_TestPartResult
    }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TestProperty {
        this as *mut allocator_TestProperty
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TestSuite_ptr {
        this as *mut allocator_TestSuite_ptr
    }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ExpectationBase_ptr {
        this as *mut allocator_ExpectationBase_ptr
    }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TraceInfo { this as *mut allocator_TraceInfo }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_EditType { this as *mut allocator_EditType }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Global_Context {
        this as *mut allocator_Global_Context
    }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Entry { this as *mut allocator_Entry }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_V8URLBreakpoint {
        this as *mut allocator_V8URLBreakpoint
    }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const ExpectationBase) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut path) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_WasmValue_WasmValue) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_SetupGlobalTask) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut variant_i32_string) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut variant_WasmValue_PrintSymbol) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Environment) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut TestEventListener) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut TestInfo) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TestPartResult) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TestProperty) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut TestSuite) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut ExpectationBase) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TraceInfo) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut EditType) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Global_Context) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut InstructionStatistics_Entry) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut V8URLBreakpoint) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const ExpectationBase,
        __new_end: *mut *const ExpectationBase,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut path, __new_end: *mut path) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_WasmValue_WasmValue,
        __new_end: *mut pair_WasmValue_WasmValue,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_SetupGlobalTask,
        __new_end: *mut unique_ptr_SetupGlobalTask,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut variant_i32_string,
        __new_end: *mut variant_i32_string,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut variant_WasmValue_PrintSymbol,
        __new_end: *mut variant_WasmValue_PrintSymbol,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut Environment,
        __new_end: *mut *mut Environment,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut TestEventListener,
        __new_end: *mut *mut TestEventListener,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut TestInfo, __new_end: *mut *mut TestInfo) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut TestPartResult, __new_end: *mut TestPartResult) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut TestProperty, __new_end: *mut TestProperty) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut TestSuite, __new_end: *mut *mut TestSuite) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut ExpectationBase,
        __new_end: *mut *mut ExpectationBase,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut TraceInfo, __new_end: *mut TraceInfo) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut EditType, __new_end: *mut EditType) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Global_Context, __new_end: *mut Global_Context) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut InstructionStatistics_Entry,
        __new_end: *mut InstructionStatistics_Entry,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut V8URLBreakpoint,
        __new_end: *mut V8URLBreakpoint,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const ExpectationBase) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut path) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_WasmValue_WasmValue) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_SetupGlobalTask) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut variant_i32_string) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut variant_WasmValue_PrintSymbol) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Environment) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut TestEventListener) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut TestInfo) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TestPartResult) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TestProperty) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut TestSuite) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut ExpectationBase) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TraceInfo) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut EditType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Global_Context) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut InstructionStatistics_Entry) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut V8URLBreakpoint) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___front_spare_const_987c7(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___back_spare_const_a70ec(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__Cr___front_spare_const_987c7(this))
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___swap_without_allocator___split_buffer_size_layout_fe78_ref_b06df(
        this: *mut Self,
        __other: *mut Self,
    ) {
        swap_string_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_string_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_TestSuite_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_TestSuite_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const ExpectationBase,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        __Cr_swap_ExpectationBase_ptr_ptr_ExpectationBase_ptr_ptr_ref_ExpectationBase_ptr_a7227(
            &raw mut (*this).__begin_,
            __begin,
        );
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut path, __size: *mut usize, __capacity: *mut usize) {
        swap_path_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_WasmValue_WasmValue,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_pair_WasmValue_WasmValue_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_SetupGlobalTask,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_SetupGlobalTask_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut variant_i32_string,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_variant_i32_string_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut variant_WasmValue_PrintSymbol,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_044d(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Environment,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Environment_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut TestEventListener,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TestEventListener_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut TestInfo,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TestInfo_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TestPartResult,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TestPartResult_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TestProperty,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TestProperty_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut TestSuite,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TestSuite_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut ExpectationBase,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        __Cr_swap_ExpectationBase_ptr_ptr_ExpectationBase_ptr_ptr_ref_ExpectationBase_ptr_169b2(
            &raw mut (*this).__begin_,
            __begin,
        );
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TraceInfo,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TraceInfo_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut EditType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_EditType_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Global_Context,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Global_Context_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut InstructionStatistics_Entry,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Entry_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut V8URLBreakpoint,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_V8URLBreakpoint_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_3311 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const ExpectationBase,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const ExpectationBase = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const ExpectationBase = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f719(
            this as *mut allocator_const_ExpectationBase_ptr,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_61b9 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut path, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut path = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut path = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_path_path_ptr(
            this as *mut allocator_path,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4e20 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_WasmValue_WasmValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_WasmValue_WasmValue = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_WasmValue_WasmValue = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3582(
            this as *mut allocator_pair_WasmValue_WasmValue,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1cef {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_SetupGlobalTask,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_SetupGlobalTask = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_SetupGlobalTask = (*__first).add(*__n);
        __uninitialized_allocator_relocate_88e2(
            this as *mut allocator_unique_ptr_SetupGlobalTask,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5d90 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut variant_i32_string,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut variant_i32_string = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut variant_i32_string = (*__first).add(*__n);
        __uninitialized_allocator_relocate_71ab(this as *mut allocator_variant_i32_string, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6d6d {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut variant_WasmValue_PrintSymbol,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut variant_WasmValue_PrintSymbol = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut variant_WasmValue_PrintSymbol = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1d11(
            this as *mut allocator_variant_WasmValue_PrintSymbol,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7588 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Environment,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Environment = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Environment = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a319(this as *mut allocator_Environment_ptr, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8acc {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut TestEventListener,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut TestEventListener = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut TestEventListener = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2230(
            this as *mut allocator_TestEventListener_ptr,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7e8f {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut TestInfo,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut TestInfo = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut TestInfo = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ffb0(this as *mut allocator_TestInfo_ptr, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b65a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut TestPartResult,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut TestPartResult = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TestPartResult = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ab21(this as *mut allocator_TestPartResult, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8155 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut TestProperty,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut TestProperty = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TestProperty = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3af3(this as *mut allocator_TestProperty, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut TestSuite,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut TestSuite = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut TestSuite = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4923(this as *mut allocator_TestSuite_ptr, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ac8c {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut ExpectationBase,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut ExpectationBase = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut ExpectationBase = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2787(this as *mut allocator_ExpectationBase_ptr, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d2d1 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut TraceInfo, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut TraceInfo = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TraceInfo = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2d9d(this as *mut allocator_TraceInfo, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_fbce {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut EditType, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut EditType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut EditType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_EditType_EditType_ptr(
            this as *mut allocator_EditType,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f5c7 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Global_Context,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Global_Context = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Global_Context = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8e35(this as *mut allocator_Global_Context, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a9dd {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut InstructionStatistics_Entry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut InstructionStatistics_Entry = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut InstructionStatistics_Entry = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
            this as *mut allocator_Entry,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_123a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut V8URLBreakpoint,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut V8URLBreakpoint = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut V8URLBreakpoint = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c633(this as *mut allocator_V8URLBreakpoint, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_21e4 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut TestSuite,
        __first: *mut *mut *mut TestSuite,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut TestSuite {
        let result = (*this).__begin_;
        let last: *mut *mut TestSuite = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_4923(this as *mut allocator_TestSuite_ptr, __pivot, last, Self::end(this));
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut TestSuite = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_4923(this as *mut allocator_TestSuite_ptr, *__first, __pivot, new_begin);
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_0811 {
    pub base: __split_buffer_size_layout_3311,
}

impl rt::Destroy for __split_buffer_0811 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_0811) { __split_buffer_0811::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_path_62d1 {
    pub base: __split_buffer_size_layout_61b9,
}

impl rt::Destroy for __split_buffer_path_62d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_path_62d1) { __split_buffer_path_62d1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_b02f {
    pub base: __split_buffer_size_layout_4e20,
}

impl rt::Destroy for __split_buffer_b02f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b02f) { __split_buffer_b02f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_12d3 {
    pub base: __split_buffer_size_layout_1cef,
}

impl rt::Destroy for __split_buffer_12d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_12d3) { __split_buffer_12d3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_9f40 {
    pub base: __split_buffer_size_layout_5d90,
}

impl rt::Destroy for __split_buffer_9f40 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9f40) { __split_buffer_9f40::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_76a6 {
    pub base: __split_buffer_size_layout_6d6d,
}

impl rt::Destroy for __split_buffer_76a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_76a6) { __split_buffer_76a6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Environment_ptr_971a {
    pub base: __split_buffer_size_layout_7588,
}

impl rt::Destroy for __split_buffer_Environment_ptr_971a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Environment_ptr_971a) {
        __split_buffer_Environment_ptr_971a::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ea67 {
    pub base: __split_buffer_size_layout_8acc,
}

impl rt::Destroy for __split_buffer_ea67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ea67) { __split_buffer_ea67::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TestInfo_ptr_630a {
    pub base: __split_buffer_size_layout_7e8f,
}

impl rt::Destroy for __split_buffer_TestInfo_ptr_630a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TestInfo_ptr_630a) { __split_buffer_TestInfo_ptr_630a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TestPartResult_3a62 {
    pub base: __split_buffer_size_layout_b65a,
}

impl rt::Destroy for __split_buffer_TestPartResult_3a62 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TestPartResult_3a62) { __split_buffer_TestPartResult_3a62::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TestProperty_77d8 {
    pub base: __split_buffer_size_layout_8155,
}

impl rt::Destroy for __split_buffer_TestProperty_77d8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TestProperty_77d8) { __split_buffer_TestProperty_77d8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TestSuite_ptr_357c {
    pub base: __split_buffer_size_layout_21e4,
}

impl rt::Destroy for __split_buffer_TestSuite_ptr_357c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TestSuite_ptr_357c) { __split_buffer_TestSuite_ptr_357c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_b10f {
    pub base: __split_buffer_size_layout_ac8c,
}

impl rt::Destroy for __split_buffer_b10f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b10f) { __split_buffer_b10f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TraceInfo_ef8f {
    pub base: __split_buffer_size_layout_d2d1,
}

impl rt::Destroy for __split_buffer_TraceInfo_ef8f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TraceInfo_ef8f) { __split_buffer_TraceInfo_ef8f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_EditType_5ba2 {
    pub base: __split_buffer_size_layout_fbce,
}

impl rt::Destroy for __split_buffer_EditType_5ba2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_EditType_5ba2) { __split_buffer_EditType_5ba2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Global_Context_4c27 {
    pub base: __split_buffer_size_layout_f5c7,
}

impl rt::Destroy for __split_buffer_Global_Context_4c27 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Global_Context_4c27) { __split_buffer_Global_Context_4c27::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Entry_2b20 {
    pub base: __split_buffer_size_layout_a9dd,
}

impl rt::Destroy for __split_buffer_Entry_2b20 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Entry_2b20) { __split_buffer_Entry_2b20::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_V8URLBreakpoint_eb6d {
    pub base: __split_buffer_size_layout_123a,
}

impl rt::Destroy for __split_buffer_V8URLBreakpoint_eb6d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_V8URLBreakpoint_eb6d) {
        __split_buffer_V8URLBreakpoint_eb6d::dtor(this)
    }
}

impl __split_buffer_0811 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_3311::begin(this as *mut __split_buffer_size_layout_3311),
        );
    }
}

impl __split_buffer_path_62d1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_61b9::begin(this as *mut __split_buffer_size_layout_61b9),
        );
    }
}

impl __split_buffer_b02f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_4e20::begin(this as *mut __split_buffer_size_layout_4e20),
        );
    }
}

impl __split_buffer_12d3 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_1cef::begin(this as *mut __split_buffer_size_layout_1cef),
        );
    }
}

impl __split_buffer_9f40 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5d90::begin(this as *mut __split_buffer_size_layout_5d90),
        );
    }
}

impl __split_buffer_76a6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_6d6d::begin(this as *mut __split_buffer_size_layout_6d6d),
        );
    }
}

impl __split_buffer_Environment_ptr_971a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7588::begin(this as *mut __split_buffer_size_layout_7588),
        );
    }
}

impl __split_buffer_ea67 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8acc::begin(this as *mut __split_buffer_size_layout_8acc),
        );
    }
}

impl __split_buffer_TestInfo_ptr_630a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7e8f::begin(this as *mut __split_buffer_size_layout_7e8f),
        );
    }
}

impl __split_buffer_TestPartResult_3a62 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_b65a::begin(this as *mut __split_buffer_size_layout_b65a),
        );
    }
}

impl __split_buffer_TestProperty_77d8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8155::begin(this as *mut __split_buffer_size_layout_8155),
        );
    }
}

impl __split_buffer_TestSuite_ptr_357c {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_21e4::begin(this as *mut __split_buffer_size_layout_21e4),
        );
    }
}

impl __split_buffer_b10f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ac8c::begin(this as *mut __split_buffer_size_layout_ac8c),
        );
    }
}

impl __split_buffer_TraceInfo_ef8f {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d2d1::begin(this as *mut __split_buffer_size_layout_d2d1),
        );
    }
}

impl __split_buffer_EditType_5ba2 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_fbce::begin(this as *mut __split_buffer_size_layout_fbce),
        );
    }
}

impl __split_buffer_Global_Context_4c27 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_f5c7::begin(this as *mut __split_buffer_size_layout_f5c7),
        );
    }
}

impl __split_buffer_Entry_2b20 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_a9dd::begin(this as *mut __split_buffer_size_layout_a9dd),
        );
    }
}

impl __split_buffer_V8URLBreakpoint_eb6d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_123a::begin(this as *mut __split_buffer_size_layout_123a),
        );
    }
}

impl __split_buffer_0811 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const ExpectationBase) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_path_62d1 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut path) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_b02f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_WasmValue_WasmValue) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_12d3 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_SetupGlobalTask) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_9f40 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut variant_i32_string) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_76a6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut variant_WasmValue_PrintSymbol) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Environment_ptr_971a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Environment) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ea67 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut TestEventListener) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TestInfo_ptr_630a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut TestInfo) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TestPartResult_3a62 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TestPartResult) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TestProperty_77d8 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TestProperty) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TestSuite_ptr_357c {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut TestSuite) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_b10f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut ExpectationBase) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TraceInfo_ef8f {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TraceInfo) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_EditType_5ba2 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut EditType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Global_Context_4c27 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Global_Context) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Entry_2b20 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut InstructionStatistics_Entry) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_V8URLBreakpoint_eb6d {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut V8URLBreakpoint) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TestSuite_ptr_357c__ConstructTransaction {
    pub __pos_: *mut *mut TestSuite,
    pub __end_: *mut *mut TestSuite,
    pub __parent_: *mut __split_buffer_TestSuite_ptr_357c,
}

impl rt::Destroy for __split_buffer_TestSuite_ptr_357c__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TestSuite_ptr_357c__ConstructTransaction) {
        __split_buffer_TestSuite_ptr_357c__ConstructTransaction::dtor(this)
    }
}

impl __split_buffer_TestSuite_ptr_357c__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_TestSuite_ptr_357c, __p: *mut *mut TestSuite, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_21e4::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_21e4,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_move_iterator_string_ptr_0_move_iterator_string_ptr_move_iterator_string_p_f2f5c(
        this: *mut Self,
        __first: move_iterator_string_ptr,
        __last: move_iterator_string_ptr,
    ) {
        Self::__Cr___construct_at_end_with_size_move_iterator_string_ptr_move_iterator_string_ptr_usize_796_ec7c0(
            this,
            __first,
            distance_move_iterator_string_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_TestSuite_ptr_357c {
    #[inline]
    pub unsafe fn __construct_at_end_ba32(
        this: *mut Self,
        __first: move_iterator_TestSuite_ptr_ptr,
        __last: move_iterator_TestSuite_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_TestSuite_ptr_ptr(
            this,
            __first,
            distance_move_iterator_TestSuite_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_move_iterator_string_ptr_move_iterator_string_ptr_usize_796_ec7c0(
        this: *mut Self,
        mut __first: move_iterator_string_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::__Cr_new___split_buffer_string_a8b6_ptr_string_ptr_usize_d106b(this, __split_buffer_size_layout_fe78::__Cr_end_73f61(this as *mut __split_buffer_size_layout_fe78), __n);
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_ca027(*__split_buffer_size_layout_fe78::__Cr___get_allocator_350d1(this as *mut __split_buffer_size_layout_fe78), tx.__pos_, move_iterator_string_ptr::__Cr_op_deref_const_56146(&raw const __first));
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_string_ptr::__Cr_op_inc_35694(&raw mut __first);
        }
    }
}

impl __split_buffer_TestSuite_ptr_357c {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_TestSuite_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_TestSuite_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_TestSuite_ptr_357c__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_21e4::end(this as *mut __split_buffer_size_layout_21e4),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_TestSuite_ptr::construct_TestSuite_ptr_TestSuite_ptr_0(
                *__split_buffer_size_layout_21e4::__get_allocator(this as *mut __split_buffer_size_layout_21e4),
                tx.__pos_,
                *move_iterator_TestSuite_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_TestSuite_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_0811 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut *const ExpectationBase,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_3311::end(this as *mut __split_buffer_size_layout_3311);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_3311::__set_sentinel(this as *mut __split_buffer_size_layout_3311, end);
    }
}

impl __split_buffer_path_62d1 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut path, p2: false_type) {
        let mut end = __split_buffer_size_layout_61b9::end(this as *mut __split_buffer_size_layout_61b9);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_path::destroy_path_0(
                *__split_buffer_size_layout_61b9::__get_allocator(this as *mut __split_buffer_size_layout_61b9),
                end,
            );
        }
        __split_buffer_size_layout_61b9::__set_sentinel(this as *mut __split_buffer_size_layout_61b9, end);
    }
}

impl __split_buffer_b02f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_WasmValue_WasmValue,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_4e20::end(this as *mut __split_buffer_size_layout_4e20);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_4e20::__set_sentinel(this as *mut __split_buffer_size_layout_4e20, end);
    }
}

impl __split_buffer_12d3 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_SetupGlobalTask,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_1cef::end(this as *mut __split_buffer_size_layout_1cef);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_5655::destroy_unique_ptr_SetupGlobalTask_0(
                *__split_buffer_size_layout_1cef::__get_allocator(this as *mut __split_buffer_size_layout_1cef),
                end,
            );
        }
        __split_buffer_size_layout_1cef::__set_sentinel(this as *mut __split_buffer_size_layout_1cef, end);
    }
}

impl __split_buffer_9f40 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut variant_i32_string, p2: false_type) {
        let mut end = __split_buffer_size_layout_5d90::end(this as *mut __split_buffer_size_layout_5d90);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_variant_i32_string::destroy_variant_i32_string_0(
                *__split_buffer_size_layout_5d90::__get_allocator(this as *mut __split_buffer_size_layout_5d90),
                end,
            );
        }
        __split_buffer_size_layout_5d90::__set_sentinel(this as *mut __split_buffer_size_layout_5d90, end);
    }
}

impl __split_buffer_76a6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut variant_WasmValue_PrintSymbol,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_6d6d::end(this as *mut __split_buffer_size_layout_6d6d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_6d6d::__set_sentinel(this as *mut __split_buffer_size_layout_6d6d, end);
    }
}

impl __split_buffer_Environment_ptr_971a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Environment, p2: false_type) {
        let mut end = __split_buffer_size_layout_7588::end(this as *mut __split_buffer_size_layout_7588);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_7588::__set_sentinel(this as *mut __split_buffer_size_layout_7588, end);
    }
}

impl __split_buffer_ea67 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut *mut TestEventListener,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_8acc::end(this as *mut __split_buffer_size_layout_8acc);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_8acc::__set_sentinel(this as *mut __split_buffer_size_layout_8acc, end);
    }
}

impl __split_buffer_TestInfo_ptr_630a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut TestInfo, p2: false_type) {
        let mut end = __split_buffer_size_layout_7e8f::end(this as *mut __split_buffer_size_layout_7e8f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_7e8f::__set_sentinel(this as *mut __split_buffer_size_layout_7e8f, end);
    }
}

impl __split_buffer_TestPartResult_3a62 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut TestPartResult, p2: false_type) {
        let mut end = __split_buffer_size_layout_b65a::end(this as *mut __split_buffer_size_layout_b65a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_TestPartResult::destroy_TestPartResult_0(
                *__split_buffer_size_layout_b65a::__get_allocator(this as *mut __split_buffer_size_layout_b65a),
                end,
            );
        }
        __split_buffer_size_layout_b65a::__set_sentinel(this as *mut __split_buffer_size_layout_b65a, end);
    }
}

impl __split_buffer_TestProperty_77d8 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut TestProperty, p2: false_type) {
        let mut end = __split_buffer_size_layout_8155::end(this as *mut __split_buffer_size_layout_8155);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_TestProperty::destroy_TestProperty_0(
                *__split_buffer_size_layout_8155::__get_allocator(this as *mut __split_buffer_size_layout_8155),
                end,
            );
        }
        __split_buffer_size_layout_8155::__set_sentinel(this as *mut __split_buffer_size_layout_8155, end);
    }
}

impl __split_buffer_TestSuite_ptr_357c {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut TestSuite, p2: false_type) {
        let mut end = __split_buffer_size_layout_21e4::end(this as *mut __split_buffer_size_layout_21e4);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_21e4::__set_sentinel(this as *mut __split_buffer_size_layout_21e4, end);
    }
}

impl __split_buffer_b10f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut ExpectationBase, p2: false_type) {
        let mut end = __split_buffer_size_layout_ac8c::end(this as *mut __split_buffer_size_layout_ac8c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_ac8c::__set_sentinel(this as *mut __split_buffer_size_layout_ac8c, end);
    }
}

impl __split_buffer_TraceInfo_ef8f {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut TraceInfo, p2: false_type) {
        let mut end = __split_buffer_size_layout_d2d1::end(this as *mut __split_buffer_size_layout_d2d1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_TraceInfo::destroy_TraceInfo_0(
                *__split_buffer_size_layout_d2d1::__get_allocator(this as *mut __split_buffer_size_layout_d2d1),
                end,
            );
        }
        __split_buffer_size_layout_d2d1::__set_sentinel(this as *mut __split_buffer_size_layout_d2d1, end);
    }
}

impl __split_buffer_EditType_5ba2 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut EditType, p2: false_type) {
        let mut end = __split_buffer_size_layout_fbce::end(this as *mut __split_buffer_size_layout_fbce);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_fbce::__set_sentinel(this as *mut __split_buffer_size_layout_fbce, end);
    }
}

impl __split_buffer_Global_Context_4c27 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Global_Context, p2: false_type) {
        let mut end = __split_buffer_size_layout_f5c7::end(this as *mut __split_buffer_size_layout_f5c7);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Global_Context::destroy_Global_Context_0(
                *__split_buffer_size_layout_f5c7::__get_allocator(this as *mut __split_buffer_size_layout_f5c7),
                end,
            );
        }
        __split_buffer_size_layout_f5c7::__set_sentinel(this as *mut __split_buffer_size_layout_f5c7, end);
    }
}

impl __split_buffer_Entry_2b20 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut InstructionStatistics_Entry,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_a9dd::end(this as *mut __split_buffer_size_layout_a9dd);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_a9dd::__set_sentinel(this as *mut __split_buffer_size_layout_a9dd, end);
    }
}

impl __split_buffer_V8URLBreakpoint_eb6d {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut V8URLBreakpoint, p2: false_type) {
        let mut end = __split_buffer_size_layout_123a::end(this as *mut __split_buffer_size_layout_123a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_123a::__set_sentinel(this as *mut __split_buffer_size_layout_123a, end);
    }
}

impl __split_buffer_0811 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_ExpectationBase_ptr) {
        *(this as *mut __split_buffer_size_layout_3311) = __split_buffer_size_layout_3311::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7f03(
                __split_buffer_size_layout_3311::__get_allocator(this as *mut __split_buffer_size_layout_3311),
                __cap,
            );
            __split_buffer_size_layout_3311::__set_data(this as *mut __split_buffer_size_layout_3311, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const ExpectationBase =
            __split_buffer_size_layout_3311::__front_cap(this as *mut __split_buffer_size_layout_3311).add(__start);
        __split_buffer_size_layout_3311::__set_valid_range(this as *mut __split_buffer_size_layout_3311, begin, begin);
        __split_buffer_size_layout_3311::__set_capacity(this as *mut __split_buffer_size_layout_3311, __cap);
    }
}

impl __split_buffer_path_62d1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_path) {
        *(this as *mut __split_buffer_size_layout_61b9) = __split_buffer_size_layout_61b9::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_path_bee5(
                __split_buffer_size_layout_61b9::__get_allocator(this as *mut __split_buffer_size_layout_61b9),
                __cap,
            );
            __split_buffer_size_layout_61b9::__set_data(this as *mut __split_buffer_size_layout_61b9, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut path =
            __split_buffer_size_layout_61b9::__front_cap(this as *mut __split_buffer_size_layout_61b9).add(__start);
        __split_buffer_size_layout_61b9::__set_valid_range(this as *mut __split_buffer_size_layout_61b9, begin, begin);
        __split_buffer_size_layout_61b9::__set_capacity(this as *mut __split_buffer_size_layout_61b9, __cap);
    }
}

impl __split_buffer_b02f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_pair_WasmValue_WasmValue) {
        *(this as *mut __split_buffer_size_layout_4e20) = __split_buffer_size_layout_4e20::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_78fe(
                __split_buffer_size_layout_4e20::__get_allocator(this as *mut __split_buffer_size_layout_4e20),
                __cap,
            );
            __split_buffer_size_layout_4e20::__set_data(this as *mut __split_buffer_size_layout_4e20, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_WasmValue_WasmValue =
            __split_buffer_size_layout_4e20::__front_cap(this as *mut __split_buffer_size_layout_4e20).add(__start);
        __split_buffer_size_layout_4e20::__set_valid_range(this as *mut __split_buffer_size_layout_4e20, begin, begin);
        __split_buffer_size_layout_4e20::__set_capacity(this as *mut __split_buffer_size_layout_4e20, __cap);
    }
}

impl __split_buffer_12d3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_SetupGlobalTask) {
        *(this as *mut __split_buffer_size_layout_1cef) = __split_buffer_size_layout_1cef::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e08b(
                __split_buffer_size_layout_1cef::__get_allocator(this as *mut __split_buffer_size_layout_1cef),
                __cap,
            );
            __split_buffer_size_layout_1cef::__set_data(this as *mut __split_buffer_size_layout_1cef, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_SetupGlobalTask =
            __split_buffer_size_layout_1cef::__front_cap(this as *mut __split_buffer_size_layout_1cef).add(__start);
        __split_buffer_size_layout_1cef::__set_valid_range(this as *mut __split_buffer_size_layout_1cef, begin, begin);
        __split_buffer_size_layout_1cef::__set_capacity(this as *mut __split_buffer_size_layout_1cef, __cap);
    }
}

impl __split_buffer_9f40 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_variant_i32_string) {
        *(this as *mut __split_buffer_size_layout_5d90) = __split_buffer_size_layout_5d90::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_dd38(
                __split_buffer_size_layout_5d90::__get_allocator(this as *mut __split_buffer_size_layout_5d90),
                __cap,
            );
            __split_buffer_size_layout_5d90::__set_data(this as *mut __split_buffer_size_layout_5d90, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut variant_i32_string =
            __split_buffer_size_layout_5d90::__front_cap(this as *mut __split_buffer_size_layout_5d90).add(__start);
        __split_buffer_size_layout_5d90::__set_valid_range(this as *mut __split_buffer_size_layout_5d90, begin, begin);
        __split_buffer_size_layout_5d90::__set_capacity(this as *mut __split_buffer_size_layout_5d90, __cap);
    }
}

impl __split_buffer_76a6 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_variant_WasmValue_PrintSymbol,
    ) {
        *(this as *mut __split_buffer_size_layout_6d6d) = __split_buffer_size_layout_6d6d::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e995(
                __split_buffer_size_layout_6d6d::__get_allocator(this as *mut __split_buffer_size_layout_6d6d),
                __cap,
            );
            __split_buffer_size_layout_6d6d::__set_data(this as *mut __split_buffer_size_layout_6d6d, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut variant_WasmValue_PrintSymbol =
            __split_buffer_size_layout_6d6d::__front_cap(this as *mut __split_buffer_size_layout_6d6d).add(__start);
        __split_buffer_size_layout_6d6d::__set_valid_range(this as *mut __split_buffer_size_layout_6d6d, begin, begin);
        __split_buffer_size_layout_6d6d::__set_capacity(this as *mut __split_buffer_size_layout_6d6d, __cap);
    }
}

impl __split_buffer_Environment_ptr_971a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Environment_ptr) {
        *(this as *mut __split_buffer_size_layout_7588) = __split_buffer_size_layout_7588::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b70b(
                __split_buffer_size_layout_7588::__get_allocator(this as *mut __split_buffer_size_layout_7588),
                __cap,
            );
            __split_buffer_size_layout_7588::__set_data(this as *mut __split_buffer_size_layout_7588, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Environment =
            __split_buffer_size_layout_7588::__front_cap(this as *mut __split_buffer_size_layout_7588).add(__start);
        __split_buffer_size_layout_7588::__set_valid_range(this as *mut __split_buffer_size_layout_7588, begin, begin);
        __split_buffer_size_layout_7588::__set_capacity(this as *mut __split_buffer_size_layout_7588, __cap);
    }
}

impl __split_buffer_ea67 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TestEventListener_ptr) {
        *(this as *mut __split_buffer_size_layout_8acc) = __split_buffer_size_layout_8acc::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_5990(
                __split_buffer_size_layout_8acc::__get_allocator(this as *mut __split_buffer_size_layout_8acc),
                __cap,
            );
            __split_buffer_size_layout_8acc::__set_data(this as *mut __split_buffer_size_layout_8acc, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut TestEventListener =
            __split_buffer_size_layout_8acc::__front_cap(this as *mut __split_buffer_size_layout_8acc).add(__start);
        __split_buffer_size_layout_8acc::__set_valid_range(this as *mut __split_buffer_size_layout_8acc, begin, begin);
        __split_buffer_size_layout_8acc::__set_capacity(this as *mut __split_buffer_size_layout_8acc, __cap);
    }
}

impl __split_buffer_TestInfo_ptr_630a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TestInfo_ptr) {
        *(this as *mut __split_buffer_size_layout_7e8f) = __split_buffer_size_layout_7e8f::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_baa9(
                __split_buffer_size_layout_7e8f::__get_allocator(this as *mut __split_buffer_size_layout_7e8f),
                __cap,
            );
            __split_buffer_size_layout_7e8f::__set_data(this as *mut __split_buffer_size_layout_7e8f, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut TestInfo =
            __split_buffer_size_layout_7e8f::__front_cap(this as *mut __split_buffer_size_layout_7e8f).add(__start);
        __split_buffer_size_layout_7e8f::__set_valid_range(this as *mut __split_buffer_size_layout_7e8f, begin, begin);
        __split_buffer_size_layout_7e8f::__set_capacity(this as *mut __split_buffer_size_layout_7e8f, __cap);
    }
}

impl __split_buffer_TestPartResult_3a62 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TestPartResult) {
        *(this as *mut __split_buffer_size_layout_b65a) = __split_buffer_size_layout_b65a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1dcc(
                __split_buffer_size_layout_b65a::__get_allocator(this as *mut __split_buffer_size_layout_b65a),
                __cap,
            );
            __split_buffer_size_layout_b65a::__set_data(this as *mut __split_buffer_size_layout_b65a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TestPartResult =
            __split_buffer_size_layout_b65a::__front_cap(this as *mut __split_buffer_size_layout_b65a).add(__start);
        __split_buffer_size_layout_b65a::__set_valid_range(this as *mut __split_buffer_size_layout_b65a, begin, begin);
        __split_buffer_size_layout_b65a::__set_capacity(this as *mut __split_buffer_size_layout_b65a, __cap);
    }
}

impl __split_buffer_TestProperty_77d8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TestProperty) {
        *(this as *mut __split_buffer_size_layout_8155) = __split_buffer_size_layout_8155::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_f8b3(
                __split_buffer_size_layout_8155::__get_allocator(this as *mut __split_buffer_size_layout_8155),
                __cap,
            );
            __split_buffer_size_layout_8155::__set_data(this as *mut __split_buffer_size_layout_8155, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TestProperty =
            __split_buffer_size_layout_8155::__front_cap(this as *mut __split_buffer_size_layout_8155).add(__start);
        __split_buffer_size_layout_8155::__set_valid_range(this as *mut __split_buffer_size_layout_8155, begin, begin);
        __split_buffer_size_layout_8155::__set_capacity(this as *mut __split_buffer_size_layout_8155, __cap);
    }
}

impl __split_buffer_TestSuite_ptr_357c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TestSuite_ptr) {
        *(this as *mut __split_buffer_size_layout_21e4) = __split_buffer_size_layout_21e4::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_a1d8(
                __split_buffer_size_layout_21e4::__get_allocator(this as *mut __split_buffer_size_layout_21e4),
                __cap,
            );
            __split_buffer_size_layout_21e4::__set_data(this as *mut __split_buffer_size_layout_21e4, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut TestSuite =
            __split_buffer_size_layout_21e4::__front_cap(this as *mut __split_buffer_size_layout_21e4).add(__start);
        __split_buffer_size_layout_21e4::__set_valid_range(this as *mut __split_buffer_size_layout_21e4, begin, begin);
        __split_buffer_size_layout_21e4::__set_capacity(this as *mut __split_buffer_size_layout_21e4, __cap);
    }
}

impl __split_buffer_b10f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ExpectationBase_ptr) {
        *(this as *mut __split_buffer_size_layout_ac8c) = __split_buffer_size_layout_ac8c::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7e04(
                __split_buffer_size_layout_ac8c::__get_allocator(this as *mut __split_buffer_size_layout_ac8c),
                __cap,
            );
            __split_buffer_size_layout_ac8c::__set_data(this as *mut __split_buffer_size_layout_ac8c, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut ExpectationBase =
            __split_buffer_size_layout_ac8c::__front_cap(this as *mut __split_buffer_size_layout_ac8c).add(__start);
        __split_buffer_size_layout_ac8c::__set_valid_range(this as *mut __split_buffer_size_layout_ac8c, begin, begin);
        __split_buffer_size_layout_ac8c::__set_capacity(this as *mut __split_buffer_size_layout_ac8c, __cap);
    }
}

impl __split_buffer_TraceInfo_ef8f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TraceInfo) {
        *(this as *mut __split_buffer_size_layout_d2d1) = __split_buffer_size_layout_d2d1::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e22a(
                __split_buffer_size_layout_d2d1::__get_allocator(this as *mut __split_buffer_size_layout_d2d1),
                __cap,
            );
            __split_buffer_size_layout_d2d1::__set_data(this as *mut __split_buffer_size_layout_d2d1, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TraceInfo =
            __split_buffer_size_layout_d2d1::__front_cap(this as *mut __split_buffer_size_layout_d2d1).add(__start);
        __split_buffer_size_layout_d2d1::__set_valid_range(this as *mut __split_buffer_size_layout_d2d1, begin, begin);
        __split_buffer_size_layout_d2d1::__set_capacity(this as *mut __split_buffer_size_layout_d2d1, __cap);
    }
}

impl __split_buffer_EditType_5ba2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_EditType) {
        *(this as *mut __split_buffer_size_layout_fbce) = __split_buffer_size_layout_fbce::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_6619(
                __split_buffer_size_layout_fbce::__get_allocator(this as *mut __split_buffer_size_layout_fbce),
                __cap,
            );
            __split_buffer_size_layout_fbce::__set_data(this as *mut __split_buffer_size_layout_fbce, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut EditType =
            __split_buffer_size_layout_fbce::__front_cap(this as *mut __split_buffer_size_layout_fbce).add(__start);
        __split_buffer_size_layout_fbce::__set_valid_range(this as *mut __split_buffer_size_layout_fbce, begin, begin);
        __split_buffer_size_layout_fbce::__set_capacity(this as *mut __split_buffer_size_layout_fbce, __cap);
    }
}

impl __split_buffer_Global_Context_4c27 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Global_Context) {
        *(this as *mut __split_buffer_size_layout_f5c7) = __split_buffer_size_layout_f5c7::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_4d08(
                __split_buffer_size_layout_f5c7::__get_allocator(this as *mut __split_buffer_size_layout_f5c7),
                __cap,
            );
            __split_buffer_size_layout_f5c7::__set_data(this as *mut __split_buffer_size_layout_f5c7, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Global_Context =
            __split_buffer_size_layout_f5c7::__front_cap(this as *mut __split_buffer_size_layout_f5c7).add(__start);
        __split_buffer_size_layout_f5c7::__set_valid_range(this as *mut __split_buffer_size_layout_f5c7, begin, begin);
        __split_buffer_size_layout_f5c7::__set_capacity(this as *mut __split_buffer_size_layout_f5c7, __cap);
    }
}

impl __split_buffer_Entry_2b20 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Entry) {
        *(this as *mut __split_buffer_size_layout_a9dd) = __split_buffer_size_layout_a9dd::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Entry_1add(
                __split_buffer_size_layout_a9dd::__get_allocator(this as *mut __split_buffer_size_layout_a9dd),
                __cap,
            );
            __split_buffer_size_layout_a9dd::__set_data(this as *mut __split_buffer_size_layout_a9dd, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut InstructionStatistics_Entry =
            __split_buffer_size_layout_a9dd::__front_cap(this as *mut __split_buffer_size_layout_a9dd).add(__start);
        __split_buffer_size_layout_a9dd::__set_valid_range(this as *mut __split_buffer_size_layout_a9dd, begin, begin);
        __split_buffer_size_layout_a9dd::__set_capacity(this as *mut __split_buffer_size_layout_a9dd, __cap);
    }
}

impl __split_buffer_V8URLBreakpoint_eb6d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_V8URLBreakpoint) {
        *(this as *mut __split_buffer_size_layout_123a) = __split_buffer_size_layout_123a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1735(
                __split_buffer_size_layout_123a::__get_allocator(this as *mut __split_buffer_size_layout_123a),
                __cap,
            );
            __split_buffer_size_layout_123a::__set_data(this as *mut __split_buffer_size_layout_123a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut V8URLBreakpoint =
            __split_buffer_size_layout_123a::__front_cap(this as *mut __split_buffer_size_layout_123a).add(__start);
        __split_buffer_size_layout_123a::__set_valid_range(this as *mut __split_buffer_size_layout_123a, begin, begin);
        __split_buffer_size_layout_123a::__set_capacity(this as *mut __split_buffer_size_layout_123a, __cap);
    }
}

impl __split_buffer_0811 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_3311::__front_cap(this as *mut __split_buffer_size_layout_3311).is_null() {
            allocator_traits_dcf4::deallocate(
                __split_buffer_size_layout_3311::__get_allocator(this as *mut __split_buffer_size_layout_3311),
                __split_buffer_size_layout_3311::__front_cap(this as *mut __split_buffer_size_layout_3311),
                __split_buffer_size_layout_3311::capacity(this as *const __split_buffer_size_layout_3311),
            );
        }
    }
}

impl __split_buffer_path_62d1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_61b9::__front_cap(this as *mut __split_buffer_size_layout_61b9).is_null() {
            allocator_traits_allocator_path::deallocate(
                __split_buffer_size_layout_61b9::__get_allocator(this as *mut __split_buffer_size_layout_61b9),
                __split_buffer_size_layout_61b9::__front_cap(this as *mut __split_buffer_size_layout_61b9),
                __split_buffer_size_layout_61b9::capacity(this as *const __split_buffer_size_layout_61b9),
            );
        }
    }
}

impl __split_buffer_b02f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_4e20::__front_cap(this as *mut __split_buffer_size_layout_4e20).is_null() {
            allocator_traits_1adb::deallocate(
                __split_buffer_size_layout_4e20::__get_allocator(this as *mut __split_buffer_size_layout_4e20),
                __split_buffer_size_layout_4e20::__front_cap(this as *mut __split_buffer_size_layout_4e20),
                __split_buffer_size_layout_4e20::capacity(this as *const __split_buffer_size_layout_4e20),
            );
        }
    }
}

impl __split_buffer_12d3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_1cef::__front_cap(this as *mut __split_buffer_size_layout_1cef).is_null() {
            allocator_traits_5655::deallocate(
                __split_buffer_size_layout_1cef::__get_allocator(this as *mut __split_buffer_size_layout_1cef),
                __split_buffer_size_layout_1cef::__front_cap(this as *mut __split_buffer_size_layout_1cef),
                __split_buffer_size_layout_1cef::capacity(this as *const __split_buffer_size_layout_1cef),
            );
        }
    }
}

impl __split_buffer_9f40 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5d90::__front_cap(this as *mut __split_buffer_size_layout_5d90).is_null() {
            allocator_traits_allocator_variant_i32_string::deallocate(
                __split_buffer_size_layout_5d90::__get_allocator(this as *mut __split_buffer_size_layout_5d90),
                __split_buffer_size_layout_5d90::__front_cap(this as *mut __split_buffer_size_layout_5d90),
                __split_buffer_size_layout_5d90::capacity(this as *const __split_buffer_size_layout_5d90),
            );
        }
    }
}

impl __split_buffer_76a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_6d6d::__front_cap(this as *mut __split_buffer_size_layout_6d6d).is_null() {
            allocator_traits_49ff::deallocate(
                __split_buffer_size_layout_6d6d::__get_allocator(this as *mut __split_buffer_size_layout_6d6d),
                __split_buffer_size_layout_6d6d::__front_cap(this as *mut __split_buffer_size_layout_6d6d),
                __split_buffer_size_layout_6d6d::capacity(this as *const __split_buffer_size_layout_6d6d),
            );
        }
    }
}

impl __split_buffer_Environment_ptr_971a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7588::__front_cap(this as *mut __split_buffer_size_layout_7588).is_null() {
            allocator_traits_allocator_Environment_ptr::deallocate(
                __split_buffer_size_layout_7588::__get_allocator(this as *mut __split_buffer_size_layout_7588),
                __split_buffer_size_layout_7588::__front_cap(this as *mut __split_buffer_size_layout_7588),
                __split_buffer_size_layout_7588::capacity(this as *const __split_buffer_size_layout_7588),
            );
        }
    }
}

impl __split_buffer_ea67 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8acc::__front_cap(this as *mut __split_buffer_size_layout_8acc).is_null() {
            allocator_traits_allocator_TestEventListener_ptr::deallocate(
                __split_buffer_size_layout_8acc::__get_allocator(this as *mut __split_buffer_size_layout_8acc),
                __split_buffer_size_layout_8acc::__front_cap(this as *mut __split_buffer_size_layout_8acc),
                __split_buffer_size_layout_8acc::capacity(this as *const __split_buffer_size_layout_8acc),
            );
        }
    }
}

impl __split_buffer_TestInfo_ptr_630a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7e8f::__front_cap(this as *mut __split_buffer_size_layout_7e8f).is_null() {
            allocator_traits_allocator_TestInfo_ptr::deallocate(
                __split_buffer_size_layout_7e8f::__get_allocator(this as *mut __split_buffer_size_layout_7e8f),
                __split_buffer_size_layout_7e8f::__front_cap(this as *mut __split_buffer_size_layout_7e8f),
                __split_buffer_size_layout_7e8f::capacity(this as *const __split_buffer_size_layout_7e8f),
            );
        }
    }
}

impl __split_buffer_TestPartResult_3a62 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_b65a::__front_cap(this as *mut __split_buffer_size_layout_b65a).is_null() {
            allocator_traits_allocator_TestPartResult::deallocate(
                __split_buffer_size_layout_b65a::__get_allocator(this as *mut __split_buffer_size_layout_b65a),
                __split_buffer_size_layout_b65a::__front_cap(this as *mut __split_buffer_size_layout_b65a),
                __split_buffer_size_layout_b65a::capacity(this as *const __split_buffer_size_layout_b65a),
            );
        }
    }
}

impl __split_buffer_TestProperty_77d8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8155::__front_cap(this as *mut __split_buffer_size_layout_8155).is_null() {
            allocator_traits_allocator_TestProperty::deallocate(
                __split_buffer_size_layout_8155::__get_allocator(this as *mut __split_buffer_size_layout_8155),
                __split_buffer_size_layout_8155::__front_cap(this as *mut __split_buffer_size_layout_8155),
                __split_buffer_size_layout_8155::capacity(this as *const __split_buffer_size_layout_8155),
            );
        }
    }
}

impl __split_buffer_TestSuite_ptr_357c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_21e4::__front_cap(this as *mut __split_buffer_size_layout_21e4).is_null() {
            allocator_traits_allocator_TestSuite_ptr::deallocate(
                __split_buffer_size_layout_21e4::__get_allocator(this as *mut __split_buffer_size_layout_21e4),
                __split_buffer_size_layout_21e4::__front_cap(this as *mut __split_buffer_size_layout_21e4),
                __split_buffer_size_layout_21e4::capacity(this as *const __split_buffer_size_layout_21e4),
            );
        }
    }
}

impl __split_buffer_b10f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ac8c::__front_cap(this as *mut __split_buffer_size_layout_ac8c).is_null() {
            allocator_traits_allocator_ExpectationBase_ptr::deallocate(
                __split_buffer_size_layout_ac8c::__get_allocator(this as *mut __split_buffer_size_layout_ac8c),
                __split_buffer_size_layout_ac8c::__front_cap(this as *mut __split_buffer_size_layout_ac8c),
                __split_buffer_size_layout_ac8c::capacity(this as *const __split_buffer_size_layout_ac8c),
            );
        }
    }
}

impl __split_buffer_TraceInfo_ef8f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d2d1::__front_cap(this as *mut __split_buffer_size_layout_d2d1).is_null() {
            allocator_traits_allocator_TraceInfo::deallocate(
                __split_buffer_size_layout_d2d1::__get_allocator(this as *mut __split_buffer_size_layout_d2d1),
                __split_buffer_size_layout_d2d1::__front_cap(this as *mut __split_buffer_size_layout_d2d1),
                __split_buffer_size_layout_d2d1::capacity(this as *const __split_buffer_size_layout_d2d1),
            );
        }
    }
}

impl __split_buffer_EditType_5ba2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_fbce::__front_cap(this as *mut __split_buffer_size_layout_fbce).is_null() {
            allocator_traits_allocator_EditType::deallocate(
                __split_buffer_size_layout_fbce::__get_allocator(this as *mut __split_buffer_size_layout_fbce),
                __split_buffer_size_layout_fbce::__front_cap(this as *mut __split_buffer_size_layout_fbce),
                __split_buffer_size_layout_fbce::capacity(this as *const __split_buffer_size_layout_fbce),
            );
        }
    }
}

impl __split_buffer_Global_Context_4c27 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_f5c7::__front_cap(this as *mut __split_buffer_size_layout_f5c7).is_null() {
            allocator_traits_allocator_Global_Context::deallocate(
                __split_buffer_size_layout_f5c7::__get_allocator(this as *mut __split_buffer_size_layout_f5c7),
                __split_buffer_size_layout_f5c7::__front_cap(this as *mut __split_buffer_size_layout_f5c7),
                __split_buffer_size_layout_f5c7::capacity(this as *const __split_buffer_size_layout_f5c7),
            );
        }
    }
}

impl __split_buffer_Entry_2b20 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a9dd::__front_cap(this as *mut __split_buffer_size_layout_a9dd).is_null() {
            allocator_traits_allocator_Entry::deallocate(
                __split_buffer_size_layout_a9dd::__get_allocator(this as *mut __split_buffer_size_layout_a9dd),
                __split_buffer_size_layout_a9dd::__front_cap(this as *mut __split_buffer_size_layout_a9dd),
                __split_buffer_size_layout_a9dd::capacity(this as *const __split_buffer_size_layout_a9dd),
            );
        }
    }
}

impl __split_buffer_V8URLBreakpoint_eb6d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_123a::__front_cap(this as *mut __split_buffer_size_layout_123a).is_null() {
            allocator_traits_allocator_V8URLBreakpoint::deallocate(
                __split_buffer_size_layout_123a::__get_allocator(this as *mut __split_buffer_size_layout_123a),
                __split_buffer_size_layout_123a::__front_cap(this as *mut __split_buffer_size_layout_123a),
                __split_buffer_size_layout_123a::capacity(this as *const __split_buffer_size_layout_123a),
            );
        }
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __Cr_emplace_back_string_string_ref_943_f1d06(this: *mut Self, __args: *mut string) {
        let mut end = __split_buffer_size_layout_fe78::__Cr_end_73f61(this as *mut __split_buffer_size_layout_fe78);
        if __split_buffer_size_layout_fe78::__Cr___back_spare_const_a70ec(
            this as *const __split_buffer_size_layout_fe78,
        ) == 0
        {
            if __split_buffer_size_layout_fe78::__Cr___front_spare_const_987c7(
                this as *const __split_buffer_size_layout_fe78,
            ) > 0
            {
                let mut d = __split_buffer_size_layout_fe78::__Cr___front_spare_const_987c7(
                    this as *const __split_buffer_size_layout_fe78,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__string_ptr_string_ptr(
                    __split_buffer_size_layout_fe78::__Cr_begin_be8ae(this as *mut __split_buffer_size_layout_fe78),
                    end,
                    __split_buffer_size_layout_fe78::__Cr_begin_be8ae(this as *mut __split_buffer_size_layout_fe78)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_fe78::__Cr___set_valid_range_string_ptr_string_ptr_060bb(
                    this as *mut __split_buffer_size_layout_fe78,
                    __split_buffer_size_layout_fe78::__Cr_begin_be8ae(this as *mut __split_buffer_size_layout_fe78)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_fe78::__Cr_capacity_const_cfafd(
                        this as *const __split_buffer_size_layout_fe78,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ref_d9c59(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_fe78::__Cr___get_allocator_350d1(
                        this as *mut __split_buffer_size_layout_fe78,
                    ),
                );
                let ___t = rt::guard(t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_0_move_iterator_string_ptr_move_iterator_string_p_f2f5c(t, move_iterator_string_ptr::__Cr_new_string_ptr_e7b19(__split_buffer_size_layout_fe78::__Cr_begin_be8ae(this as *mut __split_buffer_size_layout_fe78)), move_iterator_string_ptr::__Cr_new_string_ptr_e7b19(end));
                __split_buffer_size_layout_fe78::__Cr___swap_without_allocator___split_buffer_size_layout_fe78_ref_b06df(this as *mut __split_buffer_size_layout_fe78, t as *mut __split_buffer_size_layout_fe78);
            }
        }
        allocator_traits_allocator_string::__Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_ca027(*__split_buffer_size_layout_fe78::__Cr___get_allocator_350d1(this as *mut __split_buffer_size_layout_fe78), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_fe78::__Cr___set_sentinel_string_ptr_babc2(
            this as *mut __split_buffer_size_layout_fe78,
            end,
        );
    }
}

impl __split_buffer_TestSuite_ptr_357c {
    #[inline]
    pub unsafe fn emplace_back_TestSuite_ptr_ref(this: *mut Self, __args: *const *mut TestSuite) {
        let mut end = __split_buffer_size_layout_21e4::end(this as *mut __split_buffer_size_layout_21e4);
        if __split_buffer_size_layout_21e4::__back_spare(this as *const __split_buffer_size_layout_21e4) == 0 {
            if __split_buffer_size_layout_21e4::__front_spare(this as *const __split_buffer_size_layout_21e4) > 0 {
                let mut d =
                    __split_buffer_size_layout_21e4::__front_spare(this as *const __split_buffer_size_layout_21e4)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__e7b6(
                    __split_buffer_size_layout_21e4::begin(this as *mut __split_buffer_size_layout_21e4),
                    end,
                    __split_buffer_size_layout_21e4::begin(this as *mut __split_buffer_size_layout_21e4)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_21e4::__set_valid_range(
                    this as *mut __split_buffer_size_layout_21e4,
                    __split_buffer_size_layout_21e4::begin(this as *mut __split_buffer_size_layout_21e4)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_21e4::capacity(
                        this as *const __split_buffer_size_layout_21e4,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::ctor(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_21e4::__get_allocator(this as *mut __split_buffer_size_layout_21e4),
                );
                let ___t = rt::guard(t);
                Self::__construct_at_end_ba32(
                    t,
                    move_iterator_TestSuite_ptr_ptr::new(__split_buffer_size_layout_21e4::begin(
                        this as *mut __split_buffer_size_layout_21e4,
                    )),
                    move_iterator_TestSuite_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_21e4::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_21e4,
                    t as *mut __split_buffer_size_layout_21e4,
                );
            }
        }
        allocator_traits_allocator_TestSuite_ptr::construct_TestSuite_ptr_7a11(
            *__split_buffer_size_layout_21e4::__get_allocator(this as *mut __split_buffer_size_layout_21e4),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_21e4::__set_sentinel(this as *mut __split_buffer_size_layout_21e4, end);
    }
}
