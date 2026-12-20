// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h, src/heap/local-heap.cc, src/heap/local-heap.h

use crate::include::v8_platform::ScopedBoostablePriority;
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::{default_delete, make_unique_4, unique_ptr};
use crate::lib::optional::{OptionalIgnoreLocalGCRequests, OptionalStackStartScope};
use crate::lib::type_traits::{Call_2, Call_5};
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::{check, check_implies};
use crate::src::base::platform::platform::StackSlot;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::ClearRecordedSlots;
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins_intl::Deref;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, ThreadKind};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::execution::local_isolate;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::local_handles::LocalHandles;
use crate::src::handles::maybe_handles::{MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory_base;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::collection_barrier::CollectionBarrier;
use crate::src::heap::factory_base::{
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
    FunctionsMarkedForManualOptimization, InterpreterEntryReturnPcOffset, IsConcatSpreadableProtector,
    JsToWasmWrappers, LastDebuggingId, LastScriptId, LastStackTraceId, LazyClosureAccessor, LocalsBlockListCache,
    MapIteratorProtector, MaterializedObjects, MegaDomProtector, MessageListeners, ModuleNamespacePropertyAccessor,
    NextCachedBigintDivisor, NextTemplateSerialNumber, NoDateTimeConfigurationChangeProtector, NoElementsProtector,
    NoProfilingProtector, NoUndetectableObjectsProtector, NumberStringNotRegexpLikeProtector,
    PromiseAllResolveElementClosureSharedFun, PromiseAllSettledRejectElementClosureSharedFun,
    PromiseAllSettledResolveElementClosureSharedFun, PromiseAnyRejectElementClosureSharedFun,
    PromiseCapabilityDefaultRejectSharedFun, PromiseCapabilityDefaultResolveSharedFun, PromiseCatchFinallySharedFun,
    PromiseGetCapabilitiesExecutorSharedFun, PromiseHookProtector, PromiseResolveProtector, PromiseSpeciesProtector,
    PromiseThenFinallySharedFun, PromiseThenProtector, PromiseThrowerFinallySharedFun,
    PromiseValueThunkFinallySharedFun, ProxyRevokeSharedFun, PublicSymbolTable, RegexpMatchGlobalAtomCache,
    RegexpMultipleCache, RegexpSpeciesProtector, RegexpSplitCache, ScriptList, SerializedGlobalProxySizes,
    SerializedObjects, SetIteratorProtector, ShadowRealmImportValueFulfilledSharedFun, SharedWasmMemories,
    SourceTextModuleExecuteAsyncModuleFulfilledSfi, SourceTextModuleExecuteAsyncModuleRejectedSfi,
    StringIteratorProtector, StringLengthAccessor, StringLengthProtector, StringSplitCache,
    StringWrapperToPrimitiveProtector, TypedArraySpeciesProtector, ValueUnavailableAccessor, WasmCanonicalRtts,
    WasmSharedCanonicalRtts, WeakRefsKeepDuringJob, WrappedFunctionLengthAccessor, WrappedFunctionNameAccessor,
};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint, GCCallbacksInSafepointGCType, GCRootsProvider};
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::Heap;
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
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Platform;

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
    pub handles: unique_ptr<LocalHandles, default_delete<LocalHandles>>,
    pub persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub marking_barrier: unique_ptr<MarkingBarrier, default_delete<MarkingBarrier>>,
    pub boostable_priority: unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub gc_epilogue_callbacks: GCCallbacksInSafepoint,
    pub roots_providers: SmallVector<*mut GCRootsProvider, 4>,
    pub heap_allocator: HeapAllocator,
    pub saved_marking_barrier: *mut MarkingBarrier,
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
    pub raw_state: atomic<u8, AtomicBaseTrue<u8>>,
}

impl AtomicThreadState {
    #[inline]
    pub unsafe fn new(state: LocalHeapThreadState) -> Self { Self { raw_state: atomic::from_value(state.raw()) } }

