// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-engine.cc, src/wasm/wasm-engine.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_callbacks::{GCCallbackFlags, GCType, kGCTypeMarkSweepCompact};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_internal::{KB, kNullAddress};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_platform::{Platform, TaskRunner, Task_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_wasm::WasmStreaming_ModuleCachingInterface;
use crate::lib::__algorithm::any_of::any_of_657e;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_bool_0, __atomic_base_i32_0, __atomic_base_usize_0,
    atomic_i32,
};
use crate::lib::__atomic::memory_order::{memory_order_, memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
};
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__functional::hash::__Cr_hash_1c9ed;
use crate::lib::__hash_table::{
    __Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_const_iterator_a11d, __hash_const_iterator_b415,
    __hash_const_iterator_c6d5, __hash_iterator, __hash_node_5af7, __hash_node_65cb, __hash_node_911d,
    __hash_node_9a30, __hash_node_c5af, __hash_node_d457,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::shared_ptr::{
    __Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr, shared_ptr_const_i8_array, weak_ptr,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_Task_abff1, make_unique_T_712, op_eq, unique_ptr_AsyncCompileJob,
    unique_ptr_CodeTracer, unique_ptr_CurrentGCInfo, unique_ptr_InstantiationResultResolver, unique_ptr_IsolateInfo,
    unique_ptr_LogCodesTask, unique_ptr_NativeModuleInfo, unique_ptr_ProfileInformation, unique_ptr_usize_ptr,
};
use crate::lib::__optional::nullopt_t::nullopt_;
use crate::lib::__optional::optional::{__optional_storage_base_weak_ptr_NativeModule, optional_weak_ptr_NativeModule};
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_iterator_4a96, __tree_node_e851};
use crate::lib::__utility::pair::{
    __Cr_get_T_598_adfe9, __Cr_get_T_598_ee0ff, __Cr_get_T_598_fcd71, __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417,
    __Cr_make_pair_T_T_525_4eb0f, pair, pair_9527,
};
use crate::lib::__vector::erase::erase_if_WeakScriptHandle_69d4;
use crate::lib::__vector::vector::{
    vector_3722, vector_98fb, vector_WasmCode_ptr, vector_WasmFunction, vector_WeakScriptHandle,
    vector_shared_ptr_NativeModule, vector_unique_ptr_AsyncCompileJob, vector_unique_ptr_StackMemory,
    vector_weak_ptr_NativeModule,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_c0603, __map_iterator, map_Key_20a9};
use crate::lib::set::set_shared_ptr_NativeModule;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_2dd05, __Cr_source_location___impl_value_2e6ef,
    __Cr_source_location___impl_value_88e31, __Cr_source_location___impl_value_c8f89, source_location,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator, unordered_map_08be,
    unordered_map_Isolate_ptr_a0ef, unordered_map_Isolate_ptr_ab09, unordered_map_NativeModule_ptr_60a2,
    unordered_map_NativeModule_ptr_9eca, unordered_map_NativeModule_ptr_b21d, unordered_map_NativeModule_ptr_c2ff,
};
use crate::lib::unordered_set::{unordered_set_Isolate_ptr, unordered_set_NativeModule_ptr, unordered_set_WasmCode_ptr};
use crate::opaque::SharedFlagTag;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_ff5e1};
use crate::src::base::memory::Memory;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_vector::{
    SmallVector_ScriptData_2, SmallVector_Vector_const_u8_16, base_kInlineSize_be768, base_kInlineSize_d7631,
};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{
    base_VectorOf_T_256_0bc23, base_VectorOf_T_256_c0fd9, base_VectorOf_T_usize_249_128b5, base_Vector_02473,
    base_Vector_d161b,
};
use crate::src::codegen::cpu_features::{AVX, AVX2, CpuFeatures};
use crate::src::common::globals::{allocation_type, script_event_type};
use crate::src::compiler::wasm_call_descriptors::WasmCallDescriptors;
use crate::src::copies::base::logging::{CmpEQImpl_ThreadId_ref_ThreadId_ref, CmpNEImpl_164c};
use crate::src::copies::lib::__memory::shared_ptr::make_shared_OperationsBarrier_0;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_IsolateInfo_0, make_unique_LogCodesTask_0, make_unique_NativeModuleInfo_4697,
    make_unique_WasmGCForegroundTask_0, make_unique_a945,
};
use crate::src::copies::lib::unordered_set::erase_if_WasmCode_ptr_c17d;
use crate::src::debug::debug::Debug;
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::diagnostics::compilation_statistics::{AsPrintableStatistics, CompilationStatistics, op_shl};
use crate::src::execution::frames::{
    StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFrameIterator_FirstStackOnly, StackFrame_vtable,
    WasmFrame, WasmStackEntryFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::{ThreadManager, ThreadVisitor};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Union_String__Undefined};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::objects::casting::{
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::CppGCManaged;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::script::{Script, script_compilation_state, script_type};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Union_Smi_FixedArray, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::compilation_environment::CompilationState;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::module_compiler::{AsyncCompileJob, CompileToNativeModule, ValidateAndSetBuiltinImports};
use crate::src::wasm::module_decoder::{DecodeWasmModule_Isolate_ptr, decoding_method};
use crate::src::wasm::module_instantiate::InstantiateToInstanceObject;
use crate::src::wasm::names_provider::CanonicalTypeNamesProvider;
use crate::src::wasm::pgo::LoadProfileFromFile;
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::std_object_sizes::{ContentSize, ContentSize_46, ContentSize_55};
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::wasm_code_manager::{
    NativeModule, WasmCode, WasmCodeManager, WasmCodeRefScope, native_module_remove_filter,
};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_constants::{SectionCode, kCodeSectionCode, kOSRTargetOffset, kUnknownSectionCode};
use crate::src::wasm::wasm_debug::DebugInfo;
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_import_wrapper_cache::{
    ImportWrapperCacheKey, ImportWrapperCacheKey_Hash, WasmImportWrapperCache,
};
use crate::src::wasm::wasm_limits::{
    kV8MaxWasmMemory32Pages, kV8MaxWasmMemory64Pages, kV8MaxWasmModuleSize, kV8MaxWasmTableInitEntries,
    kV8MaxWasmTableSize,
};
use crate::src::wasm::wasm_module::{GetWireBytesHash, ModuleWireBytes, WasmDebugSymbols, WasmModule};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, kNoInternalize};
use crate::src::wasm::wasm_result::{ErrorThrower, Result__shared_ptr_WasmModule, WasmError};
use crate::src::wasm::wasm_stack_wrapper_cache::{
    StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash, WasmStackEntryWrapperCache,
};
use crate::src::wasm::wasm_tier::{ExecutionTier, kDebugging, kNotDebugging};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;
use crate::src::zone::accounting_allocator::{AccountingAllocator, TracingAccountingAllocator};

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
    /// This is a doubly linked list with a twist: the {next_} pointer is just
    /// what you would expect, whereas {prev_ptr_} points at the slot inside
    /// the previous element that's pointing at the current element. The purpose
    /// of this design is to make it possible for the previous element to be
    /// the {Isolate::wasm_orphaned_handle_} field, without requiring any
    /// special-casing in the insert and delete operations.
    pub next_: *mut WasmOrphanedGlobalHandle,
    pub prev_ptr_: *mut *mut WasmOrphanedGlobalHandle,
    pub location_: unique_ptr_usize_ptr,
}

impl WasmOrphanedGlobalHandle {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_usize_ptr::__Cr_dtor_e449d(&raw mut (*this).location_); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            next_: std::ptr::null_mut::<Self>(),
            prev_ptr_: std::ptr::null_mut::<*mut Self>(),
            location_: unique_ptr_usize_ptr::new_157(),
        }
    }

    #[inline]
    pub unsafe fn InitializeLocation(this: *mut Self, mut location: unique_ptr_usize_ptr) {
        let _location = rt::guard(&raw mut location);
        unique_ptr_usize_ptr::__Cr_op_assign_T_93b4f(&raw mut (*this).location_, &raw mut location);
    }

    #[inline]
    pub unsafe fn Destroy(that: *mut Self) {
        // Destroy the global handle if it still exists.
        let location = (*that).location_.get();
        if !location.is_null() {
            GlobalHandles::Destroy(*location);
        }
        unique_ptr_usize_ptr::__Cr_reset_T_3fbf5(&raw mut (*that).location_, std::ptr::null_mut::<*mut usize>());
        // Unlink and free the container.
        *(*that).prev_ptr_ = (*that).next_;
        if !(*that).next_.is_null() {
            (*(*that).next_).prev_ptr_ = (*that).prev_ptr_;
        }
        // This function could be a non-static method, but then the next line
        // would read "delete this", which is UB.
        if !that.is_null() {
            Self::dtor(that);
            rt::operator_delete(that as *mut rt::c_void);
        }
    }
}

pub static WasmEngine_had_nondeterminism_: rt::Global<__Cr_atomic_d82f7<bool, __atomic_base_bool_0>> =
    rt::Global::zeroed();

impl WasmEngine {
    pub unsafe fn NewOrphanedGlobalHandle(
        pointer: *mut *mut WasmOrphanedGlobalHandle,
    ) -> *mut WasmOrphanedGlobalHandle {
        // No need for additional locking: this is only ever called indirectly
        // from {WasmEngine::ClearWeakScriptHandle()}, which holds the engine-wide
        // {mutex_}.
        let orphan = rt::new_at(
            rt::operator_new(size_of::<WasmOrphanedGlobalHandle>()) as *mut WasmOrphanedGlobalHandle,
            WasmOrphanedGlobalHandle::new(),
        );
        (*orphan).next_ = *pointer;
        (*orphan).prev_ptr_ = pointer;
        if !(*orphan).next_.is_null() {
            (*(*orphan).next_).prev_ptr_ = &raw mut (*orphan).next_;
        }
        *pointer = orphan;
        orphan
    }

    pub unsafe fn DestroyOrphanedGlobalHandle(this: *mut Self, that: *mut WasmOrphanedGlobalHandle) {
        // Acquire the lock because updating the linked list must not happen
        // concurrently with {NewOrphanedGlobalHandle} inserting a node.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        WasmOrphanedGlobalHandle::Destroy(that);
    }

    pub unsafe fn FreeAllOrphanedGlobalHandles(mut start: *mut WasmOrphanedGlobalHandle) {
        // This is meant to be called from ~Isolate, so we no longer care about
        // maintaining invariants: the only task is to free memory to prevent leaks.
        while !start.is_null() {
            let next = (*start).next_;
            if !start.is_null() {
                WasmOrphanedGlobalHandle::dtor(start);
                rt::operator_delete(start as *mut rt::c_void);
            }
            start = next;
        }
    }

    pub unsafe fn NativeModuleCount(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        unordered_map_NativeModule_ptr_9eca::size(&raw const (*this).native_modules_)
    }
}

/// A task to log a set of {WasmCode} objects in an isolate. It does not own any
/// data itself, since it is owned by the platform, so lifetime is not really
/// bound to the wasm engine.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_LogCodesTask {
    pub base: CancelableTask,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_LogCodesTask_vtable {
    pub destroy: unsafe fn(*mut WasmEngine_LogCodesTask),
    pub delete: unsafe fn(*mut WasmEngine_LogCodesTask),
    pub Run: unsafe fn(*mut WasmEngine_LogCodesTask),
    pub RunInternal: unsafe fn(*mut WasmEngine_LogCodesTask),
}

