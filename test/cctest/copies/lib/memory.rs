// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::imports::__get_deleter;
use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_context::{BackupIncumbentScope, Context};
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::{EmbedderGraphNode, LineTick};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::memory::{
    AllocationGuardCustomInSandboxAllocator, AllocationGuardDummyAllocator, AllocationGuardMetricsRecorder,
    AllocationGuardNullptrAllocator, AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver,
    AllocationGuardUsizeSharedPtrEmplace, SharedPtrEmplaceVtable, SharedPtrPointerBackingStore,
    SharedPtrPointerMockTaskRunnerMockTaskRunner, SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
    SharedPtrPointerVtableBackingStore, SharedPtrPointerVtableMockTaskRunnerMockTaskRunner,
    SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2, UniquePtrArray_2, UniquePtrIsizeHashNode,
    UniquePtrWasmModuleDecoded, __shared_ptr_emplace, __shared_weak_count, allocator, allocator_traits, default_delete,
    shared_ptr_shared_ptr_default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeNodeCcTest, TreeNodeCodeEventEntry, TreeNodeSymbolInfo, TreeNodeUsizeI32, __tree_node_destructor,
};
use crate::lib::typeinfo::type_info;
use crate::src::profiler::cpu_profiler::{CpuProfiler, ProfilerEventsProcessor};
use crate::test_::cctest::test_profile_generator;
use crate::test_::cctest::cctest::{ApiTestFuzzer, TestPlatform};
use crate::test_::cctest::heap::heap_utils::MockTaskRunner;
use crate::test_::cctest::print_extension::PrintExtension;
use crate::test_::cctest::profiler_extension::ProfilerExtension;
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, FunctionExtension, MetricsRecorder, MockPlatform, NativeFunctionExtension,
    TestWasmAbortStreamingAfterContextDisposalResolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_heap_profiler::{EmbedderGraphBuilderGroup, RegularNode, RootNode, WeakData};
use crate::test_::cctest::test_lockers::{KangarooThread, LockIsolateAndCalculateFibSharedContextThread};
use crate::test_::cctest::test_profile_generator::{DiscardedSamplesDelegateImpl, MockPlatformMockTaskRunner};
use crate::test_::cctest::test_trace_event::{MockTraceObject, MockTracingPlatform};

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for AllocationGuardMetricsRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardMetricsRecorder) { AllocationGuardMetricsRecorder::destroy(this) }
}

impl rt::Destroy for AllocationGuardCustomInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCustomInSandboxAllocator) {
        AllocationGuardCustomInSandboxAllocator::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardDummyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDummyAllocator) { AllocationGuardDummyAllocator::destroy(this) }
}

impl rt::Destroy for AllocationGuardNullptrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardNullptrAllocator) { AllocationGuardNullptrAllocator::destroy(this) }
}

impl rt::Destroy for AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver) {
        AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver::destroy(this)
    }
}

impl rt::Destroy for AllocationGuardUsizeSharedPtrEmplace {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardUsizeSharedPtrEmplace) {
        AllocationGuardUsizeSharedPtrEmplace::destroy(this)
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at(
    __location: *mut BackupIncumbentScope,
    backup_incumbent_context: Local<Context>,
) -> *mut BackupIncumbentScope {
    BackupIncumbentScope::construct(__location, backup_incumbent_context);
    __location
}

#[inline]
pub unsafe fn __construct_at(
    __location: *mut BackupIncumbentScope,
    __args: Local<Context>,
) -> *mut BackupIncumbentScope {
    construct_at(__location, __args)
}

impl SharedPtrPointerBackingStore {
    #[inline]
    pub unsafe fn new_backing_store(
        __p: *mut BackingStore,
        __d: default_delete<BackingStore>,
        __a: allocator<BackingStore>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_BACKING_STORE_VTABLE);
        this
    }
}

impl SharedPtrPointerMockTaskRunnerMockTaskRunner {
    #[inline]
    pub unsafe fn new_mock_task_runner(
        __p: *mut MockTaskRunner,
        __d: shared_ptr_shared_ptr_default_delete<MockTaskRunner, MockTaskRunner>,
        __a: allocator<MockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_MOCK_TASK_RUNNER_VTABLE);
        this
    }
}

impl SharedPtrPointerMockTaskRunnerMockTaskRunner_2 {
    #[inline]
    pub unsafe fn new_mock_task_runner(
        __p: *mut MockPlatformMockTaskRunner,
        __d: shared_ptr_shared_ptr_default_delete<MockPlatformMockTaskRunner, MockPlatformMockTaskRunner>,
        __a: allocator<MockPlatformMockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(SHARED_PTR_POINTER_MOCK_TASK_RUNNER_2_VTABLE);
        this
    }
}

unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable_destroy(p0: *mut SharedPtrPointerBackingStore) {
    SharedPtrPointerBackingStore::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable_delete(p0: *mut SharedPtrPointerBackingStore) {
    SharedPtrPointerBackingStore::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable___on_zero_shared(p0: *mut SharedPtrPointerBackingStore) {
    SharedPtrPointerBackingStore::__on_zero_shared_6::<BackingStore>(p0)
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable___get_deleter(
    p0: *const SharedPtrPointerBackingStore,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerBackingStore,
) {
    SharedPtrPointerBackingStore::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_BACKING_STORE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableBackingStore>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrPointerVtableBackingStore {
            destroy: shared_ptr_pointer_backing_store_vtable_destroy,
            delete: shared_ptr_pointer_backing_store_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_backing_store_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_backing_store_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_backing_store_vtable___on_zero_shared_weak,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_vtable_destroy(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_vtable_delete(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_vtable___get_deleter(
    p0: *const SharedPtrPointerMockTaskRunnerMockTaskRunner,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_MOCK_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableMockTaskRunnerMockTaskRunner>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableMockTaskRunnerMockTaskRunner {
        destroy: shared_ptr_pointer_mock_task_runner_vtable_destroy,
        delete: shared_ptr_pointer_mock_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_mock_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_mock_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_mock_task_runner_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_2_vtable_destroy(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_2_vtable_delete(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_2_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_2_vtable___get_deleter(
    p0: *const SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_2_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_MOCK_TASK_RUNNER_2_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2 {
        destroy: shared_ptr_pointer_mock_task_runner_2_vtable_destroy,
        delete: shared_ptr_pointer_mock_task_runner_2_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_mock_task_runner_2_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_mock_task_runner_2_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_mock_task_runner_2_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<MetricsRecorder> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<MetricsRecorder>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_METRICS_RECORDER_VTABLE);
        allocator_traits::<allocator<MetricsRecorder>>::construct::<
            MetricsRecorder,
            *mut Isolate,
            (),
            false,
            (),
            (),
            false,
        >(
            allocator::<MetricsRecorder> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args
        );
    }
}

impl __shared_ptr_emplace<CustomInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<CustomInSandboxAllocator>, __args: *mut IsolateGroup) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_CUSTOM_IN_SANDBOX_ALLOCATOR_VTABLE);
        allocator_traits::<allocator<CustomInSandboxAllocator>>::construct::<
            CustomInSandboxAllocator,
            *mut IsolateGroup,
            (),
            false,
            (),
            (),
            false,
        >(
            allocator::<CustomInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<DummyAllocator> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<DummyAllocator>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_DUMMY_ALLOCATOR_VTABLE);
        allocator_traits::<allocator<DummyAllocator>>::construct_allocator(
            allocator::<DummyAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<NullptrAllocator> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<NullptrAllocator>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_NULLPTR_ALLOCATOR_VTABLE);
        allocator_traits::<allocator<NullptrAllocator>>::construct_allocator(
            allocator::<NullptrAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<TestWasmAbortStreamingAfterContextDisposalResolver>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            rt::table!(SHARED_PTR_EMPLACE_TEST_WASM_ABORT_STREAMING_AFTER_CONTEXT_DISPOSAL_RESOLVER_VTABLE);
        allocator_traits::<allocator<TestWasmAbortStreamingAfterContextDisposalResolver>>::construct_allocator(
            allocator::<TestWasmAbortStreamingAfterContextDisposalResolver> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<usize>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_USIZE_VTABLE);
        allocator_traits::<allocator<usize>>::construct_usize::<allocator<usize>>(
            allocator::<usize> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable_destroy(
    p0: *mut __shared_ptr_emplace<MetricsRecorder>,
) {
    __shared_ptr_emplace::<MetricsRecorder>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable_delete(p0: *mut __shared_ptr_emplace<MetricsRecorder>) {
    __shared_ptr_emplace::<MetricsRecorder>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<MetricsRecorder>,
) {
    __shared_ptr_emplace::<MetricsRecorder>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<MetricsRecorder>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<MetricsRecorder>,
) {
    __shared_ptr_emplace::<MetricsRecorder>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_METRICS_RECORDER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<MetricsRecorder>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<MetricsRecorder> {
        destroy: shared_ptr_emplace_metrics_recorder_vtable_destroy,
        delete: shared_ptr_emplace_metrics_recorder_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_metrics_recorder_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable_destroy(
    p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator>,
) {
    __shared_ptr_emplace::<CustomInSandboxAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable_delete(
    p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator>,
) {
    __shared_ptr_emplace::<CustomInSandboxAllocator>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator>,
) {
    __shared_ptr_emplace::<CustomInSandboxAllocator>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<CustomInSandboxAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator>,
) {
    __shared_ptr_emplace::<CustomInSandboxAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CUSTOM_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<CustomInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<CustomInSandboxAllocator> {
        destroy: shared_ptr_emplace_custom_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_custom_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable_destroy(p0: *mut __shared_ptr_emplace<DummyAllocator>) {
    __shared_ptr_emplace::<DummyAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable_delete(p0: *mut __shared_ptr_emplace<DummyAllocator>) {
    __shared_ptr_emplace::<DummyAllocator>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DummyAllocator>,
) {
    __shared_ptr_emplace::<DummyAllocator>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<DummyAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<DummyAllocator>,
) {
    __shared_ptr_emplace::<DummyAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DUMMY_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<DummyAllocator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<DummyAllocator> {
            destroy: shared_ptr_emplace_dummy_allocator_vtable_destroy,
            delete: shared_ptr_emplace_dummy_allocator_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_dummy_allocator_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared_weak,
        },
    },));

unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable_destroy(
    p0: *mut __shared_ptr_emplace<NullptrAllocator>,
) {
    __shared_ptr_emplace::<NullptrAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable_delete(
    p0: *mut __shared_ptr_emplace<NullptrAllocator>,
) {
    __shared_ptr_emplace::<NullptrAllocator>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<NullptrAllocator>,
) {
    __shared_ptr_emplace::<NullptrAllocator>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<NullptrAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<NullptrAllocator>,
) {
    __shared_ptr_emplace::<NullptrAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_NULLPTR_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<NullptrAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<NullptrAllocator> {
        destroy: shared_ptr_emplace_nullptr_allocator_vtable_destroy,
        delete: shared_ptr_emplace_nullptr_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_nullptr_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable_destroy(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposalResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable_delete(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposalResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposalResolver>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___on_zero_shared_weak(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    __shared_ptr_emplace::<TestWasmAbortStreamingAfterContextDisposalResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_TEST_WASM_ABORT_STREAMING_AFTER_CONTEXT_DISPOSAL_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<TestWasmAbortStreamingAfterContextDisposalResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable::<TestWasmAbortStreamingAfterContextDisposalResolver> {
        destroy: shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable_destroy,
        delete: shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable_delete,
        __on_zero_shared:
            shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___on_zero_shared,
        __get_deleter:
            shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___get_deleter,
        __on_zero_shared_weak:
            shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_usize_vtable_destroy(p0: *mut __shared_ptr_emplace<usize>) {
    __shared_ptr_emplace::<usize>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable_delete(p0: *mut __shared_ptr_emplace<usize>) {
    __shared_ptr_emplace::<usize>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<usize>) {
    __shared_ptr_emplace::<usize>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<usize>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<usize>) {
    __shared_ptr_emplace::<usize>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_USIZE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable::<usize> {
            destroy: shared_ptr_emplace_usize_vtable_destroy,
            delete: shared_ptr_emplace_usize_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_usize_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_usize_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_usize_vtable___on_zero_shared_weak,
        },
    },));

impl unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>> {
    #[inline]
    pub unsafe fn from_unique_ptr_embedder_graph_builder_group(
        __u: *mut unique_ptr<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>::release(
                    __u,
                ))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<EmbedderGraphNode>::new::<EmbedderGraphBuilderGroup>(*unique_ptr::<
            EmbedderGraphBuilderGroup,
            default_delete<EmbedderGraphBuilderGroup>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_root_node(__u: *mut unique_ptr<RootNode, default_delete<RootNode>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<RootNode, default_delete<RootNode>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<EmbedderGraphNode>::new::<RootNode>(
            *unique_ptr::<RootNode, default_delete<RootNode>>::get_deleter(__u),
        );
        this
    }
}

impl rt::Destroy for unique_ptr<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>) {
        unique_ptr::<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RegularNode, default_delete<RegularNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RegularNode, default_delete<RegularNode>>) {
        unique_ptr::<RegularNode, default_delete<RegularNode>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<RootNode, default_delete<RootNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RootNode, default_delete<RootNode>>) {
        unique_ptr::<RootNode, default_delete<RootNode>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MockPlatform, default_delete<MockPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockPlatform, default_delete<MockPlatform>>) {
        unique_ptr::<MockPlatform, default_delete<MockPlatform>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MockTraceObject, default_delete<MockTraceObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockTraceObject, default_delete<MockTraceObject>>) {
        unique_ptr::<MockTraceObject, default_delete<MockTraceObject>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>) {
        unique_ptr::<MockTracingPlatform, default_delete<MockTracingPlatform>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>) {
        unique_ptr::<ApiTestFuzzer, default_delete<ApiTestFuzzer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FunctionExtension, default_delete<FunctionExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionExtension, default_delete<FunctionExtension>>) {
        unique_ptr::<FunctionExtension, default_delete<FunctionExtension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NativeFunctionExtension, default_delete<NativeFunctionExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NativeFunctionExtension, default_delete<NativeFunctionExtension>>) {
        unique_ptr::<NativeFunctionExtension, default_delete<NativeFunctionExtension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TestPlatform, default_delete<TestPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TestPlatform, default_delete<TestPlatform>>) {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WeakData, default_delete<WeakData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakData, default_delete<WeakData>>) {
        unique_ptr::<WeakData, default_delete<WeakData>>::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrIsizeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizeHashNode) { UniquePtrIsizeHashNode::destroy::<()>(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>,
    ) {
        <unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>>::destroy::<()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>>) {
        <unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>>>::destroy_3(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>) {
        <unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>>::destroy_5(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr<WasmStreaming, default_delete<WasmStreaming>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmStreaming, default_delete<WasmStreaming>>) {
        unique_ptr::<WasmStreaming, default_delete<WasmStreaming>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<CpuProfiler, default_delete<CpuProfiler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CpuProfiler, default_delete<CpuProfiler>>) {
        unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<PrintExtension, default_delete<PrintExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrintExtension, default_delete<PrintExtension>>) {
        unique_ptr::<PrintExtension, default_delete<PrintExtension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>) {
        unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ProfilerExtension, default_delete<ProfilerExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProfilerExtension, default_delete<ProfilerExtension>>) {
        unique_ptr::<ProfilerExtension, default_delete<ProfilerExtension>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MockTaskRunner, default_delete<MockTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockTaskRunner, default_delete<MockTaskRunner>>) {
        unique_ptr::<MockTaskRunner, default_delete<MockTaskRunner>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWasmModuleDecoded {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModuleDecoded) { UniquePtrWasmModuleDecoded::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for unique_ptr<KangarooThread, default_delete<KangarooThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<KangarooThread, default_delete<KangarooThread>>) {
        unique_ptr::<KangarooThread, default_delete<KangarooThread>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy
    for unique_ptr<
        LockIsolateAndCalculateFibSharedContextThread,
        default_delete<LockIsolateAndCalculateFibSharedContextThread>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            LockIsolateAndCalculateFibSharedContextThread,
            default_delete<LockIsolateAndCalculateFibSharedContextThread>,
        >,
    ) {
        unique_ptr::<
            LockIsolateAndCalculateFibSharedContextThread,
            default_delete<LockIsolateAndCalculateFibSharedContextThread>,
        >::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>,
    ) {
        unique_ptr::<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy
    for unique_ptr<test_profile_generator::MockPlatform, default_delete<test_profile_generator::MockPlatform>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            test_profile_generator::MockPlatform,
            default_delete<test_profile_generator::MockPlatform>,
        >,
    ) {
        unique_ptr::<test_profile_generator::MockPlatform, default_delete<test_profile_generator::MockPlatform>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<MockPlatformMockTaskRunner, default_delete<MockPlatformMockTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockPlatformMockTaskRunner, default_delete<MockPlatformMockTaskRunner>>) {
        unique_ptr::<MockPlatformMockTaskRunner, default_delete<MockPlatformMockTaskRunner>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for UniquePtrArray_2<[usize; 0], *mut usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[usize; 0], *mut usize>) {
        UniquePtrArray_2::<[usize; 0], *mut usize>::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArray_2<[LineTick; 0], *mut LineTick> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArray_2<[LineTick; 0], *mut LineTick>) {
        UniquePtrArray_2::<[LineTick; 0], *mut LineTick>::destroy(this)
    }
}

#[inline]
pub unsafe fn make_unique_i8(
    __args: i8,
    __args_2: *mut string,
    __args_3: *mut usize,
    __args_4: *mut usize,
    __args_5: *mut i32,
    __args_6: *mut u32,
    __args_7: *mut isize,
) -> unique_ptr<MockTraceObject, default_delete<MockTraceObject>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<MockTraceObject>()) as *mut MockTraceObject,
        MockTraceObject::new(
            __args,
            &mut rt::scoped(string::new_move(__args_2)).0,
            *__args_3,
            *__args_4,
            *__args_5,
            *__args_6 as i32,
            *__args_7,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique(
    name: *const i8,
    source: *const i8,
    fun: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) -> unique_ptr<NativeFunctionExtension, default_delete<NativeFunctionExtension>> {
    let p = rt::operator_new(size_of::<NativeFunctionExtension>()) as *mut NativeFunctionExtension;
    NativeFunctionExtension::construct(p, name, source, fun);
    unique_ptr::with_p(p)
}
