// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-data.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{HandleScopeData, Internals, NULL_ADDRESS};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::enum_set::CpuFeatureSet;
use crate::src::base::flags::{FlagsIsolateExecutionModeFlag, IsolateMarkingFlags, bitand};
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::x64::constants_x64::ROOT_REGISTER_BIAS;
use crate::src::common::globals::{
    DOUBLE_SIZE, INT32_SIZE, IsolateExecutionModeFlag, IsolateMarkingFlag, SIZET_SIZE, SYSTEM_POINTER_SIZE,
    UINT64_SIZE, UINT8_SIZE, bitor,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::{FAST_C_CALL_ALIGNMENT_PADDING_COUNT, IsolateFieldId};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::Handle;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::allocation_site::AllocationSiteCache;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::utils::detachable_vector::{CAPACITY_OFFSET, DATA_OFFSET, SIZE_OFFSET};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::wasm_objects::WasmSuspenderObject;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBuiltinDispatchHandleRoot {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSBuiltinDispatchHandleRootIdx {
    ProxyRevoke,
    AsyncFromSyncIteratorCloseSyncAndRethrow,
    AsyncFunctionAwaitRejectClosure,
    AsyncFunctionAwaitResolveClosure,
    AsyncGeneratorAwaitRejectClosure,
    AsyncGeneratorAwaitResolveClosure,
    AsyncGeneratorYieldWithAwaitResolveClosure,
    AsyncGeneratorReturnClosedResolveClosure,
    AsyncGeneratorReturnClosedRejectClosure,
    AsyncGeneratorReturnResolveClosure,
    AsyncIteratorValueUnwrap,
    ArrayFromAsyncArrayLikeOnFulfilled,
    ArrayFromAsyncArrayLikeOnRejected,
    ArrayFromAsyncIterableOnFulfilled,
    ArrayFromAsyncIterableOnRejected,
    PromiseCapabilityDefaultResolve,
    PromiseCapabilityDefaultReject,
    PromiseGetCapabilitiesExecutor,
    PromiseAllSettledResolveElementClosure,
    PromiseAllSettledRejectElementClosure,
    PromiseAllResolveElementClosure,
    PromiseAnyRejectElementClosure,
    PromiseThrowerFinally,
    PromiseValueThunkFinally,
    PromiseThenFinally,
    PromiseCatchFinally,
    ShadowRealmImportValueFulfilled,
    AsyncIteratorPrototypeAsyncDisposeResolveClosure,
    Count,
}

impl JSBuiltinDispatchHandleRootIdx {
    pub const FIRST: Self = Self::ProxyRevoke;
}

impl JSBuiltinDispatchHandleRootIdx {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Count as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSBuiltinDispatchHandleRoot {
    #[inline]
    pub unsafe fn to_builtin(idx: JSBuiltinDispatchHandleRootIdx) -> Builtin {
        *array::<Builtin, 28>::index_mut(
            &mut array::<Builtin, 28> {
                __elems: [
                    builtin::ProxyRevoke,
                    builtin::AsyncFromSyncIteratorCloseSyncAndRethrow,
                    builtin::AsyncFunctionAwaitRejectClosure,
                    builtin::AsyncFunctionAwaitResolveClosure,
                    builtin::AsyncGeneratorAwaitRejectClosure,
                    builtin::AsyncGeneratorAwaitResolveClosure,
                    builtin::AsyncGeneratorYieldWithAwaitResolveClosure,
                    builtin::AsyncGeneratorReturnClosedResolveClosure,
                    builtin::AsyncGeneratorReturnClosedRejectClosure,
                    builtin::AsyncGeneratorReturnResolveClosure,
                    builtin::AsyncIteratorValueUnwrap,
                    builtin::ArrayFromAsyncArrayLikeOnFulfilled,
                    builtin::ArrayFromAsyncArrayLikeOnRejected,
                    builtin::ArrayFromAsyncIterableOnFulfilled,
                    builtin::ArrayFromAsyncIterableOnRejected,
                    builtin::PromiseCapabilityDefaultResolve,
                    builtin::PromiseCapabilityDefaultReject,
                    builtin::PromiseGetCapabilitiesExecutor,
                    builtin::PromiseAllSettledResolveElementClosure,
                    builtin::PromiseAllSettledRejectElementClosure,
                    builtin::PromiseAllResolveElementClosure,
                    builtin::PromiseAnyRejectElementClosure,
                    builtin::PromiseThrowerFinally,
                    builtin::PromiseValueThunkFinally,
                    builtin::PromiseThenFinally,
                    builtin::PromiseCatchFinally,
                    builtin::ShadowRealmImportValueFulfilled,
                    builtin::AsyncIteratorPrototypeAsyncDisposeResolveClosure,
                ],
            },
            idx as usize,
        )
    }

    #[inline]
    pub unsafe fn to_idx(builtin: Builtin) -> JSBuiltinDispatchHandleRootIdx {
        match builtin {
            builtin::ProxyRevoke => JSBuiltinDispatchHandleRootIdx::ProxyRevoke,
            builtin::AsyncFromSyncIteratorCloseSyncAndRethrow => {
                JSBuiltinDispatchHandleRootIdx::AsyncFromSyncIteratorCloseSyncAndRethrow
            }
            builtin::AsyncFunctionAwaitRejectClosure => JSBuiltinDispatchHandleRootIdx::AsyncFunctionAwaitRejectClosure,
            builtin::AsyncFunctionAwaitResolveClosure => {
                JSBuiltinDispatchHandleRootIdx::AsyncFunctionAwaitResolveClosure
            }
            builtin::AsyncGeneratorAwaitRejectClosure => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorAwaitRejectClosure
            }
            builtin::AsyncGeneratorAwaitResolveClosure => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorAwaitResolveClosure
            }
            builtin::AsyncGeneratorYieldWithAwaitResolveClosure => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorYieldWithAwaitResolveClosure
            }
            builtin::AsyncGeneratorReturnClosedResolveClosure => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorReturnClosedResolveClosure
            }
            builtin::AsyncGeneratorReturnClosedRejectClosure => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorReturnClosedRejectClosure
            }
            builtin::AsyncGeneratorReturnResolveClosure => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorReturnResolveClosure
            }
            builtin::AsyncIteratorValueUnwrap => JSBuiltinDispatchHandleRootIdx::AsyncIteratorValueUnwrap,
            builtin::ArrayFromAsyncArrayLikeOnFulfilled => {
                JSBuiltinDispatchHandleRootIdx::ArrayFromAsyncArrayLikeOnFulfilled
            }
            builtin::ArrayFromAsyncArrayLikeOnRejected => {
                JSBuiltinDispatchHandleRootIdx::ArrayFromAsyncArrayLikeOnRejected
            }
            builtin::ArrayFromAsyncIterableOnFulfilled => {
                JSBuiltinDispatchHandleRootIdx::ArrayFromAsyncIterableOnFulfilled
            }
            builtin::ArrayFromAsyncIterableOnRejected => {
                JSBuiltinDispatchHandleRootIdx::ArrayFromAsyncIterableOnRejected
            }
            builtin::PromiseCapabilityDefaultResolve => JSBuiltinDispatchHandleRootIdx::PromiseCapabilityDefaultResolve,
            builtin::PromiseCapabilityDefaultReject => JSBuiltinDispatchHandleRootIdx::PromiseCapabilityDefaultReject,
            builtin::PromiseGetCapabilitiesExecutor => JSBuiltinDispatchHandleRootIdx::PromiseGetCapabilitiesExecutor,
            builtin::PromiseAllSettledResolveElementClosure => {
                JSBuiltinDispatchHandleRootIdx::PromiseAllSettledResolveElementClosure
            }
            builtin::PromiseAllSettledRejectElementClosure => {
                JSBuiltinDispatchHandleRootIdx::PromiseAllSettledRejectElementClosure
            }
            builtin::PromiseAllResolveElementClosure => JSBuiltinDispatchHandleRootIdx::PromiseAllResolveElementClosure,
            builtin::PromiseAnyRejectElementClosure => JSBuiltinDispatchHandleRootIdx::PromiseAnyRejectElementClosure,
            builtin::PromiseThrowerFinally => JSBuiltinDispatchHandleRootIdx::PromiseThrowerFinally,
            builtin::PromiseValueThunkFinally => JSBuiltinDispatchHandleRootIdx::PromiseValueThunkFinally,
            builtin::PromiseThenFinally => JSBuiltinDispatchHandleRootIdx::PromiseThenFinally,
            builtin::PromiseCatchFinally => JSBuiltinDispatchHandleRootIdx::PromiseCatchFinally,
            builtin::ShadowRealmImportValueFulfilled => JSBuiltinDispatchHandleRootIdx::ShadowRealmImportValueFulfilled,
            builtin::AsyncIteratorPrototypeAsyncDisposeResolveClosure => {
                JSBuiltinDispatchHandleRootIdx::AsyncIteratorPrototypeAsyncDisposeResolveClosure
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn to_idx_root_index(root_idx: RootIndex) -> JSBuiltinDispatchHandleRootIdx {
        match root_idx {
            RootIndex::ProxyRevokeSharedFun => JSBuiltinDispatchHandleRootIdx::ProxyRevoke,
            RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncFromSyncIteratorCloseSyncAndRethrow
            }
            RootIndex::AsyncFunctionAwaitRejectClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncFunctionAwaitRejectClosure
            }
            RootIndex::AsyncFunctionAwaitResolveClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncFunctionAwaitResolveClosure
            }
            RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorAwaitRejectClosure
            }
            RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorAwaitResolveClosure
            }
            RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorYieldWithAwaitResolveClosure
            }
            RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorReturnClosedResolveClosure
            }
            RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorReturnClosedRejectClosure
            }
            RootIndex::AsyncGeneratorReturnResolveClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncGeneratorReturnResolveClosure
            }
            RootIndex::AsyncIteratorValueUnwrapSharedFun => JSBuiltinDispatchHandleRootIdx::AsyncIteratorValueUnwrap,
            RootIndex::ArrayFromAsyncArrayLikeOnFulfilledSharedFun => {
                JSBuiltinDispatchHandleRootIdx::ArrayFromAsyncArrayLikeOnFulfilled
            }
            RootIndex::ArrayFromAsyncArrayLikeOnRejectedSharedFun => {
                JSBuiltinDispatchHandleRootIdx::ArrayFromAsyncArrayLikeOnRejected
            }
            RootIndex::ArrayFromAsyncIterableOnFulfilledSharedFun => {
                JSBuiltinDispatchHandleRootIdx::ArrayFromAsyncIterableOnFulfilled
            }
            RootIndex::ArrayFromAsyncIterableOnRejectedSharedFun => {
                JSBuiltinDispatchHandleRootIdx::ArrayFromAsyncIterableOnRejected
            }
            RootIndex::PromiseCapabilityDefaultResolveSharedFun => {
                JSBuiltinDispatchHandleRootIdx::PromiseCapabilityDefaultResolve
            }
            RootIndex::PromiseCapabilityDefaultRejectSharedFun => {
                JSBuiltinDispatchHandleRootIdx::PromiseCapabilityDefaultReject
            }
            RootIndex::PromiseGetCapabilitiesExecutorSharedFun => {
                JSBuiltinDispatchHandleRootIdx::PromiseGetCapabilitiesExecutor
            }
            RootIndex::PromiseAllSettledResolveElementClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::PromiseAllSettledResolveElementClosure
            }
            RootIndex::PromiseAllSettledRejectElementClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::PromiseAllSettledRejectElementClosure
            }
            RootIndex::PromiseAllResolveElementClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::PromiseAllResolveElementClosure
            }
            RootIndex::PromiseAnyRejectElementClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::PromiseAnyRejectElementClosure
            }
            RootIndex::PromiseThrowerFinallySharedFun => JSBuiltinDispatchHandleRootIdx::PromiseThrowerFinally,
            RootIndex::PromiseValueThunkFinallySharedFun => JSBuiltinDispatchHandleRootIdx::PromiseValueThunkFinally,
            RootIndex::PromiseThenFinallySharedFun => JSBuiltinDispatchHandleRootIdx::PromiseThenFinally,
            RootIndex::PromiseCatchFinallySharedFun => JSBuiltinDispatchHandleRootIdx::PromiseCatchFinally,
            RootIndex::ShadowRealmImportValueFulfilledSharedFun => {
                JSBuiltinDispatchHandleRootIdx::ShadowRealmImportValueFulfilled
            }
            RootIndex::AsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun => {
                JSBuiltinDispatchHandleRootIdx::AsyncIteratorPrototypeAsyncDisposeResolveClosure
            }
            _ => unreachable!(),
        }
    }
}

