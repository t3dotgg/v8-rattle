//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::include::v8_debug::{StackTrace_ScriptData, StackTrace_ScriptIdAndContext};
use crate::include::v8_local_handle::LocalUnchecked_Object;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::src::copies::lib::__utility::pair::pair_u32_i32;
use crate::test_::cctest::cctest::RegisterThreadedTest;
use crate::test_::cctest::copies::lib::__hash_table::{
    __hash_node_base___hash_node_isize_void_ptr_ptr, __hash_node_isize_void_ptr,
};
use crate::test_::cctest::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_DummyAllocator_319b, __shared_ptr_emplace_MetricsRecorder_fc58,
    __shared_ptr_emplace_NullptrAllocator_99a0, __shared_ptr_emplace_Resolver_allocator_Resolver,
    __shared_ptr_emplace_e341, __shared_ptr_emplace_usize_allocator_usize, __shared_ptr_pointer_20c1,
    __shared_ptr_pointer_BackingStore_ptr_55d8, __shared_ptr_pointer_e4e3,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{unique_ptr_ApiTestFuzzer, unique_ptr_MockTraceObject};
use crate::test_::cctest::copies::lib::__tree::{
    __tree_node_0b6a, __tree_node_5fd7, __tree_node_98ed, __tree_node___value_type_i32_usize_void_ptr,
};
use crate::test_::cctest::copies::src::handles::handles::DirectHandleUnchecked_FixedArray;
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;
use crate::test_::cctest::test_lockers::JoinableThread;

#[inline]
pub unsafe fn __libcpp_allocate_e8ee(__n: __element_count, __align: usize) -> *mut DefineNamedOwnICInterceptorConfig {
    let size: usize = __n.wrapping_mul(size_of::<DefineNamedOwnICInterceptorConfig>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DefineNamedOwnICInterceptorConfig;
    }
    rt::operator_new(size) as *mut DefineNamedOwnICInterceptorConfig
}

#[inline]
pub unsafe fn __libcpp_allocate_DynamicScriptCompiledEvent(
    __n: __element_count,
    __align: usize,
) -> *mut DynamicScriptCompiledEvent {
    let size: usize = __n.wrapping_mul(size_of::<DynamicScriptCompiledEvent>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DynamicScriptCompiledEvent;
    }
    rt::operator_new(size) as *mut DynamicScriptCompiledEvent
}

#[inline]
pub unsafe fn __libcpp_allocate_PersistentScriptData(
    __n: __element_count,
    __align: usize,
) -> *mut PersistentScriptData {
    let size: usize = __n.wrapping_mul(size_of::<PersistentScriptData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut PersistentScriptData;
    }
    rt::operator_new(size) as *mut PersistentScriptData
}

#[inline]
pub unsafe fn __libcpp_allocate_const_RegisterThreadedTest_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut *const RegisterThreadedTest {
    let size: usize = __n.wrapping_mul(size_of::<*const RegisterThreadedTest>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *const RegisterThreadedTest;
    }
    rt::operator_new(size) as *mut *const RegisterThreadedTest
}

#[inline]
pub unsafe fn __libcpp_allocate___hash_node_isize_void_ptr(
    __n: __element_count,
    __align: usize,
) -> *mut __hash_node_isize_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_isize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __hash_node_isize_void_ptr;
    }
    rt::operator_new(size) as *mut __hash_node_isize_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_1e84(
    __n: __element_count,
    __align: usize,
) -> *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_isize_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr;
    }
    rt::operator_new(size) as *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_7f69(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_MetricsRecorder_fc58 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MetricsRecorder_fc58>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_MetricsRecorder_fc58;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_MetricsRecorder_fc58
}

#[inline]
pub unsafe fn __libcpp_allocate_9cb8(__n: __element_count, __align: usize) -> *mut __shared_ptr_emplace_e341 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_e341>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_e341;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_e341
}