pub static WasmEngine_LogCodesTask_VTABLE: rt::Const<(
    rt::VTable<WasmEngine_LogCodesTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmEngine_LogCodesTask_vtable {
            destroy: WasmEngine_LogCodesTask::dtor,
            delete: |p0| unsafe {
                WasmEngine_LogCodesTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: WasmEngine_LogCodesTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                WasmEngine_LogCodesTask::dtor((p0 as *mut u8).sub(32) as *mut WasmEngine_LogCodesTask)
            },
            delete: |p0| unsafe {
                WasmEngine_LogCodesTask::dtor((p0 as *mut u8).sub(32) as *mut WasmEngine_LogCodesTask);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl WasmEngine_LogCodesTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr = &raw const WasmEngine_LogCodesTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const WasmEngine_LogCodesTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        WasmEngine::LogOutstandingCodesForIsolate(GetWasmEngine(), (*this).isolate_);
    }
}

pub unsafe fn CheckNoArchivedThreads(isolate: *mut Isolate) {
    let mut archived_threads_visitor = CheckNoArchivedThreads_ArchivedThreadsVisitor::new();
    ThreadManager::IterateArchivedThreads(
        Isolate::thread_manager(isolate),
        &raw mut archived_threads_visitor as *mut ThreadVisitor,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckNoArchivedThreads_ArchivedThreadsVisitor_vtable {
    pub VisitThread: unsafe fn(*mut CheckNoArchivedThreads_ArchivedThreadsVisitor, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut CheckNoArchivedThreads_ArchivedThreadsVisitor),
    pub delete: unsafe fn(*mut CheckNoArchivedThreads_ArchivedThreadsVisitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckNoArchivedThreads_ArchivedThreadsVisitor {
    pub base: ThreadVisitor,
}

pub static CheckNoArchivedThreads_ArchivedThreadsVisitor_VTABLE: rt::Const<(
    rt::VTable<CheckNoArchivedThreads_ArchivedThreadsVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckNoArchivedThreads_ArchivedThreadsVisitor_vtable {
        VisitThread: CheckNoArchivedThreads_ArchivedThreadsVisitor::VisitThread,
        destroy: CheckNoArchivedThreads_ArchivedThreadsVisitor::dtor,
        delete: |p0| unsafe {
            CheckNoArchivedThreads_ArchivedThreadsVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CheckNoArchivedThreads_ArchivedThreadsVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ThreadVisitor::new() };
        this.base.vptr = &raw const CheckNoArchivedThreads_ArchivedThreadsVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadVisitor::dtor(this as *mut ThreadVisitor); }

    #[inline]
    pub unsafe fn VisitThread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        // Archived threads are rarely used, and not combined with Wasm at the
        // moment. Implement this and test it properly once we have a use case for
        // that.
        rt::fatal!(V8_Fatal, c"archived threads in combination with wasm not supported")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCForegroundTask {
    pub base: CancelableTask,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCForegroundTask_vtable {
    pub destroy: unsafe fn(*mut WasmGCForegroundTask),
    pub delete: unsafe fn(*mut WasmGCForegroundTask),
    pub Run: unsafe fn(*mut WasmGCForegroundTask),
    pub RunInternal: unsafe fn(*mut WasmGCForegroundTask),
}

pub static WasmGCForegroundTask_VTABLE: rt::Const<(rt::VTable<WasmGCForegroundTask_vtable>, rt::VTable<Task_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: WasmGCForegroundTask_vtable {
                destroy: WasmGCForegroundTask::dtor,
                delete: |p0| unsafe {
                    WasmGCForegroundTask::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
                RunInternal: WasmGCForegroundTask::RunInternal,
            },
        },
        rt::VTable {
            offset_to_top: -32,
            type_info: std::ptr::null(),
            slots: Task_vtable {
                destroy: |p0| unsafe {
                    WasmGCForegroundTask::dtor((p0 as *mut u8).sub(32) as *mut WasmGCForegroundTask)
                },
                delete: |p0| unsafe {
                    WasmGCForegroundTask::dtor((p0 as *mut u8).sub(32) as *mut WasmGCForegroundTask);
                    rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
                },
                Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
            },
        },
    ));

impl WasmGCForegroundTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        CancelableTask::ctor_CancelableTaskManager_ptr(
            this as *mut CancelableTask,
            Isolate::cancelable_task_manager(isolate),
        );
        (*this).base.base_Cancelable.vptr = &raw const WasmGCForegroundTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const WasmGCForegroundTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        // The stack can contain live frames, for instance when this is invoked
        // during a pause or a breakpoint.
        WasmEngine::ReportLiveCodeFromStackForGC(GetWasmEngine(), (*this).isolate_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearWeakScriptHandleTask {
    pub base: CancelableTask,
    /// This is owned by the Isolate to ensure correct shutdown ordering.
    pub handle_: *mut WasmOrphanedGlobalHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearWeakScriptHandleTask_vtable {
    pub destroy: unsafe fn(*mut ClearWeakScriptHandleTask),
    pub delete: unsafe fn(*mut ClearWeakScriptHandleTask),
    pub Run: unsafe fn(*mut ClearWeakScriptHandleTask),
    pub RunInternal: unsafe fn(*mut ClearWeakScriptHandleTask),
}

pub static ClearWeakScriptHandleTask_VTABLE: rt::Const<(
    rt::VTable<ClearWeakScriptHandleTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ClearWeakScriptHandleTask_vtable {
            destroy: ClearWeakScriptHandleTask::dtor,
            delete: |p0| unsafe {
                ClearWeakScriptHandleTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: ClearWeakScriptHandleTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                ClearWeakScriptHandleTask::dtor((p0 as *mut u8).sub(32) as *mut ClearWeakScriptHandleTask)
            },
            delete: |p0| unsafe {
                ClearWeakScriptHandleTask::dtor((p0 as *mut u8).sub(32) as *mut ClearWeakScriptHandleTask);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl ClearWeakScriptHandleTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, mut location: unique_ptr_usize_ptr) {
        let _location = rt::guard(&raw mut location);
        CancelableTask::ctor_CancelableTaskManager_ptr(
            this as *mut CancelableTask,
            Isolate::cancelable_task_manager(isolate),
        );
        (*this).base.base_Cancelable.vptr = &raw const ClearWeakScriptHandleTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const ClearWeakScriptHandleTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).handle_ = Isolate::NewWasmOrphanedGlobalHandle(isolate);
        WasmOrphanedGlobalHandle::InitializeLocation((*this).handle_, unique_ptr_usize_ptr::new(&raw mut location));
    }

    // We don't override the destructor, because there is nothing to do:
    // if the task is deleted before it was run, then everything is shutting
    // down anyway, so destroying the GlobalHandle is no longer relevant (and
    // it might well be too late to do that safely).

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        WasmEngine::DestroyOrphanedGlobalHandle(GetWasmEngine(), (*this).handle_);
        (*this).handle_ = std::ptr::null_mut::<WasmOrphanedGlobalHandle>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakScriptHandle {
    /// Store the location in a unique_ptr so that its address stays the same even
    /// when this object is moved/copied.
    pub location_: unique_ptr_usize_ptr,
    /// Store the script ID independent of the weak handle, such that it's always
    /// available.
    pub script_id_: i32,
    /// True if {source_url_} is a synthesized "wasm://wasm/..." default URL.
    /// {source_url_} stores the name from {Script::name()} (needed for code
    /// logging), whereas {GetOrCreateScript} receives an empty {source_url} before
    /// {CreateWasmScript} synthesizes that default URL.
    pub is_default_url_: bool,
    /// Similar to script ID, do also store the source URL. We cannot dereference
    /// the handle from arbitrary threads, but we need the URL available for code
    /// logging. The shared pointer is kept alive by unlogged code, even if this
    /// entry is collected in the meantime.
    /// TODO(chromium:1132260): Revisit this for huge URLs.
    pub source_url_: shared_ptr_const_i8_array,
    /// The Isolate that the handled script belongs to.
    pub isolate_: *mut Isolate,
}

impl WeakScriptHandle {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, script: DirectHandle<Script>, isolate: *mut Isolate) {
        (*this).location_ = unique_ptr_usize_ptr::new_157();
        (*this).script_id_ = Script::id(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        (*this).is_default_url_ = false;
        (*this).source_url_ = shared_ptr_const_i8_array::__Cr_new_f978d();
        (*this).isolate_ = isolate;
        shared_ptr_const_i8_array::op_assign_i8_array_1f88(
            &raw mut (*this).source_url_,
            &mut rt::scoped(String_::ToCString(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0,
        );
        (*this).is_default_url_ =
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*this).source_url_.get())
                .__Cr_starts_with_i8_ptr_const_e23b3(c"wasm://wasm/".as_ptr());
        let global_handle = GlobalHandles::internal_Create_T_19_50ebd::<Script>(
            Isolate::global_handles(isolate),
            script.internal_op_deref_const_6bcd5(),
        );
        unique_ptr_usize_ptr::__Cr_op_assign_T_93b4f(
            &raw mut (*this).location_,
            &mut rt::scoped(make_unique_T_712::<*mut usize>(global_handle.base.location())).0,
        );
        GlobalHandles::MakeWeak((*this).location_.get());
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        'body: {
            // Usually the destructor of this class is called after the weak callback,
            // because the Script keeps the NativeModule alive. In that case,
            // {location_} is already cleared, and there is nothing to do.
            if op_eq::<*mut usize, __Cr_default_delete_b7b17<*mut usize>>(
                (*this).location_,
                std::ptr::null_mut::<rt::c_void>(),
            ) || (*(*this).location_.op_deref()).is_null()
            {
                break 'body;
            }
            // In some corner cases, the Script can outlive the NativeModule.
            // We must destroy the GlobalHandle before freeing the memory that's
            // backing {location_}, so that when the Script does die eventually, there
            // is no lingering weak GlobalHandle that would try to clear {location_}.
            // We can't do that from arbitrary threads, so we must post a task to the
            // main thread.
            WasmEngine::ClearWeakScriptHandle(
                GetWasmEngine(),
                (*this).isolate_,
                unique_ptr_usize_ptr::new(&raw mut (*this).location_),
            );
        }
        shared_ptr_const_i8_array::dtor(&raw mut (*this).source_url_);
        unique_ptr_usize_ptr::__Cr_dtor_e449d(&raw mut (*this).location_);
    }

    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            location_: unique_ptr_usize_ptr::new(&raw mut (*p1).location_),
            script_id_: (*p1).script_id_,
            is_default_url_: (*p1).is_default_url_,
            source_url_: shared_ptr_const_i8_array::__Cr_new_T_9d0fb(&raw mut (*p1).source_url_),
            isolate_: (*p1).isolate_,
        }
    }

    /// Move assignment is only used for compacting the `std::vector` in
    /// `GetOrCreateScript`, where `this` is either cleared or already moved-from,
    /// and `other` is still alive.
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_usize_ptr::__Cr_op_assign_T_93b4f(&raw mut (*this).location_, &raw mut (*other).location_);
        (*this).script_id_ = (*other).script_id_;
        shared_ptr_const_i8_array::__Cr_op_assign_T_31d8b(&raw mut (*this).source_url_, &raw mut (*other).source_url_);
        (*this).is_default_url_ = (*other).is_default_url_;
        this
    }

    #[inline]
    pub unsafe fn handle(this: *const Self) -> DirectHandle<Script> {
        DirectHandle::<Script>::FromSlot(*(*this).location_.op_deref())
    }

    /// Called by ~IsolateInfo. When the Isolate is shutting down, cleaning
    /// up properly is both no longer necessary and no longer safe to do.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        unique_ptr_usize_ptr::__Cr_reset_T_3fbf5(&raw mut (*this).location_, std::ptr::null_mut::<*mut usize>());
    }

    #[inline]
    pub unsafe fn script_id(this: *const Self) -> i32 { (*this).script_id_ }

    #[inline]
    pub unsafe fn source_url(this: *const Self) -> *const shared_ptr_const_i8_array { &raw const (*this).source_url_ }

    #[inline]
    pub unsafe fn MatchesSourceUrl(this: *const Self, source_url: basic_string_view<i8, char_traits_i8>) -> bool {
        if source_url.empty() {
            return (*this).is_default_url_;
        }
        op_eq_i8_char_traits_i8_1(
            source_url,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*this).source_url_.get()),
        )
    }
}

/// If PGO data is being collected, keep all native modules alive, so repeated
/// runs of a benchmark (with different configuration) all use the same module.
/// This vector is protected by the global WasmEngine's mutex, but not defined in
/// the header because it's a private implementation detail.
pub static native_modules_kept_alive_for_pgo: rt::Global<*mut vector_shared_ptr_NativeModule> = rt::Global::zeroed();

impl NativeModuleCache {
    pub unsafe fn MaybeGetNativeModule(
        this: *mut Self,
        wire_bytes: base_Vector_d161b<u8>,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) -> shared_ptr<NativeModule, *mut NativeModule> {
        if !(*v8_flags.p()).wasm_native_module_cache.to_bool() {
            return shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let prefix_hash = Self::PrefixHash(wire_bytes);
        rt::local!(key, NativeModuleCache_Key);
        {
            rt::temp!(t_1, CompileTimeImports);
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(t_1.p(), compile_imports);
            NativeModuleCache_Key::ctor_usize(key, prefix_hash, enabled_features, t_1.live(), &raw const wire_bytes);
        }
        let _key = rt::guard(key);
        loop {
            let it = map_Key_20a9::find_Key_ref(&raw mut (*this).map_, key);
            if __Cr_op_eq_T_T_414b9::<NativeModuleCache_Key, optional_weak_ptr_NativeModule, __tree_node_e851>(
                it,
                map_Key_20a9::end::<__tree_node_e851>(&raw mut (*this).map_),
            ) {
                // Even though this exact key is not in the cache, there might be a
                // matching prefix hash indicating that a streaming compilation is
                // currently compiling a module with the same prefix. {OnFinishedStream}
                // happens on the main thread too, so waiting for streaming compilation to
                // finish would create a deadlock. Instead, compile the module twice and
                // handle the conflict in {UpdateNativeModuleCache}.

                // Insert a {nullopt} entry to let other threads know that this
                // {NativeModule} is already being created on another thread.
                map_Key_20a9::emplace_Key_ref_nullopt_t_ref(&raw mut (*this).map_, key, nullopt_.p());
                return shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<
                    rt::c_void,
                >());
            }
            if __optional_storage_base_weak_ptr_NativeModule::__Cr_has_value_const_c7ad7(
                &raw mut (*__map_iterator::<__tree_iterator_4a96>::__Cr_op_arrow_const_f7497(&raw const it)).second
                    as *const __optional_storage_base_weak_ptr_NativeModule,
            ) {
                {
                    let mut shared_native_module =
                        weak_ptr::<NativeModule>::lock(optional_weak_ptr_NativeModule::__Cr_value_cdb01(
                            &raw mut (*__map_iterator::<__tree_iterator_4a96>::__Cr_op_arrow_const_f7497(
                                &raw const it,
                            ))
                            .second,
                        ));
                    let _shared_native_module = rt::guard(&raw mut shared_native_module);
                    if shared_native_module.__Cr_to_bool_const_8afed() {
                        core::mem::forget(_shared_native_module);
                        return shared_native_module;
                    }
                }
            }
            // If we are in single-threaded or predictable mode, we cannot wait for
            // other jobs to finish, since the current thread is the only one that
            // could make progress. We return nullptr instead, which will cause the
            // current job to compile the module again. The redundant result will be
            // de-duplicated in {UpdateNativeModuleCache}.
            if (*v8_flags.p()).predictable.to_bool() || (*v8_flags.p()).single_threaded.to_bool() {
                return shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<
                    rt::c_void,
                >());
            }
            ConditionVariable::Wait(&raw mut (*this).cache_cv_, &raw mut (*this).mutex_);
        }
    }

    pub unsafe fn GetStreamingCompilationOwnership(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) -> bool {
        if !(*v8_flags.p()).wasm_native_module_cache.to_bool() {
            return true;
        }
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it: __map_iterator<__tree_iterator_4a96> = {
            rt::temp!(t_2, CompileTimeImports);
            let mut t_3 = rt::room!(base_Vector_d161b<u8>);
            rt::temp!(t_1, NativeModuleCache_Key);
            NativeModuleCache_Key::ctor_usize(
                t_1.p(),
                prefix_hash,
                enabled_features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(t_2.p(), compile_imports);
                    t_2.live()
                },
                {
                    t_3 = base_Vector_d161b::<u8>::new();
                    &raw const t_3
                },
            );
            map_Key_20a9::lower_bound(&raw mut (*this).map_, t_1.live())
        };
        if __Cr_op_ne_T_T_c0603::<NativeModuleCache_Key, optional_weak_ptr_NativeModule, __tree_node_e851>(
            it,
            map_Key_20a9::end::<__tree_node_e851>(&raw mut (*this).map_),
        ) && (*__map_iterator::<__tree_iterator_4a96>::__Cr_op_arrow_const_f7497(&raw const it)).first.prefix_hash
            == prefix_hash
        {
            return false;
        }
        rt::local!(key, NativeModuleCache_Key);
        {
            rt::temp!(t_4, CompileTimeImports);
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(t_4.p(), compile_imports);
            NativeModuleCache_Key::ctor_usize(
                key,
                prefix_hash,
                enabled_features,
                t_4.live(),
                &base_Vector_d161b::<u8>::new(),
            );
        }
        let _key = rt::guard(key);
        map_Key_20a9::emplace_Key_ref_nullopt_t_ref(&raw mut (*this).map_, key, nullopt_.p());
        true
    }

    pub unsafe fn StreamingCompilationFailed(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) {
        if !(*v8_flags.p()).wasm_native_module_cache.to_bool() {
            return;
        }
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        rt::local!(key, NativeModuleCache_Key);
        {
            rt::temp!(t_1, CompileTimeImports);
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(t_1.p(), compile_imports);
            NativeModuleCache_Key::ctor_usize(
                key,
                prefix_hash,
                enabled_features,
                t_1.live(),
                &base_Vector_d161b::<u8>::new(),
            );
        }
        let _key = rt::guard(key);
        map_Key_20a9::__Cr_erase_Key_ref_86bda(&raw mut (*this).map_, key);
        ConditionVariable::NotifyAll(&raw mut (*this).cache_cv_);
    }

    pub unsafe fn Update(
        this: *mut Self,
        mut native_module: shared_ptr<NativeModule, *mut NativeModule>,
        error: bool,
    ) -> shared_ptr<NativeModule, *mut NativeModule> {
        let _native_module = rt::guard(&raw mut native_module);
        if !(*v8_flags.p()).wasm_native_module_cache.to_bool() {
            return shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut native_module);
        }
        let wire_bytes = NativeModule::wire_bytes(native_module.op_arrow());
        let prefix_hash = Self::PrefixHash(NativeModule::wire_bytes(native_module.op_arrow()));
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let compile_imports = NativeModule::compile_imports(native_module.op_arrow());
        let enabled_features = NativeModule::enabled_features(native_module.op_arrow());
        {
            rt::temp!(t_2, CompileTimeImports);
            let mut t_3 = rt::room!(base_Vector_d161b<u8>);
            rt::temp!(t_1, NativeModuleCache_Key);
            NativeModuleCache_Key::ctor_usize(
                t_1.p(),
                prefix_hash,
                enabled_features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(t_2.p(), compile_imports);
                    t_2.live()
                },
                {
                    t_3 = base_Vector_d161b::<u8>::new();
                    &raw const t_3
                },
            );
            map_Key_20a9::__Cr_erase_Key_ref_86bda(&raw mut (*this).map_, t_1.live());
        }
        rt::local!(key, NativeModuleCache_Key);
        {
            rt::temp!(t_4, CompileTimeImports);
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(t_4.p(), compile_imports);
            NativeModuleCache_Key::ctor_usize(key, prefix_hash, enabled_features, t_4.live(), &raw const wire_bytes);
        }
        let _key = rt::guard(key);
        let it = map_Key_20a9::find_Key_ref(&raw mut (*this).map_, key);
        if __Cr_op_ne_T_T_c0603::<NativeModuleCache_Key, optional_weak_ptr_NativeModule, __tree_node_e851>(
            it,
            map_Key_20a9::end::<__tree_node_e851>(&raw mut (*this).map_),
        ) {
            if __optional_storage_base_weak_ptr_NativeModule::__Cr_has_value_const_c7ad7(
                &raw mut (*__map_iterator::<__tree_iterator_4a96>::__Cr_op_arrow_const_f7497(&raw const it)).second
                    as *const __optional_storage_base_weak_ptr_NativeModule,
            ) {
                let mut conflicting_module =
                    weak_ptr::<NativeModule>::lock(optional_weak_ptr_NativeModule::__Cr_value_cdb01(
                        &raw mut (*__map_iterator::<__tree_iterator_4a96>::__Cr_op_arrow_const_f7497(&raw const it))
                            .second,
                    ));
                let _conflicting_module = rt::guard(&raw mut conflicting_module);
                if !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<NativeModule>(
                    conflicting_module,
                    std::ptr::null_mut::<rt::c_void>(),
                ) {
                    // This return might delete {native_module} if we were the last holder.
                    // That in turn can call {NativeModuleCache::Erase}, which takes the
                    // mutex. This is not a problem though, since the {MutexGuard} above is
                    // released before the {native_module}, per the definition order.
                    core::mem::forget(_conflicting_module);
                    return conflicting_module;
                }
            }
            map_Key_20a9::erase___map_iterator_c526(&raw mut (*this).map_, it);
        }
        if !error {
            // The key now points to the new native module's owned copy of the bytes,
            // so that it stays valid until the native module is freed and erased from
            // the map.
            map_Key_20a9::emplace_Key_ref_63d3(
                &raw mut (*this).map_,
                key,
                &mut rt::scoped(optional_weak_ptr_NativeModule::new_shared_ptr_NativeModule_ref_0(native_module)).0,
            );
        }
        ConditionVariable::NotifyAll(&raw mut (*this).cache_cv_);
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut native_module)
    }

    pub unsafe fn Erase(this: *mut Self, native_module: *mut NativeModule) {
        if !(*v8_flags.p()).wasm_native_module_cache.to_bool() {
            return;
        }
        // Happens in some tests where bytes are set directly.
        if NativeModule::wire_bytes(native_module).empty() {
            return;
        }
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let prefix_hash = Self::PrefixHash(NativeModule::wire_bytes(native_module));
        {
            rt::temp!(t_2, CompileTimeImports);
            let mut t_3 = rt::room!(base_Vector_d161b<u8>);
            rt::temp!(t_1, NativeModuleCache_Key);
            NativeModuleCache_Key::ctor_usize(
                t_1.p(),
                prefix_hash,
                NativeModule::enabled_features(native_module),
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(
                        t_2.p(),
                        NativeModule::compile_imports(native_module),
                    );
                    t_2.live()
                },
                {
                    t_3 = NativeModule::wire_bytes(native_module);
                    &raw const t_3
                },
            );
            map_Key_20a9::__Cr_erase_Key_ref_86bda(&raw mut (*this).map_, t_1.live());
        }
        ConditionVariable::NotifyAll(&raw mut (*this).cache_cv_);
    }

    /// Hash the wire bytes up to the code section header. Used as a heuristic to
    /// avoid streaming compilation of modules that are likely already in the
    /// cache. See {GetStreamingCompilationOwnership}. Assumes that the bytes have
    /// already been validated.
    pub unsafe fn PrefixHash(wire_bytes: base_Vector_d161b<u8>) -> usize {
        // Compute the hash as a combined hash of the sections up to the code section
        // header, to mirror the way streaming compilation does it.
        rt::local!(decoder, Decoder);
        Decoder::ctor_u8_ptr_u8_ptr_u32(decoder, wire_bytes.begin(), wire_bytes.end(), 0);
        let _decoder = rt::guard(decoder);
        Decoder::consume_bytes(decoder, 8, c"module header".as_ptr());
        let mut section_id = kUnknownSectionCode;
        let mut hasher = Hasher::new();
        while Decoder::ok(decoder) && Decoder::more(decoder) {
            section_id = Decoder::consume_u8(decoder, c"uint8_t".as_ptr()) as SectionCode;
            let section_size = Decoder::consume_u32v(decoder, c"section size".as_ptr());
            if section_id == kCodeSectionCode {
                Hasher::Add_u32(&raw mut hasher, section_size);
                break;
            }
            let payload_start = Decoder::pc(decoder);
            Decoder::consume_bytes(decoder, section_size, c"section payload".as_ptr());
            Hasher::AddRange_Vector_const_u8(
                &raw mut hasher,
                base_VectorOf_T_usize_249_128b5::<u8>(payload_start, section_size as usize),
            );
        }
        hasher.hash()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_CurrentGCInfo {
    /// Set of isolates that did not scan their stack yet for used WasmCode, and
    /// their scheduled foreground task.
    pub outstanding_isolates: unordered_map_Isolate_ptr_a0ef,
    /// Set of dead code. Filled with all potentially dead code on initialization.
    /// Code that is still in-use is removed by the individual isolates.
    pub dead_code: unordered_set_WasmCode_ptr,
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

impl WasmEngine_CurrentGCInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_WasmCode_ptr::__Cr_dtor_eee2f(&raw mut (*this).dead_code);
        unordered_map_Isolate_ptr_a0ef::__Cr_dtor_0fbf7(&raw mut (*this).outstanding_isolates);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, gc_sequence_index: i8) {
        (*this).outstanding_isolates = unordered_map_Isolate_ptr_a0ef::new();
        (*this).dead_code = unordered_set_WasmCode_ptr::new();
        (*this).gc_sequence_index = gc_sequence_index;
        (*this).next_gc_sequence_index = 0;
        (*this).start_time = TimeTicks::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_IsolateInfo {
    /// All native modules that are being used by this Isolate.
    pub native_modules: unordered_set_NativeModule_ptr,
    /// Scripts created for each native module in this isolate. Multiple scripts
    /// can exist if the same module is compiled with different source URLs.
    pub scripts: unordered_map_NativeModule_ptr_c2ff,
    /// Caches whether code needs to be logged on this isolate.
    pub log_codes: bool,
    pub code_to_log: unordered_map_NativeModule_ptr_b21d,
    /// The foreground task runner of the isolate (can be called from background).
    pub foreground_task_runner: shared_ptr<TaskRunner, *mut TaskRunner>,
    pub async_counters: shared_ptr<Counters, *mut Counters>,
    /// Keep new modules in debug state.
    pub keep_in_debug_state: bool,
}

impl WasmEngine_IsolateInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, log_code: bool) {
        (*this).native_modules = unordered_set_NativeModule_ptr::new();
        (*this).scripts = unordered_map_NativeModule_ptr_c2ff::new();
        (*this).log_codes = log_code;
        (*this).code_to_log = unordered_map_NativeModule_ptr_b21d::new();
        (*this).foreground_task_runner = shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_2f63b();
        (*this).async_counters =
            shared_ptr::<Counters, *mut Counters>::__Cr_new_T_d58d3(*Isolate::async_counters(isolate));
        (*this).keep_in_debug_state = false;
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        let platform = V8::GetCurrentPlatform();
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).foreground_task_runner,
            &mut rt::scoped(Platform::GetForegroundTaskRunner(platform, v8_isolate)).0,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Before destructing, the {WasmEngine} must have cleared outstanding code
        // to log.
        // We need the {~WeakScriptHandle} destructor in {scripts} to behave
        // differently depending on whether the Isolate is in the process of
        // being destroyed. That's the only situation where we would run the
        // {~IsolateInfo} destructor, and in that case, we can no longer post
        // the task that would destroy the {WeakScriptHandle}'s {GlobalHandle};
        // whereas if only individual entries of {scripts} get deleted, then
        // we can and should post such tasks.
        let mut begin_1 = unordered_map_NativeModule_ptr_c2ff::begin(&raw mut (*this).scripts);
        let end_1 = unordered_map_NativeModule_ptr_c2ff::end(&raw mut (*this).scripts);
        while !__Cr_op_eq_T_T_95895::<*mut NativeModule, vector_WeakScriptHandle>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let script_handles = __Cr_get_T_598_ee0ff::<*mut NativeModule, vector_WeakScriptHandle>(parts);
            for script_handle in rt::each(
                vector_WeakScriptHandle::begin(script_handles).__i_,
                vector_WeakScriptHandle::end(script_handles).__i_,
            ) {
                WeakScriptHandle::Clear(script_handle);
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_9a30>>::op_inc(&raw mut begin_1);
        }
        shared_ptr::<Counters, *mut Counters>::dtor(&raw mut (*this).async_counters);
        shared_ptr::<TaskRunner, *mut TaskRunner>::dtor(&raw mut (*this).foreground_task_runner);
        unordered_map_NativeModule_ptr_b21d::__Cr_dtor_72c22(&raw mut (*this).code_to_log);
        unordered_map_NativeModule_ptr_c2ff::__Cr_dtor_5dfe5(&raw mut (*this).scripts);
        unordered_set_NativeModule_ptr::__Cr_dtor_eee2f(&raw mut (*this).native_modules);
    }
}

/// Maps each NativeModule (or nullptr for wrappers) to the vector of code
/// objects that still need to be logged.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_IsolateInfo_CodeToLogPerModule {
    pub code: vector_WasmCode_ptr,
    /// Keep the NativeModule alive while code logging is outstanding (nullptr
    /// for wrapper code).
    pub native_module: shared_ptr<NativeModule, *mut NativeModule>,
}

impl WasmEngine_IsolateInfo_CodeToLogPerModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            code: vector_WasmCode_ptr::new(),
            native_module: shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_2f63b(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<NativeModule, *mut NativeModule>::dtor(&raw mut (*this).native_module);
        vector_WasmCode_ptr::__Cr_dtor_6810b(&raw mut (*this).code);
    }
}

impl WasmEngine {
    pub unsafe fn ClearWeakScriptHandle(this: *mut Self, isolate: *mut Isolate, mut location: unique_ptr_usize_ptr) {
        let _location = rt::guard(&raw mut location);
        // This function is designed for one targeted use case, which always
        // acquires a lock on {mutex_} before calling here.
        let isolate_info =
            (*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(&raw mut (*this).isolates_, &raw const isolate))
                .get();
        let mut runner =
            shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_T_d58d3((*isolate_info).foreground_task_runner);
        let _runner = rt::guard(&raw mut runner);
        TaskRunner::PostTask(
            runner.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_dc97(&mut rt::scoped(make_unique_a945(isolate, &raw mut location)).0),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e6ef.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_NativeModuleInfo {
    /// Weak pointer, to gain back a shared_ptr if needed.
    pub weak_ptr: weak_ptr<NativeModule>,
    /// Set of isolates using this NativeModule.
    pub isolates: unordered_set_Isolate_ptr,
}

impl WasmEngine_NativeModuleInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_Isolate_ptr::__Cr_dtor_eee2f(&raw mut (*this).isolates);
        weak_ptr::<NativeModule>::dtor(&raw mut (*this).weak_ptr);
    }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        Self {
            weak_ptr: weak_ptr::<NativeModule>::__Cr_new_T_c68df(&raw mut native_module),
            isolates: unordered_set_Isolate_ptr::new(),
        }
    }
}

