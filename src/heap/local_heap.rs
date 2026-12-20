// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h, src/heap/local-heap.cc, src/heap/local-heap.h

use crate::include::cppgc::common::StackStartScope;
use crate::include::v8_platform::{Platform, ScopedBoostablePriorityVtable};
use crate::lib::atomic::{AtomicBaseTrue, AtomicBaseWaitState, AtomicU8, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST};
use crate::lib::memory::{
    UniquePtrLocalHandles, UniquePtrMarkingBarrier, UniquePtrPersistentHandles, UniquePtrScopedBoostablePriority,
    make_unique_5,
};
use crate::lib::optional::{OptionalMoveBaseIgnoreLocalGCRequests, OptionalMoveBaseStackStartScope, optional_2};
use crate::opaque::ClearRecordedSlotsTag;
use crate::src::base::bit_field::{BitFieldBool0U8, BitFieldBool1U8, BitFieldBool2U8};
use crate::src::base::logging::{check, check_implies};
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, ThreadKind};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::d8::d8::Call;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::local_handles::LocalHandles;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::{NewHandle, PersistentHandles};
use crate::src::heap::heap;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base::stack::{
    SetMarkerAndCallback, SetMarkerAndCallback_2, SetMarkerForBackgroundThreadAndCallback,
    SetMarkerForBackgroundThreadAndCallback_2, Stack,
};
use crate::src::heap::collection_barrier::CollectionBarrier;
use crate::src::heap::gc_callbacks::{
    GCCallbacksInSafepoint, GCCallbacksInSafepointGCType, GCRootsProvider, GCRootsProviderVtable,
};
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::{
    ApiPrivateSymbolTable, ApiSymbolTable, ArgumentsIteratorAccessor, ArrayBufferDetachingProtector,
    ArrayBufferMutableProtector, ArrayFromAsyncArrayLikeOnFulfilledSharedFun,
    ArrayFromAsyncArrayLikeOnRejectedSharedFun, ArrayFromAsyncIterableOnFulfilledSharedFun,
    ArrayFromAsyncIterableOnRejectedSharedFun, ArrayIteratorProtector, ArrayLengthAccessor, ArraySpeciesProtector,
    AsyncDisposableStackOnFulfilledSharedFun, AsyncDisposableStackOnRejectedSharedFun,
    AsyncDisposeFromSyncDisposeSharedFun, AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
    AsyncFunctionAwaitRejectClosureSharedFun, AsyncFunctionAwaitResolveClosureSharedFun,
    AsyncGeneratorAwaitRejectClosureSharedFun, AsyncGeneratorAwaitResolveClosureSharedFun,
    AsyncGeneratorReturnClosedRejectClosureSharedFun, AsyncGeneratorReturnClosedResolveClosureSharedFun,
    AsyncGeneratorReturnResolveClosureSharedFun, AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
    AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun, AsyncIteratorValueUnwrapSharedFun,
    BasicBlockProfilingData, BoundFunctionLengthAccessor, BoundFunctionNameAccessor, BuiltinsConstantsTable,
    CachedBigintDivisor, ConstructStubCreateDeoptPcOffset, ConstructStubInvokeDeoptPcOffset, CurrentMicrotask,
    DeoptPcOffsetAfterAdaptShadowStack, DetachedContexts, EmptyProtectedFixedArray, EmptyProtectedWeakFixedArray,
    EmptyScript, EmptyTrustedByteArray, EmptyTrustedFixedArray, EmptyTrustedWeakFixedArray, EmptyWasmDispatchTable,
    ErrorStackGetterFunTemplate, ErrorStackSetterFunTemplate, FeedbackVectorsForProfilingTools, FunctionLengthAccessor,
    FunctionNameAccessor, FunctionPrototypeAccessor, FunctionsMarkedForDisabledEagerInlining,
    FunctionsMarkedForManualOptimization, Heap, IgnoreLocalGCRequests, InterpreterEntryReturnPcOffset,
    IsConcatSpreadableProtector, JsToWasmWrappers, LastDebuggingId, LastScriptId, LastStackTraceId,
    LazyClosureAccessor, LocalsBlockListCache, MapIteratorProtector, MaterializedObjects, MegaDomProtector,
    MessageListeners, ModuleNamespacePropertyAccessor, NextCachedBigintDivisor, NextTemplateSerialNumber,
    NoDateTimeConfigurationChangeProtector, NoElementsProtector, NoProfilingProtector, NoUndetectableObjectsProtector,
    NumberStringNotRegexpLikeProtector, PromiseAllResolveElementClosureSharedFun,
    PromiseAllSettledRejectElementClosureSharedFun, PromiseAllSettledResolveElementClosureSharedFun,
    PromiseAnyRejectElementClosureSharedFun, PromiseCapabilityDefaultRejectSharedFun,
    PromiseCapabilityDefaultResolveSharedFun, PromiseCatchFinallySharedFun, PromiseGetCapabilitiesExecutorSharedFun,
    PromiseHookProtector, PromiseResolveProtector, PromiseSpeciesProtector, PromiseThenFinallySharedFun,
    PromiseThenProtector, PromiseThrowerFinallySharedFun, PromiseValueThunkFinallySharedFun, ProxyRevokeSharedFun,
    PublicSymbolTable, RegexpMatchGlobalAtomCache, RegexpMultipleCache, RegexpSpeciesProtector, RegexpSplitCache,
    ScriptList, SerializedGlobalProxySizes, SerializedObjects, SetIteratorProtector,
    ShadowRealmImportValueFulfilledSharedFun, SharedWasmMemories, SourceTextModuleExecuteAsyncModuleFulfilledSfi,
    SourceTextModuleExecuteAsyncModuleRejectedSfi, StringIteratorProtector, StringLengthAccessor,
    StringLengthProtector, StringSplitCache, StringWrapperToPrimitiveProtector, TypedArraySpeciesProtector,
    ValueUnavailableAccessor, WasmCanonicalRtts, WasmSharedCanonicalRtts, WeakRefsKeepDuringJob,
    WrappedFunctionLengthAccessor, WrappedFunctionNameAccessor,
};
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::parked_scope::ParkedScope;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::IsolateSafepoint;
use crate::src::init::v8::V8;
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
use crate::src::wasm::wasm_objects::WasmDispatchTable;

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
    pub heap: *mut Heap,
    pub is_main_thread: bool,
    pub state: AtomicThreadState,
    pub allocation_failed: bool,
    pub nested_parked_scopes: i32,
    pub saved_current_local_heap: *mut LocalHeap,
    pub saved_current_isolate: *mut Isolate,
    pub prev: *mut LocalHeap,
    pub next: *mut LocalHeap,
    pub handles: UniquePtrLocalHandles,
    pub persistent_handles: UniquePtrPersistentHandles,
    pub marking_barrier: UniquePtrMarkingBarrier,
    pub boostable_priority: UniquePtrScopedBoostablePriority,
    pub gc_epilogue_callbacks: GCCallbacksInSafepoint,
    pub roots_providers: SmallVector<*mut GCRootsProvider, 4>,
    pub heap_allocator: HeapAllocator,
    pub saved_marking_barrier: *mut MarkingBarrier,
    /// Stack information for the thread using this local heap.
    pub stack: Stack,
    pub stack_start_scope: optional_2<StackStartScope, OptionalMoveBaseStackStartScope>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapThreadState {
    pub raw_state: u8,
}

impl LocalHeapThreadState {
    #[inline]
    pub unsafe fn parked() -> Self { Self::new(BitFieldBool0U8::MASK_BOOL) }

    #[inline]
    pub unsafe fn running() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn is_running(self) -> bool {
        !BitFieldBool0U8::decode_u8::<{ BitFieldBool0U8::MASK_BOOL }>(self.raw_state)
    }

    #[inline]
    pub unsafe fn set_running(self) -> Self { Self::new(self.raw_state & !BitFieldBool0U8::MASK_BOOL) }

    #[inline]
    pub unsafe fn is_parked(self) -> bool {
        BitFieldBool0U8::decode_u8::<{ BitFieldBool0U8::MASK_BOOL }>(self.raw_state)
    }