#[inline]
pub unsafe fn __libcpp_allocate_815a(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_DummyAllocator_319b {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DummyAllocator_319b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_DummyAllocator_319b;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_DummyAllocator_319b
}

#[inline]
pub unsafe fn __libcpp_allocate_591a(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_NullptrAllocator_99a0 {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_NullptrAllocator_99a0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_NullptrAllocator_99a0;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_NullptrAllocator_99a0
}

#[inline]
pub unsafe fn __libcpp_allocate_4995(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_Resolver_allocator_Resolver {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_Resolver_allocator_Resolver;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_Resolver_allocator_Resolver
}

#[inline]
pub unsafe fn __libcpp_allocate_2ff9(
    __n: __element_count,
    __align: usize,
) -> *mut __shared_ptr_emplace_usize_allocator_usize {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_usize_allocator_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __shared_ptr_emplace_usize_allocator_usize;
    }
    rt::operator_new(size) as *mut __shared_ptr_emplace_usize_allocator_usize
}

#[inline]
pub unsafe fn __libcpp_allocate_007c(__n: __element_count, __align: usize) -> *mut __tree_node_5fd7 {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_5fd7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_5fd7;
    }
    rt::operator_new(size) as *mut __tree_node_5fd7
}

#[inline]
pub unsafe fn __libcpp_allocate_2780(
    __n: __element_count,
    __align: usize,
) -> *mut __tree_node___value_type_i32_usize_void_ptr {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_i32_usize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node___value_type_i32_usize_void_ptr;
    }
    rt::operator_new(size) as *mut __tree_node___value_type_i32_usize_void_ptr
}

#[inline]
pub unsafe fn __libcpp_allocate_258d(__n: __element_count, __align: usize) -> *mut __tree_node_0b6a {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0b6a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_0b6a;
    }
    rt::operator_new(size) as *mut __tree_node_0b6a
}

#[inline]
pub unsafe fn __libcpp_allocate_6c35(__n: __element_count, __align: usize) -> *mut __tree_node_98ed {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_98ed>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut __tree_node_98ed;
    }
    rt::operator_new(size) as *mut __tree_node_98ed
}

#[inline]
pub unsafe fn __libcpp_allocate_pair_u32_i32(__n: __element_count, __align: usize) -> *mut pair_u32_i32 {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut pair_u32_i32;
    }
    rt::operator_new(size) as *mut pair_u32_i32
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_MockTraceObject(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_MockTraceObject {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_MockTraceObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_MockTraceObject;
    }
    rt::operator_new(size) as *mut unique_ptr_MockTraceObject
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_ApiTestFuzzer(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ApiTestFuzzer {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ApiTestFuzzer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ApiTestFuzzer;
    }
    rt::operator_new(size) as *mut unique_ptr_ApiTestFuzzer
}

#[inline]
pub unsafe fn __libcpp_allocate_ScriptData(__n: __element_count, __align: usize) -> *mut StackTrace_ScriptData {
    let size: usize = __n.wrapping_mul(size_of::<StackTrace_ScriptData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut StackTrace_ScriptData;
    }
    rt::operator_new(size) as *mut StackTrace_ScriptData
}

#[inline]
pub unsafe fn __libcpp_allocate_ScriptIdAndContext(
    __n: __element_count,
    __align: usize,
) -> *mut StackTrace_ScriptIdAndContext {
    let size: usize = __n.wrapping_mul(size_of::<StackTrace_ScriptIdAndContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut StackTrace_ScriptIdAndContext;
    }
    rt::operator_new(size) as *mut StackTrace_ScriptIdAndContext
}

#[inline]
pub unsafe fn __libcpp_allocate_DirectHandleUnchecked_FixedArray(
    __n: __element_count,
    __align: usize,
) -> *mut DirectHandleUnchecked_FixedArray {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_FixedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut DirectHandleUnchecked_FixedArray;
    }
    rt::operator_new(size) as *mut DirectHandleUnchecked_FixedArray
}

#[inline]
pub unsafe fn __libcpp_allocate_LocalUnchecked_Object(
    __n: __element_count,
    __align: usize,
) -> *mut LocalUnchecked_Object {
    let size: usize = __n.wrapping_mul(size_of::<LocalUnchecked_Object>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut LocalUnchecked_Object;
    }
    rt::operator_new(size) as *mut LocalUnchecked_Object
}

#[inline]
pub unsafe fn __libcpp_allocate_SymbolVectorElem(
    __n: __element_count,
    __align: usize,
) -> *mut RegexParser_SymbolVectorElem {
    let size: usize = __n.wrapping_mul(size_of::<RegexParser_SymbolVectorElem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut RegexParser_SymbolVectorElem;
    }
    rt::operator_new(size) as *mut RegexParser_SymbolVectorElem
}