impl WasmEngine {
    pub unsafe fn ctor(this: *mut Self) {
        TracingAccountingAllocator::ctor(
            &raw mut (*this).allocator_,
            /* isolate */ std::ptr::null_mut::<Isolate>(),
        );
        (*this).next_compilation_id_ = atomic_i32::__Cr_new_T_c444d(0);
        (*this).deopts_executed_ = atomic_i32::__Cr_new_T_c444d(0);
        TypeCanonicalizer::ctor(&raw mut (*this).type_canonicalizer_);
        WasmCallDescriptors::ctor(
            &raw mut (*this).call_descriptors_,
            &raw mut (*this).allocator_ as *mut AccountingAllocator,
        );
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).async_compile_jobs_ = unordered_map_08be::new();
        (*this).compilation_stats_ = shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::__Cr_new_2f63b();
        (*this).code_tracer_ = unique_ptr_CodeTracer::new_157();
        (*this).isolates_ = unordered_map_Isolate_ptr_ab09::new();
        (*this).native_modules_ = unordered_map_NativeModule_ptr_9eca::new();
        (*this).operations_barrier_ = make_shared_OperationsBarrier_0();
        (*this).num_isolates_with_code_logging_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).new_potentially_dead_code_size_ = 0;
        (*this).potentially_dead_code_ = unordered_set_WasmCode_ptr::new();
        (*this).num_code_gcs_triggered_ = 0;
        (*this).current_gc_info_ = unique_ptr_CurrentGCInfo::new_157();
        NativeModuleCache::ctor(&raw mut (*this).native_module_cache_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*v8_flags.p()).print_wasm_offheap_memory_size.to_bool() {
            Self::PrintCurrentMemoryConsumptionEstimate(this);
        }
        // Free all modules that were kept alive for collecting PGO. This is to avoid
        // memory leaks.
        if !(*native_modules_kept_alive_for_pgo.p()).is_null() {
            let p_1 = *native_modules_kept_alive_for_pgo.p();
            if !p_1.is_null() {
                vector_shared_ptr_NativeModule::__Cr_dtor_9a447(p_1);
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
        }
        OperationsBarrier::CancelAndWait((*this).operations_barrier_.op_arrow());
        // All code should have been deleted already, but wrappers managed by the
        // WasmImportWrapperCache are placed in {potentially_dead_code_} when they
        // are no longer referenced, and we don't want to wait for the next
        // Wasm Code GC cycle to remove them from that set.
        let mut begin_1 = unordered_set_WasmCode_ptr::__Cr_begin_aca29(&raw mut (*this).potentially_dead_code_);
        let end_1 = unordered_set_WasmCode_ptr::__Cr_end_58833(&raw mut (*this).potentially_dead_code_);
        while __Cr_op_ne_T_T_abc4b::<*mut WasmCode, *mut WasmCode>(begin_1, end_1) {
            let code = *begin_1.op_deref();
            // The actual instructions will get thrown out when the global
            // WasmImportWrapperCache's {code_allocator_} frees its memory region.
            // Here we just pacify LSan.
            if !code.is_null() {
                WasmCode::dtor(code);
                rt::operator_delete(code as *mut rt::c_void);
            }
            __hash_const_iterator_c6d5::op_inc(&raw mut begin_1);
        }
        // All AsyncCompileJobs have been canceled.
        // All Isolates have been deregistered.
        // All NativeModules did die.
        // Native module cache does not leak.
        NativeModuleCache::dtor(&raw mut (*this).native_module_cache_);
        unique_ptr_CurrentGCInfo::__Cr_dtor_47cae(&raw mut (*this).current_gc_info_);
        unordered_set_WasmCode_ptr::__Cr_dtor_eee2f(&raw mut (*this).potentially_dead_code_);
        shared_ptr::<OperationsBarrier, *mut OperationsBarrier>::dtor(&raw mut (*this).operations_barrier_);
        unordered_map_NativeModule_ptr_9eca::__Cr_dtor_40286(&raw mut (*this).native_modules_);
        unordered_map_Isolate_ptr_ab09::__Cr_dtor_d23c9(&raw mut (*this).isolates_);
        unique_ptr_CodeTracer::__Cr_dtor_0bf77(&raw mut (*this).code_tracer_);
        shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::dtor(&raw mut (*this).compilation_stats_);
        unordered_map_08be::__Cr_dtor_05d4a(&raw mut (*this).async_compile_jobs_);
        Mutex::dtor(&raw mut (*this).mutex_);
        WasmCallDescriptors::dtor(&raw mut (*this).call_descriptors_);
        TypeCanonicalizer::dtor(&raw mut (*this).type_canonicalizer_);
        TracingAccountingAllocator::dtor(&raw mut (*this).allocator_);
    }

    /// Synchronously validates the given bytes. Returns whether the bytes
    /// represent a valid encoded Wasm module.
    pub unsafe fn SyncValidate(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        bytes: base_Vector_d161b<u8>,
    ) -> bool {
        if bytes.empty() {
            return false;
        }
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::local!(result, Result__shared_ptr_WasmModule);
        DecodeWasmModule_Isolate_ptr(
            result,
            isolate,
            enabled,
            bytes,
            true,
            decoding_method::kSync,
            &raw mut unused_detected_features,
        );
        let _result = rt::guard(result);
        if Result__shared_ptr_WasmModule::failed(result) {
            return false;
        }
        rt::local!(error, WasmError);
        ValidateAndSetBuiltinImports(
            error,
            (*Result__shared_ptr_WasmModule::value_const(result)).get(),
            bytes,
            compile_imports,
            &raw mut unused_detected_features,
        );
        let _error = rt::guard(error);
        !WasmError::has_error(error)
    }

    /// Synchronously compiles the given bytes that represent an encoded Wasm
    /// module.
    pub unsafe fn SyncCompile(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        thrower: *mut ErrorThrower,
        bytes: *mut UniqueArray<u8, *const u8>,
        source_url: basic_string_view<i8, char_traits_i8>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<WasmModuleObject> {
        let compilation_id = __Cr___atomic_base_b8bb1::<i32>::fetch_add(
            &raw mut (*this).next_compilation_id_.base,
            1,
            memory_order_seq_cst,
        );
        let context_id = Isolate::GetOrRegisterRecorderContextId(
            isolate,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        );
        let mut module = shared_ptr::<WasmModule, *mut WasmModule>::__Cr_new_2f63b();
        let _module = rt::guard(&raw mut module);
        let mut detected_features = WasmDetectedFeatures::new();
        {
            // This is where sync / sync streaming compilations validate function
            // bodies. See {DecodeWasmModule} for an overview.
            rt::local!(result, Result__shared_ptr_WasmModule);
            DecodeWasmModule_Isolate_ptr(
                result,
                isolate,
                enabled_features,
                base_Vector_d161b::<u8>::base_new_T_59_857cb(UniqueArray::<u8, *const u8>::base_as_span_const_38485(
                    bytes,
                )),
                true,
                decoding_method::kSync,
                &raw mut detected_features,
            );
            let _result = rt::guard(result);
            if Result__shared_ptr_WasmModule::failed(result) {
                ErrorThrower::CompileFailed(thrower, Result__shared_ptr_WasmModule::error_const(result));
                return MaybeDirectHandle::<WasmModuleObject>::new();
            }
            shared_ptr::<WasmModule, *mut WasmModule>::__Cr_op_assign_T_9eac1(
                &raw mut module,
                Result__shared_ptr_WasmModule::value(result),
            );
            {
                rt::local!(error, WasmError);
                ValidateAndSetBuiltinImports(
                    error,
                    module.get(),
                    base_Vector_d161b::<u8>::base_new_T_59_857cb(
                        UniqueArray::<u8, *const u8>::base_as_span_const_38485(bytes),
                    ),
                    compile_imports,
                    &raw mut detected_features,
                );
                let _error = rt::guard(error);
                if WasmError::to_bool(error) {
                    ErrorThrower::CompileError(
                        thrower,
                        c"%s @+%u".as_ptr(),
                        rt::va!(string::__Cr_c_str_const_e0295(WasmError::message(error)), WasmError::offset(error)),
                    );
                    return MaybeDirectHandle::<WasmModuleObject>::new();
                }
            }
        }
        // If experimental PGO via files is enabled, load profile information now.
        let mut pgo_info = unique_ptr_ProfileInformation::new_157();
        let _pgo_info = rt::guard(&raw mut pgo_info);
        if (*v8_flags.p()).wasm_pgo_from_file.to_bool() {
            unique_ptr_ProfileInformation::op_assign_unique_ptr_ProfileInformation_ref(
                &raw mut pgo_info,
                &mut rt::scoped(LoadProfileFromFile(
                    module.get(),
                    base_Vector_d161b::<u8>::base_new_T_59_857cb(
                        UniqueArray::<u8, *const u8>::base_as_span_const_38485(bytes),
                    ),
                ))
                .0,
            );
        }
        // Transfer ownership of the WasmModule to the {Managed<WasmModule>} generated
        // in {CompileToNativeModule}.
        let mut native_module: shared_ptr<NativeModule, *mut NativeModule> = {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            CompileToNativeModule(
                isolate,
                enabled_features,
                detected_features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
                    t_1.live()
                },
                thrower,
                shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_418_96f2b(&raw mut module),
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_2.p(), bytes);
                    t_2.live()
                },
                compilation_id,
                context_id,
                pgo_info.get(),
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        if !native_module.__Cr_to_bool_const_8afed() {
            return MaybeDirectHandle::<WasmModuleObject>::new();
        }
        let script = Self::GetOrCreateScript(this, isolate, &raw const native_module, source_url);
        NativeModule::LogWasmCodes(native_module.op_arrow(), isolate, script);
        // Create the compiled module object and populate with compiled functions
        // and information needed at instantiation time. This object needs to be
        // serializable. Instantiation may occur off a deserialized version of this
        // object.
        let module_object = WasmModuleObject::New(isolate, script, maybe_map);
        // Finish the Wasm script now and make it public to the debugger.
        Debug::OnAfterCompile(Isolate::debug(isolate), script);
        MaybeDirectHandle::<WasmModuleObject>::new_T_259::<WasmModuleObject>(module_object)
    }

    /// Synchronously instantiate the given Wasm module with the given imports.
    pub unsafe fn SyncInstantiate(
        this: *mut Self,
        isolate: *mut Isolate,
        thrower: *mut ErrorThrower,
        module_object: DirectHandle<WasmModuleObject>,
        imports: MaybeDirectHandle<JSReceiver>,
        maybe_instance_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<WasmInstanceObject> {
        InstantiateToInstanceObject(isolate, thrower, module_object, imports, maybe_instance_map)
    }

    /// Begin an asynchronous instantiation of the given Wasm module.
    pub unsafe fn AsyncInstantiate(
        this: *mut Self,
        isolate: *mut Isolate,
        mut resolver: unique_ptr_InstantiationResultResolver,
        module_object: DirectHandle<WasmModuleObject>,
        imports: MaybeDirectHandle<JSReceiver>,
    ) {
        let _resolver = rt::guard(&raw mut resolver);
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, c"WebAssembly.instantiate()".as_ptr());
        let _thrower = rt::guard(thrower);
        // Instantiate a TryCatch so that caught exceptions won't propagate out.
        // They will still be set as exceptions on the isolate.
        // TODO(clemensb): Avoid TryCatch, use Execution::TryCall internally to invoke
        // start function and report thrown exception explicitly via out argument.
        rt::local!(catcher, TryCatch);
        TryCatch::ctor(catcher, isolate as *mut crate::include::v8_isolate::Isolate);
        let _catcher = rt::guard(catcher);
        TryCatch::SetVerbose(catcher, false);
        TryCatch::SetCaptureMessage(catcher, false);
        let instance_object =
            Self::SyncInstantiate(this, isolate, thrower, module_object, imports, MaybeDirectHandle::<Map>::new());
        if !instance_object.is_null() {
            let this_1 = resolver.op_arrow();
            ((**(this_1 as *const *const InstantiationResultResolver_vtable)).OnInstantiationSucceeded)(
                this_1,
                rt::same_bytes(instance_object.ToHandleChecked()),
            );
            return;
        }
        if Isolate::has_exception(isolate) {
            ErrorThrower::Reset(thrower);
            if Isolate::is_execution_terminating(isolate) {
                return;
            }
            // The JS code executed during instantiation has thrown an exception.
            // We have to move the exception to the promise chain.
            let exception = DirectHandle::<JSAny>::internal_new_T_Isolate_ptr_654e3(
                internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(
                    Isolate::exception(isolate),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            Isolate::clear_exception(isolate);
            let this_2 = resolver.op_arrow();
            ((**(this_2 as *const *const InstantiationResultResolver_vtable)).OnInstantiationFailed)(
                this_2,
                rt::same_bytes(exception),
            );
        } else {
            let this_3 = resolver.op_arrow();
            ((**(this_3 as *const *const InstantiationResultResolver_vtable)).OnInstantiationFailed)(
                this_3,
                rt::same_bytes(DirectHandle::<JSAny>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower))),
            );
        }
    }

    /// Begin an asynchronous compilation of the given bytes that represent an
    /// encoded Wasm module.
    pub unsafe fn AsyncCompile(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        mut resolver: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
        bytes: *mut UniqueArray<u8, *const u8>,
        api_method_name_for_errors: *const i8,
    ) {
        let _resolver = rt::guard(&raw mut resolver);
        let compilation_id = __Cr___atomic_base_b8bb1::<i32>::fetch_add(
            &raw mut (*this).next_compilation_id_.base,
            1,
            memory_order_seq_cst,
        );
        if FlagValues::wasm_jitless.to_bool() {
            // Asynchronous compilation disabled; fall back on synchronous compilation.
            rt::local!(thrower, ErrorThrower);
            ErrorThrower::ctor(thrower, isolate, api_method_name_for_errors);
            let _thrower = rt::guard(thrower);
            let module_object: MaybeDirectHandle<WasmModuleObject> = {
                rt::temp!(t_1, CompileTimeImports);
                rt::temp!(t_2, UniqueArray<u8, *const u8>);
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
                Self::SyncCompile(
                    this,
                    isolate,
                    enabled,
                    t_1.live(),
                    thrower,
                    {
                        UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_2.p(), bytes);
                        t_2.live()
                    },
                    basic_string_view::<i8, char_traits_i8>::new(),
                    MaybeDirectHandle::<Map>::new(),
                )
            };
            if ErrorThrower::error(thrower) {
                let this_3 = resolver.op_arrow();
                ((**(this_3 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
                    this_3,
                    rt::same_bytes(DirectHandle::<JSAny>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower))),
                );
                return;
            }
            let module = module_object.ToHandleChecked();
            let this_4 = resolver.op_arrow();
            ((**(this_4 as *const *const CompilationResultResolver_vtable)).OnCompilationSucceeded)(
                this_4,
                rt::same_bytes(module),
            );
            return;
        }
        // If the --wasm-test-streaming flag is set, we use the streaming compilation
        // path even for non-streaming compilation (e.g. {WebAssembly.compile}).
        // This allows testing the streaming pipeline (which normally depends on the
        // browser's {Response} object for the {WebAssembly.compileStreaming} API)
        // in environments like the d8 shell by manually chunking the provided bytes.
        if (*v8_flags.p()).wasm_test_streaming.to_bool() {
            let mut streaming_decoder: shared_ptr<StreamingDecoder, *mut StreamingDecoder> = {
                rt::temp!(t_5, CompileTimeImports);
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_5.p(), compile_imports);
                Self::StartStreamingCompilation(
                    this,
                    enabled,
                    t_5.live(),
                    api_method_name_for_errors,
                    shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_8c1f9(
                        &raw mut resolver,
                    ),
                )
            };
            let _streaming_decoder = rt::guard(&raw mut streaming_decoder);
            StreamingDecoder::InitializeIsolateSpecificInfo(streaming_decoder.op_arrow(), isolate);
            let rng = Isolate::random_number_generator(isolate);
            rt::local!(ranges, SmallVector_Vector_const_u8_16);
            SmallVector_Vector_const_u8_16::ctor::<{ base_kInlineSize_d7631 }>(ranges);
            let _ranges = rt::guard(ranges);
            if !UniqueArray::<u8, *const u8>::empty(bytes) {
                SmallVector_Vector_const_u8_16::push_back(
                    ranges,
                    base_Vector_d161b::<u8>::base_new_T_59_857cb(
                        UniqueArray::<u8, *const u8>::base_as_span_const_38485(bytes),
                    ),
                );
            }
            // Split into up to 16 ranges (2^4).
            for _ in 0..4i32 {
                let mut it = SmallVector_Vector_const_u8_16::begin(ranges);
                while it != SmallVector_Vector_const_u8_16::end(ranges) {
                    'next: {
                        let range = *it;
                        if range.size() < 2 || !RandomNumberGenerator::NextBool(rng) {
                            // Do not split.
                            break 'next;
                        }
                        // Choose split point within [1, range.size() - 1].
                        let split_point = 1i32
                            .wrapping_add(RandomNumberGenerator::NextInt_i32(rng, range.size().wrapping_sub(1) as i32))
                            as usize;
                        // Insert first sub-range *before* {it} and make {it} point after it.
                        it = SmallVector_Vector_const_u8_16::insert_Vector_const_u8_ptr_Vector_const_u8_ref(
                            ranges,
                            it,
                            &range.SubVector(0, split_point),
                        )
                        .add(1);
                        *it = range.SubVectorFrom(split_point);
                    }
                    it = it.add(1);
                }
            }
            for range in
                rt::values(SmallVector_Vector_const_u8_16::begin(ranges), SmallVector_Vector_const_u8_16::end(ranges))
            {
                StreamingDecoder::OnBytesReceived(streaming_decoder.op_arrow(), range);
            }
            StreamingDecoder::Finish(
                streaming_decoder.op_arrow(),
                &mut rt::scoped(__Cr_function_703b7::<
                    *const __policy_storage,
                    *mut WasmStreaming_ModuleCachingInterface,
                >::__Cr_new_5da57())
                .0,
                false,
            );
            return;
        }
        let job: *mut AsyncCompileJob = {
            rt::temp!(t_6, CompileTimeImports);
            rt::temp!(t_7, UniqueArray<u8, *const u8>);
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_6.p(), compile_imports);
            Self::CreateAsyncCompileJob(
                this,
                enabled,
                t_6.live(),
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_7.p(), bytes);
                    t_7.live()
                },
                api_method_name_for_errors,
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_8c1f9(
                    &raw mut resolver,
                ),
                compilation_id,
            )
        };
        AsyncCompileJob::InitializeIsolateSpecificInfo(job, isolate);
        AsyncCompileJob::StartAsyncDecoding(job);
    }

    pub unsafe fn StartStreamingCompilation(
        this: *mut Self,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        api_method_name: *const i8,
        mut resolver: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
    ) -> shared_ptr<StreamingDecoder, *mut StreamingDecoder> {
        let _resolver = rt::guard(&raw mut resolver);
        let compilation_id = __Cr___atomic_base_b8bb1::<i32>::fetch_add(
            &raw mut (*this).next_compilation_id_.base,
            1,
            memory_order_seq_cst,
        );
        let job: *mut AsyncCompileJob = {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
            Self::CreateAsyncCompileJob(
                this,
                enabled,
                t_1.live(),
                {
                    *t_2.p() = UniqueArray::<u8, *const u8>::base_new_b2129();
                    t_2.live()
                },
                api_method_name,
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_8c1f9(
                    &raw mut resolver,
                ),
                compilation_id,
            )
        };
        AsyncCompileJob::CreateStreamingDecoder(job)
    }

    /// Compiles the function with the given index at a specific compilation tier.
    /// Errors are stored internally in the CompilationState.
    /// This is mostly used for testing to force a function into a specific tier.
    pub unsafe fn CompileFunction(
        this: *mut Self,
        native_module: *mut NativeModule,
        function_index: u32,
        tier: ExecutionTier,
    ) {
        // Note we assume that "one-off" compilations can discard detected features.
        let mut detected = WasmDetectedFeatures::new();
        WasmCompilationUnit::CompileWasmFunction(
            native_module,
            &raw mut detected,
            vector_WasmFunction::op_index_const(
                &raw const (*NativeModule::module(native_module)).functions,
                function_index as usize,
            ),
            tier,
        );
    }

    pub unsafe fn EnterDebuggingForIsolate(this: *mut Self, isolate: *mut Isolate) {
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        let mut native_modules = vector_shared_ptr_NativeModule::new();
        let _native_modules = rt::guard(&raw mut native_modules);
        // {mutex_} gets taken both here and in {RemoveCompiledCode} in
        // {AddPotentiallyDeadCode}. Therefore {RemoveCompiledCode} has to be
        // called outside the lock.
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let isolate_info = (*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*this).isolates_,
                &raw const isolate,
            ))
            .get();
            if (*isolate_info).keep_in_debug_state {
                return;
            }
            (*isolate_info).keep_in_debug_state = true;
            let mut begin_1 = unordered_set_NativeModule_ptr::__Cr_begin_aca29(&raw mut (*isolate_info).native_modules);
            let end_1 = unordered_set_NativeModule_ptr::__Cr_end_58833(&raw mut (*isolate_info).native_modules);
            while __Cr_op_ne_T_T_abc4b::<*mut NativeModule, *mut NativeModule>(begin_1, end_1) {
                let native_module = *begin_1.op_deref();
                {
                    let mut shared_ptr = weak_ptr::<NativeModule>::lock(
                        &raw const (*(*unordered_map_NativeModule_ptr_9eca::__Cr_op_index_T_adba9(
                            &raw mut (*this).native_modules_,
                            &raw const native_module,
                        ))
                        .op_arrow())
                        .weak_ptr,
                    );
                    let _shared_ptr = rt::guard(&raw mut shared_ptr);
                    if shared_ptr.__Cr_to_bool_const_8afed() {
                        vector_shared_ptr_NativeModule::__Cr_emplace_back_T_1091_0c095(
                            &raw mut native_modules,
                            &raw mut shared_ptr,
                        );
                    }
                }
                NativeModule::SetDebugState(native_module, kDebugging);
                __hash_const_iterator_a11d::op_inc(&raw mut begin_1);
            }
        }
        rt::local!(ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(ref_scope);
        let _ref_scope = rt::guard(ref_scope);
        for native_module in rt::each(
            vector_shared_ptr_NativeModule::begin(&raw mut native_modules).__i_,
            vector_shared_ptr_NativeModule::end(&raw mut native_modules).__i_,
        ) {
            NativeModule::RemoveCompiledCode(
                (*native_module).op_arrow(),
                native_module_remove_filter::kRemoveNonDebugCode,
            );
        }
    }

    pub unsafe fn LeaveDebuggingForIsolate(this: *mut Self, isolate: *mut Isolate) {
        // Only trigger recompilation after releasing the mutex, otherwise we risk
        // deadlocks because of lock inversion. The bool tells whether the module
        // needs recompilation for tier up.
        let mut native_modules = vector_98fb::new();
        let _native_modules = rt::guard(&raw mut native_modules);
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*this).isolates_,
                &raw const isolate,
            ))
            .op_arrow())
            .keep_in_debug_state = false;
            let can_remove_debug_code = WasmEngine_LeaveDebuggingForIsolate_Lambda { this_: this };
            let range_1 = &raw mut (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*this).isolates_,
                &raw const isolate,
            ))
            .op_arrow())
            .native_modules;
            let mut begin_1 = unordered_set_NativeModule_ptr::__Cr_begin_aca29(range_1);
            let end_1 = unordered_set_NativeModule_ptr::__Cr_end_58833(range_1);
            while __Cr_op_ne_T_T_abc4b::<*mut NativeModule, *mut NativeModule>(begin_1, end_1) {
                'next: {
                    let native_module = *begin_1.op_deref();
                    let mut shared_ptr = weak_ptr::<NativeModule>::lock(
                        &raw const (*(*unordered_map_NativeModule_ptr_9eca::__Cr_op_index_T_adba9(
                            &raw mut (*this).native_modules_,
                            &raw const native_module,
                        ))
                        .op_arrow())
                        .weak_ptr,
                    );
                    let _shared_ptr = rt::guard(&raw mut shared_ptr);
                    if !shared_ptr.__Cr_to_bool_const_8afed() {
                        // The module is not used any more.
                        break 'next;
                    }
                    if !NativeModule::IsInDebugState(native_module) {
                        break 'next;
                    }
                    // Only start tier-up if no other isolate needs this module in tiered
                    // down state.
                    let mut remove_debug_code = WasmEngine_LeaveDebuggingForIsolate_Lambda::call(
                        &raw const can_remove_debug_code,
                        native_module,
                    );
                    if remove_debug_code {
                        NativeModule::SetDebugState(native_module, kNotDebugging);
                    }
                    vector_98fb::emplace_back_shared_ptr_NativeModule_bool_ref(
                        &raw mut native_modules,
                        &raw mut shared_ptr,
                        &raw mut remove_debug_code,
                    );
                }
                __hash_const_iterator_a11d::op_inc(&raw mut begin_1);
            }
        }
        for entry in
            rt::each(vector_98fb::begin(&raw mut native_modules).__i_, vector_98fb::end(&raw mut native_modules).__i_)
        {
            let native_module = &raw mut (*entry).first;
            let mut remove_debug_code = (*entry).second;
            // Remove all breakpoints set by this isolate.
            if NativeModule::HasDebugInfo((*native_module).op_arrow()) {
                DebugInfo::RemoveIsolate(NativeModule::GetDebugInfo((*native_module).op_arrow()), isolate);
            }
            if remove_debug_code {
                rt::local!(ref_scope, WasmCodeRefScope);
                WasmCodeRefScope::ctor(ref_scope);
                let _ref_scope = rt::guard(ref_scope);
                NativeModule::RemoveCompiledCode(
                    (*native_module).op_arrow(),
                    native_module_remove_filter::kRemoveDebugCode,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_LeaveDebuggingForIsolate_Lambda {
    pub this_: *mut WasmEngine,
}

impl WasmEngine_LeaveDebuggingForIsolate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, native_module: *mut NativeModule) -> bool {
        let range_1 = &raw mut (*(*unordered_map_NativeModule_ptr_9eca::__Cr_op_index_T_adba9(
            &raw mut (*(*this).this_).native_modules_,
            &raw const native_module,
        ))
        .op_arrow())
        .isolates;
        let mut begin_1 = unordered_set_Isolate_ptr::__Cr_begin_aca29(range_1);
        let end_1 = unordered_set_Isolate_ptr::__Cr_end_58833(range_1);
        while __Cr_op_ne_T_T_abc4b::<*mut Isolate, *mut Isolate>(begin_1, end_1) {
            let isolate = *begin_1.op_deref();
            if (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*(*this).this_).isolates_,
                &raw const isolate,
            ))
            .op_arrow())
            .keep_in_debug_state
            {
                return false;
            }
            __hash_const_iterator_b415::op_inc(&raw mut begin_1);
        }
        true
    }
}

