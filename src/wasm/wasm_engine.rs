// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-engine.cc, src/wasm/wasm-engine.h

use crate::include::v8_isolate;
use crate::include::v8_callbacks::{GCCallbackFlags, GCType, GC_TYPE_MARK_SWEEP_COMPACT};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::include::v8_maybe::{New, NewWithZone};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_platform::{Task, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::{map, unordered_map};
use crate::lib::algorithm::any_of;
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl,
    atomic, memory_order_,
};
use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, lt_strong_ordering_2};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{MapIteratorNativeModule, MapNativeModule, ne};
use crate::lib::memory::{
    DefaultDeleteArray, allocator, default_delete, eq_unique_ptr, eq_value_ptrrtcvoid, make_shared, make_unique,
    shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::{
    NULLOPT_STATIC, OptionalMoveBaseNativeModule, OptionalStorageBaseNativeModule, nullopt_t, optional,
};
use crate::lib::set::SetNativeModule;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_133_VALUE, SOURCE_LOCATION_IMPL_253_VALUE, SOURCE_LOCATION_IMPL_257_VALUE,
    SOURCE_LOCATION_IMPL_644_VALUE, source_location,
};
use crate::lib::span::span;
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::__tree_node;
use crate::lib::unordered_map::{
    UnorderedMapAsyncCompileJob, UnorderedMapCodeToLogPerModule, UnorderedMapIsolateInfo, UnorderedMapNativeModuleInfo,
    UnorderedMapWasmCode, UnorderedMapWasmGCForegroundTask, UnorderedMapWeakScriptHandle, eq_hash_const_iterator,
};
use crate::lib::unordered_set::{UnorderedSetIsolate, UnorderedSetNativeModule, UnorderedSetWasmCode};
use crate::lib::utility::{PairNativeModuleCacheKeyConst, PairTaskRunner, make_pair};
use crate::lib::vector::{
    VectorAsyncCompileJob, VectorNativeModulePair, VectorNativeModuleSharedPtr, VectorNativeModuleWeakPtr, vector,
};
use crate::opaque::ValueTypeNativeModule;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{check_eq, cmp_ne_impl_2, fatal, v8_fatal};
use crate::src::base::memory::memory;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_vector::{NewWithObject, SmallVector};
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{Vector, vector_of, vector_of_vector_2, vector_of_with_size};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::common::globals::{AllocationType, MAX_INT, MAX_UINT32, ScriptEventType};
use crate::src::compiler::wasm_call_descriptors::WasmCallDescriptors;
use crate::src::copies::base::logging::cmp_eq_impl_lhs_thread_id;
use crate::src::copies::lib::memory::{
    make_unique_isolate_info, make_unique_log_codes_task, make_unique_wasm_gc_foreground_task,
    make_unique_with_args_clear_weak_script_handle_task, make_unique_with_args_native_module_info,
};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::unordered_set::erase_if;
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::diagnostics::compilation_statistics::{
    AsPrintableStatistics, CompilationStatistics, print_as_printable_statistics,
};
use crate::src::execution::frames::{FirstStackOnly, StackFrame, StackFrameIterator, WasmFrame, WasmStackEntryFrame};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::ThreadVisitor;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, DirectHandleString, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::init::v8::V8;
use crate::src::logging::counters::Counters;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManaged;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::script::{Script, ScriptCompilationState, ScriptType};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::module_compiler::{AsyncCompileJob, compile_to_native_module, validate_and_set_builtin_imports};
use crate::src::wasm::module_decoder::{DecodingMethod, decode_wasm_module_isolate};
use crate::src::wasm::module_instantiate::instantiate_to_instance_object;
use crate::src::wasm::names_provider::CanonicalTypeNamesProvider;
use crate::src::wasm::pgo::{ProfileInformation, load_profile_from_file};
use crate::src::wasm::std_object_sizes::{content_size, content_size_map_2, content_size_unordered_set};
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::{
    NativeModule, RemoveFilter, WasmCode, WasmCodeKind, WasmCodeManager, WasmCodeRefScope,
};
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, OSR_TARGET_OFFSET, SectionCode, UNKNOWN_SECTION_CODE, WASM_PAGE_SIZE,
};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::WasmImportWrapperCache;
use crate::src::wasm::wasm_limits::{
    V8_MAX_WASM_MEMORY32_PAGES, V8_MAX_WASM_MEMORY64_PAGES, V8_MAX_WASM_MODULE_SIZE, V8_MAX_WASM_TABLE_INIT_ENTRIES,
    V8_MAX_WASM_TABLE_SIZE,
};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmDebugSymbolsType, WasmModule, get_wire_bytes_hash};
use crate::src::wasm::wasm_objects::{InternalizeString, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_result::{ErrorThrower, Result, WasmError};
use crate::src::wasm::wasm_stack_wrapper_cache::WasmStackEntryWrapperCache;
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier};
use crate::src::zone::accounting_allocator::{AccountingAllocator, TracingAccountingAllocator};
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{__policy_storage, function};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationResultResolver {
    pub vptr: Ptr<rt::Table>,
}

impl CompilationResultResolver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(COMPILATION_RESULT_RESOLVER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn on_compilation_succeeded(&self, result: DirectHandle<WasmModuleObject>) {
        ((*self.p().cast::<Ptr<CompilationResultResolverVtable>>()).on_compilation_succeeded)(
            self.p().raw(),
            rt::same_bytes(result),
        )
    }

    #[inline(always)]
    pub unsafe fn on_compilation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        ((*self.p().cast::<Ptr<CompilationResultResolverVtable>>()).on_compilation_failed)(
            self.p().raw(),
            rt::same_bytes(error_reason),
        )
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationResultResolverVtable {
    pub on_compilation_succeeded: unsafe fn(*mut CompilationResultResolver, usize),
    pub on_compilation_failed: unsafe fn(*mut CompilationResultResolver, usize),
    pub destroy: unsafe fn(*mut CompilationResultResolver),
    pub delete: unsafe fn(*mut CompilationResultResolver),
}

pub static COMPILATION_RESULT_RESOLVER_VTABLE: rt::Const<(rt::VTable<CompilationResultResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilationResultResolverVtable {
            on_compilation_succeeded: |p0, p1| rt::pure_virtual(),
            on_compilation_failed: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiationResultResolver {
    pub vptr: Ptr<rt::Table>,
}

impl InstantiationResultResolver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(INSTANTIATION_RESULT_RESOLVER_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn on_instantiation_succeeded(&self, result: DirectHandle<WasmInstanceObject>) {
        ((*self.p().cast::<Ptr<InstantiationResultResolverVtable>>()).on_instantiation_succeeded)(
            self.p().raw(),
            rt::same_bytes(result),
        )
    }

    #[inline(always)]
    pub unsafe fn on_instantiation_failed(&self, error_reason: DirectHandle<JSAny, Handle<JSAny>>) {
        ((*self.p().cast::<Ptr<InstantiationResultResolverVtable>>()).on_instantiation_failed)(
            self.p().raw(),
            rt::same_bytes(error_reason),
        )
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<InstantiationResultResolverVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiationResultResolverVtable {
    pub on_instantiation_succeeded: unsafe fn(*mut InstantiationResultResolver, usize),
    pub on_instantiation_failed: unsafe fn(*mut InstantiationResultResolver, usize),
    pub destroy: unsafe fn(*mut InstantiationResultResolver),
    pub delete: unsafe fn(*mut InstantiationResultResolver),
}

pub static INSTANTIATION_RESULT_RESOLVER_VTABLE: rt::Const<(rt::VTable<InstantiationResultResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InstantiationResultResolverVtable {
            on_instantiation_succeeded: |p0, p1| rt::pure_virtual(),
            on_instantiation_failed: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

/// Native modules cached by their wire bytes and compile-time imports.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleCache {
    /// Each key points to the corresponding native module's wire bytes, so they
    /// should always be valid as long as the native module is alive.  When
    /// the native module dies, {free_native_module} deletes the entry from the
    /// map, so that we do not leave any dangling key pointing to an expired
    /// weak_ptr. This also serves as a way to regularly clean up the map, which
    /// would otherwise accumulate expired entries.
    /// A {nullopt} value is inserted to indicate that this native module is
    /// currently being created in some thread, and that other threads should wait
    /// before trying to get it from the cache.
    /// By contrast, an expired {weak_ptr} indicates that the native module died
    /// and will soon be cleaned up from the cache.
    pub map: MapNativeModule,
    pub mutex: Mutex,
    /// This condition variable is used to synchronize threads compiling the same
    /// module. Only one thread will create the {NativeModule}. Other threads
    /// will wait on this variable until the first thread wakes them up.
    pub cache_cv: ConditionVariable,
}

impl NativeModuleCache {
    #[inline]
    pub unsafe fn construct(&self) {
        self.map.construct();
        self.mutex.construct();
        self.cache_cv.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.cache_cv.destroy();
        self.mutex.destroy();
        self.map.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleCacheKey {
    /// Store the prefix hash as part of the key for faster lookup, and to
    /// quickly check existing prefixes for streaming compilation.
    pub prefix_hash: usize,
    pub enabled_features: WasmEnabledFeatures,
    pub compile_imports: CompileTimeImports,
    pub bytes: Vector<u8>,
}

impl NativeModuleCacheKey {
    #[inline]
    pub unsafe fn construct(
        &self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        bytes: Ptr<Vector<u8>>,
    ) {
        self.m().prefix_hash = prefix_hash;
        self.m().enabled_features = enabled_features;
        self.compile_imports.construct_move(compile_imports);
        self.m().bytes = *bytes;
    }

    #[inline]
    pub unsafe fn lt(&self, other: Ptr<Self>) -> bool {
        if self.prefix_hash != other.prefix_hash {
            // Streaming keys have empty bytes, so we only check this invariant
            // when both keys have full bytes.
            // DCHECK_IMPLIES(!bytes.empty() && !other.bytes.empty(), bytes != other.bytes);
            return self.prefix_hash < other.prefix_hash;
        }
        if self.bytes.size() != other.bytes.size() {
            return self.bytes.size() < other.bytes.size();
        }
        let cmp = self.enabled_features.cmp(other.enabled_features.base);
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return lt_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 });
        }
        let cmp = self.compile_imports.cmp(other.compile_imports.p());
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return lt_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 });
        }
        // Fast path when the base pointers are the same.
        // Also handles the {nullptr} case which would be UB for memcmp.
        if self.bytes.begin() == other.bytes.begin() {
            rt::dcheck!(self.prefix_hash == other.prefix_hash);
            return false;
        }
        // DCHECK_NOT_NULL(bytes.begin());
        // DCHECK_NOT_NULL(other.bytes.begin());
        rt::memcmp(self.bytes.begin().cast::<rt::c_void>(), other.bytes.begin().cast::<rt::c_void>(), self.bytes.size())
            < 0
    }
}

impl rt::Destroy for NativeModuleCacheKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleCacheKey) { NativeModuleCacheKey::destroy(&*this) }
}

impl NativeModuleCacheKey {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            prefix_hash: other.prefix_hash,
            enabled_features: other.enabled_features,
            compile_imports: CompileTimeImports::new_copy(other.compile_imports.p()),
            bytes: other.bytes,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.compile_imports.destroy(); }
}

rt::forward!(NativeModuleCacheKey as NewWithZone<Ptr<NativeModuleCacheKey>, false, (), (), (), false>: new(other: Ptr<NativeModuleCacheKey>) -> Self = Self::new_copy);

/// The central data structure that represents an engine instance capable of
/// loading, instantiating, and executing Wasm code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine {
    pub allocator: TracingAccountingAllocator,
    pub next_compilation_id: atomic<i32, __atomic_base<i32>>,
    /// Counter for number of times a deopt was executed.
    pub deopts_executed: atomic<i32, __atomic_base<i32>>,
    pub type_canonicalizer: TypeCanonicalizer,
    pub call_descriptors: WasmCallDescriptors,
    /// This mutex protects all information which is mutated concurrently or
    /// fields that are initialized lazily on the first access.
    pub mutex: Mutex,
    //
    // Protected by {mutex}:
    /// We use an AsyncCompileJob as the key for itself so that we can delete the
    /// job from the map when it is finished.
    pub async_compile_jobs: UnorderedMapAsyncCompileJob,
    pub compilation_stats: shared_ptr<CompilationStatistics>,
    pub code_tracer: unique_ptr<CodeTracer, default_delete<CodeTracer>>,
    /// Set of isolates which use this WasmEngine.
    pub isolates: UnorderedMapIsolateInfo,
    /// Set of native modules managed by this engine.
    pub native_modules: UnorderedMapNativeModuleInfo,
    pub operations_barrier: shared_ptr<OperationsBarrier>,
    /// Store the number of isolates which have code logging enabled. This is then
    /// used for a fast-path to avoid taking the mutex and iterating Isolates.
    pub num_isolates_with_code_logging: atomic<usize, __atomic_base<usize>>,
    /// Size of code that became dead since the last GC. If this exceeds a certain
    /// threshold, a new GC is triggered.
    pub new_potentially_dead_code_size: usize,
    /// Set of potentially dead code. This set holds one ref for each code object,
    /// until code is detected to be really dead. At that point, the ref count is
    /// decremented and code is removed from the set.
    pub potentially_dead_code: UnorderedSetWasmCode,
    pub num_code_gcs_triggered: i8,
    /// If an engine-wide GC is currently running, this pointer stores information
    /// about that.
    pub current_gc_info: unique_ptr<CurrentGCInfo, default_delete<CurrentGCInfo>>,
    pub native_module_cache: NativeModuleCache,
}

impl WasmEngine {
    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<AccountingAllocator> { self.allocator.p().cast() }

    #[inline]
    pub unsafe fn type_canonicalizer(&self) -> Ptr<TypeCanonicalizer> { self.type_canonicalizer.p() }

    #[inline]
    pub unsafe fn call_descriptors(&self) -> Ptr<WasmCallDescriptors> { self.call_descriptors.p() }

    /// Set the {had_nondeterminism} flag.
    #[inline]
    pub unsafe fn set_had_nondeterminism() {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &*HAD_NONDETERMINISM.p(),
            true,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Clear the {had_nondeterminism} flag and return whether nondeterminism was
    /// detected before clearing.
    #[inline]
    pub unsafe fn clear_nondeterminism() -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &*HAD_NONDETERMINISM.p(),
            false,
            MEMORY_ORDER_RELAXED,
        )
    }
}

macro_rules! trace_code_gc {
    ($a:expr, $a_2:expr, $text:literal) => {
        if crate::src::flags::flags::V8_FLAGS.trace_wasm_code_gc.to_value() {
            crate::src::utils::utils::printf($text.p(), rt::va!($a, $a_2));
        }
    };
}
pub(crate) use trace_code_gc;

/// This class exists in order to solve a shutdown ordering problem.
/// The basic situation is that the process-global WasmEngine has, for each
/// Isolate that it knows about, a map from NativeModule to Script, using
/// WeakScriptHandles to make sure that the NativeModules, which are shared
/// across the process, don't keep the (Isolate-specific) Scripts alive.
/// In the other direction, the Scripts keep the NativeModule alive, IOW
/// usually the Scripts die first, and the WeakScriptHandles are cleared
/// before being freed.
/// In case of Isolate shutdown (or other corner cases like debugging), it can
/// happen that the NativeModule dies first, so the WeakScriptHandles are no
/// longer needed and should be destroyed. That can only happen on the main
/// thread of the Isolate they belong to, whereas the last thread that releases a
/// NativeModule might be any other thread, so we post a
/// ClearWeakScriptHandleTask to that isolate's foreground task runner.
/// In case of Isolate shutdown at an inconvenient moment, this task runner can
/// destroy all waiting tasks; and *afterwards* global handles are freed, which
/// writes to the memory location backing the handle, so this bit of memory must
/// not be owned by (and die with) the ClearWeakScriptHandleTask.
/// The solution is this class here: its instances form a linked list owned by
/// the Isolate to which the referenced Scripts belong. Its name refers to the
/// fact that it stores global handles that used to have a purpose but are now
/// just waiting for the right thread to destroy them.
/// If the ClearWeakScriptHandleTask gets to run (i.e. in the regular case),
/// it destroys the weak global handle and then the WasmOrphanedGlobalHandle
/// container, removing it from the isolate's list.
/// If the ClearWeakScriptHandleTask is destroyed before it runs, the isolate's
/// list of WasmOrphanedGlobalHandles isn't modified, so the indirection cell
/// is still around when all remaining global handles are freed; nevertheless
/// it won't leak because the Isolate owns it and will free it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOrphanedGlobalHandle {
    /// This is a doubly linked list with a twist: the {next} pointer is just
    /// what you would expect, whereas {prev_ptr} points at the slot inside
    /// the previous element that's pointing at the current element. The purpose
    /// of this design is to make it possible for the previous element to be
    /// the {Isolate::wasm_orphaned_handle} field, without requiring any
    /// special-casing in the insert and delete operations.
    pub next: Ptr<WasmOrphanedGlobalHandle>,
    pub prev_ptr: Ptr<Ptr<WasmOrphanedGlobalHandle>>,
    pub location: unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>>,
}

