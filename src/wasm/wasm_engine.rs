// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-engine.cc, src/wasm/wasm-engine.h

use crate::include::{v8_isolate, v8_maybe};
use crate::include::v8_callbacks::{GCCallbackFlags, GCType, GC_TYPE_MARK_SWEEP_COMPACT};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_platform::{Platform, Task, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_wasm::ModuleCachingInterface;
use crate::lib::{map, unordered_map};
use crate::lib::array::array;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBool, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl,
    atomic, memory_order_,
};
use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, lt_strong_ordering_2};
use crate::lib::functional::{HashPtr, Lt, __policy_storage, less};
use crate::lib::hash_table::{
    HashNodeCodeToLogPerModule, __hash_const_iterator, __hash_iterator, __hash_node, ne_hash_const_iterator,
};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{
    LazySynthThreeWayComparatorNativeModuleNativeModuleCacheKey, MapIteratorNativeModule, MapNativeModule, ne,
};
use crate::lib::memory::{
    ConstructWithGlobal, ConstructWithIsolate, DefaultDeleteArray, Delete, UniquePtrArray_2, allocator, default_delete,
    eq_unique_ptr, eq_x, make_shared_2, make_unique, make_unique_isolate, make_unique_with_args_unique_ptr, shared_ptr,
    unique_ptr, weak_ptr,
};
use crate::lib::optional::{
    NULLOPT_STATIC, OptionalMoveBaseNativeModule, OptionalStorageBaseNativeModule, nullopt_t, optional_2,
};
use crate::lib::ostream::ostream;
use crate::lib::set::SetNativeModule;
use crate::lib::source_location::{
    SOURCE_LOCATION_IMPL_266_VALUE, SOURCE_LOCATION_IMPL_367_VALUE, SOURCE_LOCATION_IMPL_618_VALUE,
    SOURCE_LOCATION_IMPL_731_VALUE, source_location,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::__tree_node;
use crate::lib::unordered_map::{
    UnorderedMapAsyncCompileJob, UnorderedMapCodeToLogPerModule, UnorderedMapIsolateInfo, UnorderedMapNativeModuleInfo,
    UnorderedMapWasmCode, UnorderedMapWasmGCForegroundTask, UnorderedMapWeakScriptHandle, __hash_map_const_iterator,
    __hash_map_iterator, eq_hash_const_iterator,
};
use crate::lib::unordered_set::{UnorderedSetIsolate, UnorderedSetNativeModule, UnorderedSetWasmCode};
use crate::lib::utility::{
    PairAsyncCompileJobConst, PairIsolateConstIsolateInfo, PairNativeModuleCacheKeyConst,
    PairNativeModuleConstWasmCode, PairNativeModuleConstWeakScriptHandle, PairNativeModulePtr, PairTaskRunner,
    make_pair_move,
};
use crate::lib::vector::{
    VectorAsyncCompileJob, VectorNativeModulePair, VectorNativeModuleSharedPtr, VectorNativeModuleWeakPtr,
    VectorStackMemory, vector,
};
use crate::opaque::{
    HashValueTypeAsyncCompileJob, HashValueTypeIsolateInfo, HashValueTypeNativeModuleInfo, HashValueTypeWasmCode,
    HashValueTypeWeakScriptHandle, ValueTypeNativeModule,
};
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{cmp_eq_impl_ptr_5, cmp_ne_impl_4, fatal, v8_fatal};
use crate::src::base::memory::memory;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_2, vector_of_with_size};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::common::globals::{AllocationType, MAX_INT, MAX_UINT32, ScriptEventType};
use crate::src::compiler::wasm_call_descriptors::WasmCallDescriptors;
use crate::src::copies::base::logging::cmp_eq_impl_thread_id;
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_2};
use crate::src::copies::lib::algorithm::any_of_isolate;
use crate::src::copies::lib::memory::{make_unique_isolate_info, make_unique_native_module_info};
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::unordered_set::erase_if;
use crate::src::copies::lib::vector::erase_if_weak_script_handle;
use crate::src::debug::debug::Debug;
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::diagnostics::compilation_statistics::{
    AsPrintableStatistics, CompilationStatistics, print_as_printable_statistics,
};
use crate::src::execution::frames::{
    FirstStackOnly, StackFrame, StackFrameIterator, StackFrameIteratorBase, WasmFrame, WasmStackEntryFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, New};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManaged;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::script::{Script, ScriptCompilationState, ScriptType};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::{JSAny, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::print_f;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::compilation_environment::CompilationState;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::module_compiler::{AsyncCompileJob, compile_to_native_module, validate_and_set_builtin_imports};
use crate::src::wasm::module_decoder::{DecodingMethod, decode_wasm_module_isolate};
use crate::src::wasm::module_instantiate::instantiate_to_instance_object;
use crate::src::wasm::names_provider::CanonicalTypeNamesProvider;
use crate::src::wasm::pgo::{ProfileInformation, load_profile_from_file};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::std_object_sizes::{content_size, content_size_map_2, content_size_unordered_set};
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::{
    NativeModule, RemoveFilter, WasmCode, WasmCodeKind, WasmCodeManager, WasmCodeRefScope,
};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, OSR_TARGET_OFFSET, SectionCode, UNKNOWN_SECTION_CODE, WASM_PAGE_SIZE,
};
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, WasmImportWrapperCache};
use crate::src::wasm::wasm_limits::{
    V8_MAX_WASM_MEMORY32_PAGES, V8_MAX_WASM_MEMORY64_PAGES, V8_MAX_WASM_MODULE_SIZE, V8_MAX_WASM_TABLE_INIT_ENTRIES,
    V8_MAX_WASM_TABLE_SIZE,
};
use crate::src::wasm::wasm_module::{
    ModuleWireBytes, WasmDebugSymbols, WasmDebugSymbolsType, WasmFunction, WasmModule, get_wire_bytes_hash,
};
use crate::src::wasm::wasm_objects::{InternalizeString, WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_result::{ErrorThrower, Result, WasmError};
use crate::src::wasm::wasm_stack_wrapper_cache::{
    StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash, WasmStackEntryWrapperCache,
};
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;
use crate::src::zone::accounting_allocator::{AccountingAllocator, TracingAccountingAllocator};
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::function;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationResultResolver {
    pub vptr: *const rt::Table,
}

impl CompilationResultResolver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(COMPILATION_RESULT_RESOLVER_VTABLE) } }

    #[inline(always)]
    pub unsafe fn on_compilation_succeeded(this: *mut Self, result: DirectHandle<WasmModuleObject>) {
        ((**(this as *const *const CompilationResultResolverVtable)).on_compilation_succeeded)(
            this,
            rt::same_bytes(result),
        )
    }

    #[inline(always)]
    pub unsafe fn on_compilation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        ((**(this as *const *const CompilationResultResolverVtable)).on_compilation_failed)(
            this,
            rt::same_bytes(error_reason),
        )
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: CompilationResultResolverVtable {
            on_compilation_succeeded: |p0, p1| rt::pure_virtual(),
            on_compilation_failed: |p0, p1| rt::pure_virtual(),
            destroy: CompilationResultResolver::destroy,
            delete: |p0| unsafe {
                CompilationResultResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiationResultResolver {
    pub vptr: *const rt::Table,
}

impl InstantiationResultResolver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(INSTANTIATION_RESULT_RESOLVER_VTABLE) } }

    #[inline(always)]
    pub unsafe fn on_instantiation_succeeded(this: *mut Self, result: DirectHandle<WasmInstanceObject>) {
        ((**(this as *const *const InstantiationResultResolverVtable)).on_instantiation_succeeded)(
            this,
            rt::same_bytes(result),
        )
    }

    #[inline(always)]
    pub unsafe fn on_instantiation_failed(this: *mut Self, error_reason: DirectHandle<JSAny>) {
        ((**(this as *const *const InstantiationResultResolverVtable)).on_instantiation_failed)(
            this,
            rt::same_bytes(error_reason),
        )
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const InstantiationResultResolverVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        type_info: std::ptr::null(),
        slots: InstantiationResultResolverVtable {
            on_instantiation_succeeded: |p0, p1| rt::pure_virtual(),
            on_instantiation_failed: |p0, p1| rt::pure_virtual(),
            destroy: InstantiationResultResolver::destroy,
            delete: |p0| unsafe {
                InstantiationResultResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

rt::forward!(InstantiationResultResolver as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    pub unsafe fn construct(this: *mut Self) {
        MapNativeModule::construct(&raw mut (*this).map);
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).cache_cv);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConditionVariable::destroy(&raw mut (*this).cache_cv);
        Mutex::destroy(&raw mut (*this).mutex);
        MapNativeModule::destroy_5(&raw mut (*this).map);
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
    pub bytes: ConstVector<u8>,
}

impl NativeModuleCacheKey {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        bytes: *const ConstVector<u8>,
    ) {
        (*this).prefix_hash = prefix_hash;
        (*this).enabled_features = enabled_features;
        CompileTimeImports::construct_move(&raw mut (*this).compile_imports, compile_imports);
        (*this).bytes = *bytes;
    }

    #[inline]
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        if (*this).prefix_hash != (*other).prefix_hash {
            // Streaming keys have empty bytes, so we only check this invariant
            // when both keys have full bytes.
            return (*this).prefix_hash < (*other).prefix_hash;
        }
        if (*this).bytes.size() != (*other).bytes.size() {
            return (*this).bytes.size() < (*other).bytes.size();
        }
        let cmp = (*this).enabled_features.base.cmp((*other).enabled_features.base);
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return lt_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 });
        }
        let cmp = CompileTimeImports::cmp(&raw const (*this).compile_imports, &raw const (*other).compile_imports);
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return lt_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 });
        }
        // Fast path when the base pointers are the same.
        // Also handles the {nullptr} case which would be UB for memcmp.
        if (*this).bytes.begin() == (*other).bytes.begin() {
            return false;
        }
        rt::memcmp(
            (*this).bytes.begin() as *const rt::c_void,
            (*other).bytes.begin() as *const rt::c_void,
            (*this).bytes.size(),
        ) < 0
    }
}

impl rt::Destroy for NativeModuleCacheKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleCacheKey) { NativeModuleCacheKey::destroy(this) }
}

impl NativeModuleCacheKey {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            prefix_hash: (*other).prefix_hash,
            enabled_features: (*other).enabled_features,
            compile_imports: CompileTimeImports::new_copy(&raw const (*other).compile_imports),
            bytes: (*other).bytes,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileTimeImports::destroy(&raw mut (*this).compile_imports); }
}

rt::forward!(NativeModuleCacheKey as NewWithZone<*const NativeModuleCacheKey, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(NativeModuleCacheKey as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(NativeModuleCacheKey as Lt: lt(this: *const Self, other: *const Self) -> bool = Self::lt);

/// The central data structure that represents an engine instance capable of
/// loading, instantiating, and executing Wasm code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine {
    pub allocator: TracingAccountingAllocator,
    pub next_compilation_id: atomic<i32, AtomicBaseTrue<i32>>,
    /// Counter for number of times a deopt was executed.
    pub deopts_executed: atomic<i32, AtomicBaseTrue<i32>>,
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
    pub num_isolates_with_code_logging: atomic<usize, AtomicBaseTrue<usize>>,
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
    pub unsafe fn allocator(this: *mut Self) -> *mut AccountingAllocator {
        &raw mut (*this).allocator as *mut AccountingAllocator
    }

    #[inline]
    pub unsafe fn type_canonicalizer(this: *mut Self) -> *mut TypeCanonicalizer { &raw mut (*this).type_canonicalizer }

    #[inline]
    pub unsafe fn call_descriptors(this: *mut Self) -> *mut WasmCallDescriptors { &raw mut (*this).call_descriptors }

    /// Set the {had_nondeterminism} flag.
    #[inline]
    pub unsafe fn set_had_nondeterminism() {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            HAD_NONDETERMINISM.p() as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            true,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Clear the {had_nondeterminism} flag and return whether nondeterminism was
    /// detected before clearing.
    #[inline]
    pub unsafe fn clear_nondeterminism() -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            HAD_NONDETERMINISM.p() as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            false,
            MEMORY_ORDER_RELAXED,
        )
    }
}

macro_rules! trace_code_gc {
    ($a:expr, $a_2:expr, $text:literal) => {
        if crate::src::flags::flags::V8_FLAGS.trace_wasm_code_gc.to_bool() {
            crate::src::utils::utils::print_f($text.as_ptr(), rt::va!($a, $a_2));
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
    pub next: *mut WasmOrphanedGlobalHandle,
    pub prev_ptr: *mut *mut WasmOrphanedGlobalHandle,
    pub location: unique_ptr<*mut usize, default_delete<*mut usize>>,
}

impl WasmOrphanedGlobalHandle {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<*mut usize, default_delete<*mut usize>>::destroy_3(&raw mut (*this).location);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            next: std::ptr::null_mut::<Self>(),
            prev_ptr: std::ptr::null_mut::<*mut Self>(),
            location: unique_ptr::<*mut usize, default_delete<*mut usize>>::new(),
        }
    }

    #[inline]
    pub unsafe fn initialize_location(
        this: *mut Self,
        mut location: unique_ptr<*mut usize, default_delete<*mut usize>>,
    ) {
        let _location = rt::guard(&raw mut location);
        unique_ptr::<*mut usize, default_delete<*mut usize>>::assign_move_unique_ptr_2(
            &raw mut (*this).location,
            &raw mut location,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_that(that: *mut Self) {
        // Destroy the global handle if it still exists.
        let location = (*that).location.get();
        if !location.is_null() {
            GlobalHandles::destroy_with_location(*location);
        }
        unique_ptr::<*mut usize, default_delete<*mut usize>>::reset_ptr_2(
            &raw mut (*that).location,
            std::ptr::null_mut::<*mut usize>(),
        );
        // Unlink and free the container.
        *(*that).prev_ptr = (*that).next;
        if !(*that).next.is_null() {
            (*(*that).next).prev_ptr = (*that).prev_ptr;
        }
        // This function could be a non-static method, but then the next line
        // would read "delete this", which is UB.
        if !that.is_null() {
            Self::destroy(that);
            rt::operator_delete(that as *mut rt::c_void);
        }
    }
}

pub static HAD_NONDETERMINISM: rt::Global<AtomicBool> = rt::Global::zeroed();

impl WasmEngine {
    pub unsafe fn new_orphaned_global_handle(
        pointer: *mut *mut WasmOrphanedGlobalHandle,
    ) -> *mut WasmOrphanedGlobalHandle {
        // No need for additional locking: this is only ever called indirectly
        // from {WasmEngine::clear_weak_script_handle()}, which holds the engine-wide
        // {mutex}.
        let orphan = rt::new_at(
            rt::operator_new(size_of::<WasmOrphanedGlobalHandle>()) as *mut WasmOrphanedGlobalHandle,
            WasmOrphanedGlobalHandle::new(),
        );
        (*orphan).next = *pointer;
        (*orphan).prev_ptr = pointer;
        if !(*orphan).next.is_null() {
            (*(*orphan).next).prev_ptr = &raw mut (*orphan).next;
        }
        *pointer = orphan;
        orphan
    }

    pub unsafe fn destroy_orphaned_global_handle(this: *mut Self, that: *mut WasmOrphanedGlobalHandle) {
        // Acquire the lock because updating the linked list must not happen
        // concurrently with {new_orphaned_global_handle} inserting a node.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        WasmOrphanedGlobalHandle::destroy_with_that(that);
    }

    pub unsafe fn free_all_orphaned_global_handles(mut start: *mut WasmOrphanedGlobalHandle) {
        // This is meant to be called from ~Isolate, so we no longer care about
        // maintaining invariants: the only task is to free memory to prevent leaks.
        while !start.is_null() {
            let next = (*start).next;
            if !start.is_null() {
                WasmOrphanedGlobalHandle::destroy(start);
                rt::operator_delete(start as *mut rt::c_void);
            }
            start = next;
        }
    }

    pub unsafe fn native_module_count(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        UnorderedMapNativeModuleInfo::size(&raw const (*this).native_modules)
    }
}

/// A task to log a set of {WasmCode} objects in an isolate. It does not own any
/// data itself, since it is owned by the platform, so lifetime is not really
/// bound to the wasm engine.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogCodesTask {
    pub base: CancelableTask,
    pub isolate: *mut Isolate,
}

impl LogCodesTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LogCodesTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }
}

rt::forward!(LogCodesTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LogCodesTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr = rt::table!(LOG_CODES_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(LOG_CODES_TASK_VTABLE, 1);
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        WasmEngine::log_outstanding_codes_for_isolate(get_wasm_engine(), (*this).isolate);
    }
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
            type_info: std::ptr::null(),
            slots: LogCodesTaskVtable {
                destroy: LogCodesTask::destroy,
                delete: |p0| unsafe {
                    LogCodesTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: LogCodesTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(LogCodesTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    LogCodesTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)) as *mut LogCodesTask
                    )
                },
                delete: |p0| unsafe {
                    LogCodesTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)) as *mut LogCodesTask
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(LogCodesTask, base.base_task)) as *mut rt::c_void
                    );
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

