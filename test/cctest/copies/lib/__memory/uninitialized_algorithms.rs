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

use crate::include::v8_debug::StackTrace_ScriptIdAndContext;
use crate::include::v8_local_handle::LocalUnchecked_Object;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_profiler::AllocationProfile_Node;
use crate::src::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_Node_ptr_ptr_d37e, __unwrap_iter_Node_ptr_ptr_eb0f};
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_Node_ptr_ptr_5c006;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Node_ptr_1afdd, allocator_CodeEntry_ptr, allocator_LocalUnchecked_Object,
};
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::src::profiler::profile_generator::CodeEntry;
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__algorithm::copy::{
    copy_4f6f, copy_4fba, copy_9d98, copy_Node_ptr_ptr_Node_ptr_ptr, copy_const_Node_ptr_ptr_Node_ptr_ptr,
};
use crate::test_::cctest::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_07c6, __rewrap_iter_66c5, __rewrap_iter_8b2f, __rewrap_iter_pair_u32_i32_ptr_fa2c,
    __unwrap_iter_1ef0, __unwrap_iter_6a2d, __unwrap_iter_e55f, __unwrap_iter_pair_u32_i32_ptr_8d18,
};
use crate::test_::cctest::copies::lib::__algorithm::unwrap_range::{
    __unwrap_range_20d6, __unwrap_range_3cbb, __unwrap_range_69a6, __unwrap_range_b95c, __unwrap_range_bf7c,
    __unwrap_range_c579, __unwrap_range_dfe0,
};
use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_ContextId, allocator_DirectHandleUnchecked_FixedArray, allocator_DynamicScriptCompiledEvent,
    allocator_JoinableThread_ptr, allocator_PersistentScriptData, allocator_ScriptIdAndContext,
    allocator_SymbolVectorElem, allocator_const_RegisterThreadedTest_ptr, allocator_def3, allocator_pair_u32_i32,
    allocator_unique_ptr_ApiTestFuzzer, allocator_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{
    allocator_traits_6866, allocator_traits_allocator_PersistentScriptData,
    allocator_traits_allocator_SymbolVectorElem, allocator_traits_allocator_pair_u32_i32, allocator_traits_b0ba,
};
use crate::test_::cctest::copies::lib::__memory::destroy::{
    __allocator_destroy_8c10, __allocator_destroy_d15f, __allocator_destroy_ed3e,
};
use crate::test_::cctest::copies::lib::__memory::pointer_traits::{
    __to_address_977c, __to_address_ContextId, __to_address_DirectHandleUnchecked_FixedArray,
    __to_address_DynamicScriptCompiledEvent, __to_address_JoinableThread_ptr, __to_address_LocalUnchecked_Object,
    __to_address_PersistentScriptData, __to_address_SymbolVectorElem, __to_address_const_RegisterThreadedTest_ptr,
    __to_address_pair_u32_i32, __to_address_unique_ptr_ApiTestFuzzer, __to_address_unique_ptr_MockTraceObject,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_16cd, __exception_guard_noexceptions_17f4, __exception_guard_noexceptions_5c57,
    __exception_guard_noexceptions_b182, __exception_guard_noexceptions_fe3b, __make_exception_guard_1de0,
    __make_exception_guard_44e6, __make_exception_guard_8579, __make_exception_guard_a58e, __make_exception_guard_c0b3,
};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3178 {
    pub __alloc_: *mut allocator_def3,
    pub __first_: *mut *mut DefineNamedOwnICInterceptorConfig,
    pub __last_: *mut *mut DefineNamedOwnICInterceptorConfig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d007 {
    pub __alloc_: *mut allocator_DynamicScriptCompiledEvent,
    pub __first_: *mut *mut DynamicScriptCompiledEvent,
    pub __last_: *mut *mut DynamicScriptCompiledEvent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_c261 {
    pub __alloc_: *mut allocator_PersistentScriptData,
    pub __first_: *mut *mut PersistentScriptData,
    pub __last_: *mut *mut PersistentScriptData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_3e90 {
    pub __alloc_: *mut allocator_pair_u32_i32,
    pub __first_: *mut *mut pair_u32_i32,
    pub __last_: *mut *mut pair_u32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_fe83 {
    pub __alloc_: *mut allocator_SymbolVectorElem,
    pub __first_: *mut *mut RegexParser_SymbolVectorElem,
    pub __last_: *mut *mut RegexParser_SymbolVectorElem,
}

impl _AllocatorDestroyRangeReverse_3178 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_def3,
        __first: *mut *mut DefineNamedOwnICInterceptorConfig,
        __last: *mut *mut DefineNamedOwnICInterceptorConfig,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d007 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_DynamicScriptCompiledEvent,
        __first: *mut *mut DynamicScriptCompiledEvent,
        __last: *mut *mut DynamicScriptCompiledEvent,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_c261 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_PersistentScriptData,
        __first: *mut *mut PersistentScriptData,
        __last: *mut *mut PersistentScriptData,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_3e90 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_u32_i32,
        __first: *mut *mut pair_u32_i32,
        __last: *mut *mut pair_u32_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_fe83 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_SymbolVectorElem,
        __first: *mut *mut RegexParser_SymbolVectorElem,
        __last: *mut *mut RegexParser_SymbolVectorElem,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_817f(
    __alloc: *mut allocator_def3,
    mut __first1: *const DefineNamedOwnICInterceptorConfig,
    __last1: *const DefineNamedOwnICInterceptorConfig,
    mut __first2: *mut DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_16cd);
    __make_exception_guard_8579(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3178::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_b0ba::construct_fdb7(*__alloc, __to_address_977c(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_16cd::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bdf9(
    __alloc: *mut allocator_pair_u32_i32,
    mut __first1: *const pair_u32_i32,
    __last1: *const pair_u32_i32,
    mut __first2: *mut pair_u32_i32,
) -> *mut pair_u32_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_b182);
    __make_exception_guard_1de0(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3e90::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_u32_i32::construct_pair_u32_i32_pair_u32_i32_ref_0(
            *__alloc,
            __to_address_pair_u32_i32(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_b182::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d94a(
    p1: __Cr_allocator_Node_ptr_1afdd,
    __first1: *mut *mut AllocationProfile_Node,
    __last1: *mut *mut AllocationProfile_Node,
    __first2: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    copy_Node_ptr_ptr_Node_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_028c(
    p1: __Cr_allocator_Node_ptr_1afdd,
    __first1: *const *mut AllocationProfile_Node,
    __last1: *const *mut AllocationProfile_Node,
    __first2: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    copy_const_Node_ptr_ptr_Node_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d8fe(
    p1: allocator_ScriptIdAndContext,
    __first1: *const StackTrace_ScriptIdAndContext,
    __last1: *const StackTrace_ScriptIdAndContext,
    __first2: *mut StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    copy_4fba(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_c7b7(
    p1: allocator_CodeEntry_ptr,
    __first1: *mut *mut CodeEntry,
    __last1: *mut *mut CodeEntry,
    __first2: *mut *mut CodeEntry,
) -> *mut *mut CodeEntry {
    copy_9d98(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_dc0b(
    p1: allocator_CodeEntry_ptr,
    __first1: *const *mut CodeEntry,
    __last1: *const *mut CodeEntry,
    __first2: *mut *mut CodeEntry,
) -> *mut *mut CodeEntry {
    copy_4f6f(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a4ca(
    __alloc: *mut allocator_def3,
    __first1: *const DefineNamedOwnICInterceptorConfig,
    __last1: *const DefineNamedOwnICInterceptorConfig,
    __first2: *mut DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    let unwrapped_range = __unwrap_range_b95c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_817f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_1ef0(__first2),
    );
    __rewrap_iter_07c6(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4384(
    __alloc: *mut allocator_pair_u32_i32,
    __first1: *const pair_u32_i32,
    __last1: *const pair_u32_i32,
    __first2: *mut pair_u32_i32,
) -> *mut pair_u32_i32 {
    let unwrapped_range = __unwrap_range_3cbb(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_bdf9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_pair_u32_i32_ptr_8d18(__first2),
    );
    __rewrap_iter_pair_u32_i32_ptr_fa2c(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7563(
    __alloc: __Cr_allocator_Node_ptr_1afdd,
    __first1: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __last1: __Cr___wrap_iter_Node_ptr_ptr_5c006,
    __first2: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    let unwrapped_range = __unwrap_range_69a6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d94a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Node_ptr_ptr_eb0f(__first2),
    );
    __rewrap_iter_Node_ptr_ptr_d37e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a1bd(
    __alloc: __Cr_allocator_Node_ptr_1afdd,
    __first1: *const *mut AllocationProfile_Node,
    __last1: *const *mut AllocationProfile_Node,
    __first2: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    let unwrapped_range = __unwrap_range_bf7c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_028c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Node_ptr_ptr_eb0f(__first2),
    );
    __rewrap_iter_Node_ptr_ptr_d37e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f89c(
    __alloc: allocator_ScriptIdAndContext,
    __first1: *const StackTrace_ScriptIdAndContext,
    __last1: *const StackTrace_ScriptIdAndContext,
    __first2: *mut StackTrace_ScriptIdAndContext,
) -> *mut StackTrace_ScriptIdAndContext {
    let unwrapped_range = __unwrap_range_dfe0(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d8fe(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6a2d(__first2),
    );
    __rewrap_iter_8b2f(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6f6d(
    __alloc: allocator_CodeEntry_ptr,
    __first1: *mut *mut CodeEntry,
    __last1: *mut *mut CodeEntry,
    __first2: *mut *mut CodeEntry,
) -> *mut *mut CodeEntry {
    let unwrapped_range = __unwrap_range_c579(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_c7b7(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e55f(__first2),
    );
    __rewrap_iter_66c5(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a5ba(
    __alloc: allocator_CodeEntry_ptr,
    __first1: *const *mut CodeEntry,
    __last1: *const *mut CodeEntry,
    __first2: *mut *mut CodeEntry,
) -> *mut *mut CodeEntry {
    let unwrapped_range = __unwrap_range_20d6(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_dc0b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e55f(__first2),
    );
    __rewrap_iter_66c5(__first2, result)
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
pub unsafe fn __uninitialized_allocator_relocate_c296(
    __alloc: *mut allocator_DynamicScriptCompiledEvent,
    __first: *mut DynamicScriptCompiledEvent,
    __last: *mut DynamicScriptCompiledEvent,
    mut __result: *mut DynamicScriptCompiledEvent,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_5c57);
        __make_exception_guard_44e6(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d007::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_6866::construct_ecf2(*__alloc, __to_address_DynamicScriptCompiledEvent(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_5c57::__complete(&raw mut guard);
        __allocator_destroy_8c10(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c3f0(
    __alloc: *mut allocator_PersistentScriptData,
    __first: *mut PersistentScriptData,
    __last: *mut PersistentScriptData,
    mut __result: *mut PersistentScriptData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_fe3b);
        __make_exception_guard_c0b3(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c261::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_PersistentScriptData::construct_2897(
                *__alloc,
                __to_address_PersistentScriptData(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_fe3b::__complete(&raw mut guard);
        __allocator_destroy_d15f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8496(
    __alloc: *mut allocator_const_RegisterThreadedTest_ptr,
    __first: *mut *const RegisterThreadedTest,
    __last: *mut *const RegisterThreadedTest,
    __result: *mut *const RegisterThreadedTest,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_RegisterThreadedTest_ptr(__result) as *mut rt::c_void,
        __to_address_const_RegisterThreadedTest_ptr(__first) as *const rt::c_void,
        size_of::<*const RegisterThreadedTest>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_eb41(
    __alloc: *mut allocator_unique_ptr_MockTraceObject,
    __first: *mut unique_ptr_MockTraceObject,
    __last: *mut unique_ptr_MockTraceObject,
    __result: *mut unique_ptr_MockTraceObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_MockTraceObject(__result) as *mut rt::c_void,
        __to_address_unique_ptr_MockTraceObject(__first) as *const rt::c_void,
        size_of::<unique_ptr_MockTraceObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8191(
    __alloc: *mut allocator_unique_ptr_ApiTestFuzzer,
    __first: *mut unique_ptr_ApiTestFuzzer,
    __last: *mut unique_ptr_ApiTestFuzzer,
    __result: *mut unique_ptr_ApiTestFuzzer,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_ApiTestFuzzer(__result) as *mut rt::c_void,
        __to_address_unique_ptr_ApiTestFuzzer(__first) as *const rt::c_void,
        size_of::<unique_ptr_ApiTestFuzzer>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a130(
    __alloc: *mut allocator_DirectHandleUnchecked_FixedArray,
    __first: *mut DirectHandleUnchecked_FixedArray,
    __last: *mut DirectHandleUnchecked_FixedArray,
    __result: *mut DirectHandleUnchecked_FixedArray,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_FixedArray(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_FixedArray(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_FixedArray>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1c5f(
    __alloc: *mut allocator_LocalUnchecked_Object,
    __first: *mut LocalUnchecked_Object,
    __last: *mut LocalUnchecked_Object,
    __result: *mut LocalUnchecked_Object,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_LocalUnchecked_Object(__result) as *mut rt::c_void,
        __to_address_LocalUnchecked_Object(__first) as *const rt::c_void,
        size_of::<LocalUnchecked_Object>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_318b(
    __alloc: *mut allocator_SymbolVectorElem,
    __first: *mut RegexParser_SymbolVectorElem,
    __last: *mut RegexParser_SymbolVectorElem,
    mut __result: *mut RegexParser_SymbolVectorElem,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_17f4);
        __make_exception_guard_a58e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_fe83::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_SymbolVectorElem::construct_SymbolVectorElem_deb2(
                *__alloc,
                __to_address_SymbolVectorElem(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_17f4::__complete(&raw mut guard);
        __allocator_destroy_ed3e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9030(
    __alloc: *mut allocator_JoinableThread_ptr,
    __first: *mut *mut JoinableThread,
    __last: *mut *mut JoinableThread,
    __result: *mut *mut JoinableThread,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_JoinableThread_ptr(__result) as *mut rt::c_void,
        __to_address_JoinableThread_ptr(__first) as *const rt::c_void,
        size_of::<*mut JoinableThread>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6b0c(
    __alloc: *mut allocator_ContextId,
    __first: *mut Recorder_ContextId,
    __last: *mut Recorder_ContextId,
    __result: *mut Recorder_ContextId,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ContextId(__result) as *mut rt::c_void,
        __to_address_ContextId(__first) as *const rt::c_void,
        size_of::<Recorder_ContextId>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}