impl WasmOrphanedGlobalHandle {
    #[inline]
    pub unsafe fn destroy(&self) { self.location.destroy_2(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { next: Ptr::null(), prev_ptr: Ptr::null(), location: unique_ptr::new() } }

    #[inline]
    pub unsafe fn initialize_location(&self, mut location: unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>>) {
        let _location = rt::guard(location.p());
        self.location.assign_move_unique_ptr_move(location.p());
    }

    #[inline]
    pub unsafe fn destroy_with_that(that: Ptr<Self>) {
        // Destroy the global handle if it still exists.
        let location = that.location.get();
        if !location.is_null() {
            GlobalHandles::destroy_with_location(*location);
        }
        that.location.reset_ptr(Ptr::null());
        // Unlink and free the container.
        *that.prev_ptr.m() = that.next;
        if !that.next.is_null() {
            that.next.m().prev_ptr = that.prev_ptr;
        }
        // This function could be a non-static method, but then the next line
        // would read "delete this", which is UB.
        if !that.is_null() {
            that.destroy();
            rt::operator_delete(that.cast::<rt::c_void>());
        }
    }
}

pub static HAD_NONDETERMINISM: rt::Global<AtomicBool> = rt::Global::zeroed();

impl WasmEngine {
    pub unsafe fn new_orphaned_global_handle(
        pointer: Ptr<Ptr<WasmOrphanedGlobalHandle>>,
    ) -> Ptr<WasmOrphanedGlobalHandle> {
        // No need for additional locking: this is only ever called indirectly
        // from {WasmEngine::clear_weak_script_handle()}, which holds the engine-wide
        // {mutex}.
        let orphan = rt::new_at(
            rt::operator_new(size_of::<WasmOrphanedGlobalHandle>()).cast::<WasmOrphanedGlobalHandle>(),
            WasmOrphanedGlobalHandle::new(),
        );
        orphan.m().next = *pointer;
        orphan.m().prev_ptr = pointer;
        if !orphan.next.is_null() {
            orphan.next.m().prev_ptr = orphan.next.p();
        }
        *pointer.m() = orphan;
        orphan
    }

    pub unsafe fn destroy_orphaned_global_handle(&self, that: Ptr<WasmOrphanedGlobalHandle>) {
        // Acquire the lock because updating the linked list must not happen
        // concurrently with {new_orphaned_global_handle} inserting a node.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        WasmOrphanedGlobalHandle::destroy_with_that(that);
    }

    pub unsafe fn free_all_orphaned_global_handles(mut start: Ptr<WasmOrphanedGlobalHandle>) {
        // This is meant to be called from ~Isolate, so we no longer care about
        // maintaining invariants: the only task is to free memory to prevent leaks.
        while !start.is_null() {
            let next = start.next;
            if !start.is_null() {
                start.destroy();
                rt::operator_delete(start.cast::<rt::c_void>());
            }
            start = next;
        }
    }