/// This class contains a collection of data accessible from both C++ runtime
/// and compiled code (including builtins, interpreter bytecode handlers and
/// optimized code). The compiled code accesses the isolate data fields
/// indirectly via the root register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateData {
    pub cage_base: usize,
    /// Fields related to the system and JS stack. In particular, this contains
    /// the stack limit used by stack checks in generated code.
    pub stack_guard: StackGuard,
    //
    // Hot flags that are regularly checked.
    /// These flags are regularly checked by write barriers.
    pub is_marking_flag: IsolateMarkingFlags,
    pub is_marking_flag_padding: u8,
    pub is_shared_space_isolate_flag: u8,
    pub uses_shared_heap_flag: u8,
    /// Storage for is_profiling and should_check_side_effects booleans.
    /// This value is checked on every API callback/getter call.
    pub execution_mode: FlagsIsolateExecutionModeFlag,
    //
    // Not super hot flags, which are put here because we have to align the
    // builtin entry table to SYSTEM_POINTER_SIZE anyway.
    /// Whether the StackFrameIteratorForProfiler can successfully iterate the
    /// current stack. The only valid values are 0 or 1.
    pub stack_is_iterable: u8,
    /// Field to pass value for error throwing builtins. Currently, it is used to
    /// pass the type of the `Dataview` operation to print out operation's name in
    /// case of an error.
    pub error_message_param: u8,
    /// Whether we are using set_prototype_properties together with LazyClosures.
    pub has_lazy_closures: u8,
    /// Ensure the following tables are kSystemPointerSize-byte aligned.
    pub tables_alignment_padding: [u8; IsolateData::TABLES_ALIGNMENT_PADDING_SIZE as usize],
    /// A pointer to the static offsets vector (used to pass results from the
    /// irregexp engine to the rest of V8), or nullptr if the static offsets
    /// vector is currently in use.
    pub regexp_static_result_offsets_vector: *mut i32,
    /// Tier 0 tables. See also builtin_entry_table and builtin_table.
    pub builtin_tier0_entry_table: [usize; crate::builtin_definitions::TIER0_COUNT as usize],
    pub builtin_tier0_table: [usize; crate::builtin_definitions::TIER0_COUNT as usize],
    pub new_allocation_info: LinearAllocationArea,
    pub old_allocation_info: LinearAllocationArea,
    pub last_young_allocation: usize,
    /// Aligns fast_c_call_XXX fields so that they stay in the same CPU cache line.
    pub fast_c_call_alignment_padding: [usize; FAST_C_CALL_ALIGNMENT_PADDING_COUNT as usize],
    /// The FP and PC that are saved right before MacroAssembler::call_c_function.
    pub fast_c_call_caller_pc: usize,
    pub fast_c_call_caller_fp: usize,
    /// The address of the fast API callback right before it's executed from
    /// generated code.
    pub fast_api_call_target: usize,
    /// Used for implementation of LongTaskStats. Counts the number of potential
    /// long tasks.
    pub long_task_stats_counter: usize,
    pub thread_local_top: ThreadLocalTop,
    pub handle_scope_data: HandleScopeData,
    pub handle_scope_implementer: HandleScopeImplementer,
    /// These fields are accessed through the API, offsets must be kept in sync
    /// with v8::internal::Internals (in include/v8-internal.h) constants. The
    /// layout consistency is verified in Isolate::check_isolate_layout() using
    /// runtime checks.
    pub embedder_data: [*mut rt::c_void; Internals::NUM_ISOLATE_DATA_SLOTS as usize],
    // Tables containing pointers to objects outside of the V8 sandbox.
    pub external_pointer_table: ExternalPointerTable,
    pub shared_external_pointer_table: *mut ExternalPointerTable,
    pub cpp_heap_pointer_table: CppHeapPointerTable,
    pub trusted_cage_base: usize,
    pub trusted_pointer_table: TrustedPointerTable,
    pub shared_trusted_pointer_table: *mut TrustedPointerTable,
    pub trusted_pointer_publishing_scope: *mut TrustedPointerPublishingScope,
    pub js_dispatch_table: JSDispatchTable,
    /// This is a storage for an additional argument for the Api callback thunk
    /// functions, see invoke_accessor_getter_callback and invoke_function_callback.
    pub api_callback_thunk_argument: usize,
    /// Storage for an additional (untagged) argument for
    /// Runtime::kRegExpExecInternal2, required since runtime functions only
    /// accept tagged arguments.
    pub regexp_exec_vector_argument: usize,
    /// This is data that should be preserved on newly created continuations.
    pub continuation_preserved_embedder_data: TaggedObject,
    /// Cache for enqueue_microtask: avoids the NativeContext → EPT →
    /// MicrotaskQueue chain when the same NativeContext is seen repeatedly.
    /// Set lazily by enqueue_microtask, cleared at the end of run_microtasks.
    pub current_microtask_queue: *mut MicrotaskQueue,
    pub current_microtask_native_context: TaggedObject,
    /// Pointer to the direct-mapped AllocationSiteCache owned by Isolate (cleared
    /// on every GC prologue) for JSArray elements transition tracking.
    pub allocation_site_cache: *mut AllocationSiteCache,
    pub roots_table: RootsTable,
    pub external_reference_table: ExternalReferenceTable,
    /// The entry points for builtins. This corresponds to
    /// InstructionStream::instruction_start() for each InstructionStream object in
    /// the builtins table below. The entry table is in IsolateData for easy access
    /// through ROOT_REGISTER.
    pub builtin_entry_table: [usize; crate::builtin_definitions::COUNT as usize],
    /// The entries in this array are tagged pointers to Code objects.
    pub builtin_table: [usize; crate::builtin_definitions::COUNT as usize],
    pub active_stack: *mut StackMemory,
    pub active_suspender: Tagged<WasmSuspenderObject>,
    /// Stamp value which is increased on every
    /// v8::Isolate::date_time_configuration_change_notification(..).
    pub date_cache_stamp: i32,
    /// Boolean value indicating that DateCache is used (i.e. JSDate instances
    /// were created in this Isolate).
    pub is_date_cache_used: u8,
    pub default_locale_may_require_special_case_mapping: u8,
    /// Padding for aligning raw_arguments.
    pub raw_arguments_padding: [u8; IsolateData::RAW_ARGUMENTS_PADDING_SIZE as usize],
    /// Storage for raw values passed from CSA/Torque to runtime functions.
    pub raw_arguments: [RawArgument; 2],
    /// Counts deopt points if deopt_every_n_times is enabled.
    pub stress_deopt_count: usize,
    /// Cache of CpuFeatures::supported_features() for easy access from generated
    /// code.
    pub cpu_features: CpuFeatureSet,
    /// Ensure the size is 8-byte aligned in order to make alignment of the field
    /// following the IsolateData field predictable. This solves the issue with
    /// C++ compilers for 32-bit platforms which are not consistent at aligning
    /// int64_t fields.
    pub trailing_padding: [u8; IsolateData::TRAILING_PADDING_SIZE as usize],
}
const _: () = assert!(size_of::<FlagsIsolateExecutionModeFlag>() == 1);
const _: () = assert!(offset_of!(IsolateData, cage_base) == IsolateData::CAGE_BASE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, stack_guard) == IsolateData::STACK_GUARD_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, is_marking_flag) == IsolateData::IS_MARKING_FLAG_OFFSET as usize);
const _: () =
    assert!(offset_of!(IsolateData, is_marking_flag_padding) == IsolateData::IS_MARKING_FLAG_PADDING_OFFSET as usize);
const _: () = assert!(
    offset_of!(IsolateData, is_shared_space_isolate_flag) == IsolateData::IS_SHARED_SPACE_ISOLATE_FLAG_OFFSET as usize
);
const _: () =
    assert!(offset_of!(IsolateData, uses_shared_heap_flag) == IsolateData::USES_SHARED_HEAP_FLAG_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, execution_mode) == IsolateData::EXECUTION_MODE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, stack_is_iterable) == IsolateData::STACK_IS_ITERABLE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, error_message_param) == IsolateData::ERROR_MESSAGE_PARAM_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, has_lazy_closures) == IsolateData::HAS_LAZY_CLOSURES_OFFSET as usize);
const _: () =
    assert!(offset_of!(IsolateData, tables_alignment_padding) == IsolateData::TABLES_ALIGNMENT_PADDING_OFFSET as usize);
const _: () = assert!(
    offset_of!(IsolateData, regexp_static_result_offsets_vector)
        == IsolateData::REGEXP_STATIC_RESULT_OFFSETS_VECTOR_OFFSET as usize
);
const _: () = assert!(
    offset_of!(IsolateData, builtin_tier0_entry_table) == IsolateData::BUILTIN_TIER0_ENTRY_TABLE_OFFSET as usize
);
const _: () =
    assert!(offset_of!(IsolateData, builtin_tier0_table) == IsolateData::BUILTINS_TIER0_TABLE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, new_allocation_info) == IsolateData::NEW_ALLOCATION_INFO_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, old_allocation_info) == IsolateData::OLD_ALLOCATION_INFO_OFFSET as usize);
const _: () =
    assert!(offset_of!(IsolateData, last_young_allocation) == IsolateData::LAST_YOUNG_ALLOCATION_OFFSET as usize);
const _: () = assert!(
    offset_of!(IsolateData, fast_c_call_alignment_padding)
        == IsolateData::KK_FAST_C_CALL_ALIGNMENT_PADDING_OFFSET_OFFSET as usize
);
const _: () =
    assert!(offset_of!(IsolateData, fast_api_call_target) == IsolateData::FAST_API_CALL_TARGET_OFFSET as usize);
const _: () =
    assert!(offset_of!(IsolateData, long_task_stats_counter) == IsolateData::LONG_TASK_STATS_COUNTER_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, thread_local_top) == IsolateData::THREAD_LOCAL_TOP_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, handle_scope_data) == IsolateData::HANDLE_SCOPE_DATA_OFFSET as usize);
const _: () =
    assert!(offset_of!(IsolateData, handle_scope_implementer) == IsolateData::HANDLE_SCOPE_IMPLEMENTER_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, embedder_data) == IsolateData::EMBEDDER_DATA_OFFSET as usize);
const _: () =
    assert!(offset_of!(IsolateData, external_pointer_table) == IsolateData::EXTERNAL_POINTER_TABLE_OFFSET as usize);
const _: () = assert!(
    offset_of!(IsolateData, shared_external_pointer_table)
        == IsolateData::SHARED_EXTERNAL_POINTER_TABLE_OFFSET as usize
);
const _: () =
    assert!(offset_of!(IsolateData, cpp_heap_pointer_table) == IsolateData::CPP_HEAP_POINTER_TABLE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, trusted_cage_base) == IsolateData::TRUSTED_CAGE_BASE_OFFSET as usize);
const _: () =
    assert!(offset_of!(IsolateData, trusted_pointer_table) == IsolateData::TRUSTED_POINTER_TABLE_OFFSET as usize);
const _: () = assert!(
    offset_of!(IsolateData, shared_trusted_pointer_table) == IsolateData::SHARED_TRUSTED_POINTER_TABLE_OFFSET as usize
);
const _: () = assert!(
    offset_of!(IsolateData, trusted_pointer_publishing_scope)
        == IsolateData::TRUSTED_POINTER_PUBLISHING_SCOPE_OFFSET as usize
);
const _: () = assert!(offset_of!(IsolateData, js_dispatch_table) == IsolateData::JS_DISPATCH_TABLE_OFFSET as usize);
const _: () = assert!(
    offset_of!(IsolateData, api_callback_thunk_argument) == IsolateData::API_CALLBACK_THUNK_ARGUMENT_OFFSET as usize
);
const _: () = assert!(
    offset_of!(IsolateData, regexp_exec_vector_argument) == IsolateData::REGEXP_EXEC_VECTOR_ARGUMENT_OFFSET as usize
);
const _: () = assert!(
    offset_of!(IsolateData, continuation_preserved_embedder_data)
        == IsolateData::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET as usize
);
const _: () =
    assert!(offset_of!(IsolateData, current_microtask_queue) == IsolateData::CURRENT_MICROTASK_QUEUE_OFFSET as usize);
const _: () = assert!(
    offset_of!(IsolateData, current_microtask_native_context)
        == IsolateData::CURRENT_MICROTASK_NATIVE_CONTEXT_OFFSET as usize
);
const _: () =
    assert!(offset_of!(IsolateData, allocation_site_cache) == IsolateData::ALLOCATION_SITE_CACHE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, roots_table) == IsolateData::ROOTS_TABLE_OFFSET as usize);
const _: () =
    assert!(offset_of!(IsolateData, external_reference_table) == IsolateData::EXTERNAL_REFERENCE_TABLE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, builtin_entry_table) == IsolateData::BUILTIN_ENTRY_TABLE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, builtin_table) == IsolateData::BUILTIN_TABLE_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, active_stack) == IsolateData::ACTIVE_STACK_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, active_suspender) == IsolateData::ACTIVE_SUSPENDER_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, date_cache_stamp) == IsolateData::DATE_CACHE_STAMP_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, is_date_cache_used) == IsolateData::IS_DATE_CACHE_USED_OFFSET as usize);
const _: () = assert!(
    offset_of!(IsolateData, default_locale_may_require_special_case_mapping)
        == IsolateData::DEFAULT_LOCALE_MAY_REQUIRE_SPECIAL_CASE_MAPPING_OFFSET as usize
);
const _: () =
    assert!(offset_of!(IsolateData, raw_arguments_padding) == IsolateData::RAW_ARGUMENTS_PADDING_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, raw_arguments) == IsolateData::RAW_ARGUMENTS_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, stress_deopt_count) == IsolateData::STRESS_DEOPT_COUNT_OFFSET as usize);