pub unsafe fn CreateWasmScript(
    isolate: *mut Isolate,
    mut native_module: shared_ptr<NativeModule, *mut NativeModule>,
    source_url: basic_string_view<i8, char_traits_i8>,
) -> DirectHandle<Script> {
    let _native_module = rt::guard(&raw mut native_module);
    let wire_bytes = NativeModule::wire_bytes(native_module.op_arrow());
    // The source URL of the script is
    // - the original source URL if available (from the streaming API),
    // - wasm://wasm/<module name>-<hash> if a module name has been set, or
    // - wasm://wasm/<hash> otherwise.
    let module = NativeModule::module(native_module.op_arrow());
    let mut url_str: DirectHandle<String_>;
    if !source_url.empty() {
        url_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
            Factory::NewStringFromUtf8(Isolate::factory(isolate), source_url, allocation_type::kOld).ToHandleChecked(),
        );
    } else {
        // Limit the printed hash to 8 characters.
        let hash = GetWireBytesHash(wire_bytes) as u32;
        rt::local!(buffer, __Cr_array_b7f31<i8, 32>);
        if (*module).name.is_empty() {
            // Build the URL in the form "wasm://wasm/<hash>".
            let url_len = SNPrintF(
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<32>(buffer),
                c"wasm://wasm/%08x".as_ptr(),
                rt::va!(hash),
            );
            url_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
                Factory::NewStringFromUtf8(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, char_traits_i8>::new_T(
                        __Cr_array_b7f31::<i8, 32>::data(buffer),
                        url_len as usize,
                    ),
                    allocation_type::kOld,
                )
                .ToHandleChecked(),
            );
        } else {
            // Build the URL in the form "wasm://wasm/<module name>-<hash>".
            let hash_len = SNPrintF(
                __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<32>(buffer),
                c"-%08x".as_ptr(),
                rt::va!(hash),
            );
            let prefix = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewStringFromStaticChars::<13>(
                Isolate::factory(isolate),
                c"wasm://wasm/".as_ptr() as *const [i8; 13],
                allocation_type::kYoung,
            ));
            let module_name = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
                isolate,
                wire_bytes,
                (*module).name,
                kNoInternalize,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
            let hash_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
                Factory::NewStringFromUtf8(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, char_traits_i8>::new_T(
                        __Cr_array_b7f31::<i8, 32>::data(buffer),
                        hash_len as usize,
                    ),
                    allocation_type::kYoung,
                )
                .ToHandleChecked(),
            );
            // Concatenate the three parts.
            url_str = FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, prefix, module_name, allocation_type::kYoung).ToHandleChecked();
            url_str = FactoryBase::<Factory>::internal_NewConsString_DirectHandle_DirectHandle_String__DirectHandle_String__Alloc_b479e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, url_str, hash_str, allocation_type::kYoung).ToHandleChecked();
        }
    }
    let mut source_map_url = DirectHandle::<PrimitiveHeapObject>::internal_new_T_674_84c5b::<Undefined>(
        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    if (*__Cr_array_b7f31::<WasmDebugSymbols, 3>::op_index_const(
        &raw const (*module).debug_symbols,
        WasmDebugSymbols::SourceMap as usize,
    ))
    .type_
        != WasmDebugSymbols::None_
    {
        let source_map_symbols = *__Cr_array_b7f31::<WasmDebugSymbols, 3>::op_index_const(
            &raw const (*module).debug_symbols,
            WasmDebugSymbols::SourceMap as usize,
        );
        let external_url =
            ModuleWireBytes::GetNameOrNull(&ModuleWireBytes::new(wire_bytes), source_map_symbols.external_url);
        let src_map_str = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Factory::NewStringFromUtf8(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::new_T(external_url.data(), external_url.size()),
            allocation_type::kOld,
        ));
        source_map_url = DirectHandle::<PrimitiveHeapObject>::new_T_669::<String_>(src_map_str.ToHandleChecked());
    }
    // Use the given shared {NativeModule}, but increase its reference count by
    // allocating a new {CppGCManaged<T>} that the {Script} references.
    let code_size_estimate = NativeModule::committed_code_space(native_module.op_arrow());
    let memory_estimate = code_size_estimate.wrapping_add(WasmCodeManager::EstimateNativeModuleMetaDataSize(module));
    let managed_native_module = DirectHandle::<CppGCManaged<NativeModule>>::internal_new_T_674_f08ef(
        CppGCManaged::<NativeModule>::Create_shared_ptr_NativeModule(
            isolate,
            memory_estimate,
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut native_module),
            allocation_type::kYoung,
        ),
    );
    let script = DirectHandle::<Script>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewScript_DirectHandle_Union_String__Undefined_ScriptEven_db99e(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle_Union_String__Undefined::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            script_event_type::kCreate,
        ),
    );
    let raw_script = script.internal_op_deref_const_6bcd5();
    Script::set_compilation_state(raw_script.op_arrow(), script_compilation_state::kCompiled);
    Script::set_name(
        raw_script.op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(url_str.internal_op_deref_const_6bcd5().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Script::set_type(raw_script.op_arrow(), script_type::kWasm);
    Script::set_source_mapping_url(
        raw_script.op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(source_map_url.internal_op_deref_const_6bcd5().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Script::set_line_ends(
        raw_script.op_arrow(),
        Tagged_Union_Smi_FixedArray::internal_new_T_674_d916f::<FixedArray>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
        ),
        SKIP_WRITE_BARRIER,
    );
    Script::set_wasm_managed_native_module(
        raw_script.op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(managed_native_module.internal_op_deref_const_6bcd5().base.base),
        UPDATE_WRITE_BARRIER,
    );
    Script::set_wasm_breakpoint_infos(
        raw_script.op_arrow(),
        internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array(),
        ),
        SKIP_WRITE_BARRIER,
    );
    Script::set_wasm_weak_instance_list(
        raw_script.op_arrow(),
        internal_Tagged_c3d49::<WeakArrayList, Tagged_HeapObject>::internal_new_T_768_ad19d::<WeakArrayList>(
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_weak_array_list(),
        ),
        SKIP_WRITE_BARRIER,
    );
    // For correct exception handling (in particular, the onunhandledrejection
    // callback), we must set the origin options from the nearest calling JS
    // frame.
    // Considering all Wasm modules as shared across origins isn't a privacy
    // issue, because in order to instantiate and use them, a site needs to
    // already have access to their wire bytes anyway.
    Script::set_origin_options(
        raw_script.op_arrow(),
        ScriptOriginOptions::new_bool(
            CreateWasmScript_kIsSharedCrossOrigin,
            CreateWasmScript_kIsOpaque,
            CreateWasmScript_kIsWasm,
            CreateWasmScript_kIsModule,
        ),
    );
    script
}

/// For correct exception handling (in particular, the onunhandledrejection
/// callback), we must set the origin options from the nearest calling JS
/// frame.
/// Considering all Wasm modules as shared across origins isn't a privacy
/// issue, because in order to instantiate and use them, a site needs to
/// already have access to their wire bytes anyway.
pub const CreateWasmScript_kIsSharedCrossOrigin: bool = true;

pub const CreateWasmScript_kIsOpaque: bool = false;

pub const CreateWasmScript_kIsWasm: bool = true;

pub const CreateWasmScript_kIsModule: bool = false;

impl WasmEngine {
    /// Imports the shared part of a module from a different Context/Isolate,
    /// recreating a full module object in the given Isolate.
    pub unsafe fn ImportNativeModule(
        this: *mut Self,
        isolate: *mut Isolate,
        mut shared_native_module: shared_ptr<NativeModule, *mut NativeModule>,
        source_url: basic_string_view<i8, char_traits_i8>,
    ) -> DirectHandle<WasmModuleObject> {
        let _shared_native_module = rt::guard(&raw mut shared_native_module);
        let native_module = shared_native_module.get();
        ModuleWireBytes::new(NativeModule::wire_bytes(native_module));
        let script = Self::GetOrCreateScript(this, isolate, &raw const shared_native_module, source_url);
        NativeModule::LogWasmCodes(native_module, isolate, script);
        let module_object = WasmModuleObject::New(isolate, script, MaybeDirectHandle::<Map>::new());
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let isolate_info =
                (*unordered_map_Isolate_ptr_ab09::__Cr_find_T_ce133(&raw mut (*this).isolates_, &raw const isolate)
                    .op_arrow())
                .second
                .get();
            unordered_set_NativeModule_ptr::__Cr_insert_T_f4005(
                &raw mut (*isolate_info).native_modules,
                &raw const native_module,
            );
            unordered_set_Isolate_ptr::__Cr_insert_T_f4005(
                &raw mut (*(*unordered_map_NativeModule_ptr_9eca::__Cr_op_index_T_adba9(
                    &raw mut (*this).native_modules_,
                    &raw const native_module,
                ))
                .op_arrow())
                .isolates,
                &raw const isolate,
            );
            if (*isolate_info).log_codes {
                NativeModule::EnableCodeLogging(native_module);
            }
        }
        // Finish the Wasm script now and make it public to the debugger.
        Debug::OnAfterCompile(Isolate::debug(isolate), script);
        module_object
    }

    /// Flushes all Liftoff code in all NativeModules.
    pub unsafe fn FlushLiftoffCode(this: *mut Self) {
        // Keep the NativeModules alive until after the destructor of the
        // `WasmCodeRefScope`, which still needs to access the code and the
        // NativeModule.
        let mut native_modules = vector_shared_ptr_NativeModule::new();
        let _native_modules = rt::guard(&raw mut native_modules);
        rt::local!(ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(ref_scope);
        let _ref_scope = rt::guard(ref_scope);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut begin_1 = unordered_map_NativeModule_ptr_9eca::begin(&raw mut (*this).native_modules_);
        let end_1 = unordered_map_NativeModule_ptr_9eca::end(&raw mut (*this).native_modules_);
        while !__Cr_op_eq_T_T_95895::<*mut NativeModule, unique_ptr_NativeModuleInfo>(begin_1, end_1) {
            'next: {
                let parts = begin_1.op_deref();
                let native_module = __Cr_get_T_598_adfe9::<*mut NativeModule, unique_ptr_NativeModuleInfo>(parts);
                let info = __Cr_get_T_598_ee0ff::<*mut NativeModule, unique_ptr_NativeModuleInfo>(parts);
                let mut shared = weak_ptr::<NativeModule>::lock(&raw const (*(*info).op_arrow()).weak_ptr);
                let _shared = rt::guard(&raw mut shared);
                if !shared.__Cr_to_bool_const_8afed() {
                    // The NativeModule is dying anyway.
                    break 'next;
                }
                NativeModule::RemoveCompiledCode(*native_module, native_module_remove_filter::kRemoveLiftoffCode);
                vector_shared_ptr_NativeModule::__Cr_emplace_back_T_1091_0c095(
                    &raw mut native_modules,
                    &raw mut shared,
                );
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_c5af>>::op_inc(&raw mut begin_1);
        }
    }

    /// Returns the code size of all Liftoff compiled functions in all modules.
    pub unsafe fn GetLiftoffCodeSizeForTesting(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut codesize_liftoff: usize = 0;
        let mut begin_1 = unordered_map_NativeModule_ptr_9eca::begin(&raw mut (*this).native_modules_);
        let end_1 = unordered_map_NativeModule_ptr_9eca::end(&raw mut (*this).native_modules_);
        while !__Cr_op_eq_T_T_95895::<*mut NativeModule, unique_ptr_NativeModuleInfo>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let native_module = __Cr_get_T_598_adfe9::<*mut NativeModule, unique_ptr_NativeModuleInfo>(parts);
            codesize_liftoff =
                codesize_liftoff.wrapping_add(NativeModule::SumLiftoffCodeSizeForTesting(*native_module));
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_c5af>>::op_inc(&raw mut begin_1);
        }
        codesize_liftoff
    }

    /// Compilation statistics for TurboFan compilations. Returns a shared_ptr
    /// so that background compilation jobs can hold on to it while the main thread
    /// shuts down.
    pub unsafe fn GetOrCreateTurboStatistics(
        this: *mut Self,
    ) -> shared_ptr<CompilationStatistics, *mut CompilationStatistics> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if __Cr_op_eq_T_mutrtcvoid_1005_5d793::<CompilationStatistics>(
            (*this).compilation_stats_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let p_1 = Malloced::op_new(size_of::<CompilationStatistics>()) as *mut CompilationStatistics;
            *p_1 = rt::zeroed!(CompilationStatistics);
            CompilationStatistics::ctor(p_1);
            shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::reset_CompilationStatistics_0(
                &raw mut (*this).compilation_stats_,
                p_1,
            );
        }
        shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::__Cr_new_T_d58d3((*this).compilation_stats_)
    }

    /// Prints the gathered compilation statistics, then resets them.
    pub unsafe fn DumpAndResetTurboStatistics(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<CompilationStatistics>(
            (*this).compilation_stats_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            rt::local!(os, StdoutStream);
            StdoutStream::ctor(os);
            let _os = rt::guard(os);
            ostream::__Cr_op_shl_fn_54236(
                op_shl(
                    os as *mut ostream,
                    &AsPrintableStatistics {
                        compiler: c"Turbofan Wasm".as_ptr(),
                        s: (*this).compilation_stats_.op_deref(),
                        machine_output: false,
                    },
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        shared_ptr::<CompilationStatistics, *mut CompilationStatistics>::reset(&raw mut (*this).compilation_stats_);
    }

    /// Used to redirect tracing output from {stdout} to a file.
    pub unsafe fn GetCodeTracer(this: *mut Self) -> *mut CodeTracer {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if op_eq::<CodeTracer, __Cr_default_delete_b7b17<CodeTracer>>(
            (*this).code_tracer_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            let p_1 = Malloced::op_new(size_of::<CodeTracer>()) as *mut CodeTracer;
            CodeTracer::ctor(p_1, -1);
            unique_ptr_CodeTracer::reset_CodeTracer_ptr(&raw mut (*this).code_tracer_, p_1);
        }
        (*this).code_tracer_.get()
    }

    pub unsafe fn CreateAsyncCompileJob(
        this: *mut Self,
        enabled: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        bytes: *mut UniqueArray<u8, *const u8>,
        api_method_name: *const i8,
        mut resolver: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
        compilation_id: i32,
    ) -> *mut AsyncCompileJob {
        let _resolver = rt::guard(&raw mut resolver);
        let job: *mut AsyncCompileJob = {
            rt::temp!(t_2, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8, *const u8>);
            let p_1 = rt::operator_new(size_of::<AsyncCompileJob>()) as *mut AsyncCompileJob;
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_2.p(), compile_imports);
            AsyncCompileJob::ctor(
                p_1,
                enabled,
                t_2.live(),
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_3.p(), bytes);
                    t_3.live()
                },
                api_method_name,
                shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_8c1f9(
                    &raw mut resolver,
                ),
                compilation_id,
            );
            p_1
        };
        // Pass ownership to the unique_ptr in {async_compile_jobs_}.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        {
            rt::temp!(t_5, unique_ptr_AsyncCompileJob);
            *t_5.p() = unique_ptr_AsyncCompileJob::new_165(job);
            let a_4 = t_5.live();
            unique_ptr_AsyncCompileJob::op_assign_unique_ptr_AsyncCompileJob_ref(
                unordered_map_08be::__Cr_op_index_T_adba9(&raw mut (*this).async_compile_jobs_, &raw const job),
                a_4,
            );
        }
        job
    }

    /// Remove {job} from the list of active compile jobs.
    pub unsafe fn RemoveCompileJob(this: *mut Self, job: *mut AsyncCompileJob) -> unique_ptr_AsyncCompileJob {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let item = unordered_map_08be::__Cr_find_T_ce133(&raw mut (*this).async_compile_jobs_, &raw const job);
        // TODO(https://crbug.com/466449860): Demote to DCHECK once issue is fixed.
        let _cmp = CmpNEImpl_164c(unordered_map_08be::end(&raw mut (*this).async_compile_jobs_), item);
        rt::check!(_cmp, V8_Fatal, c"async_compile_jobs_.end() != item");
        let mut result = unique_ptr_AsyncCompileJob::new(&raw mut (*item.op_arrow()).second);
        let _result = rt::guard(&raw mut result);
        unordered_map_08be::__Cr_erase_T_d10a5(&raw mut (*this).async_compile_jobs_, item);
        core::mem::forget(_result);
        result
    }

    /// Returns true if at least one AsyncCompileJob that belongs to the given
    /// Isolate is currently running.
    pub unsafe fn HasRunningCompileJob(this: *mut Self, isolate: *mut Isolate) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut begin_1 = unordered_map_08be::begin(&raw mut (*this).async_compile_jobs_);
        let end_1 = unordered_map_08be::end(&raw mut (*this).async_compile_jobs_);
        while !__Cr_op_eq_T_T_95895::<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>(begin_1, end_1) {
            let entry = begin_1.op_deref();
            if AsyncCompileJob::isolate((*entry).first) == isolate {
                return true;
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_5af7>>::op_inc(&raw mut begin_1);
        }
        false
    }

    /// Deletes all AsyncCompileJobs that belong to the given context. All
    /// compilation is aborted, no more callbacks will be triggered. This is used
    /// when a context is disposed, e.g. because of browser navigation.
    pub unsafe fn DeleteCompileJobsOnContext(this: *mut Self, context: DirectHandle<Context>) {
        // Under the mutex get all jobs to delete. Then delete them without holding
        // the mutex, such that deletion can reenter the WasmEngine.
        let mut jobs_to_delete = vector_unique_ptr_AsyncCompileJob::new();
        let _jobs_to_delete = rt::guard(&raw mut jobs_to_delete);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let mut it = unordered_map_08be::begin(&raw mut (*this).async_compile_jobs_);
            while !__Cr_op_eq_T_T_95895::<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>(
                it,
                unordered_map_08be::end(&raw mut (*this).async_compile_jobs_),
            ) {
                let mut job_context = DirectHandle::<NativeContext>::new();
                if AsyncCompileJob::context((*it.op_arrow()).first)
                    .internal_ToHandle_T_const_282_87837(&raw mut job_context)
                    && job_context.is_identical_to_711::<Context>(context)
                {
                    // Check that jobs are only cancelled from the isolate's main thread
                    // (see https://crbug.com/466449860).
                    let _cmp = base_CmpEQImpl_T_T_424_ff5e1::<Isolate>(
                        Isolate::Current(),
                        AsyncCompileJob::isolate((*it.op_arrow()).first),
                    );
                    rt::check!(_cmp, V8_Fatal, c"Isolate::Current() == it->first->isolate()");
                    vector_unique_ptr_AsyncCompileJob::__Cr_push_back_T_73067(
                        &raw mut jobs_to_delete,
                        &raw mut (*it.op_arrow()).second,
                    );
                    it = unordered_map_08be::__Cr_erase_T_d10a5(&raw mut (*this).async_compile_jobs_, it);
                } else {
                    __hash_map_iterator::<__hash_iterator<*mut __hash_node_5af7>>::op_inc(&raw mut it);
                }
            }
        }
        for job in rt::each(
            vector_unique_ptr_AsyncCompileJob::begin(&raw mut jobs_to_delete).__i_,
            vector_unique_ptr_AsyncCompileJob::end(&raw mut jobs_to_delete).__i_,
        ) {
            AsyncCompileJob::PrepareForRemoval((*job).op_arrow());
        }
    }

    /// Deletes all AsyncCompileJobs that belong to the given Isolate. All
    /// compilation is aborted, no more callbacks will be triggered. This is used
    /// for tearing down an isolate, or to clean it up to be reused.
    pub unsafe fn DeleteCompileJobsOnIsolate(this: *mut Self, isolate: *mut Isolate) {
        // Check that jobs are only cancelled from the isolate's main thread
        // (see https://crbug.com/466449860).
        let _cmp = base_CmpEQImpl_T_T_424_ff5e1::<Isolate>(Isolate::Current(), isolate);
        rt::check!(_cmp, V8_Fatal, c"Isolate::Current() == isolate");
        // Under the mutex get all jobs to delete. Then delete them without holding
        // the mutex, such that deletion can reenter the WasmEngine.
        let mut jobs_to_delete = vector_unique_ptr_AsyncCompileJob::new();
        let _jobs_to_delete = rt::guard(&raw mut jobs_to_delete);
        let mut modules_in_isolate = vector_weak_ptr_NativeModule::new();
        let _modules_in_isolate = rt::guard(&raw mut modules_in_isolate);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let mut it = unordered_map_08be::begin(&raw mut (*this).async_compile_jobs_);
            while !__Cr_op_eq_T_T_95895::<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob>(
                it,
                unordered_map_08be::end(&raw mut (*this).async_compile_jobs_),
            ) {
                if AsyncCompileJob::isolate((*it.op_arrow()).first) == isolate {
                    vector_unique_ptr_AsyncCompileJob::__Cr_push_back_T_73067(
                        &raw mut jobs_to_delete,
                        &raw mut (*it.op_arrow()).second,
                    );
                    it = unordered_map_08be::__Cr_erase_T_d10a5(&raw mut (*this).async_compile_jobs_, it);
                } else {
                    __hash_map_iterator::<__hash_iterator<*mut __hash_node_5af7>>::op_inc(&raw mut it);
                }
            }
            let isolate_info = (*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*this).isolates_,
                &raw const isolate,
            ))
            .get();
            let mut begin_1 = unordered_set_NativeModule_ptr::__Cr_begin_aca29(&raw mut (*isolate_info).native_modules);
            let end_1 = unordered_set_NativeModule_ptr::__Cr_end_58833(&raw mut (*isolate_info).native_modules);
            while __Cr_op_ne_T_T_abc4b::<*mut NativeModule, *mut NativeModule>(begin_1, end_1) {
                let native_module = *begin_1.op_deref();
                vector_weak_ptr_NativeModule::emplace_back_weak_ptr_NativeModule_ref(
                    &raw mut modules_in_isolate,
                    &raw mut (*(*unordered_map_NativeModule_ptr_9eca::__Cr_op_index_T_adba9(
                        &raw mut (*this).native_modules_,
                        &raw const native_module,
                    ))
                    .op_arrow())
                    .weak_ptr,
                );
                __hash_const_iterator_a11d::op_inc(&raw mut begin_1);
            }
        }
        for job in rt::each(
            vector_unique_ptr_AsyncCompileJob::begin(&raw mut jobs_to_delete).__i_,
            vector_unique_ptr_AsyncCompileJob::end(&raw mut jobs_to_delete).__i_,
        ) {
            AsyncCompileJob::PrepareForRemoval((*job).op_arrow());
        }
        // All modules that have not finished initial compilation yet cannot be
        // shared with other isolates. Hence we cancel their compilation. In
        // particular, this will cancel wrapper compilation which is bound to this
        // isolate (this would be a UAF otherwise).
        for weak_module in rt::each(
            vector_weak_ptr_NativeModule::begin(&raw mut modules_in_isolate).__i_,
            vector_weak_ptr_NativeModule::end(&raw mut modules_in_isolate).__i_,
        ) {
            {
                let mut shared_module = weak_ptr::<NativeModule>::lock(weak_module);
                let _shared_module = rt::guard(&raw mut shared_module);
                if shared_module.__Cr_to_bool_const_8afed() {
                    CompilationState::CancelInitialCompilation(NativeModule::compilation_state(
                        shared_module.op_arrow(),
                    ));
                }
            }
        }
    }

    /// Manage the set of Isolates that use this WasmEngine.
    pub unsafe fn AddIsolate(this: *mut Self, mut isolate: *mut Isolate) {
        let log_code = WasmCode::ShouldBeLogged(isolate);
        // Create the IsolateInfo.
        {
            // Create the IsolateInfo outside the mutex to reduce the size of the
            // critical section and to avoid lock-order-inversion issues.
            let mut isolate_info = make_unique_IsolateInfo_0(isolate, log_code);
            let _isolate_info = rt::guard(&raw mut isolate_info);
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            unordered_map_Isolate_ptr_ab09::__Cr_emplace_T_T_1090_7eeb5::<*mut Isolate>(
                &raw mut (*this).isolates_,
                &raw mut isolate,
                &raw mut isolate_info,
            );
            if log_code {
                __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                    &raw mut (*this).num_isolates_with_code_logging_.base,
                    1,
                    memory_order_relaxed,
                );
            }
        }
        // Record memory protection key support.
        let has_mpk = WasmCodeManager::HasMemoryProtectionKeySupport();
        Histogram::AddSample(
            Counters::wasm_memory_protection_keys_support(Isolate::counters(isolate)),
            if has_mpk { 1 } else { 0 },
        );
        let has_avx2 = CpuFeatures::IsSupported(AVX) && CpuFeatures::IsSupported(AVX2);
        Histogram::AddSample(Counters::wasm_avx2_support(Isolate::counters(isolate)), if has_avx2 { 1 } else { 0 });
        if log_code {
            // Log existing wrappers (which are shared across isolates).
            WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::LogForIsolate(
                GetWasmImportWrapperCache() as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
                isolate,
            );
            WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>::LogForIsolate(
                GetWasmStackEntryWrapperCache()
                    as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>,
                isolate,
            );
        }
        // Install sampling GC callback.
        // TODO(v8:7424): For now we sample module sizes in a GC callback. This will
        // bias samples towards apps with high memory pressure. We should switch to
        // using sampling based on regular intervals independent of the GC.
        let callback = WasmEngine_AddIsolate_Lambda { _empty: 0 };
        Heap::AddGCEpilogueCallback(
            Isolate::heap(isolate),
            WasmEngine_AddIsolate_Lambda::to_fn(&raw const callback),
            kGCTypeMarkSweepCompact,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_AddIsolate_Lambda {
    pub _empty: u8,
}

impl WasmEngine_AddIsolate_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        v8_isolate: *mut crate::include::v8_isolate::Isolate,
        type_: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        Self::call(std::ptr::null::<Self>(), v8_isolate, type_, flags, data);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, GCType, GCCallbackFlags, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        v8_isolate: *mut crate::include::v8_isolate::Isolate,
        type_: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        let isolate = v8_isolate as *mut Isolate;
        let counters = Isolate::counters(isolate);
        let engine = GetWasmEngine();
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*engine).mutex_));
            let range_1 = &raw mut (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*engine).isolates_,
                &raw const isolate,
            ))
            .op_arrow())
            .native_modules;
            let mut begin_1 = unordered_set_NativeModule_ptr::__Cr_begin_aca29(range_1);
            let end_1 = unordered_set_NativeModule_ptr::__Cr_end_58833(range_1);
            while __Cr_op_ne_T_T_abc4b::<*mut NativeModule, *mut NativeModule>(begin_1, end_1) {
                let native_module = *begin_1.op_deref();
                NativeModule::SampleCodeSize(native_module, counters);
                __hash_const_iterator_a11d::op_inc(&raw mut begin_1);
            }
        }
        // Also sample overall metadata size (this includes the metadata size of
        // individual NativeModules; we are summing that up twice, which could be
        // improved performance-wise).
        // The engine-wide metadata also includes global storage e.g. for the type
        // canonicalizer.
        let metadata_histogram = Counters::wasm_engine_metadata_size_kb(counters);
        if Histogram::Enabled(metadata_histogram) {
            let engine_meta_data = WasmEngine::EstimateCurrentMemoryConsumption(engine);
            Histogram::AddSample(metadata_histogram, (engine_meta_data / KB as usize) as i32);
        }
    }
}