    pub unsafe fn native_module_count(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.native_modules.size()
    }
}

/// A task to log a set of {WasmCode} objects in an isolate. It does not own any
/// data itself, since it is owned by the platform, so lifetime is not really
/// bound to the wasm engine.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogCodesTask {
    pub base: CancelableTask,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(LogCodesTask, base: CancelableTask);

impl LogCodesTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LogCodesTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(LOG_CODES_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(LOG_CODES_TASK_VTABLE, 1));
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn run_internal(&self) { get_wasm_engine().log_outstanding_codes_for_isolate(self.isolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogCodesTaskVtable {
    pub destroy: unsafe fn(*mut LogCodesTask),
    pub delete: unsafe fn(*mut LogCodesTask),
    pub run: unsafe fn(*mut LogCodesTask),
    pub run_internal: unsafe fn(*mut LogCodesTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static LOG_CODES_TASK_VTABLE: rt::Const<(rt::VTable<LogCodesTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: LogCodesTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
                run_internal: |p0| unsafe { (*p0).run_internal() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(LogCodesTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(LogCodesTask, base.base_task))
                        .cast::<LogCodesTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(LogCodesTask, base.base_task))
                        .cast::<LogCodesTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)).cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

pub unsafe fn check_no_archived_threads(isolate: Ptr<Isolate>) {
    let mut archived_threads_visitor = ArchivedThreadsVisitor::new();
    isolate.thread_manager().iterate_archived_threads(archived_threads_visitor.p().cast());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchivedThreadsVisitor {
    pub base: ThreadVisitor,
}

rt::derives!(ArchivedThreadsVisitor, base: ThreadVisitor);

impl ArchivedThreadsVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadVisitor::new() };
        this.vptr = Ptr::new(rt::table!(ARCHIVED_THREADS_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadVisitor::destroy(self); }

    #[inline]
    pub unsafe fn visit_thread(&self, isolate: Ptr<Isolate>, top: Ptr<ThreadLocalTop>) {
        // Archived threads are rarely used, and not combined with Wasm at the
        // moment. Implement this and test it properly once we have a use case for
        // that.
        fatal!(c"archived threads in combination with wasm not supported")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchivedThreadsVisitorVtable {
    pub visit_thread: unsafe fn(*mut ArchivedThreadsVisitor, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut ArchivedThreadsVisitor),
    pub delete: unsafe fn(*mut ArchivedThreadsVisitor),
}

pub static ARCHIVED_THREADS_VISITOR_VTABLE: rt::Const<(rt::VTable<ArchivedThreadsVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ArchivedThreadsVisitorVtable {
            visit_thread: |p0, p1, p2| unsafe { (*p0).visit_thread(Ptr::new(p1), Ptr::new(p2)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCForegroundTask {
    pub base: CancelableTask,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(WasmGCForegroundTask, base: CancelableTask);

impl WasmGCForegroundTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WasmGCForegroundTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        CancelableTask::construct_from_cancelable_task_manager(self, isolate.cancelable_task_manager());
        self.m().vptr = Ptr::new(rt::table!(WASM_GC_FOREGROUND_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(WASM_GC_FOREGROUND_TASK_VTABLE, 1));
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn run_internal(&self) {
        // The stack can contain live frames, for instance when this is invoked
        // during a pause or a breakpoint.
        get_wasm_engine().report_live_code_from_stack_for_gc(self.isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCForegroundTaskVtable {
    pub destroy: unsafe fn(*mut WasmGCForegroundTask),
    pub delete: unsafe fn(*mut WasmGCForegroundTask),
    pub run: unsafe fn(*mut WasmGCForegroundTask),
    pub run_internal: unsafe fn(*mut WasmGCForegroundTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static WASM_GC_FOREGROUND_TASK_VTABLE: rt::Const<(rt::VTable<WasmGCForegroundTaskVtable>, rt::VTable<TaskVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: WasmGCForegroundTaskVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
                run_internal: |p0| unsafe { (*p0).run_internal() },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(WasmGCForegroundTask, base.base_task) as isize),
            type_info: ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(WasmGCForegroundTask, base.base_task))
                        .cast::<WasmGCForegroundTask>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(WasmGCForegroundTask, base.base_task))
                        .cast::<WasmGCForegroundTask>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8)
                            .sub(offset_of!(WasmGCForegroundTask, base.base_task))
                            .cast::<rt::c_void>(),
                    );
                },
                run: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
                },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearWeakScriptHandleTask {
    pub base: CancelableTask,
    /// This is owned by the Isolate to ensure correct shutdown ordering.
    pub handle: Ptr<WasmOrphanedGlobalHandle>,
}

rt::derives!(ClearWeakScriptHandleTask, base: CancelableTask);

impl ClearWeakScriptHandleTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ClearWeakScriptHandleTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        mut location: unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>>,
    ) {
        let _location = rt::guard(location.p());
        CancelableTask::construct_from_cancelable_task_manager(self, isolate.cancelable_task_manager());
        self.m().vptr = Ptr::new(rt::table!(CLEAR_WEAK_SCRIPT_HANDLE_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(CLEAR_WEAK_SCRIPT_HANDLE_TASK_VTABLE, 1));
        self.m().handle = isolate.new_wasm_orphaned_global_handle();
        self.handle.initialize_location(unique_ptr::new_move(location.p()));
    }

    // We don't override the destructor, because there is nothing to do:
    // if the task is deleted before it was run, then everything is shutting
    // down anyway, so destroying the GlobalHandle is no longer relevant (and
    // it might well be too late to do that safely).

    #[inline]
    pub unsafe fn run_internal(&self) {
        get_wasm_engine().destroy_orphaned_global_handle(self.handle);
        self.m().handle = Ptr::null();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearWeakScriptHandleTaskVtable {
    pub destroy: unsafe fn(*mut ClearWeakScriptHandleTask),
    pub delete: unsafe fn(*mut ClearWeakScriptHandleTask),
    pub run: unsafe fn(*mut ClearWeakScriptHandleTask),
    pub run_internal: unsafe fn(*mut ClearWeakScriptHandleTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static CLEAR_WEAK_SCRIPT_HANDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<ClearWeakScriptHandleTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ClearWeakScriptHandleTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ClearWeakScriptHandleTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ClearWeakScriptHandleTask, base.base_task))
                    .cast::<ClearWeakScriptHandleTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ClearWeakScriptHandleTask, base.base_task))
                    .cast::<ClearWeakScriptHandleTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ClearWeakScriptHandleTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakScriptHandle {
    /// Store the location in a unique_ptr so that its address stays the same even
    /// when this object is moved/copied.
    pub location: unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>>,
    /// Store the script ID independent of the weak handle, such that it's always
    /// available.
    pub script_id: i32,
    /// True if {source_url} is a synthesized "wasm://wasm/..." default URL.
    /// {source_url} stores the name from {Script::name()} (needed for code
    /// logging), whereas {get_or_create_script} receives an empty {source_url} before
    /// {create_wasm_script} synthesizes that default URL.
    pub is_default_url: bool,
    /// Similar to script ID, do also store the source URL. We cannot dereference
    /// the handle from arbitrary threads, but we need the URL available for code
    /// logging. The shared pointer is kept alive by unlogged code, even if this
    /// entry is collected in the meantime.
    /// TODO(chromium:1132260): Revisit this for huge URLs.
    pub source_url: shared_ptr<[i8; 0], i8>,
    /// The Isolate that the handled script belongs to.
    pub isolate: Ptr<Isolate>,
}

impl WeakScriptHandle {
    #[inline]
    pub unsafe fn new(script: DirectHandle<Script>, isolate: Ptr<Isolate>) -> Self {
        let mut this = Self {
            location: unique_ptr::new(),
            script_id: script.id(),
            is_default_url: false,
            source_url: shared_ptr::new(),
            isolate,
        };
        // DCHECK(IsString(script->name()));
        this.source_url.assign_unique_ptr::<DefaultDeleteArray<[i8; 0]>, _>(Ptr::to(
            &mut rt::scoped(cast::<String, Object, _, Tagged<String>>(script.name()).to_c_string(Ptr::null())).0,
        ));
        this.is_default_url = string_view::from_value(this.source_url.get()).starts_with_str_2(c"wasm://wasm/".p());
        let global_handle = isolate.global_handles().create(script.deref());
        this.location.assign_move_unique_ptr_move(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>>>(
                global_handle.base.location(),
            ))
            .0,
        ));
        GlobalHandles::make_weak(this.location.get());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        'body: {
            // Usually the destructor of this class is called after the weak callback,
            // because the Script keeps the NativeModule alive. In that case,
            // {location} is already cleared, and there is nothing to do.
            if eq_unique_ptr(self.location, Ptr::null()) || (*self.location.deref()).is_null() {
                break 'body;
            }
            // In some corner cases, the Script can outlive the NativeModule.
            // We must destroy the GlobalHandle before freeing the memory that's
            // backing {location}, so that when the Script does die eventually, there
            // is no lingering weak GlobalHandle that would try to clear {location}.
            // We can't do that from arbitrary threads, so we must post a task to the
            // main thread.
            get_wasm_engine().clear_weak_script_handle(self.isolate, unique_ptr::new_move(self.location.p()));
        }
        self.source_url.destroy();
        self.location.destroy_2();
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            location: unique_ptr::new_move(other.location.p()),
            script_id: other.script_id,
            is_default_url: other.is_default_url,
            source_url: shared_ptr::new_move(other.source_url.p()),
            isolate: other.isolate,
        }
    }

    /// Move assignment is only used for compacting the `std::vector` in
    /// `get_or_create_script`, where `this` is either cleared or already moved-from,
    /// and `other` is still alive.
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        rt::dcheck!(self.p() != other);
        // DCHECK(location == nullptr || *location == nullptr);
        // DCHECK_NOT_NULL(other.location);
        // DCHECK_NOT_NULL(*other.location);
        rt::dcheck!(self.isolate == other.isolate);
        self.location.assign_move_unique_ptr_move(other.location.p());
        self.m().script_id = other.script_id;
        self.source_url.assign_move(other.source_url.p());
        self.m().is_default_url = other.is_default_url;
        self.p()
    }

    #[inline]
    pub unsafe fn handle(&self) -> DirectHandle<Script> { DirectHandle::from_slot(*self.location.deref()) }

    /// Called by ~IsolateInfo. When the Isolate is shutting down, cleaning
    /// up properly is both no longer necessary and no longer safe to do.
    #[inline]
    pub unsafe fn clear(&self) { self.location.reset_ptr(Ptr::null()); }

    #[inline]
    pub unsafe fn script_id(&self) -> i32 { self.script_id }

    #[inline]
    pub unsafe fn source_url(&self) -> Ptr<shared_ptr<[i8; 0], i8>> { self.source_url.p() }

    #[inline]
    pub unsafe fn matches_source_url(&self, source_url: string_view) -> bool {
        if source_url.empty() {
            return self.is_default_url;
        }
        eq(source_url, string_view::from_value(self.source_url.get()))
    }
}

rt::forward!(WeakScriptHandle as NewWithObject<DirectHandle<Script>, Ptr<Isolate>>: new(script: DirectHandle<Script>, isolate: Ptr<Isolate>) -> Self = Self::new);
rt::forward!(WeakScriptHandle as NewWithZone<Ptr<WeakScriptHandle>, false, (), (), (), false>: new(other: Ptr<WeakScriptHandle>) -> Self = Self::new_move);

/// If PGO data is being collected, keep all native modules alive, so repeated
/// runs of a benchmark (with different configuration) all use the same module.
/// This vector is protected by the global WasmEngine's mutex, but not defined in
/// the header because it's a private implementation detail.
pub static NATIVE_MODULES_KEPT_ALIVE_FOR_PGO: rt::Global<Ptr<VectorNativeModuleSharedPtr>> = rt::Global::zeroed();

impl NativeModuleCache {
    pub unsafe fn maybe_get_native_module(
        &self,
        wire_bytes: Vector<u8>,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
    ) -> shared_ptr<NativeModule> {
        if !V8_FLAGS.wasm_native_module_cache.to_value() {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let prefix_hash = Self::prefix_hash(wire_bytes);
        rt::object!(
            key = NativeModuleCacheKey::construct(
                prefix_hash,
                enabled_features,
                Ptr::to(&mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0),
                wire_bytes.p()
            )
        );
        loop {
            let it = self.map.find_mut(key);
            if map::eq(it, self.map.end_mut()) {
                // Even though this exact key is not in the cache, there might be a
                // matching prefix hash indicating that a streaming compilation is
                // currently compiling a module with the same prefix. {on_finished_stream}
                // happens on the main thread too, so waiting for streaming compilation to
                // finish would create a deadlock. Instead, compile the module twice and
                // handle the conflict in {update_native_module_cache}.

                // Insert a {nullopt} entry to let other threads know that this
                // {NativeModule} is already being created on another thread.
                let _ = self.map.emplace::<Ptr<NativeModuleCacheKey>, Ptr<nullopt_t>, nullopt_t, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, allocator<__tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>>(key, NULLOPT_STATIC.p());
                // DCHECK(inserted);
                return shared_ptr::from_ptrrtcvoid(Ptr::null());
            }
            if it.arrow().second.p().cast::<OptionalStorageBaseNativeModule>().has_value() {
                let mut shared_native_module = it.arrow().second.value_mut().lock();
                let _shared_native_module = rt::guard(shared_native_module.p());
                if shared_native_module.to_bool() {
                    // DCHECK_EQ(shared_native_module->compile_imports(), compile_imports);
                    // DCHECK_EQ(shared_native_module->wire_bytes(), wire_bytes);
                    core::mem::forget(_shared_native_module);
                    return shared_native_module;
                }
            }
            // If we are in single-threaded or predictable mode, we cannot wait for
            // other jobs to finish, since the current thread is the only one that
            // could make progress. We return nullptr instead, which will cause the
            // current job to compile the module again. The redundant result will be
            // de-duplicated in {update_native_module_cache}.
            if V8_FLAGS.predictable.to_value() || V8_FLAGS.single_threaded.to_value() {
                return shared_ptr::from_ptrrtcvoid(Ptr::null());
            }
            self.cache_cv.wait(self.mutex.p());
        }
    }

    pub unsafe fn get_streaming_compilation_ownership(
        &self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
    ) -> bool {
        if !V8_FLAGS.wasm_native_module_cache.to_value() {
            return true;
        }
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it: MapIteratorNativeModule = {
            rt::temp!(t, CompileTimeImports);
            let mut t_2 = rt::room!(Vector<u8>);
            *t.p().m() = CompileTimeImports::new_copy(compile_imports);
            rt::object!(
                t_3 = NativeModuleCacheKey::construct(prefix_hash, enabled_features, t.live(), {
                    t_2 = Vector::<u8>::new();
                    t_2.p()
                })
            );
            self.map.lower_bound(t_3)
        };
        if ne(it, self.map.end_mut()) && it.arrow().first.prefix_hash == prefix_hash {
            // DCHECK_IMPLIES(!it->first.bytes.empty(), prefix_hash(it->first.bytes) == prefix_hash);
            return false;
        }
        rt::object!(
            key = NativeModuleCacheKey::construct(
                prefix_hash,
                enabled_features,
                Ptr::to(&mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0),
                Ptr::to(&mut Vector::<u8>::new())
            )
        );
        // DCHECK(!map.contains(key));
        self.map.emplace::<Ptr<NativeModuleCacheKey>, Ptr<nullopt_t>, nullopt_t, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, allocator<__tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>>(key, NULLOPT_STATIC.p());
        true
    }

    pub unsafe fn streaming_compilation_failed(
        &self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
    ) {
        if !V8_FLAGS.wasm_native_module_cache.to_value() {
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::object!(
            key = NativeModuleCacheKey::construct(
                prefix_hash,
                enabled_features,
                Ptr::to(&mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0),
                Ptr::to(&mut Vector::<u8>::new())
            )
        );
        self.map.erase_value_2(key);
        self.cache_cv.notify_all();
    }

    pub unsafe fn update(&self, mut native_module: shared_ptr<NativeModule>, error: bool) -> shared_ptr<NativeModule> {
        let _native_module = rt::guard(native_module.p());
        // DCHECK_NOT_NULL(native_module);
        if !V8_FLAGS.wasm_native_module_cache.to_value() {
            return shared_ptr::new_move(native_module.p());
        }
        let wire_bytes = native_module.wire_bytes();
        // DCHECK(!wire_bytes.empty());
        let prefix_hash = Self::prefix_hash(native_module.wire_bytes());
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let compile_imports = native_module.compile_imports();
        let enabled_features = native_module.enabled_features();
        {
            rt::temp!(t, CompileTimeImports);
            let mut t_2 = rt::room!(Vector<u8>);
            *t.p().m() = CompileTimeImports::new_copy(compile_imports);
            rt::object!(
                t_3 = NativeModuleCacheKey::construct(prefix_hash, enabled_features, t.live(), {
                    t_2 = Vector::<u8>::new();
                    t_2.p()
                })
            );
            self.map.erase_value_2(t_3);
        }
        rt::object!(
            key = NativeModuleCacheKey::construct(
                prefix_hash,
                enabled_features,
                Ptr::to(&mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0),
                wire_bytes.p()
            )
        );
        let it = self.map.find_mut(key);
        if ne(it, self.map.end_mut()) {
            if it.arrow().second.p().cast::<OptionalStorageBaseNativeModule>().has_value() {
                let mut conflicting_module = it.arrow().second.value_mut().lock();
                let _conflicting_module = rt::guard(conflicting_module.p());
                if !eq_value_ptrrtcvoid(conflicting_module, Ptr::null()) {
                    // DCHECK_EQ(conflicting_module->wire_bytes(), wire_bytes);
                    // This return might delete {native_module} if we were the last holder.
                    // That in turn can call {NativeModuleCache::Erase}, which takes the
                    // mutex. This is not a problem though, since the {MutexGuard} above is
                    // released before the {native_module}, per the definition order.
                    core::mem::forget(_conflicting_module);
                    return conflicting_module;
                }
            }
            self.map.erase_tree_iterator(it);
        }
        if !error {
            // The key now points to the new native module's owned copy of the bytes,
            // so that it stays valid until the native module is freed and erased from
            // the map.
            let _ = self.map.emplace::<Ptr<NativeModuleCacheKey>, optional<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>, _, __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>, allocator<__tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>>>(key, Ptr::to(&mut rt::scoped(optional::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::from_value_native_module(native_module)).0));
            // DCHECK(inserted);
        }
        self.cache_cv.notify_all();
        shared_ptr::new_move(native_module.p())
    }

    pub unsafe fn erase(&self, native_module: Ptr<NativeModule>) {
        if !V8_FLAGS.wasm_native_module_cache.to_value() {
            return;
        }
        // Happens in some tests where bytes are set directly.
        if native_module.wire_bytes().empty() {
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let prefix_hash = Self::prefix_hash(native_module.wire_bytes());
        {
            rt::temp!(t, CompileTimeImports);
            let mut t_2 = rt::room!(Vector<u8>);
            let a = native_module.enabled_features();
            *t.p().m() = CompileTimeImports::new_copy(native_module.compile_imports());
            rt::object!(
                t_3 = NativeModuleCacheKey::construct(prefix_hash, a, t.live(), {
                    t_2 = native_module.wire_bytes();
                    t_2.p()
                })
            );
            self.map.erase_value_2(t_3);
        }
        self.cache_cv.notify_all();
    }

    /// Hash the wire bytes up to the code section header. Used as a heuristic to
    /// avoid streaming compilation of modules that are likely already in the
    /// cache. See {get_streaming_compilation_ownership}. Assumes that the bytes have
    /// already been validated.
    pub unsafe fn prefix_hash(wire_bytes: Vector<u8>) -> usize {
        // Compute the hash as a combined hash of the sections up to the code section
        // header, to mirror the way streaming compilation does it.
        rt::scoped!(Decoder, decoder = Decoder::with_start(wire_bytes.begin(), wire_bytes.end(), 0));
        decoder.consume_bytes(8, c"module header".p());
        let mut section_id = UNKNOWN_SECTION_CODE;
        let hasher = Hasher::new();
        while decoder.ok() && decoder.more() {
            section_id = decoder.consume_u8(c"uint8_t".p()) as SectionCode;
            let section_size = decoder.consume_u32v(c"section size".p());
            if section_id == CODE_SECTION_CODE {
                hasher.add(section_size);
                break;
            }
            let payload_start = decoder.pc();
            decoder.consume_bytes(section_size, c"section payload".p());
            hasher.add_range(vector_of_with_size(payload_start, section_size as usize));
        }
        hasher.hash()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentGCInfo {
    /// Set of isolates that did not scan their stack yet for used WasmCode, and
    /// their scheduled foreground task.
    pub outstanding_isolates: UnorderedMapWasmGCForegroundTask,
    /// Set of dead code. Filled with all potentially dead code on initialization.
    /// Code that is still in-use is removed by the individual isolates.
    pub dead_code: UnorderedSetWasmCode,
    /// The number of GCs triggered in the native module that triggered this GC.
    /// This is stored in the histogram for each participating isolate during
    /// execution of that isolate's foreground task.
    pub gc_sequence_index: i8,
    /// If during this GC, another GC was requested, we skipped that other GC (we
    /// only run one GC at a time). Remember though to trigger another one once
    /// this one finishes. {next_gc_sequence_index} is 0 if no next GC is needed,
    /// and >0 otherwise. It stores the {num_code_gcs_triggered} of the native
    /// module which triggered the next GC.
    pub next_gc_sequence_index: i8,
    /// The start time of this GC; used for tracing and sampled via {Counters}.
    /// Can be null ({TimeTicks::is_null()}) if timer is not high resolution.
    pub start_time: TimeTicks,
}

impl CurrentGCInfo {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.dead_code.destroy();
        self.outstanding_isolates.destroy_2();
    }

    #[inline]
    pub unsafe fn construct(&self, gc_sequence_index: i8) {
        self.m().outstanding_isolates = UnorderedMapWasmGCForegroundTask::new();
        self.m().dead_code = UnorderedSetWasmCode::new();
        self.m().gc_sequence_index = gc_sequence_index;
        self.m().next_gc_sequence_index = 0;
        self.m().start_time = TimeTicks::new();
        rt::dcheck!(0 != gc_sequence_index);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateInfo {
    /// All native modules that are being used by this Isolate.
    pub native_modules: UnorderedSetNativeModule,
    /// Scripts created for each native module in this isolate. Multiple scripts
    /// can exist if the same module is compiled with different source URLs.
    pub scripts: UnorderedMapWeakScriptHandle,
    /// Caches whether code needs to be logged on this isolate.
    pub log_codes: bool,
    pub code_to_log: UnorderedMapCodeToLogPerModule,
    /// The foreground task runner of the isolate (can be called from background).
    pub foreground_task_runner: shared_ptr<TaskRunner>,
    pub async_counters: shared_ptr<Counters>,
    /// Keep new modules in debug state.
    pub keep_in_debug_state: bool,
}

/// Maps each NativeModule (or nullptr for wrappers) to the vector of code
/// objects that still need to be logged.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeToLogPerModule {
    pub code: vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
    /// Keep the NativeModule alive while code logging is outstanding (nullptr
    /// for wrapper code).
    pub native_module: shared_ptr<NativeModule>,
}

impl IsolateInfo {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, log_code: bool) {
        self.m().native_modules = UnorderedSetNativeModule::new();
        self.m().scripts = UnorderedMapWeakScriptHandle::new();
        self.m().log_codes = log_code;
        self.m().code_to_log = UnorderedMapCodeToLogPerModule::new();
        self.m().foreground_task_runner = <shared_ptr<TaskRunner>>::new();
        self.m().async_counters = shared_ptr::new_copy(*isolate.async_counters());
        self.m().keep_in_debug_state = false;
        let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
        let platform = V8::get_current_platform();
        self.foreground_task_runner
            .assign_move(Ptr::to(&mut rt::scoped(platform.get_foreground_task_runner(v8_isolate)).0));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Before destructing, the {WasmEngine} must have cleared outstanding code
        // to log.
        // DCHECK_EQ(0, code_to_log.size());
        // We need the {~WeakScriptHandle} destructor in {scripts} to behave
        // differently depending on whether the Isolate is in the process of
        // being destroyed. That's the only situation where we would run the
        // {~IsolateInfo} destructor, and in that case, we can no longer post
        // the task that would destroy the {WeakScriptHandle}'s {GlobalHandle};
        // whereas if only individual entries of {scripts} get deleted, then
        // we can and should post such tasks.
        let begin = self.scripts.begin_mut();
        let end = self.scripts.end_mut();
        while !unordered_map::eq(begin, end) {
            let parts = begin.deref();
            let script_handles = parts.second.p();
            for script_handle in rt::each(script_handles.begin_mut().__i, script_handles.end_mut().__i) {
                script_handle.clear();
            }
            begin.inc();
        }
        self.async_counters.destroy();
        self.foreground_task_runner.destroy();
        self.code_to_log.destroy();
        self.scripts.destroy();
        self.native_modules.destroy();
    }
}

impl CodeToLogPerModule {
    #[inline]
    pub unsafe fn new() -> Self { Self { code: vector::new(), native_module: shared_ptr::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.native_module.destroy();
        self.code.destroy();
    }
}

rt::forward!(CodeToLogPerModule as New: new() -> Self = Self::new);

impl WasmEngine {
    pub unsafe fn clear_weak_script_handle(
        &self,
        isolate: Ptr<Isolate>,
        mut location: unique_ptr<Ptr<usize>, default_delete<Ptr<usize>>>,
    ) {
        let _location = rt::guard(location.p());
        // This function is designed for one targeted use case, which always
        // acquires a lock on {mutex} before calling here.
        let isolate_info = self.isolates.index_copy_3(isolate.p()).get();
        rt::scoped!(shared_ptr<TaskRunner>, runner = shared_ptr::new_copy(isolate_info.foreground_task_runner));
        runner.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_clear_weak_script_handle_task(Ptr::to(
                &mut rt::scoped(make_unique_with_args_clear_weak_script_handle_task(isolate, location.p())).0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_644_VALUE.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleInfo {
    /// Weak pointer, to gain back a shared_ptr if needed.
    pub weak_ptr: weak_ptr<NativeModule>,
    /// Set of isolates using this NativeModule.
    pub isolates: UnorderedSetIsolate,
}

impl NativeModuleInfo {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolates.destroy();
        self.weak_ptr.destroy();
    }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(native_module.p());
        Self { weak_ptr: weak_ptr::new_move(native_module.p()), isolates: UnorderedSetIsolate::new() }
    }
}

impl WasmEngine {
    pub unsafe fn construct(&self) {
        self.allocator.construct(/* isolate */ Ptr::null());
        self.m().next_compilation_id = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().deopts_executed = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.type_canonicalizer.construct();
        self.call_descriptors.construct(self.allocator.p().cast());
        self.mutex.construct();
        self.m().async_compile_jobs = UnorderedMapAsyncCompileJob::new();
        self.m().compilation_stats = <shared_ptr<CompilationStatistics>>::new();
        self.m().code_tracer = unique_ptr::<CodeTracer, default_delete<CodeTracer>>::new();
        self.m().isolates = UnorderedMapIsolateInfo::new();
        self.m().native_modules = UnorderedMapNativeModuleInfo::new();
        self.m().operations_barrier = make_shared::<OperationsBarrier>();
        self.m().num_isolates_with_code_logging = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().new_potentially_dead_code_size = 0;
        self.m().potentially_dead_code = UnorderedSetWasmCode::new();
        self.m().num_code_gcs_triggered = 0;
        self.m().current_gc_info = unique_ptr::<CurrentGCInfo, default_delete<CurrentGCInfo>>::new();
        self.native_module_cache.construct();
    }

    pub unsafe fn destroy(&self) {
        if V8_FLAGS.print_wasm_offheap_memory_size.to_value() {
            self.print_current_memory_consumption_estimate();
        }
        // Free all modules that were kept alive for collecting PGO. This is to avoid
        // memory leaks.
        if !(*NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p()).is_null() {
            let p = *NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p();
            if !p.is_null() {
                p.destroy_2();
                rt::operator_delete(p.cast::<rt::c_void>());
            }
        }
        self.operations_barrier.cancel_and_wait();
        // All code should have been deleted already, but wrappers managed by the
        // WasmImportWrapperCache are placed in {potentially_dead_code} when they
        // are no longer referenced, and we don't want to wait for the next
        // Wasm Code GC cycle to remove them from that set.
        let begin = self.potentially_dead_code.begin_mut();
        let end = self.potentially_dead_code.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let code = *begin.deref();
            // The actual instructions will get thrown out when the global
            // WasmImportWrapperCache's {code_allocator} frees its memory region.
            // Here we just pacify LSan.
            if !code.is_null() {
                code.destroy();
                rt::operator_delete(code.cast::<rt::c_void>());
            }
            begin.inc();
        }
        // All AsyncCompileJobs have been canceled.
        // DCHECK(async_compile_jobs.empty());
        // All Isolates have been deregistered.
        // DCHECK(isolates.empty());
        // DCHECK_EQ(0, num_isolates_with_code_logging.load(std::memory_order_relaxed));
        // All NativeModules did die.
        // DCHECK(native_modules.empty());
        // Native module cache does not leak.
        // DCHECK(native_module_cache.empty());
        self.native_module_cache.destroy();
        self.current_gc_info.destroy::<(), (), (), ()>();
        self.potentially_dead_code.destroy();
        self.operations_barrier.destroy();
        self.native_modules.destroy();
        self.isolates.destroy();
        self.code_tracer.destroy::<(), (), (), ()>();
        self.compilation_stats.destroy();
        self.async_compile_jobs.destroy();
        self.mutex.destroy();
        self.call_descriptors.destroy();
        self.type_canonicalizer.destroy();
        self.allocator.destroy();
    }

    /// Synchronously validates the given bytes. Returns whether the bytes
    /// represent a valid encoded Wasm module.
    pub unsafe fn sync_validate(
        &self,
        isolate: Ptr<Isolate>,
        enabled: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        bytes: Vector<u8>,
    ) -> bool {
        if bytes.empty() {
            return false;
        }
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module_isolate(
                isolate,
                enabled,
                bytes,
                true,
                DecodingMethod::Sync,
                unused_detected_features.p()
            )
        );
        if result.failed() {
            return false;
        }
        rt::object!(
            WasmError,
            error = validate_and_set_builtin_imports(
                result.value().get(),
                bytes,
                compile_imports,
                unused_detected_features.p()
            )
        );
        !error.has_error()
    }

    /// Synchronously compiles the given bytes that represent an encoded Wasm
    /// module.
    pub unsafe fn sync_compile(
        &self,
        isolate: Ptr<Isolate>,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        thrower: Ptr<ErrorThrower>,
        bytes: Ptr<UniqueArray<u8>>,
        source_url: string_view,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<WasmModuleObject> {
        let compilation_id = self.next_compilation_id.fetch_add(1, MEMORY_ORDER_SEQ_CST);
        let context_id =
            isolate.get_or_register_recorder_context_id(DirectHandle::from_handle(isolate.native_context()));
        rt::scoped!(shared_ptr<WasmModule>, module = <shared_ptr<WasmModule>>::new());
        let mut detected_features = WasmDetectedFeatures::new();
        {
            // This is where sync / sync streaming compilations validate function
            // bodies. See {decode_wasm_module} for an overview.
            rt::object!(
                Result<shared_ptr<WasmModule>>,
                result = decode_wasm_module_isolate(
                    isolate,
                    enabled_features,
                    Vector::from_span(bytes.as_span()),
                    true,
                    DecodingMethod::Sync,
                    detected_features.p()
                )
            );
            if result.failed() {
                thrower.compile_failed(result.error());
                return MaybeDirectHandle::new();
            }
            module.assign_move(result.value_move());
            rt::object!(
                WasmError,
                error = validate_and_set_builtin_imports(
                    module.get(),
                    Vector::from_span(bytes.as_span()),
                    compile_imports,
                    detected_features.p()
                )
            );
            if error.to_bool() {
                thrower.compile_error(c"%s @+%u".p(), rt::va!(error.message().c_str(), (*error).offset()));
                return MaybeDirectHandle::new();
            }
        }
        // If experimental PGO via files is enabled, load profile information now.
        rt::scoped!(unique_ptr<ProfileInformation, default_delete<ProfileInformation>>, pgo_info = unique_ptr::<ProfileInformation, default_delete<ProfileInformation>>::new());
        if V8_FLAGS.wasm_pgo_from_file.to_value() {
            pgo_info.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(load_profile_from_file(module.get(), Vector::from_span(bytes.as_span()))).0,
            ));
        }
        // Transfer ownership of the WasmModule to the {Managed<WasmModule>} generated
        // in {compile_to_native_module}.
        rt::scoped!(
            shared_ptr<NativeModule>,
            native_module = {
                let detected_features_2 = detected_features;
                rt::object!(t = CompileTimeImports::construct_move(compile_imports));
                let a = shared_ptr::from_shared_ptr_2(module.p());
                rt::object!(t_2 = UniqueArray::<u8>::construct(bytes));
                compile_to_native_module(
                    isolate,
                    enabled_features,
                    detected_features_2,
                    t,
                    thrower,
                    a,
                    t_2,
                    compilation_id,
                    context_id,
                    pgo_info.get(),
                )
            }
        );
        if !native_module.to_bool() {
            return MaybeDirectHandle::new();
        }
        let script = self.get_or_create_script(isolate, native_module.p(), source_url);
        native_module.log_wasm_codes(isolate, script);
        // Create the compiled module object and populate with compiled functions
        // and information needed at instantiation time. This object needs to be
        // serializable. Instantiation may occur off a deserialized version of this
        // object.
        let module_object = WasmModuleObject::make(isolate, script, maybe_map);
        // Finish the Wasm script now and make it public to the debugger.
        isolate.debug().on_after_compile(script);
        MaybeDirectHandle::from_direct_handle(module_object)
    }

    /// Synchronously instantiate the given Wasm module with the given imports.
    pub unsafe fn sync_instantiate(
        &self,
        isolate: Ptr<Isolate>,
        thrower: Ptr<ErrorThrower>,
        module_object: DirectHandle<WasmModuleObject>,
        imports: MaybeDirectHandle<JSReceiver>,
        maybe_instance_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<WasmInstanceObject> {
        instantiate_to_instance_object(isolate, thrower, module_object, imports, maybe_instance_map)
    }

    /// Begin an asynchronous instantiation of the given Wasm module.
    pub unsafe fn async_instantiate(
        &self,
        isolate: Ptr<Isolate>,
        mut resolver: unique_ptr<InstantiationResultResolver, default_delete<InstantiationResultResolver>>,
        module_object: DirectHandle<WasmModuleObject>,
        imports: MaybeDirectHandle<JSReceiver>,
    ) {
        let _resolver = rt::guard(resolver.p());
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"WebAssembly.instantiate()".p()));
        // Instantiate a TryCatch so that caught exceptions won't propagate out.
        // They will still be set as exceptions on the isolate.
        // TODO(clemensb): Avoid TryCatch, use Execution::try_call internally to invoke
        // start function and report thrown exception explicitly via out argument.
        rt::object!(catcher = TryCatch::construct(isolate.cast()));
        catcher.set_verbose(false);
        catcher.set_capture_message(false);
        let instance_object =
            self.sync_instantiate(isolate, thrower.p(), module_object, imports, MaybeDirectHandle::new());
        if !instance_object.is_null() {
            resolver.on_instantiation_succeeded(instance_object.to_handle_checked());
            return;
        }
        if isolate.has_exception() {
            thrower.reset();
            if isolate.is_execution_terminating() {
                return;
            }
            // The JS code executed during instantiation has thrown an exception.
            // We have to move the exception to the promise chain.
            let exception = DirectHandle::<JSAny, Handle<JSAny>>::with_object(
                cast::<JSAny, Object, _, TaggedUnion<JSAny, TaggedObject>>(isolate.exception()),
                isolate,
            );
            isolate.clear_exception();
            resolver.on_instantiation_failed(exception);
        } else {
            rt::dcheck!(thrower.error());
            resolver.on_instantiation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Begin an asynchronous compilation of the given bytes that represent an
    /// encoded Wasm module.
    pub unsafe fn async_compile(
        &self,
        isolate: Ptr<Isolate>,
        enabled: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        mut resolver: shared_ptr<CompilationResultResolver>,
        bytes: Ptr<UniqueArray<u8>>,
        api_method_name_for_errors: Ptr<i8>,
    ) {
        let _resolver = rt::guard(resolver.p());
        let compilation_id = self.next_compilation_id.fetch_add(1, MEMORY_ORDER_SEQ_CST);
        if FlagValues::WASM_JITLESS.to_value() {
            // Asynchronous compilation disabled; fall back on synchronous compilation.
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, api_method_name_for_errors));
            let module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::object!(t = CompileTimeImports::construct_move(compile_imports));
                rt::object!(t_2 = UniqueArray::<u8>::construct(bytes));
                self.sync_compile(isolate, enabled, t, thrower.p(), t_2, string_view::new(), MaybeDirectHandle::new())
            };
            if thrower.error() {
                resolver.on_compilation_failed(DirectHandle::from_direct_handle_js_object(thrower.reify()));
                return;
            }
            let module = module_object.to_handle_checked();
            resolver.on_compilation_succeeded(module);
            return;
        }
        // If the --wasm-test-streaming flag is set, we use the streaming compilation
        // path even for non-streaming compilation (e.g. {WebAssembly.compile}).
        // This allows testing the streaming pipeline (which normally depends on the
        // browser's {Response} object for the {WebAssembly.compileStreaming} API)
        // in environments like the d8 shell by manually chunking the provided bytes.
        if V8_FLAGS.wasm_test_streaming.to_value() {
            rt::scoped!(
                shared_ptr<StreamingDecoder>,
                streaming_decoder = {
                    rt::object!(t = CompileTimeImports::construct_move(compile_imports));
                    self.start_streaming_compilation(
                        enabled,
                        t,
                        api_method_name_for_errors,
                        shared_ptr::new_move(resolver.p()),
                    )
                }
            );
            streaming_decoder.initialize_isolate_specific_info(isolate);
            let rng = isolate.random_number_generator();
            rt::object!(SmallVector<Vector<u8>, 16>, ranges = <SmallVector<Vector<u8>, 16>>::construct());
            if !bytes.empty() {
                ranges.push_back(Vector::from_span(bytes.as_span()));
            }
            // Split into up to 16 ranges (2^4).
            for _ in 0..4i32 {
                let mut it = ranges.begin_mut();
                while it != ranges.end_mut() {
                    'next: {
                        let range = *it;
                        if range.size() < 2 || !rng.next_bool() {
                            // Do not split.
                            break 'next;
                        }
                        // Choose split point within [1, range.size() - 1].
                        const { assert!(V8_MAX_WASM_MODULE_SIZE <= MAX_INT as usize) };
                        let split_point =
                            1i32.wrapping_add(rng.next_int_with_max(range.size().wrapping_sub(1) as i32)) as usize;
                        // Insert first sub-range *before* {it} and make {it} point after it.
                        it = ranges.insert(it, Ptr::to(&mut range.sub_vector(0, split_point))).add(1);
                        *it.m() = range.sub_vector_from(split_point);
                    }
                    it = it.add(1);
                }
            }
            for range in rt::values(ranges.begin_mut(), ranges.end_mut()) {
                streaming_decoder.on_bytes_received(range);
            }
            streaming_decoder.finish(
                Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0),
                false,
            );
            return;
        }
        let job: Ptr<AsyncCompileJob> = {
            rt::object!(t = CompileTimeImports::construct_move(compile_imports));
            rt::object!(t_2 = UniqueArray::<u8>::construct(bytes));
            self.create_async_compile_job(
                enabled,
                t,
                t_2,
                api_method_name_for_errors,
                shared_ptr::new_move(resolver.p()),
                compilation_id,
            )
        };
        job.initialize_isolate_specific_info(isolate);
        job.start_async_decoding();
    }

    pub unsafe fn start_streaming_compilation(
        &self,
        enabled: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        api_method_name: Ptr<i8>,
        mut resolver: shared_ptr<CompilationResultResolver>,
    ) -> shared_ptr<StreamingDecoder> {
        let _resolver = rt::guard(resolver.p());
        let compilation_id = self.next_compilation_id.fetch_add(1, MEMORY_ORDER_SEQ_CST);
        let job: Ptr<AsyncCompileJob> = {
            rt::object!(t = CompileTimeImports::construct_move(compile_imports));
            rt::scoped!(UniqueArray<u8>, t_2 = UniqueArray::<u8>::new());
            self.create_async_compile_job(
                enabled,
                t,
                t_2.p(),
                api_method_name,
                shared_ptr::new_move(resolver.p()),
                compilation_id,
            )
        };
        job.create_streaming_decoder()
    }

    /// Compiles the function with the given index at a specific compilation tier.
    /// Errors are stored internally in the CompilationState.
    /// This is mostly used for testing to force a function into a specific tier.
    pub unsafe fn compile_function(&self, native_module: Ptr<NativeModule>, function_index: u32, tier: ExecutionTier) {
        // DCHECK(!v8_flags.wasm_jitless);
        // Note we assume that "one-off" compilations can discard detected features.
        let mut detected = WasmDetectedFeatures::new();
        WasmCompilationUnit::compile_wasm_function(
            native_module,
            detected.p(),
            native_module.module().functions.index(function_index as usize),
            tier,
        );
    }

    pub unsafe fn enter_debugging_for_isolate(&self, isolate: Ptr<Isolate>) {
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        rt::scoped!(VectorNativeModuleSharedPtr, native_modules = VectorNativeModuleSharedPtr::new());
        // {mutex} gets taken both here and in {remove_compiled_code} in
        // {add_potentially_dead_code}. Therefore {remove_compiled_code} has to be
        // called outside the lock.
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            let isolate_info = self.isolates.index_copy_3(isolate.p()).get();
            if isolate_info.keep_in_debug_state {
                return;
            }
            isolate_info.m().keep_in_debug_state = true;
            let begin = isolate_info.native_modules.begin_mut();
            let end = isolate_info.native_modules.end_mut();
            while ne_hash_const_iterator(begin, end) {
                let native_module = *begin.deref();
                // DCHECK(native_modules.contains(native_module));
                {
                    rt::scoped!(
                        shared_ptr<NativeModule>,
                        shared_ptr = self.native_modules.index_copy_3(native_module.p()).weak_ptr.lock()
                    );
                    if shared_ptr.to_bool() {
                        native_modules.emplace_back_with_arg::<shared_ptr<NativeModule>, _>(shared_ptr.p());
                    }
                }
                native_module.set_debug_state(DebugState::Debugging);
                begin.inc();
            }
        }
        rt::object!(ref_scope = WasmCodeRefScope::construct());
        for native_module in rt::each(native_modules.begin_mut().__i, native_modules.end_mut().__i) {
            native_module.remove_compiled_code(RemoveFilter::RemoveNonDebugCode);
        }
    }

    pub unsafe fn leave_debugging_for_isolate(&self, isolate: Ptr<Isolate>) {
        // Only trigger recompilation after releasing the mutex, otherwise we risk
        // deadlocks because of lock inversion. The bool tells whether the module
        // needs recompilation for tier up.
        rt::scoped!(VectorNativeModulePair, native_modules = VectorNativeModulePair::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            self.isolates.index_copy_3(isolate.p()).m().keep_in_debug_state = false;
            let can_remove_debug_code = move |native_module: Ptr<NativeModule>| -> bool {
                // DCHECK(native_modules.contains(native_module));
                let range = self.native_modules.index_copy_3(native_module.p()).isolates.p();
                let begin = range.begin_mut();
                let end = range.end_mut();
                while ne_hash_const_iterator(begin, end) {
                    let isolate = *begin.deref();
                    // DCHECK(isolates.contains(isolate));
                    if self.isolates.index_copy_3(isolate.p()).keep_in_debug_state {
                        return false;
                    }
                    begin.inc();
                }
                true
            };
            let range = self.isolates.index_copy_3(isolate.p()).native_modules.p();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while ne_hash_const_iterator(begin, end) {
                'next: {
                    let native_module = *begin.deref();
                    // DCHECK(native_modules.contains(native_module));
                    rt::scoped!(
                        shared_ptr<NativeModule>,
                        shared_ptr = self.native_modules.index_copy_3(native_module.p()).weak_ptr.lock()
                    );
                    if !shared_ptr.to_bool() {
                        // The module is not used any more.
                        break 'next;
                    }
                    if matches!(native_module.is_in_debug_state(), DebugState::NotDebugging) {
                        break 'next;
                    }
                    // Only start tier-up if no other isolate needs this module in tiered
                    // down state.
                    let mut remove_debug_code: bool = can_remove_debug_code(native_module);
                    if remove_debug_code {
                        native_module.set_debug_state(DebugState::NotDebugging);
                    }
                    native_modules.emplace_back_with_2_args::<shared_ptr<NativeModule>, Ptr<bool>, _, _>(
                        shared_ptr.p(),
                        remove_debug_code.p(),
                    );
                }
                begin.inc();
            }
        }
        for entry in rt::each(native_modules.begin_mut().__i, native_modules.end_mut().__i) {
            let native_module = entry.first.p();
            let mut remove_debug_code = entry.second;
            // Remove all breakpoints set by this isolate.
            if native_module.has_debug_info() {
                native_module.get_debug_info().remove_isolate(isolate);
            }
            if remove_debug_code {
                rt::object!(ref_scope = WasmCodeRefScope::construct());
                native_module.remove_compiled_code(RemoveFilter::RemoveDebugCode);
            }
        }
    }
}

pub unsafe fn create_wasm_script(
    isolate: Ptr<Isolate>,
    mut native_module: shared_ptr<NativeModule>,
    source_url: string_view,
) -> DirectHandle<Script> {
    let _native_module = rt::guard(native_module.p());
    let wire_bytes = native_module.wire_bytes();
    // The source URL of the script is
    // - the original source URL if available (from the streaming API),
    // - wasm://wasm/<module name>-<hash> if a module name has been set, or
    // - wasm://wasm/<hash> otherwise.
    let module = native_module.module();
    let mut url_str: DirectHandle<String>;
    if !source_url.empty() {
        url_str = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_utf8(source_url, AllocationType::Old).to_handle_checked(),
        );
    } else {
        // Limit the printed hash to 8 characters.
        let hash = get_wire_bytes_hash(wire_bytes) as u32;
        rt::local!(buffer, array<i8, 32>);
        if module.name.is_empty() {
            // Build the URL in the form "wasm://wasm/<hash>".
            let url_len = snprintf(span::from_array_mut(buffer), c"wasm://wasm/%08x".p(), rt::va!(hash));
            // DCHECK(url_len >= 0 && static_cast<size_t>(url_len) < buffer.size());
            url_str = <DirectHandle<String>>::from_handle(
                isolate
                    .factory()
                    .new_string_from_utf8(
                        string_view::with_value(buffer.data_mut(), url_len as usize),
                        AllocationType::Old,
                    )
                    .to_handle_checked(),
            );
        } else {
            // Build the URL in the form "wasm://wasm/<module name>-<hash>".
            let hash_len = snprintf(span::from_array_mut(buffer), c"-%08x".p(), rt::va!(hash));
            // DCHECK(hash_len >= 0 && static_cast<size_t>(hash_len) < buffer.size());
            let prefix =
                <DirectHandle<String>>::from_handle(isolate.factory().new_string_from_static_chars::<13>(
                    Ptr::new(rt::literal(b"wasm://wasm/\0")),
                    AllocationType::Young,
                ));
            let module_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
                isolate,
                wire_bytes,
                module.name,
                InternalizeString::NoInternalize,
                SharedFlag::new(false),
            );
            let hash_str = <DirectHandle<String>>::from_handle(
                isolate
                    .factory()
                    .new_string_from_utf8(
                        string_view::with_value(buffer.data_mut(), hash_len as usize),
                        AllocationType::Young,
                    )
                    .to_handle_checked(),
            );
            // Concatenate the three parts.
            url_str = isolate
                .factory()
                .new_cons_string_left_direct_handle(prefix, module_name, AllocationType::Young)
                .to_handle_checked();
            url_str = isolate
                .factory()
                .new_cons_string_left_direct_handle(url_str, hash_str, AllocationType::Young)
                .to_handle_checked();
        }
    }
    let mut source_map_url =
        <DirectHandle<PrimitiveHeapObject>>::from_handle_undefined(isolate.factory().undefined_value());
    if !matches!(
        module.debug_symbols.index(WasmDebugSymbolsType::SourceMap as usize).type_,
        WasmDebugSymbolsType::None_
    ) {
        let source_map_symbols = *module.debug_symbols.index(WasmDebugSymbolsType::SourceMap as usize);
        let external_url = ModuleWireBytes::new(wire_bytes).get_name_or_null(source_map_symbols.external_url);
        let src_map_str = MaybeDirectHandle::from_maybe_handle(isolate.factory().new_string_from_utf8(
            string_view::with_value(external_url.data(), external_url.size()),
            AllocationType::Old,
        ));
        source_map_url = <DirectHandle<PrimitiveHeapObject>>::from_direct_handle(src_map_str.to_handle_checked());
    }
    // Use the given shared {NativeModule}, but increase its reference count by
    // allocating a new {CppGCManaged<T>} that the {Script} references.
    let code_size_estimate = native_module.committed_code_space();
    let memory_estimate =
        code_size_estimate.wrapping_add(WasmCodeManager::estimate_native_module_meta_data_size(module));
    let managed_native_module =
        <DirectHandle<CppGCManaged<NativeModule>>>::from_handle(CppGCManaged::<NativeModule>::create(
            isolate,
            memory_estimate,
            shared_ptr::new_move(native_module.p()),
            AllocationType::Young,
        ));
    let script = <DirectHandle<Script>>::from_handle(isolate.factory().new_script(
        DirectHandleString::from_handle_undefined(isolate.factory().undefined_value()),
        ScriptEventType::Create,
    ));
    let raw_script = script.deref();
    raw_script.set_compilation_state(ScriptCompilationState::Compiled);
    raw_script
        .set_name(TaggedObject::from_tagged_impl(url_str.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    raw_script.set_type(ScriptType::Wasm);
    raw_script.set_source_mapping_url(
        TaggedObject::from_tagged_impl(source_map_url.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    raw_script.set_line_ends(
        TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    raw_script.set_wasm_managed_native_module(
        TaggedObject::from_tagged_impl(managed_native_module.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    raw_script.set_wasm_breakpoint_infos(
        Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    raw_script.set_wasm_weak_instance_list(
        Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_weak_array_list()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    // For correct exception handling (in particular, the onunhandledrejection
    // callback), we must set the origin options from the nearest calling JS
    // frame.
    // Considering all Wasm modules as shared across origins isn't a privacy
    // issue, because in order to instantiate and use them, a site needs to
    // already have access to their wire bytes anyway.
    raw_script.set_origin_options(ScriptOriginOptions::with_is_shared_cross_origin(
        IS_SHARED_CROSS_ORIGIN,
        IS_OPAQUE,
        IS_WASM,
        IS_MODULE,
    ));
    script
}

/// For correct exception handling (in particular, the onunhandledrejection
/// callback), we must set the origin options from the nearest calling JS
/// frame.
/// Considering all Wasm modules as shared across origins isn't a privacy
/// issue, because in order to instantiate and use them, a site needs to
/// already have access to their wire bytes anyway.
pub const IS_SHARED_CROSS_ORIGIN: bool = true;

pub const IS_OPAQUE: bool = false;

pub const IS_WASM: bool = true;

pub const IS_MODULE: bool = false;

impl WasmEngine {
    /// Imports the shared part of a module from a different Context/Isolate,
    /// recreating a full module object in the given Isolate.
    pub unsafe fn import_native_module(
        &self,
        isolate: Ptr<Isolate>,
        mut shared_native_module: shared_ptr<NativeModule>,
        source_url: string_view,
    ) -> DirectHandle<WasmModuleObject> {
        let _shared_native_module = rt::guard(shared_native_module.p());
        let native_module = shared_native_module.get();
        ModuleWireBytes::new(native_module.wire_bytes());
        let script = self.get_or_create_script(isolate, shared_native_module.p(), source_url);
        native_module.log_wasm_codes(isolate, script);
        let module_object = WasmModuleObject::make(isolate, script, MaybeDirectHandle::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            // DCHECK(isolates.contains(isolate));
            let isolate_info = self.isolates.find_mut_2(isolate.p()).second.get();
            isolate_info.native_modules.insert_copy(native_module.p());
            // DCHECK(native_modules.contains(native_module));
            self.native_modules.index_copy_3(native_module.p()).isolates.insert_copy(isolate.p());
            if isolate_info.log_codes {
                native_module.enable_code_logging();
            }
        }
        // Finish the Wasm script now and make it public to the debugger.
        isolate.debug().on_after_compile(script);
        module_object
    }

    /// Flushes all Liftoff code in all NativeModules.
    pub unsafe fn flush_liftoff_code(&self) {
        // DCHECK(v8_flags.flush_liftoff_code);
        // Keep the NativeModules alive until after the destructor of the
        // `WasmCodeRefScope`, which still needs to access the code and the
        // NativeModule.
        rt::scoped!(VectorNativeModuleSharedPtr, native_modules = VectorNativeModuleSharedPtr::new());
        rt::object!(ref_scope = WasmCodeRefScope::construct());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let begin = self.native_modules.begin_mut();
        let end = self.native_modules.end_mut();
        while !unordered_map::eq(begin, end) {
            'next: {
                let parts = begin.deref();
                let native_module = parts.first.p();
                let info = parts.second.p();
                rt::scoped!(shared_ptr<NativeModule>, shared = info.weak_ptr.lock());
                if !shared.to_bool() {
                    // The NativeModule is dying anyway.
                    break 'next;
                }
                (*native_module).remove_compiled_code(RemoveFilter::RemoveLiftoffCode);
                native_modules.emplace_back_with_arg::<shared_ptr<NativeModule>, _>(shared.p());
            }
            begin.inc();
        }
    }

    /// Returns the code size of all Liftoff compiled functions in all modules.
    pub unsafe fn get_liftoff_code_size_for_testing(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let mut codesize_liftoff: usize = 0;
        let begin = self.native_modules.begin_mut();
        let end = self.native_modules.end_mut();
        while !unordered_map::eq(begin, end) {
            let parts = begin.deref();
            let native_module = parts.first.p();
            codesize_liftoff = codesize_liftoff.wrapping_add((*native_module).sum_liftoff_code_size_for_testing());
            begin.inc();
        }
        codesize_liftoff
    }

    /// Compilation statistics for TurboFan compilations. Returns a shared_ptr
    /// so that background compilation jobs can hold on to it while the main thread
    /// shuts down.
    pub unsafe fn get_or_create_turbo_statistics(&self) -> shared_ptr<CompilationStatistics> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if eq_value_ptrrtcvoid(self.compilation_stats, Ptr::null()) {
            self.compilation_stats.reset_with_ptr({
                let p = Malloced::operator_new(size_of::<CompilationStatistics>()).cast::<CompilationStatistics>();
                *p.m() = rt::zeroed!(CompilationStatistics);
                p.construct();
                p
            });
        }
        shared_ptr::new_copy(self.compilation_stats)
    }

    /// Prints the gathered compilation statistics, then resets them.
    pub unsafe fn dump_and_reset_turbo_statistics(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !eq_value_ptrrtcvoid(self.compilation_stats, Ptr::null()) {
            rt::object!(os = StdoutStream::construct());
            print_as_printable_statistics(
                os.cast(),
                Ptr::to(&mut AsPrintableStatistics {
                    compiler: c"Turbofan Wasm".p(),
                    s: self.compilation_stats.deref(),
                    machine_output: false,
                }),
            )
            .shl(Some(endl_plain));
        }
        self.compilation_stats.reset();
    }

    /// Used to redirect tracing output from {stdout} to a file.
    pub unsafe fn get_code_tracer(&self) -> Ptr<CodeTracer> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if eq_unique_ptr(self.code_tracer, Ptr::null()) {
            self.code_tracer.reset::<(), (), (), ()>({
                let p = Malloced::operator_new(size_of::<CodeTracer>()).cast::<CodeTracer>();
                p.construct(-1);
                p
            });
        }
        self.code_tracer.get()
    }

    pub unsafe fn create_async_compile_job(
        &self,
        enabled: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        bytes: Ptr<UniqueArray<u8>>,
        api_method_name: Ptr<i8>,
        mut resolver: shared_ptr<CompilationResultResolver>,
        compilation_id: i32,
    ) -> Ptr<AsyncCompileJob> {
        let _resolver = rt::guard(resolver.p());
        let job: Ptr<AsyncCompileJob> = {
            let p = rt::operator_new(size_of::<AsyncCompileJob>()).cast::<AsyncCompileJob>();
            rt::object!(t = CompileTimeImports::construct_move(compile_imports));
            rt::object!(t_2 = UniqueArray::<u8>::construct(bytes));
            p.construct(enabled, t, t_2, api_method_name, shared_ptr::new_move(resolver.p()), compilation_id);
            p
        };
        // Pass ownership to the unique_ptr in {async_compile_jobs}.
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        {
            rt::scoped!(unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>, t = unique_ptr::<AsyncCompileJob, default_delete<AsyncCompileJob>>::with_ptr(job));
            self.async_compile_jobs.index_copy_3(job.p()).assign_move::<(), (), ()>(t.p());
        }
        job
    }

    /// Remove {job} from the list of active compile jobs.
    pub unsafe fn remove_compile_job(
        &self,
        job: Ptr<AsyncCompileJob>,
    ) -> unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let item = self.async_compile_jobs.find_mut_2(job.p());
        // TODO(https://crbug.com/466449860): Demote to DCHECK once issue is fixed.
        let _cmp = cmp_ne_impl_2(self.async_compile_jobs.end_mut(), item);
        rt::check!(_cmp, v8_fatal, c"async_compile_jobs_.end() != item");
        let mut result = unique_ptr::new_move(item.second.p());
        let _result = rt::guard(result.p());
        self.async_compile_jobs.erase(item);
        core::mem::forget(_result);
        result
    }

    /// Returns true if at least one AsyncCompileJob that belongs to the given
    /// Isolate is currently running.
    pub unsafe fn has_running_compile_job(&self, isolate: Ptr<Isolate>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // DCHECK(isolates.contains(isolate));
        let begin = self.async_compile_jobs.begin_mut();
        let end = self.async_compile_jobs.end_mut();
        while !unordered_map::eq(begin, end) {
            let entry = begin.deref();
            if entry.first.isolate() == isolate {
                return true;
            }
            begin.inc();
        }
        false
    }

    /// Deletes all AsyncCompileJobs that belong to the given context. All
    /// compilation is aborted, no more callbacks will be triggered. This is used
    /// when a context is disposed, e.g. because of browser navigation.
    pub unsafe fn delete_compile_jobs_on_context(&self, context: DirectHandle<Context>) {
        // Under the mutex get all jobs to delete. Then delete them without holding
        // the mutex, such that deletion can reenter the WasmEngine.
        rt::scoped!(VectorAsyncCompileJob, jobs_to_delete = VectorAsyncCompileJob::new());
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            let mut it = self.async_compile_jobs.begin_mut();
            while !unordered_map::eq(it, self.async_compile_jobs.end_mut()) {
                let mut job_context = <DirectHandle<NativeContext>>::new();
                if it.first.context().to_handle(job_context.p()) && job_context.is_identical_to_direct_handle(context) {
                    // Check that jobs are only cancelled from the isolate's main thread
                    // (see https://crbug.com/466449860).
                    check_eq!(Isolate::Current(), it.first.isolate(), c"Isolate::Current() == it->first->isolate()");
                    jobs_to_delete.push_back(it.second.p());
                    it = self.async_compile_jobs.erase(it);
                } else {
                    it.inc();
                }
            }
        }
        for job in rt::each(jobs_to_delete.begin_mut().__i, jobs_to_delete.end_mut().__i) {
            job.prepare_for_removal();
        }
    }

    /// Deletes all AsyncCompileJobs that belong to the given Isolate. All
    /// compilation is aborted, no more callbacks will be triggered. This is used
    /// for tearing down an isolate, or to clean it up to be reused.
    pub unsafe fn delete_compile_jobs_on_isolate(&self, isolate: Ptr<Isolate>) {
        // Check that jobs are only cancelled from the isolate's main thread
        // (see https://crbug.com/466449860).
        check_eq!(Isolate::Current(), isolate, c"Isolate::Current() == isolate");
        // Under the mutex get all jobs to delete. Then delete them without holding
        // the mutex, such that deletion can reenter the WasmEngine.
        rt::scoped!(VectorAsyncCompileJob, jobs_to_delete = VectorAsyncCompileJob::new());
        rt::scoped!(VectorNativeModuleWeakPtr, modules_in_isolate = VectorNativeModuleWeakPtr::new());
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            let mut it = self.async_compile_jobs.begin_mut();
            while !unordered_map::eq(it, self.async_compile_jobs.end_mut()) {
                if it.first.isolate() == isolate {
                    jobs_to_delete.push_back(it.second.p());
                    it = self.async_compile_jobs.erase(it);
                } else {
                    it.inc();
                }
            }
            // DCHECK(isolates.contains(isolate));
            let isolate_info = self.isolates.index_copy_3(isolate.p()).get();
            let begin = isolate_info.native_modules.begin_mut();
            let end = isolate_info.native_modules.end_mut();
            while ne_hash_const_iterator(begin, end) {
                let native_module = *begin.deref();
                // DCHECK(native_modules.contains(native_module));
                modules_in_isolate.emplace_back_with_arg_3::<Ptr<weak_ptr<NativeModule>>, _>(
                    self.native_modules.index_copy_3(native_module.p()).weak_ptr.p(),
                );
                begin.inc();
            }
        }
        for job in rt::each(jobs_to_delete.begin_mut().__i, jobs_to_delete.end_mut().__i) {
            job.prepare_for_removal();
        }
        // All modules that have not finished initial compilation yet cannot be
        // shared with other isolates. Hence we cancel their compilation. In
        // particular, this will cancel wrapper compilation which is bound to this
        // isolate (this would be a UAF otherwise).
        for weak_module in rt::each(modules_in_isolate.begin_mut().__i, modules_in_isolate.end_mut().__i) {
            rt::scoped!(shared_ptr<NativeModule>, shared_module = weak_module.lock());
            if shared_module.to_bool() {
                shared_module.compilation_state().cancel_initial_compilation();
            }
        }
    }

    /// Manage the set of Isolates that use this WasmEngine.
    pub unsafe fn add_isolate(&self, mut isolate: Ptr<Isolate>) {
        let log_code = WasmCode::should_be_logged(isolate);
        // Create the IsolateInfo.
        {
            // Create the IsolateInfo outside the mutex to reduce the size of the
            // critical section and to avoid lock-order-inversion issues.
            rt::scoped!(unique_ptr<IsolateInfo, default_delete<IsolateInfo>>, isolate_info = make_unique_isolate_info(isolate, log_code));
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            // DCHECK(!isolates.contains(isolate));
            self.isolates.emplace_unique_ptr::<Ptr<Isolate>>(isolate.p(), isolate_info.p());
            if log_code {
                self.num_isolates_with_code_logging.fetch_add(1, MEMORY_ORDER_RELAXED);
            }
        }
        // Record memory protection key support.
        let has_mpk = WasmCodeManager::has_memory_protection_key_support();
        isolate.counters().wasm_memory_protection_keys_support().add_sample(if has_mpk { 1 } else { 0 });
        let has_avx2 = CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2);
        isolate.counters().wasm_avx2_support().add_sample(if has_avx2 { 1 } else { 0 });
        if log_code {
            // Log existing wrappers (which are shared across isolates).
            get_wasm_import_wrapper_cache().log_for_isolate(isolate);
            get_wasm_stack_entry_wrapper_cache().log_for_isolate(isolate);
        }
        // Install sampling GC callback.
        // TODO(v8:7424): For now we sample module sizes in a GC callback. This will
        // bias samples towards apps with high memory pressure. We should switch to
        // using sampling based on regular intervals independent of the GC.
        let callback = AddIsolateClosure { _empty: 0 };
        isolate.heap_mut().add_gc_epilogue_callback(callback.to_fn(), GC_TYPE_MARK_SWEEP_COMPACT, Ptr::null());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddIsolateClosure {
    pub _empty: u8,
}

impl AddIsolateClosure {
    #[inline]
    pub unsafe fn __invoke(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        type_: GCType,
        flags: GCCallbackFlags,
        data: Ptr<rt::c_void>,
    ) {
        rt::zeroed!(Self).call(v8_isolate, type_, flags, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn __invoke_plain(p0: *mut v8_isolate::Isolate, p1: GCType, p2: GCCallbackFlags, p3: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn to_fn(
        &self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        &self,
        v8_isolate: Ptr<v8_isolate::Isolate>,
        type_: GCType,
        flags: GCCallbackFlags,
        data: Ptr<rt::c_void>,
    ) {
        let isolate = v8_isolate.cast::<Isolate>();
        let counters = isolate.counters();
        let engine = get_wasm_engine();
        {
            let _lock = rt::scoped(MutexGuard::new(engine.mutex.p()));
            // DCHECK(engine->isolates.contains(isolate));
            let range = engine.isolates.index_copy_3(isolate.p()).native_modules.p();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while ne_hash_const_iterator(begin, end) {
                let native_module = *begin.deref();
                native_module.sample_code_size(counters);
                begin.inc();
            }
        }
        // Also sample overall metadata size (this includes the metadata size of
        // individual NativeModules; we are summing that up twice, which could be
        // improved performance-wise).
        // The engine-wide metadata also includes global storage e.g. for the type
        // canonicalizer.
        let metadata_histogram = counters.wasm_engine_metadata_size_kb();
        if metadata_histogram.enabled() {
            let engine_meta_data = engine.estimate_current_memory_consumption();
            metadata_histogram.add_sample((engine_meta_data / KB as usize) as i32);
        }
    }
}

impl WasmEngine {
    pub unsafe fn remove_isolate(&self, isolate: Ptr<Isolate>) {
        // Keep a WasmCodeRefScope which dies after the {mutex} is released, to avoid
        // deadlock when code actually dies, as that requires taking the {mutex}.
        // Also, keep the NativeModules themselves alive. The isolate is shutting
        // down, so the heap will not do that any more.
        rt::object!(native_modules_with_code_to_log = SetNativeModule::construct());
        rt::object!(code_ref_scope_for_dead_code = WasmCodeRefScope::construct());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Lookup the IsolateInfo; do not remove it yet (that happens below).
        let isolates_it = self.isolates.find_mut_2(isolate.p());
        // DCHECK_NE(isolates.end(), isolates_it);
        let isolate_info = isolates_it.second.get();
        // Remove the isolate from the per-native-module info, and other cleanup.
        let begin = isolate_info.native_modules.begin_mut();
        let end = isolate_info.native_modules.end_mut();
        while ne_hash_const_iterator(begin, end) {
            {
                let native_module = *begin.deref();
                // DCHECK(native_modules.contains(native_module));
                let native_module_info = self.native_modules.find_mut_2(native_module.p()).second.get();
                // Check that the {NativeModule::log_code} field has the expected value,
                // and update if the dying isolate was the last one with code logging
                // enabled.
                let has_isolate_with_code_logging = move || {
                    any_of(
                        native_module_info.isolates.begin_mut(),
                        native_module_info.isolates.end_mut(),
                        move |isolate: Ptr<Isolate>| self.isolates.find_mut_2(isolate.p()).second.log_codes,
                    )
                };
                rt::dcheck!(native_module.log_code() == has_isolate_with_code_logging());
                // DCHECK(native_module_info->isolates.contains(isolate));
                native_module_info.isolates.erase_value(isolate.p());
                if native_module.log_code() && !has_isolate_with_code_logging() {
                    native_module.disable_code_logging();
                }
                // Remove any debug code and other info for this isolate.
                if native_module.has_debug_info() {
                    native_module.get_debug_info().remove_isolate(isolate);
                }
            }
            begin.inc();
        }
        // Abort any outstanding GC.
        if self.current_gc_info.to_bool() {
            if self.remove_isolate_from_current_gc(isolate) {
                self.potentially_finish_current_gc();
            }
        }
        // Clear the {code_to_log} map.
        let begin_2 = isolate_info.code_to_log.begin_mut();
        let end_2 = isolate_info.code_to_log.end_mut();
        while !unordered_map::eq(begin_2, end_2) {
            let parts = begin_2.deref();
            let code_to_log = parts.second.p();
            // DCHECK_EQ(native_module, code_to_log.native_module.get());
            if !eq_value_ptrrtcvoid(code_to_log.native_module, Ptr::null()) {
                native_modules_with_code_to_log.insert_move_2(code_to_log.native_module.p());
            }
            for code in rt::values(code_to_log.code.begin_mut().__i, code_to_log.code.end_mut().__i) {
                // Keep a reference in the {code_ref_scope_for_dead_code} such that the
                // code cannot become dead immediately.
                WasmCodeRefScope::add_ref(code);
                code.dec_ref_on_live_code();
            }
            begin_2.inc();
        }
        isolate_info.code_to_log.clear();
        // Finally remove the {IsolateInfo} for this isolate.
        if isolate_info.log_codes {
            // DCHECK_LT(0, num_isolates_with_code_logging.load(std::memory_order_relaxed));
            self.num_isolates_with_code_logging.fetch_sub(1, MEMORY_ORDER_RELAXED);
        }
        self.isolates.erase(isolates_it);
    }

    /// Trigger code logging for the given code objects in all Isolates which have
    /// access to the NativeModule containing this code. This method can be called
    /// from background threads.
    pub unsafe fn log_code(&self, code_vec: Vector<Ptr<WasmCode>>) {
        if code_vec.empty() {
            return;
        }
        let native_module = (*code_vec.index(0)).native_module();
        if !native_module.log_code() {
            return;
        }
        rt::scoped!(vector<PairTaskRunner, allocator<PairTaskRunner>>, to_schedule = vector::<PairTaskRunner, allocator<PairTaskRunner>>::new());
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            // DCHECK(native_modules.contains(native_module));
            let native_module_info = self.native_modules.find_mut_2(native_module.p()).second.get();
            rt::scoped!(shared_ptr<NativeModule>, shared_native_module = native_module_info.weak_ptr.lock());
            // The NativeModule cannot be dying already at this point.
            // DCHECK_NOT_NULL(shared_native_module);
            let begin = native_module_info.isolates.begin_mut();
            let end = native_module_info.isolates.end_mut();
            while ne_hash_const_iterator(begin, end) {
                'next: {
                    let isolate = *begin.deref();
                    // DCHECK(isolates.contains(isolate));
                    let info = self.isolates.index_copy_3(isolate.p()).get();
                    if info.log_codes == false {
                        break 'next;
                    }
                    let script_it = info.scripts.find_mut_3(native_module.p());
                    // If the script does not yet exist, logging will happen later. If all
                    // weak handles are cleared already, we also don't need to log any more.
                    if unordered_map::eq(script_it, info.scripts.end_mut()) {
                        break 'next;
                    }
                    // DCHECK(!script_it->second.empty());
                    // If there is no code scheduled to be logged already in that isolate,
                    // then schedule a new task and also set an interrupt to log the newly
                    // added code as soon as possible.
                    if info.code_to_log.empty() {
                        isolate.stack_guard().request_log_wasm_code();
                        to_schedule.emplace_back_ref_3::<unique_ptr<LogCodesTask, default_delete<LogCodesTask>>, _, _>(
                            info.foreground_task_runner.p(),
                            Ptr::to(&mut rt::scoped(make_unique_log_codes_task(isolate)).0),
                        );
                    }
                    let log_entry = info.code_to_log.index_copy(native_module.p());
                    if !log_entry.native_module.to_bool() {
                        log_entry.native_module.assign(shared_native_module);
                    }
                    // DCHECK_EQ(log_entry.native_module, shared_native_module);
                    log_entry.code.insert_copy_with_last_ptr(
                        __wrap_iter::from_ptr(log_entry.code.end_mut()),
                        code_vec.begin(),
                        code_vec.end(),
                    );
                    // Increment the reference count for the added {log_entry.code} entries.
                    for code in rt::values(code_vec.begin(), code_vec.end()) {
                        rt::dcheck!(native_module == code.native_module());
                        code.inc_ref();
                    }
                }
                begin.inc();
            }
        }
        let begin = to_schedule.begin_mut();
        let end = to_schedule.end_mut();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let runner = parts.first.p();
            let task = parts.second.p();
            runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_log_codes_task(task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_133_VALUE.p() }),
            );
            begin.inc();
        }
    }

    /// Trigger code logging for the given code object, which must be a wrapper
    /// that is shared engine-wide. This method can be called from background
    /// threads.
    /// Returns whether code logging was triggered in any isolate.
    pub unsafe fn log_wrapper_code(&self, code: Ptr<WasmCode>) -> bool {
        // Wrappers don't belong to any particular NativeModule.
        rt::dcheck!(code.native_module().is_null());
        // Fast path:
        if self.num_isolates_with_code_logging.load(MEMORY_ORDER_RELAXED) == 0 {
            return false;
        }
        rt::scoped!(vector<PairTaskRunner, allocator<PairTaskRunner>>, to_schedule = vector::<PairTaskRunner, allocator<PairTaskRunner>>::new());
        let mut did_trigger_code_logging = false;
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            let begin = self.isolates.begin_mut();
            let end = self.isolates.end_mut();
            while !unordered_map::eq(begin, end) {
                'next: {
                    let entry = begin.deref();
                    let isolate = entry.first;
                    let info = entry.second.get();
                    if info.log_codes == false {
                        break 'next;
                    }
                    did_trigger_code_logging = true;
                    // If this is the first code to log in that isolate, request an interrupt
                    // to log the newly added code as soon as possible.
                    if info.code_to_log.empty() {
                        isolate.stack_guard().request_log_wasm_code();
                        to_schedule.emplace_back_ref_3::<unique_ptr<LogCodesTask, default_delete<LogCodesTask>>, _, _>(
                            info.foreground_task_runner.p(),
                            Ptr::to(&mut rt::scoped(make_unique_log_codes_task(isolate)).0),
                        );
                    }
                    // Pass nullptr as NativeModule* for wrapper code.
                    let log_entry = info.code_to_log.index(Ptr::to(&mut Ptr::null()));
                    log_entry.code.push_back_copy(code);
                    // Increment the reference count for the added {log_entry.code} entry.
                    // TODO(jkummerow): It might be nice to have a custom smart pointer
                    // that manages updating the refcount for the WasmCode it holds.
                    code.inc_ref();
                }
                begin.inc();
            }
            // DCHECK_EQ(did_trigger_code_logging, num_isolates_with_code_logging.load(std::memory_order_relaxed) > 0);
        }
        let begin = to_schedule.begin_mut();
        let end = to_schedule.end_mut();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let runner = parts.first.p();
            let task = parts.second.p();
            runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_log_codes_task(task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_253_VALUE.p() }),
            );
            begin.inc();
        }
        did_trigger_code_logging
    }

    /// Enable code logging for the given Isolate. Initially, code logging is
    /// enabled if {WasmCode::should_be_logged(Isolate*)} returns true during
    /// {add_isolate}.
    pub unsafe fn enable_code_logging(&self, isolate: Ptr<Isolate>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.isolates.find_mut_2(isolate.p());
        // DCHECK_NE(isolates.end(), it);
        let info = it.second.get();
        if info.log_codes {
            return;
        }
        info.m().log_codes = true;
        self.num_isolates_with_code_logging.fetch_add(1, MEMORY_ORDER_RELAXED);
        // Also set {NativeModule::log_code} for all native modules currently used by
        // this isolate.
        let begin = info.native_modules.begin_mut();
        let end = info.native_modules.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let native_module = *begin.deref();
            native_module.enable_code_logging();
            begin.inc();
        }
    }

    /// This is called from the foreground thread of the Isolate to log all
    /// outstanding code objects (added via {log_code}).
    pub unsafe fn log_outstanding_codes_for_isolate(&self, isolate: Ptr<Isolate>) {
        // Under the mutex, get the vector of wasm code to log. Then log and decrement
        // the ref count without holding the mutex.
        rt::scoped!(UnorderedMapCodeToLogPerModule, code_to_log_map = UnorderedMapCodeToLogPerModule::new());
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            // DCHECK(isolates.contains(isolate));
            code_to_log_map.swap(self.isolates.index_copy_3(isolate.p()).code_to_log.p());
        }
        // Check again whether we still need to log code.
        let should_log = WasmCode::should_be_logged(isolate);
        let begin = code_to_log_map.begin_mut();
        let end = code_to_log_map.end_mut();
        while !unordered_map::eq(begin, end) {
            let parts = begin.deref();
            let native_module = parts.first.p();
            let code_to_log = parts.second.p();
            // DCHECK_EQ(native_module, code_to_log.native_module.get());
            if should_log {
                if (*native_module).is_null() {
                    for code in rt::values(code_to_log.code.begin_mut().__i, code_to_log.code.end_mut().__i) {
                        code.log_code(isolate, Ptr::new(rt::EMPTY.as_ptr()), -1);
                    }
                } else {
                    rt::object!(SmallVector<LogOutstandingCodesForIsolateScriptData, 2>, scripts = <SmallVector<LogOutstandingCodesForIsolateScriptData, 2>>::construct());
                    {
                        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
                        let isolate_scripts = self.isolates.index_copy_3(isolate.p()).scripts.p();
                        let scripts_it = isolate_scripts.find_mut_3(native_module);
                        if !unordered_map::eq(scripts_it, isolate_scripts.end_mut()) {
                            let range = scripts_it.second.p();
                            for handle in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                                scripts.push_back_script_data(LogOutstandingCodesForIsolateScriptData {
                                    script_id: handle.script_id(),
                                    source_url: shared_ptr::new_copy(*handle.source_url()),
                                });
                            }
                        }
                    }
                    for code in rt::values(code_to_log.code.begin_mut().__i, code_to_log.code.end_mut().__i) {
                        for script in rt::each(scripts.begin_mut(), scripts.end_mut()) {
                            code.log_code(isolate, script.source_url.get(), script.script_id);
                        }
                    }
                }
            }
            WasmCode::decrement_ref_count(vector_of(code_to_log.code.p()).to_vector());
            begin.inc();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogOutstandingCodesForIsolateScriptData {
    pub script_id: i32,
    pub source_url: shared_ptr<[i8; 0], i8>,
}