    #[inline]
    pub unsafe fn set_parked(self) -> Self { Self::new(BitFieldBool0U8::MASK_BOOL | self.raw_state) }

    #[inline]
    pub unsafe fn is_safepoint_requested(self) -> bool {
        BitFieldBool1U8::decode_u8::<{ BitFieldBool1U8::MASK_BOOL }>(self.raw_state)
    }

    #[inline]
    pub unsafe fn is_collection_requested(self) -> bool {
        BitFieldBool2U8::decode_u8::<{ BitFieldBool2U8::MASK_BOOL }>(self.raw_state)
    }

    #[inline]
    pub unsafe fn is_running_with_slow_path_flag(self) -> bool {
        self.is_running()
            && (self.raw_state as i32 & (BitFieldBool1U8::MASK_BOOL as i32 | BitFieldBool2U8::MASK_BOOL as i32)) != 0
    }

    #[inline]
    pub unsafe fn new(value: u8) -> Self { Self { raw_state: value } }

    #[inline]
    pub unsafe fn raw(self) -> u8 { self.raw_state }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicThreadState {
    pub raw_state: AtomicU8,
}

impl AtomicThreadState {
    #[inline]
    pub unsafe fn new(state: LocalHeapThreadState) -> Self { Self { raw_state: AtomicU8::from_d(state.raw()) } }

    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        expected: *mut LocalHeapThreadState,
        updated: LocalHeapThreadState,
    ) -> bool {
        AtomicBaseWaitState::compare_exchange_strong(
            &raw mut (*this).raw_state.base.base,
            &raw mut (*expected).raw_state,
            updated.raw(),
            MEMORY_ORDER_SEQ_CST,
        )
    }

    #[inline]
    pub unsafe fn compare_exchange_weak(
        this: *mut Self,
        expected: *mut LocalHeapThreadState,
        updated: LocalHeapThreadState,
    ) -> bool {
        AtomicBaseWaitState::compare_exchange_weak(
            &raw mut (*this).raw_state.base.base,
            &raw mut (*expected).raw_state,
            updated.raw(),
            MEMORY_ORDER_SEQ_CST,
        )
    }

