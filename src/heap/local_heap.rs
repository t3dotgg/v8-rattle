// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h, src/heap/local-heap.cc, src/heap/local-heap.h

use crate::include::v8_platform::ScopedBoostablePriority;
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalIgnoreLocalGCRequests, OptionalStackStartScope};
use crate::lib::vector::vector;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::{check, check_implies};
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::ClearRecordedSlots;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, ThreadKind};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::WaitUntilCompilationJobsDoneClosure;
use crate::src::copies::lib::memory::make_unique_marking_barrier;
use crate::src::execution::isolate::{DeinitClosure, Isolate};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::local_handles::LocalHandles;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::collection_barrier::AwaitCollectionBackgroundClosure;
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint, GCCallbacksInSafepointGCType, GCRootsProvider};
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::parked_scope::{
    ParkedJoinAll, ParkedJoinAllClosure, ParkedJoinClosure, ParkedMutexGuardClosure, ParkedMutexGuardIfClosure,
    ParkedScope, ParkedWaitClosure, ParkingThread,
};
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::{EnterGlobalSafepointScopeClosure, LockMutexClosure};
use crate::src::init::v8::V8;
use crate::src::interpreter::interpreter::ExecuteJobImplClosure;
use crate::src::maglev::maglev_concurrent_dispatcher::AwaitCompileJobsClosure;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray, TrustedWeakFixedArray,
    WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::RootVisitor;
use crate::src::parsing::parser::ParseOnBackgroundClosure;
use crate::src::runtime::runtime_test::RuntimeWaitUntilBlockedImplClosure;
use crate::src::snapshot::snapshot::SerializeDeserializeAndVerifyForTestingClosure;
use crate::src::wasm::wasm_objects::WasmDispatchTable;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::StartThreadForTaskAndJoinClosure;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{
    JoinAllWorkerAndIsolateThreadsClosure, MainClosure, QuitOnceClosure, WaitForAllWorkerAndIsolateThreadsClosure,
};
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::GetNextClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::isolate_unittest::IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure,
    ConcurrentBlackAllocationThreadRunClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_allocator_unittest::HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::{
    ConcurrentThreadRunClosure, SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapperClosure, SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
};
use rt::{Place as _, Ptr, Text as _};

/// LocalHeap is used by the GC to track all threads with heap access in order to
/// stop them before performing a collection. LocalHeaps can be either Parked or
/// Running and are in Parked mode when initialized.
///   Running: Thread is allowed to access the heap but needs to give the GC the
///            chance to run regularly by manually invoking Safepoint(). The
///            thread can be parked using ParkedScope.
///   Parked:  Heap access is not allowed, so the GC will not stop this thread
///            for a collection. Useful when threads do not need heap access for
///            some time or for blocking operations like locking a mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap {
    pub heap: Ptr<Heap>,
    pub is_main_thread: bool,
    pub state: AtomicThreadState,
    pub allocation_failed: bool,
    pub nested_parked_scopes: i32,
    pub saved_current_local_heap: Ptr<LocalHeap>,
    pub saved_current_isolate: Ptr<Isolate>,
    pub prev: Ptr<LocalHeap>,
    pub next: Ptr<LocalHeap>,
    pub handles: unique_ptr<LocalHandles, default_delete<LocalHandles>>,
    pub persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub marking_barrier: unique_ptr<MarkingBarrier, default_delete<MarkingBarrier>>,
    pub boostable_priority: unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub gc_epilogue_callbacks: GCCallbacksInSafepoint,
    pub roots_providers: SmallVector<Ptr<GCRootsProvider>, 4>,
    pub heap_allocator: HeapAllocator,
    pub saved_marking_barrier: Ptr<MarkingBarrier>,
    /// Stack information for the thread using this local heap.
    pub stack: Stack,
    pub stack_start_scope: OptionalStackStartScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapThreadState {
    pub raw_state: u8,
}

impl LocalHeapThreadState {
    #[inline]
    pub unsafe fn parked() -> Self { Self::new(BitField::<bool, 0, 1, u8>::MASK_BOOL) }

    #[inline]
    pub unsafe fn running() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn is_running(self) -> bool {
        !BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(self.raw_state)
    }

    #[inline]
    pub unsafe fn set_running(self) -> Self { Self::new(self.raw_state & !BitField::<bool, 0, 1, u8>::MASK_BOOL) }

    #[inline]
    pub unsafe fn is_parked(self) -> bool {
        BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(self.raw_state)
    }

    #[inline]
    pub unsafe fn set_parked(self) -> Self { Self::new(BitField::<bool, 0, 1, u8>::MASK_BOOL | self.raw_state) }

    #[inline]
    pub unsafe fn is_safepoint_requested(self) -> bool {
        BitField::<bool, 1, 1, u8>::decode::<{ BitField::<bool, 1, 1, u8>::MASK_BOOL }>(self.raw_state)
    }

    #[inline]
    pub unsafe fn is_collection_requested(self) -> bool {
        BitField::<bool, 2, 1, u8>::decode::<{ BitField::<bool, 2, 1, u8>::MASK_BOOL }>(self.raw_state)
    }

    #[inline]
    pub unsafe fn is_running_with_slow_path_flag(self) -> bool {
        self.is_running()
            && (self.raw_state as i32
                & (BitField::<bool, 1, 1, u8>::MASK_BOOL as i32 | BitField::<bool, 2, 1, u8>::MASK_BOOL as i32))
                != 0
    }

    #[inline]
    pub unsafe fn new(value: u8) -> Self { Self { raw_state: value } }

    #[inline]
    pub unsafe fn raw(self) -> u8 { self.raw_state }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicThreadState {
    pub raw_state: atomic<u8, __atomic_base<u8>>,
}

impl AtomicThreadState {
    #[inline]
    pub unsafe fn new(state: LocalHeapThreadState) -> Self { Self { raw_state: atomic::from_value(state.raw()) } }

    #[inline]
    pub unsafe fn compare_exchange_strong(
        &self,
        expected: Ptr<LocalHeapThreadState>,
        updated: LocalHeapThreadState,
    ) -> bool {
        self.raw_state.compare_exchange_strong(expected.raw_state.p(), updated.raw(), MEMORY_ORDER_SEQ_CST)
    }

    #[inline]
    pub unsafe fn compare_exchange_weak(
        &self,
        expected: Ptr<LocalHeapThreadState>,
        updated: LocalHeapThreadState,
    ) -> bool {
        self.raw_state.compare_exchange_weak(expected.raw_state.p(), updated.raw(), MEMORY_ORDER_SEQ_CST)
    }

    #[inline]
    pub unsafe fn set_parked(&self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(self.raw_state.fetch_or(BitField::<bool, 0, 1, u8>::MASK_BOOL, MEMORY_ORDER_SEQ_CST))
    }

    #[inline]
    pub unsafe fn set_safepoint_requested(&self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(self.raw_state.fetch_or(BitField::<bool, 1, 1, u8>::MASK_BOOL, MEMORY_ORDER_SEQ_CST))
    }