impl LogOutstandingCodesForIsolateScriptData {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { script_id: other.script_id, source_url: shared_ptr::new_move(other.source_url.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.source_url.destroy(); }
}

impl rt::Destroy for LogOutstandingCodesForIsolateScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogOutstandingCodesForIsolateScriptData) {
        LogOutstandingCodesForIsolateScriptData::destroy(&*this)
    }
}

rt::forward!(LogOutstandingCodesForIsolateScriptData as NewWithZone<Ptr<LogOutstandingCodesForIsolateScriptData>, false, (), (), (), false>: new(other: Ptr<LogOutstandingCodesForIsolateScriptData>) -> Self = Self::new_move);

impl WasmEngine {
    /// Create a new NativeModule and register it for usage in `isolate`.
    /// The caller is responsible for its lifetime. The native module will be given
    /// some memory for code, which will be page size aligned. The size of the
    /// initial memory is determined by {code_size_estimate}. The native module may
    /// later request more memory.
    pub unsafe fn new_native_module(
        &self,
        isolate: Ptr<Isolate>,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        mut module: shared_ptr<WasmModule>,
        code_size_estimate: usize,
    ) -> shared_ptr<NativeModule> {
        let _module = rt::guard(module.p());
        let mut native_module = self.new_unowned_native_module(
            enabled_features,
            detected_features,
            Ptr::to(&mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0),
            shared_ptr::new_move(module.p()),
            code_size_estimate,
        );
        let _native_module = rt::guard(native_module.p());
        self.use_native_module_in_isolate(native_module.get(), isolate);
        core::mem::forget(_native_module);
        native_module
    }