rt::forward!(LogCodesTask as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

pub unsafe fn check_no_archived_threads(isolate: *mut Isolate) {
    let mut archived_threads_visitor = ArchivedThreadsVisitor::new();
    ThreadManager::iterate_archived_threads(
        Isolate::thread_manager(isolate),
        &raw mut archived_threads_visitor as *mut ThreadVisitor,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArchivedThreadsVisitor {
    pub base: ThreadVisitor,
}

impl ArchivedThreadsVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadVisitor::new() };
        this.base.vptr = rt::table!(ARCHIVED_THREADS_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadVisitor::destroy(this as *mut ThreadVisitor); }

    #[inline]
    pub unsafe fn visit_thread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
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
        type_info: std::ptr::null(),
        slots: ArchivedThreadsVisitorVtable {
            visit_thread: ArchivedThreadsVisitor::visit_thread,
            destroy: ArchivedThreadsVisitor::destroy,
            delete: |p0| unsafe {
                ArchivedThreadsVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCForegroundTask {
    pub base: CancelableTask,
    pub isolate: *mut Isolate,
}

impl WasmGCForegroundTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const WasmGCForegroundTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }
}

rt::forward!(WasmGCForegroundTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl WasmGCForegroundTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        CancelableTask::construct_from_cancelable_task_manager(
            this as *mut CancelableTask,
            Isolate::cancelable_task_manager(isolate),
        );
        (*this).base.base_cancelable.vptr = rt::table!(WASM_GC_FOREGROUND_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(WASM_GC_FOREGROUND_TASK_VTABLE, 1);
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        // The stack can contain live frames, for instance when this is invoked
        // during a pause or a breakpoint.
        WasmEngine::report_live_code_from_stack_for_gc(get_wasm_engine(), (*this).isolate);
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
            type_info: std::ptr::null(),
            slots: WasmGCForegroundTaskVtable {
                destroy: WasmGCForegroundTask::destroy,
                delete: |p0| unsafe {
                    WasmGCForegroundTask::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
                run_internal: WasmGCForegroundTask::run_internal,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(WasmGCForegroundTask, base.base_task) as isize),
            type_info: std::ptr::null(),
            slots: TaskVtable {
                destroy: |p0| unsafe {
                    WasmGCForegroundTask::destroy((p0 as *mut u8).sub(offset_of!(WasmGCForegroundTask, base.base_task))
                        as *mut WasmGCForegroundTask)
                },
                delete: |p0| unsafe {
                    WasmGCForegroundTask::destroy(
                        (p0 as *mut u8).sub(offset_of!(WasmGCForegroundTask, base.base_task))
                            as *mut WasmGCForegroundTask,
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(WasmGCForegroundTask, base.base_task)) as *mut rt::c_void
                    );
                },
                run: |p0| unsafe {
                    CancelableTask::run(
                        (p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask
                    )
                },
            },
        },
    ));

rt::forward!(WasmGCForegroundTask as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearWeakScriptHandleTask {
    pub base: CancelableTask,
    /// This is owned by the Isolate to ensure correct shutdown ordering.
    pub handle: *mut WasmOrphanedGlobalHandle,
}

impl ClearWeakScriptHandleTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ClearWeakScriptHandleTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }
}

rt::forward!(ClearWeakScriptHandleTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ClearWeakScriptHandleTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        mut location: unique_ptr<*mut usize, default_delete<*mut usize>>,
    ) {
        let _location = rt::guard(&raw mut location);
        CancelableTask::construct_from_cancelable_task_manager(
            this as *mut CancelableTask,
            Isolate::cancelable_task_manager(isolate),
        );
        (*this).base.base_cancelable.vptr = rt::table!(CLEAR_WEAK_SCRIPT_HANDLE_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(CLEAR_WEAK_SCRIPT_HANDLE_TASK_VTABLE, 1);
        (*this).handle = Isolate::new_wasm_orphaned_global_handle(isolate);
        WasmOrphanedGlobalHandle::initialize_location(
            (*this).handle,
            unique_ptr::<*mut usize, default_delete<*mut usize>>::new_move(&raw mut location),
        );
    }

    // We don't override the destructor, because there is nothing to do:
    // if the task is deleted before it was run, then everything is shutting
    // down anyway, so destroying the GlobalHandle is no longer relevant (and
    // it might well be too late to do that safely).

    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        WasmEngine::destroy_orphaned_global_handle(get_wasm_engine(), (*this).handle);
        (*this).handle = std::ptr::null_mut::<WasmOrphanedGlobalHandle>();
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
        type_info: std::ptr::null(),
        slots: ClearWeakScriptHandleTaskVtable {
            destroy: ClearWeakScriptHandleTask::destroy,
            delete: |p0| unsafe {
                ClearWeakScriptHandleTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: ClearWeakScriptHandleTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ClearWeakScriptHandleTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                ClearWeakScriptHandleTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(ClearWeakScriptHandleTask, base.base_task))
                        as *mut ClearWeakScriptHandleTask,
                )
            },
            delete: |p0| unsafe {
                ClearWeakScriptHandleTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(ClearWeakScriptHandleTask, base.base_task))
                        as *mut ClearWeakScriptHandleTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ClearWeakScriptHandleTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

rt::forward!(ClearWeakScriptHandleTask as ConstructWithGlobal<Isolate, *mut usize>: construct(this: *mut Self, isolate: *mut Isolate, location: unique_ptr<*mut usize, default_delete<*mut usize>>) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakScriptHandle {
    /// Store the location in a unique_ptr so that its address stays the same even
    /// when this object is moved/copied.
    pub location: unique_ptr<*mut usize, default_delete<*mut usize>>,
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
    pub source_url: shared_ptr<[i8; 0], *const i8>,
    /// The Isolate that the handled script belongs to.
    pub isolate: *mut Isolate,
}

impl WeakScriptHandle {
    #[inline]
    pub unsafe fn new(script: DirectHandle<Script>, isolate: *mut Isolate) -> Self {
        let mut this = Self {
            location: unique_ptr::<*mut usize, default_delete<*mut usize>>::new(),
            script_id: Script::id(script.arrow().arrow().arrow()),
            is_default_url: false,
            source_url: shared_ptr::<[i8; 0], *const i8>::new(),
            isolate,
        };
        shared_ptr::<[i8; 0], *const i8>::assign_unique_ptr::<
            UniquePtrArray_2<[i8; 0], *mut i8>,
            DefaultDeleteArray<[i8; 0]>,
        >(
            &raw mut this.source_url,
            &mut rt::scoped(String::to_c_string(
                cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow().arrow().arrow()))
                    .arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0,
        );
        this.is_default_url = string_view::from_s(this.source_url.get()).starts_with_str_2(c"wasm://wasm/".as_ptr());
        let global_handle = GlobalHandles::create::<Script>(Isolate::global_handles(isolate), script.deref());
        unique_ptr::<*mut usize, default_delete<*mut usize>>::assign_move_unique_ptr_2(
            &raw mut this.location,
            &mut rt::scoped(make_unique::<*mut usize, unique_ptr<*mut usize, default_delete<*mut usize>>>(
                global_handle.base.location(),
            ))
            .0,
        );
        GlobalHandles::make_weak(this.location.get());
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        'body: {
            // Usually the destructor of this class is called after the weak callback,
            // because the Script keeps the NativeModule alive. In that case,
            // {location} is already cleared, and there is nothing to do.
            if eq_unique_ptr::<*mut usize, default_delete<*mut usize>>(
                (*this).location,
                std::ptr::null_mut::<rt::c_void>(),
            ) || (*(*this).location.deref()).is_null()
            {
                break 'body;
            }
            // In some corner cases, the Script can outlive the NativeModule.
            // We must destroy the GlobalHandle before freeing the memory that's
            // backing {location}, so that when the Script does die eventually, there
            // is no lingering weak GlobalHandle that would try to clear {location}.
            // We can't do that from arbitrary threads, so we must post a task to the
            // main thread.
            WasmEngine::clear_weak_script_handle(
                get_wasm_engine(),
                (*this).isolate,
                unique_ptr::<*mut usize, default_delete<*mut usize>>::new_move(&raw mut (*this).location),
            );
        }
        shared_ptr::<[i8; 0], *const i8>::destroy(&raw mut (*this).source_url);
        unique_ptr::<*mut usize, default_delete<*mut usize>>::destroy_3(&raw mut (*this).location);
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            location: unique_ptr::<*mut usize, default_delete<*mut usize>>::new_move(&raw mut (*other).location),
            script_id: (*other).script_id,
            is_default_url: (*other).is_default_url,
            source_url: shared_ptr::<[i8; 0], *const i8>::new_move(&raw mut (*other).source_url),
            isolate: (*other).isolate,
        }
    }

    /// Move assignment is only used for compacting the `std::vector` in
    /// `get_or_create_script`, where `this` is either cleared or already moved-from,
    /// and `other` is still alive.
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr::<*mut usize, default_delete<*mut usize>>::assign_move_unique_ptr_2(
            &raw mut (*this).location,
            &raw mut (*other).location,
        );
        (*this).script_id = (*other).script_id;
        shared_ptr::<[i8; 0], *const i8>::assign_move(&raw mut (*this).source_url, &raw mut (*other).source_url);
        (*this).is_default_url = (*other).is_default_url;
        this
    }

    #[inline]
    pub unsafe fn handle(this: *const Self) -> DirectHandle<Script> {
        DirectHandle::<Script>::from_slot(*(*this).location.deref())
    }

    /// Called by ~IsolateInfo. When the Isolate is shutting down, cleaning
    /// up properly is both no longer necessary and no longer safe to do.
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        unique_ptr::<*mut usize, default_delete<*mut usize>>::reset_ptr_2(
            &raw mut (*this).location,
            std::ptr::null_mut::<*mut usize>(),
        );
    }

    #[inline]
    pub unsafe fn script_id(this: *const Self) -> i32 { (*this).script_id }

    #[inline]
    pub unsafe fn source_url(this: *const Self) -> *const shared_ptr<[i8; 0], *const i8> {
        &raw const (*this).source_url
    }

    #[inline]
    pub unsafe fn matches_source_url(this: *const Self, source_url: string_view) -> bool {
        if source_url.empty() {
            return (*this).is_default_url;
        }
        eq(source_url, string_view::from_s((*this).source_url.get()))
    }
}

