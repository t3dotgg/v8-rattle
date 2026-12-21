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

use std::marker::PhantomData;
use std::ptr;
use crate::imports::__get_deleter;
use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_context::{BackupIncumbentScope, Context};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::include::v8_local_handle::Local;
use crate::include::v8_profiler::EmbedderGraphNode;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::hash_table::__hash_node;
use crate::lib::memory::{
    AllocationGuardCustomInSandboxAllocator, AllocationGuardDummyAllocator, AllocationGuardMetricsRecorder,
    AllocationGuardNullptrAllocator, AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver,
    AllocationGuardUsizeSharedPtrEmplace, SharedPtrEmplaceVtable, SharedPtrPointerBackingStore,
    SharedPtrPointerMockTaskRunnerMockTaskRunner, SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
    SharedPtrPointerVtableBackingStore, SharedPtrPointerVtableMockTaskRunnerMockTaskRunner,
    SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2, UniquePtrIsizeHashNode, UniquePtrWasmModuleDecoded,
    __shared_ptr_emplace, __shared_weak_count, allocator, allocator_traits, construct_at_with_value, default_delete,
    shared_ptr_shared_ptr_default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeNodeCcTest, TreeNodeCodeEventEntry, TreeNodeSymbolInfo, TreeNodeUsizeI32, __tree_node_destructor,
};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::pair;
use crate::src::profiler::cpu_profiler::{CpuProfiler, ProfilerEventsProcessor};
use crate::test_::cctest::test_profile_generator;
use crate::test_::cctest::cctest::{ApiTestFuzzer, InitializedHandleScopeImpl, TestPlatform};
use crate::test_::cctest::heap::heap_utils::MockTaskRunner;
use crate::test_::cctest::print_extension::PrintExtension;
use crate::test_::cctest::profiler_extension::ProfilerExtension;
use crate::test_::cctest::test_api::{
    CustomInSandboxAllocator, FunctionExtension, MetricsRecorder, MockPlatform, NativeFunctionExtension,
    TestWasmAbortStreamingAfterContextDisposalResolver,
};
use crate::test_::cctest::test_api_array_buffer::{DummyAllocator, NullptrAllocator};
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::SymbolVectorElem;
use crate::test_::cctest::test_heap_profiler::{EmbedderGraphBuilderGroup, RegularNode, RootNode, WeakData};
use crate::test_::cctest::test_lockers::{KangarooThread, LockIsolateAndCalculateFibSharedContextThread};
use crate::test_::cctest::test_profile_generator::{DiscardedSamplesDelegateImpl, MockPlatformMockTaskRunner};
use crate::test_::cctest::test_sampler_api::CodeEventEntry;
use crate::test_::cctest::test_trace_event::{MockTraceObject, MockTracingPlatform};
use rt::{Place as _, Ptr, Text as _};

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
    unsafe fn destroy(this: *mut AllocationGuardMetricsRecorder) { AllocationGuardMetricsRecorder::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardCustomInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardCustomInSandboxAllocator) {
        AllocationGuardCustomInSandboxAllocator::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardDummyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardDummyAllocator) { AllocationGuardDummyAllocator::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardNullptrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardNullptrAllocator) { AllocationGuardNullptrAllocator::destroy(&*this) }
}

impl rt::Destroy for AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver) {
        AllocationGuardTestWasmAbortStreamingAfterContextDisposalResolver::destroy(&*this)
    }
}

impl rt::Destroy for AllocationGuardUsizeSharedPtrEmplace {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardUsizeSharedPtrEmplace) {
        AllocationGuardUsizeSharedPtrEmplace::destroy(&*this)
    }
}