    /// Create a new unowned NativeModule (not belonging to any isolate yet).
    /// Add it to an isolate later via `use_native_module_in_isolate`.
    pub unsafe fn new_unowned_native_module(
        &self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: Ptr<CompileTimeImports>,
        mut module: shared_ptr<WasmModule>,
        code_size_estimate: usize,
    ) -> shared_ptr<NativeModule> {
        let _module = rt::guard(module.p());
        let mut native_module: shared_ptr<NativeModule> = {
            rt::temp!(t, CompileTimeImports);
            get_wasm_code_manager().new_native_module(
                enabled_features,
                detected_features,
                {
                    t.p().construct_move(compile_imports);
                    t.live()
                },
                code_size_estimate,
                shared_ptr::new_move(module.p()),
            )
        };
        let _native_module = rt::guard(native_module.p());
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if V8_FLAGS.wasm_pgo_to_file.to_value() {
            if (*NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p()).is_null() {
                *NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p().m() = rt::new_at(
                    rt::operator_new(size_of::<VectorNativeModuleSharedPtr>()).cast::<VectorNativeModuleSharedPtr>(),
                    VectorNativeModuleSharedPtr::new(),
                );
            }
            (*NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p())
                .emplace_back_with_arg_3::<Ptr<shared_ptr<NativeModule>>, _>(native_module.p());
        }
        // DCHECK(!native_modules.contains(native_module.get()));
        self.native_modules.insert_value(Ptr::to(
            &mut rt::scoped(make_pair::<
                Ptr<NativeModule>,
                unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>,
                _,
                Ptr<unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>>,
                Ptr<NativeModule>,
                unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>,
            >(
                native_module.get(),
                Ptr::to(&mut rt::scoped(make_unique_with_args_native_module_info(native_module)).0),
            ))
            .0,
        ));
        core::mem::forget(_native_module);
        native_module
    }