rt::forward!(WeakScriptHandle as New<DirectHandle<Script>, *mut Isolate>: new(script: DirectHandle<Script>, isolate: *mut Isolate) -> Self = Self::new);
rt::forward!(WeakScriptHandle as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(WeakScriptHandle as NewWithZone<*mut WeakScriptHandle, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(WeakScriptHandle as AssignMove<*mut WeakScriptHandle, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

/// If PGO data is being collected, keep all native modules alive, so repeated
/// runs of a benchmark (with different configuration) all use the same module.
/// This vector is protected by the global WasmEngine's mutex, but not defined in
/// the header because it's a private implementation detail.
pub static NATIVE_MODULES_KEPT_ALIVE_FOR_PGO: rt::Global<*mut VectorNativeModuleSharedPtr> = rt::Global::zeroed();

impl NativeModuleCache {
    pub unsafe fn maybe_get_native_module(
        this: *mut Self,
        wire_bytes: ConstVector<u8>,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) -> shared_ptr<NativeModule> {
        if !V8_FLAGS.wasm_native_module_cache.to_bool() {
            return <shared_ptr<NativeModule>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let prefix_hash = Self::prefix_hash(wire_bytes);
        rt::object!(
            key = NativeModuleCacheKey::construct(
                prefix_hash,
                enabled_features,
                &mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0,
                &raw const wire_bytes
            )
        );
        loop {
            let it = MapNativeModule::find_mut_2(&raw mut (*this).map, key);
            if map::eq::<
                NativeModuleCacheKey,
                optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
                __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>,
            >(it, MapNativeModule::end_mut(&raw mut (*this).map))
            {
                // Even though this exact key is not in the cache, there might be a
                // matching prefix hash indicating that a streaming compilation is
                // currently compiling a module with the same prefix. {on_finished_stream}
                // happens on the main thread too, so waiting for streaming compilation to
                // finish would create a deadlock. Instead, compile the module twice and
                // handle the conflict in {update_native_module_cache}.

                // Insert a {nullopt} entry to let other threads know that this
                // {NativeModule} is already being created on another thread.
                let _ = MapNativeModule::emplace::<
                    *mut NativeModuleCacheKey,
                    *const nullopt_t,
                    __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>,
                    *mut NativeModuleCacheKey,
                    *const nullopt_t,
                    (),
                >(&raw mut (*this).map, key, NULLOPT_STATIC.p());
                return <shared_ptr<NativeModule>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if OptionalStorageBaseNativeModule::has_value(
                &raw mut (*MapIteratorNativeModule::arrow(&raw const it)).second
                    as *const OptionalStorageBaseNativeModule,
            ) {
                {
                    let mut shared_native_module = weak_ptr::<NativeModule>::lock(optional_2::<
                        weak_ptr<NativeModule>,
                        OptionalMoveBaseNativeModule,
                    >::value_mut(
                        &raw mut (*MapIteratorNativeModule::arrow(&raw const it)).second,
                    ));
                    let _shared_native_module = rt::guard(&raw mut shared_native_module);
                    if shared_native_module.to_bool() {
                        core::mem::forget(_shared_native_module);
                        return shared_native_module;
                    }
                }
            }
            // If we are in single-threaded or predictable mode, we cannot wait for
            // other jobs to finish, since the current thread is the only one that
            // could make progress. We return nullptr instead, which will cause the
            // current job to compile the module again. The redundant result will be
            // de-duplicated in {update_native_module_cache}.
            if V8_FLAGS.predictable.to_bool() || V8_FLAGS.single_threaded.to_bool() {
                return <shared_ptr<NativeModule>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            ConditionVariable::wait(&raw mut (*this).cache_cv, &raw mut (*this).mutex);
        }
    }

    pub unsafe fn get_streaming_compilation_ownership(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) -> bool {
        if !V8_FLAGS.wasm_native_module_cache.to_bool() {
            return true;
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let it: MapIteratorNativeModule = {
            rt::temp!(t, CompileTimeImports);
            let mut t_2 = rt::room!(ConstVector<u8>);
            rt::temp!(t_3, NativeModuleCacheKey);
            NativeModuleCacheKey::construct(
                t_3.p(),
                prefix_hash,
                enabled_features,
                {
                    *t.p() = CompileTimeImports::new_copy(compile_imports);
                    t.live()
                },
                {
                    t_2 = ConstVector::<u8>::new();
                    &raw const t_2
                },
            );
            MapNativeModule::lower_bound::<
                LazySynthThreeWayComparatorNativeModuleNativeModuleCacheKey,
                less<NativeModuleCacheKey>,
            >(&raw mut (*this).map, t_3.live())
        };
        if ne::<
            NativeModuleCacheKey,
            optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
            __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>,
        >(it, MapNativeModule::end_mut(&raw mut (*this).map))
            && (*MapIteratorNativeModule::arrow(&raw const it)).first.prefix_hash == prefix_hash
        {
            return false;
        }
        rt::object!(
            key = NativeModuleCacheKey::construct(
                prefix_hash,
                enabled_features,
                &mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0,
                &ConstVector::<u8>::new()
            )
        );
        MapNativeModule::emplace::<
            *mut NativeModuleCacheKey,
            *const nullopt_t,
            __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>,
            *mut NativeModuleCacheKey,
            *const nullopt_t,
            (),
        >(&raw mut (*this).map, key, NULLOPT_STATIC.p());
        true
    }

    pub unsafe fn streaming_compilation_failed(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) {
        if !V8_FLAGS.wasm_native_module_cache.to_bool() {
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        rt::object!(
            key = NativeModuleCacheKey::construct(
                prefix_hash,
                enabled_features,
                &mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0,
                &ConstVector::<u8>::new()
            )
        );
        MapNativeModule::erase_k_native_module_cache_key(&raw mut (*this).map, key);
        ConditionVariable::notify_all(&raw mut (*this).cache_cv);
    }

    pub unsafe fn update(
        this: *mut Self,
        mut native_module: shared_ptr<NativeModule>,
        error: bool,
    ) -> shared_ptr<NativeModule> {
        let _native_module = rt::guard(&raw mut native_module);
        if !V8_FLAGS.wasm_native_module_cache.to_bool() {
            return <shared_ptr<NativeModule>>::new_move(&raw mut native_module);
        }
        let wire_bytes = NativeModule::wire_bytes(native_module.arrow());
        let prefix_hash = Self::prefix_hash(NativeModule::wire_bytes(native_module.arrow()));
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let compile_imports = NativeModule::compile_imports(native_module.arrow());
        let enabled_features = NativeModule::enabled_features(native_module.arrow());
        {
            rt::temp!(t, CompileTimeImports);
            let mut t_2 = rt::room!(ConstVector<u8>);
            rt::temp!(t_3, NativeModuleCacheKey);
            NativeModuleCacheKey::construct(
                t_3.p(),
                prefix_hash,
                enabled_features,
                {
                    *t.p() = CompileTimeImports::new_copy(compile_imports);
                    t.live()
                },
                {
                    t_2 = ConstVector::<u8>::new();
                    &raw const t_2
                },
            );
            MapNativeModule::erase_k_native_module_cache_key(&raw mut (*this).map, t_3.live());
        }
        rt::object!(
            key = NativeModuleCacheKey::construct(
                prefix_hash,
                enabled_features,
                &mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0,
                &raw const wire_bytes
            )
        );
        let it = MapNativeModule::find_mut_2(&raw mut (*this).map, key);
        if ne::<
            NativeModuleCacheKey,
            optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
            __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>,
        >(it, MapNativeModule::end_mut(&raw mut (*this).map))
        {
            if OptionalStorageBaseNativeModule::has_value(
                &raw mut (*MapIteratorNativeModule::arrow(&raw const it)).second
                    as *const OptionalStorageBaseNativeModule,
            ) {
                let mut conflicting_module = weak_ptr::<NativeModule>::lock(optional_2::<
                    weak_ptr<NativeModule>,
                    OptionalMoveBaseNativeModule,
                >::value_mut(
                    &raw mut (*MapIteratorNativeModule::arrow(&raw const it)).second,
                ));
                let _conflicting_module = rt::guard(&raw mut conflicting_module);
                if !eq_x::<NativeModule>(conflicting_module, std::ptr::null_mut::<rt::c_void>()) {
                    // This return might delete {native_module} if we were the last holder.
                    // That in turn can call {NativeModuleCache::Erase}, which takes the
                    // mutex. This is not a problem though, since the {MutexGuard} above is
                    // released before the {native_module}, per the definition order.
                    core::mem::forget(_conflicting_module);
                    return conflicting_module;
                }
            }
            MapNativeModule::erase_tree_iterator_value_type___tree_iterator___map_iterator_3(&raw mut (*this).map, it);
        }
        if !error {
            // The key now points to the new native module's owned copy of the bytes,
            // so that it stays valid until the native module is freed and erased from
            // the map.
            let _ = MapNativeModule::emplace::<
                *const NativeModuleCacheKey,
                *mut optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
                __tree_node<ValueTypeNativeModule, PairNativeModuleCacheKeyConst>,
                *const NativeModuleCacheKey,
                optional_2<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>,
                (),
            >(
                &raw mut (*this).map,
                key,
                &mut rt::scoped(
                    optional_2::<weak_ptr<NativeModule>, OptionalMoveBaseNativeModule>::from_v_native_module(
                        native_module,
                    ),
                )
                .0,
            );
        }
        ConditionVariable::notify_all(&raw mut (*this).cache_cv);
        <shared_ptr<NativeModule>>::new_move(&raw mut native_module)
    }

    pub unsafe fn erase(this: *mut Self, native_module: *mut NativeModule) {
        if !V8_FLAGS.wasm_native_module_cache.to_bool() {
            return;
        }
        // Happens in some tests where bytes are set directly.
        if NativeModule::wire_bytes(native_module).empty() {
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let prefix_hash = Self::prefix_hash(NativeModule::wire_bytes(native_module));
        {
            rt::temp!(t, CompileTimeImports);
            let mut t_2 = rt::room!(ConstVector<u8>);
            rt::temp!(t_3, NativeModuleCacheKey);
            NativeModuleCacheKey::construct(
                t_3.p(),
                prefix_hash,
                NativeModule::enabled_features(native_module),
                {
                    *t.p() = CompileTimeImports::new_copy(NativeModule::compile_imports(native_module));
                    t.live()
                },
                {
                    t_2 = NativeModule::wire_bytes(native_module);
                    &raw const t_2
                },
            );
            MapNativeModule::erase_k_native_module_cache_key(&raw mut (*this).map, t_3.live());
        }
        ConditionVariable::notify_all(&raw mut (*this).cache_cv);
    }

    /// Hash the wire bytes up to the code section header. Used as a heuristic to
    /// avoid streaming compilation of modules that are likely already in the
    /// cache. See {get_streaming_compilation_ownership}. Assumes that the bytes have
    /// already been validated.
    pub unsafe fn prefix_hash(wire_bytes: ConstVector<u8>) -> usize {
        // Compute the hash as a combined hash of the sections up to the code section
        // header, to mirror the way streaming compilation does it.
        rt::scoped!(Decoder, decoder = Decoder::with_start(wire_bytes.begin(), wire_bytes.end(), 0));
        Decoder::consume_bytes(&raw mut decoder, 8, c"module header".as_ptr());
        let mut section_id = UNKNOWN_SECTION_CODE;
        let mut hasher = Hasher::new();
        while Decoder::ok(&raw const decoder) && Decoder::more(&raw const decoder) {
            section_id = Decoder::consume_u8(&raw mut decoder, c"uint8_t".as_ptr()) as SectionCode;
            let section_size = Decoder::consume_u32v(&raw mut decoder, c"section size".as_ptr());
            if section_id == CODE_SECTION_CODE {
                Hasher::add::<u32>(&raw mut hasher, section_size);
                break;
            }
            let payload_start = Decoder::pc(&raw const decoder);
            Decoder::consume_bytes(&raw mut decoder, section_size, c"section payload".as_ptr());
            Hasher::add_range_vector(
                &raw mut hasher,
                vector_of_with_size::<*const u8, ConstVector<u8>>(payload_start, section_size as usize),
            );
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
    /// Can be null ({TimeTicks::IsNull()}) if timer is not high resolution.
    pub start_time: TimeTicks,
}

impl CurrentGCInfo {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetWasmCode::destroy(&raw mut (*this).dead_code);
        UnorderedMapWasmGCForegroundTask::destroy(&raw mut (*this).outstanding_isolates);
    }
}

rt::forward!(CurrentGCInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CurrentGCInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, gc_sequence_index: i8) {
        (*this).outstanding_isolates = UnorderedMapWasmGCForegroundTask::new();
        (*this).dead_code = UnorderedSetWasmCode::new();
        (*this).gc_sequence_index = gc_sequence_index;
        (*this).next_gc_sequence_index = 0;
        (*this).start_time = TimeTicks::new();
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
    pub code: vector<*mut WasmCode, allocator<*mut WasmCode>>,
    /// Keep the NativeModule alive while code logging is outstanding (nullptr
    /// for wrapper code).
    pub native_module: shared_ptr<NativeModule>,
}

impl IsolateInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, log_code: bool) {
        (*this).native_modules = UnorderedSetNativeModule::new();
        (*this).scripts = UnorderedMapWeakScriptHandle::new();
        (*this).log_codes = log_code;
        (*this).code_to_log = UnorderedMapCodeToLogPerModule::new();
        (*this).foreground_task_runner = <shared_ptr<TaskRunner>>::new();
        (*this).async_counters = <shared_ptr<Counters>>::new_copy(*Isolate::async_counters(isolate));
        (*this).keep_in_debug_state = false;
        let v8_isolate = isolate as *mut v8_isolate::Isolate;
        let platform = V8::get_current_platform();
        <shared_ptr<TaskRunner>>::assign_move(
            &raw mut (*this).foreground_task_runner,
            &mut rt::scoped(Platform::get_foreground_task_runner(platform, v8_isolate)).0,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Before destructing, the {WasmEngine} must have cleared outstanding code
        // to log.
        // We need the {~WeakScriptHandle} destructor in {scripts} to behave
        // differently depending on whether the Isolate is in the process of
        // being destroyed. That's the only situation where we would run the
        // {~IsolateInfo} destructor, and in that case, we can no longer post
        // the task that would destroy the {WeakScriptHandle}'s {GlobalHandle};
        // whereas if only individual entries of {scripts} get deleted, then
        // we can and should post such tasks.
        let mut begin = UnorderedMapWeakScriptHandle::begin_mut(&raw mut (*this).scripts);
        let end = UnorderedMapWeakScriptHandle::end_mut(&raw mut (*this).scripts);
        while !unordered_map::eq::<*mut NativeModule, vector<WeakScriptHandle, allocator<WeakScriptHandle>>>(begin, end)
        {
            let parts = begin.deref();
            let script_handles = &raw mut (*parts).second;
            for script_handle in rt::each(
                vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::begin_mut(script_handles).__i,
                vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::end_mut(script_handles).__i,
            ) {
                WeakScriptHandle::clear(script_handle);
            }
            __hash_map_iterator::<
                __hash_iterator<*mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>,
            >::inc(&raw mut begin);
        }
        <shared_ptr<Counters>>::destroy(&raw mut (*this).async_counters);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).foreground_task_runner);
        UnorderedMapCodeToLogPerModule::destroy_2(&raw mut (*this).code_to_log);
        UnorderedMapWeakScriptHandle::destroy_weak_script_handle(&raw mut (*this).scripts);
        UnorderedSetNativeModule::destroy(&raw mut (*this).native_modules);
    }
}

impl CodeToLogPerModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            code: vector::<*mut WasmCode, allocator<*mut WasmCode>>::new(),
            native_module: <shared_ptr<NativeModule>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<NativeModule>>::destroy(&raw mut (*this).native_module);
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::destroy(&raw mut (*this).code);
    }
}

rt::forward!(IsolateInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(CodeToLogPerModule as v8_maybe::New: new() -> Self = Self::new);
rt::forward!(CodeToLogPerModule as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl WasmEngine {
    pub unsafe fn clear_weak_script_handle(
        this: *mut Self,
        isolate: *mut Isolate,
        mut location: unique_ptr<*mut usize, default_delete<*mut usize>>,
    ) {
        let _location = rt::guard(&raw mut location);
        // This function is designed for one targeted use case, which always
        // acquires a lock on {mutex} before calling here.
        let isolate_info =
            (*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate)).get();
        rt::scoped!(
            shared_ptr<TaskRunner>,
            runner = <shared_ptr<TaskRunner>>::new_copy((*isolate_info).foreground_task_runner)
        );
        TaskRunner::post_task(
            runner.arrow(),
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_clear_weak_script_handle_task(
                &mut rt::scoped(make_unique_with_args_unique_ptr::<Isolate, *mut usize, ClearWeakScriptHandleTask>(
                    isolate,
                    &raw mut location,
                ))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_618_VALUE.p() }),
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
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetIsolate::destroy(&raw mut (*this).isolates);
        weak_ptr::<NativeModule>::destroy(&raw mut (*this).weak_ptr);
    }
}

rt::forward!(NativeModuleInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl NativeModuleInfo {
    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        Self {
            weak_ptr: weak_ptr::<NativeModule>::new_move(&raw mut native_module),
            isolates: UnorderedSetIsolate::new(),
        }
    }
}

impl WasmEngine {
    pub unsafe fn construct(this: *mut Self) {
        TracingAccountingAllocator::construct(
            &raw mut (*this).allocator,
            /* isolate */ std::ptr::null_mut::<Isolate>(),
        );
        (*this).next_compilation_id = atomic::<i32, AtomicBaseTrue<i32>>::from_d(0);
        (*this).deopts_executed = atomic::<i32, AtomicBaseTrue<i32>>::from_d(0);
        TypeCanonicalizer::construct(&raw mut (*this).type_canonicalizer);
        WasmCallDescriptors::construct(
            &raw mut (*this).call_descriptors,
            &raw mut (*this).allocator as *mut AccountingAllocator,
        );
        Mutex::construct(&raw mut (*this).mutex);
        (*this).async_compile_jobs = UnorderedMapAsyncCompileJob::new();
        (*this).compilation_stats = <shared_ptr<CompilationStatistics>>::new();
        (*this).code_tracer = unique_ptr::<CodeTracer, default_delete<CodeTracer>>::new();
        (*this).isolates = UnorderedMapIsolateInfo::new();
        (*this).native_modules = UnorderedMapNativeModuleInfo::new();
        (*this).operations_barrier = make_shared_2::<OperationsBarrier>();
        (*this).num_isolates_with_code_logging = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).new_potentially_dead_code_size = 0;
        (*this).potentially_dead_code = UnorderedSetWasmCode::new();
        (*this).num_code_gcs_triggered = 0;
        (*this).current_gc_info = unique_ptr::<CurrentGCInfo, default_delete<CurrentGCInfo>>::new();
        NativeModuleCache::construct(&raw mut (*this).native_module_cache);
    }

    pub unsafe fn destroy(this: *mut Self) {
        if V8_FLAGS.print_wasm_offheap_memory_size.to_bool() {
            Self::print_current_memory_consumption_estimate(this);
        }
        // Free all modules that were kept alive for collecting PGO. This is to avoid
        // memory leaks.
        if !(*NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p()).is_null() {
            let p = *NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p();
            if !p.is_null() {
                VectorNativeModuleSharedPtr::destroy_2(p);
                rt::operator_delete(p as *mut rt::c_void);
            }
        }
        OperationsBarrier::cancel_and_wait((*this).operations_barrier.arrow());
        // All code should have been deleted already, but wrappers managed by the
        // WasmImportWrapperCache are placed in {potentially_dead_code} when they
        // are no longer referenced, and we don't want to wait for the next
        // Wasm Code GC cycle to remove them from that set.
        let mut begin = UnorderedSetWasmCode::begin_mut(&raw mut (*this).potentially_dead_code);
        let end = UnorderedSetWasmCode::end_mut(&raw mut (*this).potentially_dead_code);
        while ne_hash_const_iterator::<*mut WasmCode, *mut WasmCode>(begin, end) {
            let code = *begin.deref();
            // The actual instructions will get thrown out when the global
            // WasmImportWrapperCache's {code_allocator} frees its memory region.
            // Here we just pacify LSan.
            if !code.is_null() {
                WasmCode::destroy(code);
                rt::operator_delete(code as *mut rt::c_void);
            }
            __hash_const_iterator::<*mut __hash_node<*mut WasmCode, *mut WasmCode>>::inc(&raw mut begin);
        }
        // All AsyncCompileJobs have been canceled.
        // All Isolates have been deregistered.
        // All NativeModules did die.
        // Native module cache does not leak.
        NativeModuleCache::destroy(&raw mut (*this).native_module_cache);
        unique_ptr::<CurrentGCInfo, default_delete<CurrentGCInfo>>::destroy_2::<()>(&raw mut (*this).current_gc_info);
        UnorderedSetWasmCode::destroy(&raw mut (*this).potentially_dead_code);
        <shared_ptr<OperationsBarrier>>::destroy(&raw mut (*this).operations_barrier);
        UnorderedMapNativeModuleInfo::destroy_4(&raw mut (*this).native_modules);
        UnorderedMapIsolateInfo::destroy_4(&raw mut (*this).isolates);
        unique_ptr::<CodeTracer, default_delete<CodeTracer>>::destroy_6::<Malloced>(&raw mut (*this).code_tracer);
        <shared_ptr<CompilationStatistics>>::destroy(&raw mut (*this).compilation_stats);
        UnorderedMapAsyncCompileJob::destroy_4(&raw mut (*this).async_compile_jobs);
        Mutex::destroy(&raw mut (*this).mutex);
        WasmCallDescriptors::destroy(&raw mut (*this).call_descriptors);
        TypeCanonicalizer::destroy(&raw mut (*this).type_canonicalizer);
        TracingAccountingAllocator::destroy(&raw mut (*this).allocator);
    }

    /// Synchronously validates the given bytes. Returns whether the bytes
    /// represent a valid encoded Wasm module.
    pub unsafe fn sync_validate(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        bytes: ConstVector<u8>,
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
                &raw mut unused_detected_features
            )
        );
        if Result::<shared_ptr<WasmModule>>::failed(result) {
            return false;
        }
        rt::object!(
            WasmError,
            error = validate_and_set_builtin_imports(
                (*Result::<shared_ptr<WasmModule>>::value(result)).get(),
                bytes,
                compile_imports,
                &raw mut unused_detected_features
            )
        );
        !WasmError::has_error(error)
    }

    /// Synchronously compiles the given bytes that represent an encoded Wasm
    /// module.
    pub unsafe fn sync_compile(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        thrower: *mut ErrorThrower,
        bytes: *mut UniqueArray<u8, *const u8>,
        source_url: string_view,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<WasmModuleObject> {
        let compilation_id =
            AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).next_compilation_id.base, 1, MEMORY_ORDER_SEQ_CST);
        let context_id = Isolate::get_or_register_recorder_context_id(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
        );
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
                    ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)),
                    true,
                    DecodingMethod::Sync,
                    &raw mut detected_features
                )
            );
            if Result::<shared_ptr<WasmModule>>::failed(result) {
                ErrorThrower::compile_failed(thrower, Result::<shared_ptr<WasmModule>>::error(result));
                return MaybeDirectHandle::new();
            }
            <shared_ptr<WasmModule>>::assign_move(
                &raw mut module,
                Result::<shared_ptr<WasmModule>>::value_move(result),
            );
            {
                rt::object!(
                    WasmError,
                    error = validate_and_set_builtin_imports(
                        module.get(),
                        ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)),
                        compile_imports,
                        &raw mut detected_features
                    )
                );
                if WasmError::to_bool(error) {
                    ErrorThrower::compile_error(
                        thrower,
                        c"%s @+%u".as_ptr(),
                        rt::va!(string::c_str(WasmError::message(error)), WasmError::offset(error)),
                    );
                    return MaybeDirectHandle::new();
                }
            }
        }
        // If experimental PGO via files is enabled, load profile information now.
        rt::scoped!(unique_ptr<ProfileInformation, default_delete<ProfileInformation>>, pgo_info = unique_ptr::<ProfileInformation, default_delete<ProfileInformation>>::new());
        if V8_FLAGS.wasm_pgo_from_file.to_bool() {
            unique_ptr::<ProfileInformation, default_delete<ProfileInformation>>::assign_move_unique_ptr(
                &raw mut pgo_info,
                &mut rt::scoped(load_profile_from_file(
                    module.get(),
                    ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)),
                ))
                .0,
            );
        }
        // Transfer ownership of the WasmModule to the {Managed<WasmModule>} generated
        // in {compile_to_native_module}.
        rt::scoped!(
            shared_ptr<NativeModule>,
            native_module = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                compile_to_native_module(
                    isolate,
                    enabled_features,
                    detected_features,
                    {
                        CompileTimeImports::construct_move(t.p(), compile_imports);
                        t.live()
                    },
                    thrower,
                    shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr(&raw mut module),
                    {
                        UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                        t_2.live()
                    },
                    compilation_id,
                    context_id,
                    pgo_info.get(),
                )
            }
        );
        if !native_module.to_bool() {
            return MaybeDirectHandle::new();
        }
        let script = Self::get_or_create_script(this, isolate, &raw const native_module, source_url);
        NativeModule::log_wasm_codes(native_module.arrow(), isolate, script);
        // Create the compiled module object and populate with compiled functions
        // and information needed at instantiation time. This object needs to be
        // serializable. Instantiation may occur off a deserialized version of this
        // object.
        let module_object = WasmModuleObject::make(isolate, script, maybe_map);
        // Finish the Wasm script now and make it public to the debugger.
        Debug::on_after_compile(Isolate::debug(isolate), script);
        MaybeDirectHandle::from_direct_handle(module_object)
    }

    /// Synchronously instantiate the given Wasm module with the given imports.
    pub unsafe fn sync_instantiate(
        this: *mut Self,
        isolate: *mut Isolate,
        thrower: *mut ErrorThrower,
        module_object: DirectHandle<WasmModuleObject>,
        imports: MaybeDirectHandle<JSReceiver>,
        maybe_instance_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<WasmInstanceObject> {
        instantiate_to_instance_object(isolate, thrower, module_object, imports, maybe_instance_map)
    }

    /// Begin an asynchronous instantiation of the given Wasm module.
    pub unsafe fn async_instantiate(
        this: *mut Self,
        isolate: *mut Isolate,
        mut resolver: unique_ptr<InstantiationResultResolver, default_delete<InstantiationResultResolver>>,
        module_object: DirectHandle<WasmModuleObject>,
        imports: MaybeDirectHandle<JSReceiver>,
    ) {
        let _resolver = rt::guard(&raw mut resolver);
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"WebAssembly.instantiate()".as_ptr()));
        // Instantiate a TryCatch so that caught exceptions won't propagate out.
        // They will still be set as exceptions on the isolate.
        // TODO(clemensb): Avoid TryCatch, use Execution::try_call internally to invoke
        // start function and report thrown exception explicitly via out argument.
        rt::object!(catcher = TryCatch::construct(isolate as *mut v8_isolate::Isolate));
        TryCatch::set_verbose(catcher, false);
        TryCatch::set_capture_message(catcher, false);
        let instance_object = Self::sync_instantiate(
            this,
            isolate,
            &raw mut thrower,
            module_object,
            imports,
            MaybeDirectHandle::<Map>::new(),
        );
        if !instance_object.is_null() {
            InstantiationResultResolver::on_instantiation_succeeded(
                resolver.arrow(),
                instance_object.to_handle_checked(),
            );
            return;
        }
        if Isolate::has_exception(isolate) {
            ErrorThrower::reset(&raw mut thrower);
            if Isolate::is_execution_terminating(isolate) {
                return;
            }
            // The JS code executed during instantiation has thrown an exception.
            // We have to move the exception to the promise chain.
            let exception = DirectHandle::<JSAny>::with_object_tagged(
                cast::<TaggedObject, TaggedUnion<JSAny, TaggedObject>, JSAny, Object>(Isolate::exception(isolate)),
                isolate,
            );
            Isolate::clear_exception(isolate);
            InstantiationResultResolver::on_instantiation_failed(resolver.arrow(), exception);
        } else {
            InstantiationResultResolver::on_instantiation_failed(
                resolver.arrow(),
                DirectHandle::<JSAny>::from_direct_handle_js_object(ErrorThrower::reify(&raw mut thrower)),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Begin an asynchronous compilation of the given bytes that represent an
    /// encoded Wasm module.
    pub unsafe fn async_compile(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        mut resolver: shared_ptr<CompilationResultResolver>,
        bytes: *mut UniqueArray<u8, *const u8>,
        api_method_name_for_errors: *const i8,
    ) {
        let _resolver = rt::guard(&raw mut resolver);
        let compilation_id =
            AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).next_compilation_id.base, 1, MEMORY_ORDER_SEQ_CST);
        if FlagValues::WASM_JITLESS.to_bool() {
            // Asynchronous compilation disabled; fall back on synchronous compilation.
            rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, api_method_name_for_errors));
            let module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                CompileTimeImports::construct_move(t.p(), compile_imports);
                Self::sync_compile(
                    this,
                    isolate,
                    enabled,
                    t.live(),
                    &raw mut thrower,
                    {
                        UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                        t_2.live()
                    },
                    string_view::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
            };
            if ErrorThrower::error(&raw const thrower) {
                CompilationResultResolver::on_compilation_failed(
                    resolver.arrow(),
                    DirectHandle::<JSAny>::from_direct_handle_js_object(ErrorThrower::reify(&raw mut thrower)),
                );
                return;
            }
            let module = module_object.to_handle_checked();
            CompilationResultResolver::on_compilation_succeeded(resolver.arrow(), module);
            return;
        }
        // If the --wasm-test-streaming flag is set, we use the streaming compilation
        // path even for non-streaming compilation (e.g. {WebAssembly.compile}).
        // This allows testing the streaming pipeline (which normally depends on the
        // browser's {Response} object for the {WebAssembly.compileStreaming} API)
        // in environments like the d8 shell by manually chunking the provided bytes.
        if V8_FLAGS.wasm_test_streaming.to_bool() {
            rt::scoped!(
                shared_ptr<StreamingDecoder>,
                streaming_decoder = {
                    rt::temp!(t, CompileTimeImports);
                    CompileTimeImports::construct_move(t.p(), compile_imports);
                    Self::start_streaming_compilation(
                        this,
                        enabled,
                        t.live(),
                        api_method_name_for_errors,
                        <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver),
                    )
                }
            );
            StreamingDecoder::initialize_isolate_specific_info(streaming_decoder.arrow(), isolate);
            let rng = Isolate::random_number_generator(isolate);
            rt::object!(
                SmallVector<ConstVector<u8>, 16>,
                ranges = <SmallVector<ConstVector<u8>, 16>>::construct::<{ INLINE_SIZE_16 }>()
            );
            if !UniqueArray::<u8, *const u8>::empty(bytes) {
                <SmallVector<ConstVector<u8>, 16>>::push_back(
                    ranges,
                    ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(bytes)),
                );
            }
            // Split into up to 16 ranges (2^4).
            for _ in 0..4i32 {
                let mut it = <SmallVector<ConstVector<u8>, 16>>::begin_mut(ranges);
                while it != <SmallVector<ConstVector<u8>, 16>>::end_mut(ranges) {
                    'next: {
                        let range = *it;
                        if range.size() < 2 || !RandomNumberGenerator::next_bool(rng) {
                            // Do not split.
                            break 'next;
                        }
                        // Choose split point within [1, range.size() - 1].
                        const { assert!(V8_MAX_WASM_MODULE_SIZE <= MAX_INT as usize) };
                        let split_point = 1i32.wrapping_add(RandomNumberGenerator::next_int_with_max(
                            rng,
                            range.size().wrapping_sub(1) as i32,
                        )) as usize;
                        // Insert first sub-range *before* {it} and make {it} point after it.
                        it = <SmallVector<ConstVector<u8>, 16>>::insert(ranges, it, &range.sub_vector(0, split_point))
                            .add(1);
                        *it = range.sub_vector_from(split_point);
                    }
                    it = it.add(1);
                }
            }
            for range in rt::values(
                <SmallVector<ConstVector<u8>, 16>>::begin_mut(ranges),
                <SmallVector<ConstVector<u8>, 16>>::end_mut(ranges),
            ) {
                StreamingDecoder::on_bytes_received(streaming_decoder.arrow(), range);
            }
            StreamingDecoder::finish(
                streaming_decoder.arrow(),
                &mut rt::scoped(function::<*const __policy_storage, *mut ModuleCachingInterface>::new()).0,
                false,
            );
            return;
        }
        let job: *mut AsyncCompileJob = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            CompileTimeImports::construct_move(t.p(), compile_imports);
            Self::create_async_compile_job(
                this,
                enabled,
                t.live(),
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                    t_2.live()
                },
                api_method_name_for_errors,
                <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver),
                compilation_id,
            )
        };
        AsyncCompileJob::initialize_isolate_specific_info(job, isolate);
        AsyncCompileJob::start_async_decoding(job);
    }

    pub unsafe fn start_streaming_compilation(
        this: *mut Self,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        api_method_name: *const i8,
        mut resolver: shared_ptr<CompilationResultResolver>,
    ) -> shared_ptr<StreamingDecoder> {
        let _resolver = rt::guard(&raw mut resolver);
        let compilation_id =
            AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).next_compilation_id.base, 1, MEMORY_ORDER_SEQ_CST);
        let job: *mut AsyncCompileJob = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            CompileTimeImports::construct_move(t.p(), compile_imports);
            Self::create_async_compile_job(
                this,
                enabled,
                t.live(),
                {
                    *t_2.p() = UniqueArray::<u8, *const u8>::new();
                    t_2.live()
                },
                api_method_name,
                <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver),
                compilation_id,
            )
        };
        AsyncCompileJob::create_streaming_decoder(job)
    }

    /// Compiles the function with the given index at a specific compilation tier.
    /// Errors are stored internally in the CompilationState.
    /// This is mostly used for testing to force a function into a specific tier.
    pub unsafe fn compile_function(
        this: *mut Self,
        native_module: *mut NativeModule,
        function_index: u32,
        tier: ExecutionTier,
    ) {
        // Note we assume that "one-off" compilations can discard detected features.
        let mut detected = WasmDetectedFeatures::new();
        WasmCompilationUnit::compile_wasm_function(
            native_module,
            &raw mut detected,
            vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*NativeModule::module(native_module)).functions,
                function_index as usize,
            ),
            tier,
        );
    }

    pub unsafe fn enter_debugging_for_isolate(this: *mut Self, isolate: *mut Isolate) {
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        rt::scoped!(VectorNativeModuleSharedPtr, native_modules = VectorNativeModuleSharedPtr::new());
        // {mutex} gets taken both here and in {remove_compiled_code} in
        // {add_potentially_dead_code}. Therefore {remove_compiled_code} has to be
        // called outside the lock.
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let isolate_info =
                (*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate)).get();
            if (*isolate_info).keep_in_debug_state {
                return;
            }
            (*isolate_info).keep_in_debug_state = true;
            let mut begin = UnorderedSetNativeModule::begin_mut(&raw mut (*isolate_info).native_modules);
            let end = UnorderedSetNativeModule::end_mut(&raw mut (*isolate_info).native_modules);
            while ne_hash_const_iterator::<*mut NativeModule, *mut NativeModule>(begin, end) {
                let native_module = *begin.deref();
                {
                    rt::scoped!(
                        shared_ptr<NativeModule>,
                        shared_ptr = weak_ptr::<NativeModule>::lock(
                            &raw const (*(*UnorderedMapNativeModuleInfo::index_copy_ptr(
                                &raw mut (*this).native_modules,
                                &raw const native_module
                            ))
                            .arrow())
                            .weak_ptr
                        )
                    );
                    if shared_ptr.to_bool() {
                        VectorNativeModuleSharedPtr::emplace_back_10::<*mut shared_ptr<NativeModule>>(
                            &raw mut native_modules,
                            &raw mut shared_ptr,
                        );
                    }
                }
                NativeModule::set_debug_state(native_module, DebugState::Debugging);
                __hash_const_iterator::<*mut __hash_node<*mut NativeModule, *mut NativeModule>>::inc(&raw mut begin);
            }
        }
        rt::object!(ref_scope = WasmCodeRefScope::construct());
        for native_module in rt::each(
            VectorNativeModuleSharedPtr::begin_mut(&raw mut native_modules).__i,
            VectorNativeModuleSharedPtr::end_mut(&raw mut native_modules).__i,
        ) {
            NativeModule::remove_compiled_code((*native_module).arrow(), RemoveFilter::RemoveNonDebugCode);
        }
    }

    pub unsafe fn leave_debugging_for_isolate(this: *mut Self, isolate: *mut Isolate) {
        // Only trigger recompilation after releasing the mutex, otherwise we risk
        // deadlocks because of lock inversion. The bool tells whether the module
        // needs recompilation for tier up.
        rt::scoped!(VectorNativeModulePair, native_modules = VectorNativeModulePair::new());
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            (*(*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate)).arrow())
                .keep_in_debug_state = false;
            let can_remove_debug_code = move |native_module: *mut NativeModule| -> bool {
                let range = &raw mut (*(*UnorderedMapNativeModuleInfo::index_copy_ptr(
                    &raw mut (*this).native_modules,
                    &raw const native_module,
                ))
                .arrow())
                .isolates;
                let mut begin = UnorderedSetIsolate::begin_mut(range);
                let end = UnorderedSetIsolate::end_mut(range);
                while ne_hash_const_iterator::<*mut Isolate, *mut Isolate>(begin, end) {
                    let isolate = *begin.deref();
                    if (*(*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate))
                        .arrow())
                    .keep_in_debug_state
                    {
                        return false;
                    }
                    __hash_const_iterator::<*mut __hash_node<*mut Isolate, *mut Isolate>>::inc(&raw mut begin);
                }
                true
            };
            let range =
                &raw mut (*(*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate))
                    .arrow())
                .native_modules;
            let mut begin = UnorderedSetNativeModule::begin_mut(range);
            let end = UnorderedSetNativeModule::end_mut(range);
            while ne_hash_const_iterator::<*mut NativeModule, *mut NativeModule>(begin, end) {
                'next: {
                    let native_module = *begin.deref();
                    rt::scoped!(
                        shared_ptr<NativeModule>,
                        shared_ptr = weak_ptr::<NativeModule>::lock(
                            &raw const (*(*UnorderedMapNativeModuleInfo::index_copy_ptr(
                                &raw mut (*this).native_modules,
                                &raw const native_module
                            ))
                            .arrow())
                            .weak_ptr
                        )
                    );
                    if !shared_ptr.to_bool() {
                        // The module is not used any more.
                        break 'next;
                    }
                    if matches!(NativeModule::is_in_debug_state(native_module), DebugState::NotDebugging) {
                        break 'next;
                    }
                    // Only start tier-up if no other isolate needs this module in tiered
                    // down state.
                    let mut remove_debug_code: bool = can_remove_debug_code(native_module);
                    if remove_debug_code {
                        NativeModule::set_debug_state(native_module, DebugState::NotDebugging);
                    }
                    VectorNativeModulePair::emplace_back::<
                        *mut shared_ptr<NativeModule>,
                        *mut bool,
                        shared_ptr<NativeModule>,
                        *mut bool,
                    >(&raw mut native_modules, &raw mut shared_ptr, &raw mut remove_debug_code);
                }
                __hash_const_iterator::<*mut __hash_node<*mut NativeModule, *mut NativeModule>>::inc(&raw mut begin);
            }
        }
        for entry in rt::each(
            VectorNativeModulePair::begin_mut(&raw mut native_modules).__i,
            VectorNativeModulePair::end_mut(&raw mut native_modules).__i,
        ) {
            let native_module = &raw mut (*entry).first;
            let mut remove_debug_code = (*entry).second;
            // Remove all breakpoints set by this isolate.
            if NativeModule::has_debug_info((*native_module).arrow()) {
                DebugInfo::remove_isolate(NativeModule::get_debug_info((*native_module).arrow()), isolate);
            }
            if remove_debug_code {
                rt::object!(ref_scope = WasmCodeRefScope::construct());
                NativeModule::remove_compiled_code((*native_module).arrow(), RemoveFilter::RemoveDebugCode);
            }
        }
    }
}