impl allocator_traits<allocator<TreeNodeCodeEventEntry>> {
    #[inline]
    pub unsafe fn construct_void(
        p1: allocator<TreeNodeCodeEventEntry>,
        __p: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>,
        __args: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>,
    ) {
        __construct_at_void_pair(__p, __args);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_dynamic_script_compiled_event(
    __location: Ptr<DynamicScriptCompiledEvent>,
    p1: Ptr<DynamicScriptCompiledEvent>,
) -> Ptr<DynamicScriptCompiledEvent> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_persistent_script_data(
    __location: Ptr<PersistentScriptData>,
    p1: Ptr<PersistentScriptData>,
) -> Ptr<PersistentScriptData> {
    __location.construct_move(p1);
    __location
}

#[inline]
pub unsafe fn construct_at_void(
    __location: Ptr<TreeNodeCodeEventEntry>,
    __na: allocator<TreeNodeCodeEventEntry>,
    __args: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>,
) -> Ptr<TreeNodeCodeEventEntry> {
    __location.construct_void(__na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_backup_incumbent_scope(
    __location: Ptr<BackupIncumbentScope>,
    backup_incumbent_context: Local<Context>,
) -> Ptr<BackupIncumbentScope> {
    __location.construct(backup_incumbent_context);
    __location
}

#[inline]
pub unsafe fn construct_at_try_catch(__location: Ptr<TryCatch>, isolate: Ptr<Isolate>) -> Ptr<TryCatch> {
    __location.construct(isolate);
    __location
}

#[inline]
pub unsafe fn __construct_at_dynamic_script_compiled_event(
    __location: Ptr<DynamicScriptCompiledEvent>,
    __args: Ptr<DynamicScriptCompiledEvent>,
) -> Ptr<DynamicScriptCompiledEvent> {
    construct_at_dynamic_script_compiled_event(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_persistent_script_data(
    __location: Ptr<PersistentScriptData>,
    __args: Ptr<PersistentScriptData>,
) -> Ptr<PersistentScriptData> {
    construct_at_persistent_script_data(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_void_value_type(
    __location: Ptr<TreeNodeCodeEventEntry>,
    __args: allocator<TreeNodeCodeEventEntry>,
    __args_2: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>,
) -> Ptr<TreeNodeCodeEventEntry> {
    construct_at_void(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_void_pair(
    __location: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>,
    __args: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>,
) -> Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>> {
    construct_at_with_value(__location, pair::<Ptr<rt::c_void>, CodeEventEntry>::from_pair(__args))
}

#[inline]
pub unsafe fn __construct_at_backup_incumbent_scope(
    __location: Ptr<BackupIncumbentScope>,
    __args: Local<Context>,
) -> Ptr<BackupIncumbentScope> {
    construct_at_backup_incumbent_scope(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_try_catch(__location: Ptr<TryCatch>, __args: Ptr<Isolate>) -> Ptr<TryCatch> {
    construct_at_try_catch(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_define_named_own_ic_interceptor_config(__loc: Ptr<DefineNamedOwnICInterceptorConfig>) {
    __loc.destroy();
}

#[inline]
pub unsafe fn __destroy_at_metrics_recorder(__loc: Ptr<MetricsRecorder>) { __loc.dyn_destroy(); }

#[inline]
pub unsafe fn __destroy_at_custom_in_sandbox_allocator(__loc: Ptr<CustomInSandboxAllocator>) { __loc.dyn_destroy(); }

#[inline]
pub unsafe fn __destroy_at_dummy_allocator(__loc: Ptr<DummyAllocator>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_dynamic_script_compiled_event(__loc: Ptr<DynamicScriptCompiledEvent>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_persistent_script_data(__loc: Ptr<PersistentScriptData>) { __loc.destroy(); }

#[inline]
pub unsafe fn __destroy_at_symbol_vector_elem(__loc: Ptr<SymbolVectorElem>) { __loc.destroy(); }

impl SharedPtrPointerBackingStore {
    #[inline]
    pub unsafe fn new_backing_store(
        __p: Ptr<BackingStore>,
        __d: default_delete<BackingStore>,
        __a: allocator<BackingStore>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_BACKING_STORE_VTABLE));
        this
    }
}

impl SharedPtrPointerMockTaskRunnerMockTaskRunner {
    #[inline]
    pub unsafe fn new_mock_task_runner(
        __p: Ptr<MockTaskRunner>,
        __d: shared_ptr_shared_ptr_default_delete<MockTaskRunner, MockTaskRunner>,
        __a: allocator<MockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_MOCK_TASK_RUNNER_VTABLE));
        this
    }
}

impl SharedPtrPointerMockTaskRunnerMockTaskRunner_2 {
    #[inline]
    pub unsafe fn new_mock_task_runner(
        __p: Ptr<MockPlatformMockTaskRunner>,
        __d: shared_ptr_shared_ptr_default_delete<MockPlatformMockTaskRunner, MockPlatformMockTaskRunner>,
        __a: allocator<MockPlatformMockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr: __p, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(SHARED_PTR_POINTER_MOCK_TASK_RUNNER_2_VTABLE));
        this
    }
}

unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable_destroy(p0: *mut SharedPtrPointerBackingStore) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable_delete(p0: *mut SharedPtrPointerBackingStore) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_backing_store_vtable___on_zero_shared(p0: *mut SharedPtrPointerBackingStore) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_BACKING_STORE_VTABLE: rt::Const<(rt::VTable<SharedPtrPointerVtableBackingStore>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrPointerVtableBackingStore {
            destroy: shared_ptr_pointer_backing_store_vtable_destroy,
            delete: shared_ptr_pointer_backing_store_vtable_delete,
            __on_zero_shared: shared_ptr_pointer_backing_store_vtable___on_zero_shared,
            __get_deleter: shared_ptr_pointer_backing_store_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_pointer_backing_store_vtable___on_zero_shared_weak,
            _of: PhantomData,
        },
    },));

unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_vtable_destroy(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_vtable_delete(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_MOCK_TASK_RUNNER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableMockTaskRunnerMockTaskRunner>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableMockTaskRunnerMockTaskRunner {
        destroy: shared_ptr_pointer_mock_task_runner_vtable_destroy,
        delete: shared_ptr_pointer_mock_task_runner_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_mock_task_runner_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_mock_task_runner_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_mock_task_runner_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_2_vtable_destroy(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_2_vtable_delete(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_pointer_mock_task_runner_2_vtable___on_zero_shared(
    p0: *mut SharedPtrPointerMockTaskRunnerMockTaskRunner_2,
) {
    (*p0).__on_zero_shared::<()>()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_POINTER_MOCK_TASK_RUNNER_2_VTABLE: rt::Const<(
    rt::VTable<SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrPointerVtableMockTaskRunnerMockTaskRunner_2 {
        destroy: shared_ptr_pointer_mock_task_runner_2_vtable_destroy,
        delete: shared_ptr_pointer_mock_task_runner_2_vtable_delete,
        __on_zero_shared: shared_ptr_pointer_mock_task_runner_2_vtable___on_zero_shared,
        __get_deleter: shared_ptr_pointer_mock_task_runner_2_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_pointer_mock_task_runner_2_vtable___on_zero_shared_weak,
        _of: PhantomData,
    },
},));

impl __shared_ptr_emplace<MetricsRecorder> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<MetricsRecorder>, __args: Ptr<Isolate>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_METRICS_RECORDER_VTABLE));
        allocator_traits::<allocator<MetricsRecorder>>::construct_with_arg::<_, Ptr<Ptr<Isolate>>, _, _, 0, 0, false>(
            allocator::<MetricsRecorder> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
        );
    }
}

impl __shared_ptr_emplace<CustomInSandboxAllocator> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<CustomInSandboxAllocator>, __args: Ptr<IsolateGroup>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_CUSTOM_IN_SANDBOX_ALLOCATOR_VTABLE));
        allocator_traits::<allocator<CustomInSandboxAllocator>>::construct_with_arg::<
            _,
            Ptr<IsolateGroup>,
            _,
            _,
            0,
            0,
            false,
        >(allocator::<CustomInSandboxAllocator> { _empty: 0, _of: PhantomData }, self.__get_elem(), __args);
    }
}

impl __shared_ptr_emplace<DummyAllocator> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<DummyAllocator>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_DUMMY_ALLOCATOR_VTABLE));
        allocator_traits::<allocator<DummyAllocator>>::construct::<DummyAllocator, allocator<DummyAllocator>>(
            allocator::<DummyAllocator> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<NullptrAllocator> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<NullptrAllocator>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_NULLPTR_ALLOCATOR_VTABLE));
        allocator_traits::<allocator<NullptrAllocator>>::construct::<NullptrAllocator, allocator<NullptrAllocator>>(
            allocator::<NullptrAllocator> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<TestWasmAbortStreamingAfterContextDisposalResolver>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr =
            Ptr::new(rt::table!(SHARED_PTR_EMPLACE_TEST_WASM_ABORT_STREAMING_AFTER_CONTEXT_DISPOSAL_RESOLVER_VTABLE));
        allocator_traits::<allocator<TestWasmAbortStreamingAfterContextDisposalResolver>>::construct::<
            TestWasmAbortStreamingAfterContextDisposalResolver,
            allocator<TestWasmAbortStreamingAfterContextDisposalResolver>,
        >(
            allocator::<TestWasmAbortStreamingAfterContextDisposalResolver> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

impl __shared_ptr_emplace<usize> {
    #[inline]
    pub unsafe fn construct(&self, __a: allocator<usize>) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_USIZE_VTABLE));
        allocator_traits::<allocator<usize>>::construct::<usize, allocator<usize>>(
            allocator::<usize> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable_destroy(
    p0: *mut __shared_ptr_emplace<MetricsRecorder>,
) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable_delete(p0: *mut __shared_ptr_emplace<MetricsRecorder>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_metrics_recorder_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<MetricsRecorder>,
) {
    (*p0).__on_zero_shared()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_METRICS_RECORDER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<MetricsRecorder>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable_delete(
    p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<CustomInSandboxAllocator>,
) {
    (*p0).__on_zero_shared()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_CUSTOM_IN_SANDBOX_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<CustomInSandboxAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedPtrEmplaceVtable::<CustomInSandboxAllocator> {
        destroy: shared_ptr_emplace_custom_in_sandbox_allocator_vtable_destroy,
        delete: shared_ptr_emplace_custom_in_sandbox_allocator_vtable_delete,
        __on_zero_shared: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared,
        __get_deleter: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___get_deleter,
        __on_zero_shared_weak: shared_ptr_emplace_custom_in_sandbox_allocator_vtable___on_zero_shared_weak,
    },
},));

unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable_destroy(p0: *mut __shared_ptr_emplace<DummyAllocator>) {
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable_delete(p0: *mut __shared_ptr_emplace<DummyAllocator>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_dummy_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<DummyAllocator>,
) {
    (*p0).__on_zero_shared()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_DUMMY_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<DummyAllocator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable_delete(
    p0: *mut __shared_ptr_emplace<NullptrAllocator>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_nullptr_allocator_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<NullptrAllocator>,
) {
    (*p0).__on_zero_shared_2()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_NULLPTR_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<NullptrAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
    (*p0).destroy()
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable_delete(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_test_wasm_abort_streaming_after_context_disposal_resolver_vtable___on_zero_shared(
    p0: *mut __shared_ptr_emplace<TestWasmAbortStreamingAfterContextDisposalResolver>,
) {
    (*p0).__on_zero_shared_2()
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
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_TEST_WASM_ABORT_STREAMING_AFTER_CONTEXT_DISPOSAL_RESOLVER_VTABLE: rt::Const<(
    rt::VTable<SharedPtrEmplaceVtable<TestWasmAbortStreamingAfterContextDisposalResolver>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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

unsafe extern "C" fn shared_ptr_emplace_usize_vtable_destroy(p0: *mut __shared_ptr_emplace<usize>) { (*p0).destroy() }
unsafe extern "C" fn shared_ptr_emplace_usize_vtable_delete(p0: *mut __shared_ptr_emplace<usize>) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<usize>) {
    (*p0).__on_zero_shared_2()
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<usize>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_usize_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<usize>) {
    (*p0).__on_zero_shared_weak()
}
pub static SHARED_PTR_EMPLACE_USIZE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedPtrEmplaceVtable::<usize> {
            destroy: shared_ptr_emplace_usize_vtable_destroy,
            delete: shared_ptr_emplace_usize_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_usize_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_usize_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_usize_vtable___on_zero_shared_weak,
        },
    },));

impl default_delete<EmbedderGraphBuilderGroup> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<EmbedderGraphBuilderGroup>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RegularNode> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RegularNode>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<RootNode> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<RootNode>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MockPlatform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MockPlatform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MockTraceObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MockTraceObject>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<MockTracingPlatform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MockTracingPlatform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ApiTestFuzzer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ApiTestFuzzer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<FunctionExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<FunctionExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<InitializedHandleScopeImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<InitializedHandleScopeImpl>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<NativeFunctionExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<NativeFunctionExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TestPlatform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TestPlatform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<WasmStreaming> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<WasmStreaming>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<PrintExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<PrintExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<ProfilerExtension> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ProfilerExtension>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MockTaskRunner> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MockTaskRunner>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<KangarooThread> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<KangarooThread>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<LockIsolateAndCalculateFibSharedContextThread> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<LockIsolateAndCalculateFibSharedContextThread>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<DiscardedSamplesDelegateImpl> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<DiscardedSamplesDelegateImpl>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<MockPlatformMockTaskRunner> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<MockPlatformMockTaskRunner>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<test_profile_generator::MockPlatform> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<test_profile_generator::MockPlatform>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>> {
    #[inline]
    pub unsafe fn from_unique_ptr_embedder_graph_builder_group(
        __u: Ptr<unique_ptr<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<EmbedderGraphNode>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_root_node(__u: Ptr<unique_ptr<RootNode, default_delete<RootNode>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<EmbedderGraphNode>::new(*__u.get_deleter());
        this
    }
}

impl rt::Destroy for unique_ptr<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>) {
        unique_ptr::<EmbedderGraphBuilderGroup, default_delete<EmbedderGraphBuilderGroup>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<RegularNode, default_delete<RegularNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RegularNode, default_delete<RegularNode>>) {
        unique_ptr::<RegularNode, default_delete<RegularNode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<RootNode, default_delete<RootNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RootNode, default_delete<RootNode>>) {
        unique_ptr::<RootNode, default_delete<RootNode>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MockPlatform, default_delete<MockPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockPlatform, default_delete<MockPlatform>>) {
        unique_ptr::<MockPlatform, default_delete<MockPlatform>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MockTraceObject, default_delete<MockTraceObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockTraceObject, default_delete<MockTraceObject>>) {
        unique_ptr::<MockTraceObject, default_delete<MockTraceObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>) {
        unique_ptr::<MockTracingPlatform, default_delete<MockTracingPlatform>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ApiTestFuzzer, default_delete<ApiTestFuzzer>>) {
        unique_ptr::<ApiTestFuzzer, default_delete<ApiTestFuzzer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<FunctionExtension, default_delete<FunctionExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionExtension, default_delete<FunctionExtension>>) {
        unique_ptr::<FunctionExtension, default_delete<FunctionExtension>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<NativeFunctionExtension, default_delete<NativeFunctionExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NativeFunctionExtension, default_delete<NativeFunctionExtension>>) {
        unique_ptr::<NativeFunctionExtension, default_delete<NativeFunctionExtension>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TestPlatform, default_delete<TestPlatform>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TestPlatform, default_delete<TestPlatform>>) {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<WeakData, default_delete<WeakData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WeakData, default_delete<WeakData>>) {
        unique_ptr::<WeakData, default_delete<WeakData>>::destroy_2(&*this)
    }
}

impl rt::Destroy for UniquePtrIsizeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIsizeHashNode) { UniquePtrIsizeHashNode::destroy(&*this) }
}

rt::leads!(UniquePtrIsizeHashNode => __hash_node<isize, isize>, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>,
    ) {
        <unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>>::destroy(
            &*this,
        )
    }
}

rt::leads!(unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>> => TreeNodeCodeEventEntry, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>>) {
        <unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>>>::destroy_3(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeUsizeI32, __tree_node_destructor<allocator<TreeNodeUsizeI32>>> => TreeNodeUsizeI32, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>) {
        <unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeCcTest, __tree_node_destructor<allocator<TreeNodeCcTest>>> => TreeNodeCcTest, |this| this.arrow());

impl rt::Destroy for unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>,
    ) {
        <unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>>>::destroy(&*this)
    }
}