const _: () = assert!(offset_of!(IsolateData, cpu_features) == IsolateData::CPU_FEATURES_OFFSET as usize);
const _: () = assert!(size_of::<IsolateData>() == IsolateData::SIZE_OFFSET as usize);

impl IsolateData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HandleScopeImplementer::destroy(&raw mut (*this).handle_scope_implementer);
    }
}

pub type IsolateDataEnum = i32;
impl IsolateData {
    pub const FIELDS_START_OFFSET: IsolateDataEnum = 0 - 1;
    pub const CAGE_BASE_OFFSET: IsolateDataEnum = 0;
    pub const CAGE_BASE_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const CAGE_BASE_OFFSET_END: IsolateDataEnum = Self::CAGE_BASE_OFFSET + SYSTEM_POINTER_SIZE - 1;
    pub const STACK_GUARD_OFFSET: IsolateDataEnum = Self::CAGE_BASE_OFFSET_END + 1;
    pub const STACK_GUARD_SIZE: IsolateDataEnum = StackGuard::SIZE_IN_BYTES;
    pub const STACK_GUARD_OFFSET_END: IsolateDataEnum = Self::STACK_GUARD_OFFSET + StackGuard::SIZE_IN_BYTES - 1;
    pub const IS_MARKING_FLAG_OFFSET: IsolateDataEnum = Self::STACK_GUARD_OFFSET_END + 1;
    pub const IS_MARKING_FLAG_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const IS_MARKING_FLAG_OFFSET_END: IsolateDataEnum = Self::IS_MARKING_FLAG_OFFSET + UINT8_SIZE - 1;
    pub const IS_MARKING_FLAG_PADDING_OFFSET: IsolateDataEnum = Self::IS_MARKING_FLAG_OFFSET_END + 1;
    pub const IS_MARKING_FLAG_PADDING_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const IS_MARKING_FLAG_PADDING_OFFSET_END: IsolateDataEnum =
        Self::IS_MARKING_FLAG_PADDING_OFFSET + UINT8_SIZE - 1;
    pub const IS_SHARED_SPACE_ISOLATE_FLAG_OFFSET: IsolateDataEnum = Self::IS_MARKING_FLAG_PADDING_OFFSET_END + 1;
    pub const IS_SHARED_SPACE_ISOLATE_FLAG_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const IS_SHARED_SPACE_ISOLATE_FLAG_OFFSET_END: IsolateDataEnum =
        Self::IS_SHARED_SPACE_ISOLATE_FLAG_OFFSET + UINT8_SIZE - 1;
    pub const USES_SHARED_HEAP_FLAG_OFFSET: IsolateDataEnum = Self::IS_SHARED_SPACE_ISOLATE_FLAG_OFFSET_END + 1;
    pub const USES_SHARED_HEAP_FLAG_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const USES_SHARED_HEAP_FLAG_OFFSET_END: IsolateDataEnum = Self::USES_SHARED_HEAP_FLAG_OFFSET + UINT8_SIZE - 1;
    pub const EXECUTION_MODE_OFFSET: IsolateDataEnum = Self::USES_SHARED_HEAP_FLAG_OFFSET_END + 1;
    pub const EXECUTION_MODE_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const EXECUTION_MODE_OFFSET_END: IsolateDataEnum = Self::EXECUTION_MODE_OFFSET + UINT8_SIZE - 1;
    pub const STACK_IS_ITERABLE_OFFSET: IsolateDataEnum = Self::EXECUTION_MODE_OFFSET_END + 1;
    pub const STACK_IS_ITERABLE_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const STACK_IS_ITERABLE_OFFSET_END: IsolateDataEnum = Self::STACK_IS_ITERABLE_OFFSET + UINT8_SIZE - 1;
    pub const ERROR_MESSAGE_PARAM_OFFSET: IsolateDataEnum = Self::STACK_IS_ITERABLE_OFFSET_END + 1;
    pub const ERROR_MESSAGE_PARAM_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const ERROR_MESSAGE_PARAM_OFFSET_END: IsolateDataEnum = Self::ERROR_MESSAGE_PARAM_OFFSET + UINT8_SIZE - 1;
    pub const HAS_LAZY_CLOSURES_OFFSET: IsolateDataEnum = Self::ERROR_MESSAGE_PARAM_OFFSET_END + 1;
    pub const HAS_LAZY_CLOSURES_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const HAS_LAZY_CLOSURES_OFFSET_END: IsolateDataEnum = Self::HAS_LAZY_CLOSURES_OFFSET + UINT8_SIZE - 1;
    pub const TABLES_ALIGNMENT_PADDING_OFFSET: IsolateDataEnum = Self::HAS_LAZY_CLOSURES_OFFSET_END + 1;
    pub const TABLES_ALIGNMENT_PADDING_SIZE: IsolateDataEnum =
        ((Self::TABLES_ALIGNMENT_PADDING_OFFSET + 7) & -8) - Self::TABLES_ALIGNMENT_PADDING_OFFSET;
    pub const TABLES_ALIGNMENT_PADDING_OFFSET_END: IsolateDataEnum = Self::TABLES_ALIGNMENT_PADDING_OFFSET
        + (((Self::TABLES_ALIGNMENT_PADDING_OFFSET + 7) & -8) - Self::TABLES_ALIGNMENT_PADDING_OFFSET)
        - 1;
    pub const REGEXP_STATIC_RESULT_OFFSETS_VECTOR_OFFSET: IsolateDataEnum =
        Self::TABLES_ALIGNMENT_PADDING_OFFSET_END + 1;
    pub const REGEXP_STATIC_RESULT_OFFSETS_VECTOR_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const REGEXP_STATIC_RESULT_OFFSETS_VECTOR_OFFSET_END: IsolateDataEnum =
        Self::REGEXP_STATIC_RESULT_OFFSETS_VECTOR_OFFSET + SYSTEM_POINTER_SIZE - 1;
    pub const BUILTIN_TIER0_ENTRY_TABLE_OFFSET: IsolateDataEnum =
        Self::REGEXP_STATIC_RESULT_OFFSETS_VECTOR_OFFSET_END + 1;
    pub const BUILTIN_TIER0_ENTRY_TABLE_SIZE: IsolateDataEnum =
        crate::builtin_definitions::TIER0_COUNT * SYSTEM_POINTER_SIZE;
    pub const BUILTIN_TIER0_ENTRY_TABLE_OFFSET_END: IsolateDataEnum =
        Self::BUILTIN_TIER0_ENTRY_TABLE_OFFSET + crate::builtin_definitions::TIER0_COUNT * SYSTEM_POINTER_SIZE - 1;
    pub const BUILTINS_TIER0_TABLE_OFFSET: IsolateDataEnum = Self::BUILTIN_TIER0_ENTRY_TABLE_OFFSET_END + 1;
    pub const BUILTINS_TIER0_TABLE_SIZE: IsolateDataEnum =
        crate::builtin_definitions::TIER0_COUNT * SYSTEM_POINTER_SIZE;
    pub const BUILTINS_TIER0_TABLE_OFFSET_END: IsolateDataEnum =
        Self::BUILTINS_TIER0_TABLE_OFFSET + crate::builtin_definitions::TIER0_COUNT * SYSTEM_POINTER_SIZE - 1;
    pub const NEW_ALLOCATION_INFO_OFFSET: IsolateDataEnum = Self::BUILTINS_TIER0_TABLE_OFFSET_END + 1;
    pub const NEW_ALLOCATION_INFO_SIZE: IsolateDataEnum = size_of::<LinearAllocationArea>() as i32;
    pub const NEW_ALLOCATION_INFO_OFFSET_END: IsolateDataEnum =
        Self::NEW_ALLOCATION_INFO_OFFSET + size_of::<LinearAllocationArea>() as i32 - 1;
    pub const OLD_ALLOCATION_INFO_OFFSET: IsolateDataEnum = Self::NEW_ALLOCATION_INFO_OFFSET_END + 1;
    pub const OLD_ALLOCATION_INFO_SIZE: IsolateDataEnum = size_of::<LinearAllocationArea>() as i32;
    pub const OLD_ALLOCATION_INFO_OFFSET_END: IsolateDataEnum =
        Self::OLD_ALLOCATION_INFO_OFFSET + size_of::<LinearAllocationArea>() as i32 - 1;
    pub const LAST_YOUNG_ALLOCATION_OFFSET: IsolateDataEnum = Self::OLD_ALLOCATION_INFO_OFFSET_END + 1;
    pub const LAST_YOUNG_ALLOCATION_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const LAST_YOUNG_ALLOCATION_OFFSET_END: IsolateDataEnum =
        Self::LAST_YOUNG_ALLOCATION_OFFSET + SYSTEM_POINTER_SIZE - 1;
    pub const KK_FAST_C_CALL_ALIGNMENT_PADDING_OFFSET_OFFSET: IsolateDataEnum =
        Self::LAST_YOUNG_ALLOCATION_OFFSET_END + 1;
    pub const KK_FAST_C_CALL_ALIGNMENT_PADDING_OFFSET_SIZE: IsolateDataEnum =
        FAST_C_CALL_ALIGNMENT_PADDING_COUNT * SYSTEM_POINTER_SIZE;
    pub const KK_FAST_C_CALL_ALIGNMENT_PADDING_OFFSET_OFFSET_END: IsolateDataEnum =
        Self::KK_FAST_C_CALL_ALIGNMENT_PADDING_OFFSET_OFFSET
            + FAST_C_CALL_ALIGNMENT_PADDING_COUNT * SYSTEM_POINTER_SIZE
            - 1;
    pub const FAST_C_CALL_CALLER_PC_OFFSET: IsolateDataEnum =
        Self::KK_FAST_C_CALL_ALIGNMENT_PADDING_OFFSET_OFFSET_END + 1;
    pub const FAST_C_CALL_CALLER_PC_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const FAST_C_CALL_CALLER_PC_OFFSET_END: IsolateDataEnum =
        Self::FAST_C_CALL_CALLER_PC_OFFSET + SYSTEM_POINTER_SIZE - 1;
    pub const FAST_C_CALL_CALLER_FP_OFFSET: IsolateDataEnum = Self::FAST_C_CALL_CALLER_PC_OFFSET_END + 1;
    pub const FAST_C_CALL_CALLER_FP_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const FAST_C_CALL_CALLER_FP_OFFSET_END: IsolateDataEnum =
        Self::FAST_C_CALL_CALLER_FP_OFFSET + SYSTEM_POINTER_SIZE - 1;
    pub const FAST_API_CALL_TARGET_OFFSET: IsolateDataEnum = Self::FAST_C_CALL_CALLER_FP_OFFSET_END + 1;
    pub const FAST_API_CALL_TARGET_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const FAST_API_CALL_TARGET_OFFSET_END: IsolateDataEnum =
        Self::FAST_API_CALL_TARGET_OFFSET + SYSTEM_POINTER_SIZE - 1;
    pub const LONG_TASK_STATS_COUNTER_OFFSET: IsolateDataEnum = Self::FAST_API_CALL_TARGET_OFFSET_END + 1;
    pub const LONG_TASK_STATS_COUNTER_SIZE: IsolateDataEnum = SIZET_SIZE;
    pub const LONG_TASK_STATS_COUNTER_OFFSET_END: IsolateDataEnum =
        Self::LONG_TASK_STATS_COUNTER_OFFSET + SIZET_SIZE - 1;
    pub const THREAD_LOCAL_TOP_OFFSET: IsolateDataEnum = Self::LONG_TASK_STATS_COUNTER_OFFSET_END + 1;
    pub const THREAD_LOCAL_TOP_SIZE: IsolateDataEnum = ThreadLocalTop::SIZE_IN_BYTES as i32;
    pub const THREAD_LOCAL_TOP_OFFSET_END: IsolateDataEnum =
        Self::THREAD_LOCAL_TOP_OFFSET.wrapping_add(ThreadLocalTop::SIZE_IN_BYTES as i32).wrapping_sub(1);
    pub const HANDLE_SCOPE_DATA_OFFSET: IsolateDataEnum = Self::THREAD_LOCAL_TOP_OFFSET_END + 1;
    pub const HANDLE_SCOPE_DATA_SIZE: IsolateDataEnum = HandleScopeData::SIZE_IN_BYTES as i32;
    pub const HANDLE_SCOPE_DATA_OFFSET_END: IsolateDataEnum =
        Self::HANDLE_SCOPE_DATA_OFFSET.wrapping_add(HandleScopeData::SIZE_IN_BYTES as i32).wrapping_sub(1);
    pub const HANDLE_SCOPE_IMPLEMENTER_OFFSET: IsolateDataEnum = Self::HANDLE_SCOPE_DATA_OFFSET_END + 1;
    pub const HANDLE_SCOPE_IMPLEMENTER_SIZE: IsolateDataEnum = HandleScopeImplementer::SIZE_IN_BYTES;
    pub const HANDLE_SCOPE_IMPLEMENTER_OFFSET_END: IsolateDataEnum =
        Self::HANDLE_SCOPE_IMPLEMENTER_OFFSET.wrapping_add(HandleScopeImplementer::SIZE_IN_BYTES).wrapping_sub(1);
    pub const EMBEDDER_DATA_OFFSET: IsolateDataEnum = Self::HANDLE_SCOPE_IMPLEMENTER_OFFSET_END + 1;
    pub const EMBEDDER_DATA_SIZE: IsolateDataEnum =
        (Internals::NUM_ISOLATE_DATA_SLOTS as i32).wrapping_mul(SYSTEM_POINTER_SIZE);
    pub const EMBEDDER_DATA_OFFSET_END: IsolateDataEnum = Self::EMBEDDER_DATA_OFFSET
        .wrapping_add((Internals::NUM_ISOLATE_DATA_SLOTS as i32).wrapping_mul(SYSTEM_POINTER_SIZE))
        .wrapping_sub(1);
    pub const EXTERNAL_POINTER_TABLE_OFFSET: IsolateDataEnum = Self::EMBEDDER_DATA_OFFSET_END + 1;
    pub const EXTERNAL_POINTER_TABLE_SIZE: IsolateDataEnum = size_of::<ExternalPointerTable>() as i32;
    pub const EXTERNAL_POINTER_TABLE_OFFSET_END: IsolateDataEnum =
        Self::EXTERNAL_POINTER_TABLE_OFFSET.wrapping_add(size_of::<ExternalPointerTable>() as i32).wrapping_sub(1);
    pub const SHARED_EXTERNAL_POINTER_TABLE_OFFSET: IsolateDataEnum = Self::EXTERNAL_POINTER_TABLE_OFFSET_END + 1;
    pub const SHARED_EXTERNAL_POINTER_TABLE_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const SHARED_EXTERNAL_POINTER_TABLE_OFFSET_END: IsolateDataEnum =
        Self::SHARED_EXTERNAL_POINTER_TABLE_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const CPP_HEAP_POINTER_TABLE_OFFSET: IsolateDataEnum = Self::SHARED_EXTERNAL_POINTER_TABLE_OFFSET_END + 1;
    pub const CPP_HEAP_POINTER_TABLE_SIZE: IsolateDataEnum = size_of::<CppHeapPointerTable>() as i32;
    pub const CPP_HEAP_POINTER_TABLE_OFFSET_END: IsolateDataEnum =
        Self::CPP_HEAP_POINTER_TABLE_OFFSET.wrapping_add(size_of::<CppHeapPointerTable>() as i32).wrapping_sub(1);
    pub const TRUSTED_CAGE_BASE_OFFSET: IsolateDataEnum = Self::CPP_HEAP_POINTER_TABLE_OFFSET_END + 1;
    pub const TRUSTED_CAGE_BASE_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const TRUSTED_CAGE_BASE_OFFSET_END: IsolateDataEnum =
        Self::TRUSTED_CAGE_BASE_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const TRUSTED_POINTER_TABLE_OFFSET: IsolateDataEnum = Self::TRUSTED_CAGE_BASE_OFFSET_END + 1;
    pub const TRUSTED_POINTER_TABLE_SIZE: IsolateDataEnum = size_of::<TrustedPointerTable>() as i32;
    pub const TRUSTED_POINTER_TABLE_OFFSET_END: IsolateDataEnum =
        Self::TRUSTED_POINTER_TABLE_OFFSET.wrapping_add(size_of::<TrustedPointerTable>() as i32).wrapping_sub(1);
    pub const SHARED_TRUSTED_POINTER_TABLE_OFFSET: IsolateDataEnum = Self::TRUSTED_POINTER_TABLE_OFFSET_END + 1;
    pub const SHARED_TRUSTED_POINTER_TABLE_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const SHARED_TRUSTED_POINTER_TABLE_OFFSET_END: IsolateDataEnum =
        Self::SHARED_TRUSTED_POINTER_TABLE_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const TRUSTED_POINTER_PUBLISHING_SCOPE_OFFSET: IsolateDataEnum =
        Self::SHARED_TRUSTED_POINTER_TABLE_OFFSET_END + 1;
    pub const TRUSTED_POINTER_PUBLISHING_SCOPE_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const TRUSTED_POINTER_PUBLISHING_SCOPE_OFFSET_END: IsolateDataEnum =
        Self::TRUSTED_POINTER_PUBLISHING_SCOPE_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const JS_DISPATCH_TABLE_OFFSET: IsolateDataEnum = Self::TRUSTED_POINTER_PUBLISHING_SCOPE_OFFSET_END + 1;
    pub const JS_DISPATCH_TABLE_SIZE: IsolateDataEnum = size_of::<JSDispatchTable>() as i32;
    pub const JS_DISPATCH_TABLE_OFFSET_END: IsolateDataEnum =
        Self::JS_DISPATCH_TABLE_OFFSET.wrapping_add(size_of::<JSDispatchTable>() as i32).wrapping_sub(1);
    pub const API_CALLBACK_THUNK_ARGUMENT_OFFSET: IsolateDataEnum = Self::JS_DISPATCH_TABLE_OFFSET_END + 1;
    pub const API_CALLBACK_THUNK_ARGUMENT_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const API_CALLBACK_THUNK_ARGUMENT_OFFSET_END: IsolateDataEnum =
        Self::API_CALLBACK_THUNK_ARGUMENT_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const REGEXP_EXEC_VECTOR_ARGUMENT_OFFSET: IsolateDataEnum = Self::API_CALLBACK_THUNK_ARGUMENT_OFFSET_END + 1;
    pub const REGEXP_EXEC_VECTOR_ARGUMENT_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const REGEXP_EXEC_VECTOR_ARGUMENT_OFFSET_END: IsolateDataEnum =
        Self::REGEXP_EXEC_VECTOR_ARGUMENT_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET: IsolateDataEnum =
        Self::REGEXP_EXEC_VECTOR_ARGUMENT_OFFSET_END + 1;
    pub const CONTINUATION_PRESERVED_EMBEDDER_DATA_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET_END: IsolateDataEnum =
        Self::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const CURRENT_MICROTASK_QUEUE_OFFSET: IsolateDataEnum =
        Self::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET_END + 1;
    pub const CURRENT_MICROTASK_QUEUE_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const CURRENT_MICROTASK_QUEUE_OFFSET_END: IsolateDataEnum =
        Self::CURRENT_MICROTASK_QUEUE_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const CURRENT_MICROTASK_NATIVE_CONTEXT_OFFSET: IsolateDataEnum = Self::CURRENT_MICROTASK_QUEUE_OFFSET_END + 1;
    pub const CURRENT_MICROTASK_NATIVE_CONTEXT_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const CURRENT_MICROTASK_NATIVE_CONTEXT_OFFSET_END: IsolateDataEnum =
        Self::CURRENT_MICROTASK_NATIVE_CONTEXT_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const ALLOCATION_SITE_CACHE_OFFSET: IsolateDataEnum = Self::CURRENT_MICROTASK_NATIVE_CONTEXT_OFFSET_END + 1;
    pub const ALLOCATION_SITE_CACHE_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const ALLOCATION_SITE_CACHE_OFFSET_END: IsolateDataEnum =
        Self::ALLOCATION_SITE_CACHE_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const ROOTS_TABLE_OFFSET: IsolateDataEnum = Self::ALLOCATION_SITE_CACHE_OFFSET_END + 1;
    pub const ROOTS_TABLE_SIZE: IsolateDataEnum = (RootsTable::ENTRIES_COUNT as i32).wrapping_mul(SYSTEM_POINTER_SIZE);
    pub const ROOTS_TABLE_OFFSET_END: IsolateDataEnum = Self::ROOTS_TABLE_OFFSET
        .wrapping_add((RootsTable::ENTRIES_COUNT as i32).wrapping_mul(SYSTEM_POINTER_SIZE))
        .wrapping_sub(1);
    pub const EXTERNAL_REFERENCE_TABLE_OFFSET: IsolateDataEnum = Self::ROOTS_TABLE_OFFSET_END + 1;
    pub const EXTERNAL_REFERENCE_TABLE_SIZE: IsolateDataEnum = ExternalReferenceTable::SIZE_IN_BYTES as i32;
    pub const EXTERNAL_REFERENCE_TABLE_OFFSET_END: IsolateDataEnum = Self::EXTERNAL_REFERENCE_TABLE_OFFSET
        .wrapping_add(ExternalReferenceTable::SIZE_IN_BYTES as i32)
        .wrapping_sub(1);
    pub const BUILTIN_ENTRY_TABLE_OFFSET: IsolateDataEnum = Self::EXTERNAL_REFERENCE_TABLE_OFFSET_END + 1;
    pub const BUILTIN_ENTRY_TABLE_SIZE: IsolateDataEnum = crate::builtin_definitions::COUNT * SYSTEM_POINTER_SIZE;
    pub const BUILTIN_ENTRY_TABLE_OFFSET_END: IsolateDataEnum = Self::BUILTIN_ENTRY_TABLE_OFFSET
        .wrapping_add(crate::builtin_definitions::COUNT * SYSTEM_POINTER_SIZE)
        .wrapping_sub(1);
    pub const BUILTIN_TABLE_OFFSET: IsolateDataEnum = Self::BUILTIN_ENTRY_TABLE_OFFSET_END + 1;
    pub const BUILTIN_TABLE_SIZE: IsolateDataEnum = crate::builtin_definitions::COUNT * SYSTEM_POINTER_SIZE;
    pub const BUILTIN_TABLE_OFFSET_END: IsolateDataEnum = Self::BUILTIN_TABLE_OFFSET
        .wrapping_add(crate::builtin_definitions::COUNT * SYSTEM_POINTER_SIZE)
        .wrapping_sub(1);
    pub const ACTIVE_STACK_OFFSET: IsolateDataEnum = Self::BUILTIN_TABLE_OFFSET_END + 1;
    pub const ACTIVE_STACK_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const ACTIVE_STACK_OFFSET_END: IsolateDataEnum =
        Self::ACTIVE_STACK_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const ACTIVE_SUSPENDER_OFFSET: IsolateDataEnum = Self::ACTIVE_STACK_OFFSET_END + 1;
    pub const ACTIVE_SUSPENDER_SIZE: IsolateDataEnum = SYSTEM_POINTER_SIZE;
    pub const ACTIVE_SUSPENDER_OFFSET_END: IsolateDataEnum =
        Self::ACTIVE_SUSPENDER_OFFSET.wrapping_add(SYSTEM_POINTER_SIZE).wrapping_sub(1);
    pub const DATE_CACHE_STAMP_OFFSET: IsolateDataEnum = Self::ACTIVE_SUSPENDER_OFFSET_END + 1;
    pub const DATE_CACHE_STAMP_SIZE: IsolateDataEnum = INT32_SIZE;
    pub const DATE_CACHE_STAMP_OFFSET_END: IsolateDataEnum =
        Self::DATE_CACHE_STAMP_OFFSET.wrapping_add(INT32_SIZE).wrapping_sub(1);
    pub const IS_DATE_CACHE_USED_OFFSET: IsolateDataEnum = Self::DATE_CACHE_STAMP_OFFSET_END + 1;
    pub const IS_DATE_CACHE_USED_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const IS_DATE_CACHE_USED_OFFSET_END: IsolateDataEnum =
        Self::IS_DATE_CACHE_USED_OFFSET.wrapping_add(UINT8_SIZE).wrapping_sub(1);
    pub const DEFAULT_LOCALE_MAY_REQUIRE_SPECIAL_CASE_MAPPING_OFFSET: IsolateDataEnum =
        Self::IS_DATE_CACHE_USED_OFFSET_END + 1;
    pub const DEFAULT_LOCALE_MAY_REQUIRE_SPECIAL_CASE_MAPPING_SIZE: IsolateDataEnum = UINT8_SIZE;
    pub const DEFAULT_LOCALE_MAY_REQUIRE_SPECIAL_CASE_MAPPING_OFFSET_END: IsolateDataEnum =
        Self::DEFAULT_LOCALE_MAY_REQUIRE_SPECIAL_CASE_MAPPING_OFFSET.wrapping_add(UINT8_SIZE).wrapping_sub(1);
    pub const RAW_ARGUMENTS_PADDING_OFFSET: IsolateDataEnum =
        Self::DEFAULT_LOCALE_MAY_REQUIRE_SPECIAL_CASE_MAPPING_OFFSET_END + 1;
    pub const RAW_ARGUMENTS_PADDING_SIZE: IsolateDataEnum =
        (Self::RAW_ARGUMENTS_PADDING_OFFSET.wrapping_add(7) & -8).wrapping_sub(Self::RAW_ARGUMENTS_PADDING_OFFSET);
    pub const RAW_ARGUMENTS_PADDING_OFFSET_END: IsolateDataEnum = Self::RAW_ARGUMENTS_PADDING_OFFSET
        .wrapping_add(
            (Self::RAW_ARGUMENTS_PADDING_OFFSET.wrapping_add(7) & -8).wrapping_sub(Self::RAW_ARGUMENTS_PADDING_OFFSET),
        )
        .wrapping_sub(1);
    pub const RAW_ARGUMENTS_OFFSET: IsolateDataEnum = Self::RAW_ARGUMENTS_PADDING_OFFSET_END + 1;
    pub const RAW_ARGUMENTS_SIZE: IsolateDataEnum = 2 * DOUBLE_SIZE;
    pub const RAW_ARGUMENTS_OFFSET_END: IsolateDataEnum =
        Self::RAW_ARGUMENTS_OFFSET.wrapping_add(2 * DOUBLE_SIZE).wrapping_sub(1);
    pub const STRESS_DEOPT_COUNT_OFFSET: IsolateDataEnum = Self::RAW_ARGUMENTS_OFFSET_END + 1;
    pub const STRESS_DEOPT_COUNT_SIZE: IsolateDataEnum = UINT64_SIZE;
    pub const STRESS_DEOPT_COUNT_OFFSET_END: IsolateDataEnum =
        Self::STRESS_DEOPT_COUNT_OFFSET.wrapping_add(UINT64_SIZE).wrapping_sub(1);
    pub const CPU_FEATURES_OFFSET: IsolateDataEnum = Self::STRESS_DEOPT_COUNT_OFFSET_END + 1;
    pub const CPU_FEATURES_SIZE: IsolateDataEnum = INT32_SIZE;
    pub const CPU_FEATURES_OFFSET_END: IsolateDataEnum =
        Self::CPU_FEATURES_OFFSET.wrapping_add(INT32_SIZE).wrapping_sub(1);
    pub const TRAILING_PADDING_OFFSET: IsolateDataEnum = Self::CPU_FEATURES_OFFSET_END + 1;
    pub const TRAILING_PADDING_SIZE: IsolateDataEnum =
        (Self::TRAILING_PADDING_OFFSET.wrapping_add(7) & -8).wrapping_sub(Self::TRAILING_PADDING_OFFSET);
    pub const TRAILING_PADDING_OFFSET_END: IsolateDataEnum = Self::TRAILING_PADDING_OFFSET
        .wrapping_add((Self::TRAILING_PADDING_OFFSET.wrapping_add(7) & -8).wrapping_sub(Self::TRAILING_PADDING_OFFSET))
        .wrapping_sub(1);
    pub const SIZE_OFFSET: IsolateDataEnum = Self::TRAILING_PADDING_OFFSET_END + 1;
    pub const SIZE_SIZE: IsolateDataEnum = 0;
    pub const SIZE_OFFSET_END: IsolateDataEnum = Self::SIZE_OFFSET.wrapping_add(0).wrapping_sub(1);
}