impl WasmEngine {
    pub unsafe fn RemoveIsolate(this: *mut Self, isolate: *mut Isolate) {
        // Keep a WasmCodeRefScope which dies after the {mutex_} is released, to avoid
        // deadlock when code actually dies, as that requires taking the {mutex_}.
        // Also, keep the NativeModules themselves alive. The isolate is shutting
        // down, so the heap will not do that any more.
        rt::local!(native_modules_with_code_to_log, set_shared_ptr_NativeModule);
        set_shared_ptr_NativeModule::ctor(native_modules_with_code_to_log);
        let _native_modules_with_code_to_log = rt::guard(native_modules_with_code_to_log);
        rt::local!(code_ref_scope_for_dead_code, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope_for_dead_code);
        let _code_ref_scope_for_dead_code = rt::guard(code_ref_scope_for_dead_code);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Lookup the IsolateInfo; do not remove it yet (that happens below).
        let isolates_it =
            unordered_map_Isolate_ptr_ab09::__Cr_find_T_ce133(&raw mut (*this).isolates_, &raw const isolate);
        let isolate_info = (*isolates_it.op_arrow()).second.get();
        // Remove the isolate from the per-native-module info, and other cleanup.
        let mut begin_1 = unordered_set_NativeModule_ptr::__Cr_begin_aca29(&raw mut (*isolate_info).native_modules);
        let end_1 = unordered_set_NativeModule_ptr::__Cr_end_58833(&raw mut (*isolate_info).native_modules);
        while __Cr_op_ne_T_T_abc4b::<*mut NativeModule, *mut NativeModule>(begin_1, end_1) {
            let native_module = *begin_1.op_deref();
            let native_module_info = (*unordered_map_NativeModule_ptr_9eca::__Cr_find_T_ce133(
                &raw mut (*this).native_modules_,
                &raw const native_module,
            )
            .op_arrow())
            .second
            .get();
            // Check that the {NativeModule::log_code_} field has the expected value,
            // and update if the dying isolate was the last one with code logging
            // enabled.
            let has_isolate_with_code_logging = WasmEngine_RemoveIsolate_Lambda { this_: this, native_module_info };
            unordered_set_Isolate_ptr::__Cr_erase_T_df66b(&raw mut (*native_module_info).isolates, &raw const isolate);
            if NativeModule::log_code(native_module)
                && !WasmEngine_RemoveIsolate_Lambda::call(&raw const has_isolate_with_code_logging)
            {
                NativeModule::DisableCodeLogging(native_module);
            }
            // Remove any debug code and other info for this isolate.
            if NativeModule::HasDebugInfo(native_module) {
                DebugInfo::RemoveIsolate(NativeModule::GetDebugInfo(native_module), isolate);
            }
            __hash_const_iterator_a11d::op_inc(&raw mut begin_1);
        }
        // Abort any outstanding GC.
        if (*this).current_gc_info_.to_bool() {
            if Self::RemoveIsolateFromCurrentGC(this, isolate) {
                Self::PotentiallyFinishCurrentGC(this);
            }
        }
        // Clear the {code_to_log} map.
        let mut begin_2 = unordered_map_NativeModule_ptr_b21d::begin(&raw mut (*isolate_info).code_to_log);
        let end_2 = unordered_map_NativeModule_ptr_b21d::end(&raw mut (*isolate_info).code_to_log);
        while !__Cr_op_eq_T_T_95895::<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>(begin_2, end_2) {
            let parts = begin_2.op_deref();
            let code_to_log =
                __Cr_get_T_598_ee0ff::<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>(parts);
            if !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<NativeModule>(
                (*code_to_log).native_module,
                std::ptr::null_mut::<rt::c_void>(),
            ) {
                set_shared_ptr_NativeModule::__Cr_insert_T_b7615(
                    native_modules_with_code_to_log,
                    &raw mut (*code_to_log).native_module,
                );
            }
            for code in rt::values(
                vector_WasmCode_ptr::begin(&raw mut (*code_to_log).code).__i_,
                vector_WasmCode_ptr::end(&raw mut (*code_to_log).code).__i_,
            ) {
                // Keep a reference in the {code_ref_scope_for_dead_code} such that the
                // code cannot become dead immediately.
                WasmCodeRefScope::AddRef(code);
                WasmCode::DecRefOnLiveCode(code);
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_911d>>::op_inc(&raw mut begin_2);
        }
        unordered_map_NativeModule_ptr_b21d::__Cr_clear_77de3(&raw mut (*isolate_info).code_to_log);
        // Finally remove the {IsolateInfo} for this isolate.
        if (*isolate_info).log_codes {
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                &raw mut (*this).num_isolates_with_code_logging_.base,
                1,
                memory_order_relaxed,
            );
        }
        unordered_map_Isolate_ptr_ab09::__Cr_erase_T_d10a5(&raw mut (*this).isolates_, isolates_it);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_RemoveIsolate_Lambda {
    pub this_: *mut WasmEngine,
    pub native_module_info: *mut WasmEngine_NativeModuleInfo,
}

impl WasmEngine_RemoveIsolate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        any_of_657e(
            unordered_set_Isolate_ptr::__Cr_begin_aca29(&raw mut (*(*this).native_module_info).isolates),
            unordered_set_Isolate_ptr::__Cr_end_58833(&raw mut (*(*this).native_module_info).isolates),
            WasmEngine_RemoveIsolate_Lambda_call_Lambda { this_: (*this).this_ },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_RemoveIsolate_Lambda_call_Lambda {
    pub this_: *mut WasmEngine,
}

impl WasmEngine_RemoveIsolate_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate) -> bool {
        (*(*unordered_map_Isolate_ptr_ab09::__Cr_find_T_ce133(&raw mut (*(*this).this_).isolates_, &raw const isolate)
            .op_arrow())
        .second
        .op_arrow())
        .log_codes
    }
}

impl WasmEngine {
    /// Trigger code logging for the given code objects in all Isolates which have
    /// access to the NativeModule containing this code. This method can be called
    /// from background threads.
    pub unsafe fn LogCode(this: *mut Self, code_vec: base_Vector_02473<*mut WasmCode>) {
        if code_vec.empty() {
            return;
        }
        let native_module = WasmCode::native_module(*code_vec.op_index(0));
        if !NativeModule::log_code(native_module) {
            return;
        }
        let mut to_schedule = vector_3722::new();
        let _to_schedule = rt::guard(&raw mut to_schedule);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let native_module_info = (*unordered_map_NativeModule_ptr_9eca::__Cr_find_T_ce133(
                &raw mut (*this).native_modules_,
                &raw const native_module,
            )
            .op_arrow())
            .second
            .get();
            let mut shared_native_module = weak_ptr::<NativeModule>::lock(&raw const (*native_module_info).weak_ptr);
            let _shared_native_module = rt::guard(&raw mut shared_native_module);
            // The NativeModule cannot be dying already at this point.
            let mut begin_1 = unordered_set_Isolate_ptr::__Cr_begin_aca29(&raw mut (*native_module_info).isolates);
            let end_1 = unordered_set_Isolate_ptr::__Cr_end_58833(&raw mut (*native_module_info).isolates);
            while __Cr_op_ne_T_T_abc4b::<*mut Isolate, *mut Isolate>(begin_1, end_1) {
                'next: {
                    let isolate = *begin_1.op_deref();
                    let info = (*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                        &raw mut (*this).isolates_,
                        &raw const isolate,
                    ))
                    .get();
                    if (*info).log_codes == false {
                        break 'next;
                    }
                    let script_it = unordered_map_NativeModule_ptr_c2ff::__Cr_find_T_b8631(
                        &raw mut (*info).scripts,
                        &raw const native_module,
                    );
                    // If the script does not yet exist, logging will happen later. If all
                    // weak handles are cleared already, we also don't need to log any more.
                    if __Cr_op_eq_T_T_95895::<*mut NativeModule, vector_WeakScriptHandle>(
                        script_it,
                        unordered_map_NativeModule_ptr_c2ff::end(&raw mut (*info).scripts),
                    ) {
                        break 'next;
                    }
                    // If there is no code scheduled to be logged already in that isolate,
                    // then schedule a new task and also set an interrupt to log the newly
                    // added code as soon as possible.
                    if unordered_map_NativeModule_ptr_b21d::empty(&raw const (*info).code_to_log) {
                        StackGuard::RequestLogWasmCode(Isolate::stack_guard(isolate));
                        vector_3722::emplace_back_20d2(
                            &raw mut to_schedule,
                            &raw mut (*info).foreground_task_runner,
                            &mut rt::scoped(make_unique_LogCodesTask_0(isolate)).0,
                        );
                    }
                    let log_entry = unordered_map_NativeModule_ptr_b21d::__Cr_op_index_NativeModule_ptr_ref_395a6(
                        &raw mut (*info).code_to_log,
                        &raw const native_module,
                    );
                    if !(*log_entry).native_module.__Cr_to_bool_const_8afed() {
                        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_ad9e7(
                            &raw mut (*log_entry).native_module,
                            shared_native_module,
                        );
                    }
                    vector_WasmCode_ptr::__Cr_insert_T_T_T_542_8b3f7(
                        &raw mut (*log_entry).code,
                        __wrap_iter::<*const *mut WasmCode>::new_T_56(vector_WasmCode_ptr::end(
                            &raw mut (*log_entry).code,
                        )),
                        code_vec.begin(),
                        code_vec.end(),
                    );
                    // Increment the reference count for the added {log_entry.code} entries.
                    for code in rt::values(code_vec.begin(), code_vec.end()) {
                        WasmCode::IncRef(code);
                    }
                }
                __hash_const_iterator_b415::op_inc(&raw mut begin_1);
            }
        }
        let mut begin_3 = vector_3722::begin(&raw mut to_schedule);
        let end_3 = vector_3722::end(&raw mut to_schedule);
        while !__Cr_op_eq_T_T_bc68b::<pair_9527>(begin_3, end_3) {
            let parts = begin_3.op_deref();
            let runner =
                __Cr_get_T_598_fcd71::<shared_ptr<TaskRunner, *mut TaskRunner>, unique_ptr_LogCodesTask>(parts);
            let task = __Cr_get_T_598_ee0ff::<shared_ptr<TaskRunner, *mut TaskRunner>, unique_ptr_LogCodesTask>(parts);
            TaskRunner::PostTask(
                (*runner).op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_LogCodesTask_520d(task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_88e31.p() }),
            );
            __wrap_iter::<*mut pair_9527>::__Cr_op_inc_0be8d(&raw mut begin_3);
        }
    }

    /// Trigger code logging for the given code object, which must be a wrapper
    /// that is shared engine-wide. This method can be called from background
    /// threads.
    /// Returns whether code logging was triggered in any isolate.
    pub unsafe fn LogWrapperCode(this: *mut Self, code: *mut WasmCode) -> bool {
        // Wrappers don't belong to any particular NativeModule.
        // Fast path:
        if __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).num_isolates_with_code_logging_.base.base,
            memory_order_relaxed,
        ) == 0
        {
            return false;
        }
        let mut to_schedule = vector_3722::new();
        let _to_schedule = rt::guard(&raw mut to_schedule);
        let mut did_trigger_code_logging = false;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let mut begin_1 = unordered_map_Isolate_ptr_ab09::begin(&raw mut (*this).isolates_);
            let end_1 = unordered_map_Isolate_ptr_ab09::end(&raw mut (*this).isolates_);
            while !__Cr_op_eq_T_T_95895::<*mut Isolate, unique_ptr_IsolateInfo>(begin_1, end_1) {
                'next: {
                    let entry = begin_1.op_deref() as *const pair<*mut Isolate, unique_ptr_IsolateInfo>;
                    let isolate = (*entry).first;
                    let info = (*entry).second.get();
                    if (*info).log_codes == false {
                        break 'next;
                    }
                    did_trigger_code_logging = true;
                    // If this is the first code to log in that isolate, request an interrupt
                    // to log the newly added code as soon as possible.
                    if unordered_map_NativeModule_ptr_b21d::empty(&raw const (*info).code_to_log) {
                        StackGuard::RequestLogWasmCode(Isolate::stack_guard(isolate));
                        vector_3722::emplace_back_20d2(
                            &raw mut to_schedule,
                            &raw mut (*info).foreground_task_runner,
                            &mut rt::scoped(make_unique_LogCodesTask_0(isolate)).0,
                        );
                    }
                    // Pass nullptr as NativeModule* for wrapper code.
                    let log_entry = unordered_map_NativeModule_ptr_b21d::__Cr_op_index_NativeModule_ptr_ref_7fea4(
                        &raw mut (*info).code_to_log,
                        &mut std::ptr::null_mut::<NativeModule>(),
                    );
                    vector_WasmCode_ptr::__Cr_push_back_T_7444b(&raw mut (*log_entry).code, code);
                    // Increment the reference count for the added {log_entry.code} entry.
                    // TODO(jkummerow): It might be nice to have a custom smart pointer
                    // that manages updating the refcount for the WasmCode it holds.
                    WasmCode::IncRef(code);
                }
                __hash_map_iterator::<__hash_iterator<*mut __hash_node_d457>>::op_inc(&raw mut begin_1);
            }
        }
        let mut begin_2 = vector_3722::begin(&raw mut to_schedule);
        let end_2 = vector_3722::end(&raw mut to_schedule);
        while !__Cr_op_eq_T_T_bc68b::<pair_9527>(begin_2, end_2) {
            let parts = begin_2.op_deref();
            let runner =
                __Cr_get_T_598_fcd71::<shared_ptr<TaskRunner, *mut TaskRunner>, unique_ptr_LogCodesTask>(parts);
            let task = __Cr_get_T_598_ee0ff::<shared_ptr<TaskRunner, *mut TaskRunner>, unique_ptr_LogCodesTask>(parts);
            TaskRunner::PostTask(
                (*runner).op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_LogCodesTask_520d(task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c8f89.p() }),
            );
            __wrap_iter::<*mut pair_9527>::__Cr_op_inc_0be8d(&raw mut begin_2);
        }
        did_trigger_code_logging
    }

    /// Enable code logging for the given Isolate. Initially, code logging is
    /// enabled if {WasmCode::ShouldBeLogged(Isolate*)} returns true during
    /// {AddIsolate}.
    pub unsafe fn EnableCodeLogging(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = unordered_map_Isolate_ptr_ab09::__Cr_find_T_ce133(&raw mut (*this).isolates_, &raw const isolate);
        let info = (*it.op_arrow()).second.get();
        if (*info).log_codes {
            return;
        }
        (*info).log_codes = true;
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).num_isolates_with_code_logging_.base,
            1,
            memory_order_relaxed,
        );
        // Also set {NativeModule::log_code_} for all native modules currently used by
        // this isolate.
        let mut begin_1 = unordered_set_NativeModule_ptr::__Cr_begin_aca29(&raw mut (*info).native_modules);
        let end_1 = unordered_set_NativeModule_ptr::__Cr_end_58833(&raw mut (*info).native_modules);
        while __Cr_op_ne_T_T_abc4b::<*mut NativeModule, *mut NativeModule>(begin_1, end_1) {
            let native_module = *begin_1.op_deref();
            NativeModule::EnableCodeLogging(native_module);
            __hash_const_iterator_a11d::op_inc(&raw mut begin_1);
        }
    }

    /// This is called from the foreground thread of the Isolate to log all
    /// outstanding code objects (added via {LogCode}).
    pub unsafe fn LogOutstandingCodesForIsolate(this: *mut Self, isolate: *mut Isolate) {
        // Under the mutex, get the vector of wasm code to log. Then log and decrement
        // the ref count without holding the mutex.
        let mut code_to_log_map = unordered_map_NativeModule_ptr_b21d::new();
        let _code_to_log_map = rt::guard(&raw mut code_to_log_map);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            unordered_map_NativeModule_ptr_b21d::swap(
                &raw mut code_to_log_map,
                &raw mut (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                    &raw mut (*this).isolates_,
                    &raw const isolate,
                ))
                .op_arrow())
                .code_to_log,
            );
        }
        // Check again whether we still need to log code.
        let should_log = WasmCode::ShouldBeLogged(isolate);
        let mut begin_1 = unordered_map_NativeModule_ptr_b21d::begin(&raw mut code_to_log_map);
        let end_1 = unordered_map_NativeModule_ptr_b21d::end(&raw mut code_to_log_map);
        while !__Cr_op_eq_T_T_95895::<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let native_module =
                __Cr_get_T_598_adfe9::<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>(parts);
            let code_to_log =
                __Cr_get_T_598_ee0ff::<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule>(parts);
            if should_log {
                if (*native_module).is_null() {
                    for code in rt::values(
                        vector_WasmCode_ptr::begin(&raw mut (*code_to_log).code).__i_,
                        vector_WasmCode_ptr::end(&raw mut (*code_to_log).code).__i_,
                    ) {
                        WasmCode::LogCode(code, isolate, rt::EMPTY.as_ptr(), -1);
                    }
                } else {
                    rt::local!(scripts, SmallVector_ScriptData_2);
                    SmallVector_ScriptData_2::ctor::<{ base_kInlineSize_be768 }>(scripts);
                    let _scripts = rt::guard(scripts);
                    {
                        let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
                        let isolate_scripts = &raw mut (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                            &raw mut (*this).isolates_,
                            &raw const isolate,
                        ))
                        .op_arrow())
                        .scripts;
                        let scripts_it =
                            unordered_map_NativeModule_ptr_c2ff::__Cr_find_T_b8631(isolate_scripts, native_module);
                        if !__Cr_op_eq_T_T_95895::<*mut NativeModule, vector_WeakScriptHandle>(
                            scripts_it,
                            unordered_map_NativeModule_ptr_c2ff::end(isolate_scripts),
                        ) {
                            let range_3 = &raw mut (*scripts_it.op_arrow()).second;
                            for handle in rt::each(
                                vector_WeakScriptHandle::begin(range_3).__i_,
                                vector_WeakScriptHandle::end(range_3).__i_,
                            ) {
                                SmallVector_ScriptData_2::push_back_ScriptData(
                                    scripts,
                                    WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
                                        script_id: WeakScriptHandle::script_id(handle),
                                        source_url: shared_ptr_const_i8_array::__Cr_new_T_d58d3(
                                            *WeakScriptHandle::source_url(handle),
                                        ),
                                    },
                                );
                            }
                        }
                    }
                    for code in rt::values(
                        vector_WasmCode_ptr::begin(&raw mut (*code_to_log).code).__i_,
                        vector_WasmCode_ptr::end(&raw mut (*code_to_log).code).__i_,
                    ) {
                        for script in
                            rt::each(SmallVector_ScriptData_2::begin(scripts), SmallVector_ScriptData_2::end(scripts))
                        {
                            WasmCode::LogCode(code, isolate, (*script).source_url.get(), (*script).script_id);
                        }
                    }
                }
            }
            WasmCode::DecrementRefCount(
                base_VectorOf_T_256_c0fd9::<*mut WasmCode>(&raw mut (*code_to_log).code)
                    .to_Vector_const_WasmCode_ptr_WasmCode_ptr(),
            );
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_911d>>::op_inc(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
    pub script_id: i32,
    pub source_url: shared_ptr_const_i8_array,
}