    #[inline]
    pub unsafe fn compare_exchange_strong(
        this: *mut Self,
        expected: *mut LocalHeapThreadState,
        updated: LocalHeapThreadState,
    ) -> bool {
        __atomic_base::compare_exchange_strong(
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
        __atomic_base::compare_exchange_weak(
            &raw mut (*this).raw_state.base.base,
            &raw mut (*expected).raw_state,
            updated.raw(),
            MEMORY_ORDER_SEQ_CST,
        )
    }

    #[inline]
    pub unsafe fn set_parked(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::fetch_or(
            &raw mut (*this).raw_state.base,
            BitField::<bool, 0, 1, u8>::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn set_safepoint_requested(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::fetch_or(
            &raw mut (*this).raw_state.base,
            BitField::<bool, 1, 1, u8>::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn clear_safepoint_requested(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::fetch_and(
            &raw mut (*this).raw_state.base,
            !BitField::<bool, 1, 1, u8>::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn set_collection_requested(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::fetch_or(
            &raw mut (*this).raw_state.base,
            BitField::<bool, 2, 1, u8>::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn clear_collection_requested(this: *mut Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(AtomicBaseTrue::fetch_and(
            &raw mut (*this).raw_state.base,
            !BitField::<bool, 2, 1, u8>::MASK_BOOL,
            MEMORY_ORDER_SEQ_CST,
        ))
    }

    #[inline]
    pub unsafe fn load_relaxed(this: *const Self) -> LocalHeapThreadState {
        LocalHeapThreadState::new(__atomic_base::load(&raw const (*this).raw_state.base.base, MEMORY_ORDER_RELAXED))
    }
}

impl LocalHeap {
    /// Frequently invoked by local thread to check whether safepoint was requested
    /// from the main thread.
    #[inline]
    pub unsafe fn safepoint(this: *mut Self) {
        // DCHECK(AllowSafepoints::is_allowed());
        let current = AtomicThreadState::load_relaxed(&raw const (*this).state);
        if current.is_running_with_slow_path_flag() {
            Self::safepoint_slow_path(this);
        }
    }

    #[inline]
    pub unsafe fn handles(this: *mut Self) -> *mut LocalHandles { (*this).handles.get() }

    #[inline]
    pub unsafe fn new_persistent_handle<T_2: Copy, T: Copy>(this: *mut Self, object: T) -> Handle<T_2>
    where
        PersistentHandles: NewHandle<T, T_2>,
    {
        if !(*this).persistent_handles.to_bool() {
            Self::ensure_persistent_handles(this);
        }
        <PersistentHandles as NewHandle<T, T_2>>::new_handle((*this).persistent_handles.arrow(), object)
    }

    #[inline]
    pub unsafe fn new_persistent_handle_object<T_2: Copy, T: Copy>(this: *mut Self, object: T) -> Handle<T_2>
    where
        T: Deref<Tagged<T_2>>,
    {
        Self::new_persistent_handle::<T_2, _>(this, <T as Deref<Tagged<T_2>>>::deref(object))
    }

    #[inline]
    pub unsafe fn new_persistent_maybe_handle<T_2: Copy, T: Copy>(this: *mut Self, maybe_handle: T) -> MaybeHandle<T_2>
    where
        T: ToHandle<DirectHandle<T_2>, T_2>,
    {
        let mut handle = DirectHandle::<T_2>::new();
        if <T as ToHandle<DirectHandle<T_2>, T_2>>::to_handle(maybe_handle, &raw mut handle) {
            return MaybeHandle::from_handle(Self::new_persistent_handle_object::<T_2, _>(this, handle));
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
        Callback: local_isolate::Call,
    {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(this));
        // Provide the parked scope as a witness, if the callback expects it.
        <Callback as local_isolate::Call>::call(&raw const callback);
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
    pub unsafe fn execute_with_stack_marker<Callback: Copy>(this: *mut Self, mut callback: Callback)
    where
        FunctionRef<unsafe fn(usize)>: New<*mut Callback, Callback>,
    {
        if Self::is_main_thread(this) {
            Stack::set_marker_and_callback(
                Heap::stack_mut(Self::heap(this)),
                FunctionRef::<unsafe fn(usize)>::new::<Callback, *mut Callback>(&raw mut callback),
            );
        } else {
            Stack::set_marker_for_background_thread_and_callback(
                Heap::stack_mut(Self::heap(this)),
                ThreadId::current().to_integer(),
                FunctionRef::<unsafe fn(usize)>::new::<Callback, *mut Callback>(&raw mut callback),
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
        FunctionRef<unsafe fn(usize)>:
            New<*mut ExecuteWhileParkedClosure<Callback>, ExecuteWhileParkedClosure<Callback>>,
    {
        Self::execute_with_stack_marker(this, ExecuteWhileParkedClosure::<Callback> { this_: this, callback });
    }

    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        FunctionRef<unsafe fn(usize)>:
            New<*mut ExecuteMainThreadWhileParkedClosure<Callback>, ExecuteMainThreadWhileParkedClosure<Callback>>,
    {
        // DCHECK(is_main_thread());
        Stack::set_marker_and_callback(
            Heap::stack_mut(Self::heap(this)),
            FunctionRef::<unsafe fn(usize)>::new::<
                ExecuteMainThreadWhileParkedClosure<Callback>,
                *mut ExecuteMainThreadWhileParkedClosure<Callback>,
            >(&mut ExecuteMainThreadWhileParkedClosure::<Callback> { this_: this, callback }),
        );
    }

    #[inline(always)]
    pub unsafe fn execute_background_thread_while_parked<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        FunctionRef<unsafe fn(usize)>: New<
                *mut ExecuteBackgroundThreadWhileParkedClosure<Callback>,
                ExecuteBackgroundThreadWhileParkedClosure<Callback>,
            >,
    {
        // DCHECK(!is_main_thread());
        Stack::set_marker_for_background_thread_and_callback(
            Heap::stack_mut(Self::heap(this)),
            ThreadId::current().to_integer(),
            FunctionRef::<unsafe fn(usize)>::new::<
                ExecuteBackgroundThreadWhileParkedClosure<Callback>,
                *mut ExecuteBackgroundThreadWhileParkedClosure<Callback>,
            >(&mut ExecuteBackgroundThreadWhileParkedClosure::<Callback> { this_: this, callback }),
        );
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
        rt::dcheck!(!local_heap.is_null());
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
        // DCHECK(AllowSafepoints::is_allowed());
        // DCHECK(IsSafeForConservativeStackScanning());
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
        // DCHECK(AllowSafepoints::is_allowed());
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

pub trait NewHandle<T, T_2>: Sized {
    unsafe fn new_handle(this: *mut PersistentHandles, obj: T) -> Handle<T_2>;
}

pub trait ToHandle<T, S>: Sized {
    unsafe fn to_handle(this: Self, out: *mut T) -> bool;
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

rt::forward!(LocalHeap as ApiPrivateSymbolTable: api_private_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> = Self::api_private_symbol_table);
rt::forward!(LocalHeap as ApiSymbolTable: api_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> = Self::api_symbol_table);
rt::forward!(LocalHeap as ArgumentsIteratorAccessor: arguments_iterator_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::arguments_iterator_accessor);
rt::forward!(LocalHeap as ArrayBufferDetachingProtector: array_buffer_detaching_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::array_buffer_detaching_protector);
rt::forward!(LocalHeap as ArrayBufferMutableProtector: array_buffer_mutable_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::array_buffer_mutable_protector);
rt::forward!(LocalHeap as ArrayFromAsyncArrayLikeOnFulfilledSharedFun: array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::array_from_async_array_like_on_fulfilled_shared_fun);
rt::forward!(LocalHeap as ArrayFromAsyncArrayLikeOnRejectedSharedFun: array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::array_from_async_array_like_on_rejected_shared_fun);
rt::forward!(LocalHeap as ArrayFromAsyncIterableOnFulfilledSharedFun: array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::array_from_async_iterable_on_fulfilled_shared_fun);
rt::forward!(LocalHeap as ArrayFromAsyncIterableOnRejectedSharedFun: array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::array_from_async_iterable_on_rejected_shared_fun);
rt::forward!(LocalHeap as ArrayIteratorProtector: array_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::array_iterator_protector);
rt::forward!(LocalHeap as ArrayLengthAccessor: array_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::array_length_accessor);
rt::forward!(LocalHeap as ArraySpeciesProtector: array_species_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::array_species_protector);
rt::forward!(LocalHeap as AsyncDisposableStackOnFulfilledSharedFun: async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_disposable_stack_on_fulfilled_shared_fun);
rt::forward!(LocalHeap as AsyncDisposableStackOnRejectedSharedFun: async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_disposable_stack_on_rejected_shared_fun);
rt::forward!(LocalHeap as AsyncDisposeFromSyncDisposeSharedFun: async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_dispose_from_sync_dispose_shared_fun);
rt::forward!(LocalHeap as AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun: async_from_sync_iterator_close_sync_and_rethrow_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_from_sync_iterator_close_sync_and_rethrow_shared_fun);
rt::forward!(LocalHeap as AsyncFunctionAwaitRejectClosureSharedFun: async_function_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_function_await_reject_closure_shared_fun);
rt::forward!(LocalHeap as AsyncFunctionAwaitResolveClosureSharedFun: async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_function_await_resolve_closure_shared_fun);
rt::forward!(LocalHeap as AsyncGeneratorAwaitRejectClosureSharedFun: async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_generator_await_reject_closure_shared_fun);
rt::forward!(LocalHeap as AsyncGeneratorAwaitResolveClosureSharedFun: async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_generator_await_resolve_closure_shared_fun);
rt::forward!(LocalHeap as AsyncGeneratorReturnClosedRejectClosureSharedFun: async_generator_return_closed_reject_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_generator_return_closed_reject_closure_shared_fun);
rt::forward!(LocalHeap as AsyncGeneratorReturnClosedResolveClosureSharedFun: async_generator_return_closed_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_generator_return_closed_resolve_closure_shared_fun);
rt::forward!(LocalHeap as AsyncGeneratorReturnResolveClosureSharedFun: async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_generator_return_resolve_closure_shared_fun);
rt::forward!(LocalHeap as AsyncGeneratorYieldWithAwaitResolveClosureSharedFun: async_generator_yield_with_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_generator_yield_with_await_resolve_closure_shared_fun);
rt::forward!(LocalHeap as AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun: async_iterator_prototype_async_dispose_resolve_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_iterator_prototype_async_dispose_resolve_closure_shared_fun);
rt::forward!(LocalHeap as AsyncIteratorValueUnwrapSharedFun: async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::async_iterator_value_unwrap_shared_fun);
rt::forward!(LocalHeap as BasicBlockProfilingData: basic_block_profiling_data(this: *mut Self) -> Tagged<ArrayList> = Self::basic_block_profiling_data);
rt::forward!(LocalHeap as BoundFunctionLengthAccessor: bound_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::bound_function_length_accessor);
rt::forward!(LocalHeap as BoundFunctionNameAccessor: bound_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::bound_function_name_accessor);
rt::forward!(LocalHeap as BuiltinsConstantsTable: builtins_constants_table(this: *mut Self) -> Tagged<FixedArray> = Self::builtins_constants_table);
rt::forward!(LocalHeap as CachedBigintDivisor: cached_bigint_divisor(this: *mut Self) -> TaggedObject = Self::cached_bigint_divisor);
rt::forward!(LocalHeap as ConstructStubCreateDeoptPcOffset: construct_stub_create_deopt_pc_offset(this: *mut Self) -> TaggedSmi = Self::construct_stub_create_deopt_pc_offset);
rt::forward!(LocalHeap as ConstructStubInvokeDeoptPcOffset: construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> TaggedSmi = Self::construct_stub_invoke_deopt_pc_offset);
rt::forward!(LocalHeap as CurrentMicrotask: current_microtask(this: *mut Self) -> TaggedHeapObject = Self::current_microtask);
rt::forward!(LocalHeap as DeoptPcOffsetAfterAdaptShadowStack: deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> TaggedSmi = Self::deopt_pc_offset_after_adapt_shadow_stack);
rt::forward!(LocalHeap as DetachedContexts: detached_contexts(this: *mut Self) -> Tagged<WeakArrayList> = Self::detached_contexts);
rt::forward!(LocalHeap as factory_base::DoubleStringCache: double_string_cache(this: *mut Self) -> Tagged<DoubleStringCache> = Self::double_string_cache);
rt::forward!(LocalHeap as EmptyProtectedFixedArray: empty_protected_fixed_array(this: *mut Self) -> Tagged<ProtectedFixedArray> = Self::empty_protected_fixed_array);
rt::forward!(LocalHeap as EmptyProtectedWeakFixedArray: empty_protected_weak_fixed_array(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> = Self::empty_protected_weak_fixed_array);
rt::forward!(LocalHeap as EmptyScript: empty_script(this: *mut Self) -> Tagged<Script> = Self::empty_script);
rt::forward!(LocalHeap as EmptyTrustedByteArray: empty_trusted_byte_array(this: *mut Self) -> Tagged<TrustedByteArray> = Self::empty_trusted_byte_array);
rt::forward!(LocalHeap as EmptyTrustedFixedArray: empty_trusted_fixed_array(this: *mut Self) -> Tagged<TrustedFixedArray> = Self::empty_trusted_fixed_array);
rt::forward!(LocalHeap as EmptyTrustedWeakFixedArray: empty_trusted_weak_fixed_array(this: *mut Self) -> Tagged<TrustedWeakFixedArray> = Self::empty_trusted_weak_fixed_array);
rt::forward!(LocalHeap as EmptyWasmDispatchTable: empty_wasm_dispatch_table(this: *mut Self) -> Tagged<WasmDispatchTable> = Self::empty_wasm_dispatch_table);
rt::forward!(LocalHeap as ErrorStackGetterFunTemplate: error_stack_getter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> = Self::error_stack_getter_fun_template);
rt::forward!(LocalHeap as ErrorStackSetterFunTemplate: error_stack_setter_fun_template(this: *mut Self) -> Tagged<FunctionTemplateInfo> = Self::error_stack_setter_fun_template);
rt::forward!(LocalHeap as FeedbackVectorsForProfilingTools: feedback_vectors_for_profiling_tools(this: *mut Self) -> TaggedObject = Self::feedback_vectors_for_profiling_tools);
rt::forward!(LocalHeap as FunctionLengthAccessor: function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::function_length_accessor);
rt::forward!(LocalHeap as FunctionNameAccessor: function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::function_name_accessor);
rt::forward!(LocalHeap as FunctionPrototypeAccessor: function_prototype_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::function_prototype_accessor);
rt::forward!(LocalHeap as FunctionsMarkedForDisabledEagerInlining: functions_marked_for_disabled_eager_inlining(this: *mut Self) -> TaggedObject = Self::functions_marked_for_disabled_eager_inlining);
rt::forward!(LocalHeap as FunctionsMarkedForManualOptimization: functions_marked_for_manual_optimization(this: *mut Self) -> TaggedObject = Self::functions_marked_for_manual_optimization);
rt::forward!(LocalHeap as InterpreterEntryReturnPcOffset: interpreter_entry_return_pc_offset(this: *mut Self) -> TaggedSmi = Self::interpreter_entry_return_pc_offset);
rt::forward!(LocalHeap as IsConcatSpreadableProtector: is_concat_spreadable_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::is_concat_spreadable_protector);
rt::forward!(LocalHeap as JsToWasmWrappers: js_to_wasm_wrappers(this: *mut Self) -> Tagged<ProtectedWeakFixedArray> = Self::js_to_wasm_wrappers);
rt::forward!(LocalHeap as LastDebuggingId: last_debugging_id(this: *mut Self) -> TaggedSmi = Self::last_debugging_id);
rt::forward!(LocalHeap as LastScriptId: last_script_id(this: *mut Self) -> TaggedSmi = Self::last_script_id);
rt::forward!(LocalHeap as LastStackTraceId: last_stack_trace_id(this: *mut Self) -> TaggedSmi = Self::last_stack_trace_id);
rt::forward!(LocalHeap as LazyClosureAccessor: lazy_closure_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::lazy_closure_accessor);
rt::forward!(LocalHeap as LocalsBlockListCache: locals_block_list_cache(this: *mut Self) -> TaggedHeapObject = Self::locals_block_list_cache);
rt::forward!(LocalHeap as MapIteratorProtector: map_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::map_iterator_protector);
rt::forward!(LocalHeap as MaterializedObjects: materialized_objects(this: *mut Self) -> Tagged<FixedArray> = Self::materialized_objects);
rt::forward!(LocalHeap as MegaDomProtector: mega_dom_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::mega_dom_protector);
rt::forward!(LocalHeap as MessageListeners: message_listeners(this: *mut Self) -> Tagged<ArrayList> = Self::message_listeners);
rt::forward!(LocalHeap as ModuleNamespacePropertyAccessor: module_namespace_property_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::module_namespace_property_accessor);
rt::forward!(LocalHeap as NextCachedBigintDivisor: next_cached_bigint_divisor(this: *mut Self) -> TaggedObject = Self::next_cached_bigint_divisor);
rt::forward!(LocalHeap as NextTemplateSerialNumber: next_template_serial_number(this: *mut Self) -> TaggedSmi = Self::next_template_serial_number);
rt::forward!(LocalHeap as NoDateTimeConfigurationChangeProtector: no_date_time_configuration_change_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::no_date_time_configuration_change_protector);
rt::forward!(LocalHeap as NoElementsProtector: no_elements_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::no_elements_protector);
rt::forward!(LocalHeap as NoProfilingProtector: no_profiling_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::no_profiling_protector);
rt::forward!(LocalHeap as NoUndetectableObjectsProtector: no_undetectable_objects_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::no_undetectable_objects_protector);
rt::forward!(LocalHeap as NumberStringNotRegexpLikeProtector: number_string_not_regexp_like_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::number_string_not_regexp_like_protector);
rt::forward!(LocalHeap as PromiseAllResolveElementClosureSharedFun: promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_all_resolve_element_closure_shared_fun);
rt::forward!(LocalHeap as PromiseAllSettledRejectElementClosureSharedFun: promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_all_settled_reject_element_closure_shared_fun);
rt::forward!(LocalHeap as PromiseAllSettledResolveElementClosureSharedFun: promise_all_settled_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_all_settled_resolve_element_closure_shared_fun);
rt::forward!(LocalHeap as PromiseAnyRejectElementClosureSharedFun: promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_any_reject_element_closure_shared_fun);
rt::forward!(LocalHeap as PromiseCapabilityDefaultRejectSharedFun: promise_capability_default_reject_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_capability_default_reject_shared_fun);
rt::forward!(LocalHeap as PromiseCapabilityDefaultResolveSharedFun: promise_capability_default_resolve_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_capability_default_resolve_shared_fun);
rt::forward!(LocalHeap as PromiseCatchFinallySharedFun: promise_catch_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_catch_finally_shared_fun);
rt::forward!(LocalHeap as PromiseGetCapabilitiesExecutorSharedFun: promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_get_capabilities_executor_shared_fun);
rt::forward!(LocalHeap as PromiseHookProtector: promise_hook_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::promise_hook_protector);
rt::forward!(LocalHeap as PromiseResolveProtector: promise_resolve_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::promise_resolve_protector);
rt::forward!(LocalHeap as PromiseSpeciesProtector: promise_species_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::promise_species_protector);
rt::forward!(LocalHeap as PromiseThenFinallySharedFun: promise_then_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_then_finally_shared_fun);
rt::forward!(LocalHeap as PromiseThenProtector: promise_then_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::promise_then_protector);
rt::forward!(LocalHeap as PromiseThrowerFinallySharedFun: promise_thrower_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_thrower_finally_shared_fun);
rt::forward!(LocalHeap as PromiseValueThunkFinallySharedFun: promise_value_thunk_finally_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::promise_value_thunk_finally_shared_fun);
rt::forward!(LocalHeap as ProxyRevokeSharedFun: proxy_revoke_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::proxy_revoke_shared_fun);
rt::forward!(LocalHeap as PublicSymbolTable: public_symbol_table(this: *mut Self) -> Tagged<RegisteredSymbolTable> = Self::public_symbol_table);
rt::forward!(LocalHeap as RegexpMatchGlobalAtomCache: regexp_match_global_atom_cache(this: *mut Self) -> Tagged<FixedArray> = Self::regexp_match_global_atom_cache);
rt::forward!(LocalHeap as RegexpMultipleCache: regexp_multiple_cache(this: *mut Self) -> Tagged<FixedArray> = Self::regexp_multiple_cache);
rt::forward!(LocalHeap as RegexpSpeciesProtector: regexp_species_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::regexp_species_protector);
rt::forward!(LocalHeap as RegexpSplitCache: regexp_split_cache(this: *mut Self) -> Tagged<FixedArray> = Self::regexp_split_cache);
rt::forward!(LocalHeap as ScriptList: script_list(this: *mut Self) -> Tagged<WeakArrayList> = Self::script_list);
rt::forward!(LocalHeap as SerializedGlobalProxySizes: serialized_global_proxy_sizes(this: *mut Self) -> Tagged<FixedArray> = Self::serialized_global_proxy_sizes);
rt::forward!(LocalHeap as SerializedObjects: serialized_objects(this: *mut Self) -> TaggedHeapObject = Self::serialized_objects);
rt::forward!(LocalHeap as SetIteratorProtector: set_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::set_iterator_protector);
rt::forward!(LocalHeap as ShadowRealmImportValueFulfilledSharedFun: shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::shadow_realm_import_value_fulfilled_shared_fun);
rt::forward!(LocalHeap as SharedWasmMemories: shared_wasm_memories(this: *mut Self) -> Tagged<WeakArrayList> = Self::shared_wasm_memories);
rt::forward!(LocalHeap as factory_base::SmiStringCache: smi_string_cache(this: *mut Self) -> Tagged<SmiStringCache> = Self::smi_string_cache);
rt::forward!(LocalHeap as SourceTextModuleExecuteAsyncModuleFulfilledSfi: source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::source_text_module_execute_async_module_fulfilled_sfi);
rt::forward!(LocalHeap as SourceTextModuleExecuteAsyncModuleRejectedSfi: source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Tagged<SharedFunctionInfo> = Self::source_text_module_execute_async_module_rejected_sfi);
rt::forward!(LocalHeap as StringIteratorProtector: string_iterator_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::string_iterator_protector);
rt::forward!(LocalHeap as StringLengthAccessor: string_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::string_length_accessor);
rt::forward!(LocalHeap as StringLengthProtector: string_length_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::string_length_protector);
rt::forward!(LocalHeap as StringSplitCache: string_split_cache(this: *mut Self) -> Tagged<FixedArray> = Self::string_split_cache);
rt::forward!(LocalHeap as StringWrapperToPrimitiveProtector: string_wrapper_to_primitive_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::string_wrapper_to_primitive_protector);
rt::forward!(LocalHeap as TypedArraySpeciesProtector: typed_array_species_protector(this: *mut Self) -> Tagged<PropertyCell> = Self::typed_array_species_protector);
rt::forward!(LocalHeap as ValueUnavailableAccessor: value_unavailable_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::value_unavailable_accessor);
rt::forward!(LocalHeap as WasmCanonicalRtts: wasm_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> = Self::wasm_canonical_rtts);
rt::forward!(LocalHeap as WasmSharedCanonicalRtts: wasm_shared_canonical_rtts(this: *mut Self) -> Tagged<WeakFixedArray> = Self::wasm_shared_canonical_rtts);
rt::forward!(LocalHeap as WeakRefsKeepDuringJob: weak_refs_keep_during_job(this: *mut Self) -> TaggedHeapObject = Self::weak_refs_keep_during_job);
rt::forward!(LocalHeap as WrappedFunctionLengthAccessor: wrapped_function_length_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::wrapped_function_length_accessor);
rt::forward!(LocalHeap as WrappedFunctionNameAccessor: wrapped_function_name_accessor(this: *mut Self) -> Tagged<AccessorInfo> = Self::wrapped_function_name_accessor);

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

pub trait Call: Sized {
    unsafe fn call(this: *const Self, parked: *const ParkedScope);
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
        Callback: local_isolate::Call,
    {
        LocalHeap::park_and_execute_callback((*this).this_, (*this).callback);
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self)
    where
        Callback: Call,
    {
        LocalHeap::park_and_execute_callback_2((*this).this_, (*this).callback);
    }
}

impl<Callback: Copy> Call_5 for ExecuteWhileParkedClosure<Callback>
where
    Callback: local_isolate::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self) { ExecuteWhileParkedClosure::<Callback>::call(this) }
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
        Callback: local_isolate::Call,
    {
        LocalHeap::park_and_execute_callback((*this).this_, (*this).callback);
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self)
    where
        Callback: Call,
    {
        LocalHeap::park_and_execute_callback_2((*this).this_, (*this).callback);
    }
}

impl<Callback: Copy> Call_5 for ExecuteMainThreadWhileParkedClosure<Callback>
where
    Callback: local_isolate::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self) { ExecuteMainThreadWhileParkedClosure::<Callback>::call(this) }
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
        Callback: local_isolate::Call,
    {
        LocalHeap::park_and_execute_callback((*this).this_, (*this).callback);
    }
}

impl<Callback: Copy> Call_5 for ExecuteBackgroundThreadWhileParkedClosure<Callback>
where
    Callback: local_isolate::Call,
{
    #[inline(always)]
    unsafe fn call(this: *mut Self) { ExecuteBackgroundThreadWhileParkedClosure::<Callback>::call(this) }
}

impl SetCurrentLocalHeapScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self::from_local_heap(Isolate::main_thread_local_heap(isolate)) }

    #[inline]
    pub unsafe fn from_local_heap(local_heap: *mut LocalHeap) -> Self {
        let this = Self { saved_local_heap: LocalHeap::try_get_current() };
        rt::dcheck!(!local_heap.is_null());
        LocalHeap::set_current(local_heap);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalHeap::set_current((*this).saved_local_heap); }
}

rt::thread_local! { pub static G_CURRENT_LOCAL_HEAP: *mut LocalHeap; }

impl LocalHeap {
    pub unsafe fn set_current(local_heap: *mut Self) { *G_CURRENT_LOCAL_HEAP.p() = local_heap; }

    #[cfg(not(feature = "libv8.so"))]
    /// The parameter `stack_start` is only used for stack-allocated instances,
    /// where `kind == ThreadKind::Background`.
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        kind: ThreadKind,
        mut persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        mut stack_start: StackSlot,
    ) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        (*this).heap = heap;
        _ = PtrComprCageAccessScope::new(Heap::isolate(heap));
        (*this).is_main_thread = matches!(kind, ThreadKind::Main);
        (*this).state = AtomicThreadState::new(LocalHeapThreadState::parked());
        (*this).allocation_failed = false;
        (*this).nested_parked_scopes = 0;
        (*this).saved_current_local_heap = ptr::null_mut();
        (*this).saved_current_isolate = ptr::null_mut();
        (*this).prev = ptr::null_mut();
        (*this).next = ptr::null_mut();
        let p = rt::operator_new(size_of::<LocalHandles>()) as *mut LocalHandles;
        LocalHandles::construct(p);
        (*this).handles = unique_ptr::with_ptr(p);
        (*this).persistent_handles = unique_ptr::new_move(&raw mut persistent_handles);
        (*this).marking_barrier = unique_ptr::new();
        (*this).boostable_priority = unique_ptr::new();
        (*this).gc_epilogue_callbacks = GCCallbacksInSafepoint::new();
        SmallVector::construct::<{ INLINE_SIZE_4 }>(&raw mut (*this).roots_providers);
        HeapAllocator::construct(&raw mut (*this).heap_allocator, this);
        (*this).saved_marking_barrier = ptr::null_mut();
        Stack::construct(&raw mut (*this).stack);
        (*this).stack_start_scope = OptionalStackStartScope::new();
        // DCHECK_IMPLIES(!is_main_thread(), (v8_flags.concurrent_builtin_generation &&
        //     heap->isolate()->is_generating_embedded_builtins()) || heap->deserialization_complete());
        if !Self::is_main_thread(this) {
            HeapAllocator::setup(&raw mut (*this).heap_allocator);
            Self::set_up_marking_barrier(this);
            unique_ptr::assign_move::<(), (), ()>(
                &raw mut (*this).boostable_priority,
                &mut rt::scoped(Platform::create_boostable_priority_scope(V8::get_current_platform())).0,
            );
        }
        IsolateSafepoint::add_local_heap(Heap::safepoint((*this).heap), this, move || {
            if !Self::is_main_thread(this) {
                (*this).saved_marking_barrier = WriteBarrier::set_for_thread((*this).marking_barrier.get());
                if IncrementalMarking::is_marking(Heap::incremental_marking((*this).heap)) {
                    MarkingBarrier::activate(
                        (*this).marking_barrier.arrow(),
                        IncrementalMarking::is_compacting(Heap::incremental_marking((*this).heap)),
                        IncrementalMarking::marking_mode(Heap::incremental_marking((*this).heap)),
                    );
                }
                Self::set_up_shared_marking(this);
            }
        });
        (*this).persistent_handles.to_bool();
        if !Self::is_main_thread(this) {
            rt::dcheck!(Stack::is_on_stack(this as *const rt::c_void));
            (*this).saved_current_local_heap = Self::try_get_current();
            // Set the stack start for the outermost background `LocalHeap` on this
            // thread. When `saved_current_local_heap->is_main_thread()` is true, a
            // parked main thread is constructing a background `LocalHeap` (whose
            // segment in `Stack::background_stacks` is separate from the main thread's
            // `Stack::current_segment`). For nested background `LocalHeap`s, keep the
            // outermost stack start because `Stack::background_stacks` only stores a
            // single segment per thread.
            if (*this).saved_current_local_heap.is_null() || Self::is_main_thread((*this).saved_current_local_heap) {
                OptionalStackStartScope::emplace_stack_slot(&raw mut (*this).stack_start_scope, &raw mut stack_start);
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

    pub unsafe fn destroy(this: *mut Self) {
        // Park thread since removing the local heap could block.
        Self::ensure_parked_before_destruction(this);
        IsolateSafepoint::remove_local_heap(Heap::safepoint((*this).heap), this, move || {
            Self::free_linear_allocation_areas(this);
            if !Self::is_main_thread(this) {
                MarkingBarrier::publish_if_needed((*this).marking_barrier.arrow());
                MarkingBarrier::publish_shared_if_needed((*this).marking_barrier.arrow());
                WriteBarrier::set_for_thread((*this).saved_marking_barrier);
                // DCHECK_EQ(overwritten, marking_barrier.get());
            }
        });
        if !Self::is_main_thread(this) {
            rt::dcheck!(Isolate::Current() == Heap::isolate((*this).heap));
            Isolate::set_current((*this).saved_current_isolate);
            rt::dcheck!(Self::current() == this);
            Self::set_current((*this).saved_current_local_heap);
        }
        // DCHECK(gc_epilogue_callbacks.IsEmpty());
        OptionalStackStartScope::destroy(&raw mut (*this).stack_start_scope);
        Stack::destroy(&raw mut (*this).stack);
        HeapAllocator::destroy(&raw mut (*this).heap_allocator);
        SmallVector::destroy(&raw mut (*this).roots_providers);
        GCCallbacksInSafepoint::destroy(&raw mut (*this).gc_epilogue_callbacks);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).boostable_priority);
        unique_ptr::<MarkingBarrier, default_delete<MarkingBarrier>>::destroy_2::<()>(&raw mut (*this).marking_barrier);
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(
            &raw mut (*this).persistent_handles,
        );
        unique_ptr::<LocalHandles, default_delete<LocalHandles>>::destroy_2::<()>(&raw mut (*this).handles);
    }

    /// Used to make SetupMainThread() available to unit tests.
    pub unsafe fn set_up_main_thread_for_testing(this: *mut Self) {
        Self::unpark(this);
        rt::dcheck!(Self::is_main_thread(this));
        rt::dcheck!(Self::is_running(this));
        HeapAllocator::setup(&raw mut (*this).heap_allocator);
        Self::set_up_marking_barrier(this);
        Self::set_up_shared_marking(this);
    }

    /// Set up this LocalHeap as main thread.
    pub unsafe fn set_up_main_thread(this: *mut Self) {
        rt::dcheck!(Self::is_main_thread(this));
        rt::dcheck!(Self::is_running(this));
        HeapAllocator::setup(&raw mut (*this).heap_allocator);
        Self::set_up_marking_barrier(this);
        Self::set_up_shared_marking(this);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn boost_priority(this: *mut Self) {
        if (*this).boostable_priority.to_bool() {
            ScopedBoostablePriority::boost_priority((*this).boostable_priority.arrow());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn reset_priority(this: *mut Self) {
        if (*this).boostable_priority.to_bool() {
            ScopedBoostablePriority::reset((*this).boostable_priority.arrow());
        }
    }

    pub unsafe fn set_up_marking_barrier(this: *mut Self) {
        // DCHECK_NULL(marking_barrier);
        unique_ptr::assign_move_unique_ptr(
            &raw mut (*this).marking_barrier,
            &mut rt::scoped(make_unique_4::<MarkingBarrier, _>(this)).0,
        );
    }

    pub unsafe fn set_up_shared_marking(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        if Isolate::has_shared_space(isolate) && !Isolate::is_shared_space_isolate(isolate) {
            if IncrementalMarking::is_major_marking(Heap::incremental_marking(Isolate::heap_mut(
                Isolate::shared_space_isolate(isolate),
            ))) {
                MarkingBarrier::activate_shared((*this).marking_barrier.arrow());
            }
        }
    }

    pub unsafe fn ensure_persistent_handles(this: *mut Self) {
        if !(*this).persistent_handles.to_bool() {
            unique_ptr::assign_move_unique_ptr(
                &raw mut (*this).persistent_handles,
                &mut rt::scoped(Isolate::new_persistent_handles(Heap::isolate((*this).heap))).0,
            );
        }
    }

    pub unsafe fn attach_persistent_handles(
        this: *mut Self,
        mut persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    ) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        // DCHECK_NULL(persistent_handles);
        unique_ptr::assign_move_unique_ptr(&raw mut (*this).persistent_handles, &raw mut persistent_handles);
    }

    pub unsafe fn detach_persistent_handles(
        this: *mut Self,
    ) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        (*this).persistent_handles.to_bool();
        unique_ptr::new_move(&raw mut (*this).persistent_handles)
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
            rt::dcheck!(current_state.is_running());
            if Self::is_main_thread(this) {
                rt::dcheck!(current_state.is_safepoint_requested() || current_state.is_collection_requested());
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
                    rt::dcheck!(!current_state.is_safepoint_requested());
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
                rt::dcheck!(current_state.is_safepoint_requested());
                rt::dcheck!(!current_state.is_collection_requested());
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
            rt::dcheck!(current_state.is_parked());
            if Self::is_main_thread(this) {
                rt::dcheck!(current_state.is_safepoint_requested() || current_state.is_collection_requested());
                if current_state.is_safepoint_requested() {
                    Self::sleep_in_unpark(this);
                    continue;
                }
                if current_state.is_collection_requested() {
                    rt::dcheck!(!current_state.is_safepoint_requested());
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
                rt::dcheck!(current_state.is_safepoint_requested());
                rt::dcheck!(!current_state.is_collection_requested());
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

    // DCHECK_IMPLIES(!is_main_thread(), is_parked());
    pub unsafe fn ensure_parked_before_destruction(this: *mut Self) {}

    pub unsafe fn safepoint_slow_path(this: *mut Self) {
        let current_state = AtomicThreadState::load_relaxed(&raw const (*this).state);
        rt::dcheck!(current_state.is_running());
        if Self::is_main_thread(this) {
            rt::dcheck!(current_state.is_safepoint_requested() || current_state.is_collection_requested());
            if current_state.is_safepoint_requested() {
                Self::sleep_in_safepoint(this);
            }
            if current_state.is_collection_requested() {
                Heap::perform_requested_gc((*this).heap, this);
            }
        } else {
            rt::dcheck!(current_state.is_safepoint_requested());
            rt::dcheck!(!current_state.is_collection_requested());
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
        Self::execute_with_stack_marker(this, SleepInSafepointClosure { this_: this });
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
        rt::scoped!(OptionalIgnoreLocalGCRequests, ignore_gc_requests = OptionalIgnoreLocalGCRequests::new());
        if LocalHeap::is_main_thread((*this).this_) {
            OptionalIgnoreLocalGCRequests::emplace_with_arg(
                &raw mut ignore_gc_requests,
                &mut LocalHeap::heap((*this).this_),
            );
        }
        LocalHeap::unpark((*this).this_);
    }
}

rt::forward!(SleepInSafepointClosure as Call_2: call(this: *const Self) = Self::call);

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

    #[cfg(not(feature = "libv8.so"))]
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
        rt::dcheck!(Self::is_running(this));
        GCCallbacksInSafepoint::add(&raw mut (*this).gc_epilogue_callbacks, callback, data, gc_type);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_gc_epilogue_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        rt::dcheck!(Self::is_running(this));
        GCCallbacksInSafepoint::remove(&raw mut (*this).gc_epilogue_callbacks, callback, data);
    }

    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor) {
        LocalHandles::iterate((*this).handles.arrow(), visitor);
        for provider in rt::values(
            SmallVector::begin_mut(&raw mut (*this).roots_providers),
            SmallVector::end_mut(&raw mut (*this).roots_providers),
        ) {
            GCRootsProvider::iterate(provider, visitor);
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
        clear_recorded_slots: ClearRecordedSlots,
    ) {
        Heap::notify_object_size_change(Self::heap(this), object, old_size, new_size, clear_recorded_slots);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/local_heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