/// Storage for raw values passed from CSA/Torque to runtime functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawArgument {
    pub storage: [u8; DOUBLE_SIZE as usize],
}

impl IsolateData {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, group: *mut IsolateGroup) {
        (*this).cage_base = IsolateGroup::get_ptr_compr_cage_base(group);
        (*this).stack_guard = StackGuard::new(isolate);
        (*this).is_marking_flag = IsolateMarkingFlags::from_flag_isolate_marking_flag(IsolateMarkingFlag::NoMarking);
        (*this).is_marking_flag_padding = 0;
        (*this).is_shared_space_isolate_flag = false as u8;
        (*this).uses_shared_heap_flag = false as u8;
        FlagsIsolateExecutionModeFlag::construct(
            &raw mut (*this).execution_mode,
            initializer_list::of(&[IsolateExecutionModeFlag::NoFlags]),
        );
        (*this).stack_is_iterable = 1;
        (*this).has_lazy_closures = 0;
        (*this).regexp_static_result_offsets_vector = std::ptr::null_mut::<i32>();
        (*this).builtin_tier0_entry_table = [0; crate::builtin_definitions::TIER0_COUNT as usize];
        (*this).builtin_tier0_table = [0; crate::builtin_definitions::TIER0_COUNT as usize];
        (*this).new_allocation_info = LinearAllocationArea::new();
        (*this).old_allocation_info = LinearAllocationArea::new();
        (*this).last_young_allocation = NULL_ADDRESS;
        (*this).fast_c_call_caller_pc = NULL_ADDRESS;
        (*this).fast_c_call_caller_fp = NULL_ADDRESS;
        (*this).fast_api_call_target = NULL_ADDRESS;
        (*this).long_task_stats_counter = 0;
        ThreadLocalTop::construct(&raw mut (*this).thread_local_top);
        (*this).handle_scope_implementer = HandleScopeImplementer::new();
        (*this).embedder_data = [std::ptr::null_mut::<rt::c_void>(); Internals::NUM_ISOLATE_DATA_SLOTS as usize];
        (*this).external_pointer_table = ExternalPointerTable::new();
        (*this).shared_external_pointer_table = std::ptr::null_mut::<ExternalPointerTable>();
        (*this).cpp_heap_pointer_table = CppHeapPointerTable::new();
        (*this).trusted_cage_base = IsolateGroup::get_trusted_ptr_compr_cage_base(group);
        (*this).trusted_pointer_table = TrustedPointerTable::new();
        (*this).shared_trusted_pointer_table = std::ptr::null_mut::<TrustedPointerTable>();
        (*this).trusted_pointer_publishing_scope = std::ptr::null_mut::<TrustedPointerPublishingScope>();
        (*this).js_dispatch_table = JSDispatchTable::new();
        (*this).api_callback_thunk_argument = NULL_ADDRESS;
        (*this).regexp_exec_vector_argument = NULL_ADDRESS;
        (*this).continuation_preserved_embedder_data = TaggedObject::from_tagged_impl(Smi::zero().base);
        (*this).current_microtask_queue = std::ptr::null_mut::<MicrotaskQueue>();
        (*this).current_microtask_native_context = TaggedObject::from_tagged_impl(Smi::zero().base);
        (*this).allocation_site_cache = std::ptr::null_mut::<AllocationSiteCache>();
        RootsTable::construct(&raw mut (*this).roots_table);
        ExternalReferenceTable::construct(&raw mut (*this).external_reference_table);
        (*this).builtin_entry_table = [0; crate::builtin_definitions::COUNT as usize];
        (*this).builtin_table = [0; crate::builtin_definitions::COUNT as usize];
        (*this).active_stack = std::ptr::null_mut::<StackMemory>();
        (*this).active_suspender = <Tagged<WasmSuspenderObject>>::new();
        (*this).date_cache_stamp = 0;
        (*this).is_date_cache_used = false as u8;
        (*this).default_locale_may_require_special_case_mapping = true as u8;
        (*this).raw_arguments = [RawArgument { storage: [0; DOUBLE_SIZE as usize] }; 2];
        (*this).stress_deopt_count = 0;
        (*this).cpu_features = CpuFeatureSet::new();
    }

    pub const ISOLATE_ROOT_BIAS: isize = ROOT_REGISTER_BIAS as isize;

    /// The value of the ROOT_REGISTER.
    #[inline]
    pub unsafe fn isolate_root(this: *const Self) -> usize {
        (this as usize).wrapping_add(Self::ISOLATE_ROOT_BIAS as usize)
    }

    /// Root-register-relative offsets.
    #[inline]
    pub unsafe fn isolate_data_offset() -> i32 { -Self::ISOLATE_ROOT_BIAS as i32 }

    #[inline]
    pub unsafe fn isolate_data_address(this: *const Self) -> usize { this as usize }

    #[inline]
    pub unsafe fn active_stack_address(this: *const Self) -> usize { &raw const (*this).active_stack as usize }

    #[inline]
    pub unsafe fn active_stack_offset() -> i32 {
        Self::ACTIVE_STACK_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn active_suspender_address(this: *const Self) -> usize { &raw const (*this).active_suspender as usize }

    #[inline]
    pub unsafe fn active_suspender_offset() -> i32 {
        Self::ACTIVE_SUSPENDER_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn allocation_site_cache_address(this: *const Self) -> usize {
        &raw const (*this).allocation_site_cache as usize
    }

    #[inline]
    pub unsafe fn allocation_site_cache_offset() -> i32 {
        Self::ALLOCATION_SITE_CACHE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn api_callback_thunk_argument_address(this: *const Self) -> usize {
        &raw const (*this).api_callback_thunk_argument as usize
    }

    #[inline]
    pub unsafe fn api_callback_thunk_argument_offset() -> i32 {
        Self::API_CALLBACK_THUNK_ARGUMENT_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn builtin_entry_table_address(this: *const Self) -> usize {
        &raw const (*this).builtin_entry_table as usize
    }

    #[inline]
    pub unsafe fn builtin_entry_table_offset() -> i32 {
        Self::BUILTIN_ENTRY_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn builtin_table_address(this: *const Self) -> usize { &raw const (*this).builtin_table as usize }

    #[inline]
    pub unsafe fn builtin_table_offset() -> i32 {
        Self::BUILTIN_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn builtin_tier0_entry_table_address(this: *const Self) -> usize {
        &raw const (*this).builtin_tier0_entry_table as usize
    }

    #[inline]
    pub unsafe fn builtin_tier0_entry_table_offset() -> i32 {
        Self::BUILTIN_TIER0_ENTRY_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn builtin_tier0_table_address(this: *const Self) -> usize {
        &raw const (*this).builtin_tier0_table as usize
    }

    #[inline]
    pub unsafe fn builtin_tier0_table_offset() -> i32 {
        Self::BUILTINS_TIER0_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn cage_base_address(this: *const Self) -> usize { &raw const (*this).cage_base as usize }

    #[inline]
    pub unsafe fn cage_base_offset() -> i32 { Self::CAGE_BASE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32) }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_address(this: *const Self) -> usize {
        &raw const (*this).continuation_preserved_embedder_data as usize
    }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_offset() -> i32 {
        Self::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).cpp_heap_pointer_table as usize
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_table_offset() -> i32 {
        Self::CPP_HEAP_POINTER_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn cpu_features_address(this: *const Self) -> usize { &raw const (*this).cpu_features as usize }

    #[inline]
    pub unsafe fn cpu_features_offset() -> i32 {
        Self::CPU_FEATURES_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn current_microtask_native_context_address(this: *const Self) -> usize {
        &raw const (*this).current_microtask_native_context as usize
    }

    #[inline]
    pub unsafe fn current_microtask_native_context_offset() -> i32 {
        Self::CURRENT_MICROTASK_NATIVE_CONTEXT_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn current_microtask_queue_address(this: *const Self) -> usize {
        &raw const (*this).current_microtask_queue as usize
    }

    #[inline]
    pub unsafe fn current_microtask_queue_offset() -> i32 {
        Self::CURRENT_MICROTASK_QUEUE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn date_cache_stamp_address(this: *const Self) -> usize { &raw const (*this).date_cache_stamp as usize }

    #[inline]
    pub unsafe fn date_cache_stamp_offset() -> i32 {
        Self::DATE_CACHE_STAMP_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn default_locale_may_require_special_case_mapping_address(this: *const Self) -> usize {
        &raw const (*this).default_locale_may_require_special_case_mapping as usize
    }

    #[inline]
    pub unsafe fn default_locale_may_require_special_case_mapping_offset() -> i32 {
        Self::DEFAULT_LOCALE_MAY_REQUIRE_SPECIAL_CASE_MAPPING_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn embedder_data_address(this: *const Self) -> usize { &raw const (*this).embedder_data as usize }

    #[inline]
    pub unsafe fn embedder_data_offset() -> i32 {
        Self::EMBEDDER_DATA_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn error_message_param_address(this: *const Self) -> usize {
        &raw const (*this).error_message_param as usize
    }

    #[inline]
    pub unsafe fn error_message_param_offset() -> i32 {
        Self::ERROR_MESSAGE_PARAM_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn execution_mode_address(this: *const Self) -> usize { &raw const (*this).execution_mode as usize }

    #[inline]
    pub unsafe fn execution_mode_offset() -> i32 {
        Self::EXECUTION_MODE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn external_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).external_pointer_table as usize
    }

    #[inline]
    pub unsafe fn external_pointer_table_offset() -> i32 {
        Self::EXTERNAL_POINTER_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn external_reference_table_address(this: *const Self) -> usize {
        &raw const (*this).external_reference_table as usize
    }

    #[inline]
    pub unsafe fn external_reference_table_offset() -> i32 {
        Self::EXTERNAL_REFERENCE_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn fast_api_call_target_address(this: *const Self) -> usize {
        &raw const (*this).fast_api_call_target as usize
    }

    #[inline]
    pub unsafe fn fast_api_call_target_offset() -> i32 {
        Self::FAST_API_CALL_TARGET_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn fast_c_call_alignment_padding_address(this: *const Self) -> usize {
        &raw const (*this).fast_c_call_alignment_padding as usize
    }

    #[inline]
    pub unsafe fn fast_c_call_alignment_padding_offset() -> i32 {
        Self::KK_FAST_C_CALL_ALIGNMENT_PADDING_OFFSET_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_fp_address(this: *const Self) -> usize {
        &raw const (*this).fast_c_call_caller_fp as usize
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_fp_offset() -> i32 {
        Self::FAST_C_CALL_CALLER_FP_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_pc_address(this: *const Self) -> usize {
        &raw const (*this).fast_c_call_caller_pc as usize
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_pc_offset() -> i32 {
        Self::FAST_C_CALL_CALLER_PC_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn handle_scope_data_address(this: *const Self) -> usize {
        &raw const (*this).handle_scope_data as usize
    }

    #[inline]
    pub unsafe fn handle_scope_data_offset() -> i32 {
        Self::HANDLE_SCOPE_DATA_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn handle_scope_implementer_address(this: *const Self) -> usize {
        &raw const (*this).handle_scope_implementer as usize
    }

    #[inline]
    pub unsafe fn handle_scope_implementer_offset() -> i32 {
        Self::HANDLE_SCOPE_IMPLEMENTER_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn has_lazy_closures_address(this: *const Self) -> usize {
        &raw const (*this).has_lazy_closures as usize
    }

    #[inline]
    pub unsafe fn has_lazy_closures_offset() -> i32 {
        Self::HAS_LAZY_CLOSURES_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn is_date_cache_used_address(this: *const Self) -> usize {
        &raw const (*this).is_date_cache_used as usize
    }

    #[inline]
    pub unsafe fn is_date_cache_used_offset() -> i32 {
        Self::IS_DATE_CACHE_USED_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn is_marking_flag_address(this: *const Self) -> usize { &raw const (*this).is_marking_flag as usize }

    #[inline]
    pub unsafe fn is_marking_flag_offset() -> i32 {
        Self::IS_MARKING_FLAG_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn is_marking_flag_padding_address(this: *const Self) -> usize {
        &raw const (*this).is_marking_flag_padding as usize
    }

    #[inline]
    pub unsafe fn is_marking_flag_padding_offset() -> i32 {
        Self::IS_MARKING_FLAG_PADDING_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn is_shared_space_isolate_flag_address(this: *const Self) -> usize {
        &raw const (*this).is_shared_space_isolate_flag as usize
    }

    #[inline]
    pub unsafe fn is_shared_space_isolate_flag_offset() -> i32 {
        Self::IS_SHARED_SPACE_ISOLATE_FLAG_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn js_dispatch_table_address(this: *const Self) -> usize {
        &raw const (*this).js_dispatch_table as usize
    }

    #[inline]
    pub unsafe fn js_dispatch_table_offset() -> i32 {
        Self::JS_DISPATCH_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn last_young_allocation_address(this: *const Self) -> usize {
        &raw const (*this).last_young_allocation as usize
    }

    #[inline]
    pub unsafe fn last_young_allocation_offset() -> i32 {
        Self::LAST_YOUNG_ALLOCATION_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn long_task_stats_counter_address(this: *const Self) -> usize {
        &raw const (*this).long_task_stats_counter as usize
    }

    #[inline]
    pub unsafe fn long_task_stats_counter_offset() -> i32 {
        Self::LONG_TASK_STATS_COUNTER_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn new_allocation_info_address(this: *const Self) -> usize {
        &raw const (*this).new_allocation_info as usize
    }

    #[inline]
    pub unsafe fn new_allocation_info_offset() -> i32 {
        Self::NEW_ALLOCATION_INFO_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn old_allocation_info_address(this: *const Self) -> usize {
        &raw const (*this).old_allocation_info as usize
    }

    #[inline]
    pub unsafe fn old_allocation_info_offset() -> i32 {
        Self::OLD_ALLOCATION_INFO_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn raw_arguments_address(this: *const Self) -> usize { &raw const (*this).raw_arguments as usize }

    #[inline]
    pub unsafe fn raw_arguments_offset() -> i32 {
        Self::RAW_ARGUMENTS_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn raw_arguments_padding_address(this: *const Self) -> usize {
        &raw const (*this).raw_arguments_padding as usize
    }

    #[inline]
    pub unsafe fn raw_arguments_padding_offset() -> i32 {
        Self::RAW_ARGUMENTS_PADDING_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn regexp_exec_vector_argument_address(this: *const Self) -> usize {
        &raw const (*this).regexp_exec_vector_argument as usize
    }

    #[inline]
    pub unsafe fn regexp_exec_vector_argument_offset() -> i32 {
        Self::REGEXP_EXEC_VECTOR_ARGUMENT_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector_address(this: *const Self) -> usize {
        &raw const (*this).regexp_static_result_offsets_vector as usize
    }

    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector_offset() -> i32 {
        Self::REGEXP_STATIC_RESULT_OFFSETS_VECTOR_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn roots_table_address(this: *const Self) -> usize { &raw const (*this).roots_table as usize }

    #[inline]
    pub unsafe fn roots_table_offset() -> i32 { Self::ROOTS_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32) }

    #[inline]
    pub unsafe fn shared_external_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).shared_external_pointer_table as usize
    }

    #[inline]
    pub unsafe fn shared_external_pointer_table_offset() -> i32 {
        Self::SHARED_EXTERNAL_POINTER_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).shared_trusted_pointer_table as usize
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_table_offset() -> i32 {
        Self::SHARED_TRUSTED_POINTER_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn stack_guard_address(this: *const Self) -> usize { &raw const (*this).stack_guard as usize }

    #[inline]
    pub unsafe fn stack_guard_offset() -> i32 { Self::STACK_GUARD_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32) }

    #[inline]
    pub unsafe fn stack_is_iterable_address(this: *const Self) -> usize {
        &raw const (*this).stack_is_iterable as usize
    }

    #[inline]
    pub unsafe fn stack_is_iterable_offset() -> i32 {
        Self::STACK_IS_ITERABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn stress_deopt_count_address(this: *const Self) -> usize {
        &raw const (*this).stress_deopt_count as usize
    }

    #[inline]
    pub unsafe fn stress_deopt_count_offset() -> i32 {
        Self::STRESS_DEOPT_COUNT_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn tables_alignment_padding_address(this: *const Self) -> usize {
        &raw const (*this).tables_alignment_padding as usize
    }

    #[inline]
    pub unsafe fn tables_alignment_padding_offset() -> i32 {
        Self::TABLES_ALIGNMENT_PADDING_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn thread_local_top_address(this: *const Self) -> usize { &raw const (*this).thread_local_top as usize }

    #[inline]
    pub unsafe fn thread_local_top_offset() -> i32 {
        Self::THREAD_LOCAL_TOP_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn trusted_cage_base_address(this: *const Self) -> usize {
        &raw const (*this).trusted_cage_base as usize
    }

    #[inline]
    pub unsafe fn trusted_cage_base_offset() -> i32 {
        Self::TRUSTED_CAGE_BASE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn trusted_pointer_publishing_scope_address(this: *const Self) -> usize {
        &raw const (*this).trusted_pointer_publishing_scope as usize
    }

    #[inline]
    pub unsafe fn trusted_pointer_publishing_scope_offset() -> i32 {
        Self::TRUSTED_POINTER_PUBLISHING_SCOPE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn trusted_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).trusted_pointer_table as usize
    }

    #[inline]
    pub unsafe fn trusted_pointer_table_offset() -> i32 {
        Self::TRUSTED_POINTER_TABLE_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn uses_shared_heap_flag_address(this: *const Self) -> usize {
        &raw const (*this).uses_shared_heap_flag as usize
    }

    #[inline]
    pub unsafe fn uses_shared_heap_flag_offset() -> i32 {
        Self::USES_SHARED_HEAP_FLAG_OFFSET.wrapping_sub(Self::ISOLATE_ROOT_BIAS as i32)
    }

    #[inline]
    pub unsafe fn c_entry_fp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, c_entry_fp))
    }

    #[inline]
    pub unsafe fn c_entry_fp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, c_entry_fp) as i32)
    }

    #[inline]
    pub unsafe fn c_function_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, c_function))
    }

    #[inline]
    pub unsafe fn c_function_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, c_function) as i32)
    }

    #[inline]
    pub unsafe fn central_stack_limit_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, central_stack_limit))
    }

    #[inline]
    pub unsafe fn central_stack_limit_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, central_stack_limit) as i32)
    }

    #[inline]
    pub unsafe fn central_stack_sp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, central_stack_sp))
    }

    #[inline]
    pub unsafe fn central_stack_sp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, central_stack_sp) as i32)
    }

    #[inline]
    pub unsafe fn context_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, context))
    }

    #[inline]
    pub unsafe fn context_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, context) as i32)
    }

    #[inline]
    pub unsafe fn entered_context_capacity_address(this: *const Self) -> usize {
        Self::handle_scope_implementer_address(this).wrapping_add(
            HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*CAPACITY_OFFSET.p()) as i32 as usize,
        )
    }

    #[inline]
    pub unsafe fn entered_context_capacity_offset() -> i32 {
        Self::handle_scope_implementer_offset()
            .wrapping_add(HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*CAPACITY_OFFSET.p()) as i32)
    }

    #[inline]
    pub unsafe fn entered_context_count_address(this: *const Self) -> usize {
        Self::handle_scope_implementer_address(this).wrapping_add(HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*SIZE_OFFSET.p()) as i32 as usize)
    }

    #[inline]
    pub unsafe fn entered_context_count_offset() -> i32 {
        Self::handle_scope_implementer_offset()
            .wrapping_add(HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*SIZE_OFFSET.p()) as i32)
    }

    #[inline]
    pub unsafe fn entered_context_data_address(this: *const Self) -> usize {
        Self::handle_scope_implementer_address(this).wrapping_add(HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*DATA_OFFSET.p()) as i32 as usize)
    }

    #[inline]
    pub unsafe fn entered_context_data_offset() -> i32 {
        Self::handle_scope_implementer_offset()
            .wrapping_add(HandleScopeImplementer::ENTERED_CONTEXTS_OFFSET.wrapping_add(*DATA_OFFSET.p()) as i32)
    }

    #[inline]
    pub unsafe fn exception_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, exception))
    }

    #[inline]
    pub unsafe fn exception_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, exception) as i32)
    }

    #[inline]
    pub unsafe fn handle_scope_level_address(this: *const Self) -> usize {
        Self::handle_scope_data_address(this).wrapping_add(offset_of!(HandleScopeData, level_))
    }

    #[inline]
    pub unsafe fn handle_scope_level_offset() -> i32 {
        Self::handle_scope_data_offset().wrapping_add(offset_of!(HandleScopeData, level_) as i32)
    }

    #[inline]
    pub unsafe fn handle_scope_limit_address(this: *const Self) -> usize {
        Self::handle_scope_data_address(this).wrapping_add(offset_of!(HandleScopeData, limit))
    }

    #[inline]
    pub unsafe fn handle_scope_limit_offset() -> i32 {
        Self::handle_scope_data_offset().wrapping_add(offset_of!(HandleScopeData, limit) as i32)
    }

    #[inline]
    pub unsafe fn handle_scope_next_address(this: *const Self) -> usize {
        Self::handle_scope_data_address(this).wrapping_add(offset_of!(HandleScopeData, next))
    }

    #[inline]
    pub unsafe fn handle_scope_next_offset() -> i32 {
        Self::handle_scope_data_offset().wrapping_add(offset_of!(HandleScopeData, next) as i32)
    }

    #[inline]
    pub unsafe fn handler_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, handler))
    }

    #[inline]
    pub unsafe fn handler_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, handler) as i32)
    }

    #[inline]
    pub unsafe fn is_on_central_stack_flag_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, is_on_central_stack_flag))
    }

    #[inline]
    pub unsafe fn is_on_central_stack_flag_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, is_on_central_stack_flag) as i32)
    }

    #[inline]
    pub unsafe fn isolate_address_address(this: *const Self) -> usize { Self::isolate_data_address(this) }

    #[inline]
    pub unsafe fn isolate_address_offset() -> i32 { Self::isolate_data_offset() }

    #[inline]
    pub unsafe fn js_entry_sp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, js_entry_sp))
    }

    #[inline]
    pub unsafe fn js_entry_sp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, js_entry_sp) as i32)
    }

    #[inline]
    pub unsafe fn jslimit_address(this: *const Self) -> usize {
        Self::stack_guard_address(this).wrapping_add(StackGuard::jslimit_offset() as usize)
    }

    #[inline]
    pub unsafe fn jslimit_offset() -> i32 { Self::stack_guard_offset().wrapping_add(StackGuard::jslimit_offset()) }

    #[inline]
    pub unsafe fn last_entered_context_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, last_entered_context))
    }

    #[inline]
    pub unsafe fn last_entered_context_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, last_entered_context) as i32)
    }

    #[inline]
    pub unsafe fn new_allocation_info_limit_address(this: *const Self) -> usize {
        Self::new_allocation_info_address(this).wrapping_add(LinearAllocationArea::limit_offset() as usize)
    }

    #[inline]
    pub unsafe fn new_allocation_info_limit_offset() -> i32 {
        Self::new_allocation_info_offset().wrapping_add(LinearAllocationArea::limit_offset())
    }

    #[inline]
    pub unsafe fn new_allocation_info_start_address(this: *const Self) -> usize {
        Self::new_allocation_info_address(this).wrapping_add(LinearAllocationArea::start_offset() as usize)
    }

    #[inline]
    pub unsafe fn new_allocation_info_start_offset() -> i32 {
        Self::new_allocation_info_offset().wrapping_add(LinearAllocationArea::start_offset())
    }

    #[inline]
    pub unsafe fn new_allocation_info_top_address(this: *const Self) -> usize {
        Self::new_allocation_info_address(this).wrapping_add(LinearAllocationArea::top_offset() as usize)
    }

    #[inline]
    pub unsafe fn new_allocation_info_top_offset() -> i32 {
        Self::new_allocation_info_offset().wrapping_add(LinearAllocationArea::top_offset())
    }

    #[inline]
    pub unsafe fn no_heap_write_interrupt_request_address(this: *const Self) -> usize {
        Self::stack_guard_address(this).wrapping_add(StackGuard::no_heap_write_interrupt_request_offset() as usize)
    }

    #[inline]
    pub unsafe fn no_heap_write_interrupt_request_offset() -> i32 {
        Self::stack_guard_offset().wrapping_add(StackGuard::no_heap_write_interrupt_request_offset())
    }

    #[inline]
    pub unsafe fn num_frames_above_pending_handler_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, num_frames_above_pending_handler))
    }

    #[inline]
    pub unsafe fn num_frames_above_pending_handler_offset() -> i32 {
        Self::thread_local_top_offset()
            .wrapping_add(offset_of!(ThreadLocalTop, num_frames_above_pending_handler) as i32)
    }

    #[inline]
    pub unsafe fn old_allocation_info_limit_address(this: *const Self) -> usize {
        Self::old_allocation_info_address(this).wrapping_add(LinearAllocationArea::limit_offset() as usize)
    }

    #[inline]
    pub unsafe fn old_allocation_info_limit_offset() -> i32 {
        Self::old_allocation_info_offset().wrapping_add(LinearAllocationArea::limit_offset())
    }

    #[inline]
    pub unsafe fn old_allocation_info_start_address(this: *const Self) -> usize {
        Self::old_allocation_info_address(this).wrapping_add(LinearAllocationArea::start_offset() as usize)
    }

    #[inline]
    pub unsafe fn old_allocation_info_start_offset() -> i32 {
        Self::old_allocation_info_offset().wrapping_add(LinearAllocationArea::start_offset())
    }

    #[inline]
    pub unsafe fn old_allocation_info_top_address(this: *const Self) -> usize {
        Self::old_allocation_info_address(this).wrapping_add(LinearAllocationArea::top_offset() as usize)
    }

    #[inline]
    pub unsafe fn old_allocation_info_top_offset() -> i32 {
        Self::old_allocation_info_offset().wrapping_add(LinearAllocationArea::top_offset())
    }

    #[inline]
    pub unsafe fn pending_handler_constant_pool_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_constant_pool))
    }

    #[inline]
    pub unsafe fn pending_handler_constant_pool_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_constant_pool) as i32)
    }

    #[inline]
    pub unsafe fn pending_handler_context_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_context))
    }

    #[inline]
    pub unsafe fn pending_handler_context_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_context) as i32)
    }

    #[inline]
    pub unsafe fn pending_handler_entrypoint_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_entrypoint))
    }

    #[inline]
    pub unsafe fn pending_handler_entrypoint_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_entrypoint) as i32)
    }

    #[inline]
    pub unsafe fn pending_handler_fp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_fp))
    }

    #[inline]
    pub unsafe fn pending_handler_fp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_fp) as i32)
    }

    #[inline]
    pub unsafe fn pending_handler_sp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_sp))
    }

    #[inline]
    pub unsafe fn pending_handler_sp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_sp) as i32)
    }

    #[inline]
    pub unsafe fn pending_message_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_message))
    }

    #[inline]
    pub unsafe fn pending_message_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_message) as i32)
    }

    #[inline]
    pub unsafe fn real_jslimit_address(this: *const Self) -> usize {
        Self::stack_guard_address(this).wrapping_add(StackGuard::real_jslimit_offset() as usize)
    }

    #[inline]
    pub unsafe fn real_jslimit_offset() -> i32 {
        Self::stack_guard_offset().wrapping_add(StackGuard::real_jslimit_offset())
    }

    #[inline]
    pub unsafe fn topmost_script_having_context_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, topmost_script_having_context))
    }

    #[inline]
    pub unsafe fn topmost_script_having_context_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, topmost_script_having_context) as i32)
    }

    #[inline]
    pub unsafe fn root_slot_offset(root_index: RootIndex) -> i32 {
        Self::roots_table_offset().wrapping_add(RootsTable::offset_of(root_index))
    }

    #[inline]
    pub unsafe fn builtin_entry_slot_offset(id: Builtin) -> i32 {
        (if Builtins::IsTier0(id) {
            Self::builtin_tier0_entry_table_offset()
        } else {
            Self::builtin_entry_table_offset()
        })
        .wrapping_add(Builtins::ToInt(id).wrapping_mul(SYSTEM_POINTER_SIZE))
    }

    #[inline]
    pub unsafe fn builtin_slot_offset(id: Builtin) -> i32 {
        (if Builtins::IsTier0(id) { Self::builtin_tier0_table_offset() } else { Self::builtin_table_offset() })
            .wrapping_add(Builtins::ToInt(id).wrapping_mul(SYSTEM_POINTER_SIZE))
    }

    #[inline]
    pub unsafe fn new_allocation_info(this: *mut Self) -> *mut LinearAllocationArea {
        &raw mut (*this).new_allocation_info
    }

    #[inline]
    pub unsafe fn old_allocation_info(this: *mut Self) -> *mut LinearAllocationArea {
        &raw mut (*this).old_allocation_info
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_fp(this: *const Self) -> usize { (*this).fast_c_call_caller_fp }

    #[inline]
    pub unsafe fn fast_c_call_caller_pc(this: *const Self) -> usize { (*this).fast_c_call_caller_pc }

    #[inline]
    pub unsafe fn fast_api_call_target(this: *const Self) -> usize { (*this).fast_api_call_target }

    /// The value of kPointerCageBaseRegister.
    #[inline]
    pub unsafe fn cage_base(this: *const Self) -> usize { (*this).cage_base }

    #[inline]
    pub unsafe fn stack_guard(this: *mut Self) -> *mut StackGuard { &raw mut (*this).stack_guard }

    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector(this: *const Self) -> *mut i32 {
        (*this).regexp_static_result_offsets_vector
    }

    #[inline]
    pub unsafe fn set_regexp_static_result_offsets_vector(this: *mut Self, value: *mut i32) {
        (*this).regexp_static_result_offsets_vector = value;
    }

    #[inline]
    pub unsafe fn builtin_tier0_entry_table(this: *mut Self) -> *mut usize {
        &raw mut (*this).builtin_tier0_entry_table as *mut usize
    }

    #[inline]
    pub unsafe fn builtin_tier0_table(this: *mut Self) -> *mut usize {
        &raw mut (*this).builtin_tier0_table as *mut usize
    }

    #[inline]
    pub unsafe fn roots_mut(this: *mut Self) -> *mut RootsTable { &raw mut (*this).roots_table }

    #[inline]
    pub unsafe fn regexp_exec_vector_argument(this: *const Self) -> usize { (*this).regexp_exec_vector_argument }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data(this: *const Self) -> TaggedObject {
        (*this).continuation_preserved_embedder_data
    }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_handle(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::with_location(&raw mut (*this).continuation_preserved_embedder_data as *mut usize)
    }

    #[inline]
    pub unsafe fn set_continuation_preserved_embedder_data(this: *mut Self, data: TaggedObject) {
        (*this).continuation_preserved_embedder_data = data;
    }

    #[inline]
    pub unsafe fn set_current_microtask_queue(this: *mut Self, queue: *mut MicrotaskQueue) {
        (*this).current_microtask_queue = queue;
    }

    #[inline]
    pub unsafe fn roots(this: *const Self) -> *const RootsTable { &raw const (*this).roots_table }

    #[inline]
    pub unsafe fn external_reference_table(this: *mut Self) -> *mut ExternalReferenceTable {
        &raw mut (*this).external_reference_table
    }

    #[inline]
    pub unsafe fn handle_scope_implementer(this: *mut Self) -> *mut HandleScopeImplementer {
        &raw mut (*this).handle_scope_implementer
    }

    #[inline]
    pub unsafe fn builtin_entry_table(this: *mut Self) -> *mut usize {
        &raw mut (*this).builtin_entry_table as *mut usize
    }

    #[inline]
    pub unsafe fn builtin_table(this: *mut Self) -> *mut usize { &raw mut (*this).builtin_table as *mut usize }

    #[inline]
    pub unsafe fn active_stack(this: *mut Self) -> *mut StackMemory { (*this).active_stack }

    #[inline]
    pub unsafe fn set_active_stack(this: *mut Self, stack: *mut StackMemory) { (*this).active_stack = stack; }

    #[inline]
    pub unsafe fn active_suspender(this: *mut Self) -> Tagged<WasmSuspenderObject> { (*this).active_suspender }

    #[inline]
    pub unsafe fn set_active_suspender(this: *mut Self, v: Tagged<WasmSuspenderObject>) {
        (*this).active_suspender = v;
    }

    /// Accessors for storage of raw arguments for runtime functions.
    #[inline]
    pub unsafe fn get_raw_argument<T: Copy>(this: *const Self, index: u32) -> T {
        *(&raw const (*(&raw const (*this).raw_arguments as *const RawArgument).offset(index as isize)).storage
            as *const T)
    }

    #[inline]
    pub unsafe fn allocation_site_cache(this: *const Self) -> *mut AllocationSiteCache { (*this).allocation_site_cache }

    #[inline]
    pub unsafe fn set_allocation_site_cache(this: *mut Self, cache: *mut AllocationSiteCache) {
        (*this).allocation_site_cache = cache;
    }

    #[inline]
    pub unsafe fn stack_is_iterable(this: *const Self) -> bool { (*this).stack_is_iterable != 0 }

    #[inline]
    pub unsafe fn is_marking(this: *const Self) -> bool { Self::is_any_marking_active(this) }

    #[inline]
    pub unsafe fn is_local_marking(this: *const Self) -> bool {
        !bitand::<IsolateMarkingFlag>(
            (*this).is_marking_flag,
            bitor(IsolateMarkingFlag::LocalMajorMarking, IsolateMarkingFlag::LocalMinorMarking),
        )
        .eq_2(IsolateMarkingFlag::NoMarking)
    }

    #[inline]
    pub unsafe fn is_shared_marking(this: *const Self) -> bool {
        (*this)
            .is_marking_flag
            .contains(IsolateMarkingFlags::from_flag_isolate_marking_flag(IsolateMarkingFlag::SharedMarking))
    }

    #[inline]
    pub unsafe fn is_any_marking_active(this: *const Self) -> bool {
        !(*this).is_marking_flag.eq_2(IsolateMarkingFlag::NoMarking)
    }

    #[inline]
    pub unsafe fn set_marking_flag(this: *mut Self, flag: IsolateMarkingFlag, value: bool) {
        IsolateMarkingFlags::set(&raw mut (*this).is_marking_flag, flag, value);
    }

    #[inline]
    pub unsafe fn get_offset(id: IsolateFieldId) -> i32 {
        match id {
            IsolateFieldId::CageBase => Self::cage_base_offset(),
            IsolateFieldId::StackGuard => Self::stack_guard_offset(),
            IsolateFieldId::IsMarkingFlag => Self::is_marking_flag_offset(),
            IsolateFieldId::IsMarkingFlagPadding => Self::is_marking_flag_padding_offset(),
            IsolateFieldId::IsSharedSpaceIsolateFlag => Self::is_shared_space_isolate_flag_offset(),
            IsolateFieldId::UsesSharedHeapFlag => Self::uses_shared_heap_flag_offset(),
            IsolateFieldId::ExecutionMode => Self::execution_mode_offset(),
            IsolateFieldId::StackIsIterable => Self::stack_is_iterable_offset(),
            IsolateFieldId::ErrorMessageParam => Self::error_message_param_offset(),
            IsolateFieldId::HasLazyClosures => Self::has_lazy_closures_offset(),
            IsolateFieldId::TablesAlignmentPadding => Self::tables_alignment_padding_offset(),
            IsolateFieldId::RegExpStaticResultOffsetsVector => Self::regexp_static_result_offsets_vector_offset(),
            IsolateFieldId::BuiltinTier0EntryTable => Self::builtin_tier0_entry_table_offset(),
            IsolateFieldId::BuiltinsTier0Table => Self::builtin_tier0_table_offset(),
            IsolateFieldId::NewAllocationInfo => Self::new_allocation_info_offset(),
            IsolateFieldId::OldAllocationInfo => Self::old_allocation_info_offset(),
            IsolateFieldId::LastYoungAllocation => Self::last_young_allocation_offset(),
            IsolateFieldId::KkFastCCallAlignmentPaddingOffset => Self::fast_c_call_alignment_padding_offset(),
            IsolateFieldId::FastCCallCallerPC => Self::fast_c_call_caller_pc_offset(),
            IsolateFieldId::FastCCallCallerFP => Self::fast_c_call_caller_fp_offset(),
            IsolateFieldId::FastApiCallTarget => Self::fast_api_call_target_offset(),
            IsolateFieldId::LongTaskStatsCounter => Self::long_task_stats_counter_offset(),
            IsolateFieldId::ThreadLocalTop => Self::thread_local_top_offset(),
            IsolateFieldId::HandleScopeData => Self::handle_scope_data_offset(),
            IsolateFieldId::HandleScopeImplementer => Self::handle_scope_implementer_offset(),
            IsolateFieldId::EmbedderData => Self::embedder_data_offset(),
            IsolateFieldId::ExternalPointerTable => Self::external_pointer_table_offset(),
            IsolateFieldId::SharedExternalPointerTable => Self::shared_external_pointer_table_offset(),
            IsolateFieldId::CppHeapPointerTable => Self::cpp_heap_pointer_table_offset(),
            IsolateFieldId::TrustedCageBase => Self::trusted_cage_base_offset(),
            IsolateFieldId::TrustedPointerTable => Self::trusted_pointer_table_offset(),
            IsolateFieldId::SharedTrustedPointerTable => Self::shared_trusted_pointer_table_offset(),
            IsolateFieldId::TrustedPointerPublishingScope => Self::trusted_pointer_publishing_scope_offset(),
            IsolateFieldId::JSDispatchTable => Self::js_dispatch_table_offset(),
            IsolateFieldId::ApiCallbackThunkArgument => Self::api_callback_thunk_argument_offset(),
            IsolateFieldId::RegexpExecVectorArgument => Self::regexp_exec_vector_argument_offset(),
            IsolateFieldId::ContinuationPreservedEmbedderData => Self::continuation_preserved_embedder_data_offset(),
            IsolateFieldId::CurrentMicrotaskQueue => Self::current_microtask_queue_offset(),
            IsolateFieldId::CurrentMicrotaskNativeContext => Self::current_microtask_native_context_offset(),
            IsolateFieldId::AllocationSiteCache => Self::allocation_site_cache_offset(),
            IsolateFieldId::RootsTable => Self::roots_table_offset(),
            IsolateFieldId::ExternalReferenceTable => Self::external_reference_table_offset(),
            IsolateFieldId::BuiltinEntryTable => Self::builtin_entry_table_offset(),
            IsolateFieldId::BuiltinTable => Self::builtin_table_offset(),
            IsolateFieldId::ActiveStack => Self::active_stack_offset(),
            IsolateFieldId::ActiveSuspender => Self::active_suspender_offset(),
            IsolateFieldId::DateCacheStamp => Self::date_cache_stamp_offset(),
            IsolateFieldId::IsDateCacheUsed => Self::is_date_cache_used_offset(),
            IsolateFieldId::DefaultLocaleMayRequireSpecialCaseMapping => {
                Self::default_locale_may_require_special_case_mapping_offset()
            }
            IsolateFieldId::RawArgumentsPadding => Self::raw_arguments_padding_offset(),
            IsolateFieldId::RawArguments => Self::raw_arguments_offset(),
            IsolateFieldId::StressDeoptCount => Self::stress_deopt_count_offset(),
            IsolateFieldId::CpuFeatures => Self::cpu_features_offset(),
            IsolateFieldId::IsolateAddress => Self::isolate_address_offset(),
            IsolateFieldId::Context => Self::context_offset(),
            IsolateFieldId::LastEnteredContext => Self::last_entered_context_offset(),
            IsolateFieldId::Exception => Self::exception_offset(),
            IsolateFieldId::PendingMessage => Self::pending_message_offset(),
            IsolateFieldId::TopmostScriptHavingContext => Self::topmost_script_having_context_offset(),
            IsolateFieldId::CEntryFP => Self::c_entry_fp_offset(),
            IsolateFieldId::Handler => Self::handler_offset(),
            IsolateFieldId::CFunction => Self::c_function_offset(),
            IsolateFieldId::PendingHandlerContext => Self::pending_handler_context_offset(),
            IsolateFieldId::PendingHandlerEntrypoint => Self::pending_handler_entrypoint_offset(),
            IsolateFieldId::PendingHandlerConstantPool => Self::pending_handler_constant_pool_offset(),
            IsolateFieldId::PendingHandlerFP => Self::pending_handler_fp_offset(),
            IsolateFieldId::PendingHandlerSP => Self::pending_handler_sp_offset(),
            IsolateFieldId::NumFramesAbovePendingHandler => Self::num_frames_above_pending_handler_offset(),
            IsolateFieldId::IsOnCentralStackFlag => Self::is_on_central_stack_flag_offset(),
            IsolateFieldId::CentralStackSP => Self::central_stack_sp_offset(),
            IsolateFieldId::CentralStackLimit => Self::central_stack_limit_offset(),
            IsolateFieldId::JSEntrySP => Self::js_entry_sp_offset(),
            IsolateFieldId::HandleScopeLevel => Self::handle_scope_level_offset(),
            IsolateFieldId::HandleScopeNext => Self::handle_scope_next_offset(),
            IsolateFieldId::HandleScopeLimit => Self::handle_scope_limit_offset(),
            IsolateFieldId::EnteredContextCount => Self::entered_context_count_offset(),
            IsolateFieldId::EnteredContextCapacity => Self::entered_context_capacity_offset(),
            IsolateFieldId::EnteredContextData => Self::entered_context_data_offset(),
            IsolateFieldId::NewAllocationInfoStart => Self::new_allocation_info_start_offset(),
            IsolateFieldId::NewAllocationInfoTop => Self::new_allocation_info_top_offset(),
            IsolateFieldId::NewAllocationInfoLimit => Self::new_allocation_info_limit_offset(),
            IsolateFieldId::OldAllocationInfoStart => Self::old_allocation_info_start_offset(),
            IsolateFieldId::OldAllocationInfoTop => Self::old_allocation_info_top_offset(),
            IsolateFieldId::OldAllocationInfoLimit => Self::old_allocation_info_limit_offset(),
            IsolateFieldId::JsLimit => Self::jslimit_offset(),
            IsolateFieldId::RealJsLimit => Self::real_jslimit_offset(),
            IsolateFieldId::NoHeapWriteInterruptRequest => Self::no_heap_write_interrupt_request_offset(),
        }
    }

    #[inline]
    pub unsafe fn get_address(this: *const Self, id: IsolateFieldId) -> usize {
        match id {
            IsolateFieldId::CageBase => Self::cage_base_address(this),
            IsolateFieldId::StackGuard => Self::stack_guard_address(this),
            IsolateFieldId::IsMarkingFlag => Self::is_marking_flag_address(this),
            IsolateFieldId::IsMarkingFlagPadding => Self::is_marking_flag_padding_address(this),
            IsolateFieldId::IsSharedSpaceIsolateFlag => Self::is_shared_space_isolate_flag_address(this),
            IsolateFieldId::UsesSharedHeapFlag => Self::uses_shared_heap_flag_address(this),
            IsolateFieldId::ExecutionMode => Self::execution_mode_address(this),
            IsolateFieldId::StackIsIterable => Self::stack_is_iterable_address(this),
            IsolateFieldId::ErrorMessageParam => Self::error_message_param_address(this),
            IsolateFieldId::HasLazyClosures => Self::has_lazy_closures_address(this),
            IsolateFieldId::TablesAlignmentPadding => Self::tables_alignment_padding_address(this),
            IsolateFieldId::RegExpStaticResultOffsetsVector => Self::regexp_static_result_offsets_vector_address(this),
            IsolateFieldId::BuiltinTier0EntryTable => Self::builtin_tier0_entry_table_address(this),
            IsolateFieldId::BuiltinsTier0Table => Self::builtin_tier0_table_address(this),
            IsolateFieldId::NewAllocationInfo => Self::new_allocation_info_address(this),
            IsolateFieldId::OldAllocationInfo => Self::old_allocation_info_address(this),
            IsolateFieldId::LastYoungAllocation => Self::last_young_allocation_address(this),
            IsolateFieldId::KkFastCCallAlignmentPaddingOffset => Self::fast_c_call_alignment_padding_address(this),
            IsolateFieldId::FastCCallCallerPC => Self::fast_c_call_caller_pc_address(this),
            IsolateFieldId::FastCCallCallerFP => Self::fast_c_call_caller_fp_address(this),
            IsolateFieldId::FastApiCallTarget => Self::fast_api_call_target_address(this),
            IsolateFieldId::LongTaskStatsCounter => Self::long_task_stats_counter_address(this),
            IsolateFieldId::ThreadLocalTop => Self::thread_local_top_address(this),
            IsolateFieldId::HandleScopeData => Self::handle_scope_data_address(this),
            IsolateFieldId::HandleScopeImplementer => Self::handle_scope_implementer_address(this),
            IsolateFieldId::EmbedderData => Self::embedder_data_address(this),
            IsolateFieldId::ExternalPointerTable => Self::external_pointer_table_address(this),
            IsolateFieldId::SharedExternalPointerTable => Self::shared_external_pointer_table_address(this),
            IsolateFieldId::CppHeapPointerTable => Self::cpp_heap_pointer_table_address(this),
            IsolateFieldId::TrustedCageBase => Self::trusted_cage_base_address(this),
            IsolateFieldId::TrustedPointerTable => Self::trusted_pointer_table_address(this),
            IsolateFieldId::SharedTrustedPointerTable => Self::shared_trusted_pointer_table_address(this),
            IsolateFieldId::TrustedPointerPublishingScope => Self::trusted_pointer_publishing_scope_address(this),
            IsolateFieldId::JSDispatchTable => Self::js_dispatch_table_address(this),
            IsolateFieldId::ApiCallbackThunkArgument => Self::api_callback_thunk_argument_address(this),
            IsolateFieldId::RegexpExecVectorArgument => Self::regexp_exec_vector_argument_address(this),
            IsolateFieldId::ContinuationPreservedEmbedderData => {
                Self::continuation_preserved_embedder_data_address(this)
            }
            IsolateFieldId::CurrentMicrotaskQueue => Self::current_microtask_queue_address(this),
            IsolateFieldId::CurrentMicrotaskNativeContext => Self::current_microtask_native_context_address(this),
            IsolateFieldId::AllocationSiteCache => Self::allocation_site_cache_address(this),
            IsolateFieldId::RootsTable => Self::roots_table_address(this),
            IsolateFieldId::ExternalReferenceTable => Self::external_reference_table_address(this),
            IsolateFieldId::BuiltinEntryTable => Self::builtin_entry_table_address(this),
            IsolateFieldId::BuiltinTable => Self::builtin_table_address(this),
            IsolateFieldId::ActiveStack => Self::active_stack_address(this),
            IsolateFieldId::ActiveSuspender => Self::active_suspender_address(this),
            IsolateFieldId::DateCacheStamp => Self::date_cache_stamp_address(this),
            IsolateFieldId::IsDateCacheUsed => Self::is_date_cache_used_address(this),
            IsolateFieldId::DefaultLocaleMayRequireSpecialCaseMapping => {
                Self::default_locale_may_require_special_case_mapping_address(this)
            }
            IsolateFieldId::RawArgumentsPadding => Self::raw_arguments_padding_address(this),
            IsolateFieldId::RawArguments => Self::raw_arguments_address(this),
            IsolateFieldId::StressDeoptCount => Self::stress_deopt_count_address(this),
            IsolateFieldId::CpuFeatures => Self::cpu_features_address(this),
            IsolateFieldId::IsolateAddress => Self::isolate_address_address(this),
            IsolateFieldId::Context => Self::context_address(this),
            IsolateFieldId::LastEnteredContext => Self::last_entered_context_address(this),
            IsolateFieldId::Exception => Self::exception_address(this),
            IsolateFieldId::PendingMessage => Self::pending_message_address(this),
            IsolateFieldId::TopmostScriptHavingContext => Self::topmost_script_having_context_address(this),
            IsolateFieldId::CEntryFP => Self::c_entry_fp_address(this),
            IsolateFieldId::Handler => Self::handler_address(this),
            IsolateFieldId::CFunction => Self::c_function_address(this),
            IsolateFieldId::PendingHandlerContext => Self::pending_handler_context_address(this),
            IsolateFieldId::PendingHandlerEntrypoint => Self::pending_handler_entrypoint_address(this),
            IsolateFieldId::PendingHandlerConstantPool => Self::pending_handler_constant_pool_address(this),
            IsolateFieldId::PendingHandlerFP => Self::pending_handler_fp_address(this),
            IsolateFieldId::PendingHandlerSP => Self::pending_handler_sp_address(this),
            IsolateFieldId::NumFramesAbovePendingHandler => Self::num_frames_above_pending_handler_address(this),
            IsolateFieldId::IsOnCentralStackFlag => Self::is_on_central_stack_flag_address(this),
            IsolateFieldId::CentralStackSP => Self::central_stack_sp_address(this),
            IsolateFieldId::CentralStackLimit => Self::central_stack_limit_address(this),
            IsolateFieldId::JSEntrySP => Self::js_entry_sp_address(this),
            IsolateFieldId::HandleScopeLevel => Self::handle_scope_level_address(this),
            IsolateFieldId::HandleScopeNext => Self::handle_scope_next_address(this),
            IsolateFieldId::HandleScopeLimit => Self::handle_scope_limit_address(this),
            IsolateFieldId::EnteredContextCount => Self::entered_context_count_address(this),
            IsolateFieldId::EnteredContextCapacity => Self::entered_context_capacity_address(this),
            IsolateFieldId::EnteredContextData => Self::entered_context_data_address(this),
            IsolateFieldId::NewAllocationInfoStart => Self::new_allocation_info_start_address(this),
            IsolateFieldId::NewAllocationInfoTop => Self::new_allocation_info_top_address(this),
            IsolateFieldId::NewAllocationInfoLimit => Self::new_allocation_info_limit_address(this),
            IsolateFieldId::OldAllocationInfoStart => Self::old_allocation_info_start_address(this),
            IsolateFieldId::OldAllocationInfoTop => Self::old_allocation_info_top_address(this),
            IsolateFieldId::OldAllocationInfoLimit => Self::old_allocation_info_limit_address(this),
            IsolateFieldId::JsLimit => Self::jslimit_address(this),
            IsolateFieldId::RealJsLimit => Self::real_jslimit_address(this),
            IsolateFieldId::NoHeapWriteInterruptRequest => Self::no_heap_write_interrupt_request_address(this),
        }
    }
}