pub unsafe fn create_wasm_script(
    isolate: *mut Isolate,
    mut native_module: shared_ptr<NativeModule>,
    source_url: string_view,
) -> DirectHandle<Script> {
    let _native_module = rt::guard(&raw mut native_module);
    let wire_bytes = NativeModule::wire_bytes(native_module.arrow());
    // The source URL of the script is
    // - the original source URL if available (from the streaming API),
    // - wasm://wasm/<module name>-<hash> if a module name has been set, or
    // - wasm://wasm/<hash> otherwise.
    let module = NativeModule::module(native_module.arrow());
    let mut url_str: DirectHandle<String>;
    if !source_url.empty() {
        url_str = DirectHandle::<String>::from_handle(
            Factory::new_string_from_utf8(Isolate::factory(isolate), source_url, AllocationType::Old)
                .to_handle_checked(),
        );
    } else {
        // Limit the printed hash to 8 characters.
        let hash = get_wire_bytes_hash(wire_bytes) as u32;
        rt::local!(buffer, array<i8, 32>);
        if (*module).name.is_empty() {
            // Build the URL in the form "wasm://wasm/<hash>".
            let url_len = sn_print_f(
                <span<i8>>::from_array_mut::<array<i8, 32>, 32>(buffer),
                c"wasm://wasm/%08x".as_ptr(),
                rt::va!(hash),
            );
            url_str = DirectHandle::<String>::from_handle(
                Factory::new_string_from_utf8(
                    Isolate::factory(isolate),
                    string_view::with_s(array::<i8, 32>::data_mut(buffer), url_len as usize),
                    AllocationType::Old,
                )
                .to_handle_checked(),
            );
        } else {
            // Build the URL in the form "wasm://wasm/<module name>-<hash>".
            let hash_len =
                sn_print_f(<span<i8>>::from_array_mut::<array<i8, 32>, 32>(buffer), c"-%08x".as_ptr(), rt::va!(hash));
            let prefix = DirectHandle::<String>::from_handle(Factory::new_string_from_static_chars::<13>(
                Isolate::factory(isolate),
                rt::literal(b"wasm://wasm/\0"),
                AllocationType::Young,
            ));
            let module_name = WasmModuleObject::extract_utf8_string_from_module_bytes(
                isolate,
                wire_bytes,
                (*module).name,
                InternalizeString::NoInternalize,
                SharedFlag::new(false),
            );
            let hash_str = DirectHandle::<String>::from_handle(
                Factory::new_string_from_utf8(
                    Isolate::factory(isolate),
                    string_view::with_s(array::<i8, 32>::data_mut(buffer), hash_len as usize),
                    AllocationType::Young,
                )
                .to_handle_checked(),
            );
            // Concatenate the three parts.
            url_str = FactoryBase::<Factory>::new_cons_string_left_direct_handle(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                prefix,
                module_name,
                AllocationType::Young,
            )
            .to_handle_checked();
            url_str = FactoryBase::<Factory>::new_cons_string_left_direct_handle(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                url_str,
                hash_str,
                AllocationType::Young,
            )
            .to_handle_checked();
        }
    }
    let mut source_map_url = DirectHandle::<PrimitiveHeapObject>::from_handle_undefined(
        FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    if !matches!(
        (*array::<WasmDebugSymbols, 3>::index(
            &raw const (*module).debug_symbols,
            WasmDebugSymbolsType::SourceMap as usize
        ))
        .type_,
        WasmDebugSymbolsType::None_
    ) {
        let source_map_symbols = *array::<WasmDebugSymbols, 3>::index(
            &raw const (*module).debug_symbols,
            WasmDebugSymbolsType::SourceMap as usize,
        );
        let external_url =
            ModuleWireBytes::get_name_or_null(&ModuleWireBytes::new(wire_bytes), source_map_symbols.external_url);
        let src_map_str = MaybeDirectHandle::<String>::from_maybe_handle(Factory::new_string_from_utf8(
            Isolate::factory(isolate),
            string_view::with_s(external_url.data(), external_url.size()),
            AllocationType::Old,
        ));
        source_map_url = DirectHandle::<PrimitiveHeapObject>::from_direct_handle(src_map_str.to_handle_checked());
    }
    // Use the given shared {NativeModule}, but increase its reference count by
    // allocating a new {CppGCManaged<T>} that the {Script} references.
    let code_size_estimate = NativeModule::committed_code_space(native_module.arrow());
    let memory_estimate =
        code_size_estimate.wrapping_add(WasmCodeManager::estimate_native_module_meta_data_size(module));
    let managed_native_module =
        DirectHandle::<CppGCManaged<NativeModule>>::from_handle(CppGCManaged::<NativeModule>::create(
            isolate,
            memory_estimate,
            <shared_ptr<NativeModule>>::new_move(&raw mut native_module),
            AllocationType::Young,
        ));
    let script = DirectHandle::<Script>::from_handle(FactoryBase::<Factory>::new_script(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        DirectHandle::<Union<String, Undefined>>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        ScriptEventType::Create,
    ));
    let raw_script = script.deref();
    Script::set_compilation_state(raw_script.arrow(), ScriptCompilationState::Compiled);
    Script::set_name(
        raw_script.arrow(),
        TaggedObject::from_tagged_impl(url_str.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    Script::set_type(raw_script.arrow(), ScriptType::Wasm);
    Script::set_source_mapping_url(
        raw_script.arrow(),
        TaggedObject::from_tagged_impl(source_map_url.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    Script::set_line_ends(
        raw_script.arrow(),
        TaggedUnion::<Union<Smi, FixedArray>, TaggedObject>::from_tagged_read_only::<FixedArray>(
            ReadOnlyRoots::from_isolate(isolate).empty_fixed_array(),
        ),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    Script::set_wasm_managed_native_module(
        raw_script.arrow(),
        TaggedObject::from_tagged_impl(managed_native_module.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    Script::set_wasm_breakpoint_infos(
        raw_script.arrow(),
        <Tagged<FixedArray>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    Script::set_wasm_weak_instance_list(
        raw_script.arrow(),
        <Tagged<WeakArrayList>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).empty_weak_array_list()),
        WriteBarrierMode::SKIP_WRITE_BARRIER,
    );
    // For correct exception handling (in particular, the onunhandledrejection
    // callback), we must set the origin options from the nearest calling JS
    // frame.
    // Considering all Wasm modules as shared across origins isn't a privacy
    // issue, because in order to instantiate and use them, a site needs to
    // already have access to their wire bytes anyway.
    Script::set_origin_options(
        raw_script.arrow(),
        ScriptOriginOptions::with_is_shared_cross_origin(IS_SHARED_CROSS_ORIGIN, IS_OPAQUE, IS_WASM, IS_MODULE),
    );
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
        this: *mut Self,
        isolate: *mut Isolate,
        mut shared_native_module: shared_ptr<NativeModule>,
        source_url: string_view,
    ) -> DirectHandle<WasmModuleObject> {
        let _shared_native_module = rt::guard(&raw mut shared_native_module);
        let native_module = shared_native_module.get();
        ModuleWireBytes::new(NativeModule::wire_bytes(native_module));
        let script = Self::get_or_create_script(this, isolate, &raw const shared_native_module, source_url);
        NativeModule::log_wasm_codes(native_module, isolate, script);
        let module_object = WasmModuleObject::make(isolate, script, MaybeDirectHandle::<Map>::new());
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let isolate_info = (*UnorderedMapIsolateInfo::find_mut(&raw mut (*this).isolates, &raw const isolate)
                .arrow())
            .second
            .get();
            UnorderedSetNativeModule::insert_copy(&raw mut (*isolate_info).native_modules, &raw const native_module);
            UnorderedSetIsolate::insert_copy(
                &raw mut (*(*UnorderedMapNativeModuleInfo::index_copy_ptr(
                    &raw mut (*this).native_modules,
                    &raw const native_module,
                ))
                .arrow())
                .isolates,
                &raw const isolate,
            );
            if (*isolate_info).log_codes {
                NativeModule::enable_code_logging(native_module);
            }
        }
        // Finish the Wasm script now and make it public to the debugger.
        Debug::on_after_compile(Isolate::debug(isolate), script);
        module_object
    }

    /// Flushes all Liftoff code in all NativeModules.
    pub unsafe fn flush_liftoff_code(this: *mut Self) {
        // Keep the NativeModules alive until after the destructor of the
        // `WasmCodeRefScope`, which still needs to access the code and the
        // NativeModule.
        rt::scoped!(VectorNativeModuleSharedPtr, native_modules = VectorNativeModuleSharedPtr::new());
        rt::object!(ref_scope = WasmCodeRefScope::construct());
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let mut begin = UnorderedMapNativeModuleInfo::begin_mut(&raw mut (*this).native_modules);
        let end = UnorderedMapNativeModuleInfo::end_mut(&raw mut (*this).native_modules);
        while !unordered_map::eq::<*mut NativeModule, unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>>(
            begin, end,
        ) {
            'next: {
                let parts = begin.deref();
                let native_module = &raw const (*parts).first;
                let info = &raw mut (*parts).second;
                rt::scoped!(
                    shared_ptr<NativeModule>,
                    shared = weak_ptr::<NativeModule>::lock(&raw const (*(*info).arrow()).weak_ptr)
                );
                if !shared.to_bool() {
                    // The NativeModule is dying anyway.
                    break 'next;
                }
                NativeModule::remove_compiled_code(*native_module, RemoveFilter::RemoveLiftoffCode);
                VectorNativeModuleSharedPtr::emplace_back_10::<*mut shared_ptr<NativeModule>>(
                    &raw mut native_modules,
                    &raw mut shared,
                );
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>>::inc(&raw mut begin);
        }
    }

    /// Returns the code size of all Liftoff compiled functions in all modules.
    pub unsafe fn get_liftoff_code_size_for_testing(this: *mut Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let mut codesize_liftoff: usize = 0;
        let mut begin = UnorderedMapNativeModuleInfo::begin_mut(&raw mut (*this).native_modules);
        let end = UnorderedMapNativeModuleInfo::end_mut(&raw mut (*this).native_modules);
        while !unordered_map::eq::<*mut NativeModule, unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>>(
            begin, end,
        ) {
            let parts = begin.deref();
            let native_module = &raw const (*parts).first;
            codesize_liftoff =
                codesize_liftoff.wrapping_add(NativeModule::sum_liftoff_code_size_for_testing(*native_module));
            __hash_map_iterator::<__hash_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>>::inc(&raw mut begin);
        }
        codesize_liftoff
    }

    /// Compilation statistics for TurboFan compilations. Returns a shared_ptr
    /// so that background compilation jobs can hold on to it while the main thread
    /// shuts down.
    pub unsafe fn get_or_create_turbo_statistics(this: *mut Self) -> shared_ptr<CompilationStatistics> {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if eq_x::<CompilationStatistics>((*this).compilation_stats, std::ptr::null_mut::<rt::c_void>()) {
            let p = Malloced::operator_new(size_of::<CompilationStatistics>()) as *mut CompilationStatistics;
            *p = rt::zeroed!(CompilationStatistics);
            CompilationStatistics::construct(p);
            <shared_ptr<CompilationStatistics>>::reset_with_p(&raw mut (*this).compilation_stats, p);
        }
        <shared_ptr<CompilationStatistics>>::new_copy((*this).compilation_stats)
    }

    /// Prints the gathered compilation statistics, then resets them.
    pub unsafe fn dump_and_reset_turbo_statistics(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if !eq_x::<CompilationStatistics>((*this).compilation_stats, std::ptr::null_mut::<rt::c_void>()) {
            rt::object!(os = StdoutStream::construct());
            ostream::shl(
                print_as_printable_statistics(
                    os as *mut ostream,
                    &AsPrintableStatistics {
                        compiler: c"Turbofan Wasm".as_ptr(),
                        s: (*this).compilation_stats.deref(),
                        machine_output: false,
                    },
                ),
                Some(endl),
            );
        }
        <shared_ptr<CompilationStatistics>>::reset(&raw mut (*this).compilation_stats);
    }

    /// Used to redirect tracing output from {stdout} to a file.
    pub unsafe fn get_code_tracer(this: *mut Self) -> *mut CodeTracer {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if eq_unique_ptr::<CodeTracer, default_delete<CodeTracer>>(
            (*this).code_tracer,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let p = Malloced::operator_new(size_of::<CodeTracer>()) as *mut CodeTracer;
            CodeTracer::construct(p, -1);
            unique_ptr::<CodeTracer, default_delete<CodeTracer>>::reset_ptr_3::<Malloced>(
                &raw mut (*this).code_tracer,
                p,
            );
        }
        (*this).code_tracer.get()
    }

    pub unsafe fn create_async_compile_job(
        this: *mut Self,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        bytes: *mut UniqueArray<u8, *const u8>,
        api_method_name: *const i8,
        mut resolver: shared_ptr<CompilationResultResolver>,
        compilation_id: i32,
    ) -> *mut AsyncCompileJob {
        let _resolver = rt::guard(&raw mut resolver);
        let job: *mut AsyncCompileJob = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            let p = rt::operator_new(size_of::<AsyncCompileJob>()) as *mut AsyncCompileJob;
            CompileTimeImports::construct_move(t.p(), compile_imports);
            AsyncCompileJob::construct(
                p,
                enabled,
                t.live(),
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), bytes);
                    t_2.live()
                },
                api_method_name,
                <shared_ptr<CompilationResultResolver>>::new_move(&raw mut resolver),
                compilation_id,
            );
            p
        };
        // Pass ownership to the unique_ptr in {async_compile_jobs}.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        {
            rt::temp!(t, unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>);
            *t.p() = unique_ptr::<AsyncCompileJob, default_delete<AsyncCompileJob>>::with_p(job);
            let a = t.live();
            unique_ptr::<AsyncCompileJob, default_delete<AsyncCompileJob>>::assign_move_unique_ptr(
                UnorderedMapAsyncCompileJob::index_copy_ptr(&raw mut (*this).async_compile_jobs, &raw const job),
                a,
            );
        }
        job
    }

    /// Remove {job} from the list of active compile jobs.
    pub unsafe fn remove_compile_job(
        this: *mut Self,
        job: *mut AsyncCompileJob,
    ) -> unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>> {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let item = UnorderedMapAsyncCompileJob::find_mut(&raw mut (*this).async_compile_jobs, &raw const job);
        // TODO(https://crbug.com/466449860): Demote to DCHECK once issue is fixed.
        let _cmp = cmp_ne_impl_4::<
            __hash_map_iterator<
                __hash_iterator<*mut __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>,
            >,
            __hash_iterator<*mut __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>,
        >(UnorderedMapAsyncCompileJob::end_mut(&raw mut (*this).async_compile_jobs), item);
        rt::check!(_cmp, v8_fatal, c"async_compile_jobs_.end() != item");
        let mut result =
            unique_ptr::<AsyncCompileJob, default_delete<AsyncCompileJob>>::new_move(&raw mut (*item.arrow()).second);
        let _result = rt::guard(&raw mut result);
        UnorderedMapAsyncCompileJob::erase(&raw mut (*this).async_compile_jobs, item);
        core::mem::forget(_result);
        result
    }

    /// Returns true if at least one AsyncCompileJob that belongs to the given
    /// Isolate is currently running.
    pub unsafe fn has_running_compile_job(this: *mut Self, isolate: *mut Isolate) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let mut begin = UnorderedMapAsyncCompileJob::begin_mut(&raw mut (*this).async_compile_jobs);
        let end = UnorderedMapAsyncCompileJob::end_mut(&raw mut (*this).async_compile_jobs);
        while !unordered_map::eq::<*mut AsyncCompileJob, unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>(
            begin, end,
        ) {
            let entry = begin.deref();
            if AsyncCompileJob::isolate((*entry).first) == isolate {
                return true;
            }
            __hash_map_iterator::<
                __hash_iterator<*mut __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>,
            >::inc(&raw mut begin);
        }
        false
    }

    /// Deletes all AsyncCompileJobs that belong to the given context. All
    /// compilation is aborted, no more callbacks will be triggered. This is used
    /// when a context is disposed, e.g. because of browser navigation.
    pub unsafe fn delete_compile_jobs_on_context(this: *mut Self, context: DirectHandle<Context>) {
        // Under the mutex get all jobs to delete. Then delete them without holding
        // the mutex, such that deletion can reenter the WasmEngine.
        rt::scoped!(VectorAsyncCompileJob, jobs_to_delete = VectorAsyncCompileJob::new());
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let mut it = UnorderedMapAsyncCompileJob::begin_mut(&raw mut (*this).async_compile_jobs);
            while !unordered_map::eq::<*mut AsyncCompileJob, unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>(
                it,
                UnorderedMapAsyncCompileJob::end_mut(&raw mut (*this).async_compile_jobs),
            ) {
                let mut job_context = DirectHandle::<NativeContext>::new();
                if AsyncCompileJob::context((*it.arrow()).first).to_handle(&raw mut job_context)
                    && job_context.is_identical_to_direct_handle::<Context>(context)
                {
                    // Check that jobs are only cancelled from the isolate's main thread
                    // (see https://crbug.com/466449860).
                    let _cmp =
                        cmp_eq_impl_ptr_5::<Isolate>(Isolate::Current(), AsyncCompileJob::isolate((*it.arrow()).first));
                    rt::check!(_cmp, v8_fatal, c"Isolate::Current() == it->first->isolate()");
                    VectorAsyncCompileJob::push_back(&raw mut jobs_to_delete, &raw mut (*it.arrow()).second);
                    it = UnorderedMapAsyncCompileJob::erase(&raw mut (*this).async_compile_jobs, it);
                } else {
                    __hash_map_iterator::<
                        __hash_iterator<*mut __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>,
                    >::inc(&raw mut it);
                }
            }
        }
        for job in rt::each(
            VectorAsyncCompileJob::begin_mut(&raw mut jobs_to_delete).__i,
            VectorAsyncCompileJob::end_mut(&raw mut jobs_to_delete).__i,
        ) {
            AsyncCompileJob::prepare_for_removal((*job).arrow());
        }
    }

    /// Deletes all AsyncCompileJobs that belong to the given Isolate. All
    /// compilation is aborted, no more callbacks will be triggered. This is used
    /// for tearing down an isolate, or to clean it up to be reused.
    pub unsafe fn delete_compile_jobs_on_isolate(this: *mut Self, isolate: *mut Isolate) {
        // Check that jobs are only cancelled from the isolate's main thread
        // (see https://crbug.com/466449860).
        let _cmp = cmp_eq_impl_ptr_5::<Isolate>(Isolate::Current(), isolate);
        rt::check!(_cmp, v8_fatal, c"Isolate::Current() == isolate");
        // Under the mutex get all jobs to delete. Then delete them without holding
        // the mutex, such that deletion can reenter the WasmEngine.
        rt::scoped!(VectorAsyncCompileJob, jobs_to_delete = VectorAsyncCompileJob::new());
        rt::scoped!(VectorNativeModuleWeakPtr, modules_in_isolate = VectorNativeModuleWeakPtr::new());
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let mut it = UnorderedMapAsyncCompileJob::begin_mut(&raw mut (*this).async_compile_jobs);
            while !unordered_map::eq::<*mut AsyncCompileJob, unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>>(
                it,
                UnorderedMapAsyncCompileJob::end_mut(&raw mut (*this).async_compile_jobs),
            ) {
                if AsyncCompileJob::isolate((*it.arrow()).first) == isolate {
                    VectorAsyncCompileJob::push_back(&raw mut jobs_to_delete, &raw mut (*it.arrow()).second);
                    it = UnorderedMapAsyncCompileJob::erase(&raw mut (*this).async_compile_jobs, it);
                } else {
                    __hash_map_iterator::<
                        __hash_iterator<*mut __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>,
                    >::inc(&raw mut it);
                }
            }
            let isolate_info =
                (*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate)).get();
            let mut begin = UnorderedSetNativeModule::begin_mut(&raw mut (*isolate_info).native_modules);
            let end = UnorderedSetNativeModule::end_mut(&raw mut (*isolate_info).native_modules);
            while ne_hash_const_iterator::<*mut NativeModule, *mut NativeModule>(begin, end) {
                let native_module = *begin.deref();
                VectorNativeModuleWeakPtr::emplace_back_15::<weak_ptr<NativeModule>, *mut weak_ptr<NativeModule>>(
                    &raw mut modules_in_isolate,
                    &raw mut (*(*UnorderedMapNativeModuleInfo::index_copy_ptr(
                        &raw mut (*this).native_modules,
                        &raw const native_module,
                    ))
                    .arrow())
                    .weak_ptr,
                );
                __hash_const_iterator::<*mut __hash_node<*mut NativeModule, *mut NativeModule>>::inc(&raw mut begin);
            }
        }
        for job in rt::each(
            VectorAsyncCompileJob::begin_mut(&raw mut jobs_to_delete).__i,
            VectorAsyncCompileJob::end_mut(&raw mut jobs_to_delete).__i,
        ) {
            AsyncCompileJob::prepare_for_removal((*job).arrow());
        }
        // All modules that have not finished initial compilation yet cannot be
        // shared with other isolates. Hence we cancel their compilation. In
        // particular, this will cancel wrapper compilation which is bound to this
        // isolate (this would be a UAF otherwise).
        for weak_module in rt::each(
            VectorNativeModuleWeakPtr::begin_mut(&raw mut modules_in_isolate).__i,
            VectorNativeModuleWeakPtr::end_mut(&raw mut modules_in_isolate).__i,
        ) {
            {
                rt::scoped!(shared_ptr<NativeModule>, shared_module = weak_ptr::<NativeModule>::lock(weak_module));
                if shared_module.to_bool() {
                    CompilationState::cancel_initial_compilation(NativeModule::compilation_state(
                        shared_module.arrow(),
                    ));
                }
            }
        }
    }

    /// Manage the set of Isolates that use this WasmEngine.
    pub unsafe fn add_isolate(this: *mut Self, mut isolate: *mut Isolate) {
        let log_code = WasmCode::should_be_logged(isolate);
        // Create the IsolateInfo.
        {
            // Create the IsolateInfo outside the mutex to reduce the size of the
            // critical section and to avoid lock-order-inversion issues.
            rt::scoped!(unique_ptr<IsolateInfo, default_delete<IsolateInfo>>, isolate_info = make_unique_isolate_info(isolate, log_code));
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            UnorderedMapIsolateInfo::emplace::<
                *mut *mut Isolate,
                *mut unique_ptr<IsolateInfo, default_delete<IsolateInfo>>,
                *mut *mut Isolate,
                unique_ptr<IsolateInfo, default_delete<IsolateInfo>>,
                *mut *mut Isolate,
                *mut unique_ptr<IsolateInfo, default_delete<IsolateInfo>>,
            >(&raw mut (*this).isolates, &raw mut isolate, &raw mut isolate_info);
            if log_code {
                AtomicBaseTrue::<usize>::fetch_add(
                    &raw mut (*this).num_isolates_with_code_logging.base,
                    1,
                    MEMORY_ORDER_RELAXED,
                );
            }
        }
        // Record memory protection key support.
        let has_mpk = WasmCodeManager::has_memory_protection_key_support();
        Histogram::add_sample(
            Counters::wasm_memory_protection_keys_support(Isolate::counters(isolate)),
            if has_mpk { 1 } else { 0 },
        );
        let has_avx2 = CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2);
        Histogram::add_sample(Counters::wasm_avx2_support(Isolate::counters(isolate)), if has_avx2 { 1 } else { 0 });
        if log_code {
            // Log existing wrappers (which are shared across isolates).
            <WasmWrapperCache<ImportWrapperCacheKey>>::log_for_isolate(
                get_wasm_import_wrapper_cache() as *mut WasmWrapperCache<ImportWrapperCacheKey>,
                isolate,
            );
            WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::log_for_isolate(
                get_wasm_stack_entry_wrapper_cache()
                    as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
                isolate,
            );
        }
        // Install sampling GC callback.
        // TODO(v8:7424): For now we sample module sizes in a GC callback. This will
        // bias samples towards apps with high memory pressure. We should switch to
        // using sampling based on regular intervals independent of the GC.
        let callback = AddIsolateClosure { _empty: 0 };
        Heap::add_gc_epilogue_callback(
            Isolate::heap_mut(isolate),
            AddIsolateClosure::to_fn(&raw const callback),
            GC_TYPE_MARK_SWEEP_COMPACT,
            std::ptr::null_mut::<rt::c_void>(),
        );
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
        v8_isolate: *mut v8_isolate::Isolate,
        type_: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        Self::call(std::ptr::null::<Self>(), v8_isolate, type_, flags, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        v8_isolate: *mut v8_isolate::Isolate,
        type_: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        let isolate = v8_isolate as *mut Isolate;
        let counters = Isolate::counters(isolate);
        let engine = get_wasm_engine();
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*engine).mutex));
            let range =
                &raw mut (*(*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*engine).isolates, &raw const isolate))
                    .arrow())
                .native_modules;
            let mut begin = UnorderedSetNativeModule::begin_mut(range);
            let end = UnorderedSetNativeModule::end_mut(range);
            while ne_hash_const_iterator::<*mut NativeModule, *mut NativeModule>(begin, end) {
                let native_module = *begin.deref();
                NativeModule::sample_code_size(native_module, counters);
                __hash_const_iterator::<*mut __hash_node<*mut NativeModule, *mut NativeModule>>::inc(&raw mut begin);
            }
        }
        // Also sample overall metadata size (this includes the metadata size of
        // individual NativeModules; we are summing that up twice, which could be
        // improved performance-wise).
        // The engine-wide metadata also includes global storage e.g. for the type
        // canonicalizer.
        let metadata_histogram = Counters::wasm_engine_metadata_size_kb(counters);
        if Histogram::enabled(metadata_histogram) {
            let engine_meta_data = WasmEngine::estimate_current_memory_consumption(engine);
            Histogram::add_sample(metadata_histogram, (engine_meta_data / KB as usize) as i32);
        }
    }
}

