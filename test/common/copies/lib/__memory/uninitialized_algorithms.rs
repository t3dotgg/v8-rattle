// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::copies::lib::__memory::uninitialized_algorithms::_AllocatorDestroyRangeReverse_allocator_string_string_ptr;
use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__memory::uninitialized_algorithms::{_AllocatorDestroyRangeReverse_fd7b, __always_false};
use crate::lib::string::string;
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_pair_u32_u32_ptr_61b1, __rewrap_iter_string_ptr_6f15, __unwrap_iter_pair_u32_u32_ptr_3ad3,
    __unwrap_iter_string_ptr_a0a5,
};
use crate::src::copies::lib::__algorithm::unwrap_range::__unwrap_range_const_i8_ptr_ptr_6af6;
use crate::src::copies::lib::__memory::allocator::{allocator_V8URLBreakpoint, allocator_pair_u32_u32};
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_pair_u32_u32;
use crate::src::copies::lib::__memory::pointer_traits::{__to_address_pair_u32_u32, __to_address_string};
use crate::src::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_1131, __exception_guard_noexceptions_6ad7, __make_exception_guard_bce6,
    __make_exception_guard_c713,
};
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::src::copies::lib::map::__map_iterator_51cf;
use crate::test_::common::copies::lib::__algorithm::copy::{copy_bc9e, copy_const_EditType_ptr_EditType_ptr, copy_faae};
use crate::test_::common::copies::lib::__algorithm::in_out_result::{__in_out_result_0ac0, __in_out_result_a607};
use crate::test_::common::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_47ba, __rewrap_iter_63a4, __rewrap_iter_93bf, __rewrap_iter_EditType_ptr_c2d3,
    __rewrap_iter_path_ptr_4917, __unwrap_iter_205a, __unwrap_iter_4768, __unwrap_iter_57eb,
    __unwrap_iter_EditType_ptr_ef63, __unwrap_iter_path_ptr_c2e7,
};
use crate::test_::common::copies::lib::__algorithm::unwrap_range::{
    __unwrap_range_2c30, __unwrap_range_861f, __unwrap_range_const_path_ptr_const_path_ptr, __unwrap_range_d59e,
    __unwrap_range_e789, __unwrap_range_f86a,
};
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_EditType, allocator_Entry, allocator_Environment_ptr, allocator_ExpectationBase_ptr,
    allocator_Global_Context, allocator_TestEventListener_ptr, allocator_TestInfo_ptr, allocator_TestPartResult,
    allocator_TestProperty, allocator_TestSuite_ptr, allocator_TraceInfo, allocator_const_ExpectationBase_ptr,
    allocator_pair_WasmValue_WasmValue, allocator_path, allocator_unique_ptr_SetupGlobalTask,
    allocator_variant_WasmValue_PrintSymbol,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_1adb, allocator_traits_allocator_Global_Context, allocator_traits_allocator_TestPartResult,
    allocator_traits_allocator_TestProperty, allocator_traits_allocator_TraceInfo, allocator_traits_allocator_path,
};
use crate::test_::common::copies::lib::__memory::destroy::{
    __allocator_destroy_060a, __allocator_destroy_4e17, __allocator_destroy_59b4,
    __allocator_destroy_allocator_path_path_ptr_path_ptr, __allocator_destroy_b0d3,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    __to_address_EditType, __to_address_Entry, __to_address_Environment_ptr, __to_address_ExpectationBase_ptr,
    __to_address_Global_Context, __to_address_TestEventListener_ptr, __to_address_TestInfo_ptr,
    __to_address_TestPartResult, __to_address_TestProperty, __to_address_TestSuite_ptr, __to_address_TraceInfo,
    __to_address_V8URLBreakpoint, __to_address_const_ExpectationBase_ptr, __to_address_pair_WasmValue_WasmValue,
    __to_address_path, __to_address_unique_ptr_SetupGlobalTask, __to_address_variant_WasmValue_PrintSymbol,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_43fd3, __Cr___exception_guard_noexceptions_Lambda_4bc91,
    __Cr___make_exception_guard_Lambda_Lambda_135_4feaf, __Cr___make_exception_guard_Lambda_Lambda_135_df513,
    __exception_guard_noexceptions_19cc, __exception_guard_noexceptions_2dc9, __exception_guard_noexceptions_38b4,
    __exception_guard_noexceptions_4af1, __exception_guard_noexceptions_53e3, __exception_guard_noexceptions_9828,
    __make_exception_guard_0d5c, __make_exception_guard_1b6c, __make_exception_guard_2ea2, __make_exception_guard_4199,
    __make_exception_guard_f287, __make_exception_guard_fbb5,
};
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::map::op_ne___map_iterator_51cf_ref;
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