impl rt::Destroy for WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData) {
        WasmEngine_LogOutstandingCodesForIsolate_ScriptData::dtor(this)
    }
}

impl WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            script_id: (*p1).script_id,
            source_url: shared_ptr_const_i8_array::__Cr_new_T_9d0fb(&raw mut (*p1).source_url),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_const_i8_array::dtor(&raw mut (*this).source_url); }
}

impl WasmEngine {
    /// Create a new NativeModule and register it for usage in `isolate`.
    /// The caller is responsible for its lifetime. The native module will be given
    /// some memory for code, which will be page size aligned. The size of the
    /// initial memory is determined by {code_size_estimate}. The native module may
    /// later request more memory.
    pub unsafe fn NewNativeModule(
        this: *mut Self,
        isolate: *mut Isolate,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: *mut CompileTimeImports,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        code_size_estimate: usize,
    ) -> shared_ptr<NativeModule, *mut NativeModule> {
        let _module = rt::guard(&raw mut module);
        let mut native_module: shared_ptr<NativeModule, *mut NativeModule> = {
            rt::temp!(t_1, CompileTimeImports);
            CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(t_1.p(), compile_imports);
            Self::NewUnownedNativeModule(
                this,
                enabled_features,
                detected_features,
                t_1.live(),
                shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_9d0fb(&raw mut module),
                code_size_estimate,
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        Self::UseNativeModuleInIsolate(this, native_module.get(), isolate);
        core::mem::forget(_native_module);
        native_module
    }

    /// Create a new unowned NativeModule (not belonging to any isolate yet).
    /// Add it to an isolate later via `UseNativeModuleInIsolate`.
    pub unsafe fn NewUnownedNativeModule(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        detected_features: WasmDetectedFeatures,
        compile_imports: *mut CompileTimeImports,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        code_size_estimate: usize,
    ) -> shared_ptr<NativeModule, *mut NativeModule> {
        let _module = rt::guard(&raw mut module);
        let mut native_module: shared_ptr<NativeModule, *mut NativeModule> = {
            rt::temp!(t_1, CompileTimeImports);
            WasmCodeManager::NewNativeModule(
                GetWasmCodeManager(),
                enabled_features,
                detected_features,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
                    t_1.live()
                },
                code_size_estimate,
                shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_9d0fb(&raw mut module),
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*v8_flags.p()).wasm_pgo_to_file.to_bool() {
            if (*native_modules_kept_alive_for_pgo.p()).is_null() {
                *native_modules_kept_alive_for_pgo.p() = rt::new_at(
                    rt::operator_new(size_of::<vector_shared_ptr_NativeModule>())
                        as *mut vector_shared_ptr_NativeModule,
                    vector_shared_ptr_NativeModule::new(),
                );
            }
            vector_shared_ptr_NativeModule::__Cr_emplace_back_T_1091_abcdb(
                *native_modules_kept_alive_for_pgo.p(),
                &raw mut native_module,
            );
        }
        unordered_map_NativeModule_ptr_9eca::insert_fbb3(
            &raw mut (*this).native_modules_,
            &mut rt::scoped(__Cr_make_pair_T_T_525_4eb0f::<*mut NativeModule, WasmEngine_NativeModuleInfo>(
                native_module.get(),
                &mut rt::scoped(make_unique_NativeModuleInfo_4697(native_module)).0,
            ))
            .0,
        );
        core::mem::forget(_native_module);
        native_module
    }

    /// Register a `NativeModule` with an isolate. This makes sure that the
    /// module's code is logged in the isolate, and the isolate's stack is scanned
    /// for code GC in that module.
    pub unsafe fn UseNativeModuleInIsolate(this: *mut Self, native_module: *mut NativeModule, isolate: *mut Isolate) {
        let mut remove_all_code = false;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let native_module_info = (*unordered_map_NativeModule_ptr_9eca::__Cr_op_index_T_adba9(
                &raw mut (*this).native_modules_,
                &raw const native_module,
            ))
            .get();
            let isolate_info = (*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*this).isolates_,
                &raw const isolate,
            ))
            .get();
            let is_first_use_in_isolate = unordered_set_Isolate_ptr::__Cr_insert_T_f4005(
                &raw mut (*native_module_info).isolates,
                &raw const isolate,
            )
            .second;
            if is_first_use_in_isolate {
                unordered_set_NativeModule_ptr::__Cr_insert_T_f4005(
                    &raw mut (*isolate_info).native_modules,
                    &raw const native_module,
                );
                if (*isolate_info).keep_in_debug_state && !NativeModule::IsInDebugState(native_module) {
                    remove_all_code = true;
                    NativeModule::SetDebugState(native_module, kDebugging);
                }
                if (*isolate_info).log_codes {
                    NativeModule::EnableCodeLogging(native_module);
                }
                Histogram::AddSample(
                    Counters::wasm_modules_per_isolate(Isolate::counters(isolate)),
                    unordered_set_NativeModule_ptr::__Cr_size_const_25261(&raw const (*isolate_info).native_modules)
                        as i32,
                );
                // Log the number of modules per engine only for the first isolate which
                // uses this NativeModule, to achieve roughly one sample per NativeModule.
                if unordered_set_Isolate_ptr::__Cr_size_const_25261(&raw const (*native_module_info).isolates) == 1 {
                    Histogram::AddSample(
                        Counters::wasm_modules_per_engine(Isolate::counters(isolate)),
                        unordered_map_NativeModule_ptr_9eca::size(&raw const (*this).native_modules_) as i32,
                    );
                }
            }
        }
        if remove_all_code {
            rt::local!(ref_scope, WasmCodeRefScope);
            WasmCodeRefScope::ctor(ref_scope);
            let _ref_scope = rt::guard(ref_scope);
            NativeModule::RemoveCompiledCode(native_module, native_module_remove_filter::kRemoveNonDebugCode);
        }
    }

    /// Try getting a cached {NativeModule}, or get ownership for its creation.
    /// Return {nullptr} if no {NativeModule} exists for these bytes. In this case,
    /// a {nullopt} entry is added to let other threads know that a {NativeModule}
    /// for these bytes is currently being created. The caller should eventually
    /// call {UpdateNativeModuleCache} to update the entry and wake up other
    /// threads. The {wire_bytes}' underlying array should be valid at least until
    /// the call to {UpdateNativeModuleCache}.
    /// The provided {CompileTimeImports} are considered part of the caching key,
    /// because they change the generated code as well as the behavior of the
    /// {imports()} function of any WasmModuleObjects we'll create for this
    /// NativeModule later.
    pub unsafe fn MaybeGetNativeModule(
        this: *mut Self,
        wire_bytes: base_Vector_d161b<u8>,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) -> shared_ptr<NativeModule, *mut NativeModule> {
        let mut native_module = NativeModuleCache::MaybeGetNativeModule(
            &raw mut (*this).native_module_cache_,
            wire_bytes,
            enabled_features,
            compile_imports,
        );
        let _native_module = rt::guard(&raw mut native_module);
        if native_module.__Cr_to_bool_const_8afed() {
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
    /// the same time. In this case the first call to {UpdateNativeModuleCache}
    /// will insert the native module in the cache, and the last call will receive
    /// the existing entry from the cache.
    /// Return the cached entry, or {native_module} if there was no previously
    /// cached module.
    pub unsafe fn UpdateNativeModuleCache(
        this: *mut Self,
        has_error: bool,
        mut native_module: shared_ptr<NativeModule, *mut NativeModule>,
        isolate: *mut Isolate,
    ) -> shared_ptr<NativeModule, *mut NativeModule> {
        let _native_module = rt::guard(&raw mut native_module);
        // Keep the previous pointer, but as a `void*`, because we only want to use it
        // later to compare pointers, and never need to dereference it.
        let prev = native_module.get() as *mut rt::c_void;
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_9eac1(
            &raw mut native_module,
            &mut rt::scoped(NativeModuleCache::Update(
                &raw mut (*this).native_module_cache_,
                shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut native_module),
                has_error,
            ))
            .0,
        );
        if prev != native_module.get() as *mut rt::c_void {
            Self::UseNativeModuleInIsolate(this, native_module.get(), isolate);
        }
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut native_module)
    }

    /// Register this prefix hash for a streaming compilation job.
    /// If the hash is not in the cache yet, the function returns true and the
    /// caller owns the compilation of this module.
    /// Otherwise another compilation job is currently preparing or has already
    /// prepared a module with the same prefix hash. The caller should wait until
    /// the stream is finished and call {MaybeGetNativeModule} to either get the
    /// module from the cache or get ownership for the compilation of these bytes.
    pub unsafe fn GetStreamingCompilationOwnership(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) -> bool {
        if NativeModuleCache::GetStreamingCompilationOwnership(
            &raw mut (*this).native_module_cache_,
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
    /// compilation succeeded, {UpdateNativeModuleCache} should be called instead.
    pub unsafe fn StreamingCompilationFailed(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *const CompileTimeImports,
    ) {
        NativeModuleCache::StreamingCompilationFailed(
            &raw mut (*this).native_module_cache_,
            prefix_hash,
            enabled_features,
            compile_imports,
        );
    }

    pub unsafe fn FreeNativeModule(this: *mut Self, native_module: *mut NativeModule) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let module = unordered_map_NativeModule_ptr_9eca::__Cr_find_T_ce133(
            &raw mut (*this).native_modules_,
            &raw const native_module,
        );
        let part_of_native_module = WasmEngine_FreeNativeModule_Lambda { native_module };
        let isolate = Isolate::TryGetCurrent();
        if !isolate.is_null() {
            // Note: instead of failing, this CHECK could also crash if `isolate` was
            // deallocated in the meantime (and hence is *not* the current isolate).
            // TODO(clemensb): Add this check to `Isolate::TryGetCurrent()` directly.
            let _cmp = CmpEQImpl_ThreadId_ref_ThreadId_ref(Isolate::thread_id(isolate), ThreadId::Current());
            rt::check!(_cmp, V8_Fatal, c"isolate->thread_id() == base::ThreadId::Current()");
            DelayedCounterUpdates::Publish(NativeModule::counter_updates(native_module), isolate);
        }
        let range_1 = &raw mut (*(*module.op_arrow()).second.op_arrow()).isolates;
        let mut begin_1 = unordered_set_Isolate_ptr::__Cr_begin_aca29(range_1);
        let end_1 = unordered_set_Isolate_ptr::__Cr_end_58833(range_1);
        while __Cr_op_ne_T_T_abc4b::<*mut Isolate, *mut Isolate>(begin_1, end_1) {
            let isolate = *begin_1.op_deref();
            let info = (*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*this).isolates_,
                &raw const isolate,
            ))
            .get();
            unordered_set_NativeModule_ptr::__Cr_erase_T_df66b(
                &raw mut (*info).native_modules,
                &raw const native_module,
            );
            unordered_map_NativeModule_ptr_c2ff::__Cr_erase_T_f8bb9(&raw mut (*info).scripts, &raw const native_module);
            // Flush the Wasm code lookup cache, since it may refer to some
            // code within native modules that we are going to release (if a
            // CppGCManaged<wasm::NativeModule> object is no longer referenced).
            WasmCodeManager::FlushCodeLookupCache(GetWasmCodeManager(), isolate);
            // {CodeToLogPerModule} keeps the NativeModule alive, so if it dies, there
            // can not be any outstanding code to be logged.
            __hash_const_iterator_b415::op_inc(&raw mut begin_1);
        }
        // If there is a GC running which has references to code contained in the
        // deleted {NativeModule}, remove those references.
        if (*this).current_gc_info_.to_bool() {
            let mut it =
                unordered_set_WasmCode_ptr::__Cr_begin_aca29(&raw mut (*(*this).current_gc_info_.op_arrow()).dead_code);
            let end =
                unordered_set_WasmCode_ptr::__Cr_end_58833(&raw mut (*(*this).current_gc_info_.op_arrow()).dead_code);
            while __Cr_op_ne_T_T_abc4b::<*mut WasmCode, *mut WasmCode>(it, end) {
                if WasmCode::native_module(*it.op_deref()) == native_module {
                    it = unordered_set_WasmCode_ptr::__Cr_erase_T_f9d75(
                        &raw mut (*(*this).current_gc_info_.op_arrow()).dead_code,
                        it,
                    );
                } else {
                    __hash_const_iterator_c6d5::op_inc(&raw mut it);
                }
            }
            if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
                PrintF(
                    c"[wasm-gc] Native module %p died, reducing dead code objects to %zu.\n".as_ptr(),
                    rt::va!(
                        native_module,
                        unordered_set_WasmCode_ptr::__Cr_size_const_25261(
                            &raw const (*(*this).current_gc_info_.op_arrow()).dead_code
                        )
                    ),
                );
            }
        }
        // If any code objects are currently tracked as dead or near-dead, remove
        // references belonging to the NativeModule that's being deleted.
        erase_if_WasmCode_ptr_c17d(&raw mut (*this).potentially_dead_code_, part_of_native_module);
        NativeModuleCache::Erase(&raw mut (*this).native_module_cache_, native_module);
        unordered_map_NativeModule_ptr_9eca::__Cr_erase_T_d10a5(&raw mut (*this).native_modules_, module);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_FreeNativeModule_Lambda {
    pub native_module: *mut NativeModule,
}

impl WasmEngine_FreeNativeModule_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, code: *mut WasmCode) -> bool {
        WasmCode::native_module(code) == (*this).native_module
    }
}

impl WasmEngine {
    /// Called by each Isolate to report its live code for a GC cycle. First
    /// version reports an externally determined set of live code (might be empty),
    /// second version gets live code from the execution stack of that isolate.
    pub unsafe fn ReportLiveCodeForGC(
        this: *mut Self,
        isolate: *mut Isolate,
        live_code: *mut unordered_set_WasmCode_ptr,
    ) {
        if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
            PrintF(
                c"[wasm-gc] Isolate %d reporting %zu live code objects.\n".as_ptr(),
                rt::va!(Isolate::id(isolate), unordered_set_WasmCode_ptr::__Cr_size_const_25261(live_code)),
            );
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // This report might come in late (note that we trigger both a stack guard and
        // a foreground task). In that case, ignore it.
        if op_eq::<WasmEngine_CurrentGCInfo, __Cr_default_delete_b7b17<WasmEngine_CurrentGCInfo>>(
            (*this).current_gc_info_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return;
        }
        if !Self::RemoveIsolateFromCurrentGC(this, isolate) {
            return;
        }
        Histogram::AddSample(
            Counters::wasm_module_num_triggered_code_gcs(Isolate::counters(isolate)),
            (*(*this).current_gc_info_.op_arrow()).gc_sequence_index as i32,
        );
        let mut begin_1 = unordered_set_WasmCode_ptr::__Cr_begin_aca29(live_code);
        let end_1 = unordered_set_WasmCode_ptr::__Cr_end_58833(live_code);
        while __Cr_op_ne_T_T_abc4b::<*mut WasmCode, *mut WasmCode>(begin_1, end_1) {
            let code = *begin_1.op_deref();
            unordered_set_WasmCode_ptr::__Cr_erase_T_df66b(
                &raw mut (*(*this).current_gc_info_.op_arrow()).dead_code,
                &raw const code,
            );
            __hash_const_iterator_c6d5::op_inc(&raw mut begin_1);
        }
        Self::PotentiallyFinishCurrentGC(this);
    }
}