    /// Register a `NativeModule` with an isolate. This makes sure that the
    /// module's code is logged in the isolate, and the isolate's stack is scanned
    /// for code GC in that module.
    pub unsafe fn use_native_module_in_isolate(&self, native_module: Ptr<NativeModule>, isolate: Ptr<Isolate>) {
        let mut remove_all_code = false;
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            let native_module_info = self.native_modules.index_copy_3(native_module.p()).get();
            let isolate_info = self.isolates.index_copy_3(isolate.p()).get();
            rt::dcheck!(!native_module_info.is_null());
            rt::dcheck!(!isolate_info.is_null());
            let is_first_use_in_isolate = native_module_info.isolates.insert_copy(isolate.p()).second;
            // DCHECK_EQ(is_first_use_in_isolate, !isolate_info->native_modules.contains(native_module));
            if is_first_use_in_isolate {
                isolate_info.native_modules.insert_copy(native_module.p());
                if isolate_info.keep_in_debug_state
                    && matches!(native_module.is_in_debug_state(), DebugState::NotDebugging)
                {
                    remove_all_code = true;
                    native_module.set_debug_state(DebugState::Debugging);
                }
                if isolate_info.log_codes {
                    native_module.enable_code_logging();
                }
                isolate.counters().wasm_modules_per_isolate().add_sample(isolate_info.native_modules.size() as i32);
                // Log the number of modules per engine only for the first isolate which
                // uses this NativeModule, to achieve roughly one sample per NativeModule.
                if native_module_info.isolates.size() == 1 {
                    isolate.counters().wasm_modules_per_engine().add_sample(self.native_modules.size() as i32);
                }
            }
        }
        if remove_all_code {
            rt::object!(ref_scope = WasmCodeRefScope::construct());
            native_module.remove_compiled_code(RemoveFilter::RemoveNonDebugCode);
        }
    }

    /// Try getting a cached {NativeModule}, or get ownership for its creation.
    /// Return {nullptr} if no {NativeModule} exists for these bytes. In this case,
    /// a {nullopt} entry is added to let other threads know that a {NativeModule}
    /// for these bytes is currently being created. The caller should eventually
    /// call {update_native_module_cache} to update the entry and wake up other
    /// threads. The {wire_bytes}' underlying array should be valid at least until
    /// the call to {update_native_module_cache}.
    /// The provided {CompileTimeImports} are considered part of the caching key,
    /// because they change the generated code as well as the behavior of the
    /// {imports()} function of any WasmModuleObjects we'll create for this
    /// NativeModule later.
    pub unsafe fn maybe_get_native_module(
        &self,
        wire_bytes: Vector<u8>,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
    ) -> shared_ptr<NativeModule> {
        let mut native_module =
            self.native_module_cache.maybe_get_native_module(wire_bytes, enabled_features, compile_imports);
        let _native_module = rt::guard(native_module.p());
        if native_module.to_bool() {
            // Create a marker in the trace.
        }
        core::mem::forget(_native_module);
        native_module
    }

    /// Replace the temporary {nullopt} with the new native module, or
    /// erase it if any error occurred. Wake up blocked threads waiting for this
    /// module.
    /// To avoid a deadlock on the main thread between synchronous and streaming
    /// compilation, two compilation jobs might compile the same native module at
    /// the same time. In this case the first call to {update_native_module_cache}
    /// will insert the native module in the cache, and the last call will receive
    /// the existing entry from the cache.
    /// Return the cached entry, or {native_module} if there was no previously
    /// cached module.
    pub unsafe fn update_native_module_cache(
        &self,
        has_error: bool,
        mut native_module: shared_ptr<NativeModule>,
        isolate: Ptr<Isolate>,
    ) -> shared_ptr<NativeModule> {
        let _native_module = rt::guard(native_module.p());
        // Keep the previous pointer, but as a `void*`, because we only want to use it
        // later to compare pointers, and never need to dereference it.
        let prev = native_module.get().cast::<rt::c_void>();
        native_module.assign_move(Ptr::to(
            &mut rt::scoped(self.native_module_cache.update(shared_ptr::new_move(native_module.p()), has_error)).0,
        ));
        if prev != native_module.get().cast() {
            self.use_native_module_in_isolate(native_module.get(), isolate);
        }
        shared_ptr::new_move(native_module.p())
    }

    /// Register this prefix hash for a streaming compilation job.
    /// If the hash is not in the cache yet, the function returns true and the
    /// caller owns the compilation of this module.
    /// Otherwise another compilation job is currently preparing or has already
    /// prepared a module with the same prefix hash. The caller should wait until
    /// the stream is finished and call {maybe_get_native_module} to either get the
    /// module from the cache or get ownership for the compilation of these bytes.
    pub unsafe fn get_streaming_compilation_ownership(
        &self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
    ) -> bool {
        if self.native_module_cache.get_streaming_compilation_ownership(prefix_hash, enabled_features, compile_imports)
        {
            return true;
        }
        // This is only a marker, not for tracing execution time. There should be a
        // later "wasm.GetNativeModuleFromCache" event for trying to get the module
        // from the cache.
        false
    }

    /// Remove the prefix hash from the cache when compilation failed. If
    /// compilation succeeded, {update_native_module_cache} should be called instead.
    pub unsafe fn streaming_compilation_failed(
        &self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: Ptr<CompileTimeImports>,
    ) {
        self.native_module_cache.streaming_compilation_failed(prefix_hash, enabled_features, compile_imports);
    }

    pub unsafe fn free_native_module(&self, native_module: Ptr<NativeModule>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let module = self.native_modules.find_mut_2(native_module.p());
        // DCHECK_NE(native_modules.end(), module);
        let part_of_native_module = move |code: Ptr<WasmCode>| code.native_module() == native_module;
        let isolate = Isolate::try_get_current();
        if !isolate.is_null() {
            // Note: instead of failing, this CHECK could also crash if `isolate` was
            // deallocated in the meantime (and hence is *not* the current isolate).
            // TODO(clemensb): Add this check to `Isolate::try_get_current()` directly.
            let _cmp = cmp_eq_impl_lhs_thread_id(isolate.thread_id(), ThreadId::current());
            rt::check!(_cmp, v8_fatal, c"isolate->thread_id() == base::ThreadId::Current()");
            native_module.counter_updates().publish(isolate);
        }
        let range = module.second.isolates.p();
        let begin = range.begin_mut();
        let end_2 = range.end_mut();
        while ne_hash_const_iterator(begin, end_2) {
            let isolate = *begin.deref();
            // DCHECK(isolates.contains(isolate));
            let info = self.isolates.index_copy_3(isolate.p()).get();
            // DCHECK(info->native_modules.contains(native_module));
            info.native_modules.erase_value(native_module.p());
            info.scripts.erase_value_2(native_module.p());
            // Flush the Wasm code lookup cache, since it may refer to some
            // code within native modules that we are going to release (if a
            // CppGCManaged<wasm::NativeModule> object is no longer referenced).
            get_wasm_code_manager().flush_code_lookup_cache(isolate);
            // {CodeToLogPerModule} keeps the NativeModule alive, so if it dies, there
            // can not be any outstanding code to be logged.
            // DCHECK(!info->code_to_log.contains(native_module));
            begin.inc();
        }
        // If there is a GC running which has references to code contained in the
        // deleted {NativeModule}, remove those references.
        if self.current_gc_info.to_bool() {
            let mut it = self.current_gc_info.dead_code.begin_mut();
            let end = self.current_gc_info.dead_code.end_mut();
            while ne_hash_const_iterator(it, end) {
                if (*it.deref()).native_module() == native_module {
                    it = self.current_gc_info.dead_code.erase(it);
                } else {
                    it.inc();
                }
            }
            trace_code_gc!(
                native_module,
                self.current_gc_info.dead_code.size(),
                c"[wasm-gc] Native module %p died, reducing dead code objects to %zu.\n"
            );
        }
        // If any code objects are currently tracked as dead or near-dead, remove
        // references belonging to the NativeModule that's being deleted.
        erase_if(self.potentially_dead_code.p(), part_of_native_module);
        self.native_module_cache.erase(native_module);
        self.native_modules.erase(module);
    }

    /// Called by each Isolate to report its live code for a GC cycle. First
    /// version reports an externally determined set of live code (might be empty),
    /// second version gets live code from the execution stack of that isolate.
    pub unsafe fn report_live_code_for_gc(&self, isolate: Ptr<Isolate>, live_code: Ptr<UnorderedSetWasmCode>) {
        trace_code_gc!(isolate.id(), live_code.size(), c"[wasm-gc] Isolate %d reporting %zu live code objects.\n");
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // This report might come in late (note that we trigger both a stack guard and
        // a foreground task). In that case, ignore it.
        if eq_unique_ptr(self.current_gc_info, Ptr::null()) {
            return;
        }
        if !self.remove_isolate_from_current_gc(isolate) {
            return;
        }
        isolate
            .counters()
            .wasm_module_num_triggered_code_gcs()
            .add_sample(self.current_gc_info.gc_sequence_index as i32);
        let begin = live_code.begin_mut();
        let end = live_code.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let code = *begin.deref();
            self.current_gc_info.dead_code.erase_value(code.p());
            begin.inc();
        }
        self.potentially_finish_current_gc();
    }
}