    #[inline]
    pub unsafe fn clear_safepoint_requested(&self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(
            self.raw_state.fetch_and(!BitField::<bool, 1, 1, u8>::MASK_BOOL, MEMORY_ORDER_SEQ_CST),
        )
    }

    #[inline]
    pub unsafe fn set_collection_requested(&self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(self.raw_state.fetch_or(BitField::<bool, 2, 1, u8>::MASK_BOOL, MEMORY_ORDER_SEQ_CST))
    }

    #[inline]
    pub unsafe fn clear_collection_requested(&self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(
            self.raw_state.fetch_and(!BitField::<bool, 2, 1, u8>::MASK_BOOL, MEMORY_ORDER_SEQ_CST),
        )
    }

    #[inline]
    pub unsafe fn load_relaxed(&self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(self.raw_state.load(MEMORY_ORDER_RELAXED))
    }
}

impl LocalHeap {
    /// Frequently invoked by local thread to check whether safepoint was requested
    /// from the main thread.
    #[inline]
    pub unsafe fn safepoint(&self) {
        // DCHECK(AllowSafepoints::is_allowed());
        let current = self.state.load_relaxed();
        if current.is_running_with_slow_path_flag() {
            self.safepoint_slow_path();
        }
    }

    #[inline]
    pub unsafe fn handles(&self) -> Ptr<LocalHandles> { self.handles.get() }

    #[inline]
    pub unsafe fn new_persistent_handle<T_2: Copy, T: Copy, U: Copy>(&self, object: T) -> U
    where
        PersistentHandles: NewHandle<T, U, T_2>,
    {
        if !self.persistent_handles.to_bool() {
            self.ensure_persistent_handles();
        }
        <PersistentHandles as NewHandle<T, U, T_2>>::new_handle(&self.persistent_handles, object)
    }

    #[inline]
    pub unsafe fn new_persistent_handle_object_direct_handle<T: Copy>(&self, object: DirectHandle<T>) -> Handle_2<T> {
        self.new_persistent_handle::<T, _, Handle_2<T>>(object.deref())
    }

    #[inline]
    pub unsafe fn new_persistent_handle_object<T: Copy>(&self, object: Handle_2<T>) -> Handle_2<T> {
        self.new_persistent_handle::<T, _, Handle_2<T>>(object.deref())
    }

    #[inline]
    pub unsafe fn new_persistent_maybe_handle<T: Copy>(&self, maybe_handle: MaybeHandle<T>) -> MaybeHandle<T> {
        let mut handle = <DirectHandle<T>>::new();
        if maybe_handle.to_handle_direct_handle(handle.p()) {
            return MaybeHandle::from_handle(self.new_persistent_handle_object_direct_handle(handle));
        }
        MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
    }

    /// Allocate an uninitialized object.
    pub unsafe fn allocate_raw_with<const MODE: u32>(
        &self,
        mut object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        object_size = object_size;
        self.heap_allocator.allocate_raw_with::<MODE>(object_size, type_, origin, alignment, hint)
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_parked_join_all_closure<T: Copy>(
        &self,
        callback: ParkedJoinAllClosure<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >,
    ) where
        ParkingThread:
            ParkedJoinAll<T, vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
    {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback<Callback: Copy>(&self, callback: Callback) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn park_and_execute_callback_run_closure<T: Copy>(&self, callback: ConcurrentThreadRunClosure<T>) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn execute_with_stack_marker<Callback: Copy>(&self, mut callback: Callback)
    where
        FunctionRef<unsafe fn(usize)>: New<Callback, Callback>,
    {
        if self.is_main_thread() {
            self.heap()
                .stack_mut()
                .set_marker_and_callback(FunctionRef::<unsafe fn(usize)>::new::<Callback, Callback>(callback.p()));
        } else {
            self.heap().stack_mut().set_marker_for_background_thread_and_callback(
                ThreadId::current().to_integer(),
                FunctionRef::<unsafe fn(usize)>::new::<Callback, Callback>(callback.p()),
            );
        }
    }

    /// Execute the callback while the local heap is parked. All threads must
    /// always park via these methods, not directly with `ParkedScope`.
    /// The callback must be a callable object, expecting either no parameters or a
    /// const ParkedScope&, which serves as a witness for parking. The first
    /// variant checks if we are on the main thread or not. Use the other two
    /// variants if this already known.
    #[inline(always)]
    pub unsafe fn execute_while_parked<Callback: Copy>(&self, callback: Callback)
    where
        FunctionRef<unsafe fn(usize)>: New<ExecuteWhileParkedClosure<Callback>, ExecuteWhileParkedClosure<Callback>>,
    {
        self.execute_with_stack_marker(ExecuteWhileParkedClosure::<Callback> { this_: self.p(), callback });
    }

    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked<Callback: Copy>(&self, callback: Callback)
    where
        FunctionRef<unsafe fn(usize)>:
            New<ExecuteMainThreadWhileParkedClosure<Callback>, ExecuteMainThreadWhileParkedClosure<Callback>>,
    {
        // DCHECK(is_main_thread());
        self.heap().stack_mut().set_marker_and_callback(FunctionRef::<unsafe fn(usize)>::new::<
            ExecuteMainThreadWhileParkedClosure<Callback>,
            ExecuteMainThreadWhileParkedClosure<Callback>,
        >(Ptr::to(
            &mut ExecuteMainThreadWhileParkedClosure::<Callback> { this_: self.p(), callback },
        )));
    }

    #[inline(always)]
    pub unsafe fn execute_background_thread_while_parked<Callback: Copy>(&self, callback: Callback)
    where
        FunctionRef<unsafe fn(usize)>: New<
                ExecuteBackgroundThreadWhileParkedClosure<Callback>,
                ExecuteBackgroundThreadWhileParkedClosure<Callback>,
            >,
    {
        // DCHECK(!is_main_thread());
        self.heap().stack_mut().set_marker_for_background_thread_and_callback(
            ThreadId::current().to_integer(),
            FunctionRef::<unsafe fn(usize)>::new::<
                ExecuteBackgroundThreadWhileParkedClosure<Callback>,
                ExecuteBackgroundThreadWhileParkedClosure<Callback>,
            >(Ptr::to(&mut ExecuteBackgroundThreadWhileParkedClosure::<Callback> {
                this_: self.p(),
                callback,
            })),
        );
    }

    #[inline]
    pub unsafe fn new_persistent_maybe_handle_shared_function_info(
        &self,
        maybe_handle: MaybeDirectHandle<SharedFunctionInfo>,
    ) -> MaybeHandle<SharedFunctionInfo> {
        let mut handle = <DirectHandle<SharedFunctionInfo>>::new();
        if maybe_handle.to_handle(handle.p()) {
            return MaybeHandle::from_handle(self.new_persistent_handle_object_direct_handle(handle));
        }
        MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
    }

    #[inline]
    pub unsafe fn is_retry_of_failed_allocation(&self) -> bool { self.allocation_failed }

    #[inline]
    pub unsafe fn set_retry_of_failed_allocation(&self, value: bool) { self.m().allocation_failed = value; }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

    #[inline]
    pub unsafe fn as_heap(&self) -> Ptr<Heap> { self.heap() }

    #[inline]
    pub unsafe fn marking_barrier(&self) -> Ptr<MarkingBarrier> { self.marking_barrier.get() }

    /// Fetches a pointer to the current LocalHeap from the TLS variable or returns
    /// nullptr if not set.
    #[inline(always)]
    pub unsafe fn try_get_current() -> Ptr<Self> {
        // Fetches a pointer to the current LocalHeap from the TLS variable or returns
        // nullptr if not set.
        *G_CURRENT_LOCAL_HEAP.p()
    }

    /// Fetches a pointer to the current LocalHeap from the TLS variable. DHECKs
    /// that LocalHeap is non-null.
    #[inline]
    pub unsafe fn current() -> Ptr<Self> {
        let local_heap = Self::try_get_current();
        rt::dcheck!(!local_heap.is_null());
        local_heap
    }

    #[inline]
    pub unsafe fn is_main_thread(&self) -> bool { self.is_main_thread }

    #[inline]
    pub unsafe fn is_main_thread_for(&self, heap: Ptr<Heap>) -> bool { self.is_main_thread() && self.heap == heap }

    #[inline]
    pub unsafe fn read_only_space(&self) -> Ptr<ReadOnlySpace> { self.heap.read_only_space() }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<HeapAllocator> { self.heap_allocator.p() }

    #[inline]
    pub unsafe fn park(&self) {
        // DCHECK(AllowSafepoints::is_allowed());
        // DCHECK(IsSafeForConservativeStackScanning());
        let mut expected = LocalHeapThreadState::running();
        if !self.state.compare_exchange_weak(expected.p(), LocalHeapThreadState::parked()) {
            self.park_slow_path();
        }
    }

    #[inline]
    pub unsafe fn unpark(&self) {
        // DCHECK(AllowSafepoints::is_allowed());
        let mut expected = LocalHeapThreadState::parked();
        if !self.state.compare_exchange_weak(expected.p(), LocalHeapThreadState::running()) {
            self.unpark_slow_path();
        }
    }
}

impl rt::Destroy for LocalHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalHeap) { LocalHeap::destroy(&*this) }
}

pub trait NewHandle<T, U, T_2>: Sized {
    unsafe fn new_handle(&self, obj: T) -> U;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCurrentLocalHeapScope {
    pub saved_local_heap: Ptr<LocalHeap>,
}

impl rt::Destroy for SetCurrentLocalHeapScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCurrentLocalHeapScope) { SetCurrentLocalHeapScope::destroy(&*this) }
}