pub unsafe fn ReportLiveCodeFromFrameForGC(
    isolate: *mut Isolate,
    frame: *mut StackFrame,
    live_wasm_code: *mut unordered_set_WasmCode_ptr,
) {
    if ((**(frame as *const *const StackFrame_vtable)).type_)(frame) == StackFrame::WASM {
        let wasm_frame = WasmFrame::cast(frame);
        let code: *mut WasmCode = WasmFrame::wasm_code(wasm_frame);
        unordered_set_WasmCode_ptr::__Cr_insert_T_f4005(live_wasm_code, &raw const code);
        if WasmCode::is_inspectable(code) {
            let osr_target = *Memory::<usize>(
                StackFrame::fp(wasm_frame as *const StackFrame).wrapping_sub(kOSRTargetOffset as usize),
            );
            if osr_target != 0 {
                let osr_code = WasmCodeManager::LookupCode_Isolate_ptr(GetWasmCodeManager(), isolate, osr_target);
                unordered_set_WasmCode_ptr::__Cr_insert_T_f4005(live_wasm_code, &raw const osr_code);
            }
        }
    } else if ((**(frame as *const *const StackFrame_vtable)).type_)(frame) == StackFrame::WASM_TO_JS {
        unordered_set_WasmCode_ptr::__Cr_insert_T_f7975(
            live_wasm_code,
            &mut WasmFrame::wasm_code(frame as *const WasmFrame),
        );
    } else if ((**(frame as *const *const StackFrame_vtable)).type_)(frame) == StackFrame::WASM_STACK_ENTRY {
        unordered_set_WasmCode_ptr::__Cr_insert_T_f7975(
            live_wasm_code,
            &mut WasmStackEntryFrame::wasm_code(frame as *mut WasmStackEntryFrame),
        );
    }
}

impl WasmEngine {
    pub unsafe fn ReportLiveCodeFromStackForGC(this: *mut Self, isolate: *mut Isolate) {
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        let mut live_wasm_code = unordered_set_WasmCode_ptr::new();
        let _live_wasm_code = rt::guard(&raw mut live_wasm_code);
        let range_1 = Isolate::wasm_stacks(isolate);
        for stack in rt::each(
            vector_unique_ptr_StackMemory::begin(range_1).__i_,
            vector_unique_ptr_StackMemory::end(range_1).__i_,
        ) {
            if StackMemory::IsActive((*stack).op_arrow()) {
                // The active stack's jump buffer does not match the current state, use
                // the thread info below instead.
                continue;
            }
            if !StackMemory::has_frames((*stack).op_arrow())
                && (*StackMemory::jmpbuf((*stack).op_arrow())).pc != kNullAddress
            {
                // This is a WasmFX stack that has been reserved for a new continuation
                // but hasn't been started yet. It does not contain any frames yet, but
                // the jump buffer PC points to the stack entry wrapper, so we must keep
                // the wrapper alive.
                let stack_entry_wrapper = WasmCodeManager::LookupCode_Isolate_ptr(
                    GetWasmCodeManager(),
                    isolate,
                    (*StackMemory::jmpbuf((*stack).op_arrow())).pc,
                );
                unordered_set_WasmCode_ptr::__Cr_insert_T_f4005(
                    &raw mut live_wasm_code,
                    &raw const stack_entry_wrapper,
                );
                continue;
            }
            {
                rt::local!(it, StackFrameIterator);
                StackFrameIterator::ctor_StackMemory_ptr(it, isolate, (*stack).get());
                while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                    let frame = StackFrameIterator::frame(it);
                    ReportLiveCodeFromFrameForGC(isolate, frame, &raw mut live_wasm_code);
                    StackFrameIterator::Advance(it);
                }
            }
        }
        {
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr_FirstStackOnly(
                it,
                isolate,
                Isolate::thread_local_top(isolate),
                StackFrameIterator_FirstStackOnly { _empty: 0 },
            );
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let frame = StackFrameIterator::frame(it);
                ReportLiveCodeFromFrameForGC(isolate, frame, &raw mut live_wasm_code);
                StackFrameIterator::Advance(it);
            }
        }
        CheckNoArchivedThreads(isolate);
        // Flush the code lookup cache, since it may refer to some code we
        // are going to release.
        WasmCodeManager::FlushCodeLookupCache(GetWasmCodeManager(), isolate);
        Self::ReportLiveCodeForGC(this, isolate, &raw mut live_wasm_code);
    }

    /// Add potentially dead code. The occurrence in the set of potentially dead
    /// code counts as a reference, and is decremented on the next GC.
    pub unsafe fn AddPotentiallyDeadCode(this: *mut Self, code: *mut WasmCode) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        unordered_set_WasmCode_ptr::__Cr_insert_T_f4005(&raw mut (*this).potentially_dead_code_, &raw const code);
        (*this).new_potentially_dead_code_size_ =
            (*this).new_potentially_dead_code_size_.wrapping_add(WasmCode::instructions(code).size());
        if (*v8_flags.p()).wasm_code_gc.to_bool() {
            // Trigger a GC if 64kB plus 10% of committed code are potentially dead.
            let dead_code_limit: usize = if (*v8_flags.p()).stress_wasm_code_gc.to_bool() {
                0
            } else {
                ((64 * KB) as usize).wrapping_add(WasmCodeManager::committed_code_space(GetWasmCodeManager()) / 10)
            };
            if (*this).new_potentially_dead_code_size_ > dead_code_limit {
                Self::TriggerCodeGC_Locked(this, dead_code_limit);
            }
        }
    }

    pub unsafe fn TriggerCodeGC_Locked(this: *mut Self, dead_code_limit: usize) {
        let inc_gc_count = (*this).num_code_gcs_triggered_ < i8::MAX;
        if op_eq::<WasmEngine_CurrentGCInfo, __Cr_default_delete_b7b17<WasmEngine_CurrentGCInfo>>(
            (*this).current_gc_info_,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            if inc_gc_count {
                (*this).num_code_gcs_triggered_ = (*this).num_code_gcs_triggered_.wrapping_add(1);
            }
            if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
                PrintF(
                    c"[wasm-gc] Triggering GC (potentially dead: %zu bytes; limit: %zu bytes).\n".as_ptr(),
                    rt::va!((*this).new_potentially_dead_code_size_, dead_code_limit),
                );
            }
            Self::TriggerGC(this, (*this).num_code_gcs_triggered_);
        } else if (*(*this).current_gc_info_.op_arrow()).next_gc_sequence_index == 0 {
            if inc_gc_count {
                (*this).num_code_gcs_triggered_ = (*this).num_code_gcs_triggered_.wrapping_add(1);
            }
            if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
                PrintF(c"[wasm-gc] Scheduling another GC after the current one (potentially dead: %zu bytes; limit: %zu bytes).\n".as_ptr(), rt::va!((*this).new_potentially_dead_code_size_, dead_code_limit));
            }
            (*(*this).current_gc_info_.op_arrow()).next_gc_sequence_index = (*this).num_code_gcs_triggered_;
        }
    }

    /// Allow tests to trigger a GC independently of adding potentially dead code.
    pub unsafe fn TriggerCodeGCForTesting(this: *mut Self) {
        if !(*v8_flags.p()).wasm_code_gc.to_bool() {
            return;
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
            PrintF(c"[wasm-gc] Wasm Code GC explicitly requested for testing:\n".as_ptr(), rt::va!());
        }
        if unordered_set_WasmCode_ptr::empty(&raw const (*this).potentially_dead_code_) {
            // Let's not waste a GC sequence index when there is no code to free.
            if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
                PrintF(c"[wasm-gc] But there is nothing to do.\n".as_ptr(), rt::va!());
            }
            return;
        }
        Self::TriggerCodeGC_Locked(this, 0);
    }

    pub unsafe fn FreeDeadCode(
        this: *mut Self,
        dead_code: *const unordered_map_NativeModule_ptr_60a2,
        dead_import_wrappers: *mut vector_WasmCode_ptr,
        dead_stack_wrappers: *mut vector_WasmCode_ptr,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        Self::FreeDeadCodeLocked(this, dead_code, dead_import_wrappers, dead_stack_wrappers);
    }

    pub unsafe fn FreeDeadCodeLocked(
        this: *mut Self,
        dead_code: *const unordered_map_NativeModule_ptr_60a2,
        dead_import_wrappers: *mut vector_WasmCode_ptr,
        dead_stack_wrappers: *mut vector_WasmCode_ptr,
    ) {
        let mut begin_1 = unordered_map_NativeModule_ptr_60a2::begin_const(dead_code);
        let end_1 = unordered_map_NativeModule_ptr_60a2::end_const(dead_code);
        while !__Cr_op_eq_T_T_7a4cb::<*mut NativeModule, vector_WasmCode_ptr>(begin_1, end_1) {
            let dead_code_entry = begin_1.op_deref();
            let native_module = (*dead_code_entry).first;
            let code_vec = &raw const (*dead_code_entry).second;
            if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
                PrintF(
                    c"[wasm-gc] Freeing %zu code object%s of module %p.\n".as_ptr(),
                    rt::va!(
                        vector_WasmCode_ptr::size(code_vec),
                        if vector_WasmCode_ptr::size(code_vec) == 1 { rt::EMPTY.as_ptr() } else { c"s".as_ptr() },
                        native_module
                    ),
                );
            }
            NativeModule::FreeCode(native_module, base_VectorOf_T_256_0bc23::<*mut WasmCode>(code_vec));
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_65cb>>::op_inc(&raw mut begin_1);
        }
        if vector_WasmCode_ptr::size(dead_import_wrappers) != 0 {
            if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
                PrintF(
                    c"[wasm-gc] Freeing %zu import wrapper%s.\n".as_ptr(),
                    rt::va!(
                        vector_WasmCode_ptr::size(dead_import_wrappers),
                        if vector_WasmCode_ptr::size(dead_import_wrappers) == 1 {
                            rt::EMPTY.as_ptr()
                        } else {
                            c"s".as_ptr()
                        }
                    ),
                );
            }
            WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::Free(
                GetWasmImportWrapperCache() as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
                dead_import_wrappers,
            );
        }
        if vector_WasmCode_ptr::size(dead_stack_wrappers) != 0 {
            if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
                PrintF(
                    c"[wasm-gc] Freeing %zu stack wrapper%s.\n".as_ptr(),
                    rt::va!(
                        vector_WasmCode_ptr::size(dead_stack_wrappers),
                        if vector_WasmCode_ptr::size(dead_stack_wrappers) == 1 {
                            rt::EMPTY.as_ptr()
                        } else {
                            c"s".as_ptr()
                        }
                    ),
                );
            }
            WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>::Free(
                GetWasmStackEntryWrapperCache()
                    as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>,
                dead_stack_wrappers,
            );
        }
    }

    pub unsafe fn GetOrCreateScript(
        this: *mut Self,
        mut isolate: *mut Isolate,
        native_module: *const shared_ptr<NativeModule, *mut NativeModule>,
        mut source_url: basic_string_view<i8, char_traits_i8>,
    ) -> DirectHandle<Script> {
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let scripts = &raw mut (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                &raw mut (*this).isolates_,
                &raw const isolate,
            ))
            .op_arrow())
            .scripts;
            let it = unordered_map_NativeModule_ptr_c2ff::__Cr_find_T_b8631(scripts, &(*native_module).get());
            if !__Cr_op_eq_T_T_95895::<*mut NativeModule, vector_WeakScriptHandle>(
                it,
                unordered_map_NativeModule_ptr_c2ff::end(scripts),
            ) {
                let handles = &raw mut (*it.op_arrow()).second;
                let mut matching_script = DirectHandle::<Script>::new();
                // Remove weak handles for scripts that have been garbage-collected in the
                // meantime, and in the same pass find a live script with a matching
                // source URL.
                erase_if_WeakScriptHandle_69d4(
                    handles,
                    WasmEngine_GetOrCreateScript_Lambda {
                        matching_script: &raw mut matching_script,
                        source_url: &raw mut source_url,
                        isolate: &raw mut isolate,
                    },
                );
                if !matching_script.is_null() {
                    return matching_script;
                }
                if vector_WeakScriptHandle::empty(handles) {
                    unordered_map_NativeModule_ptr_c2ff::__Cr_erase_T_d10a5(scripts, it);
                }
            }
        }
        // Temporarily release the mutex to let the GC collect native modules.
        let mut script = CreateWasmScript(
            isolate,
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3(*native_module),
            source_url,
        );
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let handles = unordered_map_NativeModule_ptr_c2ff::__Cr_op_index_NativeModule_ptr_ref_b49be(
                &raw mut (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                    &raw mut (*this).isolates_,
                    &raw const isolate,
                ))
                .op_arrow())
                .scripts,
                &mut (*native_module).get(),
            );
            vector_WeakScriptHandle::emplace_back_b034(handles, &raw mut script, &raw mut isolate);
            script
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine_GetOrCreateScript_Lambda {
    pub matching_script: *mut DirectHandle<Script>,
    pub source_url: *mut basic_string_view<i8, char_traits_i8>,
    pub isolate: *mut *mut Isolate,
}

impl WasmEngine_GetOrCreateScript_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, handle: *const WeakScriptHandle) -> bool {
        let weak_global_handle = WeakScriptHandle::handle(handle);
        if weak_global_handle.is_null() {
            return true;
        }
        if (*(*this).matching_script).is_null() && WeakScriptHandle::MatchesSourceUrl(handle, *(*this).source_url) {
            *(*this).matching_script =
                DirectHandle::<Script>::New(weak_global_handle.internal_op_deref_const_6bcd5(), *(*this).isolate);
        }
        false
    }
}

impl WasmEngine {
    /// Returns a barrier allowing background compile operations if valid and
    /// preventing this object from being destroyed.
    pub unsafe fn GetBarrierForBackgroundCompile(
        this: *mut Self,
    ) -> shared_ptr<OperationsBarrier, *mut OperationsBarrier> {
        shared_ptr::<OperationsBarrier, *mut OperationsBarrier>::__Cr_new_T_d58d3((*this).operations_barrier_)
    }