pub unsafe fn report_live_code_from_frame_for_gc(
    isolate: Ptr<Isolate>,
    frame: Ptr<StackFrame>,
    live_wasm_code: Ptr<UnorderedSetWasmCode>,
) {
    if frame.type_() == StackFrame::WASM {
        let wasm_frame = WasmFrame::cast(frame);
        let code = wasm_frame.wasm_code();
        live_wasm_code.insert_copy(code.p());
        if code.is_inspectable() {
            let osr_target = *memory::<usize>(wasm_frame.fp().wrapping_sub(OSR_TARGET_OFFSET as usize));
            if osr_target != 0 {
                let osr_code = get_wasm_code_manager().lookup_code_isolate(isolate, osr_target);
                rt::dcheck!(!osr_code.is_null());
                live_wasm_code.insert_copy(osr_code.p());
            }
        }
    } else if frame.type_() == StackFrame::WASM_TO_JS {
        live_wasm_code.insert(Ptr::to(&mut frame.cast::<WasmFrame>().wasm_code()));
    } else if frame.type_() == StackFrame::WASM_STACK_ENTRY {
        live_wasm_code.insert(Ptr::to(&mut frame.cast::<WasmStackEntryFrame>().wasm_code()));
    }
}

impl WasmEngine {
    pub unsafe fn report_live_code_from_stack_for_gc(&self, isolate: Ptr<Isolate>) {
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::scoped!(UnorderedSetWasmCode, live_wasm_code = UnorderedSetWasmCode::new());
        let range = isolate.wasm_stacks();
        for stack in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            if stack.is_active() {
                // The active stack's jump buffer does not match the current state, use
                // the thread info below instead.
                continue;
            }
            if !stack.has_frames() && stack.jmpbuf().pc != NULL_ADDRESS {
                // This is a WasmFX stack that has been reserved for a new continuation
                // but hasn't been started yet. It does not contain any frames yet, but
                // the jump buffer PC points to the stack entry wrapper, so we must keep
                // the wrapper alive.
                let stack_entry_wrapper = get_wasm_code_manager().lookup_code_isolate(isolate, stack.jmpbuf().pc);
                rt::dcheck!(!stack_entry_wrapper.is_null());
                rt::dcheck!(matches!(stack_entry_wrapper.kind(), WasmCodeKind::WasmStackEntryWrapper));
                live_wasm_code.insert_copy(stack_entry_wrapper.p());
                continue;
            }
            rt::local!(it = StackFrameIterator::construct_with_stack(isolate, stack.get()));
            while !it.done() {
                let frame = it.frame();
                report_live_code_from_frame_for_gc(isolate, frame, live_wasm_code.p());
                it.advance();
            }
        }
        {
            rt::local!(
                it = StackFrameIterator::construct_with_thread_local_top_and_first_stack_only(
                    isolate,
                    isolate.thread_local_top_mut(),
                    FirstStackOnly { _empty: 0 }
                )
            );
            while !it.done() {
                let frame = it.frame();
                report_live_code_from_frame_for_gc(isolate, frame, live_wasm_code.p());
                it.advance();
            }
        }
        check_no_archived_threads(isolate);
        // Flush the code lookup cache, since it may refer to some code we
        // are going to release.
        get_wasm_code_manager().flush_code_lookup_cache(isolate);
        self.report_live_code_for_gc(isolate, live_wasm_code.p());
    }

    /// Add potentially dead code. The occurrence in the set of potentially dead
    /// code counts as a reference, and is decremented on the next GC.
    pub unsafe fn add_potentially_dead_code(&self, code: Ptr<WasmCode>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(code.is_dying()); // Caller just marked it as such.
        self.potentially_dead_code.insert_copy(code.p());
        // DCHECK(added.second);
        self.m().new_potentially_dead_code_size =
            self.new_potentially_dead_code_size.wrapping_add(code.instructions().size());
        if V8_FLAGS.wasm_code_gc.to_value() {
            // Trigger a GC if 64kB plus 10% of committed code are potentially dead.
            let dead_code_limit: usize = if V8_FLAGS.stress_wasm_code_gc.to_value() {
                0
            } else {
                (64 * KB) as usize + get_wasm_code_manager().committed_code_space() / 10
            };
            if self.new_potentially_dead_code_size > dead_code_limit {
                self.trigger_code_gc_locked(dead_code_limit);
            }
        }
    }

    pub unsafe fn trigger_code_gc_locked(&self, dead_code_limit: usize) {
        let inc_gc_count = self.num_code_gcs_triggered < i8::MAX;
        if eq_unique_ptr(self.current_gc_info, Ptr::null()) {
            if inc_gc_count {
                self.m().num_code_gcs_triggered = self.num_code_gcs_triggered.wrapping_add(1);
            }
            trace_code_gc!(
                self.new_potentially_dead_code_size,
                dead_code_limit,
                c"[wasm-gc] Triggering GC (potentially dead: %zu bytes; limit: %zu bytes).\n"
            );
            self.trigger_gc(self.num_code_gcs_triggered);
        } else if self.current_gc_info.next_gc_sequence_index == 0 {
            if inc_gc_count {
                self.m().num_code_gcs_triggered = self.num_code_gcs_triggered.wrapping_add(1);
            }
            trace_code_gc!(self.new_potentially_dead_code_size, dead_code_limit, c"[wasm-gc] Scheduling another GC after the current one (potentially dead: %zu bytes; limit: %zu bytes).\n");
            self.current_gc_info.m().next_gc_sequence_index = self.num_code_gcs_triggered;
            // DCHECK_NE(0, current_gc_info->next_gc_sequence_index);
        }
    }

    /// Allow tests to trigger a GC independently of adding potentially dead code.
    pub unsafe fn trigger_code_gc_for_testing(&self) {
        if !V8_FLAGS.wasm_code_gc.to_value() {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if V8_FLAGS.trace_wasm_code_gc.to_value() {
            printf(c"[wasm-gc] Wasm Code GC explicitly requested for testing:\n".p(), rt::va!());
        }
        if self.potentially_dead_code.empty() {
            // Let's not waste a GC sequence index when there is no code to free.
            if V8_FLAGS.trace_wasm_code_gc.to_value() {
                printf(c"[wasm-gc] But there is nothing to do.\n".p(), rt::va!());
            }
            return;
        }
        self.trigger_code_gc_locked(0);
    }

    pub unsafe fn free_dead_code(
        &self,
        dead_code: Ptr<UnorderedMapWasmCode>,
        dead_import_wrappers: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>,
        dead_stack_wrappers: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.free_dead_code_locked(dead_code, dead_import_wrappers, dead_stack_wrappers);
    }

    pub unsafe fn free_dead_code_locked(
        &self,
        dead_code: Ptr<UnorderedMapWasmCode>,
        dead_import_wrappers: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>,
        dead_stack_wrappers: Ptr<vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>>,
    ) {
        let begin = dead_code.begin();
        let end = dead_code.end();
        while !eq_hash_const_iterator(begin, end) {
            let dead_code_entry = begin.deref();
            let native_module = dead_code_entry.first;
            let code_vec = dead_code_entry.second.p();
            if V8_FLAGS.trace_wasm_code_gc.to_value() {
                printf(
                    c"[wasm-gc] Freeing %zu code object%s of module %p.\n".p(),
                    rt::va!(
                        code_vec.size(),
                        if code_vec.size() == 1 { Ptr::new(rt::EMPTY.as_ptr()) } else { c"s".p() },
                        native_module
                    ),
                );
            }
            native_module.free_code(vector_of_vector_2(code_vec));
            begin.inc();
        }
        if dead_import_wrappers.size() != 0 {
            trace_code_gc!(
                dead_import_wrappers.size(),
                (if dead_import_wrappers.size() == 1 { Ptr::new(rt::EMPTY.as_ptr()) } else { c"s".p() }),
                c"[wasm-gc] Freeing %zu import wrapper%s.\n"
            );
            get_wasm_import_wrapper_cache().free(dead_import_wrappers);
        }
        if dead_stack_wrappers.size() != 0 {
            trace_code_gc!(
                dead_stack_wrappers.size(),
                (if dead_stack_wrappers.size() == 1 { Ptr::new(rt::EMPTY.as_ptr()) } else { c"s".p() }),
                c"[wasm-gc] Freeing %zu stack wrapper%s.\n"
            );
            get_wasm_stack_entry_wrapper_cache().free(dead_stack_wrappers);
        }
    }

    pub unsafe fn get_or_create_script(
        &self,
        mut isolate: Ptr<Isolate>,
        native_module: Ptr<shared_ptr<NativeModule>>,
        source_url: string_view,
    ) -> DirectHandle<Script> {
        {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            // DCHECK(isolates.contains(isolate));
            let scripts = self.isolates.index_copy_3(isolate.p()).scripts.p();
            let it = scripts.find_mut_3(Ptr::to(&mut native_module.get()));
            if !unordered_map::eq(it, scripts.end_mut()) {
                let handles = it.second.p();
                // DCHECK(!handles.empty());
                let mut matching_script = <DirectHandle<Script>>::new();
                // Remove weak handles for scripts that have been garbage-collected in the
                // meantime, and in the same pass find a live script with a matching
                // source URL.
                crate::lib::vector::erase_if::<WeakScriptHandle>(handles, {
                    let matching_script = matching_script.p();
                    let isolate = isolate.p();
                    move |handle: Ptr<WeakScriptHandle>| -> bool {
                        let weak_global_handle = handle.handle();
                        if weak_global_handle.is_null() {
                            return true;
                        }
                        if (*matching_script).is_null() && handle.matches_source_url(source_url) {
                            *matching_script.m() = DirectHandle::make(weak_global_handle.deref(), *isolate);
                        }
                        false
                    }
                });
                if !matching_script.is_null() {
                    return matching_script;
                }
                if handles.empty() {
                    scripts.erase(it);
                }
            }
        }
        // Temporarily release the mutex to let the GC collect native modules.
        let mut script = create_wasm_script(isolate, shared_ptr::new_copy(*native_module), source_url);
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // DCHECK(isolates.contains(isolate));
        let handles = self.isolates.index_copy_3(isolate.p()).scripts.index(Ptr::to(&mut native_module.get()));
        // DCHECK(std::none_of(handles.begin(), handles.end(), [source_url](const WeakScriptHandle& handle) { return
        //     !handle.handle().is_null() && handle.matches_source_url(source_url); }));
        handles.emplace_back_ref_ref_2::<DirectHandle<Script>, Ptr<Isolate>>(script.p(), isolate.p());
        script
    }

    /// Returns a barrier allowing background compile operations if valid and
    /// preventing this object from being destroyed.
    pub unsafe fn get_barrier_for_background_compile(&self) -> shared_ptr<OperationsBarrier> {
        shared_ptr::new_copy(self.operations_barrier)
    }

    pub unsafe fn trigger_gc(&self, gc_sequence_index: i8) {
        // DCHECK_NULL(current_gc_info);
        // DCHECK(v8_flags.wasm_code_gc);
        self.m().new_potentially_dead_code_size = 0;
        self.current_gc_info.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<CurrentGCInfo>()).cast::<CurrentGCInfo>();
            p.construct(gc_sequence_index);
            p
        });
        // Add all potentially dead code to this GC, and trigger a GC task in each
        // known isolate. We can't limit the isolates to those that contributed
        // potentially-dead WasmCode objects, because wrappers don't point back
        // at a NativeModule or Isolate.
        let begin = self.potentially_dead_code.begin_mut();
        let end = self.potentially_dead_code.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let code = *begin.deref();
            self.current_gc_info.dead_code.insert_copy(code.p());
            begin.inc();
        }
        let begin_2 = self.isolates.begin_mut();
        let end_2 = self.isolates.end_mut();
        while !unordered_map::eq(begin_2, end_2) {
            let entry = begin_2.deref();
            let isolate = entry.first;
            let gc_task = self.current_gc_info.outstanding_isolates.index_copy_2(isolate.p());
            if (*gc_task).is_null() {
                rt::scoped!(unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>, new_task = make_unique_wasm_gc_foreground_task(isolate));
                *gc_task.m() = new_task.get();
                // DCHECK(isolates.contains(isolate));
                self.isolates.index_copy_3(isolate.p()).foreground_task_runner.post_task(
                    unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wasm_gc_foreground_task(new_task.p()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_257_VALUE.p() }),
                );
            }
            isolate.stack_guard().request_wasm_code_gc();
            begin_2.inc();
        }
        trace_code_gc!(
            self.current_gc_info.gc_sequence_index as i32,
            self.current_gc_info.dead_code.size(),
            c"[wasm-gc] Starting GC (nr %d). Number of potentially dead code objects: %zu\n"
        );
        // Ensure that there are outstanding isolates that will eventually finish this
        // GC. If there are no outstanding isolates, we finish the GC immediately.
        self.potentially_finish_current_gc();
        // DCHECK(current_gc_info == nullptr || !current_gc_info->outstanding_isolates.empty());
    }

    /// Remove an isolate from the outstanding isolates of the current GC. Returns
    /// true if the isolate was still outstanding, false otherwise. Hold {mutex}
    /// when calling this method.
    // DCHECK_NOT_NULL(current_gc_info);
    pub unsafe fn remove_isolate_from_current_gc(&self, isolate: Ptr<Isolate>) -> bool {
        self.current_gc_info.outstanding_isolates.erase_value(isolate.p()) != 0
    }

    /// Finish a GC if there are no more outstanding isolates. Hold {mutex} when
    /// calling this method.
    pub unsafe fn potentially_finish_current_gc(&self) {
        trace_code_gc!(
            self.current_gc_info.dead_code.size(),
            self.current_gc_info.outstanding_isolates.size(),
            c"[wasm-gc] Remaining dead code objects: %zu; outstanding isolates: %zu.\n"
        );
        // If there are more outstanding isolates, return immediately.
        if !self.current_gc_info.outstanding_isolates.empty() {
            return;
        }
        // All remaining code in {current_gc_info->dead_code} is really dead.
        // Remove it from the set of potentially dead code, and decrement its
        // ref count.
        let mut num_freed: usize = 0;
        rt::scoped!(UnorderedMapWasmCode, dead_code = UnorderedMapWasmCode::new());
        rt::scoped!(
            vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
            dead_import_wrappers = vector::<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>::new()
        );
        rt::scoped!(
            vector<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>,
            dead_stack_wrappers = vector::<Ptr<WasmCode>, allocator<Ptr<WasmCode>>>::new()
        );
        let range = self.current_gc_info.dead_code.p();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let code = *begin.deref();
            // DCHECK(potentially_dead_code.contains(code));
            rt::dcheck!(code.is_dying());
            self.potentially_dead_code.erase_value(code.p());
            if code.dec_ref_on_dead_code() {
                let native_module = code.native_module();
                if !native_module.is_null() {
                    dead_code.index_copy(native_module.p()).push_back_copy(code);
                } else if matches!(code.kind(), WasmCodeKind::WasmStackEntryWrapper) {
                    dead_stack_wrappers.push_back_copy(code);
                } else {
                    dead_import_wrappers.push_back_copy(code);
                }
                num_freed = num_freed.wrapping_add(1);
            }
            begin.inc();
        }
        self.free_dead_code_locked(dead_code.p(), dead_import_wrappers.p(), dead_stack_wrappers.p());
        trace_code_gc!(
            self.current_gc_info.dead_code.size(),
            num_freed,
            c"[wasm-gc] Found %zu dead code objects, freed %zu.\n"
        );
        let next_gc_sequence_index = self.current_gc_info.next_gc_sequence_index;
        self.current_gc_info.reset::<(), (), (), ()>(Ptr::null());
        if next_gc_sequence_index != 0 {
            self.trigger_gc(next_gc_sequence_index);
        }
    }

    pub unsafe fn decode_all_name_sections(&self, target: Ptr<CanonicalTypeNamesProvider>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let begin = self.native_modules.begin_mut();
        let end = self.native_modules.end_mut();
        while !unordered_map::eq(begin, end) {
            let parts = begin.deref();
            let native_module = parts.first.p();
            target.decode_names(*native_module);
            begin.inc();
        }
    }

    /// Returns an approximation of current off-heap memory used by this engine,
    /// excluding code space.
    pub unsafe fn estimate_current_memory_consumption(&self) -> usize {
        let mut result: usize = size_of::<Self>();
        result = result.wrapping_add(get_canonical_type_names_provider().estimate_current_memory_consumption());
        result = result.wrapping_add(self.type_canonicalizer.estimate_current_memory_consumption());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            result = result.wrapping_add(content_size_map_2(self.async_compile_jobs.p()));
            result = result.wrapping_add(self.async_compile_jobs.size().wrapping_mul(size_of::<AsyncCompileJob>()));
            result = result.wrapping_add(content_size_unordered_set(self.potentially_dead_code.p()));
            // TODO(14106): Do we care about {compilation_stats}?
            // TODO(14106): Do we care about {code_tracer}?

            result = result.wrapping_add(content_size_map_2(self.isolates.p()));
            result = result.wrapping_add(self.isolates.size().wrapping_mul(size_of::<IsolateInfo>()));
            let begin = self.isolates.begin();
            let end = self.isolates.end();
            while !eq_hash_const_iterator(begin, end) {
                let parts = begin.deref();
                let isolate_info = parts.second.p();
                result = result.wrapping_add(content_size_unordered_set(isolate_info.native_modules.p()));
                result = result.wrapping_add(content_size_map_2(isolate_info.scripts.p()));
                let range = isolate_info.scripts.p();
                let begin_2 = range.begin_mut();
                let end_2 = range.end_mut();
                while !unordered_map::eq(begin_2, end_2) {
                    let parts_2 = begin_2.deref();
                    let script_handles = parts_2.second.p();
                    result = result.wrapping_add(content_size(script_handles));
                    begin_2.inc();
                }
                result = result.wrapping_add(content_size_map_2(isolate_info.code_to_log.p()));
                begin.inc();
            }
            result = result.wrapping_add(content_size_map_2(self.native_modules.p()));
            result = result.wrapping_add(self.native_modules.size().wrapping_mul(size_of::<NativeModuleInfo>()));
            let begin_2 = self.native_modules.begin();
            let end_2 = self.native_modules.end();
            while !eq_hash_const_iterator(begin_2, end_2) {
                let parts = begin_2.deref();
                let native_module = parts.first.p();
                let native_module_info = parts.second.p();
                result = result.wrapping_add((*native_module).estimate_current_memory_consumption());
                result = result.wrapping_add(content_size_unordered_set(native_module_info.isolates.p()));
                begin_2.inc();
            }
            if self.current_gc_info.to_bool() {
                result = result.wrapping_add(size_of::<CurrentGCInfo>());
                result = result.wrapping_add(content_size_map_2(self.current_gc_info.outstanding_isolates.p()));
                result = result.wrapping_add(content_size_unordered_set(self.current_gc_info.dead_code.p()));
            }
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_value() {
            printf(c"WasmEngine: %zu\n".p(), rt::va!(result));
        }
        result
    }

    /// Print the current memory consumption estimate to standard output.
    pub unsafe fn print_current_memory_consumption_estimate(&self) {
        // DCHECK(v8_flags.print_wasm_offheap_memory_size);
        printf(c"Off-heap memory size of WasmEngine: %zu\n".p(), rt::va!(self.estimate_current_memory_consumption()));
    }

    pub unsafe fn get_deopts_executed_count(&self) -> i32 { self.deopts_executed.load(memory_order_::RELAXED) }

    pub unsafe fn increment_deopts_executed_count(&self) -> i32 {
        let previous_value = self.deopts_executed.fetch_add(1, MEMORY_ORDER_RELAXED);
        previous_value.wrapping_add(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalWasmState {
    /// Note: The order of fields is important here, as the WasmEngine's destructor
    /// must run first. It contains a barrier which ensures that background threads
    /// finished, and that has to happen before the WasmCodeManager gets destroyed.
    pub code_manager: WasmCodeManager,
    pub import_wrapper_cache: WasmImportWrapperCache,
    pub stack_wrapper_cache: WasmStackEntryWrapperCache,
    pub engine: WasmEngine,
    pub type_names_provider: CanonicalTypeNamesProvider,
}

impl GlobalWasmState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.code_manager.construct();
        self.import_wrapper_cache.construct();
        self.stack_wrapper_cache.construct();
        self.engine.construct();
        self.type_names_provider.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.type_names_provider.destroy();
        self.engine.destroy();
        self.stack_wrapper_cache.destroy();
        self.import_wrapper_cache.destroy();
        self.code_manager.destroy();
    }
}

