// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/unique_ptr.h

use crate::imports::__get_deleter;
use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_context::{BackupIncumbentScope, Context};
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::EmbedderGraphNode;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    AllocationGuardCustomInSandboxAllocator, AllocationGuardDummyAllocator, AllocationGuardMetricsRecorder,
    AllocationGuardNullptrAllocator, AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver,
    AllocationGuardUsizeSharedPtrEmplaceAllocator, SharedPtrEmplaceVtable, SharedPtrEmplaceVtable_2,
    SharedPtrPointerBackingStore, SharedPtrPointerMockTaskRunnerMockTaskRunner,
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2, SharedPtrPointerVtableBackingStore,
    SharedPtrPointerVtableMockTaskRunnerMockTaskRunner, SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2,
    UniquePtrApiTestFuzzer, UniquePtrCpuProfiler, UniquePtrDiscardedSamplesDelegateImpl,
    UniquePtrEmbedderGraphBuilderGroup, UniquePtrEmbedderGraphNode, UniquePtrFunctionExtension,
    UniquePtrI32ValueTypeTreeNodeUsize, UniquePtrIsizeHashNode, UniquePtrKangarooThread, UniquePtrLineTick,
    UniquePtrLockIsolateAndCalculateFibSharedContextThread, UniquePtrMockPlatform, UniquePtrMockPlatform_2,
    UniquePtrMockTaskRunner_2, UniquePtrMockTaskRunner_3, UniquePtrMockTraceObject, UniquePtrMockTracingPlatform,
    UniquePtrNativeFunctionExtension, UniquePtrPrintExtension_2, UniquePtrProfilerEventsProcessor,
    UniquePtrProfilerExtension, UniquePtrRegularNode, UniquePtrRootNode, UniquePtrStringValueTypeTreeNodeCcTest,
    UniquePtrStringValueTypeTreeNodeSymbolInfo, UniquePtrTestPlatform, UniquePtrUsizeArrayUsize,
    UniquePtrVoidPtrValueTypeTreeNodeCodeEventEntry, UniquePtrWasmModuleDecoded, UniquePtrWasmStreaming,
    UniquePtrWeakData, __shared_weak_count, allocator, allocator_traits, default_delete,
    shared_ptr_shared_ptr_default_delete,
};
use crate::lib::string::basic_string;
use crate::lib::typeinfo::type_info;
use crate::test_::cctest::test_profile_generator;
use crate::test_::cctest::cctest::{ApiTestFuzzer, ApiTestFuzzerVtable, TestPlatform, TestPlatformVtable};
use crate::test_::cctest::heap::heap_utils::{MockTaskRunner, MockTaskRunnerVtable};
use crate::test_::cctest::print_extension::{PrintExtension, PrintExtensionVtable};
use crate::test_::cctest::profiler_extension::{ProfilerExtension, ProfilerExtensionVtable};
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, CustomInSandboxAllocatorVtable, FunctionExtension, FunctionExtensionVtable,
    MetricsRecorder, MetricsRecorderVtable, MockPlatform, MockPlatformVtable, NativeFunctionExtension,
    NativeFunctionExtensionVtable, TestWasmAbortStreamingAfterContextDisposalResolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_disasm_regex_helper::SymbolVectorElem;
use crate::test_::cctest::test_heap_profiler::{
    EmbedderGraphBuilderGroup, EmbedderGraphBuilderGroupVtable, RegularNode, RegularNodeVtable, RootNode,
    RootNodeVtable,
};
use crate::test_::cctest::test_lockers::{
    KangarooThread, KangarooThreadVtable, LockIsolateAndCalculateFibSharedContextThread,
    LockIsolateAndCalculateFibSharedContextThreadVtable,
};
use crate::test_::cctest::test_profile_generator::{
    DiscardedSamplesDelegateImpl, DiscardedSamplesDelegateImplVtable, MockPlatformMockTaskRunner,
    MockPlatformMockTaskRunnerVtable,
};
use crate::test_::cctest::test_trace_event::{MockTraceObject, MockTracingPlatform, MockTracingPlatformVtable};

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

impl rt::Destroy for AllocationGuardUsizeSharedPtrEmplaceAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardUsizeSharedPtrEmplaceAllocator) {
        AllocationGuardUsizeSharedPtrEmplaceAllocator::destroy(this)
    }
}