impl LocalHeap {
    #[inline]
    pub unsafe fn api_private_symbol_table(&self) -> Tagged<RegisteredSymbolTable> {
        self.heap().api_private_symbol_table()
    }

    #[inline]
    pub unsafe fn api_symbol_table(&self) -> Tagged<RegisteredSymbolTable> { self.heap().api_symbol_table() }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(&self) -> Tagged<AccessorInfo> {
        self.heap().arguments_iterator_accessor()
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(&self) -> Tagged<PropertyCell> {
        self.heap().array_buffer_detaching_protector()
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(&self) -> Tagged<PropertyCell> {
        self.heap().array_buffer_mutable_protector()
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().array_from_async_array_like_on_fulfilled_shared_fun()
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().array_from_async_array_like_on_rejected_shared_fun()
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().array_from_async_iterable_on_fulfilled_shared_fun()
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().array_from_async_iterable_on_rejected_shared_fun()
    }

    #[inline]
    pub unsafe fn array_iterator_protector(&self) -> Tagged<PropertyCell> { self.heap().array_iterator_protector() }

    #[inline]
    pub unsafe fn array_length_accessor(&self) -> Tagged<AccessorInfo> { self.heap().array_length_accessor() }

    #[inline]
    pub unsafe fn array_species_protector(&self) -> Tagged<PropertyCell> { self.heap().array_species_protector() }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_disposable_stack_on_fulfilled_shared_fun()
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_disposable_stack_on_rejected_shared_fun()
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_dispose_from_sync_dispose_shared_fun()
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_from_sync_iterator_close_sync_and_rethrow_shared_fun()
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_function_await_reject_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_function_await_resolve_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_generator_await_reject_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_generator_await_resolve_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_generator_return_closed_reject_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_generator_return_closed_resolve_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_generator_return_resolve_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_generator_yield_with_await_resolve_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        &self,
    ) -> Tagged<SharedFunctionInfo> {
        self.heap().async_iterator_prototype_async_dispose_resolve_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().async_iterator_value_unwrap_shared_fun()
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(&self) -> Tagged<ArrayList> { self.heap().basic_block_profiling_data() }

    #[inline]
    pub unsafe fn bound_function_length_accessor(&self) -> Tagged<AccessorInfo> {
        self.heap().bound_function_length_accessor()
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(&self) -> Tagged<AccessorInfo> {
        self.heap().bound_function_name_accessor()
    }

    #[inline]
    pub unsafe fn builtins_constants_table(&self) -> Tagged<FixedArray> { self.heap().builtins_constants_table() }

    #[inline]
    pub unsafe fn cached_bigint_divisor(&self) -> TaggedObject { self.heap().cached_bigint_divisor() }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(&self) -> TaggedSmi {
        self.heap().construct_stub_create_deopt_pc_offset()
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(&self) -> TaggedSmi {
        self.heap().construct_stub_invoke_deopt_pc_offset()
    }

    #[inline]
    pub unsafe fn current_microtask(&self) -> TaggedHeapObject { self.heap().current_microtask() }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(&self) -> TaggedSmi {
        self.heap().deopt_pc_offset_after_adapt_shadow_stack()
    }

    #[inline]
    pub unsafe fn detached_contexts(&self) -> Tagged<WeakArrayList> { self.heap().detached_contexts() }

    #[inline]
    pub unsafe fn double_string_cache(&self) -> Tagged<DoubleStringCache> { self.heap().double_string_cache() }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(&self) -> Tagged<ProtectedFixedArray> {
        self.heap().empty_protected_fixed_array()
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(&self) -> Tagged<ProtectedWeakFixedArray> {
        self.heap().empty_protected_weak_fixed_array()
    }

    #[inline]
    pub unsafe fn empty_script(&self) -> Tagged<Script> { self.heap().empty_script() }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(&self) -> Tagged<TrustedByteArray> { self.heap().empty_trusted_byte_array() }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(&self) -> Tagged<TrustedFixedArray> {
        self.heap().empty_trusted_fixed_array()
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(&self) -> Tagged<TrustedWeakFixedArray> {
        self.heap().empty_trusted_weak_fixed_array()
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(&self) -> Tagged<WasmDispatchTable> {
        self.heap().empty_wasm_dispatch_table()
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(&self) -> Tagged<FunctionTemplateInfo> {
        self.heap().error_stack_getter_fun_template()
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(&self) -> Tagged<FunctionTemplateInfo> {
        self.heap().error_stack_setter_fun_template()
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(&self) -> TaggedObject {
        self.heap().feedback_vectors_for_profiling_tools()
    }

    #[inline]
    pub unsafe fn function_length_accessor(&self) -> Tagged<AccessorInfo> { self.heap().function_length_accessor() }

    #[inline]
    pub unsafe fn function_name_accessor(&self) -> Tagged<AccessorInfo> { self.heap().function_name_accessor() }

    #[inline]
    pub unsafe fn function_prototype_accessor(&self) -> Tagged<AccessorInfo> {
        self.heap().function_prototype_accessor()
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(&self) -> TaggedObject {
        self.heap().functions_marked_for_disabled_eager_inlining()
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(&self) -> TaggedObject {
        self.heap().functions_marked_for_manual_optimization()
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(&self) -> TaggedSmi {
        self.heap().interpreter_entry_return_pc_offset()
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(&self) -> Tagged<PropertyCell> {
        self.heap().is_concat_spreadable_protector()
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(&self) -> Tagged<ProtectedWeakFixedArray> { self.heap().js_to_wasm_wrappers() }

    #[inline]
    pub unsafe fn last_debugging_id(&self) -> TaggedSmi { self.heap().last_debugging_id() }

    #[inline]
    pub unsafe fn last_script_id(&self) -> TaggedSmi { self.heap().last_script_id() }

    #[inline]
    pub unsafe fn last_stack_trace_id(&self) -> TaggedSmi { self.heap().last_stack_trace_id() }

    #[inline]
    pub unsafe fn lazy_closure_accessor(&self) -> Tagged<AccessorInfo> { self.heap().lazy_closure_accessor() }

    #[inline]
    pub unsafe fn locals_block_list_cache(&self) -> TaggedHeapObject { self.heap().locals_block_list_cache() }

    #[inline]
    pub unsafe fn map_iterator_protector(&self) -> Tagged<PropertyCell> { self.heap().map_iterator_protector() }

    #[inline]
    pub unsafe fn materialized_objects(&self) -> Tagged<FixedArray> { self.heap().materialized_objects() }

    #[inline]
    pub unsafe fn mega_dom_protector(&self) -> Tagged<PropertyCell> { self.heap().mega_dom_protector() }

    #[inline]
    pub unsafe fn message_listeners(&self) -> Tagged<ArrayList> { self.heap().message_listeners() }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(&self) -> Tagged<AccessorInfo> {
        self.heap().module_namespace_property_accessor()
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(&self) -> TaggedObject { self.heap().next_cached_bigint_divisor() }

    #[inline]
    pub unsafe fn next_template_serial_number(&self) -> TaggedSmi { self.heap().next_template_serial_number() }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(&self) -> Tagged<PropertyCell> {
        self.heap().no_date_time_configuration_change_protector()
    }

    #[inline]
    pub unsafe fn no_elements_protector(&self) -> Tagged<PropertyCell> { self.heap().no_elements_protector() }

    #[inline]
    pub unsafe fn no_profiling_protector(&self) -> Tagged<PropertyCell> { self.heap().no_profiling_protector() }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(&self) -> Tagged<PropertyCell> {
        self.heap().no_undetectable_objects_protector()
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(&self) -> Tagged<PropertyCell> {
        self.heap().number_string_not_regexp_like_protector()
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_all_resolve_element_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_all_settled_reject_element_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_all_settled_resolve_element_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_any_reject_element_closure_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_capability_default_reject_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_capability_default_resolve_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_catch_finally_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_get_capabilities_executor_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_hook_protector(&self) -> Tagged<PropertyCell> { self.heap().promise_hook_protector() }

    #[inline]
    pub unsafe fn promise_resolve_protector(&self) -> Tagged<PropertyCell> { self.heap().promise_resolve_protector() }

    #[inline]
    pub unsafe fn promise_species_protector(&self) -> Tagged<PropertyCell> { self.heap().promise_species_protector() }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_then_finally_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_then_protector(&self) -> Tagged<PropertyCell> { self.heap().promise_then_protector() }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_thrower_finally_shared_fun()
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().promise_value_thunk_finally_shared_fun()
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(&self) -> Tagged<SharedFunctionInfo> { self.heap().proxy_revoke_shared_fun() }

    #[inline]
    pub unsafe fn public_symbol_table(&self) -> Tagged<RegisteredSymbolTable> { self.heap().public_symbol_table() }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(&self) -> Tagged<FixedArray> {
        self.heap().regexp_match_global_atom_cache()
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(&self) -> Tagged<FixedArray> { self.heap().regexp_multiple_cache() }

    #[inline]
    pub unsafe fn regexp_species_protector(&self) -> Tagged<PropertyCell> { self.heap().regexp_species_protector() }

    #[inline]
    pub unsafe fn regexp_split_cache(&self) -> Tagged<FixedArray> { self.heap().regexp_split_cache() }

    #[inline]
    pub unsafe fn script_list(&self) -> Tagged<WeakArrayList> { self.heap().script_list() }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(&self) -> Tagged<FixedArray> {
        self.heap().serialized_global_proxy_sizes()
    }

    #[inline]
    pub unsafe fn serialized_objects(&self) -> TaggedHeapObject { self.heap().serialized_objects() }

    #[inline]
    pub unsafe fn set_iterator_protector(&self) -> Tagged<PropertyCell> { self.heap().set_iterator_protector() }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().shadow_realm_import_value_fulfilled_shared_fun()
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(&self) -> Tagged<WeakArrayList> { self.heap().shared_wasm_memories() }

    #[inline]
    pub unsafe fn short_string_cache(&self) -> Tagged<FixedArray> { self.heap().short_string_cache() }

    #[inline]
    pub unsafe fn smi_string_cache(&self) -> Tagged<SmiStringCache> { self.heap().smi_string_cache() }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().source_text_module_execute_async_module_fulfilled_sfi()
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(&self) -> Tagged<SharedFunctionInfo> {
        self.heap().source_text_module_execute_async_module_rejected_sfi()
    }

    #[inline]
    pub unsafe fn string_iterator_protector(&self) -> Tagged<PropertyCell> { self.heap().string_iterator_protector() }

    #[inline]
    pub unsafe fn string_length_accessor(&self) -> Tagged<AccessorInfo> { self.heap().string_length_accessor() }

    #[inline]
    pub unsafe fn string_length_protector(&self) -> Tagged<PropertyCell> { self.heap().string_length_protector() }

    #[inline]
    pub unsafe fn string_split_cache(&self) -> Tagged<FixedArray> { self.heap().string_split_cache() }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(&self) -> Tagged<PropertyCell> {
        self.heap().string_wrapper_to_primitive_protector()
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(&self) -> Tagged<PropertyCell> {
        self.heap().typed_array_species_protector()
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(&self) -> Tagged<AccessorInfo> { self.heap().value_unavailable_accessor() }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(&self) -> Tagged<WeakFixedArray> { self.heap().wasm_canonical_rtts() }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(&self) -> Tagged<WeakFixedArray> {
        self.heap().wasm_shared_canonical_rtts()
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(&self) -> TaggedHeapObject { self.heap().weak_refs_keep_during_job() }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(&self) -> Tagged<AccessorInfo> {
        self.heap().wrapped_function_length_accessor()
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(&self) -> Tagged<AccessorInfo> {
        self.heap().wrapped_function_name_accessor()
    }

    /// Allocate an uninitialized object.
    #[inline]
    pub unsafe fn allocate_raw(
        &self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        self.heap_allocator.allocate_raw_allocation_type(size_in_bytes, type_, origin, alignment, hint)
    }

    /// Allocates an uninitialized object and crashes when object
    /// cannot be allocated.
    #[inline]
    pub unsafe fn allocate_raw_or_fail(
        &self,
        object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> usize {
        self.allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            object_size,
            type_,
            origin,
            alignment,
            hint,
        )
        .address()
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_wait_until_compilation_jobs_done_closure(
        &self,
        callback: WaitUntilCompilationJobsDoneClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_deinit_closure(&self, callback: DeinitClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_await_collection_background_closure(
        &self,
        callback: AwaitCollectionBackgroundClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_parked_join_closure(&self, callback: ParkedJoinClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_parked_mutex_guard_closure(&self, callback: ParkedMutexGuardClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_parked_mutex_guard_if_closure(&self, callback: ParkedMutexGuardIfClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_parked_wait_closure(&self, callback: ParkedWaitClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_lock_mutex_closure(&self, callback: LockMutexClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_enter_global_safepoint_scope_closure(
        &self,
        callback: EnterGlobalSafepointScopeClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_execute_job_impl_closure(&self, callback: ExecuteJobImplClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_await_compile_jobs_closure(&self, callback: AwaitCompileJobsClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_parse_on_background_closure(&self, callback: ParseOnBackgroundClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_runtime_wait_until_blocked_impl_closure(
        &self,
        callback: RuntimeWaitUntilBlockedImplClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_serialize_deserialize_and_verify_for_testing_closure(
        &self,
        callback: SerializeDeserializeAndVerifyForTestingClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }
}

rt::forward!(LocalHeap as ParkAndExecuteCallback<WaitUntilCompilationJobsDoneClosure>: park_and_execute_callback(&self, callback: WaitUntilCompilationJobsDoneClosure) = Self::park_and_execute_callback_wait_until_compilation_jobs_done_closure);
#[cfg(feature = "shell")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<QuitOnceClosure>: park_and_execute_callback(&self, callback: QuitOnceClosure) = Self::park_and_execute_callback_quit_once_closure);
#[cfg(feature = "shell")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<WaitForAllWorkerAndIsolateThreadsClosure>: park_and_execute_callback(&self, callback: WaitForAllWorkerAndIsolateThreadsClosure) = Self::park_and_execute_callback_wait_for_all_worker_and_isolate_threads_closure);
#[cfg(feature = "shell")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<JoinAllWorkerAndIsolateThreadsClosure>: park_and_execute_callback(&self, callback: JoinAllWorkerAndIsolateThreadsClosure) = Self::park_and_execute_callback_join_all_worker_and_isolate_threads_closure);
#[cfg(feature = "shell")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<MainClosure>: park_and_execute_callback(&self, callback: MainClosure) = Self::park_and_execute_callback_main_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<DeinitClosure>: park_and_execute_callback(&self, callback: DeinitClosure) = Self::park_and_execute_callback_deinit_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<AwaitCollectionBackgroundClosure>: park_and_execute_callback(&self, callback: AwaitCollectionBackgroundClosure) = Self::park_and_execute_callback_await_collection_background_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<ParkedJoinClosure>: park_and_execute_callback(&self, callback: ParkedJoinClosure) = Self::park_and_execute_callback_parked_join_closure);

impl<T: Copy>
    ParkAndExecuteCallback<
        ParkedJoinAllClosure<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
    > for LocalHeap
where
    ParkingThread:
        ParkedJoinAll<T, vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
{
    #[inline(always)]
    unsafe fn park_and_execute_callback(
        &self,
        callback: ParkedJoinAllClosure<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >,
    ) {
        LocalHeap::park_and_execute_callback_parked_join_all_closure::<T>(self, callback)
    }
}

rt::forward!(LocalHeap as ParkAndExecuteCallback<ParkedMutexGuardClosure>: park_and_execute_callback(&self, callback: ParkedMutexGuardClosure) = Self::park_and_execute_callback_parked_mutex_guard_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<ParkedMutexGuardIfClosure>: park_and_execute_callback(&self, callback: ParkedMutexGuardIfClosure) = Self::park_and_execute_callback_parked_mutex_guard_if_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<ParkedWaitClosure>: park_and_execute_callback(&self, callback: ParkedWaitClosure) = Self::park_and_execute_callback_parked_wait_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<LockMutexClosure>: park_and_execute_callback(&self, callback: LockMutexClosure) = Self::park_and_execute_callback_lock_mutex_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<EnterGlobalSafepointScopeClosure>: park_and_execute_callback(&self, callback: EnterGlobalSafepointScopeClosure) = Self::park_and_execute_callback_enter_global_safepoint_scope_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallbackExecuteJobImplClosure<ExecuteJobImplClosure>: park_and_execute_callback(&self, callback: ExecuteJobImplClosure) = Self::park_and_execute_callback_execute_job_impl_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<AwaitCompileJobsClosure>: park_and_execute_callback(&self, callback: AwaitCompileJobsClosure) = Self::park_and_execute_callback_await_compile_jobs_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallbackExecuteJobImplClosure<ParseOnBackgroundClosure>: park_and_execute_callback(&self, callback: ParseOnBackgroundClosure) = Self::park_and_execute_callback_parse_on_background_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<RuntimeWaitUntilBlockedImplClosure>: park_and_execute_callback(&self, callback: RuntimeWaitUntilBlockedImplClosure) = Self::park_and_execute_callback_runtime_wait_until_blocked_impl_closure);
rt::forward!(LocalHeap as ParkAndExecuteCallback<SerializeDeserializeAndVerifyForTestingClosure>: park_and_execute_callback(&self, callback: SerializeDeserializeAndVerifyForTestingClosure) = Self::park_and_execute_callback_serialize_deserialize_and_verify_for_testing_closure);
#[cfg(feature = "cctest")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<StartThreadForTaskAndJoinClosure>: park_and_execute_callback(&self, callback: StartThreadForTaskAndJoinClosure) = Self::park_and_execute_callback_start_thread_for_task_and_join_closure);
#[cfg(feature = "testing")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<GetNextClosure>: park_and_execute_callback(&self, callback: GetNextClosure) = Self::park_and_execute_callback_get_next_closure);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>: park_and_execute_callback(&self, callback: IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<ConcurrentBlackAllocationThreadRunClosure>: park_and_execute_callback(&self, callback: ConcurrentBlackAllocationThreadRunClosure) = Self::park_and_execute_callback_run_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure>: park_and_execute_callback(&self, callback: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>: park_and_execute_callback(&self, callback: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure) = Self::park_and_execute_callback::<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure>);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>: park_and_execute_callback(&self, callback: TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure) = Self::park_and_execute_callback::<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>: park_and_execute_callback(&self, callback: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2) = Self::park_and_execute_callback_test_body_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>: park_and_execute_callback(&self, callback: ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>: park_and_execute_callback(&self, callback: HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<LocalHandlesThreadRunClosure>: park_and_execute_callback(&self, callback: LocalHandlesThreadRunClosure) = Self::park_and_execute_callback_run_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<PersistentHandlesThreadRunClosure>: park_and_execute_callback(&self, callback: PersistentHandlesThreadRunClosure) = Self::park_and_execute_callback_run_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>: park_and_execute_callback(&self, callback: SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>: park_and_execute_callback(&self, callback: SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure>: park_and_execute_callback(&self, callback: SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>: park_and_execute_callback(&self, callback: SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_9);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>: park_and_execute_callback(&self, callback: SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_10);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>: park_and_execute_callback(&self, callback: SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_11);

#[cfg(feature = "unittests")]
impl<T: Copy> ParkAndExecuteCallback<ConcurrentThreadRunClosure<T>> for LocalHeap {
    #[inline(always)]
    unsafe fn park_and_execute_callback(&self, callback: ConcurrentThreadRunClosure<T>) {
        LocalHeap::park_and_execute_callback_run_closure::<T>(self, callback)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>: park_and_execute_callback(&self, callback: SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure>: park_and_execute_callback(&self, callback: SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure) = Self::park_and_execute_callback_test_body_closure_13);
#[cfg(feature = "unittests")]
rt::forward!(LocalHeap as ParkAndExecuteCallback<IsolateParkOnDisposeWrapperClosure>: park_and_execute_callback(&self, callback: IsolateParkOnDisposeWrapperClosure) = Self::park_and_execute_callback_isolate_park_on_dispose_wrapper_closure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteWhileParkedClosure<Callback> {
    pub this_: Ptr<LocalHeap>,
    pub callback: Callback,
}

impl<Callback: Copy> ExecuteWhileParkedClosure<Callback> {
    #[inline]
    pub unsafe fn call(&self)
    where
        LocalHeap: ParkAndExecuteCallback<Callback>,
    {
        <LocalHeap as ParkAndExecuteCallback<Callback>>::park_and_execute_callback(&self.this_, self.callback);
    }
}

pub trait ParkAndExecuteCallback<Callback>: Sized {
    unsafe fn park_and_execute_callback(&self, callback: Callback);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteMainThreadWhileParkedClosure<Callback> {
    pub this_: Ptr<LocalHeap>,
    pub callback: Callback,
}

impl<Callback: Copy> ExecuteMainThreadWhileParkedClosure<Callback> {
    #[inline]
    pub unsafe fn call(&self)
    where
        LocalHeap: ParkAndExecuteCallback<Callback>,
    {
        <LocalHeap as ParkAndExecuteCallback<Callback>>::park_and_execute_callback(&self.this_, self.callback);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteBackgroundThreadWhileParkedClosure<Callback> {
    pub this_: Ptr<LocalHeap>,
    pub callback: Callback,
}

impl<Callback: Copy> ExecuteBackgroundThreadWhileParkedClosure<Callback> {
    #[inline]
    pub unsafe fn call(&self)
    where
        LocalHeap: ParkAndExecuteCallbackExecuteJobImplClosure<Callback>,
    {
        <LocalHeap as ParkAndExecuteCallbackExecuteJobImplClosure<Callback>>::park_and_execute_callback(
            &self.this_,
            self.callback,
        );
    }
}

pub trait ParkAndExecuteCallbackExecuteJobImplClosure<Callback>: Sized {
    unsafe fn park_and_execute_callback(&self, callback: Callback);
}

impl SetCurrentLocalHeapScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self::from_local_heap(isolate.main_thread_local_heap()) }

    #[inline]
    pub unsafe fn from_local_heap(local_heap: Ptr<LocalHeap>) -> Self {
        let this = Self { saved_local_heap: LocalHeap::try_get_current() };
        rt::dcheck!(!local_heap.is_null());
        LocalHeap::set_current(local_heap);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalHeap::set_current(self.saved_local_heap); }
}

rt::thread_local! { pub static G_CURRENT_LOCAL_HEAP: Ptr<LocalHeap>; }

impl LocalHeap {
    pub unsafe fn set_current(local_heap: Ptr<Self>) { *G_CURRENT_LOCAL_HEAP.p().m() = local_heap; }

    #[cfg(not(feature = "libv8.so"))]
    /// The parameter `stack_start` is only used for stack-allocated instances,
    /// where `kind == ThreadKind::Background`.
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        kind: ThreadKind,
        mut persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        mut stack_start: StackSlot,
    ) {
        let _persistent_handles = rt::guard(persistent_handles.p());
        self.m().heap = heap;
        _ = PtrComprCageAccessScope::new(heap.isolate());
        self.m().is_main_thread = matches!(kind, ThreadKind::Main);
        self.m().state = AtomicThreadState::new(LocalHeapThreadState::parked());
        self.m().allocation_failed = false;
        self.m().nested_parked_scopes = 0;
        self.m().saved_current_local_heap = Ptr::null();
        self.m().saved_current_isolate = Ptr::null();
        self.m().prev = Ptr::null();
        self.m().next = Ptr::null();
        let p = rt::operator_new(size_of::<LocalHandles>()).cast::<LocalHandles>();
        p.construct();
        self.m().handles = unique_ptr::<LocalHandles, default_delete<LocalHandles>>::with_ptr(p);
        self.m().persistent_handles = unique_ptr::new_move(persistent_handles.p());
        self.m().marking_barrier = unique_ptr::<MarkingBarrier, default_delete<MarkingBarrier>>::new();
        self.m().boostable_priority =
            unique_ptr::<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>::new();
        self.m().gc_epilogue_callbacks = GCCallbacksInSafepoint::new();
        self.roots_providers.construct();
        self.heap_allocator.construct(self.p());
        self.m().saved_marking_barrier = Ptr::null();
        self.stack.construct();
        self.m().stack_start_scope = OptionalStackStartScope::new();
        // DCHECK_IMPLIES(!is_main_thread(), (v8_flags.concurrent_builtin_generation &&
        //     heap->isolate()->is_generating_embedded_builtins()) || heap->deserialization_complete());
        if !self.is_main_thread() {
            self.heap_allocator.setup();
            self.set_up_marking_barrier();
            self.boostable_priority.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(V8::get_current_platform().create_boostable_priority_scope()).0,
            ));
        }
        self.heap.safepoint().add_local_heap(self.p(), move || {
            if !self.is_main_thread() {
                self.m().saved_marking_barrier = WriteBarrier::set_for_thread(self.marking_barrier.get());
                if self.heap.incremental_marking().is_marking() {
                    self.marking_barrier.activate(
                        self.heap.incremental_marking().is_compacting(),
                        self.heap.incremental_marking().marking_mode(),
                    );
                }
                self.set_up_shared_marking();
            }
        });
        self.persistent_handles.to_bool();
        if !self.is_main_thread() {
            rt::dcheck!(Stack::is_on_stack(self.p().cast()));
            self.m().saved_current_local_heap = Self::try_get_current();
            // Set the stack start for the outermost background `LocalHeap` on this
            // thread. When `saved_current_local_heap->is_main_thread()` is true, a
            // parked main thread is constructing a background `LocalHeap` (whose
            // segment in `Stack::background_stacks` is separate from the main thread's
            // `Stack::current_segment`). For nested background `LocalHeap`s, keep the
            // outermost stack start because `Stack::background_stacks` only stores a
            // single segment per thread.
            if self.saved_current_local_heap.is_null() || self.saved_current_local_heap.is_main_thread() {
                self.stack_start_scope.emplace_with_arg_2::<Ptr<StackSlot>, StackSlot>(stack_start.p());
            }
            self.m().saved_current_isolate = Isolate::try_get_current();
            Isolate::set_current(self.heap.isolate());
            Self::set_current(self.p());
        }
        self.stack.set_scan_simulator_callback(Some(Isolate::iterate_registers_and_stack_of_simulator_plain));
    }

    pub unsafe fn destroy(&self) {
        // Park thread since removing the local heap could block.
        self.ensure_parked_before_destruction();
        self.heap.safepoint().remove_local_heap(self.p(), move || {
            self.free_linear_allocation_areas();
            if !self.is_main_thread() {
                self.marking_barrier.publish_if_needed();
                self.marking_barrier.publish_shared_if_needed();
                WriteBarrier::set_for_thread(self.saved_marking_barrier);
                // DCHECK_EQ(overwritten, marking_barrier.get());
            }
        });
        if !self.is_main_thread() {
            rt::dcheck!(Isolate::Current() == self.heap.isolate());
            Isolate::set_current(self.saved_current_isolate);
            rt::dcheck!(Self::current() == self.p());
            Self::set_current(self.saved_current_local_heap);
        }
        // DCHECK(gc_epilogue_callbacks.is_empty());
        self.stack_start_scope.destroy();
        self.stack.destroy();
        self.heap_allocator.destroy();
        self.roots_providers.destroy();
        self.gc_epilogue_callbacks.destroy();
        self.boostable_priority.destroy::<(), (), (), ()>();
        self.marking_barrier.destroy::<(), (), (), ()>();
        self.persistent_handles.destroy::<(), (), (), ()>();
        self.handles.destroy::<(), (), (), ()>();
    }

    /// Used to make SetupMainThread() available to unit tests.
    pub unsafe fn set_up_main_thread_for_testing(&self) {
        self.unpark();
        rt::dcheck!(self.is_main_thread());
        rt::dcheck!(self.is_running());
        self.heap_allocator.setup();
        self.set_up_marking_barrier();
        self.set_up_shared_marking();
    }

    /// Set up this LocalHeap as main thread.
    pub unsafe fn set_up_main_thread(&self) {
        rt::dcheck!(self.is_main_thread());
        rt::dcheck!(self.is_running());
        self.heap_allocator.setup();
        self.set_up_marking_barrier();
        self.set_up_shared_marking();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn boost_priority(&self) {
        if self.boostable_priority.to_bool() {
            self.boostable_priority.boost_priority();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn reset_priority(&self) {
        if self.boostable_priority.to_bool() {
            self.boostable_priority.arrow().reset();
        }
    }

    pub unsafe fn set_up_marking_barrier(&self) {
        // DCHECK_NULL(marking_barrier);
        self.marking_barrier
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_marking_barrier(self.p())).0));
    }

    pub unsafe fn set_up_shared_marking(&self) {
        let isolate = self.heap.isolate();
        if isolate.has_shared_space() && !isolate.is_shared_space_isolate() {
            if isolate.shared_space_isolate().heap_mut().incremental_marking().is_major_marking() {
                self.marking_barrier.activate_shared();
            }
        }
    }

    pub unsafe fn ensure_persistent_handles(&self) {
        if !self.persistent_handles.to_bool() {
            self.persistent_handles
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(self.heap.isolate().new_persistent_handles()).0));
        }
    }

    pub unsafe fn attach_persistent_handles(
        &self,
        mut persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    ) {
        let _persistent_handles = rt::guard(persistent_handles.p());
        // DCHECK_NULL(persistent_handles);
        self.persistent_handles.assign_move::<(), (), ()>(persistent_handles.p());
    }

    pub unsafe fn detach_persistent_handles(&self) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        self.persistent_handles.to_bool();
        unique_ptr::new_move(self.persistent_handles.p())
    }

    pub unsafe fn is_parked(&self) -> bool { self.state.load_relaxed().is_parked() }

    pub unsafe fn is_running(&self) -> bool { self.state.load_relaxed().is_running() }

    pub unsafe fn park_slow_path(&self) {
        loop {
            let mut current_state = LocalHeapThreadState::running();
            if self.state.compare_exchange_strong(current_state.p(), LocalHeapThreadState::parked()) {
                return;
            }
            // CAS above failed, so state is Running with some additional flag.
            rt::dcheck!(current_state.is_running());
            if self.is_main_thread() {
                rt::dcheck!(current_state.is_safepoint_requested() || current_state.is_collection_requested());
                if current_state.is_safepoint_requested() {
                    let old_state = self.state.set_parked();
                    self.heap.safepoint().notify_park();
                    if old_state.is_collection_requested() {
                        self.heap.collection_barrier.cancel_collection_and_resume_threads();
                    }
                    return;
                }
                if current_state.is_collection_requested() {
                    if !self.heap().ignore_local_gc_requests() {
                        self.heap.perform_requested_gc(self.p());
                        continue;
                    }
                    rt::dcheck!(!current_state.is_safepoint_requested());
                    if self.state.compare_exchange_strong(current_state.p(), current_state.set_parked()) {
                        self.heap.collection_barrier.cancel_collection_and_resume_threads();
                        return;
                    }
                }
            } else {
                rt::dcheck!(current_state.is_safepoint_requested());
                rt::dcheck!(!current_state.is_collection_requested());
                let old_state = self.state.set_parked();
                check!(old_state.is_running(), c"old_state.IsRunning()");
                check!(old_state.is_safepoint_requested(), c"old_state.IsSafepointRequested()");
                check!(!old_state.is_collection_requested(), c"!old_state.IsCollectionRequested()");
                self.heap.safepoint().notify_park();
                return;
            }
        }
    }

    pub unsafe fn unpark_slow_path(&self) {
        loop {
            let mut current_state = LocalHeapThreadState::parked();
            if self.state.compare_exchange_strong(current_state.p(), LocalHeapThreadState::running()) {
                return;
            }
            // CAS above failed, so state is Parked with some additional flag.
            rt::dcheck!(current_state.is_parked());
            if self.is_main_thread() {
                rt::dcheck!(current_state.is_safepoint_requested() || current_state.is_collection_requested());
                if current_state.is_safepoint_requested() {
                    self.sleep_in_unpark();
                    continue;
                }
                if current_state.is_collection_requested() {
                    rt::dcheck!(!current_state.is_safepoint_requested());
                    if !self.state.compare_exchange_strong(current_state.p(), current_state.set_running()) {
                        continue;
                    }
                    if !self.heap().ignore_local_gc_requests() {
                        self.heap.perform_requested_gc(self.p());
                    }
                    return;
                }
            } else {
                rt::dcheck!(current_state.is_safepoint_requested());
                rt::dcheck!(!current_state.is_collection_requested());
                self.sleep_in_unpark();
            }
        }
    }

    pub unsafe fn sleep_in_unpark(&self) {
        let mut scope_id = ScopeId::MC_INCREMENTAL;
        let mut thread_kind = ThreadKind::Main;
        if self.is_main_thread() {
            scope_id = ScopeId::UNPARK;
            thread_kind = ThreadKind::Main;
        } else {
            scope_id = ScopeId::BACKGROUND_UNPARK;
            thread_kind = ThreadKind::Background;
        }
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), scope_id, thread_kind));
        self.heap.safepoint().wait_in_unpark();
    }

    // DCHECK_IMPLIES(!is_main_thread(), is_parked());
    pub unsafe fn ensure_parked_before_destruction(&self) {}

    pub unsafe fn safepoint_slow_path(&self) {
        let current_state = self.state.load_relaxed();
        rt::dcheck!(current_state.is_running());
        if self.is_main_thread() {
            rt::dcheck!(current_state.is_safepoint_requested() || current_state.is_collection_requested());
            if current_state.is_safepoint_requested() {
                self.sleep_in_safepoint();
            }
            if current_state.is_collection_requested() {
                self.heap.perform_requested_gc(self.p());
            }
        } else {
            rt::dcheck!(current_state.is_safepoint_requested());
            rt::dcheck!(!current_state.is_collection_requested());
            self.sleep_in_safepoint();
        }
    }

    pub unsafe fn sleep_in_safepoint(&self) {
        let mut scope_id = ScopeId::MC_INCREMENTAL;
        let mut thread_kind = ThreadKind::Main;
        if self.is_main_thread() {
            scope_id = ScopeId::SAFEPOINT;
            thread_kind = ThreadKind::Main;
        } else {
            scope_id = ScopeId::BACKGROUND_SAFEPOINT;
            thread_kind = ThreadKind::Background;
        }
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), scope_id, thread_kind));
        self.execute_with_stack_marker(SleepInSafepointClosure { this_: self.p() });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SleepInSafepointClosure {
    pub this_: Ptr<LocalHeap>,
}

impl SleepInSafepointClosure {
    #[inline]
    pub unsafe fn call(&self) {
        // Parking the running thread here is an optimization. We do not need to
        // wake this thread up to reach the next safepoint.
        let old_state = self.this_.state.set_parked();
        check!(old_state.is_running(), c"old_state.IsRunning()");
        check!(old_state.is_safepoint_requested(), c"old_state.IsSafepointRequested()");
        check_implies!(
            old_state.is_collection_requested(),
            self.this_.is_main_thread(),
            c"old_state.IsCollectionRequested() implies is_main_thread()"
        );
        self.this_.heap.safepoint().wait_in_safepoint();
        rt::scoped!(OptionalIgnoreLocalGCRequests, ignore_gc_requests = OptionalIgnoreLocalGCRequests::new());
        if self.this_.is_main_thread() {
            ignore_gc_requests.emplace_with_arg_2::<Ptr<Heap>, Ptr<Heap>>(Ptr::to(&mut self.this_.heap()));
        }
        self.this_.unpark();
    }
}

impl LocalHeap {
    /// Give up all LABs. Used for e.g. full GCs.
    pub unsafe fn free_linear_allocation_areas(&self) { self.heap_allocator.free_linear_allocation_areas(); }

    /// Make all LABs iterable.
    pub unsafe fn make_linear_allocation_areas_iterable(&self) {
        self.heap_allocator.make_linear_allocation_areas_iterable();
    }

    /// Mark/Unmark all LABs except for new and shared space. Use for black
    /// allocation.
    pub unsafe fn mark_linear_allocation_areas_black(&self) {
        self.heap_allocator.mark_linear_allocation_areas_black();
    }

    /// Mark/Unmark linear allocation areas in shared heap black. Used for black
    /// allocation.
    pub unsafe fn mark_shared_linear_allocation_areas_black(&self) {
        if !self.heap_allocator.shared_space_allocator().is_null() {
            self.heap_allocator.shared_space_allocator().mark_linear_allocation_area_black();
        }
    }

    /// Free all LABs and reset free-lists except for the new and shared space.
    /// Used on black allocation.
    pub unsafe fn free_linear_allocation_areas_and_reset_free_lists(&self) {
        self.heap_allocator.free_linear_allocation_areas_and_reset_free_lists();
    }

    pub unsafe fn free_shared_linear_allocation_areas_and_reset_free_lists(&self) {
        if !self.heap_allocator.shared_space_allocator().is_null() {
            self.heap_allocator.shared_space_allocator().free_linear_allocation_area_and_reset_free_list();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Adds a callback that is invoked with the given |data| after each GC.
    /// The callback is invoked on the main thread before any background thread
    /// resumes. The callback must not allocate or make any other calls that
    /// can trigger GC.
    pub unsafe fn add_gc_epilogue_callback(
        &self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        rt::dcheck!(self.is_running());
        self.gc_epilogue_callbacks.add(callback, data, gc_type);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_gc_epilogue_callback(
        &self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(self.is_running());
        self.gc_epilogue_callbacks.remove(callback, data);
    }

    pub unsafe fn iterate(&self, visitor: Ptr<RootVisitor>) {
        self.handles.iterate(visitor);
        for provider in rt::values(self.roots_providers.begin_mut(), self.roots_providers.end_mut()) {
            provider.iterate(visitor);
        }
    }

    pub unsafe fn invoke_gc_epilogue_callbacks_in_safepoint(&self, gc_type: GCCallbacksInSafepointGCType) {
        self.gc_epilogue_callbacks.invoke(gc_type);
    }

    pub unsafe fn notify_object_size_change(
        &self,
        object: TaggedHeapObject,
        old_size: i32,
        new_size: i32,
        clear_recorded_slots: ClearRecordedSlots,
    ) {
        self.heap().notify_object_size_change(object, old_size, new_size, clear_recorded_slots);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/local_heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