pub static GLOBAL_WASM_STATE: rt::Global<Ptr<GlobalWasmState>> = rt::Global::new(Ptr::null());

impl WasmEngine {
    /// Call on process start and exit.
    pub unsafe fn initialize_once_per_process() {
        rt::dcheck!((*GLOBAL_WASM_STATE.p()).is_null());
        let p = rt::operator_new(size_of::<GlobalWasmState>()).cast::<GlobalWasmState>();
        *p.m() = rt::zeroed!(GlobalWasmState);
        p.construct();
        *GLOBAL_WASM_STATE.p().m() = p;
        get_process_wide_wasm_code_pointer_table().initialize();
    }

    pub unsafe fn global_tear_down() {
        // Note: This can be called multiple times in a row (see
        // test-api/InitializeAndDisposeMultiple). This is fine, as
        // {global_wasm_state} will be nullptr then.
        let p = *GLOBAL_WASM_STATE.p();
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
        *GLOBAL_WASM_STATE.p().m() = Ptr::null();
        get_process_wide_wasm_code_pointer_table().tear_down();
    }
}

// DCHECK_NOT_NULL(global_wasm_state);
pub unsafe fn get_wasm_engine() -> Ptr<WasmEngine> { (*GLOBAL_WASM_STATE.p()).engine.p() }

// DCHECK_NOT_NULL(global_wasm_state);
pub unsafe fn get_wasm_code_manager() -> Ptr<WasmCodeManager> { (*GLOBAL_WASM_STATE.p()).code_manager.p() }

// DCHECK_NOT_NULL(global_wasm_state);
pub unsafe fn get_wasm_import_wrapper_cache() -> Ptr<WasmImportWrapperCache> {
    (*GLOBAL_WASM_STATE.p()).import_wrapper_cache.p()
}

// DCHECK_NOT_NULL(global_wasm_state);
pub unsafe fn get_wasm_stack_entry_wrapper_cache() -> Ptr<WasmStackEntryWrapperCache> {
    (*GLOBAL_WASM_STATE.p()).stack_wrapper_cache.p()
}

// DCHECK_NOT_NULL(global_wasm_state);
pub unsafe fn get_canonical_type_names_provider() -> Ptr<CanonicalTypeNamesProvider> {
    (*GLOBAL_WASM_STATE.p()).type_names_provider.p()
}

/// {max_mem_pages} is declared in wasm-limits.h.
pub unsafe fn max_mem32_pages() -> u32 {
    const {
        assert!(
            V8_MAX_WASM_MEMORY32_PAGES * WASM_PAGE_SIZE <= JSArrayBuffer::MAX_BYTE_LENGTH,
            "Wasm memories must not be bigger than JSArrayBuffers"
        )
    };
    const { assert!(V8_MAX_WASM_MEMORY32_PAGES <= MAX_UINT32 as usize) };
    (V8_MAX_WASM_MEMORY32_PAGES as u32).min(V8_FLAGS.wasm_max_mem_pages.value())
}

pub unsafe fn max_mem64_pages() -> u32 {
    const {
        assert!(
            V8_MAX_WASM_MEMORY64_PAGES * WASM_PAGE_SIZE <= JSArrayBuffer::MAX_BYTE_LENGTH,
            "Wasm memories must not be bigger than JSArrayBuffers"
        )
    };
    const { assert!(V8_MAX_WASM_MEMORY64_PAGES <= MAX_UINT32 as usize) };
    (V8_MAX_WASM_MEMORY64_PAGES as u32).min(V8_FLAGS.wasm_max_mem_pages.value())
}

/// {max_table_size} is declared in wasm-limits.h.
pub unsafe fn max_table_size() -> u32 { (V8_MAX_WASM_TABLE_SIZE as u32).min(V8_FLAGS.wasm_max_table_size.value()) }

/// {max_table_init_entries} is declared in wasm-limits.h.
pub unsafe fn max_table_init_entries() -> u32 {
    (V8_MAX_WASM_TABLE_INIT_ENTRIES as u32).min(V8_FLAGS.wasm_max_table_size.value())
}

/// {max_module_size} is declared in wasm-limits.h.
pub unsafe fn max_module_size() -> usize {
    // Clamp the value of --wasm-max-module-size between 16 and the maximum
    // that the implementation supports.
    let min: usize = 16;
    let max = V8_MAX_WASM_MODULE_SIZE;
    const { assert!(16 <= V8_MAX_WASM_MODULE_SIZE) };
    rt::clamp(V8_FLAGS.wasm_max_module_size.value(), min, max)
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_engine.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