    #[inline]
    pub unsafe fn set_parked(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::<u8>::fetch_or(
            &raw mut (*this).raw_state.base,
            BitFieldBool0U8::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn set_safepoint_requested(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::<u8>::fetch_or(
            &raw mut (*this).raw_state.base,
            BitFieldBool1U8::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn clear_safepoint_requested(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::<u8>::fetch_and(
            &raw mut (*this).raw_state.base,
            !BitFieldBool1U8::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn set_collection_requested(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::<u8>::fetch_or(
            &raw mut (*this).raw_state.base,
            BitFieldBool2U8::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn clear_collection_requested(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::<u8>::fetch_and(
            &raw mut (*this).raw_state.base,
            !BitFieldBool2U8::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn load_relaxed(this: *const Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseWaitState::load(
            &raw const (*this).raw_state.base.base,
            MEMORY_ORDER_RELAXED,
        ))
    }
}

impl LocalHeap {
    /// Frequently invoked by local thread to check whether safepoint was requested
    /// from the main thread.
    #[inline]
    pub unsafe fn safepoint(this: *mut Self) {
        let current = AtomicThreadState::load_relaxed(&raw const (*this).state);
        if current.is_running_with_slow_path_flag() {
            Self::safepoint_slow_path(this);
        }
    }

    #[inline]
    pub unsafe fn handles(this: *mut Self) -> *mut LocalHandles { (*this).handles.get() }

    #[inline]
    pub unsafe fn new_persistent_handle<T: Copy, T_2: Copy>(this: *mut Self, object: T) -> Handle<T_2>
    where
        PersistentHandles: NewHandle<T, T_2>,
    {
        if !(*this).persistent_handles.to_bool() {
            Self::ensure_persistent_handles(this);
        }
        <PersistentHandles as NewHandle<T, T_2>>::new_handle((*this).persistent_handles.arrow(), object)
    }

    #[inline]
    pub unsafe fn new_persistent_handle_object_direct_handle<T: Copy>(
        this: *mut Self,
        object: DirectHandle<T>,
    ) -> Handle<T> {
        Self::new_persistent_handle::<Tagged<T>, T>(this, object.deref())
    }

    #[inline]
    pub unsafe fn new_persistent_handle_object<T: Copy>(this: *mut Self, object: Handle<T>) -> Handle<T> {
        Self::new_persistent_handle::<Tagged<T>, T>(this, object.deref())
    }

    #[inline]
    pub unsafe fn new_persistent_maybe_handle<T: Copy>(
        this: *mut Self,
        maybe_handle: MaybeHandle<T>,
    ) -> MaybeHandle<T> {
        let mut handle = DirectHandle::<T>::new();
        if maybe_handle.to_handle_direct_handle(&raw mut handle) {
            return MaybeHandle::from_handle::<T>(Self::new_persistent_handle_object_direct_handle::<T>(this, handle));
        }
        MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
    }

    /// Allocate an uninitialized object.
    pub unsafe fn allocate_raw_with<const MODE: u32>(
        this: *mut Self,
        mut object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> TaggedHeapObject {
        object_size = object_size;
        HeapAllocator::allocate_raw_with::<MODE>(
            &raw mut (*this).heap_allocator,
            object_size,
            type_,
            origin,
            alignment,
            hint,
        )
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call_2,
    {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(this));
        // Provide the parked scope as a witness, if the callback expects it.
        <Callback as Call_2>::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_2<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(this));
        // Provide the parked scope as a witness, if the callback expects it.
        <Callback as Call>::call(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_test_body_closure<Callback: Copy>(this: *mut Self, callback: Callback) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(this));
        // Provide the parked scope as a witness, if the callback expects it.
    }

    #[inline(always)]
    pub unsafe fn execute_with_stack_marker<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Stack: SetMarkerAndCallback_2<Callback> + SetMarkerForBackgroundThreadAndCallback<Callback>,
    {
        if Self::is_main_thread(this) {
            <Stack as SetMarkerAndCallback_2<Callback>>::set_marker_and_callback(
                Heap::stack(Self::heap(this)),
                callback,
            );
        } else {
            <Stack as SetMarkerForBackgroundThreadAndCallback<Callback>>::set_marker_for_background_thread_and_callback(
                Heap::stack(Self::heap(this)),
                ThreadId::current().to_integer(),
                callback,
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
    pub unsafe fn execute_while_parked<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Stack: SetMarkerAndCallback_2<ExecuteWhileParkedClosure<Callback>>
            + SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<Callback>>,
    {
        Self::execute_with_stack_marker::<ExecuteWhileParkedClosure<Callback>>(
            this,
            ExecuteWhileParkedClosure::<Callback> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Stack: SetMarkerAndCallback<Callback, ExecuteMainThreadWhileParkedClosure<Callback>>,
    {
        <Stack as SetMarkerAndCallback<Callback, ExecuteMainThreadWhileParkedClosure<Callback>>>::set_marker_and_callback(Heap::stack(Self::heap(this)), ExecuteMainThreadWhileParkedClosure::<Callback> { this_: this, callback });
    }

    #[inline(always)]
    pub unsafe fn execute_background_thread_while_parked<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Stack: SetMarkerForBackgroundThreadAndCallback_2<Callback, ExecuteBackgroundThreadWhileParkedClosure<Callback>>,
    {
        <Stack as SetMarkerForBackgroundThreadAndCallback_2<
            Callback,
            ExecuteBackgroundThreadWhileParkedClosure<Callback>,
        >>::set_marker_for_background_thread_and_callback(
            Heap::stack(Self::heap(this)),
            ThreadId::current().to_integer(),
            ExecuteBackgroundThreadWhileParkedClosure::<Callback> { this_: this, callback },
        );
    }

    #[inline]
    pub unsafe fn new_persistent_maybe_handle_shared_function_info(
        this: *mut Self,
        maybe_handle: MaybeDirectHandle<SharedFunctionInfo>,
    ) -> MaybeHandle<SharedFunctionInfo> {
        let mut handle = DirectHandle::<SharedFunctionInfo>::new();
        if maybe_handle.to_handle(&raw mut handle) {
            return MaybeHandle::from_handle::<SharedFunctionInfo>(Self::new_persistent_handle_object_direct_handle::<
                SharedFunctionInfo,
            >(this, handle));
        }
        MaybeHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE)
    }

    #[inline]
    pub unsafe fn is_retry_of_failed_allocation(this: *const Self) -> bool { (*this).allocation_failed }

    #[inline]
    pub unsafe fn set_retry_of_failed_allocation(this: *mut Self, value: bool) { (*this).allocation_failed = value; }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }

    #[inline]
    pub unsafe fn as_heap(this: *const Self) -> *mut Heap { Self::heap(this) }

    #[inline]
    pub unsafe fn marking_barrier(this: *mut Self) -> *mut MarkingBarrier { (*this).marking_barrier.get() }

    /// Fetches a pointer to the current LocalHeap from the TLS variable or returns
    /// nullptr if not set.
    #[inline(always)]
    pub unsafe fn try_get_current() -> *mut Self {
        // Fetches a pointer to the current LocalHeap from the TLS variable or returns
        // nullptr if not set.
        *G_CURRENT_LOCAL_HEAP.p()
    }

    /// Fetches a pointer to the current LocalHeap from the TLS variable. DHECKs
    /// that LocalHeap is non-null.
    #[inline]
    pub unsafe fn current() -> *mut Self {
        let local_heap = Self::try_get_current();
        local_heap
    }

    #[inline]
    pub unsafe fn is_main_thread(this: *const Self) -> bool { (*this).is_main_thread }

    #[inline]
    pub unsafe fn is_main_thread_for(this: *const Self, heap: *mut Heap) -> bool {
        Self::is_main_thread(this) && (*this).heap == heap
    }

    #[inline]
    pub unsafe fn read_only_space(this: *mut Self) -> *mut ReadOnlySpace { Heap::read_only_space((*this).heap) }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut HeapAllocator { &raw mut (*this).heap_allocator }

    #[inline]
    pub unsafe fn park(this: *mut Self) {
        let mut expected = LocalHeapThreadState::running();
        if !AtomicThreadState::compare_exchange_weak(
            &raw mut (*this).state,
            &raw mut expected,
            LocalHeapThreadState::parked(),
        ) {
            Self::park_slow_path(this);
        }
    }

    #[inline]
    pub unsafe fn unpark(this: *mut Self) {
        let mut expected = LocalHeapThreadState::parked();
        if !AtomicThreadState::compare_exchange_weak(
            &raw mut (*this).state,
            &raw mut expected,
            LocalHeapThreadState::running(),
        ) {
            Self::unpark_slow_path(this);
        }
    }
}

impl rt::Destroy for LocalHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalHeap) { LocalHeap::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCurrentLocalHeapScope {
    pub saved_local_heap: *mut LocalHeap,
}

impl rt::Destroy for SetCurrentLocalHeapScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCurrentLocalHeapScope) { SetCurrentLocalHeapScope::destroy(this) }
}

impl LocalHeap {
    #[inline]
    pub unsafe fn api_private_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        Heap::api_private_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        Heap::api_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::arguments_iterator_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::array_buffer_detaching_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::array_buffer_mutable_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::array_from_async_array_like_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::array_from_async_array_like_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::array_from_async_iterable_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::array_from_async_iterable_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::array_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::array_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::array_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_disposable_stack_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_disposable_stack_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_dispose_from_sync_dispose_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_function_await_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_function_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_await_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_return_closed_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_return_closed_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_return_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::async_generator_yield_with_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::async_iterator_value_unwrap_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> Tagged<ArrayList> {
        Heap::basic_block_profiling_data(Self::heap(this))
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::bound_function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::bound_function_name_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> Tagged<FixedArray> {
        Heap::builtins_constants_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> TaggedObject {
        Heap::cached_bigint_divisor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> TaggedSmi {
        Heap::construct_stub_create_deopt_pc_offset(Self::heap(this))
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> TaggedSmi {
        Heap::construct_stub_invoke_deopt_pc_offset(Self::heap(this))
    }

    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> TaggedHeapObject { Heap::current_microtask(Self::heap(this)) }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> TaggedSmi {
        Heap::deopt_pc_offset_after_adapt_shadow_stack(Self::heap(this))
    }

    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> Tagged<WeakArrayList> {
        Heap::detached_contexts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> Tagged<DoubleStringCache> {
        Heap::double_string_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(this: *mut Self) -> Tagged<ProtectedFixedArray> {
        Heap::empty_protected_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> {
        Heap::empty_protected_weak_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> Tagged<Script> { Heap::empty_script(Self::heap(this)) }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(this: *mut Self) -> Tagged<TrustedByteArray> {
        Heap::empty_trusted_byte_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Tagged<TrustedFixedArray> {
        Heap::empty_trusted_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Tagged<TrustedWeakFixedArray> {
        Heap::empty_trusted_weak_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Tagged<WasmDispatchTable> {
        Heap::empty_wasm_dispatch_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> {
        Heap::error_stack_getter_fun_template(Self::heap(this))
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> {
        Heap::error_stack_setter_fun_template(Self::heap(this))
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> TaggedObject {
        Heap::feedback_vectors_for_profiling_tools(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::function_name_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::function_prototype_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> TaggedObject {
        Heap::functions_marked_for_disabled_eager_inlining(Self::heap(this))
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> TaggedObject {
        Heap::functions_marked_for_manual_optimization(Self::heap(this))
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> TaggedSmi {
        Heap::interpreter_entry_return_pc_offset(Self::heap(this))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::is_concat_spreadable_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> {
        Heap::js_to_wasm_wrappers(Self::heap(this))
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> TaggedSmi { Heap::last_debugging_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> TaggedSmi { Heap::last_script_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> TaggedSmi { Heap::last_stack_trace_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::lazy_closure_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> TaggedHeapObject {
        Heap::locals_block_list_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::map_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> Tagged<FixedArray> {
        Heap::materialized_objects(Self::heap(this))
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::mega_dom_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> Tagged<ArrayList> { Heap::message_listeners(Self::heap(this)) }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::module_namespace_property_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> TaggedObject {
        Heap::next_cached_bigint_divisor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> TaggedSmi {
        Heap::next_template_serial_number(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::no_date_time_configuration_change_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::no_elements_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::no_profiling_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::no_undetectable_objects_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::number_string_not_regexp_like_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_all_resolve_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_all_settled_reject_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        Heap::promise_all_settled_resolve_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_any_reject_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_capability_default_reject_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_capability_default_resolve_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_catch_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_get_capabilities_executor_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::promise_hook_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::promise_resolve_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::promise_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_then_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::promise_then_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_thrower_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::promise_value_thunk_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::proxy_revoke_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn public_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        Heap::public_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Tagged<FixedArray> {
        Heap::regexp_match_global_atom_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> Tagged<FixedArray> {
        Heap::regexp_multiple_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::regexp_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> Tagged<FixedArray> {
        Heap::regexp_split_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> Tagged<WeakArrayList> { Heap::script_list(Self::heap(this)) }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Tagged<FixedArray> {
        Heap::serialized_global_proxy_sizes(Self::heap(this))
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> TaggedHeapObject { Heap::serialized_objects(Self::heap(this)) }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::set_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::shadow_realm_import_value_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> Tagged<WeakArrayList> {
        Heap::shared_wasm_memories(Self::heap(this))
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> Tagged<SmiStringCache> {
        Heap::smi_string_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::source_text_module_execute_async_module_fulfilled_sfi(Self::heap(this))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        Heap::source_text_module_execute_async_module_rejected_sfi(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::string_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::string_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::string_length_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> Tagged<FixedArray> {
        Heap::string_split_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::string_wrapper_to_primitive_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        Heap::typed_array_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::value_unavailable_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> {
        Heap::wasm_canonical_rtts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> {
        Heap::wasm_shared_canonical_rtts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> TaggedHeapObject {
        Heap::weak_refs_keep_during_job(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::wrapped_function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        Heap::wrapped_function_name_accessor(Self::heap(this))
    }
}

impl ApiPrivateSymbolTable for LocalHeap {
    #[inline(always)]
    unsafe fn api_private_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        LocalHeap::api_private_symbol_table(this)
    }
}

impl ApiSymbolTable for LocalHeap {
    #[inline(always)]
    unsafe fn api_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> { LocalHeap::api_symbol_table(this) }
}

impl ArgumentsIteratorAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn arguments_iterator_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::arguments_iterator_accessor(this)
    }
}

impl ArrayBufferDetachingProtector for LocalHeap {
    #[inline(always)]
    unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::array_buffer_detaching_protector(this)
    }
}

impl ArrayBufferMutableProtector for LocalHeap {
    #[inline(always)]
    unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::array_buffer_mutable_protector(this)
    }
}

impl ArrayFromAsyncArrayLikeOnFulfilledSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::array_from_async_array_like_on_fulfilled_shared_fun(this)
    }
}

impl ArrayFromAsyncArrayLikeOnRejectedSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::array_from_async_array_like_on_rejected_shared_fun(this)
    }
}

impl ArrayFromAsyncIterableOnFulfilledSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::array_from_async_iterable_on_fulfilled_shared_fun(this)
    }
}

impl ArrayFromAsyncIterableOnRejectedSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::array_from_async_iterable_on_rejected_shared_fun(this)
    }
}

impl ArrayIteratorProtector for LocalHeap {
    #[inline(always)]
    unsafe fn array_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::array_iterator_protector(this)
    }
}

impl ArrayLengthAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn array_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> { LocalHeap::array_length_accessor(this) }
}

impl ArraySpeciesProtector for LocalHeap {
    #[inline(always)]
    unsafe fn array_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::array_species_protector(this)
    }
}

impl AsyncDisposableStackOnFulfilledSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_disposable_stack_on_fulfilled_shared_fun(this)
    }
}

impl AsyncDisposableStackOnRejectedSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_disposable_stack_on_rejected_shared_fun(this)
    }
}

impl AsyncDisposeFromSyncDisposeSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_dispose_from_sync_dispose_shared_fun(this)
    }
}

impl AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(this)
    }
}

impl AsyncFunctionAwaitRejectClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_function_await_reject_closure_shared_fun(this)
    }
}

impl AsyncFunctionAwaitResolveClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_function_await_resolve_closure_shared_fun(this)
    }
}

impl AsyncGeneratorAwaitRejectClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_generator_await_reject_closure_shared_fun(this)
    }
}

impl AsyncGeneratorAwaitResolveClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_generator_await_resolve_closure_shared_fun(this)
    }
}

impl AsyncGeneratorReturnClosedRejectClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_generator_return_closed_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_generator_return_closed_reject_closure_shared_fun(this)
    }
}

impl AsyncGeneratorReturnClosedResolveClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_generator_return_closed_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_generator_return_closed_resolve_closure_shared_fun(this)
    }
}

impl AsyncGeneratorReturnResolveClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_generator_return_resolve_closure_shared_fun(this)
    }
}

impl AsyncGeneratorYieldWithAwaitResolveClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_generator_yield_with_await_resolve_closure_shared_fun(this)
    }
}

impl AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(this)
    }
}

impl AsyncIteratorValueUnwrapSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::async_iterator_value_unwrap_shared_fun(this)
    }
}

impl BasicBlockProfilingData for LocalHeap {
    #[inline(always)]
    unsafe fn basic_block_profiling_data(this: *mut Self) -> Tagged<ArrayList> {
        LocalHeap::basic_block_profiling_data(this)
    }
}

impl BoundFunctionLengthAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn bound_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::bound_function_length_accessor(this)
    }
}

impl BoundFunctionNameAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn bound_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::bound_function_name_accessor(this)
    }
}

impl BuiltinsConstantsTable for LocalHeap {
    #[inline(always)]
    unsafe fn builtins_constants_table(this: *mut Self) -> Tagged<FixedArray> {
        LocalHeap::builtins_constants_table(this)
    }
}

impl CachedBigintDivisor for LocalHeap {
    #[inline(always)]
    unsafe fn cached_bigint_divisor(this: *mut Self) -> TaggedObject { LocalHeap::cached_bigint_divisor(this) }
}

impl ConstructStubCreateDeoptPcOffset for LocalHeap {
    #[inline(always)]
    unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> TaggedSmi {
        LocalHeap::construct_stub_create_deopt_pc_offset(this)
    }
}

impl ConstructStubInvokeDeoptPcOffset for LocalHeap {
    #[inline(always)]
    unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> TaggedSmi {
        LocalHeap::construct_stub_invoke_deopt_pc_offset(this)
    }
}

impl CurrentMicrotask for LocalHeap {
    #[inline(always)]
    unsafe fn current_microtask(this: *mut Self) -> TaggedHeapObject { LocalHeap::current_microtask(this) }
}

impl DeoptPcOffsetAfterAdaptShadowStack for LocalHeap {
    #[inline(always)]
    unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> TaggedSmi {
        LocalHeap::deopt_pc_offset_after_adapt_shadow_stack(this)
    }
}

impl DetachedContexts for LocalHeap {
    #[inline(always)]
    unsafe fn detached_contexts(this: *mut Self) -> Tagged<WeakArrayList> { LocalHeap::detached_contexts(this) }
}

impl heap::DoubleStringCache for LocalHeap {
    #[inline(always)]
    unsafe fn double_string_cache(this: *mut Self) -> Tagged<DoubleStringCache> { LocalHeap::double_string_cache(this) }
}

impl EmptyProtectedFixedArray for LocalHeap {
    #[inline(always)]
    unsafe fn empty_protected_fixed_array(this: *mut Self) -> Tagged<ProtectedFixedArray> {
        LocalHeap::empty_protected_fixed_array(this)
    }
}

impl EmptyProtectedWeakFixedArray for LocalHeap {
    #[inline(always)]
    unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> {
        LocalHeap::empty_protected_weak_fixed_array(this)
    }
}

impl EmptyScript for LocalHeap {
    #[inline(always)]
    unsafe fn empty_script(this: *mut Self) -> Tagged<Script> { LocalHeap::empty_script(this) }
}

impl EmptyTrustedByteArray for LocalHeap {
    #[inline(always)]
    unsafe fn empty_trusted_byte_array(this: *mut Self) -> Tagged<TrustedByteArray> {
        LocalHeap::empty_trusted_byte_array(this)
    }
}

impl EmptyTrustedFixedArray for LocalHeap {
    #[inline(always)]
    unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Tagged<TrustedFixedArray> {
        LocalHeap::empty_trusted_fixed_array(this)
    }
}

impl EmptyTrustedWeakFixedArray for LocalHeap {
    #[inline(always)]
    unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Tagged<TrustedWeakFixedArray> {
        LocalHeap::empty_trusted_weak_fixed_array(this)
    }
}

impl EmptyWasmDispatchTable for LocalHeap {
    #[inline(always)]
    unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Tagged<WasmDispatchTable> {
        LocalHeap::empty_wasm_dispatch_table(this)
    }
}

impl ErrorStackGetterFunTemplate for LocalHeap {
    #[inline(always)]
    unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> {
        LocalHeap::error_stack_getter_fun_template(this)
    }
}

impl ErrorStackSetterFunTemplate for LocalHeap {
    #[inline(always)]
    unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> {
        LocalHeap::error_stack_setter_fun_template(this)
    }
}

impl FeedbackVectorsForProfilingTools for LocalHeap {
    #[inline(always)]
    unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> TaggedObject {
        LocalHeap::feedback_vectors_for_profiling_tools(this)
    }
}

impl FunctionLengthAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::function_length_accessor(this)
    }
}