impl __always_false {
    #[inline]
    pub unsafe fn call_TaskRunner_ptr_ptr_ref(self, p1: *mut *mut *mut TaskRunner) -> bool { false }
}

#[inline]
pub unsafe fn __deref_move_TaskRunner_ptr_ptr(__it: *mut *mut TaskRunner) -> *mut *mut TaskRunner { __it }

#[inline]
pub unsafe fn __deref_move_const_TaskRunner_ptr_ptr(__it: *const *mut TaskRunner) -> *const *mut TaskRunner { __it }

#[inline]
pub unsafe fn __uninitialized_move_TaskRunner_ptr_70d8(
    mut __ifirst: *mut *mut TaskRunner,
    __ilast: *mut *mut TaskRunner,
    mut __ofirst: *mut *mut TaskRunner,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_fea3_Lambda,
) -> __in_out_result_a607 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_43fd3);
    __Cr___make_exception_guard_Lambda_Lambda_135_df513(
        &raw mut guard,
        __uninitialized_move_TaskRunner_ptr_70d8_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_TaskRunner_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_fea3_Lambda::call_TaskRunner_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_43fd3::__complete(&raw mut guard);
    __in_out_result_a607 { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn __uninitialized_move_TaskRunner_ptr_ba12(
    mut __ifirst: *const *mut TaskRunner,
    __ilast: *const *mut TaskRunner,
    mut __ofirst: *mut *mut TaskRunner,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_2eb3_Lambda,
) -> __in_out_result_0ac0 {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_4bc91);
    __Cr___make_exception_guard_Lambda_Lambda_135_4feaf(
        &raw mut guard,
        __uninitialized_move_TaskRunner_ptr_ba12_Lambda { __ofirst: &raw mut __ofirst, __idx: &raw mut idx },
    );
    while __ifirst != __ilast && !__stop_moving.call_TaskRunner_ptr_ptr_ref(&raw mut idx) {
        rt::new_at(idx, *uninitialized_move_2eb3_Lambda::call_TaskRunner_ptr_ptr_ref(&raw const __iter_move, __ifirst));
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_4bc91::__complete(&raw mut guard);
    __in_out_result_0ac0 { __in_: __ifirst, __out_: idx }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TaskRunner_ptr_70d8_Lambda {
    pub __ofirst: *mut *mut *mut TaskRunner,
    pub __idx: *mut *mut *mut TaskRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_move_TaskRunner_ptr_ba12_Lambda {
    pub __ofirst: *mut *mut *mut TaskRunner,
    pub __idx: *mut *mut *mut TaskRunner,
}

#[inline]
pub unsafe fn uninitialized_move_fea3(
    __ifirst: *mut *mut TaskRunner,
    __ilast: *mut *mut TaskRunner,
    __ofirst: *mut *mut TaskRunner,
) -> *mut *mut TaskRunner {
    let iter_move = uninitialized_move_fea3_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TaskRunner_ptr_70d8(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_2eb3(
    __ifirst: *const *mut TaskRunner,
    __ilast: *const *mut TaskRunner,
    __ofirst: *mut *mut TaskRunner,
) -> *mut *mut TaskRunner {
    let iter_move = uninitialized_move_2eb3_Lambda { _empty: 0 };
    let result =
        __uninitialized_move_TaskRunner_ptr_ba12(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_2eb3_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uninitialized_move_fea3_Lambda {
    pub _empty: u8,
}

impl uninitialized_move_fea3_Lambda {
    #[inline]
    pub unsafe fn call_TaskRunner_ptr_ptr_ref(this: *const Self, __iter: *mut *mut TaskRunner) -> *mut *mut TaskRunner {
        __deref_move_TaskRunner_ptr_ptr(__iter)
    }
}

impl uninitialized_move_2eb3_Lambda {
    #[inline]
    pub unsafe fn call_TaskRunner_ptr_ptr_ref(
        this: *const Self,
        __iter: *const *mut TaskRunner,
    ) -> *const *mut TaskRunner {
        __deref_move_const_TaskRunner_ptr_ptr(__iter)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_path_path_ptr {
    pub __alloc_: *mut allocator_path,
    pub __first_: *mut *mut path,
    pub __last_: *mut *mut path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c038 {
    pub __alloc_: *mut allocator_pair_WasmValue_WasmValue,
    pub __first_: *mut *mut pair_WasmValue_WasmValue,
    pub __last_: *mut *mut pair_WasmValue_WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_414a {
    pub __alloc_: *mut allocator_TestPartResult,
    pub __first_: *mut *mut TestPartResult,
    pub __last_: *mut *mut TestPartResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7fed {
    pub __alloc_: *mut allocator_TestProperty,
    pub __first_: *mut *mut TestProperty,
    pub __last_: *mut *mut TestProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9157 {
    pub __alloc_: *mut allocator_TraceInfo,
    pub __first_: *mut *mut TraceInfo,
    pub __last_: *mut *mut TraceInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_10b1 {
    pub __alloc_: *mut allocator_Global_Context,
    pub __first_: *mut *mut Global_Context,
    pub __last_: *mut *mut Global_Context,
}

impl _AllocatorDestroyRangeReverse_allocator_path_path_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_path, __first: *mut *mut path, __last: *mut *mut path) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c038 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_WasmValue_WasmValue,
        __first: *mut *mut pair_WasmValue_WasmValue,
        __last: *mut *mut pair_WasmValue_WasmValue,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_414a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TestPartResult,
        __first: *mut *mut TestPartResult,
        __last: *mut *mut TestPartResult,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7fed {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TestProperty,
        __first: *mut *mut TestProperty,
        __last: *mut *mut TestProperty,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9157 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TraceInfo,
        __first: *mut *mut TraceInfo,
        __last: *mut *mut TraceInfo,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_10b1 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Global_Context,
        __first: *mut *mut Global_Context,
        __last: *mut *mut Global_Context,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_path_cdf6(
    __alloc: *mut allocator_path,
    mut __first1: *const path,
    __last1: *const path,
    mut __first2: *mut path,
) -> *mut path {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_19cc);
    __make_exception_guard_4199(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_path_path_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_path::construct_path_path_ref_0(*__alloc, __to_address_path(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_19cc::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_33c3(
    __alloc: *mut allocator_pair_u32_u32,
    mut __first1: __map_iterator_51cf,
    __last1: __map_iterator_51cf,
    mut __first2: *mut pair_u32_u32,
) -> *mut pair_u32_u32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_6ad7);
    __make_exception_guard_bce6(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_fd7b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while op_ne___map_iterator_51cf_ref(__first1, __last1) {
        allocator_traits_allocator_pair_u32_u32::construct_pair_u32_u32_e98c(
            *__alloc,
            __to_address_pair_u32_u32(__first2),
            *__map_iterator_51cf::op_deref(&raw const __first1),
        );
        __map_iterator_51cf::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_6ad7::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7b0c(
    __alloc: *mut allocator_pair_WasmValue_WasmValue,
    mut __first1: *const pair_WasmValue_WasmValue,
    __last1: *const pair_WasmValue_WasmValue,
    mut __first2: *mut pair_WasmValue_WasmValue,
) -> *mut pair_WasmValue_WasmValue {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_2dc9);
    __make_exception_guard_2ea2(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_c038::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_1adb::construct_85ef(*__alloc, __to_address_pair_WasmValue_WasmValue(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_2dc9::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_9199(
    __alloc: *mut allocator_string,
    mut __first1: *const *const i8,
    __last1: *const *const i8,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_1131);
    __make_exception_guard_c713(&raw mut guard, _AllocatorDestroyRangeReverse_allocator_string_string_ptr::__Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__7999a(__alloc, &raw mut destruct_first, &raw mut __first2));
    while __first1 != __last1 {
        allocator_traits_allocator_string::__Cr_construct_string_i8_ptr_ref_0_allocator_string_ref_string_ptr_i8_ptr_ref_361_0a6f8(*__alloc, __to_address_string(__first2), *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_1131::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5350(
    p1: allocator_variant_WasmValue_PrintSymbol,
    __first1: *const variant_WasmValue_PrintSymbol,
    __last1: *const variant_WasmValue_PrintSymbol,
    __first2: *mut variant_WasmValue_PrintSymbol,
) -> *mut variant_WasmValue_PrintSymbol {
    copy_faae(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4ee8(
    p1: allocator_EditType,
    __first1: *const EditType,
    __last1: *const EditType,
    __first2: *mut EditType,
) -> *mut EditType {
    copy_const_EditType_ptr_EditType_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_2b71(
    p1: allocator_V8URLBreakpoint,
    __first1: *const V8URLBreakpoint,
    __last1: *const V8URLBreakpoint,
    __first2: *mut V8URLBreakpoint,
) -> *mut V8URLBreakpoint {
    copy_bc9e(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_path_5d47(
    __alloc: *mut allocator_path,
    __first1: *const path,
    __last1: *const path,
    __first2: *mut path,
) -> *mut path {
    let unwrapped_range = __unwrap_range_const_path_ptr_const_path_ptr(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_path_cdf6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_path_ptr_c2e7(__first2),
    );
    __rewrap_iter_path_ptr_4917(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_aceb(
    __alloc: *mut allocator_pair_u32_u32,
    __first1: __map_iterator_51cf,
    __last1: __map_iterator_51cf,
    __first2: *mut pair_u32_u32,
) -> *mut pair_u32_u32 {
    let unwrapped_range = __unwrap_range_2c30(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_33c3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_pair_u32_u32_ptr_3ad3(__first2),
    );
    __rewrap_iter_pair_u32_u32_ptr_61b1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9f9a(
    __alloc: *mut allocator_pair_WasmValue_WasmValue,
    __first1: *const pair_WasmValue_WasmValue,
    __last1: *const pair_WasmValue_WasmValue,
    __first2: *mut pair_WasmValue_WasmValue,
) -> *mut pair_WasmValue_WasmValue {
    let unwrapped_range = __unwrap_range_e789(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7b0c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_205a(__first2),
    );
    __rewrap_iter_63a4(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_4723(
    __alloc: *mut allocator_string,
    __first1: *const *const i8,
    __last1: *const *const i8,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_const_i8_ptr_ptr_6af6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_9199(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_a0a5(__first2),
    );
    __rewrap_iter_string_ptr_6f15(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6e7b(
    __alloc: allocator_variant_WasmValue_PrintSymbol,
    __first1: *const variant_WasmValue_PrintSymbol,
    __last1: *const variant_WasmValue_PrintSymbol,
    __first2: *mut variant_WasmValue_PrintSymbol,
) -> *mut variant_WasmValue_PrintSymbol {
    let unwrapped_range = __unwrap_range_861f(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5350(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_57eb(__first2),
    );
    __rewrap_iter_47ba(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_161c(
    __alloc: allocator_EditType,
    __first1: *const EditType,
    __last1: *const EditType,
    __first2: *mut EditType,
) -> *mut EditType {
    let unwrapped_range = __unwrap_range_f86a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4ee8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_EditType_ptr_ef63(__first2),
    );
    __rewrap_iter_EditType_ptr_c2d3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_575d(
    __alloc: allocator_V8URLBreakpoint,
    __first1: *const V8URLBreakpoint,
    __last1: *const V8URLBreakpoint,
    __first2: *mut V8URLBreakpoint,
) -> *mut V8URLBreakpoint {
    let unwrapped_range = __unwrap_range_d59e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_2b71(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_4768(__first2),
    );
    __rewrap_iter_93bf(__first2, result)
}

// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
//
// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
// Postconditions: __result contains the objects from [__first, __last) and
//                 [__first, __last) doesn't contain any objects
//
// The strong exception guarantee is provided if any of the following are true:
// - is_nothrow_move_constructible<_ValueType>
// - is_copy_constructible<_ValueType>
// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f719(
    __alloc: *mut allocator_const_ExpectationBase_ptr,
    __first: *mut *const ExpectationBase,
    __last: *mut *const ExpectationBase,
    __result: *mut *const ExpectationBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_ExpectationBase_ptr(__result) as *mut rt::c_void,
        __to_address_const_ExpectationBase_ptr(__first) as *const rt::c_void,
        size_of::<*const ExpectationBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_path_path_ptr(
    __alloc: *mut allocator_path,
    __first: *mut path,
    __last: *mut path,
    mut __result: *mut path,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_19cc);
        __make_exception_guard_4199(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_path_path_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_path::construct_path_path_0(*__alloc, __to_address_path(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_19cc::__complete(&raw mut guard);
        __allocator_destroy_allocator_path_path_ptr_path_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3582(
    __alloc: *mut allocator_pair_WasmValue_WasmValue,
    __first: *mut pair_WasmValue_WasmValue,
    __last: *mut pair_WasmValue_WasmValue,
    __result: *mut pair_WasmValue_WasmValue,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_WasmValue_WasmValue(__result) as *mut rt::c_void,
        __to_address_pair_WasmValue_WasmValue(__first) as *const rt::c_void,
        size_of::<pair_WasmValue_WasmValue>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_88e2(
    __alloc: *mut allocator_unique_ptr_SetupGlobalTask,
    __first: *mut unique_ptr_SetupGlobalTask,
    __last: *mut unique_ptr_SetupGlobalTask,
    __result: *mut unique_ptr_SetupGlobalTask,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_SetupGlobalTask(__result) as *mut rt::c_void,
        __to_address_unique_ptr_SetupGlobalTask(__first) as *const rt::c_void,
        size_of::<unique_ptr_SetupGlobalTask>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1d11(
    __alloc: *mut allocator_variant_WasmValue_PrintSymbol,
    __first: *mut variant_WasmValue_PrintSymbol,
    __last: *mut variant_WasmValue_PrintSymbol,
    __result: *mut variant_WasmValue_PrintSymbol,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_variant_WasmValue_PrintSymbol(__result) as *mut rt::c_void,
        __to_address_variant_WasmValue_PrintSymbol(__first) as *const rt::c_void,
        size_of::<variant_WasmValue_PrintSymbol>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a319(
    __alloc: *mut allocator_Environment_ptr,
    __first: *mut *mut Environment,
    __last: *mut *mut Environment,
    __result: *mut *mut Environment,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Environment_ptr(__result) as *mut rt::c_void,
        __to_address_Environment_ptr(__first) as *const rt::c_void,
        size_of::<*mut Environment>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2230(
    __alloc: *mut allocator_TestEventListener_ptr,
    __first: *mut *mut TestEventListener,
    __last: *mut *mut TestEventListener,
    __result: *mut *mut TestEventListener,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TestEventListener_ptr(__result) as *mut rt::c_void,
        __to_address_TestEventListener_ptr(__first) as *const rt::c_void,
        size_of::<*mut TestEventListener>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ffb0(
    __alloc: *mut allocator_TestInfo_ptr,
    __first: *mut *mut TestInfo,
    __last: *mut *mut TestInfo,
    __result: *mut *mut TestInfo,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TestInfo_ptr(__result) as *mut rt::c_void,
        __to_address_TestInfo_ptr(__first) as *const rt::c_void,
        size_of::<*mut TestInfo>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ab21(
    __alloc: *mut allocator_TestPartResult,
    __first: *mut TestPartResult,
    __last: *mut TestPartResult,
    mut __result: *mut TestPartResult,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_53e3);
        __make_exception_guard_1b6c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_414a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TestPartResult::construct_TestPartResult_TestPartResult_0(
                *__alloc,
                __to_address_TestPartResult(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_53e3::__complete(&raw mut guard);
        __allocator_destroy_59b4(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3af3(
    __alloc: *mut allocator_TestProperty,
    __first: *mut TestProperty,
    __last: *mut TestProperty,
    mut __result: *mut TestProperty,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_38b4);
        __make_exception_guard_fbb5(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7fed::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TestProperty::construct_TestProperty_TestProperty_0(
                *__alloc,
                __to_address_TestProperty(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_38b4::__complete(&raw mut guard);
        __allocator_destroy_060a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4923(
    __alloc: *mut allocator_TestSuite_ptr,
    __first: *mut *mut TestSuite,
    __last: *mut *mut TestSuite,
    __result: *mut *mut TestSuite,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TestSuite_ptr(__result) as *mut rt::c_void,
        __to_address_TestSuite_ptr(__first) as *const rt::c_void,
        size_of::<*mut TestSuite>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2787(
    __alloc: *mut allocator_ExpectationBase_ptr,
    __first: *mut *mut ExpectationBase,
    __last: *mut *mut ExpectationBase,
    __result: *mut *mut ExpectationBase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ExpectationBase_ptr(__result) as *mut rt::c_void,
        __to_address_ExpectationBase_ptr(__first) as *const rt::c_void,
        size_of::<*mut ExpectationBase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2d9d(
    __alloc: *mut allocator_TraceInfo,
    __first: *mut TraceInfo,
    __last: *mut TraceInfo,
    mut __result: *mut TraceInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_9828);
        __make_exception_guard_f287(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9157::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TraceInfo::construct_TraceInfo_TraceInfo_0(
                *__alloc,
                __to_address_TraceInfo(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_9828::__complete(&raw mut guard);
        __allocator_destroy_b0d3(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_EditType_EditType_ptr(
    __alloc: *mut allocator_EditType,
    __first: *mut EditType,
    __last: *mut EditType,
    __result: *mut EditType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_EditType(__result) as *mut rt::c_void,
        __to_address_EditType(__first) as *const rt::c_void,
        size_of::<EditType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8e35(
    __alloc: *mut allocator_Global_Context,
    __first: *mut Global_Context,
    __last: *mut Global_Context,
    mut __result: *mut Global_Context,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_4af1);
        __make_exception_guard_0d5c(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_10b1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Global_Context::construct_Global_Context_Global_Context_0(
                *__alloc,
                __to_address_Global_Context(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_4af1::__complete(&raw mut guard);
        __allocator_destroy_4e17(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
    __alloc: *mut allocator_Entry,
    __first: *mut InstructionStatistics_Entry,
    __last: *mut InstructionStatistics_Entry,
    __result: *mut InstructionStatistics_Entry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Entry(__result) as *mut rt::c_void,
        __to_address_Entry(__first) as *const rt::c_void,
        size_of::<InstructionStatistics_Entry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c633(
    __alloc: *mut allocator_V8URLBreakpoint,
    __first: *mut V8URLBreakpoint,
    __last: *mut V8URLBreakpoint,
    __result: *mut V8URLBreakpoint,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_V8URLBreakpoint(__result) as *mut rt::c_void,
        __to_address_V8URLBreakpoint(__first) as *const rt::c_void,
        size_of::<V8URLBreakpoint>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}