impl WasmEngine {
    pub unsafe fn remove_isolate(this: *mut Self, isolate: *mut Isolate) {
        // Keep a WasmCodeRefScope which dies after the {mutex} is released, to avoid
        // deadlock when code actually dies, as that requires taking the {mutex}.
        // Also, keep the NativeModules themselves alive. The isolate is shutting
        // down, so the heap will not do that any more.
        rt::object!(native_modules_with_code_to_log = SetNativeModule::construct());
        rt::object!(code_ref_scope_for_dead_code = WasmCodeRefScope::construct());
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Lookup the IsolateInfo; do not remove it yet (that happens below).
        let isolates_it = UnorderedMapIsolateInfo::find_mut(&raw mut (*this).isolates, &raw const isolate);
        let isolate_info = (*isolates_it.arrow()).second.get();
        // Remove the isolate from the per-native-module info, and other cleanup.
        let mut begin = UnorderedSetNativeModule::begin_mut(&raw mut (*isolate_info).native_modules);
        let end = UnorderedSetNativeModule::end_mut(&raw mut (*isolate_info).native_modules);
        while ne_hash_const_iterator::<*mut NativeModule, *mut NativeModule>(begin, end) {
            {
                let native_module = *begin.deref();
                let native_module_info = (*UnorderedMapNativeModuleInfo::find_mut(
                    &raw mut (*this).native_modules,
                    &raw const native_module,
                )
                .arrow())
                .second
                .get();
                // Check that the {NativeModule::log_code} field has the expected value,
                // and update if the dying isolate was the last one with code logging
                // enabled.
                let has_isolate_with_code_logging = move || {
                    any_of_isolate(
                        UnorderedSetIsolate::begin_mut(&raw mut (*native_module_info).isolates),
                        UnorderedSetIsolate::end_mut(&raw mut (*native_module_info).isolates),
                        move |isolate: *mut Isolate| {
                            (*(*UnorderedMapIsolateInfo::find_mut(&raw mut (*this).isolates, &raw const isolate)
                                .arrow())
                            .second
                            .arrow())
                            .log_codes
                        },
                    )
                };
                UnorderedSetIsolate::erase_k(&raw mut (*native_module_info).isolates, &raw const isolate);
                if NativeModule::log_code(native_module) && !has_isolate_with_code_logging() {
                    NativeModule::disable_code_logging(native_module);
                }
                // Remove any debug code and other info for this isolate.
                if NativeModule::has_debug_info(native_module) {
                    DebugInfo::remove_isolate(NativeModule::get_debug_info(native_module), isolate);
                }
            }
            __hash_const_iterator::<*mut __hash_node<*mut NativeModule, *mut NativeModule>>::inc(&raw mut begin);
        }
        // Abort any outstanding GC.
        if (*this).current_gc_info.to_bool() {
            if Self::remove_isolate_from_current_gc(this, isolate) {
                Self::potentially_finish_current_gc(this);
            }
        }
        // Clear the {code_to_log} map.
        let mut begin_2 = UnorderedMapCodeToLogPerModule::begin_mut(&raw mut (*isolate_info).code_to_log);
        let end_2 = UnorderedMapCodeToLogPerModule::end_mut(&raw mut (*isolate_info).code_to_log);
        while !unordered_map::eq::<*mut NativeModule, CodeToLogPerModule>(begin_2, end_2) {
            let parts = begin_2.deref();
            let code_to_log = &raw mut (*parts).second;
            if !eq_x::<NativeModule>((*code_to_log).native_module, std::ptr::null_mut::<rt::c_void>()) {
                SetNativeModule::insert_native_module(
                    native_modules_with_code_to_log,
                    &raw mut (*code_to_log).native_module,
                );
            }
            for code in rt::values(
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::begin_mut(&raw mut (*code_to_log).code).__i,
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::end_mut(&raw mut (*code_to_log).code).__i,
            ) {
                // Keep a reference in the {code_ref_scope_for_dead_code} such that the
                // code cannot become dead immediately.
                WasmCodeRefScope::add_ref(code);
                WasmCode::dec_ref_on_live_code(code);
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeCodeToLogPerModule>>::inc(&raw mut begin_2);
        }
        UnorderedMapCodeToLogPerModule::clear(&raw mut (*isolate_info).code_to_log);
        // Finally remove the {IsolateInfo} for this isolate.
        if (*isolate_info).log_codes {
            AtomicBaseTrue::<usize>::fetch_sub(
                &raw mut (*this).num_isolates_with_code_logging.base,
                1,
                MEMORY_ORDER_RELAXED,
            );
        }
        UnorderedMapIsolateInfo::erase(&raw mut (*this).isolates, isolates_it);
    }

    /// Trigger code logging for the given code objects in all Isolates which have
    /// access to the NativeModule containing this code. This method can be called
    /// from background threads.
    pub unsafe fn log_code(this: *mut Self, code_vec: Vector<*mut WasmCode>) {
        if code_vec.empty() {
            return;
        }
        let native_module = WasmCode::native_module(*code_vec.index(0));
        if !NativeModule::log_code(native_module) {
            return;
        }
        rt::scoped!(vector<PairTaskRunner, allocator<PairTaskRunner>>, to_schedule = vector::<PairTaskRunner, allocator<PairTaskRunner>>::new());
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let native_module_info =
                (*UnorderedMapNativeModuleInfo::find_mut(&raw mut (*this).native_modules, &raw const native_module)
                    .arrow())
                .second
                .get();
            rt::scoped!(
                shared_ptr<NativeModule>,
                shared_native_module = weak_ptr::<NativeModule>::lock(&raw const (*native_module_info).weak_ptr)
            );
            // The NativeModule cannot be dying already at this point.
            let mut begin = UnorderedSetIsolate::begin_mut(&raw mut (*native_module_info).isolates);
            let end = UnorderedSetIsolate::end_mut(&raw mut (*native_module_info).isolates);
            while ne_hash_const_iterator::<*mut Isolate, *mut Isolate>(begin, end) {
                'next: {
                    let isolate = *begin.deref();
                    let info =
                        (*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate)).get();
                    if (*info).log_codes == false {
                        break 'next;
                    }
                    let script_it =
                        UnorderedMapWeakScriptHandle::find_mut_ptr(&raw mut (*info).scripts, &raw const native_module);
                    // If the script does not yet exist, logging will happen later. If all
                    // weak handles are cleared already, we also don't need to log any more.
                    if unordered_map::eq::<*mut NativeModule, vector<WeakScriptHandle, allocator<WeakScriptHandle>>>(
                        script_it,
                        UnorderedMapWeakScriptHandle::end_mut(&raw mut (*info).scripts),
                    ) {
                        break 'next;
                    }
                    // If there is no code scheduled to be logged already in that isolate,
                    // then schedule a new task and also set an interrupt to log the newly
                    // added code as soon as possible.
                    if UnorderedMapCodeToLogPerModule::empty(&raw const (*info).code_to_log) {
                        StackGuard::request_log_wasm_code(Isolate::stack_guard(isolate));
                        vector::<PairTaskRunner, allocator<PairTaskRunner>>::emplace_back_8::<
                            shared_ptr<TaskRunner>,
                            *mut unique_ptr<LogCodesTask, default_delete<LogCodesTask>>,
                            *mut shared_ptr<TaskRunner>,
                            unique_ptr<LogCodesTask, default_delete<LogCodesTask>>,
                        >(
                            &raw mut to_schedule,
                            &raw mut (*info).foreground_task_runner,
                            &mut rt::scoped(make_unique_isolate::<Isolate, LogCodesTask>(isolate)).0,
                        );
                    }
                    let log_entry = UnorderedMapCodeToLogPerModule::index_copy_2(
                        &raw mut (*info).code_to_log,
                        &raw const native_module,
                    );
                    if !(*log_entry).native_module.to_bool() {
                        <shared_ptr<NativeModule>>::assign(&raw mut (*log_entry).native_module, shared_native_module);
                    }
                    vector::<*mut WasmCode, allocator<*mut WasmCode>>::insert_copy_with_last_wasm_code(
                        &raw mut (*log_entry).code,
                        __wrap_iter::<*const *mut WasmCode>::from_ptr(
                            vector::<*mut WasmCode, allocator<*mut WasmCode>>::end_mut(&raw mut (*log_entry).code),
                        ),
                        code_vec.begin(),
                        code_vec.end(),
                    );
                    // Increment the reference count for the added {log_entry.code} entries.
                    for code in rt::values(code_vec.begin(), code_vec.end()) {
                        WasmCode::inc_ref(code);
                    }
                }
                __hash_const_iterator::<*mut __hash_node<*mut Isolate, *mut Isolate>>::inc(&raw mut begin);
            }
        }
        let mut begin = vector::<PairTaskRunner, allocator<PairTaskRunner>>::begin_mut(&raw mut to_schedule);
        let end = vector::<PairTaskRunner, allocator<PairTaskRunner>>::end_mut(&raw mut to_schedule);
        while !eq_wrap_iter::<PairTaskRunner>(begin, end) {
            let parts = begin.deref();
            let runner = &raw mut (*parts).first;
            let task = &raw mut (*parts).second;
            TaskRunner::post_task(
                (*runner).arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_log_codes_task(task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_266_VALUE.p() }),
            );
            __wrap_iter::<*mut PairTaskRunner>::inc(&raw mut begin);
        }
    }

    /// Trigger code logging for the given code object, which must be a wrapper
    /// that is shared engine-wide. This method can be called from background
    /// threads.
    /// Returns whether code logging was triggered in any isolate.
    pub unsafe fn log_wrapper_code(this: *mut Self, code: *mut WasmCode) -> bool {
        // Wrappers don't belong to any particular NativeModule.
        // Fast path:
        if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).num_isolates_with_code_logging.base.base,
            MEMORY_ORDER_RELAXED,
        ) == 0
        {
            return false;
        }
        rt::scoped!(vector<PairTaskRunner, allocator<PairTaskRunner>>, to_schedule = vector::<PairTaskRunner, allocator<PairTaskRunner>>::new());
        let mut did_trigger_code_logging = false;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let mut begin = UnorderedMapIsolateInfo::begin_mut(&raw mut (*this).isolates);
            let end = UnorderedMapIsolateInfo::end_mut(&raw mut (*this).isolates);
            while !unordered_map::eq::<*mut Isolate, unique_ptr<IsolateInfo, default_delete<IsolateInfo>>>(begin, end) {
                'next: {
                    let entry = begin.deref() as *const PairIsolateConstIsolateInfo;
                    let isolate = (*entry).first;
                    let info = (*entry).second.get();
                    if (*info).log_codes == false {
                        break 'next;
                    }
                    did_trigger_code_logging = true;
                    // If this is the first code to log in that isolate, request an interrupt
                    // to log the newly added code as soon as possible.
                    if UnorderedMapCodeToLogPerModule::empty(&raw const (*info).code_to_log) {
                        StackGuard::request_log_wasm_code(Isolate::stack_guard(isolate));
                        vector::<PairTaskRunner, allocator<PairTaskRunner>>::emplace_back_8::<
                            shared_ptr<TaskRunner>,
                            *mut unique_ptr<LogCodesTask, default_delete<LogCodesTask>>,
                            *mut shared_ptr<TaskRunner>,
                            unique_ptr<LogCodesTask, default_delete<LogCodesTask>>,
                        >(
                            &raw mut to_schedule,
                            &raw mut (*info).foreground_task_runner,
                            &mut rt::scoped(make_unique_isolate::<Isolate, LogCodesTask>(isolate)).0,
                        );
                    }
                    // Pass nullptr as NativeModule* for wrapper code.
                    let log_entry = UnorderedMapCodeToLogPerModule::index(
                        &raw mut (*info).code_to_log,
                        &mut std::ptr::null_mut::<NativeModule>(),
                    );
                    vector::<*mut WasmCode, allocator<*mut WasmCode>>::push_back_copy(&raw mut (*log_entry).code, code);
                    // Increment the reference count for the added {log_entry.code} entry.
                    // TODO(jkummerow): It might be nice to have a custom smart pointer
                    // that manages updating the refcount for the WasmCode it holds.
                    WasmCode::inc_ref(code);
                }
                __hash_map_iterator::<
                    __hash_iterator<*mut __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>,
                >::inc(&raw mut begin);
            }
        }
        let mut begin = vector::<PairTaskRunner, allocator<PairTaskRunner>>::begin_mut(&raw mut to_schedule);
        let end = vector::<PairTaskRunner, allocator<PairTaskRunner>>::end_mut(&raw mut to_schedule);
        while !eq_wrap_iter::<PairTaskRunner>(begin, end) {
            let parts = begin.deref();
            let runner = &raw mut (*parts).first;
            let task = &raw mut (*parts).second;
            TaskRunner::post_task(
                (*runner).arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_log_codes_task(task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_731_VALUE.p() }),
            );
            __wrap_iter::<*mut PairTaskRunner>::inc(&raw mut begin);
        }
        did_trigger_code_logging
    }

    /// Enable code logging for the given Isolate. Initially, code logging is
    /// enabled if {WasmCode::should_be_logged(Isolate*)} returns true during
    /// {add_isolate}.
    pub unsafe fn enable_code_logging(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let it = UnorderedMapIsolateInfo::find_mut(&raw mut (*this).isolates, &raw const isolate);
        let info = (*it.arrow()).second.get();
        if (*info).log_codes {
            return;
        }
        (*info).log_codes = true;
        AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).num_isolates_with_code_logging.base,
            1,
            MEMORY_ORDER_RELAXED,
        );
        // Also set {NativeModule::log_code} for all native modules currently used by
        // this isolate.
        let mut begin = UnorderedSetNativeModule::begin_mut(&raw mut (*info).native_modules);
        let end = UnorderedSetNativeModule::end_mut(&raw mut (*info).native_modules);
        while ne_hash_const_iterator::<*mut NativeModule, *mut NativeModule>(begin, end) {
            let native_module = *begin.deref();
            NativeModule::enable_code_logging(native_module);
            __hash_const_iterator::<*mut __hash_node<*mut NativeModule, *mut NativeModule>>::inc(&raw mut begin);
        }
    }

    /// This is called from the foreground thread of the Isolate to log all
    /// outstanding code objects (added via {log_code}).
    pub unsafe fn log_outstanding_codes_for_isolate(this: *mut Self, isolate: *mut Isolate) {
        // Under the mutex, get the vector of wasm code to log. Then log and decrement
        // the ref count without holding the mutex.
        rt::scoped!(UnorderedMapCodeToLogPerModule, code_to_log_map = UnorderedMapCodeToLogPerModule::new());
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            UnorderedMapCodeToLogPerModule::swap(
                &raw mut code_to_log_map,
                &raw mut (*(*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate))
                    .arrow())
                .code_to_log,
            );
        }
        // Check again whether we still need to log code.
        let should_log = WasmCode::should_be_logged(isolate);
        let mut begin = UnorderedMapCodeToLogPerModule::begin_mut(&raw mut code_to_log_map);
        let end = UnorderedMapCodeToLogPerModule::end_mut(&raw mut code_to_log_map);
        while !unordered_map::eq::<*mut NativeModule, CodeToLogPerModule>(begin, end) {
            let parts = begin.deref();
            let native_module = &raw const (*parts).first;
            let code_to_log = &raw mut (*parts).second;
            if should_log {
                if (*native_module).is_null() {
                    for code in rt::values(
                        vector::<*mut WasmCode, allocator<*mut WasmCode>>::begin_mut(&raw mut (*code_to_log).code).__i,
                        vector::<*mut WasmCode, allocator<*mut WasmCode>>::end_mut(&raw mut (*code_to_log).code).__i,
                    ) {
                        WasmCode::log_code(code, isolate, rt::EMPTY.as_ptr(), -1);
                    }
                } else {
                    rt::object!(SmallVector<LogOutstandingCodesForIsolateScriptData, 2>, scripts = <SmallVector<LogOutstandingCodesForIsolateScriptData, 2>>::construct::<{ INLINE_SIZE_2 }>());
                    {
                        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
                        let isolate_scripts = &raw mut (*(*UnorderedMapIsolateInfo::index_copy_ptr(
                            &raw mut (*this).isolates,
                            &raw const isolate,
                        ))
                        .arrow())
                        .scripts;
                        let scripts_it = UnorderedMapWeakScriptHandle::find_mut_ptr(isolate_scripts, native_module);
                        if !unordered_map::eq::<*mut NativeModule, vector<WeakScriptHandle, allocator<WeakScriptHandle>>>(
                            scripts_it,
                            UnorderedMapWeakScriptHandle::end_mut(isolate_scripts),
                        ) {
                            let range = &raw mut (*scripts_it.arrow()).second;
                            for handle in rt::each(
                                vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::begin_mut(range).__i,
                                vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::end_mut(range).__i,
                            ) {
                                <SmallVector<LogOutstandingCodesForIsolateScriptData, 2>>::push_back_script_data(
                                    scripts,
                                    LogOutstandingCodesForIsolateScriptData {
                                        script_id: WeakScriptHandle::script_id(handle),
                                        source_url: shared_ptr::<[i8; 0], *const i8>::new_copy(
                                            *WeakScriptHandle::source_url(handle),
                                        ),
                                    },
                                );
                            }
                        }
                    }
                    for code in rt::values(
                        vector::<*mut WasmCode, allocator<*mut WasmCode>>::begin_mut(&raw mut (*code_to_log).code).__i,
                        vector::<*mut WasmCode, allocator<*mut WasmCode>>::end_mut(&raw mut (*code_to_log).code).__i,
                    ) {
                        for script in rt::each(
                            <SmallVector<LogOutstandingCodesForIsolateScriptData, 2>>::begin_mut(scripts),
                            <SmallVector<LogOutstandingCodesForIsolateScriptData, 2>>::end_mut(scripts),
                        ) {
                            WasmCode::log_code(code, isolate, (*script).source_url.get(), (*script).script_id);
                        }
                    }
                }
            }
            WasmCode::decrement_ref_count(
                vector_of::<vector<*mut WasmCode, allocator<*mut WasmCode>>, *mut WasmCode>(
                    &raw mut (*code_to_log).code,
                )
                .to_wasm_code_ptr_vector(),
            );
            __hash_map_iterator::<__hash_iterator<*mut HashNodeCodeToLogPerModule>>::inc(&raw mut begin);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogOutstandingCodesForIsolateScriptData {
    pub script_id: i32,
    pub source_url: shared_ptr<[i8; 0], *const i8>,
}

impl LogOutstandingCodesForIsolateScriptData {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            script_id: (*other).script_id,
            source_url: shared_ptr::<[i8; 0], *const i8>::new_move(&raw mut (*other).source_url),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { shared_ptr::<[i8; 0], *const i8>::destroy(&raw mut (*this).source_url); }
}

impl rt::Destroy for LogOutstandingCodesForIsolateScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogOutstandingCodesForIsolateScriptData) {
        LogOutstandingCodesForIsolateScriptData::destroy(this)
    }
}