impl FunctionNameAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::function_name_accessor(this)
    }
}

impl FunctionPrototypeAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn function_prototype_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::function_prototype_accessor(this)
    }
}

impl FunctionsMarkedForDisabledEagerInlining for LocalHeap {
    #[inline(always)]
    unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> TaggedObject {
        LocalHeap::functions_marked_for_disabled_eager_inlining(this)
    }
}

impl FunctionsMarkedForManualOptimization for LocalHeap {
    #[inline(always)]
    unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> TaggedObject {
        LocalHeap::functions_marked_for_manual_optimization(this)
    }
}

impl InterpreterEntryReturnPcOffset for LocalHeap {
    #[inline(always)]
    unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> TaggedSmi {
        LocalHeap::interpreter_entry_return_pc_offset(this)
    }
}

impl IsConcatSpreadableProtector for LocalHeap {
    #[inline(always)]
    unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::is_concat_spreadable_protector(this)
    }
}

impl JsToWasmWrappers for LocalHeap {
    #[inline(always)]
    unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> {
        LocalHeap::js_to_wasm_wrappers(this)
    }
}

impl LastDebuggingId for LocalHeap {
    #[inline(always)]
    unsafe fn last_debugging_id(this: *mut Self) -> TaggedSmi { LocalHeap::last_debugging_id(this) }
}