    pub unsafe fn TriggerGC(this: *mut Self, gc_sequence_index: i8) {
        (*this).new_potentially_dead_code_size_ = 0;
        let p_1 = rt::operator_new(size_of::<WasmEngine_CurrentGCInfo>()) as *mut WasmEngine_CurrentGCInfo;
        WasmEngine_CurrentGCInfo::ctor(p_1, gc_sequence_index);
        unique_ptr_CurrentGCInfo::reset_CurrentGCInfo_ptr(&raw mut (*this).current_gc_info_, p_1);
        // Add all potentially dead code to this GC, and trigger a GC task in each
        // known isolate. We can't limit the isolates to those that contributed
        // potentially-dead WasmCode objects, because wrappers don't point back
        // at a NativeModule or Isolate.
        let mut begin_1 = unordered_set_WasmCode_ptr::__Cr_begin_aca29(&raw mut (*this).potentially_dead_code_);
        let end_1 = unordered_set_WasmCode_ptr::__Cr_end_58833(&raw mut (*this).potentially_dead_code_);
        while __Cr_op_ne_T_T_abc4b::<*mut WasmCode, *mut WasmCode>(begin_1, end_1) {
            let code = *begin_1.op_deref();
            unordered_set_WasmCode_ptr::__Cr_insert_T_f4005(
                &raw mut (*(*this).current_gc_info_.op_arrow()).dead_code,
                &raw const code,
            );
            __hash_const_iterator_c6d5::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = unordered_map_Isolate_ptr_ab09::begin(&raw mut (*this).isolates_);
        let end_2 = unordered_map_Isolate_ptr_ab09::end(&raw mut (*this).isolates_);
        while !__Cr_op_eq_T_T_95895::<*mut Isolate, unique_ptr_IsolateInfo>(begin_2, end_2) {
            let entry = begin_2.op_deref() as *const pair<*mut Isolate, unique_ptr_IsolateInfo>;
            let isolate = (*entry).first;
            let gc_task = unordered_map_Isolate_ptr_a0ef::__Cr_op_index_T_91e71(
                &raw mut (*(*this).current_gc_info_.op_arrow()).outstanding_isolates,
                &raw const isolate,
            );
            if (*gc_task).is_null() {
                let mut new_task = make_unique_WasmGCForegroundTask_0(isolate);
                let _new_task = rt::guard(&raw mut new_task);
                *gc_task = new_task.get();
                TaskRunner::PostTask(
                    (*(*unordered_map_Isolate_ptr_ab09::__Cr_op_index_T_adba9(
                        &raw mut (*this).isolates_,
                        &raw const isolate,
                    ))
                    .op_arrow())
                    .foreground_task_runner
                    .op_arrow(),
                    __Cr_unique_ptr_Task_abff1::new_74fb(&raw mut new_task),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2dd05.p() }),
                );
            }
            StackGuard::RequestWasmCodeGC(Isolate::stack_guard(isolate));
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_d457>>::op_inc(&raw mut begin_2);
        }
        if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
            PrintF(
                c"[wasm-gc] Starting GC (nr %d). Number of potentially dead code objects: %zu\n".as_ptr(),
                rt::va!(
                    (*(*this).current_gc_info_.op_arrow()).gc_sequence_index as i32,
                    unordered_set_WasmCode_ptr::__Cr_size_const_25261(
                        &raw const (*(*this).current_gc_info_.op_arrow()).dead_code
                    )
                ),
            );
        }
        // Ensure that there are outstanding isolates that will eventually finish this
        // GC. If there are no outstanding isolates, we finish the GC immediately.
        Self::PotentiallyFinishCurrentGC(this);
    }

    /// Remove an isolate from the outstanding isolates of the current GC. Returns
    /// true if the isolate was still outstanding, false otherwise. Hold {mutex_}
    /// when calling this method.
    pub unsafe fn RemoveIsolateFromCurrentGC(this: *mut Self, isolate: *mut Isolate) -> bool {
        unordered_map_Isolate_ptr_a0ef::__Cr_erase_T_053dd(
            &raw mut (*(*this).current_gc_info_.op_arrow()).outstanding_isolates,
            &raw const isolate,
        ) != 0
    }

    /// Finish a GC if there are no more outstanding isolates. Hold {mutex_} when
    /// calling this method.
    pub unsafe fn PotentiallyFinishCurrentGC(this: *mut Self) {
        if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
            PrintF(
                c"[wasm-gc] Remaining dead code objects: %zu; outstanding isolates: %zu.\n".as_ptr(),
                rt::va!(
                    unordered_set_WasmCode_ptr::__Cr_size_const_25261(
                        &raw const (*(*this).current_gc_info_.op_arrow()).dead_code
                    ),
                    unordered_map_Isolate_ptr_a0ef::size(
                        &raw const (*(*this).current_gc_info_.op_arrow()).outstanding_isolates
                    )
                ),
            );
        }
        // If there are more outstanding isolates, return immediately.
        if !unordered_map_Isolate_ptr_a0ef::empty(
            &raw const (*(*this).current_gc_info_.op_arrow()).outstanding_isolates,
        ) {
            return;
        }
        // All remaining code in {current_gc_info->dead_code} is really dead.
        // Remove it from the set of potentially dead code, and decrement its
        // ref count.
        let mut num_freed: usize = 0;
        let mut dead_code = unordered_map_NativeModule_ptr_60a2::new();
        let _dead_code = rt::guard(&raw mut dead_code);
        let mut dead_import_wrappers = vector_WasmCode_ptr::new();
        let _dead_import_wrappers = rt::guard(&raw mut dead_import_wrappers);
        let mut dead_stack_wrappers = vector_WasmCode_ptr::new();
        let _dead_stack_wrappers = rt::guard(&raw mut dead_stack_wrappers);
        let range_1 = &raw mut (*(*this).current_gc_info_.op_arrow()).dead_code;
        let mut begin_1 = unordered_set_WasmCode_ptr::__Cr_begin_aca29(range_1);
        let end_1 = unordered_set_WasmCode_ptr::__Cr_end_58833(range_1);
        while __Cr_op_ne_T_T_abc4b::<*mut WasmCode, *mut WasmCode>(begin_1, end_1) {
            let code = *begin_1.op_deref();
            unordered_set_WasmCode_ptr::__Cr_erase_T_df66b(&raw mut (*this).potentially_dead_code_, &raw const code);
            if WasmCode::DecRefOnDeadCode(code) {
                let native_module = WasmCode::native_module(code);
                if !native_module.is_null() {
                    vector_WasmCode_ptr::__Cr_push_back_T_7444b(
                        unordered_map_NativeModule_ptr_60a2::__Cr_op_index_NativeModule_ptr_ref_fb064(
                            &raw mut dead_code,
                            &raw const native_module,
                        ),
                        code,
                    );
                } else if WasmCode::kind(code) == WasmCode::kWasmStackEntryWrapper {
                    vector_WasmCode_ptr::__Cr_push_back_T_7444b(&raw mut dead_stack_wrappers, code);
                } else {
                    vector_WasmCode_ptr::__Cr_push_back_T_7444b(&raw mut dead_import_wrappers, code);
                }
                num_freed = num_freed.wrapping_add(1);
            }
            __hash_const_iterator_c6d5::op_inc(&raw mut begin_1);
        }
        Self::FreeDeadCodeLocked(
            this,
            &raw const dead_code,
            &raw mut dead_import_wrappers,
            &raw mut dead_stack_wrappers,
        );
        if (*v8_flags.p()).trace_wasm_code_gc.to_bool() {
            PrintF(
                c"[wasm-gc] Found %zu dead code objects, freed %zu.\n".as_ptr(),
                rt::va!(
                    unordered_set_WasmCode_ptr::__Cr_size_const_25261(
                        &raw const (*(*this).current_gc_info_.op_arrow()).dead_code
                    ),
                    num_freed
                ),
            );
        }
        let next_gc_sequence_index = (*(*this).current_gc_info_.op_arrow()).next_gc_sequence_index;
        unique_ptr_CurrentGCInfo::reset_CurrentGCInfo_ptr(
            &raw mut (*this).current_gc_info_,
            std::ptr::null_mut::<WasmEngine_CurrentGCInfo>(),
        );
        if next_gc_sequence_index != 0 {
            Self::TriggerGC(this, next_gc_sequence_index);
        }
    }

    pub unsafe fn DecodeAllNameSections(this: *mut Self, target: *mut CanonicalTypeNamesProvider) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut begin_1 = unordered_map_NativeModule_ptr_9eca::begin(&raw mut (*this).native_modules_);
        let end_1 = unordered_map_NativeModule_ptr_9eca::end(&raw mut (*this).native_modules_);
        while !__Cr_op_eq_T_T_95895::<*mut NativeModule, unique_ptr_NativeModuleInfo>(begin_1, end_1) {
            let parts = begin_1.op_deref() as *const pair<*mut NativeModule, unique_ptr_NativeModuleInfo>;
            let native_module = __Cr_get_T_604_b0417::<*mut NativeModule, unique_ptr_NativeModuleInfo>(parts);
            CanonicalTypeNamesProvider::DecodeNames(target, *native_module);
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_c5af>>::op_inc(&raw mut begin_1);
        }
    }

    /// Returns an approximation of current off-heap memory used by this engine,
    /// excluding code space.
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        result = result.wrapping_add(CanonicalTypeNamesProvider::EstimateCurrentMemoryConsumption(
            GetCanonicalTypeNamesProvider(),
        ));
        result = result
            .wrapping_add(TypeCanonicalizer::EstimateCurrentMemoryConsumption(&raw const (*this).type_canonicalizer_));
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
            result = result.wrapping_add(ContentSize_46::<
                *mut AsyncCompileJob,
                unique_ptr_AsyncCompileJob,
                __Cr_hash_1c9ed<*mut AsyncCompileJob>,
            >(&raw const (*this).async_compile_jobs_));
            result = result.wrapping_add(
                unordered_map_08be::size(&raw const (*this).async_compile_jobs_)
                    .wrapping_mul(size_of::<AsyncCompileJob>()),
            );
            result = result.wrapping_add(ContentSize_55::<*mut WasmCode, __Cr_hash_1c9ed<*mut WasmCode>>(
                &raw const (*this).potentially_dead_code_,
            ));
            // TODO(14106): Do we care about {compilation_stats_}?
            // TODO(14106): Do we care about {code_tracer_}?

            result = result.wrapping_add(ContentSize_46::<
                *mut Isolate,
                unique_ptr_IsolateInfo,
                __Cr_hash_1c9ed<*mut Isolate>,
            >(&raw const (*this).isolates_));
            result = result.wrapping_add(
                unordered_map_Isolate_ptr_ab09::size(&raw const (*this).isolates_)
                    .wrapping_mul(size_of::<WasmEngine_IsolateInfo>()),
            );
            let mut begin_1 = unordered_map_Isolate_ptr_ab09::begin_const(&raw const (*this).isolates_);
            let end_1 = unordered_map_Isolate_ptr_ab09::end_const(&raw const (*this).isolates_);
            while !__Cr_op_eq_T_T_7a4cb::<*mut Isolate, unique_ptr_IsolateInfo>(begin_1, end_1) {
                let parts = begin_1.op_deref();
                let isolate_info = __Cr_get_T_604_94f2d::<*mut Isolate, unique_ptr_IsolateInfo>(parts);
                result = result.wrapping_add(ContentSize_55::<*mut NativeModule, __Cr_hash_1c9ed<*mut NativeModule>>(
                    &raw const (*(*isolate_info).op_arrow()).native_modules,
                ));
                result = result.wrapping_add(ContentSize_46::<
                    *mut NativeModule,
                    vector_WeakScriptHandle,
                    __Cr_hash_1c9ed<*mut NativeModule>,
                >(&raw const (*(*isolate_info).op_arrow()).scripts));
                let range_2 = &raw mut (*(*isolate_info).op_arrow()).scripts;
                let mut begin_2 = unordered_map_NativeModule_ptr_c2ff::begin(range_2);
                let end_2 = unordered_map_NativeModule_ptr_c2ff::end(range_2);
                while !__Cr_op_eq_T_T_95895::<*mut NativeModule, vector_WeakScriptHandle>(begin_2, end_2) {
                    let parts_2 = begin_2.op_deref() as *const pair<*mut NativeModule, vector_WeakScriptHandle>;
                    let script_handles = __Cr_get_T_604_94f2d::<*mut NativeModule, vector_WeakScriptHandle>(parts_2);
                    result = result.wrapping_add(ContentSize::<WeakScriptHandle>(script_handles));
                    __hash_map_iterator::<__hash_iterator<*mut __hash_node_9a30>>::op_inc(&raw mut begin_2);
                }
                result = result.wrapping_add(ContentSize_46::<
                    *mut NativeModule,
                    WasmEngine_IsolateInfo_CodeToLogPerModule,
                    __Cr_hash_1c9ed<*mut NativeModule>,
                >(&raw const (*(*isolate_info).op_arrow()).code_to_log));
                __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_d457>>::op_inc(&raw mut begin_1);
            }
            result = result.wrapping_add(ContentSize_46::<
                *mut NativeModule,
                unique_ptr_NativeModuleInfo,
                __Cr_hash_1c9ed<*mut NativeModule>,
            >(&raw const (*this).native_modules_));
            result = result.wrapping_add(
                unordered_map_NativeModule_ptr_9eca::size(&raw const (*this).native_modules_)
                    .wrapping_mul(size_of::<WasmEngine_NativeModuleInfo>()),
            );
            let mut begin_3 = unordered_map_NativeModule_ptr_9eca::begin_const(&raw const (*this).native_modules_);
            let end_3 = unordered_map_NativeModule_ptr_9eca::end_const(&raw const (*this).native_modules_);
            while !__Cr_op_eq_T_T_7a4cb::<*mut NativeModule, unique_ptr_NativeModuleInfo>(begin_3, end_3) {
                let parts_3 = begin_3.op_deref();
                let native_module = __Cr_get_T_604_b0417::<*mut NativeModule, unique_ptr_NativeModuleInfo>(parts_3);
                let native_module_info =
                    __Cr_get_T_604_94f2d::<*mut NativeModule, unique_ptr_NativeModuleInfo>(parts_3);
                result = result.wrapping_add(NativeModule::EstimateCurrentMemoryConsumption(*native_module));
                result = result.wrapping_add(ContentSize_55::<*mut Isolate, __Cr_hash_1c9ed<*mut Isolate>>(
                    &raw const (*(*native_module_info).op_arrow()).isolates,
                ));
                __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_c5af>>::op_inc(&raw mut begin_3);
            }
            if (*this).current_gc_info_.to_bool() {
                result = result.wrapping_add(size_of::<WasmEngine_CurrentGCInfo>());
                result = result.wrapping_add(ContentSize_46::<
                    *mut Isolate,
                    *mut WasmGCForegroundTask,
                    __Cr_hash_1c9ed<*mut Isolate>,
                >(
                    &raw const (*(*this).current_gc_info_.op_arrow()).outstanding_isolates
                ));
                result = result.wrapping_add(ContentSize_55::<*mut WasmCode, __Cr_hash_1c9ed<*mut WasmCode>>(
                    &raw const (*(*this).current_gc_info_.op_arrow()).dead_code,
                ));
            }
        }
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"WasmEngine: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }

    /// Print the current memory consumption estimate to standard output.
    pub unsafe fn PrintCurrentMemoryConsumptionEstimate(this: *const Self) {
        PrintF(
            c"Off-heap memory size of WasmEngine: %zu\n".as_ptr(),
            rt::va!(Self::EstimateCurrentMemoryConsumption(this)),
        );
    }

    pub unsafe fn GetDeoptsExecutedCount(this: *const Self) -> i32 {
        __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).deopts_executed_.base.base,
            memory_order_::relaxed,
        )
    }

    pub unsafe fn IncrementDeoptsExecutedCount(this: *mut Self) -> i32 {
        let previous_value =
            __Cr___atomic_base_b8bb1::<i32>::fetch_add(&raw mut (*this).deopts_executed_.base, 1, memory_order_relaxed);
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
    pub unsafe fn ctor(this: *mut Self) {
        WasmCodeManager::ctor(&raw mut (*this).code_manager);
        WasmImportWrapperCache::ctor(&raw mut (*this).import_wrapper_cache);
        WasmStackEntryWrapperCache::ctor(&raw mut (*this).stack_wrapper_cache);
        WasmEngine::ctor(&raw mut (*this).engine);
        CanonicalTypeNamesProvider::ctor(&raw mut (*this).type_names_provider);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CanonicalTypeNamesProvider::dtor(&raw mut (*this).type_names_provider);
        WasmEngine::dtor(&raw mut (*this).engine);
        WasmStackEntryWrapperCache::dtor(&raw mut (*this).stack_wrapper_cache);
        WasmImportWrapperCache::dtor(&raw mut (*this).import_wrapper_cache);
        WasmCodeManager::dtor(&raw mut (*this).code_manager);
    }
}

pub static global_wasm_state: rt::Global<*mut GlobalWasmState> =
    rt::Global::new(std::ptr::null_mut::<GlobalWasmState>());

impl WasmEngine {
    /// Call on process start and exit.
    pub unsafe fn InitializeOncePerProcess() {
        let p_1 = rt::operator_new(size_of::<GlobalWasmState>()) as *mut GlobalWasmState;
        *p_1 = rt::zeroed!(GlobalWasmState);
        GlobalWasmState::ctor(p_1);
        *global_wasm_state.p() = p_1;
        WasmCodePointerTable::Initialize(GetProcessWideWasmCodePointerTable());
    }

    pub unsafe fn GlobalTearDown() {
        // Note: This can be called multiple times in a row (see
        // test-api/InitializeAndDisposeMultiple). This is fine, as
        // {global_wasm_state} will be nullptr then.
        let p_1 = *global_wasm_state.p();
        if !p_1.is_null() {
            GlobalWasmState::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        *global_wasm_state.p() = std::ptr::null_mut::<GlobalWasmState>();
        WasmCodePointerTable::TearDown(GetProcessWideWasmCodePointerTable());
    }
}

pub unsafe fn GetWasmEngine() -> *mut WasmEngine { &raw mut (**global_wasm_state.p()).engine }

pub unsafe fn GetWasmCodeManager() -> *mut WasmCodeManager { &raw mut (**global_wasm_state.p()).code_manager }

pub unsafe fn GetWasmImportWrapperCache() -> *mut WasmImportWrapperCache {
    &raw mut (**global_wasm_state.p()).import_wrapper_cache
}

pub unsafe fn GetWasmStackEntryWrapperCache() -> *mut WasmStackEntryWrapperCache {
    &raw mut (**global_wasm_state.p()).stack_wrapper_cache
}

pub unsafe fn GetCanonicalTypeNamesProvider() -> *mut CanonicalTypeNamesProvider {
    &raw mut (**global_wasm_state.p()).type_names_provider
}

/// {max_mem_pages} is declared in wasm-limits.h.
pub unsafe fn max_mem32_pages() -> u32 {
    (kV8MaxWasmMemory32Pages as u32).min((*v8_flags.p()).wasm_max_mem_pages.value())
}

pub unsafe fn max_mem64_pages() -> u32 {
    (kV8MaxWasmMemory64Pages as u32).min((*v8_flags.p()).wasm_max_mem_pages.value())
}

/// {max_table_size} is declared in wasm-limits.h.
pub unsafe fn max_table_size() -> u32 { (kV8MaxWasmTableSize as u32).min((*v8_flags.p()).wasm_max_table_size.value()) }

/// {max_table_init_entries} is declared in wasm-limits.h.
pub unsafe fn max_table_init_entries() -> u32 {
    (kV8MaxWasmTableInitEntries as u32).min((*v8_flags.p()).wasm_max_table_size.value())
}

/// {max_module_size} is declared in wasm-limits.h.
pub unsafe fn max_module_size() -> usize {
    // Clamp the value of --wasm-max-module-size between 16 and the maximum
    // that the implementation supports.
    let kMin: usize = 16;
    let kMax = kV8MaxWasmModuleSize;
    rt::clamp((*v8_flags.p()).wasm_max_module_size.value(), kMin, kMax)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationResultResolver_vtable {
    pub OnCompilationSucceeded: unsafe fn(*mut CompilationResultResolver, usize),
    pub OnCompilationFailed: unsafe fn(*mut CompilationResultResolver, usize),
    pub destroy: unsafe fn(*mut CompilationResultResolver),
    pub delete: unsafe fn(*mut CompilationResultResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationResultResolver {
    pub vptr: *const rt::Table,
}

pub static CompilationResultResolver_VTABLE: rt::Const<(rt::VTable<CompilationResultResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilationResultResolver_vtable {
            OnCompilationSucceeded: |p0, p1| rt::pure_virtual(),
            OnCompilationFailed: |p0, p1| rt::pure_virtual(),
            destroy: CompilationResultResolver::dtor,
            delete: |p0| unsafe {
                CompilationResultResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl CompilationResultResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const CompilationResultResolver_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiationResultResolver_vtable {
    pub OnInstantiationSucceeded: unsafe fn(*mut InstantiationResultResolver, usize),
    pub OnInstantiationFailed: unsafe fn(*mut InstantiationResultResolver, usize),
    pub destroy: unsafe fn(*mut InstantiationResultResolver),
    pub delete: unsafe fn(*mut InstantiationResultResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstantiationResultResolver {
    pub vptr: *const rt::Table,
}

pub static InstantiationResultResolver_VTABLE: rt::Const<(rt::VTable<InstantiationResultResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InstantiationResultResolver_vtable {
            OnInstantiationSucceeded: |p0, p1| rt::pure_virtual(),
            OnInstantiationFailed: |p0, p1| rt::pure_virtual(),
            destroy: InstantiationResultResolver::dtor,
            delete: |p0| unsafe {
                InstantiationResultResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl InstantiationResultResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const InstantiationResultResolver_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Native modules cached by their wire bytes and compile-time imports.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleCache {
    /// Each key points to the corresponding native module's wire bytes, so they
    /// should always be valid as long as the native module is alive.  When
    /// the native module dies, {FreeNativeModule} deletes the entry from the
    /// map, so that we do not leave any dangling key pointing to an expired
    /// weak_ptr. This also serves as a way to regularly clean up the map, which
    /// would otherwise accumulate expired entries.
    /// A {nullopt} value is inserted to indicate that this native module is
    /// currently being created in some thread, and that other threads should wait
    /// before trying to get it from the cache.
    /// By contrast, an expired {weak_ptr} indicates that the native module died
    /// and will soon be cleaned up from the cache.
    pub map_: map_Key_20a9,
    pub mutex_: Mutex,
    /// This condition variable is used to synchronize threads compiling the same
    /// module. Only one thread will create the {NativeModule}. Other threads
    /// will wait on this variable until the first thread wakes them up.
    pub cache_cv_: ConditionVariable,
}

impl NativeModuleCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_Key_20a9::ctor(&raw mut (*this).map_);
        Mutex::ctor(&raw mut (*this).mutex_);
        ConditionVariable::ctor(&raw mut (*this).cache_cv_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionVariable::dtor(&raw mut (*this).cache_cv_);
        Mutex::dtor(&raw mut (*this).mutex_);
        map_Key_20a9::__Cr_dtor_7621f(&raw mut (*this).map_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeModuleCache_Key {
    /// Store the prefix hash as part of the key for faster lookup, and to
    /// quickly check existing prefixes for streaming compilation.
    pub prefix_hash: usize,
    pub enabled_features: WasmEnabledFeatures,
    pub compile_imports: CompileTimeImports,
    pub bytes: base_Vector_d161b<u8>,
}

impl rt::Destroy for NativeModuleCache_Key {
    #[inline(always)]
    unsafe fn destroy(this: *mut NativeModuleCache_Key) { NativeModuleCache_Key::dtor(this) }
}

impl NativeModuleCache_Key {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).prefix_hash = (*p1).prefix_hash;
        (*this).enabled_features = (*p1).enabled_features;
        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(
            &raw mut (*this).compile_imports,
            &raw const (*p1).compile_imports,
        );
        (*this).bytes = (*p1).bytes;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileTimeImports::dtor(&raw mut (*this).compile_imports); }

    #[inline]
    pub unsafe fn ctor_usize(
        this: *mut Self,
        prefix_hash: usize,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        bytes: *const base_Vector_d161b<u8>,
    ) {
        (*this).prefix_hash = prefix_hash;
        (*this).enabled_features = enabled_features;
        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(&raw mut (*this).compile_imports, compile_imports);
        (*this).bytes = *bytes;
    }

    #[inline]
    pub unsafe fn op_lt(this: *const Self, other: *const Self) -> bool {
        if (*this).prefix_hash != (*other).prefix_hash {
            // Streaming keys have empty bytes, so we only check this invariant
            // when both keys have full bytes.
            return (*this).prefix_hash < (*other).prefix_hash;
        }
        if (*this).bytes.size() != (*other).bytes.size() {
            return (*this).bytes.size() < (*other).bytes.size();
        }
        let cmp = (*this).enabled_features.base.op_cmp((*other).enabled_features.base);
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(cmp, _CmpUnspecifiedParam { _empty: 0 });
        }
        let cmp = CompileTimeImports::op_cmp(&raw const (*this).compile_imports, &raw const (*other).compile_imports);
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(cmp, _CmpUnspecifiedParam { _empty: 0 });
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

/// The central data structure that represents an engine instance capable of
/// loading, instantiating, and executing Wasm code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmEngine {
    pub allocator_: TracingAccountingAllocator,
    pub next_compilation_id_: atomic_i32,
    /// Counter for number of times a deopt was executed.
    pub deopts_executed_: atomic_i32,
    pub type_canonicalizer_: TypeCanonicalizer,
    pub call_descriptors_: WasmCallDescriptors,
    /// This mutex protects all information which is mutated concurrently or
    /// fields that are initialized lazily on the first access.
    pub mutex_: Mutex,
    //
    // Protected by {mutex_}:
    /// We use an AsyncCompileJob as the key for itself so that we can delete the
    /// job from the map when it is finished.
    pub async_compile_jobs_: unordered_map_08be,
    pub compilation_stats_: shared_ptr<CompilationStatistics, *mut CompilationStatistics>,
    pub code_tracer_: unique_ptr_CodeTracer,
    /// Set of isolates which use this WasmEngine.
    pub isolates_: unordered_map_Isolate_ptr_ab09,
    /// Set of native modules managed by this engine.
    pub native_modules_: unordered_map_NativeModule_ptr_9eca,
    pub operations_barrier_: shared_ptr<OperationsBarrier, *mut OperationsBarrier>,
    /// Store the number of isolates which have code logging enabled. This is then
    /// used for a fast-path to avoid taking the mutex and iterating Isolates.
    pub num_isolates_with_code_logging_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Size of code that became dead since the last GC. If this exceeds a certain
    /// threshold, a new GC is triggered.
    pub new_potentially_dead_code_size_: usize,
    /// Set of potentially dead code. This set holds one ref for each code object,
    /// until code is detected to be really dead. At that point, the ref count is
    /// decremented and code is removed from the set.
    pub potentially_dead_code_: unordered_set_WasmCode_ptr,
    pub num_code_gcs_triggered_: i8,
    /// If an engine-wide GC is currently running, this pointer stores information
    /// about that.
    pub current_gc_info_: unique_ptr_CurrentGCInfo,
    pub native_module_cache_: NativeModuleCache,
}

impl WasmEngine {
    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut AccountingAllocator {
        &raw mut (*this).allocator_ as *mut AccountingAllocator
    }

    #[inline]
    pub unsafe fn type_canonicalizer(this: *mut Self) -> *mut TypeCanonicalizer { &raw mut (*this).type_canonicalizer_ }

    #[inline]
    pub unsafe fn call_descriptors(this: *mut Self) -> *mut WasmCallDescriptors { &raw mut (*this).call_descriptors_ }

    /// Set the {had_nondeterminism_} flag.
    #[inline]
    pub unsafe fn set_had_nondeterminism() {
        __atomic_base_bool_0::store(
            WasmEngine_had_nondeterminism_.p() as *mut __atomic_base_bool_0,
            true,
            memory_order_relaxed,
        );
    }

    /// Clear the {had_nondeterminism_} flag and return whether nondeterminism was
    /// detected before clearing.
    #[inline]
    pub unsafe fn clear_nondeterminism() -> bool {
        __atomic_base_bool_0::exchange(
            WasmEngine_had_nondeterminism_.p() as *mut __atomic_base_bool_0,
            false,
            memory_order_relaxed,
        )
    }
}