rt::leads!(unique_ptr_2<TreeNodeSymbolInfo, __tree_node_destructor<allocator<TreeNodeSymbolInfo>>> => TreeNodeSymbolInfo, |this| this.arrow());

impl rt::Destroy for unique_ptr<WasmStreaming, default_delete<WasmStreaming>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WasmStreaming, default_delete<WasmStreaming>>) {
        unique_ptr::<WasmStreaming, default_delete<WasmStreaming>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<CpuProfiler, default_delete<CpuProfiler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CpuProfiler, default_delete<CpuProfiler>>) {
        unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<PrintExtension, default_delete<PrintExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrintExtension, default_delete<PrintExtension>>) {
        unique_ptr::<PrintExtension, default_delete<PrintExtension>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>) {
        unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<ProfilerExtension, default_delete<ProfilerExtension>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ProfilerExtension, default_delete<ProfilerExtension>>) {
        unique_ptr::<ProfilerExtension, default_delete<ProfilerExtension>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MockTaskRunner, default_delete<MockTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockTaskRunner, default_delete<MockTaskRunner>>) {
        unique_ptr::<MockTaskRunner, default_delete<MockTaskRunner>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for UniquePtrWasmModuleDecoded {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWasmModuleDecoded) {
        UniquePtrWasmModuleDecoded::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<KangarooThread, default_delete<KangarooThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<KangarooThread, default_delete<KangarooThread>>) {
        unique_ptr::<KangarooThread, default_delete<KangarooThread>>::destroy::<(), (), (), ()>(&*this)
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
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>,
    ) {
        unique_ptr::<DiscardedSamplesDelegateImpl, default_delete<DiscardedSamplesDelegateImpl>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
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
        unique_ptr::<test_profile_generator::MockPlatform, default_delete<test_profile_generator::MockPlatform>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<MockPlatformMockTaskRunner, default_delete<MockPlatformMockTaskRunner>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<MockPlatformMockTaskRunner, default_delete<MockPlatformMockTaskRunner>>) {
        unique_ptr::<MockPlatformMockTaskRunner, default_delete<MockPlatformMockTaskRunner>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

#[inline]
pub unsafe fn make_unique_with_7_args(
    __args: i8,
    __args_2: Ptr<string>,
    __args_3: Ptr<usize>,
    __args_4: Ptr<usize>,
    __args_5: Ptr<i32>,
    __args_6: Ptr<u32>,
    __args_7: Ptr<isize>,
) -> unique_ptr<MockTraceObject, default_delete<MockTraceObject>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<MockTraceObject>()).cast::<MockTraceObject>(),
        MockTraceObject::new(
            __args,
            Ptr::to(&mut rt::scoped(string::new_move(__args_2)).0),
            *__args_3,
            *__args_4,
            *__args_5,
            *__args_6 as i32,
            *__args_7,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_function_extension() -> unique_ptr<FunctionExtension, default_delete<FunctionExtension>> {
    let p = rt::operator_new(size_of::<FunctionExtension>()).cast::<FunctionExtension>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_native_function_extension(
    name: Ptr<i8>,
    source: Ptr<i8>,
    fun: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) -> unique_ptr<NativeFunctionExtension, default_delete<NativeFunctionExtension>> {
    let p = rt::operator_new(size_of::<NativeFunctionExtension>()).cast::<NativeFunctionExtension>();
    p.construct(name, source, fun);
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_print_extension() -> unique_ptr<PrintExtension, default_delete<PrintExtension>> {
    let p = rt::operator_new(size_of::<PrintExtension>()).cast::<PrintExtension>();
    p.construct();
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_profiler_extension() -> unique_ptr<ProfilerExtension, default_delete<ProfilerExtension>> {
    let p = rt::operator_new(size_of::<ProfilerExtension>()).cast::<ProfilerExtension>();
    p.construct();
    unique_ptr::with_ptr(p)
}
