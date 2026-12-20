// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-data.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{HandleScopeData, Internals, kNullAddress};
use crate::lib::__atomic::atomic::atomic_u8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::{Flags, base_op_and_T_T_19eff};
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::x64::constants_x64::kRootRegisterBias;
use crate::src::common::globals::{
    IsolateExecutionModeFlag, IsolateMarkingFlag, isolate_execution_mode_flag, isolate_marking_flag, kDoubleSize,
    kInt32Size, kSizetSize, kSystemPointerSize, kUInt64Size, kUInt8Size, op_or,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::{IsolateFieldId, isolate_field_id, kFastCCallAlignmentPaddingCount};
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
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::{RootIndex, RootsTable, root_index};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::utils::detachable_vector::{
    DetachableVectorBase_kCapacityOffset, DetachableVectorBase_kDataOffset, DetachableVectorBase_kSizeOffset,
};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::wasm_objects::WasmSuspenderObject;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBuiltinDispatchHandleRoot {
    pub _empty: u8,
}

pub type JSBuiltinDispatchHandleRoot_Idx = u32;
impl JSBuiltinDispatchHandleRoot {
    pub const kProxyRevoke: JSBuiltinDispatchHandleRoot_Idx = 0;
    pub const kAsyncFromSyncIteratorCloseSyncAndRethrow: JSBuiltinDispatchHandleRoot_Idx = 1;
    pub const kAsyncFunctionAwaitRejectClosure: JSBuiltinDispatchHandleRoot_Idx = 2;
    pub const kAsyncFunctionAwaitResolveClosure: JSBuiltinDispatchHandleRoot_Idx = 3;
    pub const kAsyncGeneratorAwaitRejectClosure: JSBuiltinDispatchHandleRoot_Idx = 4;
    pub const kAsyncGeneratorAwaitResolveClosure: JSBuiltinDispatchHandleRoot_Idx = 5;
    pub const kAsyncGeneratorYieldWithAwaitResolveClosure: JSBuiltinDispatchHandleRoot_Idx = 6;
    pub const kAsyncGeneratorReturnClosedResolveClosure: JSBuiltinDispatchHandleRoot_Idx = 7;
    pub const kAsyncGeneratorReturnClosedRejectClosure: JSBuiltinDispatchHandleRoot_Idx = 8;
    pub const kAsyncGeneratorReturnResolveClosure: JSBuiltinDispatchHandleRoot_Idx = 9;
    pub const kAsyncIteratorValueUnwrap: JSBuiltinDispatchHandleRoot_Idx = 10;
    pub const kArrayFromAsyncArrayLikeOnFulfilled: JSBuiltinDispatchHandleRoot_Idx = 11;
    pub const kArrayFromAsyncArrayLikeOnRejected: JSBuiltinDispatchHandleRoot_Idx = 12;
    pub const kArrayFromAsyncIterableOnFulfilled: JSBuiltinDispatchHandleRoot_Idx = 13;
    pub const kArrayFromAsyncIterableOnRejected: JSBuiltinDispatchHandleRoot_Idx = 14;
    pub const kPromiseCapabilityDefaultResolve: JSBuiltinDispatchHandleRoot_Idx = 15;
    pub const kPromiseCapabilityDefaultReject: JSBuiltinDispatchHandleRoot_Idx = 16;
    pub const kPromiseGetCapabilitiesExecutor: JSBuiltinDispatchHandleRoot_Idx = 17;
    pub const kPromiseAllSettledResolveElementClosure: JSBuiltinDispatchHandleRoot_Idx = 18;
    pub const kPromiseAllSettledRejectElementClosure: JSBuiltinDispatchHandleRoot_Idx = 19;
    pub const kPromiseAllResolveElementClosure: JSBuiltinDispatchHandleRoot_Idx = 20;
    pub const kPromiseAnyRejectElementClosure: JSBuiltinDispatchHandleRoot_Idx = 21;
    pub const kPromiseThrowerFinally: JSBuiltinDispatchHandleRoot_Idx = 22;
    pub const kPromiseValueThunkFinally: JSBuiltinDispatchHandleRoot_Idx = 23;
    pub const kPromiseThenFinally: JSBuiltinDispatchHandleRoot_Idx = 24;
    pub const kPromiseCatchFinally: JSBuiltinDispatchHandleRoot_Idx = 25;
    pub const kShadowRealmImportValueFulfilled: JSBuiltinDispatchHandleRoot_Idx = 26;
    pub const kAsyncIteratorPrototypeAsyncDisposeResolveClosure: JSBuiltinDispatchHandleRoot_Idx = 27;
    pub const kCount: JSBuiltinDispatchHandleRoot_Idx = 28;
    pub const kFirst: JSBuiltinDispatchHandleRoot_Idx = 0;

    #[inline]
    pub unsafe fn to_builtin(idx: JSBuiltinDispatchHandleRoot_Idx) -> Builtin {
        *__Cr_array_b7f31::<Builtin, 28>::op_index(
            &mut __Cr_array_b7f31::<Builtin, 28> {
                __elems_: [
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
    pub unsafe fn to_idx(builtin: Builtin) -> JSBuiltinDispatchHandleRoot_Idx {
        match builtin {
            builtin::ProxyRevoke => Self::kProxyRevoke,
            builtin::AsyncFromSyncIteratorCloseSyncAndRethrow => Self::kAsyncFromSyncIteratorCloseSyncAndRethrow,
            builtin::AsyncFunctionAwaitRejectClosure => Self::kAsyncFunctionAwaitRejectClosure,
            builtin::AsyncFunctionAwaitResolveClosure => Self::kAsyncFunctionAwaitResolveClosure,
            builtin::AsyncGeneratorAwaitRejectClosure => Self::kAsyncGeneratorAwaitRejectClosure,
            builtin::AsyncGeneratorAwaitResolveClosure => Self::kAsyncGeneratorAwaitResolveClosure,
            builtin::AsyncGeneratorYieldWithAwaitResolveClosure => Self::kAsyncGeneratorYieldWithAwaitResolveClosure,
            builtin::AsyncGeneratorReturnClosedResolveClosure => Self::kAsyncGeneratorReturnClosedResolveClosure,
            builtin::AsyncGeneratorReturnClosedRejectClosure => Self::kAsyncGeneratorReturnClosedRejectClosure,
            builtin::AsyncGeneratorReturnResolveClosure => Self::kAsyncGeneratorReturnResolveClosure,
            builtin::AsyncIteratorValueUnwrap => Self::kAsyncIteratorValueUnwrap,
            builtin::ArrayFromAsyncArrayLikeOnFulfilled => Self::kArrayFromAsyncArrayLikeOnFulfilled,
            builtin::ArrayFromAsyncArrayLikeOnRejected => Self::kArrayFromAsyncArrayLikeOnRejected,
            builtin::ArrayFromAsyncIterableOnFulfilled => Self::kArrayFromAsyncIterableOnFulfilled,
            builtin::ArrayFromAsyncIterableOnRejected => Self::kArrayFromAsyncIterableOnRejected,
            builtin::PromiseCapabilityDefaultResolve => Self::kPromiseCapabilityDefaultResolve,
            builtin::PromiseCapabilityDefaultReject => Self::kPromiseCapabilityDefaultReject,
            builtin::PromiseGetCapabilitiesExecutor => Self::kPromiseGetCapabilitiesExecutor,
            builtin::PromiseAllSettledResolveElementClosure => Self::kPromiseAllSettledResolveElementClosure,
            builtin::PromiseAllSettledRejectElementClosure => Self::kPromiseAllSettledRejectElementClosure,
            builtin::PromiseAllResolveElementClosure => Self::kPromiseAllResolveElementClosure,
            builtin::PromiseAnyRejectElementClosure => Self::kPromiseAnyRejectElementClosure,
            builtin::PromiseThrowerFinally => Self::kPromiseThrowerFinally,
            builtin::PromiseValueThunkFinally => Self::kPromiseValueThunkFinally,
            builtin::PromiseThenFinally => Self::kPromiseThenFinally,
            builtin::PromiseCatchFinally => Self::kPromiseCatchFinally,
            builtin::ShadowRealmImportValueFulfilled => Self::kShadowRealmImportValueFulfilled,
            builtin::AsyncIteratorPrototypeAsyncDisposeResolveClosure => {
                Self::kAsyncIteratorPrototypeAsyncDisposeResolveClosure
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn to_idx_RootIndex(root_idx: RootIndex) -> JSBuiltinDispatchHandleRoot_Idx {
        match root_idx {
            root_index::kProxyRevokeSharedFun => Self::kProxyRevoke,
            root_index::kAsyncFromSyncIteratorCloseSyncAndRethrowSharedFun => {
                Self::kAsyncFromSyncIteratorCloseSyncAndRethrow
            }
            root_index::kAsyncFunctionAwaitRejectClosureSharedFun => Self::kAsyncFunctionAwaitRejectClosure,
            root_index::kAsyncFunctionAwaitResolveClosureSharedFun => Self::kAsyncFunctionAwaitResolveClosure,
            root_index::kAsyncGeneratorAwaitRejectClosureSharedFun => Self::kAsyncGeneratorAwaitRejectClosure,
            root_index::kAsyncGeneratorAwaitResolveClosureSharedFun => Self::kAsyncGeneratorAwaitResolveClosure,
            root_index::kAsyncGeneratorYieldWithAwaitResolveClosureSharedFun => {
                Self::kAsyncGeneratorYieldWithAwaitResolveClosure
            }
            root_index::kAsyncGeneratorReturnClosedResolveClosureSharedFun => {
                Self::kAsyncGeneratorReturnClosedResolveClosure
            }
            root_index::kAsyncGeneratorReturnClosedRejectClosureSharedFun => {
                Self::kAsyncGeneratorReturnClosedRejectClosure
            }
            root_index::kAsyncGeneratorReturnResolveClosureSharedFun => Self::kAsyncGeneratorReturnResolveClosure,
            root_index::kAsyncIteratorValueUnwrapSharedFun => Self::kAsyncIteratorValueUnwrap,
            root_index::kArrayFromAsyncArrayLikeOnFulfilledSharedFun => Self::kArrayFromAsyncArrayLikeOnFulfilled,
            root_index::kArrayFromAsyncArrayLikeOnRejectedSharedFun => Self::kArrayFromAsyncArrayLikeOnRejected,
            root_index::kArrayFromAsyncIterableOnFulfilledSharedFun => Self::kArrayFromAsyncIterableOnFulfilled,
            root_index::kArrayFromAsyncIterableOnRejectedSharedFun => Self::kArrayFromAsyncIterableOnRejected,
            root_index::kPromiseCapabilityDefaultResolveSharedFun => Self::kPromiseCapabilityDefaultResolve,
            root_index::kPromiseCapabilityDefaultRejectSharedFun => Self::kPromiseCapabilityDefaultReject,
            root_index::kPromiseGetCapabilitiesExecutorSharedFun => Self::kPromiseGetCapabilitiesExecutor,
            root_index::kPromiseAllSettledResolveElementClosureSharedFun => {
                Self::kPromiseAllSettledResolveElementClosure
            }
            root_index::kPromiseAllSettledRejectElementClosureSharedFun => Self::kPromiseAllSettledRejectElementClosure,
            root_index::kPromiseAllResolveElementClosureSharedFun => Self::kPromiseAllResolveElementClosure,
            root_index::kPromiseAnyRejectElementClosureSharedFun => Self::kPromiseAnyRejectElementClosure,
            root_index::kPromiseThrowerFinallySharedFun => Self::kPromiseThrowerFinally,
            root_index::kPromiseValueThunkFinallySharedFun => Self::kPromiseValueThunkFinally,
            root_index::kPromiseThenFinallySharedFun => Self::kPromiseThenFinally,
            root_index::kPromiseCatchFinallySharedFun => Self::kPromiseCatchFinally,
            root_index::kShadowRealmImportValueFulfilledSharedFun => Self::kShadowRealmImportValueFulfilled,
            root_index::kAsyncIteratorPrototypeAsyncDisposeResolveClosureSharedFun => {
                Self::kAsyncIteratorPrototypeAsyncDisposeResolveClosure
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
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
    pub cage_base_: usize,
    /// Fields related to the system and JS stack. In particular, this contains
    /// the stack limit used by stack checks in generated code.
    pub stack_guard_: StackGuard,
    //
    // Hot flags that are regularly checked.
    //
    /// These flags are regularly checked by write barriers.
    pub is_marking_flag_: Flags<u8>,
    pub is_marking_flag_padding_: u8,
    pub is_shared_space_isolate_flag_: u8,
    pub uses_shared_heap_flag_: u8,
    /// Storage for is_profiling and should_check_side_effects booleans.
    /// This value is checked on every API callback/getter call.
    pub execution_mode_: Flags<IsolateExecutionModeFlag, atomic_u8>,
    //
    // Not super hot flags, which are put here because we have to align the
    // builtin entry table to kSystemPointerSize anyway.
    //
    /// Whether the StackFrameIteratorForProfiler can successfully iterate the
    /// current stack. The only valid values are 0 or 1.
    pub stack_is_iterable_: u8,
    /// Field to pass value for error throwing builtins. Currently, it is used to
    /// pass the type of the `Dataview` operation to print out operation's name in
    /// case of an error.
    pub error_message_param_: u8,
    /// Whether we are using SetPrototypeProperties together with LazyClosures.
    pub has_lazy_closures_: u8,
    /// Ensure the following tables are kSystemPointerSize-byte aligned.
    pub tables_alignment_padding_: [u8; IsolateData::kTablesAlignmentPaddingSize as usize],
    /// A pointer to the static offsets vector (used to pass results from the
    /// irregexp engine to the rest of V8), or nullptr if the static offsets
    /// vector is currently in use.
    pub regexp_static_result_offsets_vector_: *mut i32,
    /// Tier 0 tables. See also builtin_entry_table_ and builtin_table_.
    pub builtin_tier0_entry_table_: [usize; crate::builtin_definitions::TIER0_COUNT as usize],
    pub builtin_tier0_table_: [usize; crate::builtin_definitions::TIER0_COUNT as usize],
    pub new_allocation_info_: LinearAllocationArea,
    pub old_allocation_info_: LinearAllocationArea,
    pub last_young_allocation_: usize,
    /// Aligns fast_c_call_XXX fields so that they stay in the same CPU cache line.
    pub fast_c_call_alignment_padding_: [usize; kFastCCallAlignmentPaddingCount as usize],
    /// The FP and PC that are saved right before MacroAssembler::CallCFunction.
    pub fast_c_call_caller_pc_: usize,
    pub fast_c_call_caller_fp_: usize,
    /// The address of the fast API callback right before it's executed from
    /// generated code.
    pub fast_api_call_target_: usize,
    /// Used for implementation of LongTaskStats. Counts the number of potential
    /// long tasks.
    pub long_task_stats_counter_: usize,
    pub thread_local_top_: ThreadLocalTop,
    pub handle_scope_data_: HandleScopeData,
    pub handle_scope_implementer_: HandleScopeImplementer,
    /// These fields are accessed through the API, offsets must be kept in sync
    /// with v8::internal::Internals (in include/v8-internal.h) constants. The
    /// layout consistency is verified in Isolate::CheckIsolateLayout() using
    /// runtime checks.
    pub embedder_data_: [*mut rt::c_void; Internals::kNumIsolateDataSlots as usize],
    // Tables containing pointers to objects outside of the V8 sandbox.
    pub external_pointer_table_: ExternalPointerTable,
    pub shared_external_pointer_table_: *mut ExternalPointerTable,
    pub cpp_heap_pointer_table_: CppHeapPointerTable,
    pub trusted_cage_base_: usize,
    pub trusted_pointer_table_: TrustedPointerTable,
    pub shared_trusted_pointer_table_: *mut TrustedPointerTable,
    pub trusted_pointer_publishing_scope_: *mut TrustedPointerPublishingScope,
    pub js_dispatch_table_: JSDispatchTable,
    /// This is a storage for an additional argument for the Api callback thunk
    /// functions, see InvokeAccessorGetterCallback and InvokeFunctionCallback.
    pub api_callback_thunk_argument_: usize,
    /// Storage for an additional (untagged) argument for
    /// Runtime::kRegExpExecInternal2, required since runtime functions only
    /// accept tagged arguments.
    pub regexp_exec_vector_argument_: usize,
    /// This is data that should be preserved on newly created continuations.
    pub continuation_preserved_embedder_data_: Tagged_Object,
    /// Cache for EnqueueMicrotask: avoids the NativeContext → EPT →
    /// MicrotaskQueue chain when the same NativeContext is seen repeatedly.
    /// Set lazily by EnqueueMicrotask, cleared at the end of RunMicrotasks.
    pub current_microtask_queue_: *mut MicrotaskQueue,
    pub current_microtask_native_context_: Tagged_Object,
    /// Pointer to the direct-mapped AllocationSiteCache owned by Isolate (cleared
    /// on every GC prologue) for JSArray elements transition tracking.
    pub allocation_site_cache_: *mut AllocationSiteCache,
    pub roots_table_: RootsTable,
    pub external_reference_table_: ExternalReferenceTable,
    /// The entry points for builtins. This corresponds to
    /// InstructionStream::InstructionStart() for each InstructionStream object in
    /// the builtins table below. The entry table is in IsolateData for easy access
    /// through kRootRegister.
    pub builtin_entry_table_: [usize; crate::builtin_definitions::COUNT as usize],
    /// The entries in this array are tagged pointers to Code objects.
    pub builtin_table_: [usize; crate::builtin_definitions::COUNT as usize],
    pub active_stack_: *mut StackMemory,
    pub active_suspender_: internal_Tagged_c3d49<WasmSuspenderObject>,
    /// Stamp value which is increased on every
    /// v8::Isolate::DateTimeConfigurationChangeNotification(..).
    pub date_cache_stamp_: i32,
    /// Boolean value indicating that DateCache is used (i.e. JSDate instances
    /// were created in this Isolate).
    pub is_date_cache_used_: u8,
    pub default_locale_may_require_special_case_mapping_: u8,
    /// Padding for aligning raw_arguments_.
    pub raw_arguments_padding_: [u8; IsolateData::kRawArgumentsPaddingSize as usize],
    /// Storage for raw values passed from CSA/Torque to runtime functions.
    pub raw_arguments_: [IsolateData_RawArgument; 2],
    /// Counts deopt points if deopt_every_n_times is enabled.
    pub stress_deopt_count_: usize,
    /// Cache of CpuFeatures::SupportedFeatures() for easy access from generated
    /// code.
    pub cpu_features_: EnumSet<u32>,
    /// Ensure the size is 8-byte aligned in order to make alignment of the field
    /// following the IsolateData field predictable. This solves the issue with
    /// C++ compilers for 32-bit platforms which are not consistent at aligning
    /// int64_t fields.
    pub trailing_padding_: [u8; IsolateData::kTrailingPaddingSize as usize],
}

impl IsolateData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandleScopeImplementer::dtor(&raw mut (*this).handle_scope_implementer_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, group: *mut IsolateGroup) {
        (*this).cage_base_ = IsolateGroup::GetPtrComprCageBase(group);
        (*this).stack_guard_ = StackGuard::new(isolate);
        (*this).is_marking_flag_ = <Flags<u8>>::base_new_T_a7beb(isolate_marking_flag::kNoMarking);
        (*this).is_marking_flag_padding_ = 0;
        (*this).is_shared_space_isolate_flag_ = false as u8;
        (*this).uses_shared_heap_flag_ = false as u8;
        Flags::<IsolateExecutionModeFlag, atomic_u8>::ctor(
            &raw mut (*this).execution_mode_,
            initializer_list::<u8> {
                __begin_: &[isolate_execution_mode_flag::kNoFlags] as *const [IsolateExecutionModeFlag; 1]
                    as *const IsolateExecutionModeFlag,
                __size_: 1,
            },
        );
        (*this).stack_is_iterable_ = 1;
        (*this).has_lazy_closures_ = 0;
        (*this).regexp_static_result_offsets_vector_ = std::ptr::null_mut::<i32>();
        (*this).builtin_tier0_entry_table_ = [0; crate::builtin_definitions::TIER0_COUNT as usize];
        (*this).builtin_tier0_table_ = [0; crate::builtin_definitions::TIER0_COUNT as usize];
        (*this).new_allocation_info_ = LinearAllocationArea::new();
        (*this).old_allocation_info_ = LinearAllocationArea::new();
        (*this).last_young_allocation_ = kNullAddress;
        (*this).fast_c_call_caller_pc_ = kNullAddress;
        (*this).fast_c_call_caller_fp_ = kNullAddress;
        (*this).fast_api_call_target_ = kNullAddress;
        (*this).long_task_stats_counter_ = 0;
        ThreadLocalTop::ctor(&raw mut (*this).thread_local_top_);
        (*this).handle_scope_implementer_ = HandleScopeImplementer::new();
        (*this).embedder_data_ = [std::ptr::null_mut::<rt::c_void>(); Internals::kNumIsolateDataSlots as usize];
        (*this).external_pointer_table_ = ExternalPointerTable::new();
        (*this).shared_external_pointer_table_ = std::ptr::null_mut::<ExternalPointerTable>();
        (*this).cpp_heap_pointer_table_ = CppHeapPointerTable::new();
        (*this).trusted_cage_base_ = IsolateGroup::GetTrustedPtrComprCageBase(group);
        (*this).trusted_pointer_table_ = TrustedPointerTable::new();
        (*this).shared_trusted_pointer_table_ = std::ptr::null_mut::<TrustedPointerTable>();
        (*this).trusted_pointer_publishing_scope_ = std::ptr::null_mut::<TrustedPointerPublishingScope>();
        (*this).js_dispatch_table_ = JSDispatchTable::new();
        (*this).api_callback_thunk_argument_ = kNullAddress;
        (*this).regexp_exec_vector_argument_ = kNullAddress;
        (*this).continuation_preserved_embedder_data_ = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        (*this).current_microtask_queue_ = std::ptr::null_mut::<MicrotaskQueue>();
        (*this).current_microtask_native_context_ = Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        (*this).allocation_site_cache_ = std::ptr::null_mut::<AllocationSiteCache>();
        RootsTable::ctor(&raw mut (*this).roots_table_);
        ExternalReferenceTable::ctor(&raw mut (*this).external_reference_table_);
        (*this).builtin_entry_table_ = [0; crate::builtin_definitions::COUNT as usize];
        (*this).builtin_table_ = [0; crate::builtin_definitions::COUNT as usize];
        (*this).active_stack_ = std::ptr::null_mut::<StackMemory>();
        (*this).active_suspender_ = <internal_Tagged_c3d49<WasmSuspenderObject>>::new();
        (*this).date_cache_stamp_ = 0;
        (*this).is_date_cache_used_ = false as u8;
        (*this).default_locale_may_require_special_case_mapping_ = true as u8;
        (*this).raw_arguments_ = [IsolateData_RawArgument { storage_: [0; kDoubleSize as usize] }; 2];
        (*this).stress_deopt_count_ = 0;
        (*this).cpu_features_ = <EnumSet<u32>>::base_new_8ecf6();
    }

    pub const kIsolateRootBias: isize = kRootRegisterBias as isize;

    /// The value of the kRootRegister.
    #[inline]
    pub unsafe fn isolate_root(this: *const Self) -> usize {
        (this as usize).wrapping_add(Self::kIsolateRootBias as usize)
    }

    /// Root-register-relative offsets.
    #[inline]
    pub unsafe fn isolate_data_offset() -> i32 { -Self::kIsolateRootBias as i32 }

    #[inline]
    pub unsafe fn isolate_data_address(this: *const Self) -> usize { this as usize }

    #[inline]
    pub unsafe fn active_stack_address(this: *const Self) -> usize { &raw const (*this).active_stack_ as usize }

    #[inline]
    pub unsafe fn active_stack_offset() -> i32 { Self::kActiveStackOffset.wrapping_sub(Self::kIsolateRootBias as i32) }

    #[inline]
    pub unsafe fn active_suspender_address(this: *const Self) -> usize { &raw const (*this).active_suspender_ as usize }

    #[inline]
    pub unsafe fn active_suspender_offset() -> i32 {
        Self::kActiveSuspenderOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn allocation_site_cache_address(this: *const Self) -> usize {
        &raw const (*this).allocation_site_cache_ as usize
    }

    #[inline]
    pub unsafe fn allocation_site_cache_offset() -> i32 {
        Self::kAllocationSiteCacheOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn api_callback_thunk_argument_address(this: *const Self) -> usize {
        &raw const (*this).api_callback_thunk_argument_ as usize
    }

    #[inline]
    pub unsafe fn api_callback_thunk_argument_offset() -> i32 {
        Self::kApiCallbackThunkArgumentOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn builtin_entry_table_address(this: *const Self) -> usize {
        &raw const (*this).builtin_entry_table_ as usize
    }

    #[inline]
    pub unsafe fn builtin_entry_table_offset() -> i32 {
        Self::kBuiltinEntryTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn builtin_table_address(this: *const Self) -> usize { &raw const (*this).builtin_table_ as usize }

    #[inline]
    pub unsafe fn builtin_table_offset() -> i32 {
        Self::kBuiltinTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn builtin_tier0_entry_table_address(this: *const Self) -> usize {
        &raw const (*this).builtin_tier0_entry_table_ as usize
    }

    #[inline]
    pub unsafe fn builtin_tier0_entry_table_offset() -> i32 {
        Self::kBuiltinTier0EntryTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn builtin_tier0_table_address(this: *const Self) -> usize {
        &raw const (*this).builtin_tier0_table_ as usize
    }

    #[inline]
    pub unsafe fn builtin_tier0_table_offset() -> i32 {
        Self::kBuiltinsTier0TableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn cage_base_address(this: *const Self) -> usize { &raw const (*this).cage_base_ as usize }

    #[inline]
    pub unsafe fn cage_base_offset() -> i32 { Self::kCageBaseOffset.wrapping_sub(Self::kIsolateRootBias as i32) }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_address(this: *const Self) -> usize {
        &raw const (*this).continuation_preserved_embedder_data_ as usize
    }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_offset() -> i32 {
        Self::kContinuationPreservedEmbedderDataOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).cpp_heap_pointer_table_ as usize
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_table_offset() -> i32 {
        Self::kCppHeapPointerTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn cpu_features_address(this: *const Self) -> usize { &raw const (*this).cpu_features_ as usize }

    #[inline]
    pub unsafe fn cpu_features_offset() -> i32 { Self::kCpuFeaturesOffset.wrapping_sub(Self::kIsolateRootBias as i32) }

    #[inline]
    pub unsafe fn current_microtask_native_context_address(this: *const Self) -> usize {
        &raw const (*this).current_microtask_native_context_ as usize
    }

    #[inline]
    pub unsafe fn current_microtask_native_context_offset() -> i32 {
        Self::kCurrentMicrotaskNativeContextOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn current_microtask_queue_address(this: *const Self) -> usize {
        &raw const (*this).current_microtask_queue_ as usize
    }

    #[inline]
    pub unsafe fn current_microtask_queue_offset() -> i32 {
        Self::kCurrentMicrotaskQueueOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn date_cache_stamp_address(this: *const Self) -> usize { &raw const (*this).date_cache_stamp_ as usize }

    #[inline]
    pub unsafe fn date_cache_stamp_offset() -> i32 {
        Self::kDateCacheStampOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn default_locale_may_require_special_case_mapping_address(this: *const Self) -> usize {
        &raw const (*this).default_locale_may_require_special_case_mapping_ as usize
    }

    #[inline]
    pub unsafe fn default_locale_may_require_special_case_mapping_offset() -> i32 {
        Self::kDefaultLocaleMayRequireSpecialCaseMappingOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn embedder_data_address(this: *const Self) -> usize { &raw const (*this).embedder_data_ as usize }

    #[inline]
    pub unsafe fn embedder_data_offset() -> i32 {
        Self::kEmbedderDataOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn error_message_param_address(this: *const Self) -> usize {
        &raw const (*this).error_message_param_ as usize
    }

    #[inline]
    pub unsafe fn error_message_param_offset() -> i32 {
        Self::kErrorMessageParamOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn execution_mode_address(this: *const Self) -> usize { &raw const (*this).execution_mode_ as usize }

    #[inline]
    pub unsafe fn execution_mode_offset() -> i32 {
        Self::kExecutionModeOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn external_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).external_pointer_table_ as usize
    }

    #[inline]
    pub unsafe fn external_pointer_table_offset() -> i32 {
        Self::kExternalPointerTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn external_reference_table_address(this: *const Self) -> usize {
        &raw const (*this).external_reference_table_ as usize
    }

    #[inline]
    pub unsafe fn external_reference_table_offset() -> i32 {
        Self::kExternalReferenceTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn fast_api_call_target_address(this: *const Self) -> usize {
        &raw const (*this).fast_api_call_target_ as usize
    }

    #[inline]
    pub unsafe fn fast_api_call_target_offset() -> i32 {
        Self::kFastApiCallTargetOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn fast_c_call_alignment_padding_address(this: *const Self) -> usize {
        &raw const (*this).fast_c_call_alignment_padding_ as usize
    }

    #[inline]
    pub unsafe fn fast_c_call_alignment_padding_offset() -> i32 {
        Self::kkFastCCallAlignmentPaddingOffsetOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_fp_address(this: *const Self) -> usize {
        &raw const (*this).fast_c_call_caller_fp_ as usize
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_fp_offset() -> i32 {
        Self::kFastCCallCallerFPOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_pc_address(this: *const Self) -> usize {
        &raw const (*this).fast_c_call_caller_pc_ as usize
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_pc_offset() -> i32 {
        Self::kFastCCallCallerPCOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn handle_scope_data_address(this: *const Self) -> usize {
        &raw const (*this).handle_scope_data_ as usize
    }

    #[inline]
    pub unsafe fn handle_scope_data_offset() -> i32 {
        Self::kHandleScopeDataOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn handle_scope_implementer_address(this: *const Self) -> usize {
        &raw const (*this).handle_scope_implementer_ as usize
    }

    #[inline]
    pub unsafe fn handle_scope_implementer_offset() -> i32 {
        Self::kHandleScopeImplementerOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn has_lazy_closures_address(this: *const Self) -> usize {
        &raw const (*this).has_lazy_closures_ as usize
    }

    #[inline]
    pub unsafe fn has_lazy_closures_offset() -> i32 {
        Self::kHasLazyClosuresOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn is_date_cache_used_address(this: *const Self) -> usize {
        &raw const (*this).is_date_cache_used_ as usize
    }

    #[inline]
    pub unsafe fn is_date_cache_used_offset() -> i32 {
        Self::kIsDateCacheUsedOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn is_marking_flag_address(this: *const Self) -> usize { &raw const (*this).is_marking_flag_ as usize }

    #[inline]
    pub unsafe fn is_marking_flag_offset() -> i32 {
        Self::kIsMarkingFlagOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn is_marking_flag_padding_address(this: *const Self) -> usize {
        &raw const (*this).is_marking_flag_padding_ as usize
    }

    #[inline]
    pub unsafe fn is_marking_flag_padding_offset() -> i32 {
        Self::kIsMarkingFlagPaddingOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn is_shared_space_isolate_flag_address(this: *const Self) -> usize {
        &raw const (*this).is_shared_space_isolate_flag_ as usize
    }

    #[inline]
    pub unsafe fn is_shared_space_isolate_flag_offset() -> i32 {
        Self::kIsSharedSpaceIsolateFlagOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn js_dispatch_table_address(this: *const Self) -> usize {
        &raw const (*this).js_dispatch_table_ as usize
    }

    #[inline]
    pub unsafe fn js_dispatch_table_offset() -> i32 {
        Self::kJSDispatchTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn last_young_allocation_address(this: *const Self) -> usize {
        &raw const (*this).last_young_allocation_ as usize
    }

    #[inline]
    pub unsafe fn last_young_allocation_offset() -> i32 {
        Self::kLastYoungAllocationOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn long_task_stats_counter_address(this: *const Self) -> usize {
        &raw const (*this).long_task_stats_counter_ as usize
    }

    #[inline]
    pub unsafe fn long_task_stats_counter_offset() -> i32 {
        Self::kLongTaskStatsCounterOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn new_allocation_info_address(this: *const Self) -> usize {
        &raw const (*this).new_allocation_info_ as usize
    }

    #[inline]
    pub unsafe fn new_allocation_info_offset() -> i32 {
        Self::kNewAllocationInfoOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn old_allocation_info_address(this: *const Self) -> usize {
        &raw const (*this).old_allocation_info_ as usize
    }

    #[inline]
    pub unsafe fn old_allocation_info_offset() -> i32 {
        Self::kOldAllocationInfoOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn raw_arguments_address(this: *const Self) -> usize { &raw const (*this).raw_arguments_ as usize }

    #[inline]
    pub unsafe fn raw_arguments_offset() -> i32 {
        Self::kRawArgumentsOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn raw_arguments_padding_address(this: *const Self) -> usize {
        &raw const (*this).raw_arguments_padding_ as usize
    }

    #[inline]
    pub unsafe fn raw_arguments_padding_offset() -> i32 {
        Self::kRawArgumentsPaddingOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn regexp_exec_vector_argument_address(this: *const Self) -> usize {
        &raw const (*this).regexp_exec_vector_argument_ as usize
    }

    #[inline]
    pub unsafe fn regexp_exec_vector_argument_offset() -> i32 {
        Self::kRegexpExecVectorArgumentOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector_address(this: *const Self) -> usize {
        &raw const (*this).regexp_static_result_offsets_vector_ as usize
    }

    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector_offset() -> i32 {
        Self::kRegExpStaticResultOffsetsVectorOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn roots_table_address(this: *const Self) -> usize { &raw const (*this).roots_table_ as usize }

    #[inline]
    pub unsafe fn roots_table_offset() -> i32 { Self::kRootsTableOffset.wrapping_sub(Self::kIsolateRootBias as i32) }

    #[inline]
    pub unsafe fn shared_external_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).shared_external_pointer_table_ as usize
    }

    #[inline]
    pub unsafe fn shared_external_pointer_table_offset() -> i32 {
        Self::kSharedExternalPointerTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).shared_trusted_pointer_table_ as usize
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_table_offset() -> i32 {
        Self::kSharedTrustedPointerTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn stack_guard_address(this: *const Self) -> usize { &raw const (*this).stack_guard_ as usize }

    #[inline]
    pub unsafe fn stack_guard_offset() -> i32 { Self::kStackGuardOffset.wrapping_sub(Self::kIsolateRootBias as i32) }

    #[inline]
    pub unsafe fn stack_is_iterable_address(this: *const Self) -> usize {
        &raw const (*this).stack_is_iterable_ as usize
    }

    #[inline]
    pub unsafe fn stack_is_iterable_offset() -> i32 {
        Self::kStackIsIterableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn stress_deopt_count_address(this: *const Self) -> usize {
        &raw const (*this).stress_deopt_count_ as usize
    }

    #[inline]
    pub unsafe fn stress_deopt_count_offset() -> i32 {
        Self::kStressDeoptCountOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn tables_alignment_padding_address(this: *const Self) -> usize {
        &raw const (*this).tables_alignment_padding_ as usize
    }

    #[inline]
    pub unsafe fn tables_alignment_padding_offset() -> i32 {
        Self::kTablesAlignmentPaddingOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn thread_local_top_address(this: *const Self) -> usize { &raw const (*this).thread_local_top_ as usize }

    #[inline]
    pub unsafe fn thread_local_top_offset() -> i32 {
        Self::kThreadLocalTopOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn trusted_cage_base_address(this: *const Self) -> usize {
        &raw const (*this).trusted_cage_base_ as usize
    }

    #[inline]
    pub unsafe fn trusted_cage_base_offset() -> i32 {
        Self::kTrustedCageBaseOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn trusted_pointer_publishing_scope_address(this: *const Self) -> usize {
        &raw const (*this).trusted_pointer_publishing_scope_ as usize
    }

    #[inline]
    pub unsafe fn trusted_pointer_publishing_scope_offset() -> i32 {
        Self::kTrustedPointerPublishingScopeOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn trusted_pointer_table_address(this: *const Self) -> usize {
        &raw const (*this).trusted_pointer_table_ as usize
    }

    #[inline]
    pub unsafe fn trusted_pointer_table_offset() -> i32 {
        Self::kTrustedPointerTableOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn uses_shared_heap_flag_address(this: *const Self) -> usize {
        &raw const (*this).uses_shared_heap_flag_ as usize
    }

    #[inline]
    pub unsafe fn uses_shared_heap_flag_offset() -> i32 {
        Self::kUsesSharedHeapFlagOffset.wrapping_sub(Self::kIsolateRootBias as i32)
    }

    #[inline]
    pub unsafe fn c_entry_fp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, c_entry_fp_))
    }

    #[inline]
    pub unsafe fn c_entry_fp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, c_entry_fp_) as i32)
    }

    #[inline]
    pub unsafe fn c_function_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, c_function_))
    }

    #[inline]
    pub unsafe fn c_function_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, c_function_) as i32)
    }

    #[inline]
    pub unsafe fn central_stack_limit_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, central_stack_limit_))
    }

    #[inline]
    pub unsafe fn central_stack_limit_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, central_stack_limit_) as i32)
    }

    #[inline]
    pub unsafe fn central_stack_sp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, central_stack_sp_))
    }

    #[inline]
    pub unsafe fn central_stack_sp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, central_stack_sp_) as i32)
    }

    #[inline]
    pub unsafe fn context_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, context_))
    }

    #[inline]
    pub unsafe fn context_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, context_) as i32)
    }

    #[inline]
    pub unsafe fn entered_context_capacity_address(this: *const Self) -> usize {
        Self::handle_scope_implementer_address(this).wrapping_add(
            HandleScopeImplementer::kEnteredContextsOffset.wrapping_add(*DetachableVectorBase_kCapacityOffset.p())
                as i32 as usize,
        )
    }

    #[inline]
    pub unsafe fn entered_context_capacity_offset() -> i32 {
        Self::handle_scope_implementer_offset().wrapping_add(
            HandleScopeImplementer::kEnteredContextsOffset.wrapping_add(*DetachableVectorBase_kCapacityOffset.p())
                as i32,
        )
    }

    #[inline]
    pub unsafe fn entered_context_count_address(this: *const Self) -> usize {
        Self::handle_scope_implementer_address(this).wrapping_add(
            HandleScopeImplementer::kEnteredContextsOffset.wrapping_add(*DetachableVectorBase_kSizeOffset.p()) as i32
                as usize,
        )
    }

    #[inline]
    pub unsafe fn entered_context_count_offset() -> i32 {
        Self::handle_scope_implementer_offset().wrapping_add(
            HandleScopeImplementer::kEnteredContextsOffset.wrapping_add(*DetachableVectorBase_kSizeOffset.p()) as i32,
        )
    }

    #[inline]
    pub unsafe fn entered_context_data_address(this: *const Self) -> usize {
        Self::handle_scope_implementer_address(this).wrapping_add(
            HandleScopeImplementer::kEnteredContextsOffset.wrapping_add(*DetachableVectorBase_kDataOffset.p()) as i32
                as usize,
        )
    }

    #[inline]
    pub unsafe fn entered_context_data_offset() -> i32 {
        Self::handle_scope_implementer_offset().wrapping_add(
            HandleScopeImplementer::kEnteredContextsOffset.wrapping_add(*DetachableVectorBase_kDataOffset.p()) as i32,
        )
    }

    #[inline]
    pub unsafe fn exception_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, exception_))
    }

    #[inline]
    pub unsafe fn exception_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, exception_) as i32)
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
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, handler_))
    }

    #[inline]
    pub unsafe fn handler_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, handler_) as i32)
    }

    #[inline]
    pub unsafe fn is_on_central_stack_flag_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, is_on_central_stack_flag_))
    }

    #[inline]
    pub unsafe fn is_on_central_stack_flag_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, is_on_central_stack_flag_) as i32)
    }

    #[inline]
    pub unsafe fn isolate_address_address(this: *const Self) -> usize { Self::isolate_data_address(this) }

    #[inline]
    pub unsafe fn isolate_address_offset() -> i32 { Self::isolate_data_offset() }

    #[inline]
    pub unsafe fn js_entry_sp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, js_entry_sp_))
    }

    #[inline]
    pub unsafe fn js_entry_sp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, js_entry_sp_) as i32)
    }

    #[inline]
    pub unsafe fn jslimit_address(this: *const Self) -> usize {
        Self::stack_guard_address(this).wrapping_add(StackGuard::jslimit_offset() as usize)
    }

    #[inline]
    pub unsafe fn jslimit_offset() -> i32 { Self::stack_guard_offset().wrapping_add(StackGuard::jslimit_offset()) }

    #[inline]
    pub unsafe fn last_entered_context_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, last_entered_context_))
    }

    #[inline]
    pub unsafe fn last_entered_context_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, last_entered_context_) as i32)
    }

    #[inline]
    pub unsafe fn new_allocation_info_limit_address(this: *const Self) -> usize {
        Self::new_allocation_info_address(this).wrapping_add(LinearAllocationArea::LimitOffset() as usize)
    }

    #[inline]
    pub unsafe fn new_allocation_info_limit_offset() -> i32 {
        Self::new_allocation_info_offset().wrapping_add(LinearAllocationArea::LimitOffset())
    }

    #[inline]
    pub unsafe fn new_allocation_info_start_address(this: *const Self) -> usize {
        Self::new_allocation_info_address(this).wrapping_add(LinearAllocationArea::StartOffset() as usize)
    }

    #[inline]
    pub unsafe fn new_allocation_info_start_offset() -> i32 {
        Self::new_allocation_info_offset().wrapping_add(LinearAllocationArea::StartOffset())
    }

    #[inline]
    pub unsafe fn new_allocation_info_top_address(this: *const Self) -> usize {
        Self::new_allocation_info_address(this).wrapping_add(LinearAllocationArea::TopOffset() as usize)
    }

    #[inline]
    pub unsafe fn new_allocation_info_top_offset() -> i32 {
        Self::new_allocation_info_offset().wrapping_add(LinearAllocationArea::TopOffset())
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
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, num_frames_above_pending_handler_))
    }

    #[inline]
    pub unsafe fn num_frames_above_pending_handler_offset() -> i32 {
        Self::thread_local_top_offset()
            .wrapping_add(offset_of!(ThreadLocalTop, num_frames_above_pending_handler_) as i32)
    }

    #[inline]
    pub unsafe fn old_allocation_info_limit_address(this: *const Self) -> usize {
        Self::old_allocation_info_address(this).wrapping_add(LinearAllocationArea::LimitOffset() as usize)
    }

    #[inline]
    pub unsafe fn old_allocation_info_limit_offset() -> i32 {
        Self::old_allocation_info_offset().wrapping_add(LinearAllocationArea::LimitOffset())
    }

    #[inline]
    pub unsafe fn old_allocation_info_start_address(this: *const Self) -> usize {
        Self::old_allocation_info_address(this).wrapping_add(LinearAllocationArea::StartOffset() as usize)
    }

    #[inline]
    pub unsafe fn old_allocation_info_start_offset() -> i32 {
        Self::old_allocation_info_offset().wrapping_add(LinearAllocationArea::StartOffset())
    }

    #[inline]
    pub unsafe fn old_allocation_info_top_address(this: *const Self) -> usize {
        Self::old_allocation_info_address(this).wrapping_add(LinearAllocationArea::TopOffset() as usize)
    }

    #[inline]
    pub unsafe fn old_allocation_info_top_offset() -> i32 {
        Self::old_allocation_info_offset().wrapping_add(LinearAllocationArea::TopOffset())
    }

    #[inline]
    pub unsafe fn pending_handler_constant_pool_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_constant_pool_))
    }

    #[inline]
    pub unsafe fn pending_handler_constant_pool_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_constant_pool_) as i32)
    }

    #[inline]
    pub unsafe fn pending_handler_context_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_context_))
    }

    #[inline]
    pub unsafe fn pending_handler_context_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_context_) as i32)
    }

    #[inline]
    pub unsafe fn pending_handler_entrypoint_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_entrypoint_))
    }

    #[inline]
    pub unsafe fn pending_handler_entrypoint_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_entrypoint_) as i32)
    }

    #[inline]
    pub unsafe fn pending_handler_fp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_fp_))
    }

    #[inline]
    pub unsafe fn pending_handler_fp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_fp_) as i32)
    }

    #[inline]
    pub unsafe fn pending_handler_sp_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_handler_sp_))
    }

    #[inline]
    pub unsafe fn pending_handler_sp_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_handler_sp_) as i32)
    }

    #[inline]
    pub unsafe fn pending_message_address(this: *const Self) -> usize {
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, pending_message_))
    }

    #[inline]
    pub unsafe fn pending_message_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, pending_message_) as i32)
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
        Self::thread_local_top_address(this).wrapping_add(offset_of!(ThreadLocalTop, topmost_script_having_context_))
    }

    #[inline]
    pub unsafe fn topmost_script_having_context_offset() -> i32 {
        Self::thread_local_top_offset().wrapping_add(offset_of!(ThreadLocalTop, topmost_script_having_context_) as i32)
    }

    #[inline]
    pub unsafe fn root_slot_offset(root_index: RootIndex) -> i32 {
        Self::roots_table_offset().wrapping_add(RootsTable::offset_of(root_index))
    }

    #[inline]
    pub unsafe fn BuiltinEntrySlotOffset(id: Builtin) -> i32 {
        (if Builtins::IsTier0(id) {
            Self::builtin_tier0_entry_table_offset()
        } else {
            Self::builtin_entry_table_offset()
        })
        .wrapping_add(Builtins::ToInt(id).wrapping_mul(kSystemPointerSize))
    }

    #[inline]
    pub unsafe fn BuiltinSlotOffset(id: Builtin) -> i32 {
        (if Builtins::IsTier0(id) { Self::builtin_tier0_table_offset() } else { Self::builtin_table_offset() })
            .wrapping_add(Builtins::ToInt(id).wrapping_mul(kSystemPointerSize))
    }

    #[inline]
    pub unsafe fn new_allocation_info(this: *mut Self) -> *mut LinearAllocationArea {
        &raw mut (*this).new_allocation_info_
    }

    #[inline]
    pub unsafe fn old_allocation_info(this: *mut Self) -> *mut LinearAllocationArea {
        &raw mut (*this).old_allocation_info_
    }

    #[inline]
    pub unsafe fn fast_c_call_caller_fp(this: *const Self) -> usize { (*this).fast_c_call_caller_fp_ }

    #[inline]
    pub unsafe fn fast_c_call_caller_pc(this: *const Self) -> usize { (*this).fast_c_call_caller_pc_ }

    #[inline]
    pub unsafe fn fast_api_call_target(this: *const Self) -> usize { (*this).fast_api_call_target_ }

    /// The value of kPointerCageBaseRegister.
    #[inline]
    pub unsafe fn cage_base(this: *const Self) -> usize { (*this).cage_base_ }

    #[inline]
    pub unsafe fn stack_guard(this: *mut Self) -> *mut StackGuard { &raw mut (*this).stack_guard_ }

    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector(this: *const Self) -> *mut i32 {
        (*this).regexp_static_result_offsets_vector_
    }

    #[inline]
    pub unsafe fn set_regexp_static_result_offsets_vector(this: *mut Self, value: *mut i32) {
        (*this).regexp_static_result_offsets_vector_ = value;
    }

    #[inline]
    pub unsafe fn builtin_tier0_entry_table(this: *mut Self) -> *mut usize {
        &raw mut (*this).builtin_tier0_entry_table_ as *mut usize
    }

    #[inline]
    pub unsafe fn builtin_tier0_table(this: *mut Self) -> *mut usize {
        &raw mut (*this).builtin_tier0_table_ as *mut usize
    }

    #[inline]
    pub unsafe fn roots(this: *mut Self) -> *mut RootsTable { &raw mut (*this).roots_table_ }

    #[inline]
    pub unsafe fn regexp_exec_vector_argument(this: *const Self) -> usize { (*this).regexp_exec_vector_argument_ }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data(this: *const Self) -> Tagged_Object {
        (*this).continuation_preserved_embedder_data_
    }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_handle(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_usize_ptr(&raw mut (*this).continuation_preserved_embedder_data_ as *mut usize)
    }

    #[inline]
    pub unsafe fn set_continuation_preserved_embedder_data(this: *mut Self, data: Tagged_Object) {
        (*this).continuation_preserved_embedder_data_ = data;
    }

    #[inline]
    pub unsafe fn set_current_microtask_queue(this: *mut Self, queue: *mut MicrotaskQueue) {
        (*this).current_microtask_queue_ = queue;
    }

    #[inline]
    pub unsafe fn roots_const(this: *const Self) -> *const RootsTable { &raw const (*this).roots_table_ }

    #[inline]
    pub unsafe fn external_reference_table(this: *mut Self) -> *mut ExternalReferenceTable {
        &raw mut (*this).external_reference_table_
    }

    #[inline]
    pub unsafe fn handle_scope_implementer(this: *mut Self) -> *mut HandleScopeImplementer {
        &raw mut (*this).handle_scope_implementer_
    }

    #[inline]
    pub unsafe fn builtin_entry_table(this: *mut Self) -> *mut usize {
        &raw mut (*this).builtin_entry_table_ as *mut usize
    }

    #[inline]
    pub unsafe fn builtin_table(this: *mut Self) -> *mut usize { &raw mut (*this).builtin_table_ as *mut usize }

    #[inline]
    pub unsafe fn active_stack(this: *mut Self) -> *mut StackMemory { (*this).active_stack_ }

    #[inline]
    pub unsafe fn set_active_stack(this: *mut Self, stack: *mut StackMemory) { (*this).active_stack_ = stack; }

    #[inline]
    pub unsafe fn active_suspender(this: *mut Self) -> internal_Tagged_c3d49<WasmSuspenderObject> {
        (*this).active_suspender_
    }

    #[inline]
    pub unsafe fn set_active_suspender(this: *mut Self, v: internal_Tagged_c3d49<WasmSuspenderObject>) {
        (*this).active_suspender_ = v;
    }

    /// Accessors for storage of raw arguments for runtime functions.
    #[inline]
    pub unsafe fn GetRawArgument<T: Copy>(this: *const Self, index: u32) -> T {
        *(&raw const (*(&raw const (*this).raw_arguments_ as *const IsolateData_RawArgument).offset(index as isize))
            .storage_ as *const T)
    }

    #[inline]
    pub unsafe fn allocation_site_cache(this: *const Self) -> *mut AllocationSiteCache {
        (*this).allocation_site_cache_
    }

    #[inline]
    pub unsafe fn set_allocation_site_cache(this: *mut Self, cache: *mut AllocationSiteCache) {
        (*this).allocation_site_cache_ = cache;
    }

    #[inline]
    pub unsafe fn stack_is_iterable(this: *const Self) -> bool { (*this).stack_is_iterable_ != 0 }

    #[inline]
    pub unsafe fn is_marking(this: *const Self) -> bool { Self::is_any_marking_active(this) }

    #[inline]
    pub unsafe fn is_local_marking(this: *const Self) -> bool {
        !base_op_and_T_T_19eff(
            (*this).is_marking_flag_,
            op_or(isolate_marking_flag::kLocalMajorMarking, isolate_marking_flag::kLocalMinorMarking),
        )
        .base_op_eq_T_const_847c7(isolate_marking_flag::kNoMarking)
    }

    #[inline]
    pub unsafe fn is_shared_marking(this: *const Self) -> bool {
        (*this).is_marking_flag_.contains(<Flags<u8>>::base_new_T_a7beb(isolate_marking_flag::kSharedMarking))
    }

    #[inline]
    pub unsafe fn is_any_marking_active(this: *const Self) -> bool {
        !(*this).is_marking_flag_.base_op_eq_T_const_847c7(isolate_marking_flag::kNoMarking)
    }

    #[inline]
    pub unsafe fn set_marking_flag(this: *mut Self, flag: IsolateMarkingFlag, value: bool) {
        <Flags<u8>>::set_IsolateMarkingFlag(&raw mut (*this).is_marking_flag_, flag, value);
    }

    #[inline]
    pub unsafe fn GetOffset(id: IsolateFieldId) -> i32 {
        match id {
            isolate_field_id::kCageBase => Self::cage_base_offset(),
            isolate_field_id::kStackGuard => Self::stack_guard_offset(),
            isolate_field_id::kIsMarkingFlag => Self::is_marking_flag_offset(),
            isolate_field_id::kIsMarkingFlagPadding => Self::is_marking_flag_padding_offset(),
            isolate_field_id::kIsSharedSpaceIsolateFlag => Self::is_shared_space_isolate_flag_offset(),
            isolate_field_id::kUsesSharedHeapFlag => Self::uses_shared_heap_flag_offset(),
            isolate_field_id::kExecutionMode => Self::execution_mode_offset(),
            isolate_field_id::kStackIsIterable => Self::stack_is_iterable_offset(),
            isolate_field_id::kErrorMessageParam => Self::error_message_param_offset(),
            isolate_field_id::kHasLazyClosures => Self::has_lazy_closures_offset(),
            isolate_field_id::kTablesAlignmentPadding => Self::tables_alignment_padding_offset(),
            isolate_field_id::kRegExpStaticResultOffsetsVector => Self::regexp_static_result_offsets_vector_offset(),
            isolate_field_id::kBuiltinTier0EntryTable => Self::builtin_tier0_entry_table_offset(),
            isolate_field_id::kBuiltinsTier0Table => Self::builtin_tier0_table_offset(),
            isolate_field_id::kNewAllocationInfo => Self::new_allocation_info_offset(),
            isolate_field_id::kOldAllocationInfo => Self::old_allocation_info_offset(),
            isolate_field_id::kLastYoungAllocation => Self::last_young_allocation_offset(),
            isolate_field_id::kkFastCCallAlignmentPaddingOffset => Self::fast_c_call_alignment_padding_offset(),
            isolate_field_id::kFastCCallCallerPC => Self::fast_c_call_caller_pc_offset(),
            isolate_field_id::kFastCCallCallerFP => Self::fast_c_call_caller_fp_offset(),
            isolate_field_id::kFastApiCallTarget => Self::fast_api_call_target_offset(),
            isolate_field_id::kLongTaskStatsCounter => Self::long_task_stats_counter_offset(),
            isolate_field_id::kThreadLocalTop => Self::thread_local_top_offset(),
            isolate_field_id::kHandleScopeData => Self::handle_scope_data_offset(),
            isolate_field_id::kHandleScopeImplementer => Self::handle_scope_implementer_offset(),
            isolate_field_id::kEmbedderData => Self::embedder_data_offset(),
            isolate_field_id::kExternalPointerTable => Self::external_pointer_table_offset(),
            isolate_field_id::kSharedExternalPointerTable => Self::shared_external_pointer_table_offset(),
            isolate_field_id::kCppHeapPointerTable => Self::cpp_heap_pointer_table_offset(),
            isolate_field_id::kTrustedCageBase => Self::trusted_cage_base_offset(),
            isolate_field_id::kTrustedPointerTable => Self::trusted_pointer_table_offset(),
            isolate_field_id::kSharedTrustedPointerTable => Self::shared_trusted_pointer_table_offset(),
            isolate_field_id::kTrustedPointerPublishingScope => Self::trusted_pointer_publishing_scope_offset(),
            isolate_field_id::kJSDispatchTable => Self::js_dispatch_table_offset(),
            isolate_field_id::kApiCallbackThunkArgument => Self::api_callback_thunk_argument_offset(),
            isolate_field_id::kRegexpExecVectorArgument => Self::regexp_exec_vector_argument_offset(),
            isolate_field_id::kContinuationPreservedEmbedderData => Self::continuation_preserved_embedder_data_offset(),
            isolate_field_id::kCurrentMicrotaskQueue => Self::current_microtask_queue_offset(),
            isolate_field_id::kCurrentMicrotaskNativeContext => Self::current_microtask_native_context_offset(),
            isolate_field_id::kAllocationSiteCache => Self::allocation_site_cache_offset(),
            isolate_field_id::kRootsTable => Self::roots_table_offset(),
            isolate_field_id::kExternalReferenceTable => Self::external_reference_table_offset(),
            isolate_field_id::kBuiltinEntryTable => Self::builtin_entry_table_offset(),
            isolate_field_id::kBuiltinTable => Self::builtin_table_offset(),
            isolate_field_id::kActiveStack => Self::active_stack_offset(),
            isolate_field_id::kActiveSuspender => Self::active_suspender_offset(),
            isolate_field_id::kDateCacheStamp => Self::date_cache_stamp_offset(),
            isolate_field_id::kIsDateCacheUsed => Self::is_date_cache_used_offset(),
            isolate_field_id::kDefaultLocaleMayRequireSpecialCaseMapping => {
                Self::default_locale_may_require_special_case_mapping_offset()
            }
            isolate_field_id::kRawArgumentsPadding => Self::raw_arguments_padding_offset(),
            isolate_field_id::kRawArguments => Self::raw_arguments_offset(),
            isolate_field_id::kStressDeoptCount => Self::stress_deopt_count_offset(),
            isolate_field_id::kCpuFeatures => Self::cpu_features_offset(),
            isolate_field_id::kIsolateAddress => Self::isolate_address_offset(),
            isolate_field_id::kContext => Self::context_offset(),
            isolate_field_id::kLastEnteredContext => Self::last_entered_context_offset(),
            isolate_field_id::kException => Self::exception_offset(),
            isolate_field_id::kPendingMessage => Self::pending_message_offset(),
            isolate_field_id::kTopmostScriptHavingContext => Self::topmost_script_having_context_offset(),
            isolate_field_id::kCEntryFP => Self::c_entry_fp_offset(),
            isolate_field_id::kHandler => Self::handler_offset(),
            isolate_field_id::kCFunction => Self::c_function_offset(),
            isolate_field_id::kPendingHandlerContext => Self::pending_handler_context_offset(),
            isolate_field_id::kPendingHandlerEntrypoint => Self::pending_handler_entrypoint_offset(),
            isolate_field_id::kPendingHandlerConstantPool => Self::pending_handler_constant_pool_offset(),
            isolate_field_id::kPendingHandlerFP => Self::pending_handler_fp_offset(),
            isolate_field_id::kPendingHandlerSP => Self::pending_handler_sp_offset(),
            isolate_field_id::kNumFramesAbovePendingHandler => Self::num_frames_above_pending_handler_offset(),
            isolate_field_id::kIsOnCentralStackFlag => Self::is_on_central_stack_flag_offset(),
            isolate_field_id::kCentralStackSP => Self::central_stack_sp_offset(),
            isolate_field_id::kCentralStackLimit => Self::central_stack_limit_offset(),
            isolate_field_id::kJSEntrySP => Self::js_entry_sp_offset(),
            isolate_field_id::kHandleScopeLevel => Self::handle_scope_level_offset(),
            isolate_field_id::kHandleScopeNext => Self::handle_scope_next_offset(),
            isolate_field_id::kHandleScopeLimit => Self::handle_scope_limit_offset(),
            isolate_field_id::kEnteredContextCount => Self::entered_context_count_offset(),
            isolate_field_id::kEnteredContextCapacity => Self::entered_context_capacity_offset(),
            isolate_field_id::kEnteredContextData => Self::entered_context_data_offset(),
            isolate_field_id::kNewAllocationInfoStart => Self::new_allocation_info_start_offset(),
            isolate_field_id::kNewAllocationInfoTop => Self::new_allocation_info_top_offset(),
            isolate_field_id::kNewAllocationInfoLimit => Self::new_allocation_info_limit_offset(),
            isolate_field_id::kOldAllocationInfoStart => Self::old_allocation_info_start_offset(),
            isolate_field_id::kOldAllocationInfoTop => Self::old_allocation_info_top_offset(),
            isolate_field_id::kOldAllocationInfoLimit => Self::old_allocation_info_limit_offset(),
            isolate_field_id::kJsLimit => Self::jslimit_offset(),
            isolate_field_id::kRealJsLimit => Self::real_jslimit_offset(),
            isolate_field_id::kNoHeapWriteInterruptRequest => Self::no_heap_write_interrupt_request_offset(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn GetAddress(this: *const Self, id: IsolateFieldId) -> usize {
        match id {
            isolate_field_id::kCageBase => Self::cage_base_address(this),
            isolate_field_id::kStackGuard => Self::stack_guard_address(this),
            isolate_field_id::kIsMarkingFlag => Self::is_marking_flag_address(this),
            isolate_field_id::kIsMarkingFlagPadding => Self::is_marking_flag_padding_address(this),
            isolate_field_id::kIsSharedSpaceIsolateFlag => Self::is_shared_space_isolate_flag_address(this),
            isolate_field_id::kUsesSharedHeapFlag => Self::uses_shared_heap_flag_address(this),
            isolate_field_id::kExecutionMode => Self::execution_mode_address(this),
            isolate_field_id::kStackIsIterable => Self::stack_is_iterable_address(this),
            isolate_field_id::kErrorMessageParam => Self::error_message_param_address(this),
            isolate_field_id::kHasLazyClosures => Self::has_lazy_closures_address(this),
            isolate_field_id::kTablesAlignmentPadding => Self::tables_alignment_padding_address(this),
            isolate_field_id::kRegExpStaticResultOffsetsVector => {
                Self::regexp_static_result_offsets_vector_address(this)
            }
            isolate_field_id::kBuiltinTier0EntryTable => Self::builtin_tier0_entry_table_address(this),
            isolate_field_id::kBuiltinsTier0Table => Self::builtin_tier0_table_address(this),
            isolate_field_id::kNewAllocationInfo => Self::new_allocation_info_address(this),
            isolate_field_id::kOldAllocationInfo => Self::old_allocation_info_address(this),
            isolate_field_id::kLastYoungAllocation => Self::last_young_allocation_address(this),
            isolate_field_id::kkFastCCallAlignmentPaddingOffset => Self::fast_c_call_alignment_padding_address(this),
            isolate_field_id::kFastCCallCallerPC => Self::fast_c_call_caller_pc_address(this),
            isolate_field_id::kFastCCallCallerFP => Self::fast_c_call_caller_fp_address(this),
            isolate_field_id::kFastApiCallTarget => Self::fast_api_call_target_address(this),
            isolate_field_id::kLongTaskStatsCounter => Self::long_task_stats_counter_address(this),
            isolate_field_id::kThreadLocalTop => Self::thread_local_top_address(this),
            isolate_field_id::kHandleScopeData => Self::handle_scope_data_address(this),
            isolate_field_id::kHandleScopeImplementer => Self::handle_scope_implementer_address(this),
            isolate_field_id::kEmbedderData => Self::embedder_data_address(this),
            isolate_field_id::kExternalPointerTable => Self::external_pointer_table_address(this),
            isolate_field_id::kSharedExternalPointerTable => Self::shared_external_pointer_table_address(this),
            isolate_field_id::kCppHeapPointerTable => Self::cpp_heap_pointer_table_address(this),
            isolate_field_id::kTrustedCageBase => Self::trusted_cage_base_address(this),
            isolate_field_id::kTrustedPointerTable => Self::trusted_pointer_table_address(this),
            isolate_field_id::kSharedTrustedPointerTable => Self::shared_trusted_pointer_table_address(this),
            isolate_field_id::kTrustedPointerPublishingScope => Self::trusted_pointer_publishing_scope_address(this),
            isolate_field_id::kJSDispatchTable => Self::js_dispatch_table_address(this),
            isolate_field_id::kApiCallbackThunkArgument => Self::api_callback_thunk_argument_address(this),
            isolate_field_id::kRegexpExecVectorArgument => Self::regexp_exec_vector_argument_address(this),
            isolate_field_id::kContinuationPreservedEmbedderData => {
                Self::continuation_preserved_embedder_data_address(this)
            }
            isolate_field_id::kCurrentMicrotaskQueue => Self::current_microtask_queue_address(this),
            isolate_field_id::kCurrentMicrotaskNativeContext => Self::current_microtask_native_context_address(this),
            isolate_field_id::kAllocationSiteCache => Self::allocation_site_cache_address(this),
            isolate_field_id::kRootsTable => Self::roots_table_address(this),
            isolate_field_id::kExternalReferenceTable => Self::external_reference_table_address(this),
            isolate_field_id::kBuiltinEntryTable => Self::builtin_entry_table_address(this),
            isolate_field_id::kBuiltinTable => Self::builtin_table_address(this),
            isolate_field_id::kActiveStack => Self::active_stack_address(this),
            isolate_field_id::kActiveSuspender => Self::active_suspender_address(this),
            isolate_field_id::kDateCacheStamp => Self::date_cache_stamp_address(this),
            isolate_field_id::kIsDateCacheUsed => Self::is_date_cache_used_address(this),
            isolate_field_id::kDefaultLocaleMayRequireSpecialCaseMapping => {
                Self::default_locale_may_require_special_case_mapping_address(this)
            }
            isolate_field_id::kRawArgumentsPadding => Self::raw_arguments_padding_address(this),
            isolate_field_id::kRawArguments => Self::raw_arguments_address(this),
            isolate_field_id::kStressDeoptCount => Self::stress_deopt_count_address(this),
            isolate_field_id::kCpuFeatures => Self::cpu_features_address(this),
            isolate_field_id::kIsolateAddress => Self::isolate_address_address(this),
            isolate_field_id::kContext => Self::context_address(this),
            isolate_field_id::kLastEnteredContext => Self::last_entered_context_address(this),
            isolate_field_id::kException => Self::exception_address(this),
            isolate_field_id::kPendingMessage => Self::pending_message_address(this),
            isolate_field_id::kTopmostScriptHavingContext => Self::topmost_script_having_context_address(this),
            isolate_field_id::kCEntryFP => Self::c_entry_fp_address(this),
            isolate_field_id::kHandler => Self::handler_address(this),
            isolate_field_id::kCFunction => Self::c_function_address(this),
            isolate_field_id::kPendingHandlerContext => Self::pending_handler_context_address(this),
            isolate_field_id::kPendingHandlerEntrypoint => Self::pending_handler_entrypoint_address(this),
            isolate_field_id::kPendingHandlerConstantPool => Self::pending_handler_constant_pool_address(this),
            isolate_field_id::kPendingHandlerFP => Self::pending_handler_fp_address(this),
            isolate_field_id::kPendingHandlerSP => Self::pending_handler_sp_address(this),
            isolate_field_id::kNumFramesAbovePendingHandler => Self::num_frames_above_pending_handler_address(this),
            isolate_field_id::kIsOnCentralStackFlag => Self::is_on_central_stack_flag_address(this),
            isolate_field_id::kCentralStackSP => Self::central_stack_sp_address(this),
            isolate_field_id::kCentralStackLimit => Self::central_stack_limit_address(this),
            isolate_field_id::kJSEntrySP => Self::js_entry_sp_address(this),
            isolate_field_id::kHandleScopeLevel => Self::handle_scope_level_address(this),
            isolate_field_id::kHandleScopeNext => Self::handle_scope_next_address(this),
            isolate_field_id::kHandleScopeLimit => Self::handle_scope_limit_address(this),
            isolate_field_id::kEnteredContextCount => Self::entered_context_count_address(this),
            isolate_field_id::kEnteredContextCapacity => Self::entered_context_capacity_address(this),
            isolate_field_id::kEnteredContextData => Self::entered_context_data_address(this),
            isolate_field_id::kNewAllocationInfoStart => Self::new_allocation_info_start_address(this),
            isolate_field_id::kNewAllocationInfoTop => Self::new_allocation_info_top_address(this),
            isolate_field_id::kNewAllocationInfoLimit => Self::new_allocation_info_limit_address(this),
            isolate_field_id::kOldAllocationInfoStart => Self::old_allocation_info_start_address(this),
            isolate_field_id::kOldAllocationInfoTop => Self::old_allocation_info_top_address(this),
            isolate_field_id::kOldAllocationInfoLimit => Self::old_allocation_info_limit_address(this),
            isolate_field_id::kJsLimit => Self::jslimit_address(this),
            isolate_field_id::kRealJsLimit => Self::real_jslimit_address(this),
            isolate_field_id::kNoHeapWriteInterruptRequest => Self::no_heap_write_interrupt_request_address(this),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

pub type IsolateData_Enum = i32;
impl IsolateData {
    pub const FIELDS_StartOffset: IsolateData_Enum = 0 - 1;
    pub const kCageBaseOffset: IsolateData_Enum = 0;
    pub const kCageBaseSize: IsolateData_Enum = kSystemPointerSize;
    pub const kCageBaseOffsetEnd: IsolateData_Enum = Self::kCageBaseOffset + kSystemPointerSize - 1;
    pub const kStackGuardOffset: IsolateData_Enum = Self::kCageBaseOffsetEnd + 1;
    pub const kStackGuardSize: IsolateData_Enum = StackGuard::kSizeInBytes;
    pub const kStackGuardOffsetEnd: IsolateData_Enum = Self::kStackGuardOffset + StackGuard::kSizeInBytes - 1;
    pub const kIsMarkingFlagOffset: IsolateData_Enum = Self::kStackGuardOffsetEnd + 1;
    pub const kIsMarkingFlagSize: IsolateData_Enum = kUInt8Size;
    pub const kIsMarkingFlagOffsetEnd: IsolateData_Enum = Self::kIsMarkingFlagOffset + kUInt8Size - 1;
    pub const kIsMarkingFlagPaddingOffset: IsolateData_Enum = Self::kIsMarkingFlagOffsetEnd + 1;
    pub const kIsMarkingFlagPaddingSize: IsolateData_Enum = kUInt8Size;
    pub const kIsMarkingFlagPaddingOffsetEnd: IsolateData_Enum = Self::kIsMarkingFlagPaddingOffset + kUInt8Size - 1;
    pub const kIsSharedSpaceIsolateFlagOffset: IsolateData_Enum = Self::kIsMarkingFlagPaddingOffsetEnd + 1;
    pub const kIsSharedSpaceIsolateFlagSize: IsolateData_Enum = kUInt8Size;
    pub const kIsSharedSpaceIsolateFlagOffsetEnd: IsolateData_Enum =
        Self::kIsSharedSpaceIsolateFlagOffset + kUInt8Size - 1;
    pub const kUsesSharedHeapFlagOffset: IsolateData_Enum = Self::kIsSharedSpaceIsolateFlagOffsetEnd + 1;
    pub const kUsesSharedHeapFlagSize: IsolateData_Enum = kUInt8Size;
    pub const kUsesSharedHeapFlagOffsetEnd: IsolateData_Enum = Self::kUsesSharedHeapFlagOffset + kUInt8Size - 1;
    pub const kExecutionModeOffset: IsolateData_Enum = Self::kUsesSharedHeapFlagOffsetEnd + 1;
    pub const kExecutionModeSize: IsolateData_Enum = kUInt8Size;
    pub const kExecutionModeOffsetEnd: IsolateData_Enum = Self::kExecutionModeOffset + kUInt8Size - 1;
    pub const kStackIsIterableOffset: IsolateData_Enum = Self::kExecutionModeOffsetEnd + 1;
    pub const kStackIsIterableSize: IsolateData_Enum = kUInt8Size;
    pub const kStackIsIterableOffsetEnd: IsolateData_Enum = Self::kStackIsIterableOffset + kUInt8Size - 1;
    pub const kErrorMessageParamOffset: IsolateData_Enum = Self::kStackIsIterableOffsetEnd + 1;
    pub const kErrorMessageParamSize: IsolateData_Enum = kUInt8Size;
    pub const kErrorMessageParamOffsetEnd: IsolateData_Enum = Self::kErrorMessageParamOffset + kUInt8Size - 1;
    pub const kHasLazyClosuresOffset: IsolateData_Enum = Self::kErrorMessageParamOffsetEnd + 1;
    pub const kHasLazyClosuresSize: IsolateData_Enum = kUInt8Size;
    pub const kHasLazyClosuresOffsetEnd: IsolateData_Enum = Self::kHasLazyClosuresOffset + kUInt8Size - 1;
    pub const kTablesAlignmentPaddingOffset: IsolateData_Enum = Self::kHasLazyClosuresOffsetEnd + 1;
    pub const kTablesAlignmentPaddingSize: IsolateData_Enum = 0;
    pub const kTablesAlignmentPaddingOffsetEnd: IsolateData_Enum = 79;
    pub const kRegExpStaticResultOffsetsVectorOffset: IsolateData_Enum = 80;
    pub const kRegExpStaticResultOffsetsVectorSize: IsolateData_Enum = kSystemPointerSize;
    pub const kRegExpStaticResultOffsetsVectorOffsetEnd: IsolateData_Enum =
        Self::kRegExpStaticResultOffsetsVectorOffset + kSystemPointerSize - 1;
    pub const kBuiltinTier0EntryTableOffset: IsolateData_Enum = Self::kRegExpStaticResultOffsetsVectorOffsetEnd + 1;
    pub const kBuiltinTier0EntryTableSize: IsolateData_Enum =
        crate::builtin_definitions::TIER0_COUNT * kSystemPointerSize;
    pub const kBuiltinTier0EntryTableOffsetEnd: IsolateData_Enum =
        Self::kBuiltinTier0EntryTableOffset + crate::builtin_definitions::TIER0_COUNT * kSystemPointerSize - 1;
    pub const kBuiltinsTier0TableOffset: IsolateData_Enum = Self::kBuiltinTier0EntryTableOffsetEnd + 1;
    pub const kBuiltinsTier0TableSize: IsolateData_Enum = crate::builtin_definitions::TIER0_COUNT * kSystemPointerSize;
    pub const kBuiltinsTier0TableOffsetEnd: IsolateData_Enum =
        Self::kBuiltinsTier0TableOffset + crate::builtin_definitions::TIER0_COUNT * kSystemPointerSize - 1;
    pub const kNewAllocationInfoOffset: IsolateData_Enum = Self::kBuiltinsTier0TableOffsetEnd + 1;
    pub const kNewAllocationInfoSize: IsolateData_Enum = 24;
    pub const kNewAllocationInfoOffsetEnd: IsolateData_Enum = 223;
    pub const kOldAllocationInfoOffset: IsolateData_Enum = 224;
    pub const kOldAllocationInfoSize: IsolateData_Enum = 24;
    pub const kOldAllocationInfoOffsetEnd: IsolateData_Enum = 247;
    pub const kLastYoungAllocationOffset: IsolateData_Enum = 248;
    pub const kLastYoungAllocationSize: IsolateData_Enum = kSystemPointerSize;
    pub const kLastYoungAllocationOffsetEnd: IsolateData_Enum =
        Self::kLastYoungAllocationOffset + kSystemPointerSize - 1;
    pub const kkFastCCallAlignmentPaddingOffsetOffset: IsolateData_Enum = Self::kLastYoungAllocationOffsetEnd + 1;
    pub const kkFastCCallAlignmentPaddingOffsetSize: IsolateData_Enum =
        kFastCCallAlignmentPaddingCount * kSystemPointerSize;
    pub const kkFastCCallAlignmentPaddingOffsetOffsetEnd: IsolateData_Enum =
        Self::kkFastCCallAlignmentPaddingOffsetOffset + kFastCCallAlignmentPaddingCount * kSystemPointerSize - 1;
    pub const kFastCCallCallerPCOffset: IsolateData_Enum = Self::kkFastCCallAlignmentPaddingOffsetOffsetEnd + 1;
    pub const kFastCCallCallerPCSize: IsolateData_Enum = kSystemPointerSize;
    pub const kFastCCallCallerPCOffsetEnd: IsolateData_Enum = Self::kFastCCallCallerPCOffset + kSystemPointerSize - 1;
    pub const kFastCCallCallerFPOffset: IsolateData_Enum = Self::kFastCCallCallerPCOffsetEnd + 1;
    pub const kFastCCallCallerFPSize: IsolateData_Enum = kSystemPointerSize;
    pub const kFastCCallCallerFPOffsetEnd: IsolateData_Enum = Self::kFastCCallCallerFPOffset + kSystemPointerSize - 1;
    pub const kFastApiCallTargetOffset: IsolateData_Enum = Self::kFastCCallCallerFPOffsetEnd + 1;
    pub const kFastApiCallTargetSize: IsolateData_Enum = kSystemPointerSize;
    pub const kFastApiCallTargetOffsetEnd: IsolateData_Enum = Self::kFastApiCallTargetOffset + kSystemPointerSize - 1;
    pub const kLongTaskStatsCounterOffset: IsolateData_Enum = Self::kFastApiCallTargetOffsetEnd + 1;
    pub const kLongTaskStatsCounterSize: IsolateData_Enum = kSizetSize;
    pub const kLongTaskStatsCounterOffsetEnd: IsolateData_Enum = Self::kLongTaskStatsCounterOffset + kSizetSize - 1;
    pub const kThreadLocalTopOffset: IsolateData_Enum = Self::kLongTaskStatsCounterOffsetEnd + 1;
    pub const kThreadLocalTopSize: IsolateData_Enum = ThreadLocalTop::kSizeInBytes as i32;
    pub const kThreadLocalTopOffsetEnd: IsolateData_Enum =
        Self::kThreadLocalTopOffset.wrapping_add(ThreadLocalTop::kSizeInBytes as i32).wrapping_sub(1);
    pub const kHandleScopeDataOffset: IsolateData_Enum = Self::kThreadLocalTopOffsetEnd + 1;
    pub const kHandleScopeDataSize: IsolateData_Enum = HandleScopeData::kSizeInBytes as i32;
    pub const kHandleScopeDataOffsetEnd: IsolateData_Enum =
        Self::kHandleScopeDataOffset.wrapping_add(HandleScopeData::kSizeInBytes as i32).wrapping_sub(1);
    pub const kHandleScopeImplementerOffset: IsolateData_Enum = Self::kHandleScopeDataOffsetEnd + 1;
    pub const kHandleScopeImplementerSize: IsolateData_Enum = HandleScopeImplementer::kSizeInBytes;
    pub const kHandleScopeImplementerOffsetEnd: IsolateData_Enum =
        Self::kHandleScopeImplementerOffset.wrapping_add(HandleScopeImplementer::kSizeInBytes).wrapping_sub(1);
    pub const kEmbedderDataOffset: IsolateData_Enum = Self::kHandleScopeImplementerOffsetEnd + 1;
    pub const kEmbedderDataSize: IsolateData_Enum =
        (Internals::kNumIsolateDataSlots as i32).wrapping_mul(kSystemPointerSize);
    pub const kEmbedderDataOffsetEnd: IsolateData_Enum = Self::kEmbedderDataOffset
        .wrapping_add((Internals::kNumIsolateDataSlots as i32).wrapping_mul(kSystemPointerSize))
        .wrapping_sub(1);
    pub const kExternalPointerTableOffset: IsolateData_Enum = Self::kEmbedderDataOffsetEnd + 1;
    pub const kExternalPointerTableSize: IsolateData_Enum = size_of::<ExternalPointerTable>() as i32;
    pub const kExternalPointerTableOffsetEnd: IsolateData_Enum =
        Self::kExternalPointerTableOffset.wrapping_add(size_of::<ExternalPointerTable>() as i32).wrapping_sub(1);
    pub const kSharedExternalPointerTableOffset: IsolateData_Enum = Self::kExternalPointerTableOffsetEnd + 1;
    pub const kSharedExternalPointerTableSize: IsolateData_Enum = kSystemPointerSize;
    pub const kSharedExternalPointerTableOffsetEnd: IsolateData_Enum =
        Self::kSharedExternalPointerTableOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kCppHeapPointerTableOffset: IsolateData_Enum = Self::kSharedExternalPointerTableOffsetEnd + 1;
    pub const kCppHeapPointerTableSize: IsolateData_Enum = size_of::<CppHeapPointerTable>() as i32;
    pub const kCppHeapPointerTableOffsetEnd: IsolateData_Enum =
        Self::kCppHeapPointerTableOffset.wrapping_add(size_of::<CppHeapPointerTable>() as i32).wrapping_sub(1);
    pub const kTrustedCageBaseOffset: IsolateData_Enum = Self::kCppHeapPointerTableOffsetEnd + 1;
    pub const kTrustedCageBaseSize: IsolateData_Enum = kSystemPointerSize;
    pub const kTrustedCageBaseOffsetEnd: IsolateData_Enum =
        Self::kTrustedCageBaseOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kTrustedPointerTableOffset: IsolateData_Enum = Self::kTrustedCageBaseOffsetEnd + 1;
    pub const kTrustedPointerTableSize: IsolateData_Enum = size_of::<TrustedPointerTable>() as i32;
    pub const kTrustedPointerTableOffsetEnd: IsolateData_Enum =
        Self::kTrustedPointerTableOffset.wrapping_add(size_of::<TrustedPointerTable>() as i32).wrapping_sub(1);
    pub const kSharedTrustedPointerTableOffset: IsolateData_Enum = Self::kTrustedPointerTableOffsetEnd + 1;
    pub const kSharedTrustedPointerTableSize: IsolateData_Enum = kSystemPointerSize;
    pub const kSharedTrustedPointerTableOffsetEnd: IsolateData_Enum =
        Self::kSharedTrustedPointerTableOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kTrustedPointerPublishingScopeOffset: IsolateData_Enum = Self::kSharedTrustedPointerTableOffsetEnd + 1;
    pub const kTrustedPointerPublishingScopeSize: IsolateData_Enum = kSystemPointerSize;
    pub const kTrustedPointerPublishingScopeOffsetEnd: IsolateData_Enum =
        Self::kTrustedPointerPublishingScopeOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kJSDispatchTableOffset: IsolateData_Enum = Self::kTrustedPointerPublishingScopeOffsetEnd + 1;
    pub const kJSDispatchTableSize: IsolateData_Enum = size_of::<JSDispatchTable>() as i32;
    pub const kJSDispatchTableOffsetEnd: IsolateData_Enum =
        Self::kJSDispatchTableOffset.wrapping_add(size_of::<JSDispatchTable>() as i32).wrapping_sub(1);
    pub const kApiCallbackThunkArgumentOffset: IsolateData_Enum = Self::kJSDispatchTableOffsetEnd + 1;
    pub const kApiCallbackThunkArgumentSize: IsolateData_Enum = kSystemPointerSize;
    pub const kApiCallbackThunkArgumentOffsetEnd: IsolateData_Enum =
        Self::kApiCallbackThunkArgumentOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kRegexpExecVectorArgumentOffset: IsolateData_Enum = Self::kApiCallbackThunkArgumentOffsetEnd + 1;
    pub const kRegexpExecVectorArgumentSize: IsolateData_Enum = kSystemPointerSize;
    pub const kRegexpExecVectorArgumentOffsetEnd: IsolateData_Enum =
        Self::kRegexpExecVectorArgumentOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kContinuationPreservedEmbedderDataOffset: IsolateData_Enum = Self::kRegexpExecVectorArgumentOffsetEnd + 1;
    pub const kContinuationPreservedEmbedderDataSize: IsolateData_Enum = kSystemPointerSize;
    pub const kContinuationPreservedEmbedderDataOffsetEnd: IsolateData_Enum =
        Self::kContinuationPreservedEmbedderDataOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kCurrentMicrotaskQueueOffset: IsolateData_Enum = Self::kContinuationPreservedEmbedderDataOffsetEnd + 1;
    pub const kCurrentMicrotaskQueueSize: IsolateData_Enum = kSystemPointerSize;
    pub const kCurrentMicrotaskQueueOffsetEnd: IsolateData_Enum =
        Self::kCurrentMicrotaskQueueOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kCurrentMicrotaskNativeContextOffset: IsolateData_Enum = Self::kCurrentMicrotaskQueueOffsetEnd + 1;
    pub const kCurrentMicrotaskNativeContextSize: IsolateData_Enum = kSystemPointerSize;
    pub const kCurrentMicrotaskNativeContextOffsetEnd: IsolateData_Enum =
        Self::kCurrentMicrotaskNativeContextOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kAllocationSiteCacheOffset: IsolateData_Enum = Self::kCurrentMicrotaskNativeContextOffsetEnd + 1;
    pub const kAllocationSiteCacheSize: IsolateData_Enum = kSystemPointerSize;
    pub const kAllocationSiteCacheOffsetEnd: IsolateData_Enum =
        Self::kAllocationSiteCacheOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kRootsTableOffset: IsolateData_Enum = Self::kAllocationSiteCacheOffsetEnd + 1;
    pub const kRootsTableSize: IsolateData_Enum = (RootsTable::kEntriesCount as i32).wrapping_mul(kSystemPointerSize);
    pub const kRootsTableOffsetEnd: IsolateData_Enum = Self::kRootsTableOffset
        .wrapping_add((RootsTable::kEntriesCount as i32).wrapping_mul(kSystemPointerSize))
        .wrapping_sub(1);
    pub const kExternalReferenceTableOffset: IsolateData_Enum = Self::kRootsTableOffsetEnd + 1;
    pub const kExternalReferenceTableSize: IsolateData_Enum = ExternalReferenceTable::kSizeInBytes as i32;
    pub const kExternalReferenceTableOffsetEnd: IsolateData_Enum =
        Self::kExternalReferenceTableOffset.wrapping_add(ExternalReferenceTable::kSizeInBytes as i32).wrapping_sub(1);
    pub const kBuiltinEntryTableOffset: IsolateData_Enum = Self::kExternalReferenceTableOffsetEnd + 1;
    pub const kBuiltinEntryTableSize: IsolateData_Enum = crate::builtin_definitions::COUNT * kSystemPointerSize;
    pub const kBuiltinEntryTableOffsetEnd: IsolateData_Enum = Self::kBuiltinEntryTableOffset
        .wrapping_add(crate::builtin_definitions::COUNT * kSystemPointerSize)
        .wrapping_sub(1);
    pub const kBuiltinTableOffset: IsolateData_Enum = Self::kBuiltinEntryTableOffsetEnd + 1;
    pub const kBuiltinTableSize: IsolateData_Enum = crate::builtin_definitions::COUNT * kSystemPointerSize;
    pub const kBuiltinTableOffsetEnd: IsolateData_Enum =
        Self::kBuiltinTableOffset.wrapping_add(crate::builtin_definitions::COUNT * kSystemPointerSize).wrapping_sub(1);
    pub const kActiveStackOffset: IsolateData_Enum = Self::kBuiltinTableOffsetEnd + 1;
    pub const kActiveStackSize: IsolateData_Enum = kSystemPointerSize;
    pub const kActiveStackOffsetEnd: IsolateData_Enum =
        Self::kActiveStackOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kActiveSuspenderOffset: IsolateData_Enum = Self::kActiveStackOffsetEnd + 1;
    pub const kActiveSuspenderSize: IsolateData_Enum = kSystemPointerSize;
    pub const kActiveSuspenderOffsetEnd: IsolateData_Enum =
        Self::kActiveSuspenderOffset.wrapping_add(kSystemPointerSize).wrapping_sub(1);
    pub const kDateCacheStampOffset: IsolateData_Enum = Self::kActiveSuspenderOffsetEnd + 1;
    pub const kDateCacheStampSize: IsolateData_Enum = kInt32Size;
    pub const kDateCacheStampOffsetEnd: IsolateData_Enum =
        Self::kDateCacheStampOffset.wrapping_add(kInt32Size).wrapping_sub(1);
    pub const kIsDateCacheUsedOffset: IsolateData_Enum = Self::kDateCacheStampOffsetEnd + 1;
    pub const kIsDateCacheUsedSize: IsolateData_Enum = kUInt8Size;
    pub const kIsDateCacheUsedOffsetEnd: IsolateData_Enum =
        Self::kIsDateCacheUsedOffset.wrapping_add(kUInt8Size).wrapping_sub(1);
    pub const kDefaultLocaleMayRequireSpecialCaseMappingOffset: IsolateData_Enum = Self::kIsDateCacheUsedOffsetEnd + 1;
    pub const kDefaultLocaleMayRequireSpecialCaseMappingSize: IsolateData_Enum = kUInt8Size;
    pub const kDefaultLocaleMayRequireSpecialCaseMappingOffsetEnd: IsolateData_Enum =
        Self::kDefaultLocaleMayRequireSpecialCaseMappingOffset.wrapping_add(kUInt8Size).wrapping_sub(1);
    pub const kRawArgumentsPaddingOffset: IsolateData_Enum =
        Self::kDefaultLocaleMayRequireSpecialCaseMappingOffsetEnd + 1;
    pub const kRawArgumentsPaddingSize: IsolateData_Enum = 2;
    pub const kRawArgumentsPaddingOffsetEnd: IsolateData_Enum = 64519;
    pub const kRawArgumentsOffset: IsolateData_Enum = 64520;
    pub const kRawArgumentsSize: IsolateData_Enum = 2 * kDoubleSize;
    pub const kRawArgumentsOffsetEnd: IsolateData_Enum =
        Self::kRawArgumentsOffset.wrapping_add(2 * kDoubleSize).wrapping_sub(1);
    pub const kStressDeoptCountOffset: IsolateData_Enum = Self::kRawArgumentsOffsetEnd + 1;
    pub const kStressDeoptCountSize: IsolateData_Enum = kUInt64Size;
    pub const kStressDeoptCountOffsetEnd: IsolateData_Enum =
        Self::kStressDeoptCountOffset.wrapping_add(kUInt64Size).wrapping_sub(1);
    pub const kCpuFeaturesOffset: IsolateData_Enum = Self::kStressDeoptCountOffsetEnd + 1;
    pub const kCpuFeaturesSize: IsolateData_Enum = kInt32Size;
    pub const kCpuFeaturesOffsetEnd: IsolateData_Enum =
        Self::kCpuFeaturesOffset.wrapping_add(kInt32Size).wrapping_sub(1);
    pub const kTrailingPaddingOffset: IsolateData_Enum = Self::kCpuFeaturesOffsetEnd + 1;
    pub const kTrailingPaddingSize: IsolateData_Enum = 4;
    pub const kTrailingPaddingOffsetEnd: IsolateData_Enum = 64551;
    pub const kSizeOffset: IsolateData_Enum = 64552;
    pub const kSizeSize: IsolateData_Enum = 0;
    pub const kSizeOffsetEnd: IsolateData_Enum = Self::kSizeOffset.wrapping_add(0).wrapping_sub(1);
}

/// Storage for raw values passed from CSA/Torque to runtime functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateData_RawArgument {
    pub storage_: [u8; kDoubleSize as usize],
}