impl allocator_traits<allocator<SymbolVectorElem>> {
    #[inline]
    pub unsafe fn construct_string(
        p1: allocator<SymbolVectorElem>,
        __p: *mut SymbolVectorElem,
        __args: bool,
        __args_4: *const basic_string<i8>,
    ) {
        __construct_at_symbol_vector_elem(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<MetricsRecorder>> {
    #[inline]
    pub unsafe fn destroy_metrics_recorder(p1: allocator<MetricsRecorder>, __p: *mut MetricsRecorder) {
        __destroy_at_metrics_recorder(__p);
    }
}

impl allocator_traits<allocator<CustomInSandboxAllocator>> {
    #[inline]
    pub unsafe fn destroy_custom_in_sandbox_allocator(
        p1: allocator<CustomInSandboxAllocator>,
        __p: *mut CustomInSandboxAllocator,
    ) {
        __destroy_at_custom_in_sandbox_allocator(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_backup_incumbent_scope(
    __location: *mut BackupIncumbentScope,
    backup_incumbent_context: Local<Context>,
) -> *mut BackupIncumbentScope {
    BackupIncumbentScope::construct(__location, backup_incumbent_context);
    __location
}

#[inline]
pub unsafe fn construct_at_symbol_vector_elem(
    __location: *mut SymbolVectorElem,
    is_def: bool,
    symbol_name: *const basic_string<i8>,
) -> *mut SymbolVectorElem {
    SymbolVectorElem::construct(__location, is_def, symbol_name);
    __location
}

#[inline]
pub unsafe fn __construct_at_backup_incumbent_scope(
    __location: *mut BackupIncumbentScope,
    __args: Local<Context>,
) -> *mut BackupIncumbentScope {
    construct_at_backup_incumbent_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_symbol_vector_elem(
    __location: *mut SymbolVectorElem,
    __args: bool,
    __args_3: *const basic_string<i8>,
) -> *mut SymbolVectorElem {
    construct_at_symbol_vector_elem(__location, __args, __args_3)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_metrics_recorder(__loc: *mut MetricsRecorder) {
    ((**(__loc as *const *const MetricsRecorderVtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_custom_in_sandbox_allocator(__loc: *mut CustomInSandboxAllocator) {
    ((**(__loc as *const *const CustomInSandboxAllocatorVtable)).destroy)(__loc);
}

impl SharedPtrPointerBackingStore {
    #[inline]
    pub unsafe fn new(__p: *mut BackingStore, __d: default_delete<BackingStore>, __a: allocator<BackingStore>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const SHARED_PTR_POINTER_BACKING_STORE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl SharedPtrPointerMockTaskRunnerMockTaskRunner {
    #[inline]
    pub unsafe fn new(
        __p: *mut MockTaskRunner,
        __d: shared_ptr_shared_ptr_default_delete<MockTaskRunner, MockTaskRunner>,
        __a: allocator<MockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const SHARED_PTR_POINTER_MOCK_TASK_RUNNER_MOCK_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_mock_task_runner(this: *mut Self) {
        default_delete::<MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }
            .call_mock_task_runner((*this).__ptr);
    }
}

impl SharedPtrPointerMockTaskRunnerMockTaskRunner_2 {
    #[inline]
    pub unsafe fn new(
        __p: *mut MockPlatformMockTaskRunner,
        __d: shared_ptr_shared_ptr_default_delete<MockPlatformMockTaskRunner, MockPlatformMockTaskRunner>,
        __a: allocator<MockPlatformMockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const SHARED_PTR_POINTER_MOCK_TASK_RUNNER_MOCK_TASK_RUNNER_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared_mock_task_runner(this: *mut Self) {
        default_delete::<MockPlatformMockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }
            .call_mock_task_runner((*this).__ptr);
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
    SharedPtrPointerBackingStore::__on_zero_shared_7::<BackingStore>(p0)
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

unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable_destroy(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable_delete(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner::__on_zero_shared_mock_task_runner(p0)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable___get_deleter(
    p0: *const SharedPtrPointerMockTaskRunnerMockTaskRunner,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_MOCK_TASK_RUNNER_MOCK_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableMockTaskRunnerMockTaskRunner>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableMockTaskRunnerMockTaskRunner {
        destroy: shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable_destroy,
        delete: shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_mock_task_runner_mock_task_runner_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable_destroy(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2::destroy(p0)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable_delete(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2::__on_zero_shared_mock_task_runner(p0)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable___get_deleter(
    p0: *const SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    SharedPtrPointerMockTaskRunnerMockTaskRunner_2::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_POINTER_MOCK_TASK_RUNNER_MOCK_TASK_RUNNER_2_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2 {
        destroy: shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable_destroy,
        delete: shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_mock_task_runner_mock_task_runner_2_vtable___on_zero_shared_weak,
        _of: std::marker::PhantomData,
    },
},));

impl SharedPtrEmplaceVtable<MetricsRecorder> {
    #[inline]
    pub unsafe fn construct_metrics_recorder(this: *mut Self, __a: allocator<MetricsRecorder>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_METRICS_RECORDER_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<MetricsRecorder>>::construct_allocator_ref_6::<MetricsRecorder, *mut Isolate, false>(
            allocator::<MetricsRecorder> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_metrics_recorder(this: *mut Self) {
        allocator_traits::<allocator<MetricsRecorder>>::destroy_metrics_recorder(
            allocator::<MetricsRecorder> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<CustomInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct_custom_in_sandbox_allocator(
        this: *mut Self,
        __a: allocator<CustomInSandboxAllocator>,
        __args: *mut IsolateGroup,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_CUSTOM_IN_SANDBOX_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<CustomInSandboxAllocator>>::construct_allocator_ref_6::<
            CustomInSandboxAllocator,
            *mut IsolateGroup,
            false,
        >(
            allocator::<CustomInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_custom_in_sandbox_allocator(this: *mut Self) {
        allocator_traits::<allocator<CustomInSandboxAllocator>>::destroy_custom_in_sandbox_allocator(
            allocator::<CustomInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<DummyAllocator> {
    #[inline]
    pub unsafe fn construct_from_dummy_allocator(this: *mut Self, __a: allocator<DummyAllocator>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_DUMMY_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DummyAllocator>>::construct_allocator_ref(
            allocator::<DummyAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<NullptrAllocator> {
    #[inline]
    pub unsafe fn construct_from_nullptr_allocator(this: *mut Self, __a: allocator<NullptrAllocator>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_NULLPTR_ALLOCATOR_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<NullptrAllocator>>::construct_allocator_ref(
            allocator::<NullptrAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<TestWasmAbortStreamingAfterContextDisposalResolver> {
    #[inline]
    pub unsafe fn construct_from_test_wasm_abort_streaming_after_context_disposal_resolver(
        this: *mut Self,
        __a: allocator<TestWasmAbortStreamingAfterContextDisposalResolver>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const SHARED_PTR_EMPLACE_TEST_WASM_ABORT_STREAMING_AFTER_CONTEXT_DISPOSAL_RESOLVER_VTABLE.0.0.slots
                as *const rt::Table;
        allocator_traits::<allocator<TestWasmAbortStreamingAfterContextDisposalResolver>>::construct_allocator_ref(
            allocator::<TestWasmAbortStreamingAfterContextDisposalResolver> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
        );
    }
}

impl SharedPtrEmplaceVtable<usize> {
    #[inline]
    pub unsafe fn construct_from_usize_allocator(this: *mut Self, __a: allocator<usize>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_USIZE_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<usize>>::construct_ref_usize::<allocator<usize>>(
            allocator::<usize> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<MetricsRecorder>,
) {
    SharedPtrEmplaceVtable::<MetricsRecorder>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<MetricsRecorder>,
) {
    SharedPtrEmplaceVtable::<MetricsRecorder>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<MetricsRecorder>,
) {
    SharedPtrEmplaceVtable::<MetricsRecorder>::__on_zero_shared_metrics_recorder(p0)
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<MetricsRecorder>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<MetricsRecorder>,
) {
    SharedPtrEmplaceVtable::<MetricsRecorder>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_METRICS_RECORDER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<MetricsRecorder>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<MetricsRecorder> {
        destroy: shared_ptr_emplace_metrics_recorder_vtable_destroy,
        delete: shared_ptr_emplace_metrics_recorder_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_metrics_recorder_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<CustomInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<CustomInSandboxAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<CustomInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<CustomInSandboxAllocator>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<CustomInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<CustomInSandboxAllocator>::__on_zero_shared_custom_in_sandbox_allocator(p0)
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<CustomInSandboxAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<CustomInSandboxAllocator>,
) {
    SharedPtrEmplaceVtable::<CustomInSandboxAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_CUSTOM_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<CustomInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<CustomInSandboxAllocator> {
        destroy: shared_ptr_emplace_custom_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_custom_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<DummyAllocator>,
) {
    SharedPtrEmplaceVtable::<DummyAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable_delete(p0: *mut SharedPtrEmplaceVtable<DummyAllocator>) {
    SharedPtrEmplaceVtable::<DummyAllocator>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<DummyAllocator>,
) {
    SharedPtrEmplaceVtable::<DummyAllocator>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<DummyAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<DummyAllocator>,
) {
    SharedPtrEmplaceVtable::<DummyAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_DUMMY_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<DummyAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<DummyAllocator> {
        destroy: shared_ptr_emplace_dummy_allocator_vtable_destroy,
        delete: shared_ptr_emplace_dummy_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_dummy_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<NullptrAllocator>,
) {
    SharedPtrEmplaceVtable::<NullptrAllocator>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<NullptrAllocator>,
) {
    SharedPtrEmplaceVtable::<NullptrAllocator>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<NullptrAllocator>,
) {
    SharedPtrEmplaceVtable::<NullptrAllocator>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<NullptrAllocator>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<NullptrAllocator>,
) {
    SharedPtrEmplaceVtable::<NullptrAllocator>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_NULLPTR_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<NullptrAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<NullptrAllocator> {
        destroy: shared_ptr_emplace_nullptr_allocator_vtable_destroy,
        delete: shared_ptr_emplace_nullptr_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_nullptr_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable_destroy(
    p0: *mut SharedPtrEmplaceVtable<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    SharedPtrEmplaceVtable::<TestWasmAbortStreamingAfterContextDisposalResolver>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable_delete(
    p0: *mut SharedPtrEmplaceVtable<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    SharedPtrEmplaceVtable::<TestWasmAbortStreamingAfterContextDisposalResolver>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___on_zero_shared(
    p0: *mut SharedPtrEmplaceVtable<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    SharedPtrEmplaceVtable::<TestWasmAbortStreamingAfterContextDisposalResolver>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<TestWasmAbortStreamingAfterContextDisposalResolver>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    SharedPtrEmplaceVtable::<TestWasmAbortStreamingAfterContextDisposalResolver>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_TEST_WASM_ABORT_STREAMING_AFTER_CONTEXT_DISPOSAL_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable_2<TestWasmAbortStreamingAfterContextDisposalResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedPtrEmplaceVtable_2::<TestWasmAbortStreamingAfterContextDisposalResolver> {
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

unsafe extern "C" fn shared_ptr_emplace_usize_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<usize>) {
    SharedPtrEmplaceVtable::<usize>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable_delete(p0: *mut SharedPtrEmplaceVtable<usize>) {
    SharedPtrEmplaceVtable::<usize>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<usize>) {
    SharedPtrEmplaceVtable::<usize>::__on_zero_shared_2(p0)
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<usize>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___on_zero_shared_weak(p0: *mut SharedPtrEmplaceVtable<usize>) {
    SharedPtrEmplaceVtable::<usize>::__on_zero_shared_weak(p0)
}
pub static SHARED_PTR_EMPLACE_USIZE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedPtrEmplaceVtable_2::<usize> {
            destroy: shared_ptr_emplace_usize_vtable_destroy,
            delete: shared_ptr_emplace_usize_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_usize_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_usize_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_usize_vtable___on_zero_shared_weak,
        },
    },));

impl default_delete<EmbedderGraphBuilderGroup> {
    #[inline]
    pub unsafe fn call_embedder_graph_builder_group(self, __ptr: *mut EmbedderGraphBuilderGroup) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const EmbedderGraphBuilderGroupVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RegularNode> {
    #[inline]
    pub unsafe fn call_regular_node(self, __ptr: *mut RegularNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RegularNodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RootNode> {
    #[inline]
    pub unsafe fn call_root_node(self, __ptr: *mut RootNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RootNodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MockPlatform> {
    #[inline]
    pub unsafe fn call_mock_platform(self, __ptr: *mut MockPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockPlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MockTracingPlatform> {
    #[inline]
    pub unsafe fn call_mock_tracing_platform(self, __ptr: *mut MockTracingPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockTracingPlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ApiTestFuzzer> {
    #[inline]
    pub unsafe fn call_api_test_fuzzer(self, __ptr: *mut ApiTestFuzzer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ApiTestFuzzerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FunctionExtension> {
    #[inline]
    pub unsafe fn call_function_extension(self, __ptr: *mut FunctionExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NativeFunctionExtension> {
    #[inline]
    pub unsafe fn call_native_function_extension(self, __ptr: *mut NativeFunctionExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NativeFunctionExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TestPlatform> {
    #[inline]
    pub unsafe fn call_test_platform(self, __ptr: *mut TestPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TestPlatformVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PrintExtension> {
    #[inline]
    pub unsafe fn call_print_extension(self, __ptr: *mut PrintExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrintExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ProfilerExtension> {
    #[inline]
    pub unsafe fn call_profiler_extension(self, __ptr: *mut ProfilerExtension) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ProfilerExtensionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MockTaskRunner> {
    #[inline]
    pub unsafe fn call_mock_task_runner(self, __ptr: *mut MockTaskRunner) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockTaskRunnerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<KangarooThread> {
    #[inline]
    pub unsafe fn call_kangaroo_thread(self, __ptr: *mut KangarooThread) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const KangarooThreadVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LockIsolateAndCalculateFibSharedContextThread> {
    #[inline]
    pub unsafe fn call_lock_isolate_and_calculate_fib_shared_context_thread(
        self,
        __ptr: *mut LockIsolateAndCalculateFibSharedContextThread,
    ) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LockIsolateAndCalculateFibSharedContextThreadVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DiscardedSamplesDelegateImpl> {
    #[inline]
    pub unsafe fn call_discarded_samples_delegate_impl(self, __ptr: *mut DiscardedSamplesDelegateImpl) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DiscardedSamplesDelegateImplVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<MockPlatformMockTaskRunner> {
    #[inline]
    pub unsafe fn call_mock_task_runner(self, __ptr: *mut MockPlatformMockTaskRunner) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MockPlatformMockTaskRunnerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<test_profile_generator::MockPlatform> {
    #[inline]
    pub unsafe fn call_mock_platform(self, __ptr: *mut test_profile_generator::MockPlatform) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const test_profile_generator::MockPlatformVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrEmbedderGraphNode {
    #[inline]
    pub unsafe fn from_unique_ptr_embedder_graph_builder_group(__u: *mut UniquePtrEmbedderGraphBuilderGroup) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrEmbedderGraphBuilderGroup::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<EmbedderGraphNode>::new::<EmbedderGraphBuilderGroup>(
            *UniquePtrEmbedderGraphBuilderGroup::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_root_node(__u: *mut UniquePtrRootNode) -> Self {
        let this = Self { __ptr: &raw mut (*UniquePtrRootNode::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<EmbedderGraphNode>::new::<RootNode>(*UniquePtrRootNode::get_deleter(__u));
        this
    }
}

impl UniquePtrEmbedderGraphBuilderGroup {
    #[inline]
    pub unsafe fn reset_embedder_graph_builder_group(this: *mut Self, __p: *mut EmbedderGraphBuilderGroup) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<EmbedderGraphBuilderGroup> { _empty: 0, _of: std::marker::PhantomData }
                .call_embedder_graph_builder_group(tmp);
        }
    }
}

impl UniquePtrRegularNode {
    #[inline]
    pub unsafe fn reset_regular_node(this: *mut Self, __p: *mut RegularNode) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RegularNode> { _empty: 0, _of: std::marker::PhantomData }.call_regular_node(tmp);
        }
    }
}

impl UniquePtrRootNode {
    #[inline]
    pub unsafe fn reset_root_node(this: *mut Self, __p: *mut RootNode) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RootNode> { _empty: 0, _of: std::marker::PhantomData }.call_root_node(tmp);
        }
    }
}

impl UniquePtrMockPlatform {
    #[inline]
    pub unsafe fn reset_mock_platform(this: *mut Self, __p: *mut MockPlatform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MockPlatform> { _empty: 0, _of: std::marker::PhantomData }.call_mock_platform(tmp);
        }
    }
}

impl UniquePtrMockTracingPlatform {
    #[inline]
    pub unsafe fn reset_mock_tracing_platform(this: *mut Self, __p: *mut MockTracingPlatform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MockTracingPlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_mock_tracing_platform(tmp);
        }
    }
}

impl UniquePtrApiTestFuzzer {
    #[inline]
    pub unsafe fn reset_api_test_fuzzer(this: *mut Self, __p: *mut ApiTestFuzzer) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ApiTestFuzzer> { _empty: 0, _of: std::marker::PhantomData }.call_api_test_fuzzer(tmp);
        }
    }
}

impl UniquePtrFunctionExtension {
    #[inline]
    pub unsafe fn reset_function_extension(this: *mut Self, __p: *mut FunctionExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FunctionExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_function_extension(tmp);
        }
    }
}

impl UniquePtrNativeFunctionExtension {
    #[inline]
    pub unsafe fn reset_native_function_extension(this: *mut Self, __p: *mut NativeFunctionExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NativeFunctionExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_native_function_extension(tmp);
        }
    }
}

impl UniquePtrTestPlatform {
    #[inline]
    pub unsafe fn reset_test_platform(this: *mut Self, __p: *mut TestPlatform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TestPlatform> { _empty: 0, _of: std::marker::PhantomData }.call_test_platform(tmp);
        }
    }
}

impl UniquePtrPrintExtension_2 {
    #[inline]
    pub unsafe fn reset_print_extension(this: *mut Self, __p: *mut PrintExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PrintExtension> { _empty: 0, _of: std::marker::PhantomData }.call_print_extension(tmp);
        }
    }
}

impl UniquePtrProfilerExtension {
    #[inline]
    pub unsafe fn reset_profiler_extension(this: *mut Self, __p: *mut ProfilerExtension) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ProfilerExtension> { _empty: 0, _of: std::marker::PhantomData }
                .call_profiler_extension(tmp);
        }
    }
}

impl UniquePtrMockTaskRunner_2 {
    #[inline]
    pub unsafe fn reset_mock_task_runner(this: *mut Self, __p: *mut MockTaskRunner) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }.call_mock_task_runner(tmp);
        }
    }
}

impl UniquePtrKangarooThread {
    #[inline]
    pub unsafe fn reset_kangaroo_thread(this: *mut Self, __p: *mut KangarooThread) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<KangarooThread> { _empty: 0, _of: std::marker::PhantomData }.call_kangaroo_thread(tmp);
        }
    }
}

impl UniquePtrLockIsolateAndCalculateFibSharedContextThread {
    #[inline]
    pub unsafe fn reset_lock_isolate_and_calculate_fib_shared_context_thread(
        this: *mut Self,
        __p: *mut LockIsolateAndCalculateFibSharedContextThread,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LockIsolateAndCalculateFibSharedContextThread> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            .call_lock_isolate_and_calculate_fib_shared_context_thread(tmp);
        }
    }
}

impl UniquePtrDiscardedSamplesDelegateImpl {
    #[inline]
    pub unsafe fn reset_discarded_samples_delegate_impl(this: *mut Self, __p: *mut DiscardedSamplesDelegateImpl) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DiscardedSamplesDelegateImpl> { _empty: 0, _of: std::marker::PhantomData }
                .call_discarded_samples_delegate_impl(tmp);
        }
    }
}

impl UniquePtrMockPlatform_2 {
    #[inline]
    pub unsafe fn reset_mock_platform(this: *mut Self, __p: *mut test_profile_generator::MockPlatform) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<test_profile_generator::MockPlatform> { _empty: 0, _of: std::marker::PhantomData }
                .call_mock_platform(tmp);
        }
    }
}

impl UniquePtrMockTaskRunner_3 {
    #[inline]
    pub unsafe fn reset_mock_task_runner(this: *mut Self, __p: *mut MockPlatformMockTaskRunner) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MockPlatformMockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }
                .call_mock_task_runner(tmp);
        }
    }
}

impl rt::Destroy for UniquePtrEmbedderGraphBuilderGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrEmbedderGraphBuilderGroup) {
        UniquePtrEmbedderGraphBuilderGroup::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrRegularNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRegularNode) { UniquePtrRegularNode::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRootNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRootNode) { UniquePtrRootNode::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMockPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMockPlatform) { UniquePtrMockPlatform::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMockTraceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMockTraceObject) { UniquePtrMockTraceObject::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrMockTracingPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMockTracingPlatform) {
        UniquePtrMockTracingPlatform::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrApiTestFuzzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrApiTestFuzzer) { UniquePtrApiTestFuzzer::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrFunctionExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFunctionExtension) { UniquePtrFunctionExtension::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNativeFunctionExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNativeFunctionExtension) {
        UniquePtrNativeFunctionExtension::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTestPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTestPlatform) { UniquePtrTestPlatform::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWeakData {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWeakData) { UniquePtrWeakData::destroy_3(this) }
}

impl rt::Destroy for UniquePtrIsizeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizeHashNode) { UniquePtrIsizeHashNode::destroy::<()>(this) }
}

impl rt::Destroy for UniquePtrVoidPtrValueTypeTreeNodeCodeEventEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVoidPtrValueTypeTreeNodeCodeEventEntry) {
        UniquePtrVoidPtrValueTypeTreeNodeCodeEventEntry::destroy::<()>(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeUsize) {
        UniquePtrI32ValueTypeTreeNodeUsize::destroy_12(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeCcTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeCcTest) {
        UniquePtrStringValueTypeTreeNodeCcTest::destroy_20(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeSymbolInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeSymbolInfo) {
        UniquePtrStringValueTypeTreeNodeSymbolInfo::destroy_15(this)
    }
}

impl rt::Destroy for UniquePtrWasmStreaming {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmStreaming) { UniquePtrWasmStreaming::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrCpuProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCpuProfiler) { UniquePtrCpuProfiler::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrPrintExtension_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPrintExtension_2) { UniquePtrPrintExtension_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrProfilerEventsProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProfilerEventsProcessor) {
        UniquePtrProfilerEventsProcessor::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrProfilerExtension {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrProfilerExtension) { UniquePtrProfilerExtension::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMockTaskRunner_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMockTaskRunner_2) { UniquePtrMockTaskRunner_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrWasmModuleDecoded {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModuleDecoded) { UniquePtrWasmModuleDecoded::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrKangarooThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrKangarooThread) { UniquePtrKangarooThread::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrLockIsolateAndCalculateFibSharedContextThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLockIsolateAndCalculateFibSharedContextThread) {
        UniquePtrLockIsolateAndCalculateFibSharedContextThread::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDiscardedSamplesDelegateImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDiscardedSamplesDelegateImpl) {
        UniquePtrDiscardedSamplesDelegateImpl::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMockPlatform_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMockPlatform_2) { UniquePtrMockPlatform_2::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrMockTaskRunner_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMockTaskRunner_3) { UniquePtrMockTaskRunner_3::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrUsizeArrayUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeArrayUsize) { UniquePtrUsizeArrayUsize::destroy(this) }
}

impl rt::Destroy for UniquePtrLineTick {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLineTick) { UniquePtrLineTick::destroy(this) }
}

#[inline]
pub unsafe fn make_unique_i8(
    __args: i8,
    __args_2: *mut basic_string<i8>,
    __args_3: *mut usize,
    __args_4: *mut usize,
    __args_5: *mut i32,
    __args_6: *mut u32,
    __args_7: *mut isize,
) -> UniquePtrMockTraceObject {
    rt::temp!(t, basic_string<i8>);
    let p = rt::operator_new(size_of::<MockTraceObject>()) as *mut MockTraceObject;
    MockTraceObject::construct(
        p,
        __args,
        {
            <basic_string<i8>>::construct_move(t.p(), __args_2);
            t.live()
        },
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6 as i32,
        *__args_7,
    );
    UniquePtrMockTraceObject::with_p(p)
}

#[inline]
pub unsafe fn make_unique(
    name: *const i8,
    source: *const i8,
    fun: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) -> UniquePtrNativeFunctionExtension {
    let p = rt::operator_new(size_of::<NativeFunctionExtension>()) as *mut NativeFunctionExtension;
    NativeFunctionExtension::construct(p, name, source, fun);
    UniquePtrNativeFunctionExtension::with_p(p)
}