rt::forward!(LogOutstandingCodesForIsolateScriptData as NewWithZone<*mut LogOutstandingCodesForIsolateScriptData, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(LogOutstandingCodesForIsolateScriptData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl WasmEngine {
    /// Create a new NativeModule and register it for usage in `isolate`.
    /// The caller is responsible for its lifetime. The native module will be given
    /// some memory for code, which will be page size aligned. The size of the
    /// initial memory is determined by {code_size_estimate}. The native module may
    /// later request more memory.
    pub unsafe fn new_native_module(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: *mut CompileTimeImports,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        code_size_estimate: usize,
    ) -> shared_ptr<NativeModule> {
        let _module = rt::guard(&raw mut module);
        let mut native_module = Self::new_unowned_native_module(
            this,
            enabled_features,
            detected_features,
            &mut rt::scoped(CompileTimeImports::new_copy(compile_imports)).0,
            shared_ptr::<WasmModule, *const WasmModule>::new_move(&raw mut module),
            code_size_estimate,
        );
        let _native_module = rt::guard(&raw mut native_module);
        Self::use_native_module_in_isolate(this, native_module.get(), isolate);
        core::mem::forget(_native_module);
        native_module
    }

    /// Create a new unowned NativeModule (not belonging to any isolate yet).
    /// Add it to an isolate later via `use_native_module_in_isolate`.
    pub unsafe fn new_unowned_native_module(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: *mut CompileTimeImports,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        code_size_estimate: usize,
    ) -> shared_ptr<NativeModule> {
        let _module = rt::guard(&raw mut module);
        let mut native_module: shared_ptr<NativeModule> = {
            rt::temp!(t, CompileTimeImports);
            WasmCodeManager::new_native_module(
                get_wasm_code_manager(),
                enabled_features,
                detected_features,
                {
                    CompileTimeImports::construct_move(t.p(), compile_imports);
                    t.live()
                },
                code_size_estimate,
                shared_ptr::<WasmModule, *const WasmModule>::new_move(&raw mut module),
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if V8_FLAGS.wasm_pgo_to_file.to_bool() {
            if (*NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p()).is_null() {
                *NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p() = rt::new_at(
                    rt::operator_new(size_of::<VectorNativeModuleSharedPtr>()) as *mut VectorNativeModuleSharedPtr,
                    VectorNativeModuleSharedPtr::new(),
                );
            }
            VectorNativeModuleSharedPtr::emplace_back_15::<shared_ptr<NativeModule>, *mut shared_ptr<NativeModule>>(
                *NATIVE_MODULES_KEPT_ALIVE_FOR_PGO.p(),
                &raw mut native_module,
            );
        }
        UnorderedMapNativeModuleInfo::insert_x_native_module(
            &raw mut (*this).native_modules,
            &mut rt::scoped(make_pair_move::<
                *mut NativeModule,
                unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>,
            >(
                native_module.get(), &mut rt::scoped(make_unique_native_module_info(native_module)).0
            ))
            .0,
        );
        core::mem::forget(_native_module);
        native_module
    }

    /// Register a `NativeModule` with an isolate. This makes sure that the
    /// module's code is logged in the isolate, and the isolate's stack is scanned
    /// for code GC in that module.
    pub unsafe fn use_native_module_in_isolate(
        this: *mut Self,
        native_module: *mut NativeModule,
        isolate: *mut Isolate,
    ) {
        let mut remove_all_code = false;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let native_module_info = (*UnorderedMapNativeModuleInfo::index_copy_ptr(
                &raw mut (*this).native_modules,
                &raw const native_module,
            ))
            .get();
            let isolate_info =
                (*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate)).get();
            let is_first_use_in_isolate =
                UnorderedSetIsolate::insert_copy(&raw mut (*native_module_info).isolates, &raw const isolate).second;
            if is_first_use_in_isolate {
                UnorderedSetNativeModule::insert_copy(
                    &raw mut (*isolate_info).native_modules,
                    &raw const native_module,
                );
                if (*isolate_info).keep_in_debug_state
                    && matches!(NativeModule::is_in_debug_state(native_module), DebugState::NotDebugging)
                {
                    remove_all_code = true;
                    NativeModule::set_debug_state(native_module, DebugState::Debugging);
                }
                if (*isolate_info).log_codes {
                    NativeModule::enable_code_logging(native_module);
                }
                Histogram::add_sample(
                    Counters::wasm_modules_per_isolate(Isolate::counters(isolate)),
                    UnorderedSetNativeModule::size(&raw const (*isolate_info).native_modules) as i32,
                );
                // Log the number of modules per engine only for the first isolate which
                // uses this NativeModule, to achieve roughly one sample per NativeModule.
                if UnorderedSetIsolate::size(&raw const (*native_module_info).isolates) == 1 {
                    Histogram::add_sample(
                        Counters::wasm_modules_per_engine(Isolate::counters(isolate)),
                        UnorderedMapNativeModuleInfo::size(&raw const (*this).native_modules) as i32,
                    );
                }
            }
        }
        if remove_all_code {
            rt::object!(ref_scope = WasmCodeRefScope::construct());
            NativeModule::remove_compiled_code(native_module, RemoveFilter::RemoveNonDebugCode);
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
        this: *mut Self,
        wire_bytes: ConstVector<u8>,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) -> shared_ptr<NativeModule> {
        let mut native_module = NativeModuleCache::maybe_get_native_module(
            &raw mut (*this).native_module_cache,
            wire_bytes,
            enabled_features,
            compile_imports,
        );
        let _native_module = rt::guard(&raw mut native_module);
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
        this: *mut Self,
        has_error: bool,
        mut native_module: shared_ptr<NativeModule>,
        isolate: *mut Isolate,
    ) -> shared_ptr<NativeModule> {
        let _native_module = rt::guard(&raw mut native_module);
        // Keep the previous pointer, but as a `void*`, because we only want to use it
        // later to compare pointers, and never need to dereference it.
        let prev = native_module.get() as *mut rt::c_void;
        <shared_ptr<NativeModule>>::assign_move(
            &raw mut native_module,
            &mut rt::scoped(NativeModuleCache::update(
                &raw mut (*this).native_module_cache,
                <shared_ptr<NativeModule>>::new_move(&raw mut native_module),
                has_error,
            ))
            .0,
        );
        if prev != native_module.get() as *mut rt::c_void {
            Self::use_native_module_in_isolate(this, native_module.get(), isolate);
        }
        <shared_ptr<NativeModule>>::new_move(&raw mut native_module)
    }

    /// Register this prefix hash for a streaming compilation job.
    /// If the hash is not in the cache yet, the function returns true and the
    /// caller owns the compilation of this module.
    /// Otherwise another compilation job is currently preparing or has already
    /// prepared a module with the same prefix hash. The caller should wait until
    /// the stream is finished and call {maybe_get_native_module} to either get the
    /// module from the cache or get ownership for the compilation of these bytes.
    pub unsafe fn get_streaming_compilation_ownership(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) -> bool {
        if NativeModuleCache::get_streaming_compilation_ownership(
            &raw mut (*this).native_module_cache,
            prefix_hash,
            enabled_features,
            compile_imports,
        ) {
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
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) {
        NativeModuleCache::streaming_compilation_failed(
            &raw mut (*this).native_module_cache,
            prefix_hash,
            enabled_features,
            compile_imports,
        );
    }

    pub unsafe fn free_native_module(this: *mut Self, native_module: *mut NativeModule) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let module = UnorderedMapNativeModuleInfo::find_mut(&raw mut (*this).native_modules, &raw const native_module);
        let part_of_native_module = move |code: *mut WasmCode| WasmCode::native_module(code) == native_module;
        let isolate = Isolate::try_get_current();
        if !isolate.is_null() {
            // Note: instead of failing, this CHECK could also crash if `isolate` was
            // deallocated in the meantime (and hence is *not* the current isolate).
            // TODO(clemensb): Add this check to `Isolate::try_get_current()` directly.
            let _cmp = cmp_eq_impl_thread_id(Isolate::thread_id(isolate), ThreadId::current());
            rt::check!(_cmp, v8_fatal, c"isolate->thread_id() == base::ThreadId::Current()");
            DelayedCounterUpdates::publish(NativeModule::counter_updates(native_module), isolate);
        }
        let range = &raw mut (*(*module.arrow()).second.arrow()).isolates;
        let mut begin = UnorderedSetIsolate::begin_mut(range);
        let end_2 = UnorderedSetIsolate::end_mut(range);
        while ne_hash_const_iterator::<*mut Isolate, *mut Isolate>(begin, end_2) {
            let isolate = *begin.deref();
            let info = (*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate)).get();
            UnorderedSetNativeModule::erase_k(&raw mut (*info).native_modules, &raw const native_module);
            UnorderedMapWeakScriptHandle::erase_k_ptr(&raw mut (*info).scripts, &raw const native_module);
            // Flush the Wasm code lookup cache, since it may refer to some
            // code within native modules that we are going to release (if a
            // CppGCManaged<wasm::NativeModule> object is no longer referenced).
            WasmCodeManager::flush_code_lookup_cache(get_wasm_code_manager(), isolate);
            // {CodeToLogPerModule} keeps the NativeModule alive, so if it dies, there
            // can not be any outstanding code to be logged.
            __hash_const_iterator::<*mut __hash_node<*mut Isolate, *mut Isolate>>::inc(&raw mut begin);
        }
        // If there is a GC running which has references to code contained in the
        // deleted {NativeModule}, remove those references.
        if (*this).current_gc_info.to_bool() {
            let mut it = UnorderedSetWasmCode::begin_mut(&raw mut (*(*this).current_gc_info.arrow()).dead_code);
            let end = UnorderedSetWasmCode::end_mut(&raw mut (*(*this).current_gc_info.arrow()).dead_code);
            while ne_hash_const_iterator::<*mut WasmCode, *mut WasmCode>(it, end) {
                if WasmCode::native_module(*it.deref()) == native_module {
                    it = UnorderedSetWasmCode::erase(&raw mut (*(*this).current_gc_info.arrow()).dead_code, it);
                } else {
                    __hash_const_iterator::<*mut __hash_node<*mut WasmCode, *mut WasmCode>>::inc(&raw mut it);
                }
            }
            trace_code_gc!(
                native_module,
                UnorderedSetWasmCode::size(&raw const (*(*this).current_gc_info.arrow()).dead_code),
                c"[wasm-gc] Native module %p died, reducing dead code objects to %zu.\n"
            );
        }
        // If any code objects are currently tracked as dead or near-dead, remove
        // references belonging to the NativeModule that's being deleted.
        erase_if(&raw mut (*this).potentially_dead_code, part_of_native_module);
        NativeModuleCache::erase(&raw mut (*this).native_module_cache, native_module);
        UnorderedMapNativeModuleInfo::erase(&raw mut (*this).native_modules, module);
    }

    /// Called by each Isolate to report its live code for a GC cycle. First
    /// version reports an externally determined set of live code (might be empty),
    /// second version gets live code from the execution stack of that isolate.
    pub unsafe fn report_live_code_for_gc(
        this: *mut Self,
        isolate: *mut Isolate,
        live_code: *mut UnorderedSetWasmCode,
    ) {
        trace_code_gc!(
            Isolate::id(isolate),
            UnorderedSetWasmCode::size(live_code),
            c"[wasm-gc] Isolate %d reporting %zu live code objects.\n"
        );
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // This report might come in late (note that we trigger both a stack guard and
        // a foreground task). In that case, ignore it.
        if eq_unique_ptr::<CurrentGCInfo, default_delete<CurrentGCInfo>>(
            (*this).current_gc_info,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return;
        }
        if !Self::remove_isolate_from_current_gc(this, isolate) {
            return;
        }
        Histogram::add_sample(
            Counters::wasm_module_num_triggered_code_gcs(Isolate::counters(isolate)),
            (*(*this).current_gc_info.arrow()).gc_sequence_index as i32,
        );
        let mut begin = UnorderedSetWasmCode::begin_mut(live_code);
        let end = UnorderedSetWasmCode::end_mut(live_code);
        while ne_hash_const_iterator::<*mut WasmCode, *mut WasmCode>(begin, end) {
            let code = *begin.deref();
            UnorderedSetWasmCode::erase_k(&raw mut (*(*this).current_gc_info.arrow()).dead_code, &raw const code);
            __hash_const_iterator::<*mut __hash_node<*mut WasmCode, *mut WasmCode>>::inc(&raw mut begin);
        }
        Self::potentially_finish_current_gc(this);
    }
}

pub unsafe fn report_live_code_from_frame_for_gc(
    isolate: *mut Isolate,
    frame: *mut StackFrame,
    live_wasm_code: *mut UnorderedSetWasmCode,
) {
    if StackFrame::type_(frame) == StackFrame::WASM {
        let wasm_frame = WasmFrame::cast(frame);
        let code = WasmFrame::wasm_code(wasm_frame);
        UnorderedSetWasmCode::insert_copy(live_wasm_code, &raw const code);
        if WasmCode::is_inspectable(code) {
            let osr_target = *memory::<usize>(
                StackFrame::fp(wasm_frame as *const StackFrame).wrapping_sub(OSR_TARGET_OFFSET as usize),
            );
            if osr_target != 0 {
                let osr_code = WasmCodeManager::lookup_code_isolate(get_wasm_code_manager(), isolate, osr_target);
                UnorderedSetWasmCode::insert_copy(live_wasm_code, &raw const osr_code);
            }
        }
    } else if StackFrame::type_(frame) == StackFrame::WASM_TO_JS {
        UnorderedSetWasmCode::insert(live_wasm_code, &mut WasmFrame::wasm_code(frame as *const WasmFrame));
    } else if StackFrame::type_(frame) == StackFrame::WASM_STACK_ENTRY {
        UnorderedSetWasmCode::insert(
            live_wasm_code,
            &mut WasmStackEntryFrame::wasm_code(frame as *mut WasmStackEntryFrame),
        );
    }
}

impl WasmEngine {
    pub unsafe fn report_live_code_from_stack_for_gc(this: *mut Self, isolate: *mut Isolate) {
        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::scoped!(UnorderedSetWasmCode, live_wasm_code = UnorderedSetWasmCode::new());
        let range = Isolate::wasm_stacks(isolate);
        for stack in rt::each(VectorStackMemory::begin_mut(range).__i, VectorStackMemory::end_mut(range).__i) {
            if StackMemory::is_active((*stack).arrow()) {
                // The active stack's jump buffer does not match the current state, use
                // the thread info below instead.
                continue;
            }
            if !StackMemory::has_frames((*stack).arrow()) && (*StackMemory::jmpbuf((*stack).arrow())).pc != NULL_ADDRESS
            {
                // This is a WasmFX stack that has been reserved for a new continuation
                // but hasn't been started yet. It does not contain any frames yet, but
                // the jump buffer PC points to the stack entry wrapper, so we must keep
                // the wrapper alive.
                let stack_entry_wrapper = WasmCodeManager::lookup_code_isolate(
                    get_wasm_code_manager(),
                    isolate,
                    (*StackMemory::jmpbuf((*stack).arrow())).pc,
                );
                UnorderedSetWasmCode::insert_copy(&raw mut live_wasm_code, &raw const stack_entry_wrapper);
                continue;
            }
            {
                rt::local!(it = StackFrameIterator::construct_with_stack(isolate, (*stack).get()));
                while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                    let frame = StackFrameIterator::frame(it);
                    report_live_code_from_frame_for_gc(isolate, frame, &raw mut live_wasm_code);
                    StackFrameIterator::advance(it);
                }
            }
        }
        {
            rt::local!(
                it = StackFrameIterator::construct_with_t_and_first_stack_only(
                    isolate,
                    Isolate::thread_local_top_mut(isolate),
                    FirstStackOnly { _empty: 0 }
                )
            );
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let frame = StackFrameIterator::frame(it);
                report_live_code_from_frame_for_gc(isolate, frame, &raw mut live_wasm_code);
                StackFrameIterator::advance(it);
            }
        }
        check_no_archived_threads(isolate);
        // Flush the code lookup cache, since it may refer to some code we
        // are going to release.
        WasmCodeManager::flush_code_lookup_cache(get_wasm_code_manager(), isolate);
        Self::report_live_code_for_gc(this, isolate, &raw mut live_wasm_code);
    }

    /// Add potentially dead code. The occurrence in the set of potentially dead
    /// code counts as a reference, and is decremented on the next GC.
    pub unsafe fn add_potentially_dead_code(this: *mut Self, code: *mut WasmCode) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        UnorderedSetWasmCode::insert_copy(&raw mut (*this).potentially_dead_code, &raw const code);
        (*this).new_potentially_dead_code_size =
            (*this).new_potentially_dead_code_size.wrapping_add(WasmCode::instructions(code).size());
        if V8_FLAGS.wasm_code_gc.to_bool() {
            // Trigger a GC if 64kB plus 10% of committed code are potentially dead.
            let dead_code_limit: usize = if V8_FLAGS.stress_wasm_code_gc.to_bool() {
                0
            } else {
                (64 * KB) as usize + WasmCodeManager::committed_code_space(get_wasm_code_manager()) / 10
            };
            if (*this).new_potentially_dead_code_size > dead_code_limit {
                Self::trigger_code_gc_locked(this, dead_code_limit);
            }
        }
    }

    pub unsafe fn trigger_code_gc_locked(this: *mut Self, dead_code_limit: usize) {
        let inc_gc_count = (*this).num_code_gcs_triggered < i8::MAX;
        if eq_unique_ptr::<CurrentGCInfo, default_delete<CurrentGCInfo>>(
            (*this).current_gc_info,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            if inc_gc_count {
                (*this).num_code_gcs_triggered = (*this).num_code_gcs_triggered.wrapping_add(1);
            }
            trace_code_gc!(
                (*this).new_potentially_dead_code_size,
                dead_code_limit,
                c"[wasm-gc] Triggering GC (potentially dead: %zu bytes; limit: %zu bytes).\n"
            );
            Self::trigger_gc(this, (*this).num_code_gcs_triggered);
        } else if (*(*this).current_gc_info.arrow()).next_gc_sequence_index == 0 {
            if inc_gc_count {
                (*this).num_code_gcs_triggered = (*this).num_code_gcs_triggered.wrapping_add(1);
            }
            trace_code_gc!((*this).new_potentially_dead_code_size, dead_code_limit, c"[wasm-gc] Scheduling another GC after the current one (potentially dead: %zu bytes; limit: %zu bytes).\n");
            (*(*this).current_gc_info.arrow()).next_gc_sequence_index = (*this).num_code_gcs_triggered;
        }
    }

    /// Allow tests to trigger a GC independently of adding potentially dead code.
    pub unsafe fn trigger_code_gc_for_testing(this: *mut Self) {
        if !V8_FLAGS.wasm_code_gc.to_bool() {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if V8_FLAGS.trace_wasm_code_gc.to_bool() {
            print_f(c"[wasm-gc] Wasm Code GC explicitly requested for testing:\n".as_ptr(), rt::va!());
        }
        if UnorderedSetWasmCode::empty(&raw const (*this).potentially_dead_code) {
            // Let's not waste a GC sequence index when there is no code to free.
            if V8_FLAGS.trace_wasm_code_gc.to_bool() {
                print_f(c"[wasm-gc] But there is nothing to do.\n".as_ptr(), rt::va!());
            }
            return;
        }
        Self::trigger_code_gc_locked(this, 0);
    }

    pub unsafe fn free_dead_code(
        this: *mut Self,
        dead_code: *const UnorderedMapWasmCode,
        dead_import_wrappers: *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
        dead_stack_wrappers: *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        Self::free_dead_code_locked(this, dead_code, dead_import_wrappers, dead_stack_wrappers);
    }

    pub unsafe fn free_dead_code_locked(
        this: *mut Self,
        dead_code: *const UnorderedMapWasmCode,
        dead_import_wrappers: *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
        dead_stack_wrappers: *mut vector<*mut WasmCode, allocator<*mut WasmCode>>,
    ) {
        let mut begin = UnorderedMapWasmCode::begin(dead_code);
        let end = UnorderedMapWasmCode::end(dead_code);
        while !eq_hash_const_iterator::<*mut NativeModule, vector<*mut WasmCode, allocator<*mut WasmCode>>>(begin, end)
        {
            let dead_code_entry = begin.deref();
            let native_module = (*dead_code_entry).first;
            let code_vec = &raw const (*dead_code_entry).second;
            if V8_FLAGS.trace_wasm_code_gc.to_bool() {
                print_f(
                    c"[wasm-gc] Freeing %zu code object%s of module %p.\n".as_ptr(),
                    rt::va!(
                        vector::<*mut WasmCode, allocator<*mut WasmCode>>::size(code_vec),
                        if vector::<*mut WasmCode, allocator<*mut WasmCode>>::size(code_vec) == 1 {
                            rt::EMPTY.as_ptr()
                        } else {
                            c"s".as_ptr()
                        },
                        native_module
                    ),
                );
            }
            NativeModule::free_code(
                native_module,
                vector_of_2::<
                    *const vector<*mut WasmCode, allocator<*mut WasmCode>>,
                    ConstVector<*mut WasmCode>,
                    *const *mut WasmCode,
                    vector<*mut WasmCode, allocator<*mut WasmCode>>,
                >(code_vec),
            );
            __hash_map_const_iterator::<
                __hash_const_iterator<*mut __hash_node<HashValueTypeWasmCode, PairNativeModuleConstWasmCode>>,
            >::inc(&raw mut begin);
        }
        if vector::<*mut WasmCode, allocator<*mut WasmCode>>::size(dead_import_wrappers) != 0 {
            trace_code_gc!(
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::size(dead_import_wrappers),
                (if vector::<*mut WasmCode, allocator<*mut WasmCode>>::size(dead_import_wrappers) == 1 {
                    rt::EMPTY.as_ptr()
                } else {
                    c"s".as_ptr()
                }),
                c"[wasm-gc] Freeing %zu import wrapper%s.\n"
            );
            <WasmWrapperCache<ImportWrapperCacheKey>>::free(
                get_wasm_import_wrapper_cache() as *mut WasmWrapperCache<ImportWrapperCacheKey>,
                dead_import_wrappers,
            );
        }
        if vector::<*mut WasmCode, allocator<*mut WasmCode>>::size(dead_stack_wrappers) != 0 {
            trace_code_gc!(
                vector::<*mut WasmCode, allocator<*mut WasmCode>>::size(dead_stack_wrappers),
                (if vector::<*mut WasmCode, allocator<*mut WasmCode>>::size(dead_stack_wrappers) == 1 {
                    rt::EMPTY.as_ptr()
                } else {
                    c"s".as_ptr()
                }),
                c"[wasm-gc] Freeing %zu stack wrapper%s.\n"
            );
            WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::free(
                get_wasm_stack_entry_wrapper_cache()
                    as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
                dead_stack_wrappers,
            );
        }
    }

    pub unsafe fn get_or_create_script(
        this: *mut Self,
        mut isolate: *mut Isolate,
        native_module: *const shared_ptr<NativeModule>,
        source_url: string_view,
    ) -> DirectHandle<Script> {
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let scripts =
                &raw mut (*(*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate))
                    .arrow())
                .scripts;
            let it = UnorderedMapWeakScriptHandle::find_mut_ptr(scripts, &(*native_module).get());
            if !unordered_map::eq::<*mut NativeModule, vector<WeakScriptHandle, allocator<WeakScriptHandle>>>(
                it,
                UnorderedMapWeakScriptHandle::end_mut(scripts),
            ) {
                let handles = &raw mut (*it.arrow()).second;
                let mut matching_script = DirectHandle::<Script>::new();
                // Remove weak handles for scripts that have been garbage-collected in the
                // meantime, and in the same pass find a live script with a matching
                // source URL.
                erase_if_weak_script_handle(handles, {
                    let matching_script = &raw mut matching_script;
                    let isolate = &raw const isolate;
                    move |handle: *const WeakScriptHandle| -> bool {
                        let weak_global_handle = WeakScriptHandle::handle(handle);
                        if weak_global_handle.is_null() {
                            return true;
                        }
                        if (*matching_script).is_null() && WeakScriptHandle::matches_source_url(handle, source_url) {
                            *matching_script = DirectHandle::<Script>::make(weak_global_handle.deref(), *isolate);
                        }
                        false
                    }
                });
                if !matching_script.is_null() {
                    return matching_script;
                }
                if vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::empty(handles) {
                    UnorderedMapWeakScriptHandle::erase(scripts, it);
                }
            }
        }
        // Temporarily release the mutex to let the GC collect native modules.
        let mut script = create_wasm_script(isolate, <shared_ptr<NativeModule>>::new_copy(*native_module), source_url);
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let handles = UnorderedMapWeakScriptHandle::index(
                &raw mut (*(*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate))
                    .arrow())
                .scripts,
                &mut (*native_module).get(),
            );
            vector::<WeakScriptHandle, allocator<WeakScriptHandle>>::emplace_back_7::<
                DirectHandle<Script>,
                *mut Isolate,
                DirectHandle<Script>,
                *mut *mut Isolate,
            >(handles, &raw mut script, &raw mut isolate);
            script
        }
    }

    /// Returns a barrier allowing background compile operations if valid and
    /// preventing this object from being destroyed.
    pub unsafe fn get_barrier_for_background_compile(this: *mut Self) -> shared_ptr<OperationsBarrier> {
        <shared_ptr<OperationsBarrier>>::new_copy((*this).operations_barrier)
    }

    pub unsafe fn trigger_gc(this: *mut Self, gc_sequence_index: i8) {
        (*this).new_potentially_dead_code_size = 0;
        let p = rt::operator_new(size_of::<CurrentGCInfo>()) as *mut CurrentGCInfo;
        CurrentGCInfo::construct(p, gc_sequence_index);
        unique_ptr::<CurrentGCInfo, default_delete<CurrentGCInfo>>::reset::<()>(&raw mut (*this).current_gc_info, p);
        // Add all potentially dead code to this GC, and trigger a GC task in each
        // known isolate. We can't limit the isolates to those that contributed
        // potentially-dead WasmCode objects, because wrappers don't point back
        // at a NativeModule or Isolate.
        let mut begin = UnorderedSetWasmCode::begin_mut(&raw mut (*this).potentially_dead_code);
        let end = UnorderedSetWasmCode::end_mut(&raw mut (*this).potentially_dead_code);
        while ne_hash_const_iterator::<*mut WasmCode, *mut WasmCode>(begin, end) {
            let code = *begin.deref();
            UnorderedSetWasmCode::insert_copy(&raw mut (*(*this).current_gc_info.arrow()).dead_code, &raw const code);
            __hash_const_iterator::<*mut __hash_node<*mut WasmCode, *mut WasmCode>>::inc(&raw mut begin);
        }
        let mut begin_2 = UnorderedMapIsolateInfo::begin_mut(&raw mut (*this).isolates);
        let end_2 = UnorderedMapIsolateInfo::end_mut(&raw mut (*this).isolates);
        while !unordered_map::eq::<*mut Isolate, unique_ptr<IsolateInfo, default_delete<IsolateInfo>>>(begin_2, end_2) {
            let entry = begin_2.deref() as *const PairIsolateConstIsolateInfo;
            let isolate = (*entry).first;
            let gc_task = UnorderedMapWasmGCForegroundTask::index_copy_ptr_2::<()>(
                &raw mut (*(*this).current_gc_info.arrow()).outstanding_isolates,
                &raw const isolate,
            );
            if (*gc_task).is_null() {
                rt::scoped!(unique_ptr<WasmGCForegroundTask, default_delete<WasmGCForegroundTask>>, new_task = make_unique_isolate::<Isolate, WasmGCForegroundTask>(isolate));
                *gc_task = new_task.get();
                TaskRunner::post_task(
                    (*(*UnorderedMapIsolateInfo::index_copy_ptr(&raw mut (*this).isolates, &raw const isolate))
                        .arrow())
                    .foreground_task_runner
                    .arrow(),
                    unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wasm_gc_foreground_task(
                        &raw mut new_task,
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_367_VALUE.p() }),
                );
            }
            StackGuard::request_wasm_code_gc(Isolate::stack_guard(isolate));
            __hash_map_iterator::<
                __hash_iterator<*mut __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>,
            >::inc(&raw mut begin_2);
        }
        trace_code_gc!(
            (*(*this).current_gc_info.arrow()).gc_sequence_index as i32,
            UnorderedSetWasmCode::size(&raw const (*(*this).current_gc_info.arrow()).dead_code),
            c"[wasm-gc] Starting GC (nr %d). Number of potentially dead code objects: %zu\n"
        );
        // Ensure that there are outstanding isolates that will eventually finish this
        // GC. If there are no outstanding isolates, we finish the GC immediately.
        Self::potentially_finish_current_gc(this);
    }

    /// Remove an isolate from the outstanding isolates of the current GC. Returns
    /// true if the isolate was still outstanding, false otherwise. Hold {mutex}
    /// when calling this method.
    pub unsafe fn remove_isolate_from_current_gc(this: *mut Self, isolate: *mut Isolate) -> bool {
        UnorderedMapWasmGCForegroundTask::erase_k(
            &raw mut (*(*this).current_gc_info.arrow()).outstanding_isolates,
            &raw const isolate,
        ) != 0
    }

    /// Finish a GC if there are no more outstanding isolates. Hold {mutex} when
    /// calling this method.
    pub unsafe fn potentially_finish_current_gc(this: *mut Self) {
        trace_code_gc!(
            UnorderedSetWasmCode::size(&raw const (*(*this).current_gc_info.arrow()).dead_code),
            UnorderedMapWasmGCForegroundTask::size(&raw const (*(*this).current_gc_info.arrow()).outstanding_isolates),
            c"[wasm-gc] Remaining dead code objects: %zu; outstanding isolates: %zu.\n"
        );
        // If there are more outstanding isolates, return immediately.
        if !UnorderedMapWasmGCForegroundTask::empty(&raw const (*(*this).current_gc_info.arrow()).outstanding_isolates)
        {
            return;
        }
        // All remaining code in {current_gc_info->dead_code} is really dead.
        // Remove it from the set of potentially dead code, and decrement its
        // ref count.
        let mut num_freed: usize = 0;
        rt::scoped!(UnorderedMapWasmCode, dead_code = UnorderedMapWasmCode::new());
        rt::scoped!(
            vector<*mut WasmCode, allocator<*mut WasmCode>>,
            dead_import_wrappers = vector::<*mut WasmCode, allocator<*mut WasmCode>>::new()
        );
        rt::scoped!(
            vector<*mut WasmCode, allocator<*mut WasmCode>>,
            dead_stack_wrappers = vector::<*mut WasmCode, allocator<*mut WasmCode>>::new()
        );
        let range = &raw mut (*(*this).current_gc_info.arrow()).dead_code;
        let mut begin = UnorderedSetWasmCode::begin_mut(range);
        let end = UnorderedSetWasmCode::end_mut(range);
        while ne_hash_const_iterator::<*mut WasmCode, *mut WasmCode>(begin, end) {
            let code = *begin.deref();
            UnorderedSetWasmCode::erase_k(&raw mut (*this).potentially_dead_code, &raw const code);
            if WasmCode::dec_ref_on_dead_code(code) {
                let native_module = WasmCode::native_module(code);
                if !native_module.is_null() {
                    vector::<*mut WasmCode, allocator<*mut WasmCode>>::push_back_copy(
                        UnorderedMapWasmCode::index_copy_2(&raw mut dead_code, &raw const native_module),
                        code,
                    );
                } else if matches!(WasmCode::kind(code), WasmCodeKind::WasmStackEntryWrapper) {
                    vector::<*mut WasmCode, allocator<*mut WasmCode>>::push_back_copy(
                        &raw mut dead_stack_wrappers,
                        code,
                    );
                } else {
                    vector::<*mut WasmCode, allocator<*mut WasmCode>>::push_back_copy(
                        &raw mut dead_import_wrappers,
                        code,
                    );
                }
                num_freed = num_freed.wrapping_add(1);
            }
            __hash_const_iterator::<*mut __hash_node<*mut WasmCode, *mut WasmCode>>::inc(&raw mut begin);
        }
        Self::free_dead_code_locked(
            this,
            &raw const dead_code,
            &raw mut dead_import_wrappers,
            &raw mut dead_stack_wrappers,
        );
        trace_code_gc!(
            UnorderedSetWasmCode::size(&raw const (*(*this).current_gc_info.arrow()).dead_code),
            num_freed,
            c"[wasm-gc] Found %zu dead code objects, freed %zu.\n"
        );
        let next_gc_sequence_index = (*(*this).current_gc_info.arrow()).next_gc_sequence_index;
        unique_ptr::<CurrentGCInfo, default_delete<CurrentGCInfo>>::reset::<()>(
            &raw mut (*this).current_gc_info,
            std::ptr::null_mut::<CurrentGCInfo>(),
        );
        if next_gc_sequence_index != 0 {
            Self::trigger_gc(this, next_gc_sequence_index);
        }
    }

    pub unsafe fn decode_all_name_sections(this: *mut Self, target: *mut CanonicalTypeNamesProvider) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let mut begin = UnorderedMapNativeModuleInfo::begin_mut(&raw mut (*this).native_modules);
        let end = UnorderedMapNativeModuleInfo::end_mut(&raw mut (*this).native_modules);
        while !unordered_map::eq::<*mut NativeModule, unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>>(
            begin, end,
        ) {
            let parts = begin.deref() as *const PairNativeModulePtr;
            let native_module = &raw const (*parts).first;
            CanonicalTypeNamesProvider::decode_names(target, *native_module);
            __hash_map_iterator::<__hash_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>>::inc(&raw mut begin);
        }
    }

    /// Returns an approximation of current off-heap memory used by this engine,
    /// excluding code space.
    pub unsafe fn estimate_current_memory_consumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        result = result.wrapping_add(CanonicalTypeNamesProvider::estimate_current_memory_consumption(
            get_canonical_type_names_provider(),
        ));
        result = result.wrapping_add(TypeCanonicalizer::estimate_current_memory_consumption(
            &raw const (*this).type_canonicalizer,
        ));
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
            result = result.wrapping_add(content_size_map_2::<
                *mut AsyncCompileJob,
                unique_ptr<AsyncCompileJob, default_delete<AsyncCompileJob>>,
                HashPtr<*mut AsyncCompileJob>,
            >(&raw const (*this).async_compile_jobs));
            result = result.wrapping_add(
                UnorderedMapAsyncCompileJob::size(&raw const (*this).async_compile_jobs)
                    .wrapping_mul(size_of::<AsyncCompileJob>()),
            );
            result = result.wrapping_add(content_size_unordered_set::<*mut WasmCode, HashPtr<*mut WasmCode>>(
                &raw const (*this).potentially_dead_code,
            ));
            // TODO(14106): Do we care about {compilation_stats}?
            // TODO(14106): Do we care about {code_tracer}?

            result = result.wrapping_add(content_size_map_2::<
                *mut Isolate,
                unique_ptr<IsolateInfo, default_delete<IsolateInfo>>,
                HashPtr<*mut Isolate>,
            >(&raw const (*this).isolates));
            result = result.wrapping_add(
                UnorderedMapIsolateInfo::size(&raw const (*this).isolates).wrapping_mul(size_of::<IsolateInfo>()),
            );
            let mut begin = UnorderedMapIsolateInfo::begin(&raw const (*this).isolates);
            let end = UnorderedMapIsolateInfo::end(&raw const (*this).isolates);
            while !eq_hash_const_iterator::<*mut Isolate, unique_ptr<IsolateInfo, default_delete<IsolateInfo>>>(
                begin, end,
            ) {
                let parts = begin.deref();
                let isolate_info = &raw const (*parts).second;
                result =
                    result.wrapping_add(content_size_unordered_set::<*mut NativeModule, HashPtr<*mut NativeModule>>(
                        &raw const (*(*isolate_info).arrow()).native_modules,
                    ));
                result = result.wrapping_add(content_size_map_2::<
                    *mut NativeModule,
                    vector<WeakScriptHandle, allocator<WeakScriptHandle>>,
                    HashPtr<*mut NativeModule>,
                >(&raw const (*(*isolate_info).arrow()).scripts));
                let range = &raw mut (*(*isolate_info).arrow()).scripts;
                let mut begin_2 = UnorderedMapWeakScriptHandle::begin_mut(range);
                let end_2 = UnorderedMapWeakScriptHandle::end_mut(range);
                while !unordered_map::eq::<*mut NativeModule, vector<WeakScriptHandle, allocator<WeakScriptHandle>>>(
                    begin_2, end_2,
                ) {
                    let parts_2 = begin_2.deref() as *const PairNativeModuleConstWeakScriptHandle;
                    let script_handles = &raw const (*parts_2).second;
                    result = result.wrapping_add(content_size::<WeakScriptHandle>(script_handles));
                    __hash_map_iterator::<
                        __hash_iterator<
                            *mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>,
                        >,
                    >::inc(&raw mut begin_2);
                }
                result = result.wrapping_add(content_size_map_2::<
                    *mut NativeModule,
                    CodeToLogPerModule,
                    HashPtr<*mut NativeModule>,
                >(&raw const (*(*isolate_info).arrow()).code_to_log));
                __hash_map_const_iterator::<
                    __hash_const_iterator<*mut __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>,
                >::inc(&raw mut begin);
            }
            result = result.wrapping_add(content_size_map_2::<
                *mut NativeModule,
                unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>,
                HashPtr<*mut NativeModule>,
            >(&raw const (*this).native_modules));
            result = result.wrapping_add(
                UnorderedMapNativeModuleInfo::size(&raw const (*this).native_modules)
                    .wrapping_mul(size_of::<NativeModuleInfo>()),
            );
            let mut begin_2 = UnorderedMapNativeModuleInfo::begin(&raw const (*this).native_modules);
            let end_2 = UnorderedMapNativeModuleInfo::end(&raw const (*this).native_modules);
            while !eq_hash_const_iterator::<
                *mut NativeModule,
                unique_ptr<NativeModuleInfo, default_delete<NativeModuleInfo>>,
            >(begin_2, end_2)
            {
                let parts = begin_2.deref();
                let native_module = &raw const (*parts).first;
                let native_module_info = &raw const (*parts).second;
                result = result.wrapping_add(NativeModule::estimate_current_memory_consumption(*native_module));
                result = result.wrapping_add(content_size_unordered_set::<*mut Isolate, HashPtr<*mut Isolate>>(
                    &raw const (*(*native_module_info).arrow()).isolates,
                ));
                __hash_map_const_iterator::<
                    __hash_const_iterator<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>,
                >::inc(&raw mut begin_2);
            }
            if (*this).current_gc_info.to_bool() {
                result = result.wrapping_add(size_of::<CurrentGCInfo>());
                result = result.wrapping_add(content_size_map_2::<
                    *mut Isolate,
                    *mut WasmGCForegroundTask,
                    HashPtr<*mut Isolate>,
                >(
                    &raw const (*(*this).current_gc_info.arrow()).outstanding_isolates
                ));
                result = result.wrapping_add(content_size_unordered_set::<*mut WasmCode, HashPtr<*mut WasmCode>>(
                    &raw const (*(*this).current_gc_info.arrow()).dead_code,
                ));
            }
        }
        if V8_FLAGS.trace_wasm_offheap_memory.to_bool() {
            print_f(c"WasmEngine: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }

    /// Print the current memory consumption estimate to standard output.
    pub unsafe fn print_current_memory_consumption_estimate(this: *const Self) {
        print_f(
            c"Off-heap memory size of WasmEngine: %zu\n".as_ptr(),
            rt::va!(Self::estimate_current_memory_consumption(this)),
        );
    }

    pub unsafe fn get_deopts_executed_count(this: *const Self) -> i32 {
        __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*this).deopts_executed.base.base,
            memory_order_::RELAXED,
        )
    }

    pub unsafe fn increment_deopts_executed_count(this: *mut Self) -> i32 {
        let previous_value =
            AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).deopts_executed.base, 1, MEMORY_ORDER_RELAXED);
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
    pub unsafe fn construct(this: *mut Self) {
        WasmCodeManager::construct(&raw mut (*this).code_manager);
        WasmImportWrapperCache::construct(&raw mut (*this).import_wrapper_cache);
        WasmStackEntryWrapperCache::construct(&raw mut (*this).stack_wrapper_cache);
        WasmEngine::construct(&raw mut (*this).engine);
        CanonicalTypeNamesProvider::construct(&raw mut (*this).type_names_provider);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CanonicalTypeNamesProvider::destroy(&raw mut (*this).type_names_provider);
        WasmEngine::destroy(&raw mut (*this).engine);
        WasmStackEntryWrapperCache::destroy(&raw mut (*this).stack_wrapper_cache);
        WasmImportWrapperCache::destroy(&raw mut (*this).import_wrapper_cache);
        WasmCodeManager::destroy(&raw mut (*this).code_manager);
    }
}