#[inline]
pub unsafe fn __libcpp_allocate_JoinableThread_ptr(__n: __element_count, __align: usize) -> *mut *mut JoinableThread {
    let size: usize = __n.wrapping_mul(size_of::<*mut JoinableThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut JoinableThread;
    }
    rt::operator_new(size) as *mut *mut JoinableThread
}

#[inline]
pub unsafe fn __libcpp_allocate_ContextId(__n: __element_count, __align: usize) -> *mut Recorder_ContextId {
    let size: usize = __n.wrapping_mul(size_of::<Recorder_ContextId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut Recorder_ContextId;
    }
    rt::operator_new(size) as *mut Recorder_ContextId
}

#[inline]
pub unsafe fn __libcpp_deallocate_ae53(
    __ptr: *mut DefineNamedOwnICInterceptorConfig,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DefineNamedOwnICInterceptorConfig>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DynamicScriptCompiledEvent(
    __ptr: *mut DynamicScriptCompiledEvent,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DynamicScriptCompiledEvent>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_PersistentScriptData(
    __ptr: *mut PersistentScriptData,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<PersistentScriptData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_const_RegisterThreadedTest_ptr(
    __ptr: *mut *const RegisterThreadedTest,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*const RegisterThreadedTest>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate___hash_node_isize_void_ptr(
    __ptr: *mut __hash_node_isize_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__hash_node_isize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_f70a(
    __ptr: *mut *mut __hash_node_base___hash_node_isize_void_ptr_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut __hash_node_base___hash_node_isize_void_ptr_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0f19(
    __ptr: *mut __shared_ptr_emplace_MetricsRecorder_fc58,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_MetricsRecorder_fc58>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_0c55(__ptr: *mut __shared_ptr_emplace_e341, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_e341>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cec7(
    __ptr: *mut __shared_ptr_emplace_DummyAllocator_319b,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_DummyAllocator_319b>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_e14f(
    __ptr: *mut __shared_ptr_emplace_NullptrAllocator_99a0,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_NullptrAllocator_99a0>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d2e5(
    __ptr: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_Resolver_allocator_Resolver>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_cb1c(
    __ptr: *mut __shared_ptr_emplace_usize_allocator_usize,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_emplace_usize_allocator_usize>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_4183(
    __ptr: *mut __shared_ptr_pointer_BackingStore_ptr_55d8,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_BackingStore_ptr_55d8>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_da97(__ptr: *mut __shared_ptr_pointer_20c1, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_20c1>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_795c(__ptr: *mut __shared_ptr_pointer_e4e3, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__shared_ptr_pointer_e4e3>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_d9fe(__ptr: *mut __tree_node_5fd7, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_5fd7>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_96e1(
    __ptr: *mut __tree_node___value_type_i32_usize_void_ptr,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node___value_type_i32_usize_void_ptr>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_552e(__ptr: *mut __tree_node_0b6a, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_0b6a>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_bab7(__ptr: *mut __tree_node_98ed, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<__tree_node_98ed>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_pair_u32_i32(__ptr: *mut pair_u32_i32, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<pair_u32_i32>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_MockTraceObject(
    __ptr: *mut unique_ptr_MockTraceObject,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_MockTraceObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_ApiTestFuzzer(
    __ptr: *mut unique_ptr_ApiTestFuzzer,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ApiTestFuzzer>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ScriptData(__ptr: *mut StackTrace_ScriptData, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<StackTrace_ScriptData>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ScriptIdAndContext(
    __ptr: *mut StackTrace_ScriptIdAndContext,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<StackTrace_ScriptIdAndContext>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_DirectHandleUnchecked_FixedArray(
    __ptr: *mut DirectHandleUnchecked_FixedArray,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<DirectHandleUnchecked_FixedArray>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_SymbolVectorElem(
    __ptr: *mut RegexParser_SymbolVectorElem,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<RegexParser_SymbolVectorElem>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_JoinableThread_ptr(
    __ptr: *mut *mut JoinableThread,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut JoinableThread>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ContextId(__ptr: *mut Recorder_ContextId, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<Recorder_ContextId>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