impl LastScriptId for LocalHeap {
    #[inline(always)]
    unsafe fn last_script_id(this: *mut Self) -> TaggedSmi { LocalHeap::last_script_id(this) }
}

impl LastStackTraceId for LocalHeap {
    #[inline(always)]
    unsafe fn last_stack_trace_id(this: *mut Self) -> TaggedSmi { LocalHeap::last_stack_trace_id(this) }
}

impl LazyClosureAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn lazy_closure_accessor(this: *mut Self) -> Tagged<AccessorInfo> { LocalHeap::lazy_closure_accessor(this) }
}

impl LocalsBlockListCache for LocalHeap {
    #[inline(always)]
    unsafe fn locals_block_list_cache(this: *mut Self) -> TaggedHeapObject { LocalHeap::locals_block_list_cache(this) }
}

impl MapIteratorProtector for LocalHeap {
    #[inline(always)]
    unsafe fn map_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::map_iterator_protector(this)
    }
}

impl MaterializedObjects for LocalHeap {
    #[inline(always)]
    unsafe fn materialized_objects(this: *mut Self) -> Tagged<FixedArray> { LocalHeap::materialized_objects(this) }
}

impl MegaDomProtector for LocalHeap {
    #[inline(always)]
    unsafe fn mega_dom_protector(this: *mut Self) -> Tagged<PropertyCell> { LocalHeap::mega_dom_protector(this) }
}

impl MessageListeners for LocalHeap {
    #[inline(always)]
    unsafe fn message_listeners(this: *mut Self) -> Tagged<ArrayList> { LocalHeap::message_listeners(this) }
}

impl ModuleNamespacePropertyAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn module_namespace_property_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::module_namespace_property_accessor(this)
    }
}

impl NextCachedBigintDivisor for LocalHeap {
    #[inline(always)]
    unsafe fn next_cached_bigint_divisor(this: *mut Self) -> TaggedObject {
        LocalHeap::next_cached_bigint_divisor(this)
    }
}

impl NextTemplateSerialNumber for LocalHeap {
    #[inline(always)]
    unsafe fn next_template_serial_number(this: *mut Self) -> TaggedSmi { LocalHeap::next_template_serial_number(this) }
}

impl NoDateTimeConfigurationChangeProtector for LocalHeap {
    #[inline(always)]
    unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::no_date_time_configuration_change_protector(this)
    }
}

impl NoElementsProtector for LocalHeap {
    #[inline(always)]
    unsafe fn no_elements_protector(this: *mut Self) -> Tagged<PropertyCell> { LocalHeap::no_elements_protector(this) }
}

impl NoProfilingProtector for LocalHeap {
    #[inline(always)]
    unsafe fn no_profiling_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::no_profiling_protector(this)
    }
}

impl NoUndetectableObjectsProtector for LocalHeap {
    #[inline(always)]
    unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::no_undetectable_objects_protector(this)
    }
}

impl NumberStringNotRegexpLikeProtector for LocalHeap {
    #[inline(always)]
    unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::number_string_not_regexp_like_protector(this)
    }
}

impl PromiseAllResolveElementClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_all_resolve_element_closure_shared_fun(this)
    }
}

impl PromiseAllSettledRejectElementClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_all_settled_reject_element_closure_shared_fun(this)
    }
}

impl PromiseAllSettledResolveElementClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_all_settled_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_all_settled_resolve_element_closure_shared_fun(this)
    }
}

impl PromiseAnyRejectElementClosureSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_any_reject_element_closure_shared_fun(this)
    }
}

impl PromiseCapabilityDefaultRejectSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_capability_default_reject_shared_fun(this)
    }
}

impl PromiseCapabilityDefaultResolveSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_capability_default_resolve_shared_fun(this)
    }
}

impl PromiseCatchFinallySharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_catch_finally_shared_fun(this)
    }
}

impl PromiseGetCapabilitiesExecutorSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_get_capabilities_executor_shared_fun(this)
    }
}

impl PromiseHookProtector for LocalHeap {
    #[inline(always)]
    unsafe fn promise_hook_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::promise_hook_protector(this)
    }
}

impl PromiseResolveProtector for LocalHeap {
    #[inline(always)]
    unsafe fn promise_resolve_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::promise_resolve_protector(this)
    }
}

impl PromiseSpeciesProtector for LocalHeap {
    #[inline(always)]
    unsafe fn promise_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::promise_species_protector(this)
    }
}

impl PromiseThenFinallySharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_then_finally_shared_fun(this)
    }
}

impl PromiseThenProtector for LocalHeap {
    #[inline(always)]
    unsafe fn promise_then_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::promise_then_protector(this)
    }
}

impl PromiseThrowerFinallySharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_thrower_finally_shared_fun(this)
    }
}

impl PromiseValueThunkFinallySharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::promise_value_thunk_finally_shared_fun(this)
    }
}

impl ProxyRevokeSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::proxy_revoke_shared_fun(this)
    }
}

impl PublicSymbolTable for LocalHeap {
    #[inline(always)]
    unsafe fn public_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> {
        LocalHeap::public_symbol_table(this)
    }
}

impl RegexpMatchGlobalAtomCache for LocalHeap {
    #[inline(always)]
    unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Tagged<FixedArray> {
        LocalHeap::regexp_match_global_atom_cache(this)
    }
}

impl RegexpMultipleCache for LocalHeap {
    #[inline(always)]
    unsafe fn regexp_multiple_cache(this: *mut Self) -> Tagged<FixedArray> { LocalHeap::regexp_multiple_cache(this) }
}

impl RegexpSpeciesProtector for LocalHeap {
    #[inline(always)]
    unsafe fn regexp_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::regexp_species_protector(this)
    }
}

impl RegexpSplitCache for LocalHeap {
    #[inline(always)]
    unsafe fn regexp_split_cache(this: *mut Self) -> Tagged<FixedArray> { LocalHeap::regexp_split_cache(this) }
}

impl ScriptList for LocalHeap {
    #[inline(always)]
    unsafe fn script_list(this: *mut Self) -> Tagged<WeakArrayList> { LocalHeap::script_list(this) }
}

impl SerializedGlobalProxySizes for LocalHeap {
    #[inline(always)]
    unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Tagged<FixedArray> {
        LocalHeap::serialized_global_proxy_sizes(this)
    }
}

impl SerializedObjects for LocalHeap {
    #[inline(always)]
    unsafe fn serialized_objects(this: *mut Self) -> TaggedHeapObject { LocalHeap::serialized_objects(this) }
}

impl SetIteratorProtector for LocalHeap {
    #[inline(always)]
    unsafe fn set_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::set_iterator_protector(this)
    }
}

impl ShadowRealmImportValueFulfilledSharedFun for LocalHeap {
    #[inline(always)]
    unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::shadow_realm_import_value_fulfilled_shared_fun(this)
    }
}

impl SharedWasmMemories for LocalHeap {
    #[inline(always)]
    unsafe fn shared_wasm_memories(this: *mut Self) -> Tagged<WeakArrayList> { LocalHeap::shared_wasm_memories(this) }
}

impl heap::SmiStringCache for LocalHeap {
    #[inline(always)]
    unsafe fn smi_string_cache(this: *mut Self) -> Tagged<SmiStringCache> { LocalHeap::smi_string_cache(this) }
}