pub static GLOBAL_WASM_STATE: rt::Global<*mut GlobalWasmState> =
    rt::Global::new(std::ptr::null_mut::<GlobalWasmState>());

impl WasmEngine {
    /// Call on process start and exit.
    pub unsafe fn initialize_once_per_process() {
        let p = rt::operator_new(size_of::<GlobalWasmState>()) as *mut GlobalWasmState;
        *p = rt::zeroed!(GlobalWasmState);
        GlobalWasmState::construct(p);
        *GLOBAL_WASM_STATE.p() = p;
        WasmCodePointerTable::initialize(get_process_wide_wasm_code_pointer_table());
    }

    pub unsafe fn global_tear_down() {
        // Note: This can be called multiple times in a row (see
        // test-api/InitializeAndDisposeMultiple). This is fine, as
        // {global_wasm_state} will be nullptr then.
        let p = *GLOBAL_WASM_STATE.p();
        if !p.is_null() {
            GlobalWasmState::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
        *GLOBAL_WASM_STATE.p() = std::ptr::null_mut::<GlobalWasmState>();
        WasmCodePointerTable::tear_down(get_process_wide_wasm_code_pointer_table());
    }
}

pub unsafe fn get_wasm_engine() -> *mut WasmEngine { &raw mut (**GLOBAL_WASM_STATE.p()).engine }

pub unsafe fn get_wasm_code_manager() -> *mut WasmCodeManager { &raw mut (**GLOBAL_WASM_STATE.p()).code_manager }

pub unsafe fn get_wasm_import_wrapper_cache() -> *mut WasmImportWrapperCache {
    &raw mut (**GLOBAL_WASM_STATE.p()).import_wrapper_cache
}

pub unsafe fn get_wasm_stack_entry_wrapper_cache() -> *mut WasmStackEntryWrapperCache {
    &raw mut (**GLOBAL_WASM_STATE.p()).stack_wrapper_cache
}

pub unsafe fn get_canonical_type_names_provider() -> *mut CanonicalTypeNamesProvider {
    &raw mut (**GLOBAL_WASM_STATE.p()).type_names_provider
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