impl SourceTextModuleExecuteAsyncModuleFulfilledSfi for LocalHeap {
    #[inline(always)]
    unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::source_text_module_execute_async_module_fulfilled_sfi(this)
    }
}

impl SourceTextModuleExecuteAsyncModuleRejectedSfi for LocalHeap {
    #[inline(always)]
    unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> {
        LocalHeap::source_text_module_execute_async_module_rejected_sfi(this)
    }
}

impl StringIteratorProtector for LocalHeap {
    #[inline(always)]
    unsafe fn string_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::string_iterator_protector(this)
    }
}

impl StringLengthAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn string_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::string_length_accessor(this)
    }
}

impl StringLengthProtector for LocalHeap {
    #[inline(always)]
    unsafe fn string_length_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::string_length_protector(this)
    }
}

impl StringSplitCache for LocalHeap {
    #[inline(always)]
    unsafe fn string_split_cache(this: *mut Self) -> Tagged<FixedArray> { LocalHeap::string_split_cache(this) }
}

impl StringWrapperToPrimitiveProtector for LocalHeap {
    #[inline(always)]
    unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::string_wrapper_to_primitive_protector(this)
    }
}

impl TypedArraySpeciesProtector for LocalHeap {
    #[inline(always)]
    unsafe fn typed_array_species_protector(this: *mut Self) -> Tagged<PropertyCell> {
        LocalHeap::typed_array_species_protector(this)
    }
}

impl ValueUnavailableAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn value_unavailable_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::value_unavailable_accessor(this)
    }
}

impl WasmCanonicalRtts for LocalHeap {
    #[inline(always)]
    unsafe fn wasm_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> { LocalHeap::wasm_canonical_rtts(this) }
}

impl WasmSharedCanonicalRtts for LocalHeap {
    #[inline(always)]
    unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> {
        LocalHeap::wasm_shared_canonical_rtts(this)
    }
}

impl WeakRefsKeepDuringJob for LocalHeap {
    #[inline(always)]
    unsafe fn weak_refs_keep_during_job(this: *mut Self) -> TaggedHeapObject {
        LocalHeap::weak_refs_keep_during_job(this)
    }
}

impl WrappedFunctionLengthAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::wrapped_function_length_accessor(this)
    }
}

impl WrappedFunctionNameAccessor for LocalHeap {
    #[inline(always)]
    unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> {
        LocalHeap::wrapped_function_name_accessor(this)
    }
}

impl LocalHeap {
    /// Allocate an uninitialized object.
    #[inline]
    pub unsafe fn allocate_raw(
        this: *mut Self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        HeapAllocator::allocate_raw_allocation_type(
            &raw mut (*this).heap_allocator,
            size_in_bytes,
            type_,
            origin,
            alignment,
            hint,
        )
    }

    /// Allocates an uninitialized object and crashes when object
    /// cannot be allocated.
    #[inline]
    pub unsafe fn allocate_raw_or_fail(
        this: *mut Self,
        object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> usize {
        Self::allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            this,
            object_size,
            type_,
            origin,
            alignment,
            hint,
        )
        .address()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteWhileParkedClosure<Callback> {
    pub this_: *mut LocalHeap,
    pub callback: Callback,
}

impl<Callback: Copy> ExecuteWhileParkedClosure<Callback> {
    #[inline]
    pub unsafe fn call(this: *mut Self)
    where
        Callback: Call_2,
    {
        LocalHeap::park_and_execute_callback::<Callback>((*this).this_, (*this).callback);
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self)
    where
        Callback: Call,
    {
        LocalHeap::park_and_execute_callback_2::<Callback>((*this).this_, (*this).callback);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteMainThreadWhileParkedClosure<Callback> {
    pub this_: *mut LocalHeap,
    pub callback: Callback,
}

impl<Callback: Copy> ExecuteMainThreadWhileParkedClosure<Callback> {
    #[inline]
    pub unsafe fn call(this: *mut Self)
    where
        Callback: Call_2,
    {
        LocalHeap::park_and_execute_callback::<Callback>((*this).this_, (*this).callback);
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self)
    where
        Callback: Call,
    {
        LocalHeap::park_and_execute_callback_2::<Callback>((*this).this_, (*this).callback);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteBackgroundThreadWhileParkedClosure<Callback> {
    pub this_: *mut LocalHeap,
    pub callback: Callback,
}

impl<Callback: Copy> ExecuteBackgroundThreadWhileParkedClosure<Callback> {
    #[inline]
    pub unsafe fn call(this: *mut Self)
    where
        Callback: Call_2,
    {
        LocalHeap::park_and_execute_callback::<Callback>((*this).this_, (*this).callback);
    }
}

impl SetCurrentLocalHeapScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self::from_local_heap(Isolate::main_thread_local_heap(isolate)) }

    #[inline]
    pub unsafe fn from_local_heap(local_heap: *mut LocalHeap) -> Self {
        let this = Self { saved_local_heap: LocalHeap::try_get_current() };
        LocalHeap::set_current(local_heap);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalHeap::set_current((*this).saved_local_heap); }
}

rt::thread_local! { pub static G_CURRENT_LOCAL_HEAP: *mut LocalHeap; }

impl LocalHeap {
    pub unsafe fn set_current(local_heap: *mut Self) { *G_CURRENT_LOCAL_HEAP.p() = local_heap; }

    /// The parameter `stack_start` is only used for stack-allocated instances,
    /// where `kind == ThreadKind::Background`.
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        kind: ThreadKind,
        mut persistent_handles: UniquePtrPersistentHandles,
        mut stack_start: StackSlot,
    ) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        (*this).heap = heap;
        _ = PtrComprCageAccessScope::new(Heap::isolate(heap));
        (*this).is_main_thread = matches!(kind, ThreadKind::Main);
        (*this).state = AtomicThreadState::new(LocalHeapThreadState::parked());
        (*this).allocation_failed = false;
        (*this).nested_parked_scopes = 0;
        (*this).saved_current_local_heap = std::ptr::null_mut::<Self>();
        (*this).saved_current_isolate = std::ptr::null_mut::<Isolate>();
        (*this).prev = std::ptr::null_mut::<Self>();
        (*this).next = std::ptr::null_mut::<Self>();
        let p = rt::operator_new(size_of::<LocalHandles>()) as *mut LocalHandles;
        LocalHandles::construct(p);
        (*this).handles = UniquePtrLocalHandles::with_p(p);
        (*this).persistent_handles = UniquePtrPersistentHandles::new_move(&raw mut persistent_handles);
        (*this).marking_barrier = UniquePtrMarkingBarrier::new();
        (*this).boostable_priority = UniquePtrScopedBoostablePriority::new();
        (*this).gc_epilogue_callbacks = GCCallbacksInSafepoint::new();
        <SmallVector<*mut GCRootsProvider, 4>>::construct_5(&raw mut (*this).roots_providers);
        HeapAllocator::construct(&raw mut (*this).heap_allocator, this);
        (*this).saved_marking_barrier = std::ptr::null_mut::<MarkingBarrier>();
        Stack::construct(&raw mut (*this).stack);
        (*this).stack_start_scope = optional_2::<StackStartScope, OptionalMoveBaseStackStartScope>::new();
        if !Self::is_main_thread(this) {
            HeapAllocator::setup(&raw mut (*this).heap_allocator);
            Self::set_up_marking_barrier(this);
            let object = V8::get_current_platform();
            UniquePtrScopedBoostablePriority::assign_move::<(), ()>(
                &raw mut (*this).boostable_priority,
                &mut rt::scoped(Platform::create_boostable_priority_scope(object)).0,
            );
        }
        IsolateSafepoint::add_local_heap(Heap::safepoint((*this).heap), this, LocalHeapClosure { this_: this });
        (*this).persistent_handles.to_bool();
        if !Self::is_main_thread(this) {
            (*this).saved_current_local_heap = Self::try_get_current();
            // Set the stack start for the outermost background `LocalHeap` on this
            // thread. When `saved_current_local_heap->is_main_thread()` is true, a
            // parked main thread is constructing a background `LocalHeap` (whose
            // segment in `Stack::background_stacks` is separate from the main thread's
            // `Stack::current_segment`). For nested background `LocalHeap`s, keep the
            // outermost stack start because `Stack::background_stacks` only stores a
            // single segment per thread.
            if (*this).saved_current_local_heap.is_null() || Self::is_main_thread((*this).saved_current_local_heap) {
                optional_2::<StackStartScope, OptionalMoveBaseStackStartScope>::emplace_stack_slot(
                    &raw mut (*this).stack_start_scope,
                    &raw mut stack_start,
                );
            }
            (*this).saved_current_isolate = Isolate::try_get_current();
            Isolate::set_current(Heap::isolate((*this).heap));
            Self::set_current(this);
        }
        Stack::set_scan_simulator_callback(
            &raw mut (*this).stack,
            Some(Isolate::iterate_registers_and_stack_of_simulator),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapClosure {
    pub this_: *mut LocalHeap,
}

impl LocalHeapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !LocalHeap::is_main_thread((*this).this_) {
            (*(*this).this_).saved_marking_barrier =
                WriteBarrier::set_for_thread((*(*this).this_).marking_barrier.get());
            if IncrementalMarking::is_marking(Heap::incremental_marking((*(*this).this_).heap)) {
                MarkingBarrier::activate(
                    (*(*this).this_).marking_barrier.arrow(),
                    IncrementalMarking::is_compacting(Heap::incremental_marking((*(*this).this_).heap)),
                    IncrementalMarking::marking_mode(Heap::incremental_marking((*(*this).this_).heap)),
                );
            }
            LocalHeap::set_up_shared_marking((*this).this_);
        }
    }
}

impl LocalHeap {
    pub unsafe fn destroy(this: *mut Self) {
        // Park thread since removing the local heap could block.
        Self::ensure_parked_before_destruction(this);
        IsolateSafepoint::remove_local_heap(Heap::safepoint((*this).heap), this, LocalHeapClosure_2 { this_: this });
        if !Self::is_main_thread(this) {
            Isolate::set_current((*this).saved_current_isolate);
            Self::set_current((*this).saved_current_local_heap);
        }
        optional_2::<StackStartScope, OptionalMoveBaseStackStartScope>::destroy(&raw mut (*this).stack_start_scope);
        Stack::destroy(&raw mut (*this).stack);
        HeapAllocator::destroy(&raw mut (*this).heap_allocator);
        <SmallVector<*mut GCRootsProvider, 4>>::destroy(&raw mut (*this).roots_providers);
        GCCallbacksInSafepoint::destroy(&raw mut (*this).gc_epilogue_callbacks);
        UniquePtrScopedBoostablePriority::destroy::<(), (), ()>(&raw mut (*this).boostable_priority);
        UniquePtrMarkingBarrier::destroy_2::<()>(&raw mut (*this).marking_barrier);
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).persistent_handles);
        UniquePtrLocalHandles::destroy_2::<()>(&raw mut (*this).handles);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapClosure_2 {
    pub this_: *mut LocalHeap,
}

impl LocalHeapClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        LocalHeap::free_linear_allocation_areas((*this).this_);
        if !LocalHeap::is_main_thread((*this).this_) {
            MarkingBarrier::publish_if_needed((*(*this).this_).marking_barrier.arrow());
            MarkingBarrier::publish_shared_if_needed((*(*this).this_).marking_barrier.arrow());
            WriteBarrier::set_for_thread((*(*this).this_).saved_marking_barrier);
        }
    }
}

impl LocalHeap {
    /// Used to make SetupMainThread() available to unit tests.
    pub unsafe fn set_up_main_thread_for_testing(this: *mut Self) {
        Self::unpark(this);
        HeapAllocator::setup(&raw mut (*this).heap_allocator);
        Self::set_up_marking_barrier(this);
        Self::set_up_shared_marking(this);
    }

    /// Set up this LocalHeap as main thread.
    pub unsafe fn set_up_main_thread(this: *mut Self) {
        HeapAllocator::setup(&raw mut (*this).heap_allocator);
        Self::set_up_marking_barrier(this);
        Self::set_up_shared_marking(this);
    }

    pub unsafe fn boost_priority(this: *mut Self) {
        if (*this).boostable_priority.to_bool() {
            let object = (*this).boostable_priority.arrow();
            ((**(object as *const *const ScopedBoostablePriorityVtable)).boost_priority)(object);
        }
    }

    pub unsafe fn reset_priority(this: *mut Self) {
        if (*this).boostable_priority.to_bool() {
            let object = (*this).boostable_priority.arrow();
            ((**(object as *const *const ScopedBoostablePriorityVtable)).reset)(object);
        }
    }

    pub unsafe fn set_up_marking_barrier(this: *mut Self) {
        UniquePtrMarkingBarrier::assign_move_unique_ptr_move(
            &raw mut (*this).marking_barrier,
            &mut rt::scoped(make_unique_5::<*mut Self, UniquePtrMarkingBarrier, MarkingBarrier>(this)).0,
        );
    }

    pub unsafe fn set_up_shared_marking(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        if Isolate::has_shared_space(isolate) && !Isolate::is_shared_space_isolate(isolate) {
            if IncrementalMarking::is_major_marking(Heap::incremental_marking(Isolate::heap(
                Isolate::shared_space_isolate(isolate),
            ))) {
                MarkingBarrier::activate_shared((*this).marking_barrier.arrow());
            }
        }
    }

    pub unsafe fn ensure_persistent_handles(this: *mut Self) {
        if !(*this).persistent_handles.to_bool() {
            UniquePtrPersistentHandles::assign_move_unique_ptr_move(
                &raw mut (*this).persistent_handles,
                &mut rt::scoped(Isolate::new_persistent_handles(Heap::isolate((*this).heap))).0,
            );
        }
    }

    pub unsafe fn attach_persistent_handles(this: *mut Self, mut persistent_handles: UniquePtrPersistentHandles) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        UniquePtrPersistentHandles::assign_move_unique_ptr_move(
            &raw mut (*this).persistent_handles,
            &raw mut persistent_handles,
        );
    }

    pub unsafe fn detach_persistent_handles(this: *mut Self) -> UniquePtrPersistentHandles {
        (*this).persistent_handles.to_bool();
        UniquePtrPersistentHandles::new_move(&raw mut (*this).persistent_handles)
    }

    pub unsafe fn is_parked(this: *const Self) -> bool {
        AtomicThreadState::load_relaxed(&raw const (*this).state).is_parked()
    }

    pub unsafe fn is_running(this: *const Self) -> bool {
        AtomicThreadState::load_relaxed(&raw const (*this).state).is_running()
    }

    pub unsafe fn park_slow_path(this: *mut Self) {
        loop {
            let mut current_state = LocalHeapThreadState::running();
            if AtomicThreadState::compare_exchange_strong(
                &raw mut (*this).state,
                &raw mut current_state,
                LocalHeapThreadState::parked(),
            ) {
                return;
            }
            // CAS above failed, so state is Running with some additional flag.
            if Self::is_main_thread(this) {
                if current_state.is_safepoint_requested() {
                    let old_state = AtomicThreadState::set_parked(&raw mut (*this).state);
                    IsolateSafepoint::notify_park(Heap::safepoint((*this).heap));
                    if old_state.is_collection_requested() {
                        CollectionBarrier::cancel_collection_and_resume_threads(
                            (*(*this).heap).collection_barrier.arrow(),
                        );
                    }
                    return;
                }
                if current_state.is_collection_requested() {
                    if !Heap::ignore_local_gc_requests(Self::heap(this)) {
                        Heap::perform_requested_gc((*this).heap, this);
                        continue;
                    }
                    if AtomicThreadState::compare_exchange_strong(
                        &raw mut (*this).state,
                        &raw mut current_state,
                        current_state.set_parked(),
                    ) {
                        CollectionBarrier::cancel_collection_and_resume_threads(
                            (*(*this).heap).collection_barrier.arrow(),
                        );
                        return;
                    }
                }
            } else {
                let old_state = AtomicThreadState::set_parked(&raw mut (*this).state);
                check!(old_state.is_running(), c"old_state.IsRunning()");
                check!(old_state.is_safepoint_requested(), c"old_state.IsSafepointRequested()");
                check!(!old_state.is_collection_requested(), c"!old_state.IsCollectionRequested()");
                IsolateSafepoint::notify_park(Heap::safepoint((*this).heap));
                return;
            }
        }
    }

    pub unsafe fn unpark_slow_path(this: *mut Self) {
        loop {
            let mut current_state = LocalHeapThreadState::parked();
            if AtomicThreadState::compare_exchange_strong(
                &raw mut (*this).state,
                &raw mut current_state,
                LocalHeapThreadState::running(),
            ) {
                return;
            }
            // CAS above failed, so state is Parked with some additional flag.
            if Self::is_main_thread(this) {
                if current_state.is_safepoint_requested() {
                    Self::sleep_in_unpark(this);
                    continue;
                }
                if current_state.is_collection_requested() {
                    if !AtomicThreadState::compare_exchange_strong(
                        &raw mut (*this).state,
                        &raw mut current_state,
                        current_state.set_running(),
                    ) {
                        continue;
                    }
                    if !Heap::ignore_local_gc_requests(Self::heap(this)) {
                        Heap::perform_requested_gc((*this).heap, this);
                    }
                    return;
                }
            } else {
                Self::sleep_in_unpark(this);
            }
        }
    }

    pub unsafe fn sleep_in_unpark(this: *mut Self) {
        let mut scope_id = ScopeId::MC_INCREMENTAL;
        let mut thread_kind = ThreadKind::Main;
        if Self::is_main_thread(this) {
            scope_id = ScopeId::UNPARK;
            thread_kind = ThreadKind::Main;
        } else {
            scope_id = ScopeId::BACKGROUND_UNPARK;
            thread_kind = ThreadKind::Background;
        }
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Heap::tracer((*this).heap), scope_id, thread_kind));
        IsolateSafepoint::wait_in_unpark(Heap::safepoint((*this).heap));
    }

    pub unsafe fn ensure_parked_before_destruction(this: *mut Self) {}

    pub unsafe fn safepoint_slow_path(this: *mut Self) {
        let current_state = AtomicThreadState::load_relaxed(&raw const (*this).state);
        if Self::is_main_thread(this) {
            if current_state.is_safepoint_requested() {
                Self::sleep_in_safepoint(this);
            }
            if current_state.is_collection_requested() {
                Heap::perform_requested_gc((*this).heap, this);
            }
        } else {
            Self::sleep_in_safepoint(this);
        }
    }

    pub unsafe fn sleep_in_safepoint(this: *mut Self) {
        let mut scope_id = ScopeId::MC_INCREMENTAL;
        let mut thread_kind = ThreadKind::Main;
        if Self::is_main_thread(this) {
            scope_id = ScopeId::SAFEPOINT;
            thread_kind = ThreadKind::Main;
        } else {
            scope_id = ScopeId::BACKGROUND_SAFEPOINT;
            thread_kind = ThreadKind::Background;
        }
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Heap::tracer((*this).heap), scope_id, thread_kind));
        Self::execute_with_stack_marker::<SleepInSafepointClosure>(this, SleepInSafepointClosure { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SleepInSafepointClosure {
    pub this_: *mut LocalHeap,
}

impl SleepInSafepointClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Parking the running thread here is an optimization. We do not need to
        // wake this thread up to reach the next safepoint.
        let old_state = AtomicThreadState::set_parked(&raw mut (*(*this).this_).state);
        check!(old_state.is_running(), c"old_state.IsRunning()");
        check!(old_state.is_safepoint_requested(), c"old_state.IsSafepointRequested()");
        check_implies!(
            old_state.is_collection_requested(),
            LocalHeap::is_main_thread((*this).this_),
            c"old_state.IsCollectionRequested() implies is_main_thread()"
        );
        IsolateSafepoint::wait_in_safepoint(Heap::safepoint((*(*this).this_).heap));
        rt::scoped!(optional_2<IgnoreLocalGCRequests, OptionalMoveBaseIgnoreLocalGCRequests>, ignore_gc_requests = optional_2::<IgnoreLocalGCRequests, OptionalMoveBaseIgnoreLocalGCRequests>::new());
        if LocalHeap::is_main_thread((*this).this_) {
            optional_2::<IgnoreLocalGCRequests, OptionalMoveBaseIgnoreLocalGCRequests>::emplace::<Heap>(
                &raw mut ignore_gc_requests,
                &mut LocalHeap::heap((*this).this_),
            );
        }
        LocalHeap::unpark((*this).this_);
    }
}

impl LocalHeap {
    /// Give up all LABs. Used for e.g. full GCs.
    pub unsafe fn free_linear_allocation_areas(this: *mut Self) {
        HeapAllocator::free_linear_allocation_areas(&raw mut (*this).heap_allocator);
    }

    /// Make all LABs iterable.
    pub unsafe fn make_linear_allocation_areas_iterable(this: *mut Self) {
        HeapAllocator::make_linear_allocation_areas_iterable(&raw mut (*this).heap_allocator);
    }

    /// Mark/Unmark all LABs except for new and shared space. Use for black
    /// allocation.
    pub unsafe fn mark_linear_allocation_areas_black(this: *mut Self) {
        HeapAllocator::mark_linear_allocation_areas_black(&raw mut (*this).heap_allocator);
    }

    /// Mark/Unmark linear allocation areas in shared heap black. Used for black
    /// allocation.
    pub unsafe fn mark_shared_linear_allocation_areas_black(this: *mut Self) {
        if !HeapAllocator::shared_space_allocator(&raw mut (*this).heap_allocator).is_null() {
            MainAllocator::mark_linear_allocation_area_black(HeapAllocator::shared_space_allocator(
                &raw mut (*this).heap_allocator,
            ));
        }
    }

    /// Free all LABs and reset free-lists except for the new and shared space.
    /// Used on black allocation.
    pub unsafe fn free_linear_allocation_areas_and_reset_free_lists(this: *mut Self) {
        HeapAllocator::free_linear_allocation_areas_and_reset_free_lists(&raw mut (*this).heap_allocator);
    }

    pub unsafe fn free_shared_linear_allocation_areas_and_reset_free_lists(this: *mut Self) {
        if !HeapAllocator::shared_space_allocator(&raw mut (*this).heap_allocator).is_null() {
            MainAllocator::free_linear_allocation_area_and_reset_free_list(HeapAllocator::shared_space_allocator(
                &raw mut (*this).heap_allocator,
            ));
        }
    }

    /// Adds a callback that is invoked with the given |data| after each GC.
    /// The callback is invoked on the main thread before any background thread
    /// resumes. The callback must not allocate or make any other calls that
    /// can trigger GC.
    pub unsafe fn add_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        GCCallbacksInSafepoint::add(&raw mut (*this).gc_epilogue_callbacks, callback, data, gc_type);
    }

    pub unsafe fn remove_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacksInSafepoint::remove(&raw mut (*this).gc_epilogue_callbacks, callback, data);
    }

    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor) {
        LocalHandles::iterate((*this).handles.arrow(), visitor);
        for provider in rt::values(
            <SmallVector<*mut GCRootsProvider, 4>>::begin(&raw mut (*this).roots_providers),
            <SmallVector<*mut GCRootsProvider, 4>>::end(&raw mut (*this).roots_providers),
        ) {
            ((**(provider as *const *const GCRootsProviderVtable)).iterate)(provider, visitor);
        }
    }

    pub unsafe fn invoke_gc_epilogue_callbacks_in_safepoint(this: *mut Self, gc_type: GCCallbacksInSafepointGCType) {
        GCCallbacksInSafepoint::invoke(&raw const (*this).gc_epilogue_callbacks, gc_type);
    }

    pub unsafe fn notify_object_size_change(
        this: *mut Self,
        object: TaggedHeapObject,
        old_size: i32,
        new_size: i32,
        clear_recorded_slots: StrongAlias<ClearRecordedSlotsTag, bool>,
    ) {
        Heap::notify_object_size_change(Self::heap(this), object, old_size, new_size, clear_recorded_slots);
    }
}
