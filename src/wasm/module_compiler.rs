// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-compiler.cc, src/wasm/module-compiler.h

use crate::include::v8_callbacks::crash_key_size;
use crate::include::v8_context::Context_BackupIncumbentScope;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_metrics::{Recorder_ContextId, WasmModuleCompiled, WasmModuleDecoded};
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle, JobHandle_vtable, JobTask, Platform, Task, TaskRunner, Task_vtable,
    task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __Cr_atomic_d8969, __atomic_base_ForceState_0,
    __atomic_base_Unit_ptr_0, __atomic_base_WasmDetectedFeatures_0, __atomic_base_bool_0, __atomic_base_i32_0,
    __atomic_base_usize_0, atomic_i32,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acquire, memory_order_relaxed, memory_order_release, memory_order_seq_cst,
};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, op_ge_strong_ordering};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, op_eq, shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_AsyncCompileJob,
    unique_ptr_CompilationEventCallback, unique_ptr_CompilationState, unique_ptr_CompilationUnitBuilder,
    unique_ptr_CompileStep, unique_ptr_JobHandle, unique_ptr_QueueImpl, unique_ptr_StreamingProcessor,
    unique_ptr_atomic_bool_array,
};
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_CompilationEnv_0,
    __optional_move_base_CompileLazyTimingScope_0, __optional_move_base_WasmModuleDecoded_1,
    __optional_storage_base_WasmModuleDecoded, optional_MutexGuard,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __tree_const_iterator_e556, __tree_const_iterator_i32_50d3, __tree_node_fa79,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_76855, __Cr_get_T_610_8d36b, __Cr_make_pair_T_T_525_9be21,
    make_pair_T_i8_array_ref_525, pair, pair_CompilationPhase_31b6,
};
use crate::lib::__vector::vector::{
    vector_JsType, vector_UnpublishedWasmCode, vector_WasmCode_ptr, vector_WasmCompilationResult,
    vector_WasmCompilationUnit, vector_WasmFunction, vector_WasmGlobal, vector_WasmImport, vector_f59a,
    vector_unique_ptr_QueueImpl,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::{initializer_list, initializer_list_13e5};
use crate::lib::map::{CompilationPriorities, __Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::lib::queue::{priority_queue_20e0, priority_queue_BigUnit_77dd};
use crate::lib::set::set_i32;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_31075, __Cr_source_location___impl_value_3c4e2,
    __Cr_source_location___impl_value_41fb4, __Cr_source_location___impl_value_8bd06,
    __Cr_source_location___impl_value_94032, __Cr_source_location___impl_value_aa9c8,
    __Cr_source_location___impl_value_afcf8, __Cr_source_location___impl_value_fa411, source_location,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple_6fd1, tuple_shared_ptr_NativeModule_bool};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_u32_FunctionTypeFeedback};
use crate::opaque::{HeapObjectSizeTag, ValidationFlagTag};
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{
    BitField_ExecutionTier_0_2_u8, BitField_ExecutionTier_2_2_u8, BitField_ExecutionTier_4_2_u8, base_kShift_148a0,
    base_kShift_185f4, base_kShift_e82a8,
};
use crate::src::base::bits::{IsPowerOfTwo_i32, IsPowerOfTwo_usize};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::hashing::Hasher;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{CmpEQImpl_usize, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::macros::Use;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::SmallVector_UseCounterFeature_26;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{
    StaticOneByteVector, base_VectorOf_T_256_5c07f, base_VectorOf_T_256_c0fd9, base_VectorOf_T_usize_249_a1b3f,
    base_Vector_02473, base_Vector_d161b,
};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{WasmCodePointer, allocation_type, kMaxInt};
use crate::src::copies::base::logging::{CmpLEImpl_u32_i32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_i32_ptr_i32;
use crate::src::copies::lib::__algorithm::remove_if::remove_if_9047;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_8162, make_unique_8200, make_unique_AsyncStreamingProcessor_0, make_unique_CompileTask_0,
    make_unique_QueueImpl_0, make_unique_atomic_bool_array_0,
};
use crate::src::copies::lib::tuple::tie_shared_ptr_NativeModule_bool;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::{Isolate, SaveAndSwitchContext};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram, StatsCounter, TimedHistogram};
use crate::src::logging::metrics::Recorder;
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsFixedArray, IsWasmFuncRef};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tasks::cancelable_task::{CancelableTask, CancelableTaskManager};
use crate::src::tasks::operations_barrier::{OperationsBarrier, OperationsBarrier_Token};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::compilation_environment::{
    CompilationEnv, CompilationEvent, CompilationEventCallback, CompilationEventCallback_ReleaseAfterFinalEvent,
    CompilationEventCallback_vtable, CompilationState, WireBytesStorage, compilation_event,
};
use crate::src::wasm::function_body_decoder::{FunctionBody, ValidateFunctionBody};
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit, kAlreadyValidated, kMustValidate};
use crate::src::wasm::module_decoder::{
    DecodeWasmModule, DecodeWasmModule_DelayedCounterUpdates_ptr, ModuleDecoder, decoding_method,
};
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend};
use crate::src::wasm::pgo::{LoadProfileFromFile, ProfileInformation};
use crate::src::wasm::std_object_sizes::ContentSize;
use crate::src::wasm::streaming_decoder::{StreamingDecoder, StreamingProcessor};
use crate::src::wasm::value_type::{CanonicalSig, generic_kind};
use crate::src::wasm::wasm_code_manager::{
    NativeModule, UnpublishedWasmCode, WasmCode, WasmCodeManager, WasmCodeRefScope, native_module_remove_filter,
};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_constants::{
    SectionCode, kExternalExactFunction, kExternalFunction, kExternalGlobal, kMaxPolymorphism,
    kOptimizationPriorityExecutedOnceSentinel, kOptimizationPriorityNotSpecifiedSentinel, kUnknownSectionCode,
};
use crate::src::wasm::wasm_engine::{
    CompilationResultResolver, CompilationResultResolver_vtable, GetWasmEngine, GetWasmImportWrapperCache, WasmEngine,
};
use crate::src::wasm::wasm_features::{
    CompileTimeImports, WasmDetectedFeature, WasmDetectedFeatures, WasmEnabledFeatures, compile_time_import,
    wasm_detected_feature,
};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKey_Hash};
use crate::src::wasm::wasm_module::{
    CallSiteFeedback, CallSiteFeedback_PolymorphicCase, CompilationPriority, FunctionTypeFeedback, ModuleWireBytes,
    TruncatedUserString, WasmDebugSymbols, WasmModule, WireBytesRef, declared_function_index,
};
use crate::src::wasm::wasm_objects::{
    FeedbackConstants, WasmFuncRef, WasmInternalFunction, WasmModuleObject, WasmTrustedInstanceData,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result_, Result__shared_ptr_WasmModule, WasmError};
use crate::src::wasm::wasm_serialization::DeserializeNativeModule;
use crate::src::wasm::wasm_tier::{DebugState, ExecutionTier, execution_tier, kForDebugging, kNotForDebugging};
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::src::wasm::well_known_imports::{WellKnownImport, WellKnownImportsList, well_known_import};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileScope {
    /// Keep the native module alive while in this scope.
    pub native_module_: shared_ptr<NativeModule, *mut NativeModule>,
}

impl rt::Destroy for BackgroundCompileScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundCompileScope) { BackgroundCompileScope::dtor(this) }
}

impl BackgroundCompileScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<NativeModule, *mut NativeModule>::dtor(&raw mut (*this).native_module_);
    }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        Self { native_module_: weak_ptr::<NativeModule>::lock(&raw const native_module) }
    }

    #[inline]
    pub unsafe fn native_module(self) -> *mut NativeModule { self.native_module_.get() }
}

pub type CompilationPhase = u32;
pub const kBlockingLiftoff: CompilationPhase = 0;
pub const kNonblocking: CompilationPhase = 1;
pub const kNumPhases: CompilationPhase = (kNonblocking as i32 + 1) as u32;

/// A set of work-stealing queues (vectors of units). Each background compile
/// task owns one of the queues and steals from all others once its own queue
/// runs empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitQueues {
    /// {queues_mutex_} protectes {queues_};
    pub queues_mutex_: Mutex,
    pub queues_: vector_unique_ptr_QueueImpl,
    pub num_imported_functions_: i32,
    pub num_declared_functions_: i32,
    pub big_units_queue_: CompilationUnitQueues_BigUnitsQueue,
    pub num_units_: [__Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>; kNumPhases as usize],
    pub num_priority_units_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub top_tier_compiled_: unique_ptr_atomic_bool_array,
    pub next_queue_to_add: atomic_i32,
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_atomic_bool_array::__Cr_dtor_1d923(&raw mut (*this).top_tier_compiled_);
        CompilationUnitQueues_BigUnitsQueue::dtor(&raw mut (*this).big_units_queue_);
        vector_unique_ptr_QueueImpl::__Cr_dtor_bc38c(&raw mut (*this).queues_);
        Mutex::dtor(&raw mut (*this).queues_mutex_);
    }
}

/// Public API for QueueImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitQueues_Queue {
    pub _empty: u8,
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_imported_functions: i32, num_declared_functions: i32) {
        Mutex::ctor(&raw mut (*this).queues_mutex_);
        (*this).queues_ = vector_unique_ptr_QueueImpl::new();
        (*this).num_imported_functions_ = num_imported_functions;
        (*this).num_declared_functions_ = num_declared_functions;
        CompilationUnitQueues_BigUnitsQueue::ctor(&raw mut (*this).big_units_queue_);
        rt::construct_array(
            &raw mut (*this).num_units_ as *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
            rt::len(&raw const (*this).num_units_),
            |e_1| *e_1 = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1(),
        );
        (*this).num_priority_units_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).top_tier_compiled_ = unique_ptr_atomic_bool_array::__Cr_new_435_2f58f();
        (*this).next_queue_to_add = atomic_i32::__Cr_new_T_c444d(0);
        // Add one first queue, to add units to.
        vector_unique_ptr_QueueImpl::__Cr_emplace_back_T_1091_e9251(
            &raw mut (*this).queues_,
            &mut rt::scoped(make_unique_QueueImpl_0(0)).0,
        );
        unique_ptr_atomic_bool_array::__Cr_op_assign_T_2ad63(
            &raw mut (*this).top_tier_compiled_,
            &mut rt::scoped(make_unique_atomic_bool_array_0(num_declared_functions as usize)).0,
        );
    }

    #[inline]
    pub unsafe fn GetQueueForTask(this: *mut Self, task_id: i32) -> *mut CompilationUnitQueues_Queue {
        let required_queues = task_id.wrapping_add(1);
        {
            let _queues_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex_));
            if vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_) as i32 >= required_queues {
                return (*vector_unique_ptr_QueueImpl::op_index(&raw mut (*this).queues_, task_id as usize)).get()
                    as *mut CompilationUnitQueues_Queue;
            }
        }
        // Otherwise increase the number of queues.
        let _queues_guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex_));
        let mut num_queues = vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_) as i32;
        while num_queues < required_queues {
            let steal_from = num_queues.wrapping_add(1);
            vector_unique_ptr_QueueImpl::__Cr_emplace_back_T_1091_e9251(
                &raw mut (*this).queues_,
                &mut rt::scoped(make_unique_QueueImpl_0(steal_from)).0,
            );
            num_queues = num_queues.wrapping_add(1);
        }
        // Update the {publish_limit}s of all queues.

        // We want background threads to publish regularly (to avoid contention when
        // they are all publishing at the end). On the other side, each publishing
        // has some overhead (part of it for synchronizing between threads), so it
        // should not happen *too* often. Thus aim for 4-8 publishes per thread, but
        // distribute it such that publishing is likely to happen at different
        // times.
        let units_per_thread: i32 = rt::div((*this).num_declared_functions_, num_queues);
        let min = (units_per_thread / 8).max(10);
        let mut queue_id: i32 = 0;
        for queue in rt::each(
            vector_unique_ptr_QueueImpl::begin(&raw mut (*this).queues_).__i_,
            vector_unique_ptr_QueueImpl::end(&raw mut (*this).queues_).__i_,
        ) {
            // Set a limit between {min} and {2*min}, but not smaller than {10}.
            let limit = min.wrapping_add(rt::div(min.wrapping_mul(queue_id), num_queues));
            __atomic_base_i32_0::store(
                &raw mut (*(*queue).op_arrow()).publish_limit.base.base,
                limit,
                memory_order_relaxed,
            );
            queue_id = queue_id.wrapping_add(1);
        }
        (*vector_unique_ptr_QueueImpl::op_index(&raw mut (*this).queues_, task_id as usize)).get()
            as *mut CompilationUnitQueues_Queue
    }

    #[inline]
    pub unsafe fn GetNextUnit(
        this: *mut Self,
        queue: *mut CompilationUnitQueues_Queue,
        phase: CompilationPhase,
    ) -> __Cr_optional_15d95<WasmCompilationUnit> {
        let unit = Self::GetNextUnitOfPhase(this, queue, phase as i32);
        if unit.__Cr_to_bool_const_b2e93() {
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                (&raw mut (*this).num_units_ as *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>)
                    .offset(phase as isize) as *mut __Cr___atomic_base_b8bb1<usize>,
                1,
                memory_order_relaxed,
            );
            return unit;
        }
        __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn AddUnits(
        this: *mut Self,
        blocking_liftoff_units: base_Vector_02473<WasmCompilationUnit>,
        nonblocking_units: base_Vector_02473<WasmCompilationUnit>,
        module: *const WasmModule,
    ) {
        // Add to the individual queues in a round-robin fashion. No special care is
        // taken to balance them; they will be balanced by work stealing.
        let queue: *mut CompilationUnitQueues_QueueImpl = {
            let mut queue_to_add = __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).next_queue_to_add.base.base,
                memory_order_relaxed,
            );
            let _queues_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex_));
            while !__atomic_base_i32_0::compare_exchange_weak(
                &raw mut (*this).next_queue_to_add.base.base,
                &raw mut queue_to_add,
                Self::next_task_id(this, queue_to_add, vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_)),
                memory_order_relaxed,
            ) {
                // Retry with updated {queue_to_add}.
            }
            (*vector_unique_ptr_QueueImpl::op_index(&raw mut (*this).queues_, queue_to_add as usize)).get()
        };
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
        let mut big_units_guard = optional_MutexGuard::__Cr_new_5e35f();
        let _big_units_guard = rt::guard(&raw mut big_units_guard);
        {
            let mut t_1 = rt::room!([pair_CompilationPhase_31b6; 2]);
            *(&raw mut t_1 as *mut pair_CompilationPhase_31b6) = __Cr_make_pair_T_T_525_9be21::<
                CompilationPhase,
                base_Vector_02473<WasmCompilationUnit>,
            >(kBlockingLiftoff, blocking_liftoff_units);
            *(&raw mut t_1 as *mut pair_CompilationPhase_31b6).add(1) = __Cr_make_pair_T_T_525_9be21::<
                CompilationPhase,
                base_Vector_02473<WasmCompilationUnit>,
            >(kNonblocking, nonblocking_units);
            let range_1 = initializer_list::<pair_CompilationPhase_31b6> {
                __begin_: &raw mut t_1 as *const pair_CompilationPhase_31b6,
                __size_: 2,
            };
            for pair in rt::values(range_1.begin(), range_1.end()) {
                let phase = pair.first as i32;
                let units = pair.second;
                if units.empty() {
                    continue;
                }
                __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                    (&raw mut (*this).num_units_ as *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>)
                        .offset(phase as isize) as *mut __Cr___atomic_base_b8bb1<usize>,
                    units.size(),
                    memory_order_relaxed,
                );
                for unit in rt::values(units.begin(), units.end()) {
                    let func_size = (*vector_WasmFunction::op_index_const(
                        &raw const (*module).functions,
                        unit.func_index() as usize,
                    ))
                    .code
                    .length() as usize;
                    if func_size <= Self::kBigUnitsLimit {
                        vector_WasmCompilationUnit::__Cr_push_back_T_7444b(
                            (&raw mut (*queue).units as *mut vector_WasmCompilationUnit).offset(phase as isize),
                            unit,
                        );
                    } else {
                        if !optional_MutexGuard::__Cr_to_bool_const_a5a8d(&raw const big_units_guard) {
                            optional_MutexGuard::emplace_Mutex_ptr_ref(
                                &raw mut big_units_guard,
                                &mut &raw mut (*this).big_units_queue_.mutex,
                            );
                        }
                        __atomic_base_bool_0::store(
                            (&raw mut (*this).big_units_queue_.has_units
                                as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                                .offset(phase as isize) as *mut __atomic_base_bool_0,
                            true,
                            memory_order_relaxed,
                        );
                        priority_queue_BigUnit_77dd::emplace_usize_ref_e7e5(
                            (&raw mut (*this).big_units_queue_.units as *mut priority_queue_BigUnit_77dd)
                                .offset(phase as isize),
                            func_size,
                            unit,
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn AddNonblockingPriorityUnit(this: *mut Self, unit: WasmCompilationUnit, priority: usize) {
        let _queues_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex_));
        // Add to the individual queues in a round-robin fashion. No special care is
        // taken to balance them; they will be balanced by work stealing.
        // Priorities should only be seen as a hint here; without balancing, we
        // might pop a unit with lower priority from one queue while other queues
        // still hold higher-priority units.
        // Since updating priorities in a std::priority_queue is difficult, we just
        // add new units with higher priorities, and use the
        // {CompilationUnitQueues::top_tier_compiled_} array to discard units for
        // functions which are already being compiled.
        let mut queue_to_add = __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).next_queue_to_add.base.base,
            memory_order_relaxed,
        );
        while !__atomic_base_i32_0::compare_exchange_weak(
            &raw mut (*this).next_queue_to_add.base.base,
            &raw mut queue_to_add,
            Self::next_task_id(this, queue_to_add, vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_)),
            memory_order_relaxed,
        ) {
            // Retry with updated {queue_to_add}.
        }
        {
            let queue = (*vector_unique_ptr_QueueImpl::op_index(&raw mut (*this).queues_, queue_to_add as usize)).get();
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
            priority_queue_20e0::emplace_usize_ref_5666(&raw mut (*queue).nonblocking_priority_units, priority, unit);
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).num_priority_units_.base,
                1,
                memory_order_relaxed,
            );
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).num_units_[1].base,
                1,
                memory_order_relaxed,
            );
        }
    }

    /// Get the current number of units in the queue for |phase|. This is only a
    /// momentary snapshot, it's not guaranteed that {GetNextUnit} returns a unit
    /// if this method returns non-zero.
    #[inline]
    pub unsafe fn GetSizeForPhase(this: *const Self, phase: CompilationPhase) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*(&raw const (*this).num_units_
                as *const __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>)
                .offset(phase as isize))
            .base
            .base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn AllowAnotherTopTierJob(this: *mut Self, func_index: u32) {
        __atomic_base_bool_0::store(
            (*this)
                .top_tier_compiled_
                .__Cr_op_index_usize_const_49957(Self::declared_function_index(this, func_index as i32) as usize)
                as *mut __atomic_base_bool_0,
            false,
            memory_order_relaxed,
        );
    }

    /// Functions bigger than {kBigUnitsLimit} will be compiled first, in ascending
    /// order of their function body size.
    pub const kBigUnitsLimit: usize = 4096;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitQueues_BigUnit {
    pub func_size: usize,
    pub unit: WasmCompilationUnit,
}

impl CompilationUnitQueues_BigUnit {
    #[inline]
    pub unsafe fn new(func_size: usize, unit: WasmCompilationUnit) -> Self { Self { func_size, unit } }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.func_size < other.func_size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitQueues_NonblockingPriorityUnit {
    pub priority: usize,
    pub unit: WasmCompilationUnit,
}

impl CompilationUnitQueues_NonblockingPriorityUnit {
    #[inline]
    pub unsafe fn new(priority: i32, unit: WasmCompilationUnit) -> Self { Self { priority: priority as usize, unit } }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.priority < other.priority }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitQueues_BigUnitsQueue {
    pub mutex: Mutex,
    /// Can be read concurrently to check whether any elements are in the queue.
    pub has_units: [__Cr_atomic_d82f7<bool, __atomic_base_bool_0>; kNumPhases as usize],
    /// Protected by {mutex}:
    pub units: [priority_queue_BigUnit_77dd; kNumPhases as usize],
}

impl CompilationUnitQueues_BigUnitsQueue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(
            &raw mut (*this).units as *mut priority_queue_BigUnit_77dd,
            rt::len(&raw const (*this).units),
        );
        Mutex::dtor(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex);
        rt::construct_array(
            &raw mut (*this).has_units as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
            rt::len(&raw const (*this).has_units),
            |e_1| *e_1 = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_19f88(),
        );
        rt::construct_array(
            &raw mut (*this).units as *mut priority_queue_BigUnit_77dd,
            rt::len(&raw const (*this).units),
            |e_2| *e_2 = priority_queue_BigUnit_77dd::new(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitQueues_QueueImpl {
    /// Number of units after which the task processing this queue should publish
    /// compilation results. Updated (reduced, using relaxed ordering) when new
    /// queues are allocated. If there is only one thread running, we can delay
    /// publishing arbitrarily.
    pub publish_limit: atomic_i32,
    pub mutex: Mutex,
    /// All fields below are protected by {mutex}.
    pub units: [vector_WasmCompilationUnit; kNumPhases as usize],
    pub nonblocking_priority_units: priority_queue_20e0,
    pub next_steal_task_id: i32,
}

impl CompilationUnitQueues_QueueImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        priority_queue_20e0::__Cr_dtor_ec3f5(&raw mut (*this).nonblocking_priority_units);
        rt::destroy_array(&raw mut (*this).units as *mut vector_WasmCompilationUnit, rt::len(&raw const (*this).units));
        Mutex::dtor(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, next_steal_task_id: i32) {
        (*this).publish_limit = atomic_i32::__Cr_new_T_c444d(kMaxInt);
        Mutex::ctor(&raw mut (*this).mutex);
        rt::construct_array(
            &raw mut (*this).units as *mut vector_WasmCompilationUnit,
            rt::len(&raw const (*this).units),
            |e_1| *e_1 = vector_WasmCompilationUnit::new(),
        );
        (*this).nonblocking_priority_units = priority_queue_20e0::new();
        (*this).next_steal_task_id = next_steal_task_id;
    }
}

impl CompilationUnitQueues {
    #[inline]
    pub unsafe fn next_task_id(this: *const Self, task_id: i32, num_queues: usize) -> i32 {
        let next = task_id.wrapping_add(1);
        if next == num_queues as i32 { 0 } else { next }
    }

    #[inline]
    pub unsafe fn GetNextUnitOfPhase(
        this: *mut Self,
        public_queue: *mut CompilationUnitQueues_Queue,
        phase: i32,
    ) -> __Cr_optional_15d95<WasmCompilationUnit> {
        let queue = public_queue as *mut CompilationUnitQueues_QueueImpl;
        // First check whether there is a priority unit. Execute that first.
        if phase == kNonblocking as i32 {
            let unit = Self::GetNonblockingPriorityUnit(this, queue);
            if unit.__Cr_to_bool_const_b2e93() {
                return unit;
            }
        }
        // Then check whether there is a big unit of that phase.
        let unit = Self::GetBigUnitOfPhase(this, phase);
        if unit.__Cr_to_bool_const_b2e93() {
            return unit;
        }
        // Finally check whether our own queue has a unit of the wanted phase. If
        // so, return it, otherwise get the task id to steal from.
        let mut steal_task_id: i32 = {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
            if !vector_WasmCompilationUnit::empty(
                (&raw mut (*queue).units as *mut vector_WasmCompilationUnit).offset(phase as isize),
            ) {
                let unit = *vector_WasmCompilationUnit::back(
                    (&raw mut (*queue).units as *mut vector_WasmCompilationUnit).offset(phase as isize),
                );
                vector_WasmCompilationUnit::__Cr_pop_back_a6347(
                    (&raw mut (*queue).units as *mut vector_WasmCompilationUnit).offset(phase as isize),
                );
                return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_T_389_124fd(unit);
            }
            (*queue).next_steal_task_id
        };
        // Try to steal from all other queues. If this succeeds, return one of the
        // stolen units.
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex_));
            let mut steal_trials: usize = 0;
            while steal_trials < vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_) {
                if steal_task_id >= vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_) as i32 {
                    steal_task_id = 0;
                }
                let unit = Self::StealUnitsAndGetFirst(this, queue, steal_task_id, phase);
                if unit.__Cr_to_bool_const_b2e93() {
                    return unit;
                }
                steal_trials = steal_trials.wrapping_add(1);
                steal_task_id = steal_task_id.wrapping_add(1);
            }
        }
        // If we reach here, we didn't find any unit of the requested phase.
        __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043()
    }

    #[inline]
    pub unsafe fn GetBigUnitOfPhase(this: *mut Self, phase: i32) -> __Cr_optional_15d95<WasmCompilationUnit> {
        // Fast path without locking.
        if !__atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            (&raw mut (*this).big_units_queue_.has_units as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                .offset(phase as isize) as *const __atomic_base_bool_0,
            memory_order_relaxed,
        ) {
            return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
        }
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).big_units_queue_.mutex));
        if priority_queue_BigUnit_77dd::__Cr_empty_const_b9449(
            (&raw mut (*this).big_units_queue_.units as *mut priority_queue_BigUnit_77dd).offset(phase as isize),
        ) {
            return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
        }
        let unit = (*priority_queue_BigUnit_77dd::__Cr_top_const_44901(
            (&raw mut (*this).big_units_queue_.units as *mut priority_queue_BigUnit_77dd).offset(phase as isize),
        ))
        .unit;
        priority_queue_BigUnit_77dd::__Cr_pop_a488e(
            (&raw mut (*this).big_units_queue_.units as *mut priority_queue_BigUnit_77dd).offset(phase as isize),
        );
        if priority_queue_BigUnit_77dd::__Cr_empty_const_b9449(
            (&raw mut (*this).big_units_queue_.units as *mut priority_queue_BigUnit_77dd).offset(phase as isize),
        ) {
            __atomic_base_bool_0::store(
                (&raw mut (*this).big_units_queue_.has_units as *mut __Cr_atomic_d82f7<bool, __atomic_base_bool_0>)
                    .offset(phase as isize) as *mut __atomic_base_bool_0,
                false,
                memory_order_relaxed,
            );
        }
        __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_T_389_124fd(unit)
    }

    #[inline]
    pub unsafe fn GetNonblockingPriorityUnit(
        this: *mut Self,
        queue: *mut CompilationUnitQueues_QueueImpl,
    ) -> __Cr_optional_15d95<WasmCompilationUnit> {
        // Fast path without locking.
        if __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).num_priority_units_.base.base,
            memory_order_relaxed,
        ) == 0
        {
            return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
        }
        let mut steal_task_id: i32 = {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
            while !priority_queue_20e0::__Cr_empty_const_b9449(&raw const (*queue).nonblocking_priority_units) {
                let unit =
                    (*priority_queue_20e0::__Cr_top_const_44901(&raw const (*queue).nonblocking_priority_units)).unit;
                priority_queue_20e0::__Cr_pop_75817(&raw mut (*queue).nonblocking_priority_units);
                __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                    &raw mut (*this).num_priority_units_.base,
                    1,
                    memory_order_relaxed,
                );
                if !__atomic_base_bool_0::exchange((*this).top_tier_compiled_.__Cr_op_index_usize_const_49957(Self::declared_function_index(this, unit.func_index()) as usize) as *mut __atomic_base_bool_0, true, memory_order_relaxed) {
                    return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_T_389_124fd(unit);
                }
                __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                    &raw mut (*this).num_units_[1].base,
                    1,
                    memory_order_relaxed,
                );
            }
            (*queue).next_steal_task_id
        };
        // Try to steal from all other queues. If this succeeds, return one of the
        // stolen units.
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).queues_mutex_));
            let mut steal_trials: usize = 0;
            while steal_trials < vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_) {
                if steal_task_id >= vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_) as i32 {
                    steal_task_id = 0;
                }
                let unit = Self::StealNonblockingPriorityUnit(this, queue, steal_task_id);
                if unit.__Cr_to_bool_const_b2e93() {
                    return unit;
                }
                steal_trials = steal_trials.wrapping_add(1);
                steal_task_id = steal_task_id.wrapping_add(1);
            }
        }
        __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043()
    }

    /// Steal units of {wanted_phase} from {steal_from_task_id} to {queue}. Return
    /// first stolen unit (rest put in queue of {task_id}), or {nullopt} if
    /// {steal_from_task_id} had no units of {wanted_phase}.
    /// Hold a shared lock on {queues_mutex_} when calling this method.
    #[inline]
    pub unsafe fn StealUnitsAndGetFirst(
        this: *mut Self,
        queue: *mut CompilationUnitQueues_QueueImpl,
        steal_from_task_id: i32,
        wanted_phase: i32,
    ) -> __Cr_optional_15d95<WasmCompilationUnit> {
        let steal_queue =
            (*vector_unique_ptr_QueueImpl::op_index(&raw mut (*this).queues_, steal_from_task_id as usize)).get();
        // Cannot steal from own queue.
        if steal_queue == queue {
            return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
        }
        let mut stolen = vector_WasmCompilationUnit::new();
        let _stolen = rt::guard(&raw mut stolen);
        let mut returned_unit = __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*steal_queue).mutex));
            let steal_from_vector =
                (&raw mut (*steal_queue).units as *mut vector_WasmCompilationUnit).offset(wanted_phase as isize);
            if vector_WasmCompilationUnit::empty(steal_from_vector) {
                return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
            }
            let remaining = vector_WasmCompilationUnit::size(steal_from_vector) / 2;
            let steal_begin =
                vector_WasmCompilationUnit::begin(steal_from_vector).__Cr_op_add_isize_const_972f5(remaining as isize);
            __Cr_optional_15d95::<WasmCompilationUnit>::op_assign_WasmCompilationUnit_ref_0(
                &raw mut returned_unit,
                steal_begin.op_deref(),
            );
            vector_WasmCompilationUnit::assign_b4a9(
                &raw mut stolen,
                steal_begin.__Cr_op_add_isize_const_972f5(1),
                vector_WasmCompilationUnit::end(steal_from_vector),
            );
            vector_WasmCompilationUnit::__Cr_erase_T_T_6f3bd::<7>(
                steal_from_vector,
                __wrap_iter::<*const WasmCompilationUnit>::new_T_56(steal_begin),
                __wrap_iter::<*const WasmCompilationUnit>::new_T_56(vector_WasmCompilationUnit::end(steal_from_vector)),
            );
        }
        let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
        let target_queue = (&raw mut (*queue).units as *mut vector_WasmCompilationUnit).offset(wanted_phase as isize);
        vector_WasmCompilationUnit::insert_eb7e(
            target_queue,
            __wrap_iter::<*const WasmCompilationUnit>::new_T_56(vector_WasmCompilationUnit::end(target_queue)),
            vector_WasmCompilationUnit::begin(&raw mut stolen),
            vector_WasmCompilationUnit::end(&raw mut stolen),
        );
        (*queue).next_steal_task_id = steal_from_task_id.wrapping_add(1);
        returned_unit
    }

    /// Steal one priority unit from {steal_from_task_id} to {task_id}. Return
    /// stolen unit, or {nullopt} if {steal_from_task_id} had no priority units.
    /// Hold a shared lock on {queues_mutex_} when calling this method.
    #[inline]
    pub unsafe fn StealNonblockingPriorityUnit(
        this: *mut Self,
        queue: *mut CompilationUnitQueues_QueueImpl,
        steal_from_task_id: i32,
    ) -> __Cr_optional_15d95<WasmCompilationUnit> {
        let steal_queue =
            (*vector_unique_ptr_QueueImpl::op_index(&raw mut (*this).queues_, steal_from_task_id as usize)).get();
        // Cannot steal from own queue.
        if steal_queue == queue {
            return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
        }
        let mut returned_unit = __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*steal_queue).mutex));
            loop {
                if priority_queue_20e0::__Cr_empty_const_b9449(&raw const (*steal_queue).nonblocking_priority_units) {
                    return __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_new_0c043();
                }
                let mut unit =
                    (*priority_queue_20e0::__Cr_top_const_44901(&raw const (*steal_queue).nonblocking_priority_units))
                        .unit;
                priority_queue_20e0::__Cr_pop_75817(&raw mut (*steal_queue).nonblocking_priority_units);
                __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                    &raw mut (*this).num_priority_units_.base,
                    1,
                    memory_order_relaxed,
                );
                if !__atomic_base_bool_0::exchange((*this).top_tier_compiled_.__Cr_op_index_usize_const_49957(Self::declared_function_index(this, unit.func_index()) as usize) as *mut __atomic_base_bool_0, true, memory_order_relaxed) {
                    __Cr_optional_15d95::<WasmCompilationUnit>::op_assign_WasmCompilationUnit_ref_0(&raw mut returned_unit, &raw mut unit);
                    break;
                }
                __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                    &raw mut (*this).num_units_[1].base,
                    1,
                    memory_order_relaxed,
                );
            }
        }
        let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*queue).mutex));
        (*queue).next_steal_task_id = steal_from_task_id.wrapping_add(1);
        returned_unit
    }

    #[inline]
    pub unsafe fn declared_function_index(this: *const Self, func_index: i32) -> i32 {
        func_index.wrapping_sub((*this).num_imported_functions_)
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        // Not including sizeof(CompilationUnitQueues) because that's included in
        // sizeof(CompilationStateImpl).
        let mut result: usize = 0;
        {
            let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).queues_mutex_));
            result = result.wrapping_add(
                ContentSize::<unique_ptr_QueueImpl>(&raw const (*this).queues_).wrapping_add(
                    vector_unique_ptr_QueueImpl::size(&raw const (*this).queues_)
                        .wrapping_mul(size_of::<CompilationUnitQueues_QueueImpl>()),
                ),
            );
            for q in rt::each(
                vector_unique_ptr_QueueImpl::begin_const(&raw const (*this).queues_).__i_,
                vector_unique_ptr_QueueImpl::end_const(&raw const (*this).queues_).__i_,
            ) {
                let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*q).op_arrow()).mutex));
                result = result.wrapping_add(ContentSize::<WasmCompilationUnit>(
                    &raw mut (*(*q).op_arrow()).units as *const vector_WasmCompilationUnit,
                ));
                result = result.wrapping_add(
                    priority_queue_20e0::size(&raw const (*(*q).op_arrow()).nonblocking_priority_units)
                        .wrapping_mul(size_of::<CompilationUnitQueues_NonblockingPriorityUnit>()),
                );
            }
        }
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(&raw const (*this).big_units_queue_ as *mut CompilationUnitQueues_BigUnitsQueue)).mutex,
            ));
            result = result.wrapping_add(
                priority_queue_BigUnit_77dd::size(&raw const (*this).big_units_queue_.units[0])
                    .wrapping_mul(size_of::<CompilationUnitQueues_BigUnit>()),
            );
            result = result.wrapping_add(
                priority_queue_BigUnit_77dd::size(&raw const (*this).big_units_queue_.units[1])
                    .wrapping_mul(size_of::<CompilationUnitQueues_BigUnit>()),
            );
        }
        // For {top_tier_compiled_}.
        result = result.wrapping_add(
            size_of::<__Cr_atomic_d82f7<bool, __atomic_base_bool_0>>()
                .wrapping_mul((*this).num_declared_functions_ as usize),
        );
        result
    }
}

impl CompilationUnitQueues_Queue {
    pub unsafe fn ShouldPublish(this: *const Self, num_processed_units: i32) -> bool {
        let queue = this as *const CompilationUnitQueues_QueueImpl;
        num_processed_units
            >= __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*queue).publish_limit.base.base,
                memory_order_relaxed,
            )
    }
}

/// The {CompilationStateImpl} keeps track of the compilation state of the
/// owning NativeModule, i.e. which functions are left to be compiled.
/// It contains a task manager to allow parallel and asynchronous background
/// compilation of functions.
/// Its public interface {CompilationState} lives in compilation-environment.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateImpl {
    pub native_module_: *mut NativeModule,
    pub native_module_weak_: weak_ptr<NativeModule>,
    /// Compilation error, atomically updated. This flag can be updated and read
    /// using relaxed semantics.
    pub compile_failed_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    /// True if compilation was cancelled and worker threads should return. This
    /// flag can be updated and read using relaxed semantics.
    pub compile_cancelled_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub compilation_unit_queues_: CompilationUnitQueues,
    /// This mutex protects all information of this {CompilationStateImpl} which is
    /// being accessed concurrently.
    pub mutex_: Mutex,
    /// The compile job handles, initialized right after construction of
    /// {CompilationStateImpl}.
    pub blocking_liftoff_compile_job_: unique_ptr_JobHandle,
    pub nonblocking_compile_job_: unique_ptr_JobHandle,
    pub compilation_id_: i32,
    /// Features detected to be used in this module. Features can be detected
    /// as a module is being compiled.
    pub detected_features_: __Cr_atomic_d82f7<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0>,
    //
    // Protected by {mutex_}:
    /// Abstraction over the storage of the wire bytes. Held in a shared_ptr so
    /// that background compilation jobs can keep the storage alive while
    /// compiling.
    pub wire_bytes_storage_: shared_ptr<WireBytesStorage, *mut WireBytesStorage>,
    // End of fields protected by {mutex_}.
    //
    /// This mutex protects the callbacks vector, and the counters used to
    /// determine which callbacks to call. The counters plus the callbacks
    /// themselves need to be synchronized to ensure correct order of events.
    pub callbacks_mutex_: Mutex,
    //
    // Protected by {callbacks_mutex_}:
    /// Callbacks to be called on compilation events.
    pub callbacks_: vector_f59a,
    /// Events that already happened.
    pub finished_events_: EnumSet<u8, i32>,
    pub outstanding_blocking_units_: i32,
    /// The amount of generated top tier code since the last
    /// {kFinishedCompilationChunk} event.
    pub bytes_since_last_chunk_: usize,
    /// One byte per declared function, see bitfields defined below.
    /// This vector is initialized once to the right size, updates are *usually*
    /// protected by the {callbacks_mutes_}, with exceptions during
    /// initialization (see comment in
    /// {CompilationStateImpl::InitializeCompilationUnitForSingleFunction}).
    pub compilation_progress_: UniqueArray<u8, *mut u8>,
    /// The timestamp of the last nonblocking compilation.
    /// This field is updated on every publishing of nonblocking code, and is reset
    /// once caching is triggered. Hence it also informs whether a caching task is
    /// currently being scheduled (whenever this is set).
    pub last_nonblocking_compilation_timestamp_: TimeTicks,
    pub publish_state_: [CompilationStateImpl_PublishState; kNumPhases as usize],
}

impl CompilationStateImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let this_1 = (*this).blocking_liftoff_compile_job_.op_arrow();
        if ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1) {
            let this_2 = (*this).blocking_liftoff_compile_job_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).CancelAndDetach)(this_2);
        }
        let this_3 = (*this).nonblocking_compile_job_.op_arrow();
        if ((**(this_3 as *const *const JobHandle_vtable)).IsValid)(this_3) {
            let this_4 = (*this).nonblocking_compile_job_.op_arrow();
            ((**(this_4 as *const *const JobHandle_vtable)).CancelAndDetach)(this_4);
        }
        rt::destroy_array(
            &raw mut (*this).publish_state_ as *mut CompilationStateImpl_PublishState,
            rt::len(&raw const (*this).publish_state_),
        );
        UniqueArray::<u8, *mut u8>::base_dtor_4cf7b(&raw mut (*this).compilation_progress_);
        vector_f59a::__Cr_dtor_f61cd(&raw mut (*this).callbacks_);
        Mutex::dtor(&raw mut (*this).callbacks_mutex_);
        shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::dtor(&raw mut (*this).wire_bytes_storage_);
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).nonblocking_compile_job_);
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).blocking_liftoff_compile_job_);
        Mutex::dtor(&raw mut (*this).mutex_);
        CompilationUnitQueues::dtor(&raw mut (*this).compilation_unit_queues_);
        weak_ptr::<NativeModule>::dtor(&raw mut (*this).native_module_weak_);
    }
}

/// {kCancelUnconditionally}: Cancel all compilation.
/// {kCancelInitialCompilation}: Cancel all compilation if initial (blocking)
/// compilation is not finished yet.
pub type CompilationStateImpl_CancellationPolicy = u32;
impl CompilationStateImpl {
    pub const kCancelUnconditionally: CompilationStateImpl_CancellationPolicy = 0;
    pub const kCancelInitialCompilation: CompilationStateImpl_CancellationPolicy = 1;

    #[inline]
    pub unsafe fn detected_features(this: *const Self) -> WasmDetectedFeatures {
        __atomic_base_WasmDetectedFeatures_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).detected_features_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn AllowAnotherTopTierJob(this: *mut Self, func_index: u32) {
        CompilationUnitQueues::AllowAnotherTopTierJob(&raw mut (*this).compilation_unit_queues_, func_index);
        // Reset the stored priority; otherwise triggers might be ignored if the
        // priority is not bumped to the next power of two.
        let feedback = &raw mut (*(NativeModule::module((*this).native_module_) as *mut WasmModule)).type_feedback;
        let _mutex_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*feedback).mutex));
        (*unordered_map_u32_FunctionTypeFeedback::__Cr_op_index_u32_ref_d1f87(
            &raw mut (*feedback).feedback_for_function,
            &raw const func_index,
        ))
        .tierup_priority = 0;
    }

    #[inline]
    pub unsafe fn AllowAnotherTopTierJobForAllFunctions(this: *mut Self) {
        let module = NativeModule::module((*this).native_module_);
        let fn_start = (*module).num_imported_functions;
        let fn_end = fn_start.wrapping_add((*module).num_declared_functions);
        let _mutex_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
        let feedback_map = &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function;
        let mut i = fn_start;
        while i < fn_end {
            CompilationUnitQueues::AllowAnotherTopTierJob(&raw mut (*this).compilation_unit_queues_, i);
            // Reset the stored priority; otherwise triggers might be ignored if the
            // priority is not bumped to the next power of two.
            let it = unordered_map_u32_FunctionTypeFeedback::__Cr_find_u32_ref_b6466(feedback_map, &raw const i);
            if !__Cr_op_eq_T_T_95895::<u32, FunctionTypeFeedback>(
                it,
                unordered_map_u32_FunctionTypeFeedback::end(feedback_map),
            ) {
                (*it.op_arrow()).second.tierup_priority = 0;
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).compile_failed_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn SetWireBytesStorage(
        this: *mut Self,
        mut wire_bytes_storage: shared_ptr<WireBytesStorage, *mut WireBytesStorage>,
    ) {
        let _wire_bytes_storage = rt::guard(&raw mut wire_bytes_storage);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).wire_bytes_storage_,
            &raw mut wire_bytes_storage,
        );
    }

    #[inline]
    pub unsafe fn GetWireBytesStorage(this: *const Self) -> shared_ptr<WireBytesStorage, *mut WireBytesStorage> {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_new_T_d58d3((*this).wire_bytes_storage_)
    }

    #[inline]
    pub unsafe fn set_compilation_id(this: *mut Self, compilation_id: i32) { (*this).compilation_id_ = compilation_id; }

    /// The compilation id to identify trace events linked to this compilation.
    pub const kInvalidCompilationID: i32 = -1;
}

// End of fields protected by {callbacks_mutex_}.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateImpl_PublishState {
    /// {mutex_} protects {publish_queue_} and {publisher_running_}.
    pub mutex_: Mutex,
    pub publish_queue_: vector_UnpublishedWasmCode,
    pub publisher_running_: bool,
}

impl rt::Destroy for CompilationStateImpl_PublishState {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationStateImpl_PublishState) { CompilationStateImpl_PublishState::dtor(this) }
}

impl CompilationStateImpl_PublishState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).publish_queue_ = vector_UnpublishedWasmCode::new();
        (*this).publisher_running_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_UnpublishedWasmCode::__Cr_dtor_31be4(&raw mut (*this).publish_queue_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }
}

pub unsafe fn local_Impl_CompilationState_ptr_24dd7(
    compilation_state: *mut CompilationState,
) -> *mut CompilationStateImpl {
    compilation_state as *mut CompilationStateImpl
}

pub unsafe fn local_Impl_CompilationState_ptr_0be39(
    compilation_state: *const CompilationState,
) -> *const CompilationStateImpl {
    compilation_state as *const CompilationStateImpl
}

impl BackgroundCompileScope {
    #[inline]
    pub unsafe fn compilation_state(self) -> *mut CompilationStateImpl {
        local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(self.native_module_.op_arrow()))
    }
}

impl CompilationStateImpl {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result: usize = size_of::<Self>();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
            result = result.wrapping_add(CompilationUnitQueues::EstimateCurrentMemoryConsumption(
                &raw const (*this).compilation_unit_queues_,
            ));
        }
        // To read the size of {callbacks_} and {compilation_progress_}, we'd
        // need to acquire the {callbacks_mutex_}, which can cause deadlocks
        // when that mutex is already held elsewhere and another thread calls
        // into this function. So we rely on heuristics and informed guesses
        // instead: {compilation_progress_} contains an entry for every declared
        // function in the module...
        result = result.wrapping_add(
            size_of::<u8>()
                .wrapping_mul((*NativeModule::module((*this).native_module_)).num_declared_functions as usize),
        );
        // ...and there are typically no more than a handful of {callbacks_}.
        // Concrete subclasses of CompilationEventCallback will be bigger, but we
        // can't know that here.
        result = result.wrapping_add(
            4 * size_of::<unique_ptr_CompilationEventCallback>() + 4 * size_of::<CompilationEventCallback>(),
        );
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"CompilationStateImpl: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

impl BackgroundCompileScope {
    pub unsafe fn cancelled(this: *const Self) -> bool {
        __Cr_op_eq_T_mutrtcvoid_1005_5d793::<NativeModule>((*this).native_module_, std::ptr::null_mut::<rt::c_void>())
            || CompilationStateImpl::cancelled(local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(
                (*this).native_module_.op_arrow(),
            )))
    }
}

impl CompilationState {
    //
    // PIMPL implementation of {CompilationState}.

    pub unsafe fn dtor(this: *mut Self) { CompilationStateImpl::dtor(local_Impl_CompilationState_ptr_24dd7(this)); }

    pub unsafe fn InitCompileJob(this: *mut Self) {
        CompilationStateImpl::InitCompileJob(local_Impl_CompilationState_ptr_24dd7(this));
    }

    pub unsafe fn CancelCompilation(this: *mut Self) {
        CompilationStateImpl::CancelCompilation(
            local_Impl_CompilationState_ptr_24dd7(this),
            CompilationStateImpl::kCancelUnconditionally,
        );
    }

    pub unsafe fn CancelInitialCompilation(this: *mut Self) {
        CompilationStateImpl::CancelCompilation(
            local_Impl_CompilationState_ptr_24dd7(this),
            CompilationStateImpl::kCancelInitialCompilation,
        );
    }

    pub unsafe fn SetError(this: *mut Self) {
        CompilationStateImpl::SetError(local_Impl_CompilationState_ptr_24dd7(this));
    }

    pub unsafe fn SetWireBytesStorage(
        this: *mut Self,
        mut wire_bytes_storage: shared_ptr<WireBytesStorage, *mut WireBytesStorage>,
    ) {
        let _wire_bytes_storage = rt::guard(&raw mut wire_bytes_storage);
        CompilationStateImpl::SetWireBytesStorage(
            local_Impl_CompilationState_ptr_24dd7(this),
            shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_new_T_8c1f9(&raw mut wire_bytes_storage),
        );
    }

    pub unsafe fn GetWireBytesStorage(this: *const Self) -> shared_ptr<WireBytesStorage, *mut WireBytesStorage> {
        CompilationStateImpl::GetWireBytesStorage(local_Impl_CompilationState_ptr_0be39(this))
    }

    pub unsafe fn AddCallback(this: *mut Self, mut callback: unique_ptr_CompilationEventCallback) {
        let _callback = rt::guard(&raw mut callback);
        CompilationStateImpl::AddCallback(
            local_Impl_CompilationState_ptr_24dd7(this),
            unique_ptr_CompilationEventCallback::new(&raw mut callback),
        );
    }

    pub unsafe fn TierUpAllFunctions(this: *mut Self) {
        CompilationStateImpl::TierUpAllFunctions(local_Impl_CompilationState_ptr_24dd7(this));
    }

    /// By default, only one top-tier compilation task will be executed for each
    /// function. These functions allow resetting that counter, to be used when
    /// optimized code is intentionally thrown away and should be re-created.
    pub unsafe fn AllowAnotherTopTierJob(this: *mut Self, func_index: u32) {
        CompilationStateImpl::AllowAnotherTopTierJob(local_Impl_CompilationState_ptr_24dd7(this), func_index);
    }

    pub unsafe fn AllowAnotherTopTierJobForAllFunctions(this: *mut Self) {
        CompilationStateImpl::AllowAnotherTopTierJobForAllFunctions(local_Impl_CompilationState_ptr_24dd7(this));
    }

    pub unsafe fn InitializeAfterDeserialization(
        this: *mut Self,
        lazy_functions: base_Vector_d161b<i32>,
        eager_functions: base_Vector_d161b<i32>,
    ) {
        CompilationStateImpl::InitializeCompilationProgressAfterDeserialization(
            local_Impl_CompilationState_ptr_24dd7(this),
            lazy_functions,
            eager_functions,
        );
    }

    pub unsafe fn failed(this: *const Self) -> bool {
        CompilationStateImpl::failed(local_Impl_CompilationState_ptr_0be39(this))
    }

    pub unsafe fn set_compilation_id(this: *mut Self, compilation_id: i32) {
        CompilationStateImpl::set_compilation_id(local_Impl_CompilationState_ptr_24dd7(this), compilation_id);
    }

    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        CompilationStateImpl::EstimateCurrentMemoryConsumption(local_Impl_CompilationState_ptr_0be39(this))
    }

    pub unsafe fn PublishCode(
        ret: *mut vector_WasmCode_ptr,
        this: *mut Self,
        unpublished_code: base_Vector_02473<UnpublishedWasmCode>,
    ) {
        CompilationStateImpl::PublishCode(ret, local_Impl_CompilationState_ptr_24dd7(this), unpublished_code);
    }

    /// The CompilationState keeps a {std::weak_ptr} back to the {NativeModule}
    /// such that it can keep it alive (by regaining a {std::shared_ptr}) in
    /// certain scopes.
    pub unsafe fn New(
        native_module: *const shared_ptr<NativeModule, *mut NativeModule>,
        detected_features: WasmDetectedFeatures,
    ) -> unique_ptr_CompilationState {
        let p_1 = rt::operator_new(size_of::<CompilationStateImpl>()) as *mut CompilationStateImpl;
        CompilationStateImpl::ctor(p_1, native_module, detected_features);
        unique_ptr_CompilationState::new_165(p_1 as *mut Self)
    }

    pub unsafe fn detected_features(this: *const Self) -> WasmDetectedFeatures {
        CompilationStateImpl::detected_features(local_Impl_CompilationState_ptr_0be39(this))
    }

    /// Update the set of detected features. Returns any features that were not
    /// detected previously.
    pub unsafe fn UpdateDetectedFeatures(
        this: *mut Self,
        detected_features: WasmDetectedFeatures,
    ) -> WasmDetectedFeatures {
        CompilationStateImpl::UpdateDetectedFeatures(local_Impl_CompilationState_ptr_24dd7(this), detected_features)
    }
}

// End of PIMPL implementation of {CompilationState}.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionTierPair {
    pub blocking_tier: ExecutionTier,
    pub nonblocking_tier: ExecutionTier,
}

/// Pass the debug state as a separate parameter to avoid data races: the debug
/// state may change between its use here and its use at the call site. To have
/// a consistent view on the debug state, the caller reads the debug state once
/// and then passes it to this function.
pub unsafe fn GetDefaultTiersPerModule(
    native_module: *mut NativeModule,
    is_in_debug_state: DebugState,
    lazy_module: bool,
) -> ExecutionTierPair {
    if lazy_module {
        return ExecutionTierPair { blocking_tier: execution_tier::kNone, nonblocking_tier: execution_tier::kNone };
    }
    if is_in_debug_state {
        return ExecutionTierPair {
            blocking_tier: execution_tier::kLiftoff,
            nonblocking_tier: execution_tier::kLiftoff,
        };
    }
    let blocking_tier: ExecutionTier =
        if (*v8_flags.p()).liftoff.to_bool() { execution_tier::kLiftoff } else { execution_tier::kTurbofan };
    let eager_tier_up = !(*v8_flags.p()).wasm_dynamic_tiering.to_bool() && (*v8_flags.p()).wasm_tier_up.to_bool();
    let nonblocking_tier: ExecutionTier = if eager_tier_up { execution_tier::kTurbofan } else { blocking_tier };
    ExecutionTierPair { blocking_tier, nonblocking_tier }
}

pub unsafe fn GetLazyCompilationTiers(
    native_module: *mut NativeModule,
    func_index: u32,
    is_in_debug_state: DebugState,
) -> ExecutionTierPair {
    // For lazy compilation, get the tiers we would use if lazy compilation is
    // disabled.
    let kNotLazy = false;
    let mut tiers = GetDefaultTiersPerModule(native_module, is_in_debug_state, kNotLazy);
    // If we are in debug mode, we ignore the tier-up filter.
    if is_in_debug_state {
        return tiers;
    }
    if NativeModule::enabled_features(native_module).has_compilation_hints() {
        let mut priority = WasmModule::GetCompilationPriority(NativeModule::module(native_module), func_index);
        if priority.__Cr_to_bool_const_b2e93() {
            if (*__Cr_optional_15d95::<CompilationPriority>::__Cr_op_arrow_020a9(&raw mut priority))
                .optimization_priority
                == kOptimizationPriorityExecutedOnceSentinel
            {
                // In this case, the function is only executed once. We do not want to
                // tier it up to Turbofan.
                tiers.nonblocking_tier = execution_tier::kNone;
            }
        }
    }
    if (*v8_flags.p()).wasm_tier_up_filter.to_i32() >= 0
        && func_index != (*v8_flags.p()).wasm_tier_up_filter.to_i32() as u32
        && tiers.nonblocking_tier != execution_tier::kNone
    {
        tiers.nonblocking_tier = tiers.blocking_tier;
    }
    // Correct nonblocking tier if necessary.
    if tiers.blocking_tier > tiers.nonblocking_tier {
        tiers.nonblocking_tier = tiers.blocking_tier;
    }
    tiers
}

/// The {CompilationUnitBuilder} builds compilation units and stores them in an
/// internal buffer. The buffer is moved into the working queue of the
/// {CompilationStateImpl} when {Commit} is called.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationUnitBuilder {
    pub native_module_: *mut NativeModule,
    pub blocking_liftoff_units_: vector_WasmCompilationUnit,
    pub nonblocking_units_: vector_WasmCompilationUnit,
}

impl rt::Destroy for CompilationUnitBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationUnitBuilder) { CompilationUnitBuilder::dtor(this) }
}

impl CompilationUnitBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_WasmCompilationUnit::__Cr_dtor_6810b(&raw mut (*this).nonblocking_units_);
        vector_WasmCompilationUnit::__Cr_dtor_6810b(&raw mut (*this).blocking_liftoff_units_);
    }

    #[inline]
    pub unsafe fn new(native_module: *mut NativeModule) -> Self {
        Self {
            native_module_: native_module,
            blocking_liftoff_units_: vector_WasmCompilationUnit::new(),
            nonblocking_units_: vector_WasmCompilationUnit::new(),
        }
    }

    #[inline]
    pub unsafe fn AddBlockingLiftoffUnit(
        this: *mut Self,
        func_index: i32,
        tier: ExecutionTier,
        validation: StrongAlias<ValidationFlagTag, bool>,
    ) {
        vector_WasmCompilationUnit::emplace_back_i32_ref_7ba1(
            &raw mut (*this).blocking_liftoff_units_,
            func_index,
            tier,
            kNotForDebugging,
            validation,
        );
    }

    #[inline]
    pub unsafe fn AddNonblockingUnit(
        this: *mut Self,
        func_index: i32,
        tier: ExecutionTier,
        validation: StrongAlias<ValidationFlagTag, bool>,
    ) {
        vector_WasmCompilationUnit::emplace_back_i32_ref_7ba1(
            &raw mut (*this).nonblocking_units_,
            func_index,
            tier,
            kNotForDebugging,
            validation,
        );
    }

    #[inline]
    pub unsafe fn Commit(this: *mut Self) {
        if vector_WasmCompilationUnit::empty(&raw const (*this).blocking_liftoff_units_)
            && vector_WasmCompilationUnit::empty(&raw const (*this).nonblocking_units_)
        {
            return;
        }
        CompilationStateImpl::CommitCompilationUnits(
            Self::compilation_state(this),
            base_VectorOf_T_256_c0fd9::<WasmCompilationUnit>(&raw mut (*this).blocking_liftoff_units_),
            base_VectorOf_T_256_c0fd9::<WasmCompilationUnit>(&raw mut (*this).nonblocking_units_),
        );
        Self::Clear(this);
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        vector_WasmCompilationUnit::__Cr_clear_b473f(&raw mut (*this).blocking_liftoff_units_);
        vector_WasmCompilationUnit::__Cr_clear_b473f(&raw mut (*this).nonblocking_units_);
    }

    #[inline]
    pub unsafe fn compilation_state(this: *const Self) -> *mut CompilationStateImpl {
        local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state((*this).native_module_))
    }
}

pub unsafe fn ValidateSingleFunction(
    ret: *mut Result_<*mut rt::c_void>,
    zone: *mut Zone,
    module: *const WasmModule,
    func_index: i32,
    code: base_Vector_d161b<u8>,
    enabled_features: WasmEnabledFeatures,
    detected_features: *mut WasmDetectedFeatures,
) {
    let func = vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize);
    let body = FunctionBody::new((*func).sig, (*func).code.offset(), code.begin(), code.end());
    ValidateFunctionBody(ret, zone, enabled_features, module, detected_features, &raw const body);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileLazyTimingScope {
    pub counters_: *mut Counters,
    pub timer_: ElapsedTimer,
}

impl CompileLazyTimingScope {
    #[inline]
    pub unsafe fn new(counters: *mut Counters) -> Self {
        let mut this = Self { counters_: counters, timer_: ElapsedTimer::new() };
        ElapsedTimer::Start(&raw mut this.timer_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let elapsed = ElapsedTimer::Elapsed(&raw const (*this).timer_);
        TimedHistogram::AddTimedSample(Counters::wasm_lazy_compile_time((*this).counters_), elapsed);
    }
}

/// Triggered by the WasmCompileLazy builtin.
pub unsafe fn CompileLazy(isolate: *mut Isolate, native_module: *mut NativeModule, func_index: i32) {
    let mut counters = Isolate::counters(isolate);
    // Put the timer scope around everything, including the {CodeSpaceWriteScope}
    // and its destruction, to measure complete overhead (apart from the runtime
    // function itself, which has constant overhead).
    let mut lazy_compile_time_scope =
        __Cr_optional_695cf::<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0>::__Cr_new_5e35f();
    let _lazy_compile_time_scope = rt::guard(&raw mut lazy_compile_time_scope);
    if TimeTicks::IsHighResolution() {
        __Cr_optional_695cf::<CompileLazyTimingScope, __optional_move_base_CompileLazyTimingScope_0>::emplace_Counters_ptr_ref_0(&raw mut lazy_compile_time_scope, &raw mut counters);
    }
    if FlagValues::trace_wasm_lazy_compilation.to_bool() {
        PrintF(c"Compiling wasm-function#%d.\n".as_ptr(), rt::va!(func_index));
    }
    let compilation_state = local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(native_module));
    let is_in_debug_state = NativeModule::IsInDebugState(native_module);
    let tiers = GetLazyCompilationTiers(native_module, func_index as u32, is_in_debug_state);
    let mut blocking_unit = WasmCompilationUnit::new(
        func_index,
        tiers.blocking_tier,
        if is_in_debug_state { kForDebugging } else { kNotForDebugging },
        kAlreadyValidated,
    );
    let mut env = CompilationEnv::ForModule(native_module);
    let _env = rt::guard(&raw mut env);
    let mut detected_features = WasmDetectedFeatures::new();
    rt::local!(result, WasmCompilationResult);
    WasmCompilationUnit::ExecuteCompilation(
        result,
        &raw mut blocking_unit,
        &raw mut env,
        rt::scoped(CompilationStateImpl::GetWireBytesStorage(compilation_state)).0.get(),
        NativeModule::counter_updates(native_module),
        &raw mut detected_features,
    );
    let _result = rt::guard(result);
    CompilationStateImpl::OnDetectedFeatures(compilation_state, detected_features);
    // The module was fully validated before starting its execution, so lazy
    // compilation cannot fail.
    rt::check!(WasmCompilationResult::succeeded(result), V8_Fatal, c"result.succeeded()");
    rt::local!(code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(code_ref_scope);
    let _code_ref_scope = rt::guard(code_ref_scope);
    let mut code = NativeModule::PublishCode(native_module, NativeModule::AddCompiledCode(native_module, result));
    if code.is_null() {
        // Publishing only fails when well-known import assumptions in TurboFan code
        // were invalidated concurrently. Simply return; jumping to the jump table
        // slot will retry lazy compilation (unless another thread compiled the
        // function in the meantime).
        return;
    }
    if NativeModule::log_code(native_module) {
        WasmEngine::LogCode(GetWasmEngine(), base_VectorOf_T_usize_249_a1b3f::<*mut WasmCode>(&raw mut code, 1));
        // Log the code immediately in the current isolate.
        WasmEngine::LogOutstandingCodesForIsolate(GetWasmEngine(), isolate);
    }
    StatsCounter::Increment(Counters::wasm_lazily_compiled_functions(counters), 1);
    if (*v8_flags.p()).wasm_lazy_compilation.to_bool() && tiers.blocking_tier < tiers.nonblocking_tier {
        let nonblocking_unit =
            WasmCompilationUnit::new(func_index, tiers.nonblocking_tier, kNotForDebugging, kAlreadyValidated);
        CompilationStateImpl::CommitNonblockingCompilationUnit(compilation_state, nonblocking_unit);
    }
}

pub unsafe fn IsCrossInstanceCall(obj: Tagged_Object, isolate: *mut Isolate) -> bool {
    obj.base.op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_cross_instance_call_symbol().base.base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMaker {
    pub isolate_: *mut Isolate,
    pub instance_data_: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    pub result_: UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>,
    pub seen_calls_: i32,
    pub num_imported_functions_: i32,
    pub func_index_: i32,
    pub cache_usage_: i32,
    pub targets_cache_: __Cr_array_b7f31<i32, 4>,
    pub counts_cache_: __Cr_array_b7f31<i32, 4>,
    pub has_non_inlineable_targets_: bool,
    /// If we add more call targets than kMaxPolymorphism while processing the
    /// feedback, treat it as megamorphic.
    pub is_megamorphic_: bool,
}

impl rt::Destroy for FeedbackMaker {
    #[inline(always)]
    unsafe fn destroy(this: *mut FeedbackMaker) { FeedbackMaker::dtor(this) }
}

impl FeedbackMaker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_dtor_aa88d(&raw mut (*this).result_);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        trusted_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        func_index: i32,
        num_calls: i32,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            instance_data_: trusted_instance_data,
            result_: rt::room!(UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>),
            seen_calls_: 0,
            num_imported_functions_: 0,
            func_index_: 0,
            cache_usage_: 0,
            targets_cache_: rt::room!(__Cr_array_b7f31<i32, 4>),
            counts_cache_: rt::room!(__Cr_array_b7f31<i32, 4>),
            has_non_inlineable_targets_: false,
            is_megamorphic_: false,
        };
        UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_NewForOverwrite_usize_f29bb(
            &raw mut this.result_,
            num_calls as usize,
        );
        this.seen_calls_ = 0;
        this.num_imported_functions_ =
            (*WasmTrustedInstanceData::module(trusted_instance_data.op_arrow())).num_imported_functions as i32;
        this.func_index_ = func_index;
        this.cache_usage_ = 0;
        this.has_non_inlineable_targets_ = false;
        this.is_megamorphic_ = false;
        this
    }

    #[inline]
    pub unsafe fn AddCallRefCandidate(
        this: *mut Self,
        funcref: internal_Tagged_c3d49<WasmFuncRef, Tagged_HeapObject>,
        count: i32,
    ) {
        let internal_function =
            WasmFuncRef::internal(funcref.op_arrow(), IsolateForSandbox::new_Isolate((*this).isolate_));
        // Discard cross-instance calls, as we can only inline same-instance code.
        if WasmInternalFunction::implicit_arg(internal_function.op_arrow())
            .base
            .base
            .op_ne::<1>((*this).instance_data_.base.base)
        {
            (*this).has_non_inlineable_targets_ = true;
            return;
        }
        // Discard imports for now.
        if WasmInternalFunction::function_index(internal_function.op_arrow()) < (*this).num_imported_functions_ {
            (*this).has_non_inlineable_targets_ = true;
            return;
        }
        Self::AddCall(this, WasmInternalFunction::function_index(internal_function.op_arrow()), count);
    }

    #[inline]
    pub unsafe fn AddCallIndirectCandidate(this: *mut Self, target_truncated_obj: Tagged_Object, count: i32) {
        // Discard cross-instance calls, as we can only inline same-instance code.
        if IsCrossInstanceCall(target_truncated_obj, (*this).isolate_) {
            (*this).has_non_inlineable_targets_ = true;
            return;
        }
        let target_truncated_smi = Cast_Smi_Object_Tagged(target_truncated_obj, SourceLocation::CurrentIfDebug());
        // We need to map a truncated call target back to a function index.
        // Generally there may be multiple jump tables if code spaces are far apart
        // (to ensure that direct calls can always use a near call to the closest
        // jump table).
        // However, here we are always handling call targets that are originally
        // from the `WasmDispatchTable`, whose entries are always targets pointing
        // into the main jump table, so we only need to check against that.

        // Feedback data is untrusted. An invalid handle could lead to an OOB read
        // from the `WasmCodePointerTable`, which either crashes or returns some
        // garbage. Only look up the target address in the current NativeModule: a
        // target from a foreign module is not an inline candidate, and looking it
        // up across all modules via `WasmCodeManager::LookupCode` could race with
        // concurrent teardown of that foreign module.
        // The CHECK here is mostly just there to silence a false positive report
        // by the sandbox crash filter about an OOB read.
        let untrusted_code_pointer = target_truncated_smi.value() as u32;
        let _cmp = CmpLTImpl_u32_u32(untrusted_code_pointer, WasmCodePointer::kIndexSpaceSize);
        rt::check!(_cmp, V8_Fatal, c"untrusted_code_pointer < WasmCodePointer::kIndexSpaceSize");
        let handle = WasmCodePointer::new_u32(untrusted_code_pointer);
        let entry =
            WasmCodePointerTable::GetEntrypointWithoutSignatureCheck(GetProcessWideWasmCodePointerTable(), handle);
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        let code =
            NativeModule::Lookup(WasmTrustedInstanceData::native_module((*this).instance_data_.op_arrow()), entry);
        if code.is_null() || WasmCode::IsAnonymous(code) {
            // Was not in the main table (e.g., because it's an imported function).
            (*this).has_non_inlineable_targets_ = true;
            return;
        }
        let func_idx = WasmCode::index(code) as u32;
        Self::AddCall(this, func_idx as i32, count);
    }

    #[inline]
    pub unsafe fn AddCall(this: *mut Self, target: i32, count: i32) {
        // If we add too many calls, treat it as megamorphic.
        if (*this).cache_usage_ as usize == (*this).targets_cache_.__Cr_size_const_2ee19() || (*this).is_megamorphic_ {
            (*this).is_megamorphic_ = true;
            return;
        }
        // Keep the cache sorted (using insertion-sort), highest count first.
        let mut insertion_index: i32 = 0;
        while insertion_index < (*this).cache_usage_
            && *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).counts_cache_, insertion_index as usize) >= count
        {
            insertion_index = insertion_index.wrapping_add(1);
        }
        let mut shifted_index = (*this).cache_usage_.wrapping_sub(1);
        while shifted_index >= insertion_index {
            *__Cr_array_b7f31::<i32, 4>::op_index(
                &raw mut (*this).targets_cache_,
                shifted_index.wrapping_add(1) as usize,
            ) = *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).targets_cache_, shifted_index as usize);
            *__Cr_array_b7f31::<i32, 4>::op_index(
                &raw mut (*this).counts_cache_,
                shifted_index.wrapping_add(1) as usize,
            ) = *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).counts_cache_, shifted_index as usize);
            shifted_index = shifted_index.wrapping_sub(1);
        }
        *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).targets_cache_, insertion_index as usize) = target;
        *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).counts_cache_, insertion_index as usize) = count;
        (*this).cache_usage_ = (*this).cache_usage_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn HasTargetCached(this: *mut Self, target: i32) -> bool {
        let end = __Cr_array_b7f31::<i32, 4>::begin(&raw mut (*this).targets_cache_)
            .__Cr_op_add_isize_const_972f5((*this).cache_usage_ as isize);
        !__Cr_op_eq_T_T_bc68b::<i32>(
            find___wrap_iter_i32_ptr_i32(
                __Cr_array_b7f31::<i32, 4>::begin(&raw mut (*this).targets_cache_),
                end,
                target,
            ),
            end,
        )
    }

    #[inline]
    pub unsafe fn AddResult(this: *mut Self, feedback: *mut CallSiteFeedback) {
        CallSiteFeedback::wasm_op_assign_CallSiteFeedback_ref_9257e(
            UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_index_usize_const_a2667(
                &raw const (*this).result_,
                (*this).seen_calls_ as usize,
            ),
            feedback,
        );
        (*this).seen_calls_ = (*this).seen_calls_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn FinalizeCall(this: *mut Self) {
        if (*this).is_megamorphic_ {
            if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                PrintF(
                    c"[function %d: call #%d: megamorphic]\n".as_ptr(),
                    rt::va!((*this).func_index_, (*this).seen_calls_),
                );
            }
            {
                rt::temp!(t_1, CallSiteFeedback);
                CallSiteFeedback::CreateMegamorphic(t_1.p());
                Self::AddResult(this, t_1.live());
            }
        } else if (*this).cache_usage_ == 0 {
            Self::AddResult(this, &mut rt::scoped(CallSiteFeedback::new()).0);
        } else if (*this).cache_usage_ == 1 {
            if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                PrintF(
                    c"[function %d: call #%d inlineable (monomorphic)]\n".as_ptr(),
                    rt::va!((*this).func_index_, (*this).seen_calls_),
                );
            }
            Self::AddResult(
                this,
                &mut rt::scoped(CallSiteFeedback::new_i32(
                    *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).targets_cache_, 0),
                    *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).counts_cache_, 0),
                ))
                .0,
            );
        } else {
            if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                PrintF(
                    c"[function %d: call #%d inlineable (polymorphic %d)]\n".as_ptr(),
                    rt::va!((*this).func_index_, (*this).seen_calls_, (*this).cache_usage_),
                );
            }
            let polymorphic =
                rt::operator_new(rt::array_size::<CallSiteFeedback_PolymorphicCase>((*this).cache_usage_ as usize, 0))
                    as *mut CallSiteFeedback_PolymorphicCase;
            let mut i: i32 = 0;
            while i < (*this).cache_usage_ {
                (*polymorphic.offset(i as isize)).function_index =
                    *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).targets_cache_, i as usize);
                (*polymorphic.offset(i as isize)).absolute_call_frequency =
                    *__Cr_array_b7f31::<i32, 4>::op_index(&raw mut (*this).counts_cache_, i as usize);
                i = i.wrapping_add(1);
            }
            Self::AddResult(
                this,
                &mut rt::scoped(CallSiteFeedback::new_PolymorphicCase_ptr(polymorphic, (*this).cache_usage_)).0,
            );
        }
        CallSiteFeedback::set_has_non_inlineable_targets(
            UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_index_usize_const_a2667(
                &raw const (*this).result_,
                (*this).seen_calls_.wrapping_sub(1) as usize,
            ),
            (*this).has_non_inlineable_targets_,
        );
        // TODO(mliedtke): Have a better representation that merges these properties
        // into one object.
        (*this).has_non_inlineable_targets_ = false;
        (*this).is_megamorphic_ = false;
        (*this).cache_usage_ = 0;
    }

    #[inline]
    pub unsafe fn set_has_non_inlineable_targets(this: *mut Self) { (*this).has_non_inlineable_targets_ = true; }

    #[inline]
    pub unsafe fn set_megamorphic(this: *mut Self) { (*this).is_megamorphic_ = true; }

    /// {GetResult} can only be called on a r-value reference to make it more
    /// obvious at call sites that {this} should not be used after this operation.
    #[inline]
    pub unsafe fn GetResult(ret: *mut UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>, this: *mut Self) {
        UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::ctor_CallSiteFeedback(ret, &raw mut (*this).result_);
    }
}

impl TransitiveTypeFeedbackProcessor {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        trusted_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    ) {
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        (*this).isolate_ = isolate;
        (*this).instance_data_ = trusted_instance_data;
        (*this).module_ = WasmTrustedInstanceData::module(trusted_instance_data.op_arrow());
        (*this).mutex_guard =
            LockGuard::<Mutex>::new(&raw mut (*((*this).module_ as *mut WasmModule)).type_feedback.mutex);
        (*this).feedback_for_function_ =
            &raw mut (*((*this).module_ as *mut WasmModule)).type_feedback.feedback_for_function;
        set_i32::ctor(&raw mut (*this).queue_);
    }

    pub unsafe fn ProcessAll(
        isolate: *mut Isolate,
        trusted_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    ) {
        rt::local!(ttfp, Self);
        Self::ctor(ttfp, isolate, trusted_instance_data);
        let _ttfp = rt::guard(ttfp);
        let module = NativeModule::module(WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow()));
        let mut func_index = (*module).num_imported_functions as i32;
        while func_index < vector_WasmFunction::size(&raw const (*module).functions) as i32 {
            set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut (*ttfp).queue_, &raw const func_index);
            func_index = func_index.wrapping_add(1);
        }
        Self::ProcessQueue(ttfp);
    }

    pub unsafe fn ProcessFunction(this: *mut Self, func_index: i32) {
        let which_vector = declared_function_index((*this).module_, func_index);
        let maybe_feedback = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            WasmTrustedInstanceData::feedback_vectors((*this).instance_data_.op_arrow()).op_arrow()
                as *const TaggedArrayBase_FixedArray_Object,
            which_vector as u32,
        );
        if !IsFixedArray(maybe_feedback) {
            return;
        }
        let feedback = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            maybe_feedback,
            SourceLocation::CurrentIfDebug(),
        );
        let call_targets = base_Vector_02473::<u32>::new_T_59(UniqueArray::<u32, *mut u32>::base_as_span_const_05b4d(
            &raw const (*unordered_map_u32_FunctionTypeFeedback::__Cr_op_index_u32_ref_776f5(
                &raw mut (*((*this).module_ as *mut WasmModule)).type_feedback.feedback_for_function,
                &mut (func_index as u32),
            ))
            .call_targets,
        ));
        // For each entry in {call_targets}, there are two {Object} slots in the
        // {feedback} vector:
        // +--------------------------+-----------------------------+----------------+
        // |        Call Type         |      Feedback: Entry 1      |    Entry 2     |
        // +-------------------------+------------------------------+----------------+
        // | direct                   | Smi(count)                  | Smi(0), unused |
        // +--------------------------+-----------------------------+----------------+
        // | ref, uninitialized       | Smi(0)                      | Smi(0)         |
        // | ref, monomorphic         | WasmFuncRef(target)         | Smi(count>0)   |
        // | ref, polymorphic         | FixedArray                  | Undefined      |
        // | ref, megamorphic         | MegamorphicSymbol           | Undefined      |
        // +--------------------------+-----------------------------+----------------+
        // | indirect, uninitialized  | Smi(0)                      | Smi(0)         |
        // | indirect, monomorphic    | Smi(truncated_target)       | Smi(count>0)   |
        // | indirect, wrong instance | WasmCrossInstanceCallSymbol | Smi(count>0)   |
        // | indirect, polymorphic    | FixedArray                  | Undefined      |
        // | indirect, megamorphic    | MegamorphicSymbol           | Undefined      |
        // +--------------------------+-----------------------------+----------------+
        // The FixedArray entries for the polymorphic cases look like the monomorphic
        // entries in the feedback vector itself, i.e., they can a (truncated) target,
        // or the wrong instance sentinel (for cross-instance call_indirect).
        // See {UpdateCallRefOrIndirectIC} in {wasm.tq} for how this is written.
        // Since this is combining untrusted data ({feedback} vector on the JS heap)
        // with trusted data ({call_targets}), make sure to avoid an OOB access.
        let checked_feedback_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut FixedArrayBase::ulength(feedback.op_arrow() as *const FixedArrayBase),
        );
        // The first slot is reserved for total invocation count.
        let _cmp = CmpEQImpl_usize(
            checked_feedback_length,
            call_targets
                .size()
                .wrapping_mul(FeedbackConstants::kSlotsPerInstruction as usize)
                .wrapping_add(FeedbackConstants::kHeaderSlots as usize),
        );
        rt::check!(_cmp, V8_Fatal, c"checked_feedback_length == call_targets.size() * FeedbackConstants::kSlotsPerInstruction + FeedbackConstants::kHeaderSlots");
        let mut fm = FeedbackMaker::new(
            (*this).isolate_,
            (*this).instance_data_,
            func_index,
            (checked_feedback_length.wrapping_sub(FeedbackConstants::kHeaderSlots as u32)
                / FeedbackConstants::kSlotsPerInstruction as u32) as i32,
        );
        let _fm = rt::guard(&raw mut fm);
        let mut i = FeedbackConstants::kHeaderSlots as u32;
        while i < checked_feedback_length {
            let sentinel_or_target = *call_targets.op_index(
                (i.wrapping_sub(FeedbackConstants::kHeaderSlots as u32)
                    / FeedbackConstants::kSlotsPerInstruction as u32) as usize,
            );
            let first_slot = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                feedback.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            );
            let second_slot = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                feedback.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i.wrapping_add(1),
            );
            if sentinel_or_target != FunctionTypeFeedback::kCallRef
                && sentinel_or_target != FunctionTypeFeedback::kCallIndirect
            {
                // Direct call counts.
                let count = Smi::ToInt(first_slot);
                // TODO(dlehmann): Currently, TurboFan assumes that we add feedback even
                // if the call count is zero. Once TurboFan is gone, revisit if we can
                // avoid this (similar to how we do for call_ref/call_indirect today).
                FeedbackMaker::AddCall(&raw mut fm, sentinel_or_target as i32, count);
            } else if IsSmi_Tagged_Object(second_slot) && Smi::ToInt(second_slot) == 0 {
                // Uninitialized call_ref or call_indirect.
                if (*v8_flags.p()).trace_wasm_inlining.to_bool() {
                    PrintF(
                        c"[function %d: call #%d: uninitialized]\n".as_ptr(),
                        rt::va!(
                            func_index,
                            i.wrapping_sub(FeedbackConstants::kHeaderSlots as u32)
                                / FeedbackConstants::kSlotsPerInstruction as u32
                        ),
                    );
                }
            } else if IsWasmFuncRef(first_slot) {
                // Monomorphic call_ref.
                let count = Smi::ToInt(second_slot);
                FeedbackMaker::AddCallRefCandidate(
                    &raw mut fm,
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                        first_slot,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    count,
                );
            } else if IsSmi_Tagged_Object(first_slot) || IsCrossInstanceCall(first_slot, (*this).isolate_) {
                // Monomorphic call_indirect.
                let count = Smi::ToInt(second_slot);
                FeedbackMaker::AddCallIndirectCandidate(&raw mut fm, first_slot, count);
            } else if IsFixedArray(first_slot) {
                // Polymorphic call_ref or call_indirect.
                let polymorphic = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                    first_slot,
                    SourceLocation::CurrentIfDebug(),
                );
                let checked_polymorphic_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut FixedArrayBase::ulength(polymorphic.op_arrow() as *const FixedArrayBase),
                );
                let _cmp = CmpLEImpl_u32_i32(
                    checked_polymorphic_length,
                    FeedbackConstants::kSlotsPerInstruction * kMaxPolymorphism,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"checked_polymorphic_length <= FeedbackConstants::kSlotsPerInstruction * kMaxPolymorphism"
                );
                if sentinel_or_target == FunctionTypeFeedback::kCallRef {
                    let mut j: u32 = 0;
                    while j < checked_polymorphic_length {
                        let target = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                polymorphic.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                j,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        );
                        let count = Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            polymorphic.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            j.wrapping_add(1),
                        ));
                        FeedbackMaker::AddCallRefCandidate(&raw mut fm, target, count);
                        j = j.wrapping_add(FeedbackConstants::kSlotsPerInstruction as u32);
                    }
                } else {
                    let mut j: u32 = 0;
                    while j < checked_polymorphic_length {
                        let target = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            polymorphic.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            j,
                        );
                        let count = Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            polymorphic.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            j.wrapping_add(1),
                        ));
                        FeedbackMaker::AddCallIndirectCandidate(&raw mut fm, target, count);
                        j = j.wrapping_add(FeedbackConstants::kSlotsPerInstruction as u32);
                    }
                }
            } else if first_slot
                .base
                .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).megamorphic_symbol().base.base.base)
            {
                FeedbackMaker::set_megamorphic(&raw mut fm);
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            if (*v8_flags.p()).wasm_deopt.to_bool()
                && first_slot
                    .base
                    .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).megamorphic_symbol().base.base.base)
            {
                // If we already had feedback for this call, also add the already existing
                // feedback to prevent deopt loops where two different instantiations
                // (which have their own on-heap feedback vector) to "flip-flop" between
                // their inlining decisions potentially causing deopt loops.
                let existing = &raw const (*unordered_map_u32_FunctionTypeFeedback::__Cr_op_index_u32_ref_776f5(
                    (*this).feedback_for_function_,
                    &mut (func_index as u32),
                ))
                .feedback_vector;
                let feedback_index = (i.wrapping_sub(FeedbackConstants::kHeaderSlots as u32)
                    / FeedbackConstants::kSlotsPerInstruction as u32) as usize;
                if feedback_index < UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::size(existing) {
                    let old_feedback =
                        UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_index_usize_const_a2667(
                            existing,
                            feedback_index,
                        ) as *const CallSiteFeedback;
                    if CallSiteFeedback::has_non_inlineable_targets(old_feedback) {
                        FeedbackMaker::set_has_non_inlineable_targets(&raw mut fm);
                    }
                    if CallSiteFeedback::is_megamorphic(old_feedback) {
                        FeedbackMaker::set_megamorphic(&raw mut fm);
                    }
                    let mut j: i32 = 0;
                    while j < CallSiteFeedback::num_cases(old_feedback) {
                        let old_target_function_index = CallSiteFeedback::function_index(old_feedback, j);
                        // If the new feedback already contains the target, we do not touch
                        // the call count.
                        if !FeedbackMaker::HasTargetCached(&raw mut fm, old_target_function_index) {
                            FeedbackMaker::AddCall(
                                &raw mut fm,
                                old_target_function_index,
                                CallSiteFeedback::call_count(old_feedback, j),
                            );
                            // There shouldn't be any imported functions in there as they can't
                            // be inlined. If this DCHECK is invalidated,
                            // has_non_inlineable_targets_ would need to be updated here to
                            // reflect that.
                        }
                        j = j.wrapping_add(1);
                    }
                }
            }
            FeedbackMaker::FinalizeCall(&raw mut fm);
            i = i.wrapping_add(FeedbackConstants::kSlotsPerInstruction as u32);
        }
        let mut result = rt::room!(UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>);
        FeedbackMaker::GetResult(&raw mut result, &raw mut fm);
        let _result = rt::guard(&raw mut result);
        Self::EnqueueCallees(
            this,
            base_Vector_02473::<CallSiteFeedback>::new_T_59(
                UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_as_span_const_05b4d(&raw const result),
            ),
        );
        UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::base_op_assign_T_85_e5aff(
            &raw mut (*unordered_map_u32_FunctionTypeFeedback::__Cr_op_index_u32_ref_776f5(
                (*this).feedback_for_function_,
                &mut (func_index as u32),
            ))
            .feedback_vector,
            &raw mut result,
        );
        (*unordered_map_u32_FunctionTypeFeedback::__Cr_op_index_u32_ref_776f5(
            (*this).feedback_for_function_,
            &mut (func_index as u32),
        ))
        .num_invocations = Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                feedback.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value();
    }
}

pub unsafe fn TriggerTierUp(
    isolate: *mut Isolate,
    trusted_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    func_index: i32,
) {
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow());
    let compilation_state = local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(native_module));
    let tiering_unit =
        WasmCompilationUnit::new(func_index, execution_tier::kTurbofan, kNotForDebugging, kAlreadyValidated);
    let module = NativeModule::module(native_module);
    let priority: i32 = {
        let _mutex_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
        let array_index = declared_function_index(module, func_index);
        __atomic_base_ForceState_0::store(
            &raw mut (*WasmTrustedInstanceData::tiering_budget_array(trusted_instance_data.op_arrow())
                .offset(array_index as isize))
            .base
            .base,
            (*v8_flags.p()).wasm_tiering_budget.to_i32() as u32,
            memory_order_relaxed,
        );
        let stored_priority = &raw mut (*unordered_map_u32_FunctionTypeFeedback::__Cr_op_index_u32_ref_776f5(
            &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function,
            &mut (func_index as u32),
        ))
        .tierup_priority;
        if *stored_priority < kMaxInt {
            *stored_priority = (*stored_priority).wrapping_add(1);
        }
        *stored_priority
    };
    // Only create a compilation unit if this is the first time we detect this
    // function as hot (priority == 1), or if the priority increased
    // significantly. The latter is assumed to be the case if the priority
    // increased at least to four, and is a power of two.
    if priority == 2 || !IsPowerOfTwo_i32(priority) {
        return;
    }
    // Before adding the tier-up unit or increasing priority, process type
    // feedback for best code generation.
    if (*v8_flags.p()).wasm_inlining.to_bool() {
        // TODO(jkummerow): we could have collisions here if different instances
        // of the same module have collected different feedback. If that ever
        // becomes a problem, figure out a solution.
        TransitiveTypeFeedbackProcessor::Process(isolate, trusted_instance_data, func_index);
    }
    CompilationStateImpl::AddNonblockingPriorityCompilationUnit(compilation_state, tiering_unit, priority as usize);
}

pub unsafe fn TierUpNowForTesting(
    isolate: *mut Isolate,
    trusted_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    func_index: i32,
) {
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow());
    if (*v8_flags.p()).wasm_inlining.to_bool() {
        TransitiveTypeFeedbackProcessor::Process(isolate, trusted_instance_data, func_index);
    }
    WasmEngine::CompileFunction(GetWasmEngine(), native_module, func_index as u32, execution_tier::kTurbofan);
    rt::check!(
        !CompilationState::failed(NativeModule::compilation_state(native_module)),
        V8_Fatal,
        c"!native_module->compilation_state()->failed()"
    );
}

pub unsafe fn TierUpAllForTesting(
    isolate: *mut Isolate,
    trusted_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
) {
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow());
    let mod_ = NativeModule::module(native_module);
    rt::local!(code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(code_ref_scope);
    let _code_ref_scope = rt::guard(code_ref_scope);
    let start = (*mod_).num_imported_functions;
    let end = start.wrapping_add((*mod_).num_declared_functions);
    for func_index in start..end {
        if !NativeModule::HasCodeWithTier(native_module, func_index, execution_tier::kTurbofan) {
            TierUpNowForTesting(isolate, trusted_instance_data, func_index as i32);
        }
    }
}

pub unsafe fn InitializeCompilationForTesting(native_module: *mut NativeModule) {
    CompilationStateImpl::InitializeCompilationProgress(
        local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(native_module)),
        std::ptr::null_mut::<ProfileInformation>(),
    );
}

/// Publish a set of detected features in a given isolate. If this is the initial
/// compilation, also the "kWasmModuleCompilation" use counter is incremented to
/// serve as a baseline for the other detected features.
pub unsafe fn PublishDetectedFeatures(
    detected_features: WasmDetectedFeatures,
    isolate: *mut Isolate,
    is_initial_compilation: bool,
) {
    // Check that every staging or shipping feature has a use counter as that is
    // the main point of tracking used features.
    rt::local!(use_counter_features, SmallVector_UseCounterFeature_26);
    SmallVector_UseCounterFeature_26::ctor::<{ SmallVector_UseCounterFeature_26::base_kInlineSize_0eba9 }>(
        use_counter_features,
    );
    let _use_counter_features = rt::guard(use_counter_features);
    if is_initial_compilation {
        // Always set the WasmModuleCompilation feature as a baseline for the other
        // features. Note that we also track instantiation, but the number of
        // compilations and instantiations are pretty unrelated.
        SmallVector_UseCounterFeature_26::push_back(
            use_counter_features,
            crate::include::v8_isolate::Isolate::kWasmModuleCompilation,
        );
    }
    for at_1 in rt::each_in(PublishDetectedFeatures_kUseCounters.p()) {
        let mut parts = *at_1;
        let wasm_feature = __Cr_get_T_610_8d36b::<WasmDetectedFeature, Isolate_UseCounterFeature>(&raw mut parts);
        let feature = __Cr_get_T_610_04e97::<WasmDetectedFeature, Isolate_UseCounterFeature>(&raw mut parts);
        if !detected_features.base.contains_WasmDetectedFeature(*wasm_feature) {
            continue;
        }
        SmallVector_UseCounterFeature_26::push_back(use_counter_features, *feature);
    }
    if SmallVector_UseCounterFeature_26::empty(use_counter_features) {
        return;
    }
    Isolate::CountUsage_Vector_const_UseCounterFeature(
        isolate,
        base_VectorOf_T_256_5c07f::<Isolate_UseCounterFeature, 26, 104>(use_counter_features)
            .to_Vector_const_UseCounterFeature_UseCounterFeature(),
    );
    // Help differential fuzzers avoid detecting known/intentional platform-
    // specific differences.
    if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
        if detected_features.has_relaxed_simd() {
            PrintF(c"Warning: This run cannot be compared across architectures.\n".as_ptr(), rt::va!());
        }
    }
}

pub static PublishDetectedFeatures_kUseCounters: rt::Const<[pair<i32, u32>; 25]> = rt::Const::new([
    pair::<i32, u32> {
        first: wasm_detected_feature::shared_memory,
        second: crate::include::v8_isolate::Isolate::kWasmSharedMemory,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::reftypes,
        second: crate::include::v8_isolate::Isolate::kWasmRefTypes,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::simd,
        second: crate::include::v8_isolate::Isolate::kWasmSimdOpcodes,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::threads,
        second: crate::include::v8_isolate::Isolate::kWasmThreadOpcodes,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::legacy_eh,
        second: crate::include::v8_isolate::Isolate::kWasmExceptionHandling,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::memory64,
        second: crate::include::v8_isolate::Isolate::kWasmMemory64,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::multi_memory,
        second: crate::include::v8_isolate::Isolate::kWasmMultiMemory,
    },
    pair::<i32, u32> { first: wasm_detected_feature::gc, second: crate::include::v8_isolate::Isolate::kWasmGC },
    pair::<i32, u32> {
        first: wasm_detected_feature::gc_allocation,
        second: crate::include::v8_isolate::Isolate::kWasmGCAllocation,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::imported_strings,
        second: crate::include::v8_isolate::Isolate::kWasmImportedStrings,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::imported_strings_utf8,
        second: crate::include::v8_isolate::Isolate::kWasmImportedStringsUtf8,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::return_call,
        second: crate::include::v8_isolate::Isolate::kWasmReturnCall,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::extended_const,
        second: crate::include::v8_isolate::Isolate::kWasmExtendedConst,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::relaxed_simd,
        second: crate::include::v8_isolate::Isolate::kWasmRelaxedSimd,
    },
    pair::<i32, u32> { first: wasm_detected_feature::exnref, second: crate::include::v8_isolate::Isolate::kWasmExnRef },
    pair::<i32, u32> {
        first: wasm_detected_feature::typed_funcref,
        second: crate::include::v8_isolate::Isolate::kWasmTypedFuncRef,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::jspi,
        second: crate::include::v8_isolate::Isolate::kWasmJavaScriptPromiseIntegration,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::branch_hinting,
        second: crate::include::v8_isolate::Isolate::kWasmBranchHinting,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::multi_value,
        second: crate::include::v8_isolate::Isolate::kWasmMultiValue,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::bulk_memory,
        second: crate::include::v8_isolate::Isolate::kWasmBulkMemory,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::mutable_globals,
        second: crate::include::v8_isolate::Isolate::kWasmMutableGlobals,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::non_trapping_float_to_int,
        second: crate::include::v8_isolate::Isolate::kWasmNonTrappingFloatToInt,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::sign_extension_ops,
        second: crate::include::v8_isolate::Isolate::kWasmSignExtensionOps,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::custom_descriptors,
        second: crate::include::v8_isolate::Isolate::kWasmCustomDescriptors,
    },
    pair::<i32, u32> {
        first: wasm_detected_feature::wide_arithmetic,
        second: crate::include::v8_isolate::Isolate::kWasmWideArithmetic,
    },
]);

/// Returns the start offset of a given import, for use in error messages.
/// The module_name payload is preceded by an i32v giving its length. That i32v
/// is preceded by another i32v, which is either a type index (specifying the
/// type of the previous import) or the imports count (in case of the first
/// import). So we scan backwards as long as we find non-last LEB bytes there.
pub unsafe fn ImportStartOffset(wire_bytes: base_Vector_d161b<u8>, module_name_start: u32) -> u32 {
    let mut offset = module_name_start.wrapping_sub(1); // Last byte of the string length.
    while offset > 0 && (*wire_bytes.op_index(offset.wrapping_sub(1) as usize) & 0x80) != 0 {
        offset = offset.wrapping_sub(1);
    }
    offset
}

/// Validates the signatures of recognized compile-time imports, and stores
/// them on the {module}'s {well_known_imports} list.
pub unsafe fn ValidateAndSetBuiltinImports(
    ret: *mut WasmError,
    module: *const WasmModule,
    wire_bytes: base_Vector_d161b<u8>,
    imports: *const CompileTimeImports,
    detected: *mut WasmDetectedFeatures,
) {
    if CompileTimeImports::empty(imports) {
        WasmError::ctor(ret);
        return;
    }
    let mut statuses = vector_JsType::new();
    let _statuses = rt::guard(&raw mut statuses);
    vector_JsType::__Cr_reserve_usize_4df19(&raw mut statuses, (*module).num_imported_functions as usize);
    let mut i: usize = 0;
    while i < vector_WasmImport::size(&raw const (*module).import_table) {
        'next: {
            let import = vector_WasmImport::op_index_const(&raw const (*module).import_table, i);
            // When magic string imports are requested, check that imports with the
            // string constant module name are globals of the right type.
            if CompileTimeImports::has_string_constants(
                imports,
                __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_dbea9(
                    wire_bytes.SubVector(
                        (*import).module_name.offset() as usize,
                        (*import).module_name.end_offset() as usize,
                    ),
                ),
            ) {
                if (*import).kind != kExternalGlobal
                    || !(*vector_WasmGlobal::op_index_const(&raw const (*module).globals, (*import).index as usize))
                        .type_
                        .base
                        .is_reference_to(generic_kind::kExtern)
                    || (*vector_WasmGlobal::op_index_const(&raw const (*module).globals, (*import).index as usize))
                        .mutability
                        != false
                {
                    rt::local!(name, TruncatedUserString);
                    TruncatedUserString::ctor_u8_ptr(
                        name,
                        wire_bytes.data().offset((*import).field_name.offset() as isize),
                        (*import).field_name.length() as usize,
                    );
                    WasmError::ctor_u32_i8_ptr(
                        ret,
                        ImportStartOffset(wire_bytes, (*import).module_name.offset()),
                        c"String constant import #%zu \"%.*s\" must be an immutable global subtyping externref"
                            .as_ptr(),
                        rt::va!(i, TruncatedUserString::length(name), TruncatedUserString::start(name)),
                    );
                    return;
                }
            }
            // Check compile-time imported functions.
            if (*import).kind != kExternalFunction && (*import).kind != kExternalExactFunction {
                break 'next;
            }
            let module_name = wire_bytes
                .SubVector((*import).module_name.offset() as usize, (*import).module_name.end_offset() as usize);
            let kMinInterestingLength: usize = 10;
            if module_name.size() < kMinInterestingLength
                || !module_name.SubVector(0, 5).op_eq(StaticOneByteVector::<6>(c"wasm:".as_ptr() as *const [i8; 6]))
            {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut statuses, well_known_import::kUninstantiated);
                break 'next;
            }
            let collection = module_name.SubVectorFrom(5);
            let mut status = well_known_import::kUninstantiated;
            let func = vector_WasmFunction::op_index_const(&raw const (*module).functions, (*import).index as usize);
            let sig = WasmModule::canonical_sig_id(module, (*func).sig_index);
            let field_name = (*import).field_name;
            let name = wire_bytes.SubVector(field_name.offset() as usize, field_name.end_offset() as usize);
            // Not a loop; we just want to use `break` instead of very long else-if
            // cascades.
            'once: {
                if collection.op_eq(StaticOneByteVector::<10>(c"js-string".as_ptr() as *const [i8; 10]))
                    && CompileTimeImports::contains(imports, compile_time_import::kJsString)
                {
                    if name.op_eq(StaticOneByteVector::<5>(c"cast".as_ptr() as *const [i8; 5])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_e_r) {
                            status = well_known_import::kStringCast;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_t_s)
                        {
                            status = well_known_import::kStringCastShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_2.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_3.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_3.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<5>(c"test".as_ptr() as *const [i8; 5])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_r) {
                            status = well_known_import::kStringTest;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_s)
                        {
                            status = well_known_import::kStringTestShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_4, string);
                                rt::temp!(t_5, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_4.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_4.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_5.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_5.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<13>(c"fromCharCode".as_ptr() as *const [i8; 13])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_e_i) {
                            status = well_known_import::kStringFromCharCode;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_t_i)
                        {
                            status = well_known_import::kStringFromCharCodeShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_6, string);
                                rt::temp!(t_7, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_6.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_6.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_7.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_7.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<14>(c"fromCodePoint".as_ptr() as *const [i8; 14])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_e_i) {
                            status = well_known_import::kStringFromCodePoint;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_t_i)
                        {
                            status = well_known_import::kStringFromCodePointShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_8, string);
                                rt::temp!(t_9, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_8.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_8.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_9.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_9.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<11>(c"charCodeAt".as_ptr() as *const [i8; 11])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_ri) {
                            status = well_known_import::kStringCharCodeAt;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_si)
                        {
                            status = well_known_import::kStringCharCodeAtShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_10, string);
                                rt::temp!(t_11, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_10.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_10.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_11.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_11.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<12>(c"codePointAt".as_ptr() as *const [i8; 12])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_ri) {
                            status = well_known_import::kStringCodePointAt;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_si)
                        {
                            status = well_known_import::kStringCodePointAtShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_12, string);
                                rt::temp!(t_13, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_12.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_12.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_13.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_13.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<7>(c"length".as_ptr() as *const [i8; 7])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_r) {
                            status = well_known_import::kStringLength;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_s)
                        {
                            status = well_known_import::kStringLengthShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_14, string);
                                rt::temp!(t_15, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_14.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_14.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_15.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_15.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<7>(c"concat".as_ptr() as *const [i8; 7])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_e_rr) {
                            status = well_known_import::kStringConcat;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_t_ss)
                        {
                            status = well_known_import::kStringConcatShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_16, string);
                                rt::temp!(t_17, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_16.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_16.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_17.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_17.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<10>(c"substring".as_ptr() as *const [i8; 10])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_e_rii) {
                            status = well_known_import::kStringSubstring;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_t_sii)
                        {
                            status = well_known_import::kStringSubstringShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_18, string);
                                rt::temp!(t_19, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_18.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_18.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_19.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_19.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<7>(c"equals".as_ptr() as *const [i8; 7])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_rr) {
                            status = well_known_import::kStringEquals;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_ss)
                        {
                            status = well_known_import::kStringEqualsShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_20, string);
                                rt::temp!(t_21, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_20.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_20.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_21.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_21.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<8>(c"compare".as_ptr() as *const [i8; 8])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_rr) {
                            status = well_known_import::kStringCompare;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_ss)
                        {
                            status = well_known_import::kStringCompareShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_22, string);
                                rt::temp!(t_23, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_22.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_22.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_23.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_23.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<18>(c"fromCharCodeArray".as_ptr() as *const [i8; 18])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_e_a16ii) {
                            status = well_known_import::kStringFromWtf16Array;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_t_as16ii)
                        {
                            status = well_known_import::kStringFromWtf16ArrayShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_24, string);
                                rt::temp!(t_25, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_24.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_24.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_25.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_25.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<18>(c"intoCharCodeArray".as_ptr() as *const [i8; 18])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_ra16i) {
                            status = well_known_import::kStringToWtf16Array;
                            WasmDetectedFeatures::add_imported_strings(detected);
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_sas16i)
                        {
                            status = well_known_import::kStringToWtf16ArrayShared;
                            WasmDetectedFeatures::add_imported_strings(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_26, string);
                                rt::temp!(t_27, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_26.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_26.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_27.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_27.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                } else if collection.op_eq(StaticOneByteVector::<13>(c"text-encoder".as_ptr() as *const [i8; 13]))
                    && CompileTimeImports::contains(imports, compile_time_import::kTextEncoder)
                {
                    if name.op_eq(StaticOneByteVector::<20>(c"measureStringAsUTF8".as_ptr() as *const [i8; 20])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_r) {
                            status = well_known_import::kStringMeasureUtf8;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_s)
                        {
                            status = well_known_import::kStringMeasureUtf8Shared;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_28, string);
                                rt::temp!(t_29, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_28.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_28.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_29.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_29.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<26>(c"encodeStringIntoUTF8Array".as_ptr() as *const [i8; 26])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_ra8i) {
                            status = well_known_import::kStringIntoUtf8Array;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_i_sas8i)
                        {
                            status = well_known_import::kStringIntoUtf8ArrayShared;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_30, string);
                                rt::temp!(t_31, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_30.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_30.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_31.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_31.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                    if name.op_eq(StaticOneByteVector::<24>(c"encodeStringToUTF8Array".as_ptr() as *const [i8; 24])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_n8_r) {
                            status = well_known_import::kStringToUtf8Array;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_ns8_s)
                        {
                            status = well_known_import::kStringToUtf8ArrayShared;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_32, string);
                                rt::temp!(t_33, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_32.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_32.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_33.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_33.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                } else if collection.op_eq(StaticOneByteVector::<13>(c"text-decoder".as_ptr() as *const [i8; 13]))
                    && CompileTimeImports::contains(imports, compile_time_import::kTextDecoder)
                {
                    if name.op_eq(StaticOneByteVector::<26>(c"decodeStringFromUTF8Array".as_ptr() as *const [i8; 26])) {
                        if sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_e_a8ii) {
                            status = well_known_import::kStringFromUtf8Array;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            break 'once;
                        } else if (*v8_flags.p()).wasm_shared.to_bool()
                            && sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_t_as8ii)
                        {
                            status = well_known_import::kStringFromUtf8ArrayShared;
                            WasmDetectedFeatures::add_imported_strings_utf8(detected);
                            WasmDetectedFeatures::add_shared(detected);
                            break 'once;
                        } else {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_34, string);
                                rt::temp!(t_35, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_34.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_34.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_35.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_35.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                    }
                } else if collection.op_eq(StaticOneByteVector::<14>(c"js-prototypes".as_ptr() as *const [i8; 14]))
                    && CompileTimeImports::contains(imports, compile_time_import::kJsPrototypes)
                {
                    if name.op_eq(StaticOneByteVector::<13>(c"configureAll".as_ptr() as *const [i8; 13])) {
                        if !sig.op_eq(TypeCanonicalizer::kPredefinedSigIndex_configureAll) {
                            let error_offset = ImportStartOffset(wire_bytes, (*import).module_name.offset());
                            {
                                rt::temp!(t_36, string);
                                rt::temp!(t_37, string);
                                WasmError::ctor_u32_i8_ptr(
                                    ret,
                                    error_offset,
                                    c"Imported builtin function \"wasm:%s\" \"%s\" has incorrect signature".as_ptr(),
                                    rt::va!(
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_36.p(),
                                                collection.begin(),
                                                collection.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_36.live()
                                        }),
                                        string::__Cr_c_str_const_e0295({
                                            string::ctor_const_u8_ptr_0(
                                                t_37.p(),
                                                name.begin(),
                                                name.end(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_37.live()
                                        })
                                    ),
                                );
                            }
                            return;
                        }
                        status = well_known_import::kConfigureAllPrototypes;
                        WasmDetectedFeatures::add_custom_descriptors(detected);
                        break 'once;
                    }
                }
            }
            vector_JsType::__Cr_push_back_T_7444b(&raw mut statuses, status);
        }
        i = i.wrapping_add(1);
    }
    // We're operating on a fresh WasmModule instance here, so we don't need to
    // check for incompatibilities with previously seen imports.
    // The "Initialize" call is currently only safe when the decoder has allocated
    // storage, which it allocates when there is an imports section.
    if (*module).num_imported_functions != 0 {
        WellKnownImportsList::Initialize_Vector_const_WellKnownImport(
            &raw mut (*(module as *mut WasmModule)).type_feedback.well_known_imports,
            base_VectorOf_T_256_c0fd9::<WellKnownImport>(&raw mut statuses)
                .to_Vector_const_WellKnownImport_WellKnownImport(),
        );
    }
    WasmError::ctor(ret);
}

pub type CompilationExecutionResult = i8;
pub const kNoMoreUnits: CompilationExecutionResult = 0;
pub const kYield: CompilationExecutionResult = 1;

pub unsafe fn GetCompilationEventName(unit: WasmCompilationUnit, env: *const CompilationEnv) -> *const i8 {
    let tier = unit.tier();
    if tier == execution_tier::kLiftoff {
        return c"wasm.BaselineCompilation".as_ptr();
    }
    if tier == execution_tier::kTurbofan {
        return c"wasm.TopTierCompilation".as_ptr();
    }
    if unit.func_index() < (*(*env).module).num_imported_functions as i32 {
        return c"wasm.WasmToJSWrapperCompilation".as_ptr();
    }
    c"wasm.OtherCompilation".as_ptr()
}

pub const kMainTaskId: u8 = 0;

/// Run by the {BackgroundCompileJob} (on any thread).
pub unsafe fn ExecuteCompilationUnits(
    mut native_module: weak_ptr<NativeModule>,
    delegate: *mut JobDelegate,
    phase: CompilationPhase,
) -> CompilationExecutionResult {
    let _native_module = rt::guard(&raw mut native_module);
    // Compilation must be disabled in jitless mode.
    rt::check!(!FlagValues::wasm_jitless.to_bool(), V8_Fatal, c"!v8_flags.wasm_jitless");
    // These fields are initialized in a {BackgroundCompileScope} before
    // starting compilation.
    let mut env = __Cr_optional_695cf::<CompilationEnv, __optional_move_base_CompilationEnv_0>::__Cr_new_5e35f();
    let _env = rt::guard(&raw mut env);
    let mut wire_bytes = shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_new_2f63b();
    let _wire_bytes = rt::guard(&raw mut wire_bytes);
    let mut module = shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_f978d();
    let _module = rt::guard(&raw mut module);
    // Task 0 is any main thread (there might be multiple from multiple isolates),
    // worker threads start at 1 (thus the "+ 1").
    let task_id: i32 = if !delegate.is_null() {
        (((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate) as i32).wrapping_add(1)
    } else {
        kMainTaskId as i32
    };
    // Collect histogram samples per compilation thread and merge into the
    // NativeModule on publication of the generated code. We can't directly use
    // the field of the NativeModule as that could die while we compile.
    rt::local!(counter_updates, DelayedCounterUpdates);
    DelayedCounterUpdates::ctor(counter_updates);
    let _counter_updates = rt::guard(counter_updates);
    let mut global_detected_features = WasmDetectedFeatures::new();
    // Preparation (synchronized): Initialize the fields above and get the first
    // compilation unit.
    let queue: *mut CompilationUnitQueues_Queue;
    let mut unit: __Cr_optional_15d95<WasmCompilationUnit>;
    {
        let mut compile_scope = BackgroundCompileScope::new(weak_ptr::<NativeModule>::__Cr_new_T_fe45d(native_module));
        let _compile_scope = rt::guard(&raw mut compile_scope);
        if BackgroundCompileScope::cancelled(&raw const compile_scope) {
            return kYield;
        }
        __Cr_optional_695cf::<CompilationEnv, __optional_move_base_CompilationEnv_0>::emplace_CompilationEnv_0(
            &raw mut env,
            &mut rt::scoped(CompilationEnv::ForModule(compile_scope.native_module())).0,
        );
        shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_op_assign_T_9eac1(
            &raw mut wire_bytes,
            &mut rt::scoped(CompilationStateImpl::GetWireBytesStorage(compile_scope.compilation_state())).0,
        );
        shared_ptr::<WasmModule, *const WasmModule>::__Cr_op_assign_T_31d8b(
            &raw mut module,
            &mut rt::scoped(NativeModule::shared_module(compile_scope.native_module())).0,
        );
        queue = CompilationStateImpl::GetQueueForCompileTask(compile_scope.compilation_state(), task_id);
        unit = CompilationStateImpl::GetNextCompilationUnit(compile_scope.compilation_state(), queue, phase);
        if !unit.__Cr_to_bool_const_b2e93() {
            return kNoMoreUnits;
        }
    }
    if FlagValues::trace_wasm_compiler.to_bool() {
        PrintF(c"ExecuteCompilationUnits (task id %d)\n".as_ptr(), rt::va!(task_id));
    }
    let mut results_to_publish = vector_WasmCompilationResult::new();
    let _results_to_publish = rt::guard(&raw mut results_to_publish);
    loop {
        let current_tier = (*__Cr_optional_15d95::<WasmCompilationUnit>::__Cr_op_arrow_020a9(&raw mut unit)).tier();
        GetCompilationEventName(
            *__Cr_optional_15d95::<WasmCompilationUnit>::__Cr_value_f7c19(&raw mut unit),
            __Cr_optional_695cf::<CompilationEnv, __optional_move_base_CompilationEnv_0>::__Cr_value_cdb01(
                &raw mut env,
            ),
        );
        while (*__Cr_optional_15d95::<WasmCompilationUnit>::__Cr_op_arrow_020a9(&raw mut unit)).tier() == current_tier {
            // Track detected features on a per-function basis before collecting them
            // into {global_detected_features}.
            let mut per_function_detected_features = WasmDetectedFeatures::new();
            // (asynchronous): Execute the compilation.
            rt::local!(result, WasmCompilationResult);
            WasmCompilationUnit::ExecuteCompilation(
                result,
                __Cr_optional_15d95::<WasmCompilationUnit>::__Cr_op_arrow_020a9(&raw mut unit),
                __Cr_optional_695cf::<CompilationEnv, __optional_move_base_CompilationEnv_0>::__Cr_value_cdb01(
                    &raw mut env,
                ),
                wire_bytes.get(),
                counter_updates,
                &raw mut per_function_detected_features,
            );
            let _result = rt::guard(result);
            EnumSet::<WasmDetectedFeature, usize>::Add_EnumSet_WasmDetectedFeature_usize(
                &raw mut global_detected_features.base,
                per_function_detected_features.base,
            );
            let compilation_succeeded = WasmCompilationResult::succeeded(result);
            let result_tier = (*result).result_tier;
            // We don't eagerly compile import wrappers any more.
            vector_WasmCompilationResult::emplace_back_WasmCompilationResult(&raw mut results_to_publish, result);
            let yield_ =
                !delegate.is_null() && ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate);
            // (synchronized): Publish the compilation result and get the next unit.
            let mut compile_scope =
                BackgroundCompileScope::new(weak_ptr::<NativeModule>::__Cr_new_T_fe45d(native_module));
            let _compile_scope_2 = rt::guard(&raw mut compile_scope);
            if BackgroundCompileScope::cancelled(&raw const compile_scope) {
                return kYield;
            }
            if !compilation_succeeded {
                CompilationStateImpl::SetError(compile_scope.compilation_state());
                return kNoMoreUnits;
            }
            if (*__Cr_optional_15d95::<WasmCompilationUnit>::__Cr_op_arrow_020a9(&raw mut unit)).for_debugging() == 0
                && result_tier != current_tier
            {
                NativeModule::AddLiftoffBailout(compile_scope.native_module());
            }
            // Yield or get next unit.
            if yield_
                || !(*{
                    unit =
                        CompilationStateImpl::GetNextCompilationUnit(compile_scope.compilation_state(), queue, phase);
                    &raw mut unit
                })
                .__Cr_to_bool_const_b2e93()
            {
                rt::local!(unpublished_code, vector_UnpublishedWasmCode);
                NativeModule::AddCompiledCode_Vector_WasmCompilationResult(
                    unpublished_code,
                    compile_scope.native_module(),
                    base_VectorOf_T_256_c0fd9::<WasmCompilationResult>(&raw mut results_to_publish),
                );
                let _unpublished_code = rt::guard(unpublished_code);
                DelayedCounterUpdates::AddAll(
                    NativeModule::counter_updates(compile_scope.native_module()),
                    counter_updates,
                );
                vector_WasmCompilationResult::__Cr_clear_856c4(&raw mut results_to_publish);
                // Flush detected features before publishing code, which may trigger
                // {kFinishedBlockingCompilation} and publish detected features.
                CompilationStateImpl::OnDetectedFeatures(compile_scope.compilation_state(), global_detected_features);
                CompilationStateImpl::SchedulePublishCompilationResults(
                    compile_scope.compilation_state(),
                    &mut rt::scoped(vector_UnpublishedWasmCode::__Cr_new_T_8c437(unpublished_code)).0,
                    phase,
                );
                return if yield_ { kYield } else { kNoMoreUnits };
            }
            // Publish after finishing a certain amount of units, to avoid
            // contention when all threads publish at the end.
            let batch_full = CompilationUnitQueues_Queue::ShouldPublish(
                queue,
                vector_WasmCompilationResult::size(&raw const results_to_publish) as i32,
            );
            // Also publish each time the compilation tier changes from Liftoff to
            // TurboFan, such that we immediately publish the baseline compilation
            // results to start execution, and do not wait for a batch to fill up.
            let liftoff_finished = (*__Cr_optional_15d95::<WasmCompilationUnit>::__Cr_op_arrow_020a9(&raw mut unit))
                .tier()
                != current_tier
                && (*__Cr_optional_15d95::<WasmCompilationUnit>::__Cr_op_arrow_020a9(&raw mut unit)).tier()
                    == execution_tier::kTurbofan;
            if batch_full || liftoff_finished {
                rt::local!(unpublished_code, vector_UnpublishedWasmCode);
                NativeModule::AddCompiledCode_Vector_WasmCompilationResult(
                    unpublished_code,
                    compile_scope.native_module(),
                    base_VectorOf_T_256_c0fd9::<WasmCompilationResult>(&raw mut results_to_publish),
                );
                let _unpublished_code_2 = rt::guard(unpublished_code);
                vector_WasmCompilationResult::__Cr_clear_856c4(&raw mut results_to_publish);
                // Flush detected features before publishing code, which may trigger
                // {kFinishedBlockingCompilation} and publish detected features.
                CompilationStateImpl::OnDetectedFeatures(compile_scope.compilation_state(), global_detected_features);
                global_detected_features = WasmDetectedFeatures::new();
                CompilationStateImpl::SchedulePublishCompilationResults(
                    compile_scope.compilation_state(),
                    &mut rt::scoped(vector_UnpublishedWasmCode::__Cr_new_T_8c437(unpublished_code)).0,
                    phase,
                );
            }
        }
    }
}

pub unsafe fn InitializeCompilation(
    native_module: *mut NativeModule,
    pgo_info: *mut ProfileInformation,
) -> unique_ptr_CompilationUnitBuilder {
    let compilation_state = local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(native_module));
    let mut builder = make_unique_T_712::<CompilationUnitBuilder>(CompilationUnitBuilder::new(native_module));
    let _builder = rt::guard(&raw mut builder);
    CompilationStateImpl::InitializeCompilationProgress(compilation_state, pgo_info);
    core::mem::forget(_builder);
    builder
}

pub unsafe fn ValidateFunctions(ret: *mut WasmError, native_module: *const NativeModule) {
    let mut detected_features = WasmDetectedFeatures::new();
    crate::src::wasm::module_decoder::ValidateFunctions(
        ret,
        NativeModule::module(native_module),
        NativeModule::enabled_features(native_module),
        NativeModule::wire_bytes(native_module),
        &raw mut detected_features,
    );
    let _result = rt::guard(ret);
    if !WasmError::has_error(ret) {
        // This function is called before the NativeModule is finished; all detected
        // features will be published afterwards anyway, so ignore the return value
        // here.
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<WasmDetectedFeatures>(&mut CompilationState::UpdateDetectedFeatures(
                NativeModule::compilation_state(native_module),
                detected_features,
            ))];
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileJob {
    pub base: JobTask,
    pub native_module_: weak_ptr<NativeModule>,
    pub engine_barrier_: shared_ptr<OperationsBarrier, *mut OperationsBarrier>,
    pub phase_: CompilationPhase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileJob_vtable {
    pub destroy: unsafe fn(*mut BackgroundCompileJob),
    pub delete: unsafe fn(*mut BackgroundCompileJob),
    pub Run: unsafe fn(*mut BackgroundCompileJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const BackgroundCompileJob, usize) -> usize,
}

pub static BackgroundCompileJob_VTABLE: rt::Const<(rt::VTable<BackgroundCompileJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCompileJob_vtable {
            destroy: BackgroundCompileJob::dtor,
            delete: |p0| unsafe {
                BackgroundCompileJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: BackgroundCompileJob::Run,
            GetMaxConcurrency: BackgroundCompileJob::GetMaxConcurrency,
        },
    },));

impl BackgroundCompileJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<OperationsBarrier, *mut OperationsBarrier>::dtor(&raw mut (*this).engine_barrier_);
        weak_ptr::<NativeModule>::dtor(&raw mut (*this).native_module_);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn new(
        mut native_module: weak_ptr<NativeModule>,
        phase: CompilationPhase,
        isolate_group: *mut IsolateGroup,
    ) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        let mut this = Self {
            base: JobTask::new(),
            native_module_: weak_ptr::<NativeModule>::__Cr_new_T_c68df(&raw mut native_module),
            engine_barrier_: WasmEngine::GetBarrierForBackgroundCompile(GetWasmEngine()),
            phase_: phase,
        };
        this.base.vptr = &raw const BackgroundCompileJob_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::local!(engine_scope, OperationsBarrier_Token);
        OperationsBarrier::TryLock(engine_scope, (*this).engine_barrier_.op_arrow());
        let _engine_scope = rt::guard(engine_scope);
        if !OperationsBarrier_Token::to_bool(engine_scope) {
            return;
        }
        ExecuteCompilationUnits(
            weak_ptr::<NativeModule>::__Cr_new_T_fe45d((*this).native_module_),
            delegate,
            (*this).phase_,
        );
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        let mut compile_scope =
            BackgroundCompileScope::new(weak_ptr::<NativeModule>::__Cr_new_T_fe45d((*this).native_module_));
        let _compile_scope = rt::guard(&raw mut compile_scope);
        if BackgroundCompileScope::cancelled(&raw const compile_scope) {
            return 0;
        }
        let flag_limit = (*v8_flags.p()).wasm_num_compilation_tasks.value().max(1) as usize;
        // NumOutstandingCompilations() does not reflect the units that running
        // workers are processing, thus add the current worker count to that number.
        flag_limit.min(worker_count.wrapping_add(CompilationStateImpl::NumOutstandingCompilations(
            compile_scope.compilation_state(),
            (*this).phase_,
        )))
    }
}

pub unsafe fn GetOrCompileNewNativeModule(
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    detected_features: WasmDetectedFeatures,
    compile_imports: *mut CompileTimeImports,
    thrower: *mut ErrorThrower,
    mut module: shared_ptr<WasmModule, *const WasmModule>,
    wire_bytes: *mut UniqueArray<u8, *const u8>,
    compilation_id: i32,
    context_id: Recorder_ContextId,
    pgo_info: *mut ProfileInformation,
) -> shared_ptr<NativeModule, *mut NativeModule> {
    let _module = rt::guard(&raw mut module);
    let mut start_time = TimeTicks::new();
    if TimeTicks::IsHighResolution() {
        start_time = TimeTicks::Now();
    }
    let mut native_module = WasmEngine::MaybeGetNativeModule(
        GetWasmEngine(),
        base_Vector_d161b::<u8>::base_new_T_59_857cb(UniqueArray::<u8, *const u8>::base_as_span_const_38485(
            wire_bytes,
        )),
        enabled_features,
        compile_imports,
    );
    let _native_module = rt::guard(&raw mut native_module);
    if native_module.__Cr_to_bool_const_8afed() {
        WasmEngine::UseNativeModuleInIsolate(GetWasmEngine(), native_module.get(), isolate);
        let mut compile_event = WasmModuleCompiled {
            async_: false,
            streamed: false,
            cached: true,
            deserialized: false,
            lazy: (*v8_flags.p()).wasm_lazy_compilation.to_bool(),
            success: true,
            code_size_in_bytes: NativeModule::generated_code_size(native_module.op_arrow()),
            liftoff_bailout_count: NativeModule::liftoff_bailout_count(native_module.op_arrow()),
            wall_clock_duration_in_us: -1,
        };
        if !start_time.base.IsNull() {
            let duration = TimeTicks::Now().base.op_sub_TimeTicks(start_time);
            compile_event.wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const duration);
        }
        Recorder::DelayMainThreadEvent_WasmModuleCompiled(
            (*Isolate::metrics_recorder(isolate)).op_arrow(),
            &raw const compile_event,
            context_id,
        );
        core::mem::forget(_native_module);
        return native_module;
    }
    // Otherwise compile a new NativeModule.
    let code_size_estimate = WasmCodeManager::EstimateNativeModuleCodeSize(module.get());
    {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_2, shared_ptr<NativeModule, *mut NativeModule>);
        *t_2.p() = WasmEngine::NewNativeModule(
            GetWasmEngine(),
            isolate,
            enabled_features,
            detected_features,
            {
                CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
                t_1.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_d58d3(module),
            code_size_estimate,
        );
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_9eac1(&raw mut native_module, t_2.live());
    }
    {
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        NativeModule::SetWireBytes(native_module.op_arrow(), {
            UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_3.p(), wire_bytes);
            t_3.live()
        });
    }
    CompilationState::set_compilation_id(NativeModule::compilation_state(native_module.op_arrow()), compilation_id);
    if !FlagValues::wasm_jitless.to_bool() {
        let compilation_state =
            local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(native_module.op_arrow()));
        let mut builder = InitializeCompilation(native_module.get(), pgo_info);
        let _builder = rt::guard(&raw mut builder);
        CompilationStateImpl::InitializeCompilationUnits(
            compilation_state,
            unique_ptr_CompilationUnitBuilder::new(&raw mut builder),
        );
        CompilationStateImpl::WaitForBlockingCompileJob(compilation_state);
    }
    let failed = ErrorThrower::error(thrower);
    // Finally, put the new module in the cache; this can return the passed
    // NativeModule pointer, or another one (for a previously cached module).
    shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_9eac1(
        &raw mut native_module,
        &mut rt::scoped(WasmEngine::UpdateNativeModuleCache(
            GetWasmEngine(),
            failed,
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut native_module),
            isolate,
        ))
        .0,
    );
    let mut compile_event = WasmModuleCompiled {
        async_: false,
        streamed: false,
        cached: false,
        deserialized: false,
        lazy: (*v8_flags.p()).wasm_lazy_compilation.to_bool(),
        success: !failed,
        code_size_in_bytes: NativeModule::generated_code_size(native_module.op_arrow()),
        liftoff_bailout_count: NativeModule::liftoff_bailout_count(native_module.op_arrow()),
        wall_clock_duration_in_us: -1,
    };
    if !start_time.base.IsNull() {
        let duration = TimeTicks::Now().base.op_sub_TimeTicks(start_time);
        TimedHistogram::AddTimedSample(Counters::wasm_compile_wasm_module_time(Isolate::counters(isolate)), duration);
        compile_event.wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const duration);
    }
    Recorder::DelayMainThreadEvent_WasmModuleCompiled(
        (*Isolate::metrics_recorder(isolate)).op_arrow(),
        &raw const compile_event,
        context_id,
    );
    if failed {
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_9eac1(
            &raw mut native_module,
            &mut rt::scoped(shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_2f63b()).0,
        );
    }
    core::mem::forget(_native_module);
    native_module
}

pub unsafe fn CompileToNativeModule(
    isolate: *mut Isolate,
    enabled_features: WasmEnabledFeatures,
    detected_features: WasmDetectedFeatures,
    compile_imports: *mut CompileTimeImports,
    thrower: *mut ErrorThrower,
    mut module: shared_ptr<WasmModule, *const WasmModule>,
    wire_bytes: *mut UniqueArray<u8, *const u8>,
    compilation_id: i32,
    context_id: Recorder_ContextId,
    pgo_info: *mut ProfileInformation,
) -> shared_ptr<NativeModule, *mut NativeModule> {
    let _module = rt::guard(&raw mut module);
    let mut native_module: shared_ptr<NativeModule, *mut NativeModule> = {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_2, UniqueArray<u8, *const u8>);
        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(t_1.p(), compile_imports);
        GetOrCompileNewNativeModule(
            isolate,
            enabled_features,
            detected_features,
            t_1.live(),
            thrower,
            shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_d58d3(module),
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_2.p(), wire_bytes);
                t_2.live()
            },
            compilation_id,
            context_id,
            pgo_info,
        )
    };
    let _native_module = rt::guard(&raw mut native_module);
    if !native_module.__Cr_to_bool_const_8afed() {
        return shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_2f63b();
    }
    // Ensure that the code objects are logged before returning.
    WasmEngine::LogOutstandingCodesForIsolate(GetWasmEngine(), isolate);
    // Now publish all detected features of this module in the current isolate.
    PublishDetectedFeatures(
        CompilationState::detected_features(NativeModule::compilation_state(native_module.op_arrow())),
        isolate,
        true,
    );
    shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut native_module)
}

/// A closure to run a compilation step (either as foreground or background
/// task) and schedule the next step(s), if any.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_CompileStep_vtable {
    pub destroy: unsafe fn(*mut AsyncCompileJob_CompileStep),
    pub delete: unsafe fn(*mut AsyncCompileJob_CompileStep),
    pub RunInForeground: unsafe fn(*mut AsyncCompileJob_CompileStep, *mut AsyncCompileJob),
    pub RunInBackground: unsafe fn(*mut AsyncCompileJob_CompileStep, *mut AsyncCompileJob),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_CompileStep {
    pub vptr: *const rt::Table,
}

pub static AsyncCompileJob_CompileStep_VTABLE: rt::Const<(rt::VTable<AsyncCompileJob_CompileStep_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompileJob_CompileStep_vtable {
            destroy: AsyncCompileJob_CompileStep::dtor,
            delete: |p0| unsafe {
                AsyncCompileJob_CompileStep::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunInForeground: AsyncCompileJob_CompileStep::RunInForeground,
            RunInBackground: AsyncCompileJob_CompileStep::RunInBackground,
        },
    },));

impl AsyncCompileJob_CompileStep {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const AsyncCompileJob_CompileStep_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn Run(this: *mut Self, job: *mut AsyncCompileJob, on_foreground: bool) {
        if on_foreground {
            let _scope = rt::scoped(HandleScope::new((*job).isolate_specific_info_.isolate_));
            rt::local!(saved_context, SaveAndSwitchContext);
            SaveAndSwitchContext::ctor(
                saved_context,
                (*job).isolate_specific_info_.isolate_,
                internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                    (*job).isolate_specific_info_.native_context_.internal_op_deref_const_a21ff(),
                ),
            );
            let _saved_context = rt::guard(saved_context);
            ((**(this as *const *const AsyncCompileJob_CompileStep_vtable)).RunInForeground)(this, job);
        } else {
            ((**(this as *const *const AsyncCompileJob_CompileStep_vtable)).RunInBackground)(this, job);
        }
    }

    #[inline]
    pub unsafe fn RunInForeground(this: *mut Self, p1: *mut AsyncCompileJob) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn RunInBackground(this: *mut Self, p1: *mut AsyncCompileJob) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_CompileTask {
    pub base: CancelableTask,
    /// {job_} will be cleared to cancel a pending task.
    pub job_: *mut AsyncCompileJob,
    pub on_foreground_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_CompileTask_vtable {
    pub destroy: unsafe fn(*mut AsyncCompileJob_CompileTask),
    pub delete: unsafe fn(*mut AsyncCompileJob_CompileTask),
    pub Run: unsafe fn(*mut AsyncCompileJob_CompileTask),
    pub RunInternal: unsafe fn(*mut AsyncCompileJob_CompileTask),
}

pub static AsyncCompileJob_CompileTask_VTABLE: rt::Const<(
    rt::VTable<AsyncCompileJob_CompileTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompileJob_CompileTask_vtable {
            destroy: AsyncCompileJob_CompileTask::dtor,
            delete: |p0| unsafe {
                AsyncCompileJob_CompileTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: AsyncCompileJob_CompileTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                AsyncCompileJob_CompileTask::dtor((p0 as *mut u8).sub(32) as *mut AsyncCompileJob_CompileTask)
            },
            delete: |p0| unsafe {
                AsyncCompileJob_CompileTask::dtor((p0 as *mut u8).sub(32) as *mut AsyncCompileJob_CompileTask);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run((p0 as *mut u8).sub(32) as *mut CancelableTask) },
        },
    },
));

impl AsyncCompileJob_CompileTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, job: *mut AsyncCompileJob, on_foreground: bool) {
        CancelableTask::ctor_CancelableTaskManager_ptr(
            this as *mut CancelableTask,
            if on_foreground {
                Isolate::cancelable_task_manager((*job).isolate_specific_info_.isolate_)
            } else {
                &raw mut (*job).background_task_manager_
            },
        );
        (*this).base.base_Cancelable.vptr = &raw const AsyncCompileJob_CompileTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const AsyncCompileJob_CompileTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).job_ = job;
        (*this).on_foreground_ = on_foreground;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_Cancelable.vptr = &raw const AsyncCompileJob_CompileTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const AsyncCompileJob_CompileTask_VTABLE.0.1.slots as *const rt::Table;
        if !(*this).job_.is_null() && (*this).on_foreground_ {
            Self::ResetPendingForegroundTask(this);
        }
        CancelableTask::dtor(this as *mut CancelableTask);
    }

    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        if (*this).job_.is_null() {
            return;
        }
        if (*this).on_foreground_ {
            Self::ResetPendingForegroundTask(this);
        }
        AsyncCompileJob_CompileStep::Run((*(*this).job_).step_.op_arrow(), (*this).job_, (*this).on_foreground_);
        // After execution, reset {job_} such that we don't try to reset the pending
        // foreground task when the task is deleted.
        (*this).job_ = std::ptr::null_mut::<AsyncCompileJob>();
    }

    #[inline]
    pub unsafe fn Cancel(this: *mut Self) { (*this).job_ = std::ptr::null_mut::<AsyncCompileJob>(); }

    #[inline]
    pub unsafe fn ResetPendingForegroundTask(this: *const Self) {
        (*(*this).job_).pending_foreground_task_ = std::ptr::null_mut::<Self>();
    }
}

impl AsyncCompileJob {
    pub unsafe fn ctor(
        this: *mut Self,
        enabled_features: WasmEnabledFeatures,
        compile_imports: *mut CompileTimeImports,
        bytes: *mut UniqueArray<u8, *const u8>,
        api_method_name: *const i8,
        mut resolver: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
        compilation_id: i32,
    ) {
        let _resolver = rt::guard(&raw mut resolver);
        (*this).has_isolate_specific_info_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).isolate_specific_info_ = AsyncCompileJob_IsolateSpecificInfo::new();
        (*this).api_method_name_ = api_method_name;
        (*this).enabled_features_ = enabled_features;
        (*this).detected_features_ = WasmDetectedFeatures::new();
        CompileTimeImports::wasm_ctor_CompileTimeImports_ref_30145(&raw mut (*this).compile_imports_, compile_imports);
        (*this).start_time_ = if TimeTicks::IsHighResolution() { TimeTicks::Now() } else { TimeTicks::new() };
        (*this).compilation_finished_time_ = TimeTicks::new();
        UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(&raw mut (*this).bytes_copy_, bytes);
        (*this).wire_bytes_ = ModuleWireBytes::new(base_Vector_d161b::<u8>::base_new_T_59_857cb(
            UniqueArray::<u8, *const u8>::base_as_span_const_38485(&raw const (*this).bytes_copy_),
        ));
        (*this).resolver_ = shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::__Cr_new_T_8c1f9(
            &raw mut resolver,
        );
        (*this).new_native_module_ = shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_2f63b();
        DelayedCounterUpdates::ctor(&raw mut (*this).delayed_counters_);
        (*this).decoding_metrics_event_ =
            __Cr_optional_695cf::<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>::__Cr_new_9b70d();
        (*this).step_ = unique_ptr_CompileStep::new_157();
        CancelableTaskManager::ctor(&raw mut (*this).background_task_manager_);
        (*this).outstanding_finishers_ = atomic_i32::__Cr_new_T_c444d(1);
        (*this).pending_foreground_task_ = std::ptr::null_mut::<AsyncCompileJob_CompileTask>();
        (*this).stream_ = shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::__Cr_new_2f63b();
        (*this).compilation_id_ = compilation_id;
        (*this).prepared_for_removal_ = false;
        rt::check!(
            !(*v8_flags.p()).jitless.to_bool() || FlagValues::wasm_jitless.to_bool(),
            V8_Fatal,
            c"!v8_flags.jitless || v8_flags.wasm_jitless"
        );
    }

    pub unsafe fn InitializeIsolateSpecificInfo(this: *mut Self, isolate: *mut Isolate) {
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        let platform = V8::GetCurrentPlatform();
        let native_context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
        AsyncCompileJob_IsolateSpecificInfo::op_assign(
            &raw mut (*this).isolate_specific_info_,
            &mut rt::scoped(AsyncCompileJob_IsolateSpecificInfo {
                isolate_: isolate,
                native_context_: GlobalHandles::internal_Create_T_19_50ebd::<NativeContext>(
                    Isolate::global_handles(isolate),
                    native_context.internal_op_deref_const_6bcd5(),
                ),
                incumbent_context_: GlobalHandles::internal_Create_T_19_50ebd::<NativeContext>(
                    Isolate::global_handles(isolate),
                    Isolate::GetIncumbentContext(isolate).internal_op_deref_const_6bcd5(),
                ),
                context_id_: Isolate::GetOrRegisterRecorderContextId(isolate, native_context),
                foreground_task_runner_: Platform::GetForegroundTaskRunner(platform, v8_isolate),
            })
            .0,
        );
        rt::check!(
            !__atomic_base_bool_0::exchange(
                &raw mut (*this).has_isolate_specific_info_.base,
                true,
                memory_order_release
            ),
            V8_Fatal,
            c"!has_isolate_specific_info_.exchange(true, std::memory_order_release)"
        );
    }

    /// Start asynchronous decoding; this triggers the full asynchronous
    /// (non-streaming) compilation.
    pub unsafe fn StartAsyncDecoding(this: *mut Self) { Self::DoAsync_DecodeModule(this); }

    pub unsafe fn Abort(this: *mut Self) {
        // This will cancel all compilation.
        Self::PrepareForRemoval(this);
        &mut rt::scoped(WasmEngine::RemoveCompileJob(GetWasmEngine(), this)).0 as *mut unique_ptr_AsyncCompileJob;
    }

    pub unsafe fn PrepareForRemoval(this: *mut Self) {
        if (*this).prepared_for_removal_ {
            return;
        }
        (*this).prepared_for_removal_ = true;
        CancelableTaskManager::CancelAndWait(&raw mut (*this).background_task_manager_);
        // If initial compilation did not finish yet we can abort it.
        if (*this).new_native_module_.__Cr_to_bool_const_8afed() {
            CompilationStateImpl::CancelCompilation(
                local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(
                    (*this).new_native_module_.op_arrow(),
                )),
                CompilationStateImpl::kCancelInitialCompilation,
            );
        }
        // Tell the streaming decoder that the AsyncCompileJob is not available
        // anymore.
        if (*this).stream_.__Cr_to_bool_const_8afed() {
            StreamingDecoder::NotifyCompilationStopped((*this).stream_.op_arrow());
        }
        Self::CancelPendingForegroundTask(this);
    }
}

/// {ValidateFunctionsStreamingJobData} holds information that is shared between
/// the {AsyncStreamingProcessor} and the {ValidateFunctionsStreamingJob}. It
/// lives in the {AsyncStreamingProcessor} and is updated from both classes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobData {
    pub units: UniqueArray<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>,
    pub next_available_unit: __Cr_atomic_d8969<*mut ValidateFunctionsStreamingJobData_Unit>,
    pub end_of_available_units: __Cr_atomic_d8969<*mut ValidateFunctionsStreamingJobData_Unit>,
    pub found_error: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub detected_features: __Cr_atomic_d82f7<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0>,
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { units: UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::base_new_491a7(), next_available_unit: __Cr_atomic_d8969::<*mut ValidateFunctionsStreamingJobData_Unit>::__Cr_new_4d469(), end_of_available_units: __Cr_atomic_d8969::<*mut ValidateFunctionsStreamingJobData_Unit>::__Cr_new_4d469(), found_error: __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false), detected_features: __Cr_atomic_d82f7::<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0>::__Cr_new_8403e() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::base_dtor_4cf7b(&raw mut (*this).units);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJobData_Unit {
    /// {func_index == -1} represents an "invalid" unit.
    pub func_index: i32,
    pub code: base_Vector_d161b<u8>,
}

impl ValidateFunctionsStreamingJobData_Unit {
    #[inline]
    pub unsafe fn new() -> Self { Self { func_index: -1, code: base_Vector_d161b::<u8>::new() } }

    /// Check whether the unit is valid.
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).func_index >= 0 }
}

impl ValidateFunctionsStreamingJobData {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, num_declared_functions: i32) {
        {
            rt::temp!(t_1, UniqueArray<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>);
            UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::base_NewForOverwrite_usize_175d6(t_1.p(), num_declared_functions as usize);
            UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::base_op_assign_T_85_a9415(&raw mut (*this).units, t_1.live());
        }
        // Initially {next == end}.
        __atomic_base_Unit_ptr_0::store(
            &raw mut (*this).next_available_unit.base,
            UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::begin(
                &raw const (*this).units,
            ),
            memory_order_relaxed,
        );
        __atomic_base_Unit_ptr_0::store(
            &raw mut (*this).end_of_available_units.base,
            UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::begin(
                &raw const (*this).units,
            ),
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn AddUnit(
        this: *mut Self,
        declared_func_index: i32,
        code: base_Vector_d161b<u8>,
        job_handle: *mut JobHandle,
    ) {
        // Write new unit to {*end}, then increment {end}. There is only one thread
        // adding new units, so no further synchronization needed.
        let mut ptr = __atomic_base_Unit_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).end_of_available_units.base,
            memory_order_relaxed,
        );
        // Check invariant: {next <= end}.
        *ptr = ValidateFunctionsStreamingJobData_Unit { func_index: declared_func_index, code };
        ptr = ptr.add(1);
        // Use release semantics, so whoever loads this pointer (using acquire
        // semantics) sees all our previous stores.
        __atomic_base_Unit_ptr_0::store(&raw mut (*this).end_of_available_units.base, ptr, memory_order_release);
        let total_units_added = rt::ptr_diff(
            ptr,
            UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::begin(
                &raw const (*this).units,
            ),
        ) as usize;
        // Periodically notify concurrency increase. This has overhead, so avoid
        // calling it too often. As long as threads are still running they will
        // continue processing new units anyway, and if background threads validate
        // faster than we can add units, then only notifying after increasingly long
        // delays is the right thing to do to avoid too many small validation tasks.
        // We notify on each power of two after 16 units, and every 16k units (just
        // to have *some* upper limit and avoiding to pile up too many units).
        // Additionally, notify after receiving the last unit of the module.
        if (total_units_added >= 16 && IsPowerOfTwo_usize(total_units_added)) || total_units_added % (16i32 * 1024) as usize == 0 || ptr == UniqueArray::<ValidateFunctionsStreamingJobData_Unit, *mut ValidateFunctionsStreamingJobData_Unit>::base_end_const_b725b(&raw const (*this).units) {
            ((**(job_handle as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(job_handle);
        }
    }

    #[inline]
    pub unsafe fn NumOutstandingUnits(this: *const Self) -> usize {
        let next = __atomic_base_Unit_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).next_available_unit.base,
            memory_order_relaxed,
        );
        let end = __atomic_base_Unit_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).end_of_available_units.base,
            memory_order_relaxed,
        );
        rt::ptr_diff(end, next) as usize
    }

    /// Retrieve one unit to validate; returns an "invalid" unit if nothing is in
    /// the queue.
    #[inline]
    pub unsafe fn GetUnit(this: *mut Self) -> ValidateFunctionsStreamingJobData_Unit {
        // Use an acquire load to synchronize with the store in {AddUnit}. All units
        // before this {end} are fully initialized and ready to execute.
        let end = __atomic_base_Unit_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).end_of_available_units.base,
            memory_order_acquire,
        );
        let mut next = __atomic_base_Unit_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).next_available_unit.base,
            memory_order_relaxed,
        );
        while next < end {
            if __atomic_base_Unit_ptr_0::compare_exchange_weak(
                &raw mut (*this).next_available_unit.base,
                &raw mut next,
                next.add(1),
                memory_order_relaxed,
            ) {
                return *next;
            }
            // Otherwise retry with updated {next} pointer.
        }
        ValidateFunctionsStreamingJobData_Unit { func_index: -1, code: base_Vector_d161b::<u8>::new() }
    }

    #[inline]
    pub unsafe fn UpdateDetectedFeatures(this: *mut Self, new_detected_features: WasmDetectedFeatures) {
        let mut old_features = __atomic_base_WasmDetectedFeatures_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).detected_features.base,
            memory_order_relaxed,
        );
        while !__atomic_base_WasmDetectedFeatures_0::compare_exchange_weak(
            &raw mut (*this).detected_features.base,
            &raw mut old_features,
            WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(
                old_features.base.base_op_or_T_const_10227(new_detected_features.base),
            ),
            memory_order_relaxed,
        ) {
            // Retry with updated {old_features}.
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJob {
    pub base: JobTask,
    pub module_: *const WasmModule,
    pub enabled_features_: WasmEnabledFeatures,
    pub data_: *mut ValidateFunctionsStreamingJobData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidateFunctionsStreamingJob_vtable {
    pub destroy: unsafe fn(*mut ValidateFunctionsStreamingJob),
    pub delete: unsafe fn(*mut ValidateFunctionsStreamingJob),
    pub Run: unsafe fn(*mut ValidateFunctionsStreamingJob, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ValidateFunctionsStreamingJob, usize) -> usize,
}

pub static ValidateFunctionsStreamingJob_VTABLE: rt::Const<(rt::VTable<ValidateFunctionsStreamingJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValidateFunctionsStreamingJob_vtable {
            destroy: ValidateFunctionsStreamingJob::dtor,
            delete: |p0| unsafe {
                ValidateFunctionsStreamingJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ValidateFunctionsStreamingJob::Run,
            GetMaxConcurrency: ValidateFunctionsStreamingJob::GetMaxConcurrency,
        },
    },));

impl ValidateFunctionsStreamingJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(
        module: *const WasmModule,
        enabled_features: WasmEnabledFeatures,
        data: *mut ValidateFunctionsStreamingJobData,
    ) -> Self {
        let mut this = Self { base: JobTask::new(), module_: module, enabled_features_: enabled_features, data_: data };
        this.base.vptr = &raw const ValidateFunctionsStreamingJob_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        rt::local!(validation_zone, Zone);
        Zone::ctor(
            validation_zone,
            WasmEngine::allocator(GetWasmEngine()),
            c"Wasm ValidateFunctionsStreamingJob".as_ptr(),
        );
        let _validation_zone = rt::guard(validation_zone);
        let mut detected_features = WasmDetectedFeatures::new();
        loop {
            let unit = ValidateFunctionsStreamingJobData::GetUnit((*this).data_);
            if !ValidateFunctionsStreamingJobData_Unit::to_bool(&raw const unit) {
                break;
            }
            Zone::Reset(validation_zone);
            rt::local!(result, Result_<*mut rt::c_void>);
            ValidateSingleFunction(
                result,
                validation_zone,
                (*this).module_,
                unit.func_index,
                unit.code,
                (*this).enabled_features_,
                &raw mut detected_features,
            );
            let _result = rt::guard(result);
            if Result_::<*mut rt::c_void>::failed(result) {
                __atomic_base_bool_0::store(&raw mut (*(*this).data_).found_error.base, true, memory_order_relaxed);
                break;
            }
            // After validating one function, check if we should yield.
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                break;
            }
        }
        ValidateFunctionsStreamingJobData::UpdateDetectedFeatures((*this).data_, detected_features);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        worker_count.wrapping_add(ValidateFunctionsStreamingJobData::NumOutstandingUnits((*this).data_))
    }
}

/// This class bridges the {StreamingDecoder} and the {AsyncCompileJob}.
/// It receives byte chunks from the decoder and drives the compilation steps
/// of the job.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncStreamingProcessor {
    pub base: StreamingProcessor,
    pub decoder_: ModuleDecoder,
    pub job_: *mut AsyncCompileJob,
    pub compilation_unit_builder_: unique_ptr_CompilationUnitBuilder,
    pub num_functions_: i32,
    pub prefix_cache_hit_: bool,
    pub before_code_section_: bool,
    pub validate_functions_job_data_: ValidateFunctionsStreamingJobData,
    pub validate_functions_job_handle_: unique_ptr_JobHandle,
    /// {prefix_hasher_} computes a running hash of the wire bytes up to code
    /// section size, but excludes the code section itself. Used by the
    /// {NativeModuleCache} to detect potential duplicate modules.
    pub prefix_hasher_: Hasher,
    pub owns_cache_entry_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncStreamingProcessor_vtable {
    pub destroy: unsafe fn(*mut AsyncStreamingProcessor),
    pub delete: unsafe fn(*mut AsyncStreamingProcessor),
    pub InitializeIsolateSpecificInfo: unsafe fn(*mut AsyncStreamingProcessor, *mut Isolate),
    pub ProcessModuleHeader: unsafe fn(*mut AsyncStreamingProcessor, base_Vector_d161b<u8>) -> bool,
    pub ProcessSection: unsafe fn(*mut AsyncStreamingProcessor, SectionCode, base_Vector_d161b<u8>, u32) -> bool,
    pub ProcessCodeSectionHeader: unsafe fn(
        *mut AsyncStreamingProcessor,
        i32,
        u32,
        shared_ptr<WireBytesStorage, *mut WireBytesStorage>,
        usize,
        usize,
    ) -> bool,
    pub ProcessFunctionBody: unsafe fn(*mut AsyncStreamingProcessor, base_Vector_d161b<u8>, u32) -> bool,
    pub OnFinishedChunk: unsafe fn(*mut AsyncStreamingProcessor),
    pub OnFinishedStream: unsafe fn(*mut AsyncStreamingProcessor, *mut UniqueArray<u8, *const u8>, bool),
    pub OnAbort: unsafe fn(*mut AsyncStreamingProcessor),
    pub Deserialize:
        unsafe fn(*mut AsyncStreamingProcessor, base_Vector_d161b<u8>, *mut UniqueArray<u8, *const u8>, bool) -> bool,
}

pub static AsyncStreamingProcessor_VTABLE: rt::Const<(rt::VTable<AsyncStreamingProcessor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncStreamingProcessor_vtable {
            destroy: AsyncStreamingProcessor::dtor,
            delete: |p0| unsafe {
                AsyncStreamingProcessor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            InitializeIsolateSpecificInfo: AsyncStreamingProcessor::InitializeIsolateSpecificInfo,
            ProcessModuleHeader: AsyncStreamingProcessor::ProcessModuleHeader,
            ProcessSection: AsyncStreamingProcessor::ProcessSection,
            ProcessCodeSectionHeader: AsyncStreamingProcessor::ProcessCodeSectionHeader,
            ProcessFunctionBody: AsyncStreamingProcessor::ProcessFunctionBody,
            OnFinishedChunk: AsyncStreamingProcessor::OnFinishedChunk,
            OnFinishedStream: AsyncStreamingProcessor::OnFinishedStream,
            OnAbort: AsyncStreamingProcessor::OnAbort,
            Deserialize: AsyncStreamingProcessor::Deserialize,
        },
    },));

impl AsyncStreamingProcessor {
    #[inline]
    pub unsafe fn InitializeIsolateSpecificInfo(this: *mut Self, isolate: *mut Isolate) {
        AsyncCompileJob::InitializeIsolateSpecificInfo((*this).job_, isolate);
    }
}

impl AsyncCompileJob {
    pub unsafe fn CreateStreamingDecoder(this: *mut Self) -> shared_ptr<StreamingDecoder, *mut StreamingDecoder> {
        shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::op_assign_StreamingDecoder_a862(
            &raw mut (*this).stream_,
            &mut rt::scoped(StreamingDecoder::Create(unique_ptr_StreamingProcessor::__Cr_new_T_192_5224d::<
                AsyncStreamingProcessor,
            >(
                &mut rt::scoped(make_unique_AsyncStreamingProcessor_0(this)).0
            )))
            .0,
        );
        shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::__Cr_new_T_d58d3((*this).stream_)
    }

    pub unsafe fn dtor(this: *mut Self) {
        // Note: This destructor always runs on the foreground thread of the isolate.
        rt::check!((*this).prepared_for_removal_, V8_Fatal, c"prepared_for_removal_");
        if !(*this).isolate_specific_info_.isolate_.is_null() {
            GlobalHandles::Destroy((*this).isolate_specific_info_.native_context_.base.location());
            GlobalHandles::Destroy((*this).isolate_specific_info_.incumbent_context_.base.location());
        }
        shared_ptr::<StreamingDecoder, *mut StreamingDecoder>::dtor(&raw mut (*this).stream_);
        CancelableTaskManager::dtor(&raw mut (*this).background_task_manager_);
        unique_ptr_CompileStep::__Cr_dtor_fb2c4(&raw mut (*this).step_);
        DelayedCounterUpdates::dtor(&raw mut (*this).delayed_counters_);
        shared_ptr::<NativeModule, *mut NativeModule>::dtor(&raw mut (*this).new_native_module_);
        shared_ptr::<CompilationResultResolver, *mut CompilationResultResolver>::dtor(&raw mut (*this).resolver_);
        UniqueArray::<u8, *const u8>::base_dtor_e54b7(&raw mut (*this).bytes_copy_);
        CompileTimeImports::dtor(&raw mut (*this).compile_imports_);
        AsyncCompileJob_IsolateSpecificInfo::dtor(&raw mut (*this).isolate_specific_info_);
    }

    pub unsafe fn CreateNativeModule(
        this: *mut Self,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        code_size_estimate: usize,
    ) {
        let _module = rt::guard(&raw mut module);
        {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, shared_ptr<NativeModule, *mut NativeModule>);
            *t_2.p() = WasmEngine::NewUnownedNativeModule(
                GetWasmEngine(),
                (*this).enabled_features_,
                (*this).detected_features_,
                {
                    CompileTimeImports::wasm_ctor_CompileTimeImports_ref_a7bfb(
                        t_1.p(),
                        &raw const (*this).compile_imports_,
                    );
                    t_1.live()
                },
                shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_9d0fb(&raw mut module),
                code_size_estimate,
            );
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_9eac1(
                &raw mut (*this).new_native_module_,
                t_2.live(),
            );
        }
        {
            rt::temp!(t_3, UniqueArray<u8, *const u8>);
            NativeModule::SetWireBytes((*this).new_native_module_.op_arrow(), {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_3.p(), &raw mut (*this).bytes_copy_);
                t_3.live()
            });
        }
        CompilationState::set_compilation_id(
            NativeModule::compilation_state((*this).new_native_module_.op_arrow()),
            (*this).compilation_id_,
        );
    }

    /// Return the module (cached or freshly allocated) and true for cache hit,
    /// false for cache miss.
    pub unsafe fn GetOrCreateNativeModule(
        this: *mut Self,
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        code_size_estimate: usize,
    ) -> tuple_shared_ptr_NativeModule_bool {
        let _module = rt::guard(&raw mut module);
        let mut cached_native_module = WasmEngine::MaybeGetNativeModule(
            GetWasmEngine(),
            (*this).wire_bytes_.module_bytes(),
            (*this).enabled_features_,
            &raw const (*this).compile_imports_,
        );
        let _cached_native_module = rt::guard(&raw mut cached_native_module);
        if cached_native_module.__Cr_to_bool_const_8afed() {
            return tuple_shared_ptr_NativeModule_bool::new_df03(cached_native_module, &mut true);
        }
        Self::CreateNativeModule(
            this,
            shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_9d0fb(&raw mut module),
            code_size_estimate,
        );
        tuple_shared_ptr_NativeModule_bool::new_df03((*this).new_native_module_, &mut false)
    }

    /// {FinishCompile} and {Failed} invalidate the {AsyncCompileJob}, so we only
    /// allow to call them on r-value references to make this clear at call sites.
    /// This function assumes that it is executed in a HandleScope, and that a
    /// context is set on the isolate.
    pub unsafe fn FinishCompile(
        this: *mut Self,
        mut native_module: shared_ptr<NativeModule, *mut NativeModule>,
        deserialized_module_object: DirectHandle<WasmModuleObject>,
        cache_hit: bool,
    ) {
        let _native_module = rt::guard(&raw mut native_module);
        Self::PrepareForRemoval(this);
        let _job = rt::scoped(WasmEngine::RemoveCompileJob(GetWasmEngine(), this));
        let isolate = (*this).isolate_specific_info_.isolate_;
        WasmEngine::UseNativeModuleInIsolate(GetWasmEngine(), native_module.get(), isolate);
        if (*this).stream_.__Cr_to_bool_const_8afed() {
            StreamingDecoder::NotifyNativeModuleCreated((*this).stream_.op_arrow(), &raw const native_module);
        }
        let module = NativeModule::module(native_module.op_arrow());
        let compilation_state =
            local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(native_module.op_arrow()));
        // Update the compilation state with feature detected during module decoding
        // and (potentially) validation. We will publish all features below, in the
        // current isolate, so ignore the return value here.
        {
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<WasmDetectedFeatures>(
                &mut CompilationStateImpl::UpdateDetectedFeatures(compilation_state, (*this).detected_features_),
            )];
        }
        // If experimental PGO via files is enabled, load profile information now that
        // we have all wire bytes and know that the module is valid.
        if (*v8_flags.p()).wasm_pgo_from_file.to_bool() {
            let mut pgo_info = LoadProfileFromFile(module, NativeModule::wire_bytes(native_module.op_arrow()));
            let _pgo_info = rt::guard(&raw mut pgo_info);
            if pgo_info.to_bool() {
                CompilationStateImpl::ApplyPgoInfoLate(compilation_state, pgo_info.get());
            }
        }
        let mut module_object = deserialized_module_object;
        let is_after_deserialization = !deserialized_module_object.is_null();
        if !is_after_deserialization {
            // Prepare runtime objects.
            let source_url: basic_string_view<i8, char_traits_i8> = if (*this).stream_.__Cr_to_bool_const_8afed() {
                string::to_string_view(StreamingDecoder::url((*this).stream_.op_arrow()))
            } else {
                basic_string_view::<i8, char_traits_i8>::new()
            };
            let script = WasmEngine::GetOrCreateScript(GetWasmEngine(), isolate, &raw const native_module, source_url);
            module_object = WasmModuleObject::New(isolate, script, MaybeDirectHandle::<Map>::new());
        }
        // We should only get here if compilation succeeded.
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<StreamingDecoder>(
                (*this).stream_,
                std::ptr::null_mut::<rt::c_void>(),
            ),
            cached: cache_hit,
            deserialized: is_after_deserialization,
            lazy: (*v8_flags.p()).wasm_lazy_compilation.to_bool(),
            success: true,
            code_size_in_bytes: NativeModule::generated_code_size(native_module.op_arrow()),
            liftoff_bailout_count: NativeModule::liftoff_bailout_count(native_module.op_arrow()),
            wall_clock_duration_in_us: -1,
        };
        if !(*this).start_time_.base.IsNull() {
            let counters = Isolate::counters(isolate);
            // We will only have a compilation time if we did not get the module from
            // cache and if there was a code section.
            if !(*this).compilation_finished_time_.base.IsNull() {
                let compile_time = (*this).compilation_finished_time_.base.op_sub_TimeTicks((*this).start_time_);
                let histogram: *mut TimedHistogram = if (*this).stream_.__Cr_to_bool_const_8afed() {
                    Counters::wasm_streaming_compile_wasm_module_time(counters)
                } else {
                    Counters::wasm_async_compile_wasm_module_time(counters)
                };
                TimedHistogram::AddTimedSample(histogram, compile_time);
            }
            let finish_time = TimeTicks::Now().base.op_sub_TimeTicks((*this).start_time_);
            // For streaming compilation, we distinguish between "compile time" and
            // "finish time" which in particular includes waiting for the download to
            // finish (but also e.g. lookup in the native module cache).
            if (*this).stream_.__Cr_to_bool_const_8afed() {
                TimedHistogram::AddTimedSample(Counters::wasm_streaming_finish_wasm_module_time(counters), finish_time);
            }
            // The UKM event reports the full time until the module is ready.
            compile_event.wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const finish_time);
        }
        DelayedCounterUpdates::Publish(&raw mut (*this).delayed_counters_, isolate);
        let context_id = Isolate::GetOrRegisterRecorderContextId(
            isolate,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        );
        Recorder::AddMainThreadEvent_WasmModuleCompiled(
            (*Isolate::metrics_recorder(isolate)).op_arrow(),
            &raw const compile_event,
            context_id,
        );
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if __optional_storage_base_WasmModuleDecoded::__Cr_has_value_const_8f61d(
            &raw const (*this).decoding_metrics_event_.base.base.base.base.base,
        ) {
            Recorder::AddMainThreadEvent_WasmModuleDecoded(
                (*Isolate::metrics_recorder(isolate)).op_arrow(),
                __Cr_optional_695cf::<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>::__Cr_value_5a4c3(
                    &raw mut (*this).decoding_metrics_event_,
                ),
                context_id,
            );
        }
        // Finish the wasm script now and make it public to the debugger.
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            WasmModuleObject::script(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let sourcemap_symbol = *__Cr_array_b7f31::<WasmDebugSymbols, 3>::op_index_const(
            &raw const (*module).debug_symbols,
            WasmDebugSymbols::SourceMap as usize,
        );
        if sourcemap_symbol.type_ != WasmDebugSymbols::None_ && !sourcemap_symbol.external_url.is_empty() {
            let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(native_module.op_arrow()));
            let external_url = ModuleWireBytes::GetNameOrNull(&raw const wire_bytes, sourcemap_symbol.external_url);
            let src_map_str = MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(Factory::NewStringFromUtf8(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8>::new_T(external_url.data(), external_url.size()),
                allocation_type::kOld,
            ));
            Script::set_source_mapping_url(
                script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Object::new_TaggedImpl_1_usize(
                    src_map_str.ToHandleChecked().internal_op_deref_const_6bcd5().base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        Debug::OnAfterCompile(Isolate::debug(isolate), script);
        // Publish the detected features in this isolate, once initial compilation
        // is done. Validate should have detected all features.
        PublishDetectedFeatures(CompilationStateImpl::detected_features(compilation_state), isolate, true);
        // Also publish any delayed counter updates in the isolate.
        DelayedCounterUpdates::Publish(NativeModule::counter_updates(native_module.op_arrow()), isolate);
        // We might need debug code for the module, if the debugger was enabled while
        // streaming compilation was running. Since handling this while compiling via
        // streaming is tricky, we just remove all code which may have been generated,
        // and compile debug code lazily.
        if NativeModule::IsInDebugState(native_module.op_arrow()) {
            rt::local!(ref_scope, WasmCodeRefScope);
            WasmCodeRefScope::ctor(ref_scope);
            let _ref_scope = rt::guard(ref_scope);
            NativeModule::RemoveCompiledCode(
                native_module.op_arrow(),
                native_module_remove_filter::kRemoveNonDebugCode,
            );
        }
        // Finally, log all generated code (it does not matter if this happens
        // repeatedly in case the script is shared).
        NativeModule::LogWasmCodes(native_module.op_arrow(), isolate, script);
        {
            // We have to make sure that an "incumbent context" is available in case the
            // module's start function calls out to Blink.
            let backup_incumbent_context =
                Utils::ToLocal_Handle_NativeContext((*this).isolate_specific_info_.incumbent_context_);
            rt::local!(incumbent, Context_BackupIncumbentScope);
            Context_BackupIncumbentScope::ctor(incumbent, backup_incumbent_context);
            let _incumbent = rt::guard(incumbent);
            let this_1 = (*this).resolver_.op_arrow();
            ((**(this_1 as *const *const CompilationResultResolver_vtable)).OnCompilationSucceeded)(
                this_1,
                rt::same_bytes(module_object),
            );
        }
    }

    pub unsafe fn Failed(this: *mut Self, failure_reason: basic_string_view<i8, char_traits_i8>) {
        Self::PrepareForRemoval(this);
        // {job} keeps the {this} pointer alive.
        let mut job = WasmEngine::RemoveCompileJob(GetWasmEngine(), this);
        let _job = rt::guard(&raw mut job);
        let isolate = (*this).isolate_specific_info_.isolate_;
        if (*this).new_native_module_.__Cr_to_bool_const_8afed() {
            // Publish any delayed counter updates for the "unfinished" native module in
            // the isolate.
            DelayedCounterUpdates::Publish(
                NativeModule::counter_updates((*this).new_native_module_.op_arrow()),
                isolate,
            );
        }
        if Isolate::HasCrashKeyStringCallbacks(isolate) {
            // Crash keys allocated via the embedder callback are process-wide and never
            // freed, while mutating a single CrashKey across threads requires external
            // synchronization (e.g. Crashpad's StringAnnotation::Set).
            let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(
                AsyncCompileJob_Failed_crash_key_mutex.p(),
            )));
            if AsyncCompileJob_Failed_crash_key_guard.begin() {
                *AsyncCompileJob_Failed_crash_key.p() = Isolate::AllocateCrashKeyString(
                    isolate,
                    c"v8-wasm-streaming-error".as_ptr(),
                    crash_key_size::Size1024,
                );
                AsyncCompileJob_Failed_crash_key_guard.end();
            }
            Isolate::SetCrashKeyString(isolate, *AsyncCompileJob_Failed_crash_key.p(), failure_reason);
        }
        // Revalidate the whole module to produce a deterministic error message.
        let kValidate = true;
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::local!(result, Result__shared_ptr_WasmModule);
        DecodeWasmModule(
            result,
            (*this).enabled_features_,
            (*this).wire_bytes_.module_bytes(),
            kValidate,
            &raw mut unused_detected_features,
        );
        let _result = rt::guard(result);
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, (*this).api_method_name_);
        let _thrower = rt::guard(thrower);
        if Result__shared_ptr_WasmModule::failed(result) {
            ErrorThrower::CompileFailed(thrower, Result__shared_ptr_WasmModule::error(result));
        } else {
            // The only possible reason why {result} might be okay is if the failure
            // was due to compile-time imports checking.
            rt::check!(
                !CompileTimeImports::empty(&raw const (*job.op_arrow()).compile_imports_),
                V8_Fatal,
                c"!job->compile_imports_.empty()"
            );
            rt::local!(error, WasmError);
            ValidateAndSetBuiltinImports(
                error,
                (*Result__shared_ptr_WasmModule::value_const(result)).get(),
                (*this).wire_bytes_.module_bytes(),
                &raw const (*job.op_arrow()).compile_imports_,
                &raw mut unused_detected_features,
            );
            let _error = rt::guard(error);
            rt::check!(WasmError::has_error(error), V8_Fatal, c"error.has_error()");
            ErrorThrower::CompileError(
                thrower,
                c"%s".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295(WasmError::message(error))),
            );
        }
        let mut compile_event = WasmModuleCompiled {
            async_: true,
            streamed: !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<StreamingDecoder>(
                (*this).stream_,
                std::ptr::null_mut::<rt::c_void>(),
            ),
            cached: false,
            deserialized: false,
            lazy: (*v8_flags.p()).wasm_lazy_compilation.to_bool(),
            success: false,
            code_size_in_bytes: 0,
            liftoff_bailout_count: 0,
            wall_clock_duration_in_us: -1,
        };
        if !(*this).start_time_.base.IsNull() {
            let duration = TimeTicks::Now().base.op_sub_TimeTicks((*this).start_time_);
            compile_event.wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const duration);
        }
        let context_id = Isolate::GetOrRegisterRecorderContextId(
            isolate,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
        );
        Recorder::AddMainThreadEvent_WasmModuleCompiled(
            (*Isolate::metrics_recorder(isolate)).op_arrow(),
            &raw const compile_event,
            context_id,
        );
        // If we have a decoding metrics event (from non-streaming compilation),
        // publish it now.
        if __optional_storage_base_WasmModuleDecoded::__Cr_has_value_const_8f61d(
            &raw const (*this).decoding_metrics_event_.base.base.base.base.base,
        ) {
            Recorder::AddMainThreadEvent_WasmModuleDecoded(
                (*Isolate::metrics_recorder(isolate)).op_arrow(),
                __Cr_optional_695cf::<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>::__Cr_value_5a4c3(
                    &raw mut (*this).decoding_metrics_event_,
                ),
                context_id,
            );
        }
        DelayedCounterUpdates::Publish(&raw mut (*job.op_arrow()).delayed_counters_, isolate);
        let this_1 = (*this).resolver_.op_arrow();
        ((**(this_1 as *const *const CompilationResultResolver_vtable)).OnCompilationFailed)(
            this_1,
            rt::same_bytes(DirectHandle::<JSAny>::new_T_669::<JSObject>(ErrorThrower::Reify(thrower))),
        );
    }
}

/// Crash keys allocated via the embedder callback are process-wide and never
/// freed, while mutating a single CrashKey across threads requires external
/// synchronization (e.g. Crashpad's StringAnnotation::Set).
pub static AsyncCompileJob_Failed_crash_key_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static AsyncCompileJob_Failed_crash_key: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static AsyncCompileJob_Failed_crash_key_guard: rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_CompilationStateCallback {
    pub base: CompilationEventCallback,
    pub job_: *mut AsyncCompileJob,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_CompilationStateCallback_vtable {
    pub destroy: unsafe fn(*mut AsyncCompileJob_CompilationStateCallback),
    pub delete: unsafe fn(*mut AsyncCompileJob_CompilationStateCallback),
    pub call: unsafe fn(*mut AsyncCompileJob_CompilationStateCallback, CompilationEvent),
    pub release_after_final_event:
        unsafe fn(*mut AsyncCompileJob_CompilationStateCallback) -> CompilationEventCallback_ReleaseAfterFinalEvent,
}

pub static AsyncCompileJob_CompilationStateCallback_VTABLE: rt::Const<(
    rt::VTable<AsyncCompileJob_CompilationStateCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsyncCompileJob_CompilationStateCallback_vtable {
        destroy: AsyncCompileJob_CompilationStateCallback::dtor,
        delete: |p0| unsafe {
            AsyncCompileJob_CompilationStateCallback::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        call: AsyncCompileJob_CompilationStateCallback::call,
        release_after_final_event: |p0| unsafe {
            CompilationEventCallback::release_after_final_event(p0 as *mut CompilationEventCallback)
        },
    },
},));

impl AsyncCompileJob_CompilationStateCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompilationEventCallback::dtor(this as *mut CompilationEventCallback); }

    #[inline]
    pub unsafe fn new(job: *mut AsyncCompileJob) -> Self {
        let mut this = Self { base: CompilationEventCallback::new(), job_: job };
        this.base.vptr = &raw const AsyncCompileJob_CompilationStateCallback_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, event: CompilationEvent) {
        match event {
            compilation_event::kFinishedBlockingCompilation => {
                if TimeTicks::IsHighResolution() {
                    (*(*this).job_).compilation_finished_time_ = TimeTicks::Now();
                }
                if AsyncCompileJob::DecrementAndCheckFinisherCount((*this).job_) {
                    // Install the native module in the cache, or reuse a conflicting one.
                    let mut final_native_module = WasmEngine::UpdateNativeModuleCache(
                        GetWasmEngine(),
                        false,
                        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3(
                            (*(*this).job_).new_native_module_,
                        ),
                        (*(*this).job_).isolate_specific_info_.isolate_,
                    );
                    let _final_native_module = rt::guard(&raw mut final_native_module);
                    AsyncCompileJob::DoSync_f57b((*this).job_, &raw mut final_native_module);
                }
            }
            compilation_event::kFinishedCompilationChunk => {}
            compilation_event::kFailedCompilation => {
                if AsyncCompileJob::DecrementAndCheckFinisherCount((*this).job_) {
                    &mut rt::scoped(WasmEngine::UpdateNativeModuleCache(
                        GetWasmEngine(),
                        true,
                        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3(
                            (*(*this).job_).new_native_module_,
                        ),
                        (*(*this).job_).isolate_specific_info_.isolate_,
                    ))
                    .0 as *mut shared_ptr<NativeModule, *mut NativeModule>;
                    AsyncCompileJob::DoSync::<32>(
                        (*this).job_,
                        c"CompilationStateCallback failed".as_ptr() as *const [i8; 32],
                    );
                }
            }
            _ => {}
        }
    }
}

impl AsyncCompileJob {
    pub unsafe fn StartForegroundTask(this: *mut Self) {
        let mut new_task = make_unique_CompileTask_0(this, true);
        let _new_task = rt::guard(&raw mut new_task);
        (*this).pending_foreground_task_ = new_task.get();
        // Foreground compilation can invoke JavaScript callbacks and must not run
        // nested inside an API interrupt.
        TaskRunner::PostNonNestableTask(
            (*this).isolate_specific_info_.foreground_task_runner_.op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_CompileTask_84f9(&raw mut new_task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fa411.p() }),
        );
    }

    pub unsafe fn CancelPendingForegroundTask(this: *mut Self) {
        if (*this).pending_foreground_task_.is_null() {
            return;
        }
        AsyncCompileJob_CompileTask::Cancel((*this).pending_foreground_task_);
        (*this).pending_foreground_task_ = std::ptr::null_mut::<AsyncCompileJob_CompileTask>();
    }

    pub unsafe fn StartBackgroundTask(this: *mut Self) {
        let mut task = make_unique_CompileTask_0(this, false);
        let _task = rt::guard(&raw mut task);
        // If --wasm-num-compilation-tasks=0 is passed, do only spawn foreground
        // tasks. This is used to make timing deterministic.
        if (*v8_flags.p()).wasm_num_compilation_tasks.to_i32() > 0 {
            Platform::PostTaskOnWorkerThread(
                V8::GetCurrentPlatform(),
                task_priority::kUserBlocking,
                __Cr_unique_ptr_Task_abff1::new_CompileTask_84f9(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_afcf8.p() }),
            );
        } else {
            TaskRunner::PostTask(
                (*this).isolate_specific_info_.foreground_task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_CompileTask_84f9(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41fb4.p() }),
            );
        }
    }

    /// Switches to the compilation step {Step} and starts a foreground task to
    /// execute it.
    pub unsafe fn DoSync<const N: usize>(this: *mut Self, args: *const [i8; N]) {
        Self::NextStep::<N>(this, args);
        Self::StartForegroundTask(this);
    }

    /// Switches to the compilation step {Step} but does not start a task to
    /// execute it.
    pub unsafe fn NextStep<const N: usize>(this: *mut Self, args: *const [i8; N]) {
        {
            rt::temp!(t_2, string);
            let p_1 = rt::operator_new(size_of::<AsyncCompileJob_Fail>()) as *mut AsyncCompileJob_Fail;
            string::ctor_0(t_2.p(), args as *const i8, rt::zeroed!(allocator<i8>));
            AsyncCompileJob_Fail::ctor(p_1, t_2.live());
            unique_ptr_CompileStep::reset_CompileStep_ptr(
                &raw mut (*this).step_,
                p_1 as *mut AsyncCompileJob_CompileStep,
            );
        }
    }

    pub unsafe fn DoSync_Fail_string(this: *mut Self, args: *mut string) {
        Self::NextStep_Fail_string(this, args);
        Self::StartForegroundTask(this);
    }

    pub unsafe fn DoSync_2b9c(
        this: *mut Self,
        args: *mut shared_ptr<NativeModule, *mut NativeModule>,
        args_2: *mut Handle<WasmModuleObject>,
    ) {
        Self::NextStep_129b(this, args, args_2);
        Self::StartForegroundTask(this);
    }

    pub unsafe fn DoSync_f57b(this: *mut Self, args: *mut shared_ptr<NativeModule, *mut NativeModule>) {
        Self::NextStep_e037(this, args);
        Self::StartForegroundTask(this);
    }

    /// Switches to the compilation step {Step} and starts a background task to
    /// execute it.
    pub unsafe fn DoAsync_DecodeModule(this: *mut Self) {
        Self::NextStep_DecodeModule(this);
        Self::StartBackgroundTask(this);
    }

    pub unsafe fn DoAsync_2400(
        this: *mut Self,
        args: *mut shared_ptr<WasmModule, *mut WasmModule>,
        args_2: *mut bool,
        args_3: *mut bool,
        args_4: *mut usize,
    ) {
        Self::NextStep_74d0(this, args, args_2, args_3, args_4);
        Self::StartBackgroundTask(this);
    }

    pub unsafe fn NextStep_DecodeModule(this: *mut Self) {
        unique_ptr_CompileStep::reset_CompileStep_ptr(
            &raw mut (*this).step_,
            rt::new_at(
                rt::operator_new(size_of::<AsyncCompileJob_DecodeModule>()) as *mut AsyncCompileJob_DecodeModule,
                AsyncCompileJob_DecodeModule::new(),
            ) as *mut AsyncCompileJob_CompileStep,
        );
    }

    pub unsafe fn NextStep_Fail_string(this: *mut Self, args: *mut string) {
        {
            rt::temp!(t_2, string);
            let p_1 = rt::operator_new(size_of::<AsyncCompileJob_Fail>()) as *mut AsyncCompileJob_Fail;
            string::__Cr_ctor_string_ref_c350e(t_2.p(), args);
            AsyncCompileJob_Fail::ctor(p_1, t_2.live());
            unique_ptr_CompileStep::reset_CompileStep_ptr(
                &raw mut (*this).step_,
                p_1 as *mut AsyncCompileJob_CompileStep,
            );
        }
    }

    pub unsafe fn NextStep_129b(
        this: *mut Self,
        args: *mut shared_ptr<NativeModule, *mut NativeModule>,
        args_2: *mut Handle<WasmModuleObject>,
    ) {
        unique_ptr_CompileStep::reset_CompileStep_ptr(
            &raw mut (*this).step_,
            rt::new_at(
                rt::operator_new(size_of::<AsyncCompileJob_FinishCompilation>())
                    as *mut AsyncCompileJob_FinishCompilation,
                AsyncCompileJob_FinishCompilation::new(
                    shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(args),
                    *args_2,
                ),
            ) as *mut AsyncCompileJob_CompileStep,
        );
    }

    pub unsafe fn NextStep_e037(this: *mut Self, args: *mut shared_ptr<NativeModule, *mut NativeModule>) {
        unique_ptr_CompileStep::reset_CompileStep_ptr(
            &raw mut (*this).step_,
            rt::new_at(
                rt::operator_new(size_of::<AsyncCompileJob_FinishCompilation>())
                    as *mut AsyncCompileJob_FinishCompilation,
                AsyncCompileJob_FinishCompilation::new(
                    shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(args),
                    Handle::<WasmModuleObject>::new(),
                ),
            ) as *mut AsyncCompileJob_CompileStep,
        );
    }

    pub unsafe fn NextStep_74d0(
        this: *mut Self,
        args: *mut shared_ptr<WasmModule, *mut WasmModule>,
        args_2: *mut bool,
        args_3: *mut bool,
        args_4: *mut usize,
    ) {
        unique_ptr_CompileStep::reset_CompileStep_ptr(
            &raw mut (*this).step_,
            rt::new_at(
                rt::operator_new(size_of::<AsyncCompileJob_PrepareNativeModule>())
                    as *mut AsyncCompileJob_PrepareNativeModule,
                AsyncCompileJob_PrepareNativeModule::new(
                    shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_418_96f2b(args),
                    *args_2,
                    *args_3,
                    *args_4,
                ),
            ) as *mut AsyncCompileJob_CompileStep,
        );
    }
}

/// ==========================================================================
/// Step 1: (async) Decode the module.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_DecodeModule {
    pub base: AsyncCompileJob_CompileStep,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_DecodeModule_vtable {
    pub destroy: unsafe fn(*mut AsyncCompileJob_DecodeModule),
    pub delete: unsafe fn(*mut AsyncCompileJob_DecodeModule),
    pub RunInForeground: unsafe fn(*mut AsyncCompileJob_DecodeModule, *mut AsyncCompileJob),
    pub RunInBackground: unsafe fn(*mut AsyncCompileJob_DecodeModule, *mut AsyncCompileJob),
}

pub static AsyncCompileJob_DecodeModule_VTABLE: rt::Const<(rt::VTable<AsyncCompileJob_DecodeModule_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompileJob_DecodeModule_vtable {
            destroy: AsyncCompileJob_DecodeModule::dtor,
            delete: |p0| unsafe {
                AsyncCompileJob_DecodeModule::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunInForeground: |p0, p1| unsafe {
                AsyncCompileJob_CompileStep::RunInForeground(p0 as *mut AsyncCompileJob_CompileStep, p1)
            },
            RunInBackground: AsyncCompileJob_DecodeModule::RunInBackground,
        },
    },));

impl AsyncCompileJob_DecodeModule {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: AsyncCompileJob_CompileStep::new() };
        this.base.vptr = &raw const AsyncCompileJob_DecodeModule_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AsyncCompileJob_CompileStep::dtor(this as *mut AsyncCompileJob_CompileStep); }

    #[inline]
    pub unsafe fn RunInBackground(this: *mut Self, job: *mut AsyncCompileJob) {
        // Decode the module bytes.
        if FlagValues::trace_wasm_compiler.to_bool() {
            PrintF(c"(1) Decoding module...\n".as_ptr(), rt::va!());
        }
        let enabled_features = (*job).enabled_features_;
        // This is where async (non-streaming) compilations validate function
        // bodies. See {DecodeWasmModule} for an overview.
        rt::local!(result, Result__shared_ptr_WasmModule);
        DecodeWasmModule_DelayedCounterUpdates_ptr(
            result,
            enabled_features,
            (*job).wire_bytes_.module_bytes(),
            true,
            &raw mut (*job).delayed_counters_,
            &raw mut (*job).decoding_metrics_event_,
            decoding_method::kAsync,
            &raw mut (*job).detected_features_,
        );
        let _result = rt::guard(result);
        if Result__shared_ptr_WasmModule::ok(result) {
            let mut module = (*Result__shared_ptr_WasmModule::value_const(result)).get() as *const WasmModule;
            {
                rt::local!(error, WasmError);
                ValidateAndSetBuiltinImports(
                    error,
                    module,
                    (*job).wire_bytes_.module_bytes(),
                    &raw const (*job).compile_imports_,
                    &raw mut (*job).detected_features_,
                );
                let _error = rt::guard(error);
                if WasmError::to_bool(error) {
                    {
                        rt::temp!(t_2, WasmError);
                        rt::temp!(t_1, Result__shared_ptr_WasmModule);
                        Result__shared_ptr_WasmModule::wasm_ctor_WasmError_9a80f(t_1.p(), {
                            WasmError::wasm_ctor_WasmError_ref_44398(t_2.p(), error);
                            t_2.live()
                        });
                        Result__shared_ptr_WasmModule::op_assign(result, t_1.live());
                    }
                }
            }
        }
        if Result__shared_ptr_WasmModule::failed(result) {
            // Decoding failure; reject the promise and clean up.
            {
                rt::temp!(t_3, string);
                op_add_i8_char_traits_i8_allocator_i8(
                    t_3.p(),
                    c"DecodeModule: ".as_ptr(),
                    WasmError::message(Result__shared_ptr_WasmModule::error_const(result)),
                );
                AsyncCompileJob::DoSync_Fail_string(job, t_3.live());
            }
        } else {
            // Decode passed.
            let mut module = shared_ptr::<WasmModule, *mut WasmModule>::__Cr_new_T_8c1f9(
                Result__shared_ptr_WasmModule::value(result),
            );
            let _module = rt::guard(&raw mut module);
            let mut code_size_estimate = WasmCodeManager::EstimateNativeModuleCodeSize(module.get());
            // start_compilation
            // functions_are_validated
            AsyncCompileJob::DoAsync_2400(job, &raw mut module, &mut true, &mut true, &raw mut code_size_estimate);
        }
    }
}

/// ==========================================================================
/// Step 2 (async): Allocates NativeModule and potentially starts background
/// compilation.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_PrepareNativeModule {
    pub base: AsyncCompileJob_CompileStep,
    pub module_: shared_ptr<WasmModule, *const WasmModule>,
    pub start_compilation_: bool,
    pub functions_are_validated_: bool,
    pub code_size_estimate_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_PrepareNativeModule_vtable {
    pub destroy: unsafe fn(*mut AsyncCompileJob_PrepareNativeModule),
    pub delete: unsafe fn(*mut AsyncCompileJob_PrepareNativeModule),
    pub RunInForeground: unsafe fn(*mut AsyncCompileJob_PrepareNativeModule, *mut AsyncCompileJob),
    pub RunInBackground: unsafe fn(*mut AsyncCompileJob_PrepareNativeModule, *mut AsyncCompileJob),
}

impl rt::Destroy for AsyncCompileJob_PrepareNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncCompileJob_PrepareNativeModule) {
        AsyncCompileJob_PrepareNativeModule::dtor(this)
    }
}

pub static AsyncCompileJob_PrepareNativeModule_VTABLE: rt::Const<(
    rt::VTable<AsyncCompileJob_PrepareNativeModule_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsyncCompileJob_PrepareNativeModule_vtable {
        destroy: AsyncCompileJob_PrepareNativeModule::dtor,
        delete: |p0| unsafe {
            AsyncCompileJob_PrepareNativeModule::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunInForeground: |p0, p1| unsafe {
            AsyncCompileJob_CompileStep::RunInForeground(p0 as *mut AsyncCompileJob_CompileStep, p1)
        },
        RunInBackground: AsyncCompileJob_PrepareNativeModule::RunInBackground,
    },
},));

impl AsyncCompileJob_PrepareNativeModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const AsyncCompileJob_PrepareNativeModule_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr::<WasmModule, *const WasmModule>::dtor(&raw mut (*this).module_);
        AsyncCompileJob_CompileStep::dtor(this as *mut AsyncCompileJob_CompileStep);
    }

    #[inline]
    pub unsafe fn new(
        mut module: shared_ptr<WasmModule, *const WasmModule>,
        start_compilation: bool,
        functions_are_validated: bool,
        code_size_estimate: usize,
    ) -> Self {
        let _module = rt::guard(&raw mut module);
        let mut this = Self {
            base: AsyncCompileJob_CompileStep::new(),
            module_: shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_9d0fb(&raw mut module),
            start_compilation_: start_compilation,
            functions_are_validated_: functions_are_validated,
            code_size_estimate_: code_size_estimate,
        };
        this.base.vptr = &raw const AsyncCompileJob_PrepareNativeModule_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn RunInBackground(this: *mut Self, job: *mut AsyncCompileJob) {
        if FlagValues::trace_wasm_compiler.to_bool() {
            PrintF(c"(2) Prepare and start compile...\n".as_ptr(), rt::va!());
        }
        let streaming = (*job).wire_bytes_.length() == 0;
        let mut final_native_module = shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_2f63b();
        let _final_native_module = rt::guard(&raw mut final_native_module);
        let mut cache_hit = false;
        if streaming {
            // Streaming compilation already checked for cache hits.
            AsyncCompileJob::CreateNativeModule(
                job,
                shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_d58d3((*this).module_),
                (*this).code_size_estimate_,
            );
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_ad9e7(
                &raw mut final_native_module,
                (*job).new_native_module_,
            );
        } else {
            {
                rt::temp!(t_2, tuple_shared_ptr_NativeModule_bool);
                *t_2.p() = AsyncCompileJob::GetOrCreateNativeModule(
                    job,
                    shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_d58d3((*this).module_),
                    (*this).code_size_estimate_,
                );
                let a_1 = t_2.live();
                tuple_6fd1::op_assign_shared_ptr_NativeModule_bool_0(
                    &mut tie_shared_ptr_NativeModule_bool(&raw mut final_native_module, &raw mut cache_hit),
                    a_1,
                );
            }
        }
        if cache_hit {
            // Finish compilation synchronously.
            // Pass the native module here so we know that this was a cache hit and
            // report this properly in UKM events.
            AsyncCompileJob::DoSync_f57b(job, &raw mut final_native_module);
            return;
        }
        if !streaming && !(*this).functions_are_validated_ {
            // If we are not streaming and did not get a cache hit, we might have hit
            // the path where the streaming decoder got a prefix cache hit, but the
            // module then turned out to be invalid, and we are running it through
            // non-streaming decoding again. In this case, function bodies have not
            // been validated yet (would have happened in the {DecodeModule} phase
            // if we would not come via the non-streaming path). Thus do this now.
            {
                rt::local!(error, WasmError);
                ValidateFunctions(error, final_native_module.op_deref());
                let _error = rt::guard(error);
                if WasmError::to_bool(error) {
                    // Fail compilation synchronously.
                    {
                        rt::temp!(t_3, string);
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_3.p(),
                            c"PrepareNativeModule ValidateFunctions: ".as_ptr(),
                            WasmError::message(error),
                        );
                        AsyncCompileJob::DoSync_Fail_string(job, t_3.live());
                    }
                    return;
                }
            }
        }
        let compilation_state = local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(
            (*job).new_native_module_.op_arrow(),
        ));
        CompilationStateImpl::AddCallback(
            compilation_state,
            unique_ptr_CompilationEventCallback::__Cr_new_T_192_5224d::<AsyncCompileJob_CompilationStateCallback>(
                &mut rt::scoped(make_unique_T_712::<AsyncCompileJob_CompilationStateCallback>(
                    AsyncCompileJob_CompilationStateCallback::new(job),
                ))
                .0,
            ),
        );
        if (*this).start_compilation_ {
            // TODO(13209): Use PGO for async compilation, if available.
            let kNoProfileInformation: *mut ProfileInformation = std::ptr::null_mut::<ProfileInformation>();
            let mut builder = InitializeCompilation(final_native_module.get(), kNoProfileInformation);
            let _builder = rt::guard(&raw mut builder);
            CompilationStateImpl::InitializeCompilationUnits(
                compilation_state,
                unique_ptr_CompilationUnitBuilder::new(&raw mut builder),
            );
            // In single-threaded mode there are no worker tasks that will do the
            // compilation. We call {WaitForCompilationEvent} here so that the current
            // thread participates and finishes the compilation.
            if (*v8_flags.p()).wasm_num_compilation_tasks.to_i32() == 0 || FlagValues::wasm_jitless.to_bool() {
                CompilationStateImpl::WaitForBlockingCompileJob(compilation_state);
            }
        }
    }
}

/// ==========================================================================
/// Step 3 (sync): Compilation finished.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_FinishCompilation {
    pub base: AsyncCompileJob_CompileStep,
    pub final_native_module_: shared_ptr<NativeModule, *mut NativeModule>,
    pub deserialized_module_object_: Handle<WasmModuleObject>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_FinishCompilation_vtable {
    pub destroy: unsafe fn(*mut AsyncCompileJob_FinishCompilation),
    pub delete: unsafe fn(*mut AsyncCompileJob_FinishCompilation),
    pub RunInForeground: unsafe fn(*mut AsyncCompileJob_FinishCompilation, *mut AsyncCompileJob),
    pub RunInBackground: unsafe fn(*mut AsyncCompileJob_FinishCompilation, *mut AsyncCompileJob),
}

pub static AsyncCompileJob_FinishCompilation_VTABLE: rt::Const<
    (rt::VTable<AsyncCompileJob_FinishCompilation_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsyncCompileJob_FinishCompilation_vtable {
        destroy: AsyncCompileJob_FinishCompilation::dtor,
        delete: |p0| unsafe {
            AsyncCompileJob_FinishCompilation::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RunInForeground: AsyncCompileJob_FinishCompilation::RunInForeground,
        RunInBackground: |p0, p1| unsafe {
            AsyncCompileJob_CompileStep::RunInBackground(p0 as *mut AsyncCompileJob_CompileStep, p1)
        },
    },
},));

impl AsyncCompileJob_FinishCompilation {
    #[inline]
    pub unsafe fn new(
        mut final_native_module: shared_ptr<NativeModule, *mut NativeModule>,
        deserialized_module_object: Handle<WasmModuleObject>,
    ) -> Self {
        let _final_native_module = rt::guard(&raw mut final_native_module);
        let mut this = Self {
            base: AsyncCompileJob_CompileStep::new(),
            final_native_module_: shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(
                &raw mut final_native_module,
            ),
            deserialized_module_object_: deserialized_module_object,
        };
        this.base.vptr = &raw const AsyncCompileJob_FinishCompilation_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const AsyncCompileJob_FinishCompilation_VTABLE.0.0.slots as *const rt::Table;
        GlobalHandles::Destroy((*this).deserialized_module_object_.base.location());
        shared_ptr::<NativeModule, *mut NativeModule>::dtor(&raw mut (*this).final_native_module_);
        AsyncCompileJob_CompileStep::dtor(this as *mut AsyncCompileJob_CompileStep);
    }

    #[inline]
    pub unsafe fn RunInForeground(this: *mut Self, job: *mut AsyncCompileJob) {
        if FlagValues::trace_wasm_compiler.to_bool() {
            PrintF(c"(3) Compilation finished\n".as_ptr(), rt::va!());
        }
        let isolate = (*job).isolate_specific_info_.isolate_;
        let mut deserialized_module_object = DirectHandle::<WasmModuleObject>::new();
        if !(*this).deserialized_module_object_.base.is_null() {
            deserialized_module_object = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmModuleObject>(
                (*this).deserialized_module_object_.internal_op_deref_const_a21ff(),
                isolate,
            );
            GlobalHandles::Destroy((*this).deserialized_module_object_.base.location());
            (*this).deserialized_module_object_ = Handle::<WasmModuleObject>::new();
        }
        // Then finalize and publish the generated module.
        // This invalidates the {AsyncCompileJob}.
        let cache_hit = deserialized_module_object.is_null()
            && !op_eq::<NativeModule>((*this).final_native_module_, (*job).new_native_module_);
        AsyncCompileJob::FinishCompile(
            job,
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut (*this).final_native_module_),
            deserialized_module_object,
            cache_hit,
        );
    }
}

/// ==========================================================================
/// Step 4 (sync): Decoding or compilation failed.
/// ==========================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_Fail {
    pub base: AsyncCompileJob_CompileStep,
    pub failure_reason_: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_Fail_vtable {
    pub destroy: unsafe fn(*mut AsyncCompileJob_Fail),
    pub delete: unsafe fn(*mut AsyncCompileJob_Fail),
    pub RunInForeground: unsafe fn(*mut AsyncCompileJob_Fail, *mut AsyncCompileJob),
    pub RunInBackground: unsafe fn(*mut AsyncCompileJob_Fail, *mut AsyncCompileJob),
}

pub static AsyncCompileJob_Fail_VTABLE: rt::Const<(rt::VTable<AsyncCompileJob_Fail_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AsyncCompileJob_Fail_vtable {
            destroy: AsyncCompileJob_Fail::dtor,
            delete: |p0| unsafe {
                AsyncCompileJob_Fail::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RunInForeground: AsyncCompileJob_Fail::RunInForeground,
            RunInBackground: |p0, p1| unsafe {
                AsyncCompileJob_CompileStep::RunInBackground(p0 as *mut AsyncCompileJob_CompileStep, p1)
            },
        },
    },));

impl AsyncCompileJob_Fail {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const AsyncCompileJob_Fail_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_dtor_8796b(&raw mut (*this).failure_reason_);
        AsyncCompileJob_CompileStep::dtor(this as *mut AsyncCompileJob_CompileStep);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, failure_reason: *mut string) {
        *(this as *mut AsyncCompileJob_CompileStep) = AsyncCompileJob_CompileStep::new();
        (*this).base.vptr = &raw const AsyncCompileJob_Fail_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).failure_reason_, failure_reason);
    }

    #[inline]
    pub unsafe fn RunInForeground(this: *mut Self, job: *mut AsyncCompileJob) {
        if FlagValues::trace_wasm_compiler.to_bool() {
            PrintF(c"(4) Async compilation failed.\n".as_ptr(), rt::va!());
        }
        // Fail compilation, invalidating the {AsyncCompileJob}.
        AsyncCompileJob::Failed(job, string::to_string_view(&raw const (*this).failure_reason_));
    }
}

impl AsyncStreamingProcessor {
    pub unsafe fn ctor(this: *mut Self, job: *mut AsyncCompileJob) {
        *(this as *mut StreamingProcessor) = StreamingProcessor::new();
        (*this).base.vptr = &raw const AsyncStreamingProcessor_VTABLE.0.0.slots as *const rt::Table;
        ModuleDecoder::ctor(&raw mut (*this).decoder_, (*job).enabled_features_, &raw mut (*job).detected_features_);
        (*this).job_ = job;
        (*this).compilation_unit_builder_ =
            unique_ptr_CompilationUnitBuilder::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).num_functions_ = 0;
        (*this).prefix_cache_hit_ = false;
        (*this).before_code_section_ = true;
        (*this).validate_functions_job_data_ = ValidateFunctionsStreamingJobData::new();
        (*this).validate_functions_job_handle_ = unique_ptr_JobHandle::new_157();
        (*this).prefix_hasher_ = Hasher::new();
        (*this).owns_cache_entry_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        // When we receive a ContextDisposedNotification before the stream ends,
        // we might still have a running validation job. Terminate that before
        // freeing {validate_functions_job_data_}.
        if (*this).validate_functions_job_handle_.to_bool() {
            let this_1 = (*this).validate_functions_job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Cancel)(this_1);
        }
        if (*this).owns_cache_entry_ {
            WasmEngine::StreamingCompilationFailed(
                GetWasmEngine(),
                (*this).prefix_hasher_.hash(),
                (*(*this).job_).enabled_features_,
                &raw const (*(*this).job_).compile_imports_,
            );
        }
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).validate_functions_job_handle_);
        ValidateFunctionsStreamingJobData::dtor(&raw mut (*this).validate_functions_job_data_);
        unique_ptr_CompilationUnitBuilder::__Cr_dtor_a9feb(&raw mut (*this).compilation_unit_builder_);
        ModuleDecoder::dtor(&raw mut (*this).decoder_);
        StreamingProcessor::dtor(this as *mut StreamingProcessor);
    }

    /// Process the module header.
    pub unsafe fn ProcessModuleHeader(this: *mut Self, bytes: base_Vector_d161b<u8>) -> bool {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"Process module header...\n".as_ptr(), rt::va!());
        }
        ModuleDecoder::DecodeModuleHeader(&raw mut (*this).decoder_, bytes);
        if !ModuleDecoder::ok(&raw const (*this).decoder_) {
            return false;
        }
        // Note: We do not include the magic bytes in the hash; they are constant
        // anyways.
        true
    }

    /// Process all sections except for the code section.
    pub unsafe fn ProcessSection(
        this: *mut Self,
        mut section_code: SectionCode,
        mut bytes: base_Vector_d161b<u8>,
        mut offset: u32,
    ) -> bool {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"Process section %d ...\n".as_ptr(), rt::va!(section_code as i32));
        }
        if (*this).compilation_unit_builder_.to_bool() {
            // We reached a section after the code section, we do not need the
            // compilation_unit_builder_ anymore.
            Self::CommitCompilationUnits(this);
            unique_ptr_CompilationUnitBuilder::reset_CompilationUnitBuilder_ptr(
                &raw mut (*this).compilation_unit_builder_,
                std::ptr::null_mut::<CompilationUnitBuilder>(),
            );
        }
        if (*this).before_code_section_ {
            // Combine section hashes until code section.
            Hasher::AddRange_Vector_const_u8(&raw mut (*this).prefix_hasher_, bytes);
        }
        if section_code == kUnknownSectionCode {
            let bytes_consumed =
                ModuleDecoder::IdentifyUnknownSection(&raw mut (*this).decoder_, bytes, offset, &raw mut section_code);
            if !ModuleDecoder::ok(&raw const (*this).decoder_) {
                return false;
            }
            if section_code == kUnknownSectionCode {
                // Skip unknown sections that we do not know how to handle.
                return true;
            }
            // Remove the unknown section tag from the payload bytes.
            offset = offset.wrapping_add(bytes_consumed as u32);
            bytes = bytes.SubVector(bytes_consumed, bytes.size());
        }
        ModuleDecoder::DecodeSection(&raw mut (*this).decoder_, section_code, bytes, offset);
        ModuleDecoder::ok(&raw const (*this).decoder_)
    }

    /// Start the code section.
    pub unsafe fn ProcessCodeSectionHeader(
        this: *mut Self,
        num_functions: i32,
        functions_mismatch_error_offset: u32,
        mut wire_bytes_storage: shared_ptr<WireBytesStorage, *mut WireBytesStorage>,
        code_section_start: usize,
        code_section_length: usize,
    ) -> bool {
        let _wire_bytes_storage = rt::guard(&raw mut wire_bytes_storage);
        (*this).before_code_section_ = false;
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"Start the code section with %d functions...\n".as_ptr(), rt::va!(num_functions));
        }
        Hasher::Add_u32(&raw mut (*this).prefix_hasher_, code_section_length as u32);
        if !ModuleDecoder::CheckFunctionsCount(
            &raw mut (*this).decoder_,
            num_functions as u32,
            functions_mismatch_error_offset,
        ) {
            return false;
        }
        ModuleDecoder::StartCodeSection(
            &raw mut (*this).decoder_,
            WireBytesRef::new_u32(code_section_start as u32, code_section_length as u32),
        );
        if !WasmEngine::GetStreamingCompilationOwnership(
            GetWasmEngine(),
            (*this).prefix_hasher_.hash(),
            (*(*this).job_).enabled_features_,
            &raw const (*(*this).job_).compile_imports_,
        ) {
            // Known prefix, wait until the end of the stream and check the cache.
            (*this).prefix_cache_hit_ = true;
            return true;
        }
        (*this).owns_cache_entry_ = true;
        // Execute the PrepareAndStartCompile step immediately and not in a separate
        // task.
        let code_size_estimate = WasmCodeManager::EstimateNativeModuleCodeSize_i32(num_functions, code_section_length);
        // start_compilation: false; triggered when we receive the bodies.
        // functions_are_validated: false (bodies not received yet).
        AsyncCompileJob_PrepareNativeModule::RunInBackground(
            &mut rt::scoped(AsyncCompileJob_PrepareNativeModule::new(
                shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_407_63fd7(*ModuleDecoder::shared_module(
                    &raw const (*this).decoder_,
                )),
                false,
                false,
                code_size_estimate,
            ))
            .0,
            (*this).job_,
        );
        let compilation_state = local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(
            (*(*this).job_).new_native_module_.op_arrow(),
        ));
        CompilationStateImpl::SetWireBytesStorage(
            compilation_state,
            shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_new_T_8c1f9(&raw mut wire_bytes_storage),
        );
        // Set outstanding_finishers_ to 2, because both the AsyncCompileJob and the
        // AsyncStreamingProcessor have to finish.
        __atomic_base_i32_0::store(&raw mut (*(*this).job_).outstanding_finishers_.base.base, 2, memory_order_seq_cst);
        // TODO(13209): Use PGO for streaming compilation, if available.
        let kNoProfileInformation: *mut ProfileInformation = std::ptr::null_mut::<ProfileInformation>();
        unique_ptr_CompilationUnitBuilder::op_assign_unique_ptr_CompilationUnitBuilder_ref(
            &raw mut (*this).compilation_unit_builder_,
            &mut rt::scoped(InitializeCompilation((*(*this).job_).new_native_module_.get(), kNoProfileInformation)).0,
        );
        true
    }

    /// Process a function body.
    pub unsafe fn ProcessFunctionBody(this: *mut Self, bytes: base_Vector_d161b<u8>, offset: u32) -> bool {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"Process function body %d ...\n".as_ptr(), rt::va!((*this).num_functions_));
        }
        let func_index = (*ModuleDecoder::module(&raw const (*this).decoder_))
            .num_imported_functions
            .wrapping_add((*this).num_functions_ as u32);
        (*this).num_functions_ = (*this).num_functions_.wrapping_add(1);
        // In case of {prefix_cache_hit} we still need the function body to be
        // decoded. Otherwise a later cache miss cannot be handled.
        // Note: since {decoder_} is a {ModuleDecoder}, it doesn't actually decode
        // or validate the instructions in the function body; it only sets the right
        // {WireBytesRef} on the {WasmFunction}.
        ModuleDecoder::DecodeFunctionBody(&raw mut (*this).decoder_, func_index, bytes.size() as u32, offset);
        if (*this).prefix_cache_hit_ {
            // Don't compile yet if we might have a cache hit.
            return true;
        }
        let module = ModuleDecoder::module(&raw const (*this).decoder_) as *const WasmModule;
        let enabled_features = (*(*this).job_).enabled_features_;
        // For async streaming compilation, we instruct the compile task (if any)
        // to take care of validation. For lazily compiled functions, we create a
        // validation task. See {DecodeWasmModule} for an overview of the function
        // body validation strategy.
        let compilation_state = local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(
            (*(*this).job_).new_native_module_.op_arrow(),
        ));
        let compiled = CompilationStateImpl::InitializeCompilationUnitForSingleFunction(
            compilation_state,
            (*this).compilation_unit_builder_.get(),
            func_index as i32,
            kMustValidate,
        );
        if !compiled {
            if !(*this).validate_functions_job_handle_.to_bool() {
                ValidateFunctionsStreamingJobData::Initialize(
                    &raw mut (*this).validate_functions_job_data_,
                    (*module).num_declared_functions as i32,
                );
                unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                    &raw mut (*this).validate_functions_job_handle_,
                    &mut rt::scoped(Platform::CreateJob(
                        V8::GetCurrentPlatform(),
                        task_priority::kUserVisible,
                        __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ValidateFunctionsStreamingJob>(
                            &mut rt::scoped(make_unique_T_712::<ValidateFunctionsStreamingJob>(
                                ValidateFunctionsStreamingJob::new(
                                    module,
                                    enabled_features,
                                    &raw mut (*this).validate_functions_job_data_,
                                ),
                            ))
                            .0,
                        ),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_aa9c8.p(),
                        }),
                    ))
                    .0,
                );
            }
            // {bytes} is part of a section buffer owned by the streaming decoder. The
            // streaming decoder is held alive by the {AsyncCompileJob}, so we can just
            // use the {bytes} vector as long as the {AsyncCompileJob} is still running.
            ValidateFunctionsStreamingJobData::AddUnit(
                &raw mut (*this).validate_functions_job_data_,
                func_index as i32,
                bytes,
                (*this).validate_functions_job_handle_.get(),
            );
        }
        true
    }

    pub unsafe fn CommitCompilationUnits(this: *mut Self) {
        CompilationUnitBuilder::Commit((*this).compilation_unit_builder_.op_arrow());
    }

    pub unsafe fn OnFinishedChunk(this: *mut Self) {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"FinishChunk...\n".as_ptr(), rt::va!());
        }
        if (*this).compilation_unit_builder_.to_bool() {
            Self::CommitCompilationUnits(this);
        }
    }

    /// Finish the processing of the stream.
    pub unsafe fn OnFinishedStream(this: *mut Self, bytes: *mut UniqueArray<u8, *const u8>, after_error: bool) {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"Finish stream...\n".as_ptr(), rt::va!());
        }
        rt::local!(failure_reason, string);
        string::ctor(failure_reason);
        let _failure_reason = rt::guard(failure_reason);
        rt::local!(module_result, Result__shared_ptr_WasmModule);
        ModuleDecoder::FinishDecoding(module_result, &raw mut (*this).decoder_);
        let _module_result = rt::guard(module_result);
        if Result__shared_ptr_WasmModule::failed(module_result) {
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8(
                    t_1.p(),
                    c"ModuleDecoder: ".as_ptr(),
                    WasmError::message(Result__shared_ptr_WasmModule::error_const(module_result)),
                );
                string::__Cr_op_assign_string_ref_7549b(failure_reason, t_1.live());
            }
        } else if after_error {
            // `after_error` was passed in as true from StreamingDecoder, but
            // ModuleDecoder did not fail (e.g. unexpected EOF or varint error).
            string::op_assign_i8_ptr(failure_reason, c"StreamingDecoder failed".as_ptr());
        }
        if (*this).validate_functions_job_handle_.to_bool() {
            // Wait for background validation to finish, then check if a validation
            // error was found.
            // TODO(13447): Do not block here; register validation as another finisher
            // instead.
            let this_2 = (*this).validate_functions_job_handle_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).Join)(this_2);
            unique_ptr_JobHandle::reset_JobHandle_ptr(
                &raw mut (*this).validate_functions_job_handle_,
                std::ptr::null_mut::<JobHandle>(),
            );
            if __atomic_base_bool_0::to_bool(&raw const (*this).validate_functions_job_data_.found_error.base)
                && string::__Cr_empty_const_672c8(failure_reason)
            {
                string::op_assign_i8_ptr(failure_reason, c"FunctionValidation failed".as_ptr());
            }
            let a_3 = __atomic_base_WasmDetectedFeatures_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).validate_functions_job_data_.detected_features.base,
                memory_order_relaxed,
            )
            .base;
            EnumSet::<WasmDetectedFeature, usize>::op_or_assign(&raw mut (*(*this).job_).detected_features_.base, a_3);
        }
        (*(*this).job_).wire_bytes_ = ModuleWireBytes::new(base_Vector_d161b::<u8>::base_new_T_59_857cb(
            UniqueArray::<u8, *const u8>::base_as_span_const_38485(bytes),
        ));
        UniqueArray::<u8, *const u8>::base_op_assign_T_85_47bdb(&raw mut (*(*this).job_).bytes_copy_, bytes);
        if string::__Cr_empty_const_672c8(failure_reason) {
            let mut detected_imports_features = WasmDetectedFeatures::new();
            // TODO(jkummerow): We should probably do this before creating compilation
            // tasks while processing the code section.
            {
                rt::local!(error, WasmError);
                ValidateAndSetBuiltinImports(
                    error,
                    (*Result__shared_ptr_WasmModule::value_const(module_result)).get(),
                    (*(*this).job_).wire_bytes_.module_bytes(),
                    &raw const (*(*this).job_).compile_imports_,
                    &raw mut detected_imports_features,
                );
                let _error = rt::guard(error);
                if WasmError::to_bool(error) {
                    {
                        rt::temp!(t_4, string);
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_4.p(),
                            c"ValidateBuiltinImports: ".as_ptr(),
                            WasmError::message(error),
                        );
                        string::__Cr_op_assign_string_ref_7549b(failure_reason, t_4.live());
                    }
                } else {
                    EnumSet::<WasmDetectedFeature, usize>::op_or_assign(
                        &raw mut (*(*this).job_).detected_features_.base,
                        detected_imports_features.base,
                    );
                }
            }
        }
        // Record event metrics.
        let mut decode_event = WasmModuleDecoded {
            async_: true,
            streamed: true,
            success: string::__Cr_empty_const_672c8(failure_reason),
            module_size_in_bytes: (*(*this).job_).wire_bytes_.length(),
            function_count: (*this).num_functions_ as usize,
            wall_clock_duration_in_us: -1,
        };
        if !(*(*this).job_).start_time_.base.IsNull() {
            let duration = TimeTicks::Now().base.op_sub_TimeTicks((*(*this).job_).start_time_);
            decode_event.wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const duration);
        }
        let isolate = (*(*this).job_).isolate_specific_info_.isolate_;
        Recorder::AddMainThreadEvent_WasmModuleDecoded(
            (*Isolate::metrics_recorder(isolate)).op_arrow(),
            &raw const decode_event,
            (*(*this).job_).isolate_specific_info_.context_id_,
        );
        if !string::__Cr_empty_const_672c8(failure_reason) {
            if (*this).owns_cache_entry_ {
                // Clean up the temporary cache entry.
                WasmEngine::StreamingCompilationFailed(
                    GetWasmEngine(),
                    (*this).prefix_hasher_.hash(),
                    (*(*this).job_).enabled_features_,
                    &raw const (*(*this).job_).compile_imports_,
                );
                (*this).owns_cache_entry_ = false;
            }
            AsyncCompileJob::DoSync_Fail_string((*this).job_, failure_reason);
            return;
        }
        let mut module = shared_ptr::<WasmModule, *mut WasmModule>::__Cr_new_T_8c1f9(
            Result__shared_ptr_WasmModule::value(module_result),
        );
        let _module = rt::guard(&raw mut module);
        if (*this).prefix_cache_hit_ {
            // Restart as an asynchronous, non-streaming compilation. Most likely
            // {PrepareNativeModule} will get the native module from the cache.
            let mut code_size_estimate = WasmCodeManager::EstimateNativeModuleCodeSize(module.get());
            // start_compilation
            // functions_are_validated_
            AsyncCompileJob::DoAsync_2400(
                (*this).job_,
                &raw mut module,
                &mut true,
                &mut false,
                &raw mut code_size_estimate,
            );
            return;
        }
        // Record the size of the wire bytes and the number of functions. In
        // synchronous and asynchronous (non-streaming) compilation, this happens in
        // {DecodeWasmModule}.
        let module_size_histogram = Counters::wasm_wasm_module_size_bytes(Isolate::counters(isolate));
        Histogram::AddSample(module_size_histogram, (*(*this).job_).wire_bytes_.module_bytes().length());
        let num_functions_histogram = Counters::wasm_functions_per_wasm_module(Isolate::counters(isolate));
        Histogram::AddSample(num_functions_histogram, (*this).num_functions_);
        let mut final_native_module =
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3((*(*this).job_).new_native_module_);
        let _final_native_module = rt::guard(&raw mut final_native_module);
        let mut cache_hit = false;
        if !final_native_module.__Cr_to_bool_const_8afed() {
            // We are processing a WebAssembly module without code section. Create the
            // native module now (would otherwise happen in {PrepareNativeModule} or
            // {ProcessCodeSectionHeader}).
            let kCodeSizeEstimate: usize = 0;
            {
                rt::temp!(t_6, tuple_shared_ptr_NativeModule_bool);
                *t_6.p() = AsyncCompileJob::GetOrCreateNativeModule(
                    (*this).job_,
                    shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_418_96f2b(&raw mut module),
                    kCodeSizeEstimate,
                );
                let a_5 = t_6.live();
                tuple_6fd1::op_assign_shared_ptr_NativeModule_bool_0(
                    &mut tie_shared_ptr_NativeModule_bool(&raw mut final_native_module, &raw mut cache_hit),
                    a_5,
                );
            }
            if !cache_hit {
                // Modules without code sections are not initialized via the normal path
                // (as {ProcessCodeSectionHeader} is never called). Thus initialize
                // compilation progress here.
                CompilationStateImpl::InitializeCompilationProgress(
                    local_Impl_CompilationState_ptr_24dd7(NativeModule::compilation_state(
                        final_native_module.op_arrow(),
                    )),
                    std::ptr::null_mut::<ProfileInformation>(),
                );
            }
        } else {
            {
                rt::temp!(t_7, UniqueArray<u8, *const u8>);
                NativeModule::SetWireBytes(final_native_module.op_arrow(), {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_7.p(), &raw mut (*(*this).job_).bytes_copy_);
                    t_7.live()
                });
            }
        }
        if (*v8_flags.p()).wasm_num_compilation_tasks.to_i32() == 0 || FlagValues::wasm_jitless.to_bool() {
            // In single-threaded mode there are no worker tasks that will do the
            // compilation. We call {WaitForBlockingCompileJob} here so that the current
            // thread participates and finishes the compilation.
            CompilationStateImpl::WaitForBlockingCompileJob(local_Impl_CompilationState_ptr_24dd7(
                NativeModule::compilation_state(final_native_module.op_arrow()),
            ));
        }
        // Only decrement the finisher count *after* setting the wire bytes. The
        // native module needs to be ready to use when the last finisher is done.
        let needs_finish = AsyncCompileJob::DecrementAndCheckFinisherCount((*this).job_);
        if !cache_hit && needs_finish {
            let failed = CompilationState::failed(NativeModule::compilation_state(
                (*(*this).job_).new_native_module_.op_arrow(),
            ));
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_9eac1(
                &raw mut final_native_module,
                &mut rt::scoped(WasmEngine::UpdateNativeModuleCache(
                    GetWasmEngine(),
                    failed,
                    shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3((*(*this).job_).new_native_module_),
                    isolate,
                ))
                .0,
            );
            (*this).owns_cache_entry_ = false;
            if failed {
                AsyncCompileJob::DoSync::<24>((*this).job_, c"CompilationState failed".as_ptr() as *const [i8; 24]);
                return;
            }
        }
        if needs_finish {
            // Always defer completion to a non-nestable foreground task. Embedders
            // such as Blink can call `WasmStreaming::Finish` inside an API interrupt
            // (crbug.com/580857997) or while author script is forbidden via
            // `blink::ScriptForbiddenScope` (which does not set V8's
            // `DisallowJavascriptExecutionScope`, see crbug.com/590127500), where
            // resolving compilation promises or running instantiation JS synchronously
            // on the `Finish` call stack is unsafe.
            AsyncCompileJob::DoSync_f57b((*this).job_, &raw mut final_native_module);
        }
    }

    pub unsafe fn OnAbort(this: *mut Self) {
        if FlagValues::trace_wasm_streaming.to_bool() {
            PrintF(c"Abort stream...\n".as_ptr(), rt::va!());
        }
        if (*this).validate_functions_job_handle_.to_bool() {
            let this_1 = (*this).validate_functions_job_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Cancel)(this_1);
            unique_ptr_JobHandle::reset_JobHandle_ptr(
                &raw mut (*this).validate_functions_job_handle_,
                std::ptr::null_mut::<JobHandle>(),
            );
        }
        if (*this).owns_cache_entry_ {
            // Clean up the temporary cache entry.
            WasmEngine::StreamingCompilationFailed(
                GetWasmEngine(),
                (*this).prefix_hasher_.hash(),
                (*(*this).job_).enabled_features_,
                &raw const (*(*this).job_).compile_imports_,
            );
            (*this).owns_cache_entry_ = false;
        }
        // {Abort} invalidates the {AsyncCompileJob}, which in turn deletes {this}.
        AsyncCompileJob::Abort((*this).job_);
    }

    pub unsafe fn Deserialize(
        this: *mut Self,
        module_bytes: base_Vector_d161b<u8>,
        wire_bytes: *mut UniqueArray<u8, *const u8>,
        can_finish_synchronously: bool,
    ) -> bool {
        let isolate = (*(*this).job_).isolate_specific_info_.isolate_;
        // DeserializeNativeModule assumes that it is executed in a HandleScope, and
        // that a context is set on the isolate.
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(saved_context, SaveAndSwitchContext);
        SaveAndSwitchContext::ctor(
            saved_context,
            isolate,
            internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                (*(*this).job_).isolate_specific_info_.native_context_.internal_op_deref_const_a21ff(),
            ),
        );
        let _saved_context = rt::guard(saved_context);
        // TODO(clemensb): `DeserializeNativeModule` should actually return a
        // `shared_ptr<NativeModule>`.
        let mut module_object = DirectHandle::<WasmModuleObject>::new();
        if !DeserializeNativeModule(
            isolate,
            (*(*this).job_).enabled_features_,
            module_bytes,
            wire_bytes,
            &raw const (*(*this).job_).compile_imports_,
            string::to_string_view(StreamingDecoder::url((*(*this).job_).stream_.op_arrow())),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut module_object)
        {
            return false;
        }
        let mut deserialized_native_module =
            WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _deserialized_native_module = rt::guard(&raw mut deserialized_native_module);
        (*(*this).job_).wire_bytes_ = ModuleWireBytes::new(NativeModule::wire_bytes(
            CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut deserialized_native_module),
        ));
        // Only `WasmModuleCompilation::Finish` sets `can_finish_synchronously`
        // because Node.js (`DeserializeWasmModule`) relies on synchronous completion
        // when cached bytes are accepted, and `WasmModuleCompilation` invokes a C++
        // callback without resolving JS promises or instantiating the module.
        // `WasmStreaming::Finish` (`can_finish_synchronously == false`) must always
        // defer to a non-nestable foreground task because embedders like Blink can
        // call `Finish` inside `blink::ScriptForbiddenScope` without setting V8's
        // `DisallowJavascriptExecutionScope` (crbug.com/590127500), and even
        // `WasmModuleCompilation` must defer inside an API interrupt or
        // `DisallowJavascriptExecutionScope` (crbug.com/580857997).
        if can_finish_synchronously
            && !Isolate::is_executing_api_interrupt(isolate)
            && Isolate::is_javascript_execution_allowed(isolate)
        {
            AsyncCompileJob::FinishCompile(
                (*this).job_,
                CppGCManaged_Ptr::<NativeModule>::internal_as_shared_ptr_8cdcb(&raw mut deserialized_native_module),
                module_object,
                /* cache_hit= */ false,
            );
        } else {
            let mut global_module_object = GlobalHandles::internal_Create_T_19_50ebd::<WasmModuleObject>(
                Isolate::global_handles(isolate),
                module_object.internal_op_deref_const_6bcd5(),
            );
            AsyncCompileJob::DoSync_2b9c(
                (*this).job_,
                &mut rt::scoped(CppGCManaged_Ptr::<NativeModule>::internal_as_shared_ptr_8cdcb(
                    &raw mut deserialized_native_module,
                ))
                .0,
                &raw mut global_module_object,
            );
        }
        true
    }
}

impl CompilationStateImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        native_module: *const shared_ptr<NativeModule, *mut NativeModule>,
        detected_features: WasmDetectedFeatures,
    ) {
        (*this).native_module_ = (*native_module).get();
        (*this).native_module_weak_ = weak_ptr::<NativeModule>::new_T_1172(*native_module);
        (*this).compile_failed_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).compile_cancelled_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        CompilationUnitQueues::ctor(
            &raw mut (*this).compilation_unit_queues_,
            NativeModule::num_imported_functions((*native_module).op_arrow()) as i32,
            NativeModule::num_declared_functions((*native_module).op_arrow()) as i32,
        );
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).blocking_liftoff_compile_job_ = unique_ptr_JobHandle::new_157();
        (*this).nonblocking_compile_job_ = unique_ptr_JobHandle::new_157();
        (*this).compilation_id_ = Self::kInvalidCompilationID;
        (*this).detected_features_ =
            __Cr_atomic_d82f7::<WasmDetectedFeatures, __atomic_base_WasmDetectedFeatures_0>::__Cr_new_T_e4ee5(
                detected_features,
            );
        (*this).wire_bytes_storage_ = shared_ptr::<WireBytesStorage, *mut WireBytesStorage>::__Cr_new_2f63b();
        Mutex::ctor(&raw mut (*this).callbacks_mutex_);
        (*this).callbacks_ = vector_f59a::new();
        (*this).finished_events_ = EnumSet::<u8, i32>::base_new_a428f();
        (*this).outstanding_blocking_units_ = 0;
        (*this).bytes_since_last_chunk_ = 0;
        (*this).compilation_progress_ = UniqueArray::<u8, *mut u8>::base_new_491a7();
        (*this).last_nonblocking_compilation_timestamp_ = TimeTicks::new();
        rt::construct_array(
            &raw mut (*this).publish_state_ as *mut CompilationStateImpl_PublishState,
            rt::len(&raw const (*this).publish_state_),
            |e_1| CompilationStateImpl_PublishState::ctor(e_1),
        );
    }

    /// Call right after the constructor, after the {compilation_state_} field in
    /// the {NativeModule} has been initialized.
    pub unsafe fn InitCompileJob(this: *mut Self) {
        // Create the job, but don't spawn workers yet. This will happen on
        // {NotifyConcurrencyIncrease}.
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
            &raw mut (*this).blocking_liftoff_compile_job_,
            &mut rt::scoped(Platform::CreateJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserVisible,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<BackgroundCompileJob>(
                    &mut rt::scoped(make_unique_8162(
                        (*this).native_module_weak_,
                        &mut kBlockingLiftoff,
                        &mut IsolateGroup::current(),
                    ))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3c4e2.p() }),
            ))
            .0,
        );
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
            &raw mut (*this).nonblocking_compile_job_,
            &mut rt::scoped(Platform::CreateJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserVisible,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<BackgroundCompileJob>(
                    &mut rt::scoped(make_unique_8162(
                        (*this).native_module_weak_,
                        &mut kNonblocking,
                        &mut IsolateGroup::current(),
                    ))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94032.p() }),
            ))
            .0,
        );
    }

    pub unsafe fn CancelCompilation(this: *mut Self, cancellation_policy: CompilationStateImpl_CancellationPolicy) {
        let _callbacks_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
        if cancellation_policy == Self::kCancelInitialCompilation
            && (*this).finished_events_.base_contains_T_const_4261d(compilation_event::kFinishedBlockingCompilation)
        {
            // Initial compilation already finished; cannot be cancelled.
            return;
        }
        // std::memory_order_relaxed is sufficient because no other state is
        // synchronized with |compile_cancelled_|.
        __atomic_base_bool_0::store(&raw mut (*this).compile_cancelled_.base, true, memory_order_relaxed);
        // No more callbacks after abort.
        vector_f59a::__Cr_clear_8463a(&raw mut (*this).callbacks_);
    }

    pub unsafe fn cancelled(this: *const Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).compile_cancelled_.base,
            memory_order_relaxed,
        )
    }

    /// Apply eager tier-up to the initial compilation progress, updating all
    /// internal fields accordingly.
    pub unsafe fn ApplyEagerTierUpToInitialProgress(this: *mut Self, hint_idx: usize) {
        // Get old information.
        let progress = UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
            &raw const (*this).compilation_progress_,
            hint_idx,
        );
        let old_blocking_tier = BitField_ExecutionTier_0_2_u8::base_decode_u8_f8263::<
            { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
            { base_kShift_185f4 },
        >(*progress);
        // Compute new information.
        let new_blocking_tier: ExecutionTier =
            if (*v8_flags.p()).liftoff.to_bool() { execution_tier::kLiftoff } else { execution_tier::kTurbofan };
        let new_nonblocking_tier = execution_tier::kTurbofan;
        *progress = BitField_ExecutionTier_0_2_u8::update_ExecutionTier::<
            { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
            { base_kShift_185f4 },
        >(*progress, new_blocking_tier);
        *progress = BitField_ExecutionTier_2_2_u8::update_ExecutionTier::<
            { BitField_ExecutionTier_2_2_u8::base_kMask_775b0 },
            { base_kShift_e82a8 },
        >(*progress, new_nonblocking_tier);
        // Update counter for outstanding blocking units.
        (*this).outstanding_blocking_units_ = (*this)
            .outstanding_blocking_units_
            .wrapping_add(1i32.wrapping_sub((old_blocking_tier != execution_tier::kNone) as i32));
    }

    /// Apply a compilation priority hint to initial compilation progress,
    /// updating all internal fields accordingly.
    pub unsafe fn ApplyCompilationPriorityToInitialProgress(
        this: *mut Self,
        hint_idx: usize,
        priority: CompilationPriority,
    ) {
        // Get old information.
        let progress = UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
            &raw const (*this).compilation_progress_,
            hint_idx,
        );
        let old_blocking_tier = BitField_ExecutionTier_0_2_u8::base_decode_u8_f8263::<
            { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
            { base_kShift_185f4 },
        >(*progress);
        // Compute new information.
        // Always compile eagerly (blockingly) with Liftoff if a compilation-priority
        // hint is present. Then, if optimization_priority is present and the function
        // is not only executed once, compile with Turbofan in the background.
        let optimization_priority_not_finite = priority.optimization_priority
            >= kOptimizationPriorityExecutedOnceSentinel
            || priority.optimization_priority == kOptimizationPriorityNotSpecifiedSentinel;
        let new_blocking_tier: ExecutionTier =
            if (*v8_flags.p()).liftoff.to_bool() { execution_tier::kLiftoff } else { execution_tier::kTurbofan };
        let new_nonblocking_tier: ExecutionTier = if optimization_priority_not_finite
            || !(*v8_flags.p()).liftoff.to_bool()
            || (*v8_flags.p()).liftoff_only.to_bool()
        {
            execution_tier::kNone
        } else {
            execution_tier::kTurbofan
        };
        *progress = BitField_ExecutionTier_0_2_u8::update_ExecutionTier::<
            { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
            { base_kShift_185f4 },
        >(*progress, new_blocking_tier);
        *progress = BitField_ExecutionTier_2_2_u8::update_ExecutionTier::<
            { BitField_ExecutionTier_2_2_u8::base_kMask_775b0 },
            { base_kShift_e82a8 },
        >(*progress, new_nonblocking_tier);
        // Update counter for outstanding blocking units.
        (*this).outstanding_blocking_units_ = (*this)
            .outstanding_blocking_units_
            .wrapping_add(1i32.wrapping_sub((old_blocking_tier != execution_tier::kNone) as i32));
    }

    /// Use PGO information to choose a better initial compilation progress
    /// (tiering decisions).
    pub unsafe fn ApplyPgoInfoToInitialProgress(this: *mut Self, pgo_info: *mut ProfileInformation) {
        // Functions that were executed in the profiling run are eagerly compiled to
        // Liftoff.
        let module = NativeModule::module((*this).native_module_);
        let range_1 = ProfileInformation::executed_functions(pgo_info);
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            let func_index = *at_1 as i32;
            let progress = UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                &raw const (*this).compilation_progress_,
                declared_function_index(module, func_index) as usize,
            );
            let old_blocking_tier = BitField_ExecutionTier_0_2_u8::base_decode_u8_f8263::<
                { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
                { base_kShift_185f4 },
            >(*progress);
            // If the function is already marked for eager compilation, we are good.
            if old_blocking_tier != execution_tier::kNone {
                continue;
            }
            // Set the blocking tier to Liftoff, so we eagerly compile to Liftoff.
            // TODO(13288): Compile Liftoff code in the background, if lazy compilation
            // is enabled.
            *progress = BitField_ExecutionTier_0_2_u8::update_ExecutionTier::<
                { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
                { base_kShift_185f4 },
            >(*progress, execution_tier::kLiftoff);
            (*this).outstanding_blocking_units_ = (*this).outstanding_blocking_units_.wrapping_add(1);
        }
        // Functions that were tiered up during PGO generation are eagerly compiled to
        // TurboFan (in the background, not blocking instantiation).
        let range_2 = ProfileInformation::tiered_up_functions(pgo_info);
        for at_2 in rt::each(range_2.begin(), range_2.end()) {
            let func_index = *at_2 as i32;
            let progress = UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                &raw const (*this).compilation_progress_,
                declared_function_index(module, func_index) as usize,
            );
            let old_blocking_tier = BitField_ExecutionTier_0_2_u8::base_decode_u8_f8263::<
                { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
                { base_kShift_185f4 },
            >(*progress);
            let old_nonblocking_tier = BitField_ExecutionTier_2_2_u8::base_decode_u8_f8263::<
                { BitField_ExecutionTier_2_2_u8::base_kMask_775b0 },
                { base_kShift_e82a8 },
            >(*progress);
            // If the function is already marked for eager or background compilation to
            // TurboFan, we are good.
            if old_blocking_tier == execution_tier::kTurbofan {
                continue;
            }
            if old_nonblocking_tier == execution_tier::kTurbofan {
                continue;
            }
            // Set nonblocking tier to TurboFan, so we eagerly trigger compilation in
            // the background.
            *progress = BitField_ExecutionTier_2_2_u8::update_ExecutionTier::<
                { BitField_ExecutionTier_2_2_u8::base_kMask_775b0 },
                { base_kShift_e82a8 },
            >(*progress, execution_tier::kTurbofan);
        }
    }

    /// Apply PGO information to a fully initialized compilation state. Also
    /// trigger compilation as needed.
    pub unsafe fn ApplyPgoInfoLate(this: *mut Self, pgo_info: *mut ProfileInformation) {
        let module = NativeModule::module((*this).native_module_);
        let mut builder = CompilationUnitBuilder::new((*this).native_module_);
        let _builder = rt::guard(&raw mut builder);
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
        // Functions that were executed in the profiling run are eagerly compiled to
        // Liftoff (in the background).
        let range_1 = ProfileInformation::executed_functions(pgo_info);
        for at_1 in rt::each(range_1.begin(), range_1.end()) {
            let func_index = *at_1 as i32;
            let progress = UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                &raw const (*this).compilation_progress_,
                declared_function_index(module, func_index) as usize,
            );
            let old_blocking_tier = BitField_ExecutionTier_0_2_u8::base_decode_u8_f8263::<
                { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
                { base_kShift_185f4 },
            >(*progress);
            // If the function is already marked for eager compilation, we are good.
            if old_blocking_tier != execution_tier::kNone {
                continue;
            }
            // If we already compiled Liftoff or TurboFan code, we are also good.
            let reached_tier = BitField_ExecutionTier_4_2_u8::base_decode_u8_f8263::<
                { BitField_ExecutionTier_4_2_u8::base_kMask_b131c },
                { base_kShift_148a0 },
            >(*progress);
            if reached_tier >= execution_tier::kLiftoff {
                continue;
            }
            // Set the blocking tier to Liftoff and schedule a compilation unit.
            *progress = BitField_ExecutionTier_0_2_u8::update_ExecutionTier::<
                { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
                { base_kShift_185f4 },
            >(*progress, execution_tier::kLiftoff);
            // Add this as a "nonblocking unit" since it does not contribute to initial
            // compilation ("blocking compilation finished" might already be triggered).
            // TODO(clemensb): Avoid scheduling both a Liftoff and a TurboFan unit, or
            // prioritize Liftoff when executing the units.
            CompilationUnitBuilder::AddNonblockingUnit(
                &raw mut builder,
                func_index,
                execution_tier::kLiftoff,
                kAlreadyValidated,
            );
        }
        // Functions that were tiered up during PGO generation are eagerly compiled to
        // TurboFan in the background.
        let range_2 = ProfileInformation::tiered_up_functions(pgo_info);
        for at_2 in rt::each(range_2.begin(), range_2.end()) {
            let func_index = *at_2 as i32;
            let progress = UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                &raw const (*this).compilation_progress_,
                declared_function_index(module, func_index) as usize,
            );
            let old_blocking_tier = BitField_ExecutionTier_0_2_u8::base_decode_u8_f8263::<
                { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
                { base_kShift_185f4 },
            >(*progress);
            let old_nonblocking_tier = BitField_ExecutionTier_2_2_u8::base_decode_u8_f8263::<
                { BitField_ExecutionTier_2_2_u8::base_kMask_775b0 },
                { base_kShift_e82a8 },
            >(*progress);
            // If the function is already marked for eager or background compilation to
            // TurboFan, we are good.
            if old_blocking_tier == execution_tier::kTurbofan {
                continue;
            }
            if old_nonblocking_tier == execution_tier::kTurbofan {
                continue;
            }
            // If we already compiled TurboFan code, we are also good.
            let reached_tier = BitField_ExecutionTier_4_2_u8::base_decode_u8_f8263::<
                { BitField_ExecutionTier_4_2_u8::base_kMask_b131c },
                { base_kShift_148a0 },
            >(*progress);
            if reached_tier == execution_tier::kTurbofan {
                continue;
            }
            // Set nonblocking tier to TurboFan and schedule a compilation unit.
            *progress = BitField_ExecutionTier_2_2_u8::update_ExecutionTier::<
                { BitField_ExecutionTier_2_2_u8::base_kMask_775b0 },
                { base_kShift_e82a8 },
            >(*progress, execution_tier::kTurbofan);
            CompilationUnitBuilder::AddNonblockingUnit(
                &raw mut builder,
                func_index,
                execution_tier::kTurbofan,
                kAlreadyValidated,
            );
        }
        CompilationUnitBuilder::Commit(&raw mut builder);
    }

    /// Initialize compilation progress. Set compilation tiers to expect for
    /// blocking and nonblocking compilation. Must be set before
    /// {CommitCompilationUnits} is invoked which triggers background compilation.
    pub unsafe fn InitializeCompilationProgress(this: *mut Self, pgo_info: *mut ProfileInformation) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
        if !FlagValues::wasm_jitless.to_bool() {
            let module = NativeModule::module((*this).native_module_);
            // Compute the default compilation progress for all functions, and set it.
            let default_tiers = GetDefaultTiersPerModule(
                (*this).native_module_,
                NativeModule::IsInDebugState((*this).native_module_),
                (*v8_flags.p()).wasm_lazy_compilation.to_bool(),
            );
            let default_progress =
                BitField_ExecutionTier_0_2_u8::base_encode_T_7926f::<{ base_kShift_185f4 }>(
                    default_tiers.blocking_tier,
                ) | BitField_ExecutionTier_2_2_u8::base_encode_T_7926f::<{ base_kShift_e82a8 }>(
                    default_tiers.nonblocking_tier,
                ) | BitField_ExecutionTier_4_2_u8::base_encode_T_7926f::<{ base_kShift_148a0 }>(execution_tier::kNone);
            {
                rt::temp!(t_1, UniqueArray<u8, *mut u8>);
                UniqueArray::<u8, *mut u8>::New_T(t_1.p(), (*module).num_declared_functions as usize, default_progress);
                UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(
                    &raw mut (*this).compilation_progress_,
                    t_1.live(),
                );
            }
            if default_tiers.blocking_tier != execution_tier::kNone {
                (*this).outstanding_blocking_units_ =
                    (*this).outstanding_blocking_units_.wrapping_add((*module).num_declared_functions as i32);
            }
            if NativeModule::enabled_features((*this).native_module_).has_compilation_hints() {
                let mut begin_1 =
                    CompilationPriorities::begin_const::<__tree_node_fa79>(&raw const (*module).compilation_priorities);
                let end_1 =
                    CompilationPriorities::end_const::<__tree_node_fa79>(&raw const (*module).compilation_priorities);
                while __Cr_op_ne_T_T_02a41::<u32, CompilationPriority, __tree_node_fa79>(begin_1, end_1) {
                    'next: {
                        let mut parts = *__map_const_iterator::<__tree_const_iterator_e556>::__Cr_op_deref_const_cfabb(
                            &raw const begin_1,
                        );
                        let function_index = __Cr_get_T_610_76855::<u32, CompilationPriority>(&raw mut parts);
                        let compilation_priority = __Cr_get_T_610_04e97::<u32, CompilationPriority>(&raw mut parts);
                        // If an imported function has a compilation hint, ignore it.
                        if *function_index < (*module).num_imported_functions {
                            break 'next;
                        }
                        let declared_function_index = (*function_index).wrapping_sub((*module).num_imported_functions);
                        // If a function index is out of bounds, ignore it.
                        if declared_function_index >= (*module).num_declared_functions {
                            break 'next;
                        }
                        Self::ApplyCompilationPriorityToInitialProgress(
                            this,
                            declared_function_index as usize,
                            *compilation_priority,
                        );
                    }
                    __map_const_iterator::<__tree_const_iterator_e556>::op_inc(&raw mut begin_1);
                }
            }
            // Apply --wasm-eager-tier-up-function, if given.
            if (*v8_flags.p()).wasm_eager_tier_up_function.to_i32() >= 0
                && !(*v8_flags.p()).liftoff_only.to_bool()
                && !NativeModule::IsInDebugState((*this).native_module_)
                && (*v8_flags.p()).wasm_eager_tier_up_function.to_i32() as u32 >= (*module).num_imported_functions
                && ((*v8_flags.p()).wasm_eager_tier_up_function.to_i32() as u32 as usize)
                    < vector_WasmFunction::size(&raw const (*module).functions)
            {
                let func_idx = ((*v8_flags.p()).wasm_eager_tier_up_function.to_i32() as u32)
                    .wrapping_sub((*module).num_imported_functions);
                Self::ApplyEagerTierUpToInitialProgress(this, func_idx as usize);
            }
        }
        // Apply PGO information, if available.
        if !pgo_info.is_null() {
            Self::ApplyPgoInfoToInitialProgress(this, pgo_info);
        }
        // Trigger callbacks if module needs no blocking or nonblocking compilation.
        // This can be the case for an empty or fully lazy module.
        Self::TriggerOutstandingCallbacks(this);
    }

    /// Adds compilation units for another function to the
    /// {CompilationUnitBuilder}. This function is the streaming compilation
    /// equivalent to {InitializeCompilationUnits}.
    /// Returns true if it created at least one compilation unit.
    pub unsafe fn InitializeCompilationUnitForSingleFunction(
        this: *mut Self,
        builder: *mut CompilationUnitBuilder,
        function_index: i32,
        validation: StrongAlias<ValidationFlagTag, bool>,
    ) -> bool {
        if FlagValues::wasm_jitless.to_bool() {
            return false;
        }
        // Only during streaming compilation, we reach here without holding
        // `callbacks_mutex_`.
        // This avoids the observed overhead of taking the lock once per function.
        // This is correct (data-race free), because the only mutation of
        // `compilation_progress_` before reading it here without holding the lock is
        // when initializing the compilation during parsing of the code section
        // header (see `InitializeCompilationProgress` and
        // `AsyncStreamingProcessor::ProcessCodeSectionHeader`), which must happen
        // before processing functions.
        // Also, this read here happens exactly once per function, only for the
        // initial compilation, and all accesses to `compilation_progress_` thereafter
        // are synchronized via `callbacks_mutex_`.
        let function_progress = *UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
            &raw const (*this).compilation_progress_,
            declared_function_index(NativeModule::module((*this).native_module_), function_index) as usize,
        );
        let required_blocking_tier = BitField_ExecutionTier_0_2_u8::base_decode_u8_f8263::<
            { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
            { base_kShift_185f4 },
        >(function_progress);
        let required_nonblocking_tier = BitField_ExecutionTier_2_2_u8::base_decode_u8_f8263::<
            { BitField_ExecutionTier_2_2_u8::base_kMask_775b0 },
            { base_kShift_e82a8 },
        >(function_progress);
        let reached_tier = BitField_ExecutionTier_4_2_u8::base_decode_u8_f8263::<
            { BitField_ExecutionTier_4_2_u8::base_kMask_b131c },
            { base_kShift_148a0 },
        >(function_progress);
        let mut created_units = false;
        if reached_tier < required_blocking_tier {
            CompilationUnitBuilder::AddBlockingLiftoffUnit(builder, function_index, required_blocking_tier, validation);
            created_units = true;
        }
        if reached_tier < required_nonblocking_tier && required_blocking_tier != required_nonblocking_tier {
            CompilationUnitBuilder::AddNonblockingUnit(builder, function_index, required_nonblocking_tier, validation);
            created_units = true;
        }
        created_units
    }

    /// Initializes compilation units based on the information encoded in the
    /// {compilation_progress_}.
    pub unsafe fn InitializeCompilationUnits(this: *mut Self, mut builder: unique_ptr_CompilationUnitBuilder) {
        let _builder = rt::guard(&raw mut builder);
        if FlagValues::wasm_jitless.to_bool() {
            return;
        }
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
            let module = NativeModule::module((*this).native_module_);
            let start = (*module).num_imported_functions as i32;
            let end = start.wrapping_add((*module).num_declared_functions as i32);
            for func_index in start..end {
                Self::InitializeCompilationUnitForSingleFunction(this, builder.get(), func_index, kAlreadyValidated);
            }
        }
        CompilationUnitBuilder::Commit(builder.op_arrow());
    }

    pub unsafe fn InitializeCompilationProgressAfterDeserialization(
        this: *mut Self,
        lazy_functions: base_Vector_d161b<i32>,
        eager_functions: base_Vector_d161b<i32>,
    ) {
        let module = NativeModule::module((*this).native_module_);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
            // Initialize the compilation progress as if everything was
            // TurboFan-compiled.
            let kProgressAfterTurbofanDeserialization: u8 = 41;
            {
                rt::temp!(t_1, UniqueArray<u8, *mut u8>);
                UniqueArray::<u8, *mut u8>::New_T(
                    t_1.p(),
                    (*module).num_declared_functions as usize,
                    kProgressAfterTurbofanDeserialization,
                );
                UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(
                    &raw mut (*this).compilation_progress_,
                    t_1.live(),
                );
            }
            // Update compilation state for lazy functions.
            let kProgressForLazyFunctions: u8 = 0;
            for func_index in rt::values(lazy_functions.begin(), lazy_functions.end()) {
                *UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                    &raw const (*this).compilation_progress_,
                    declared_function_index(module, func_index) as usize,
                ) = kProgressForLazyFunctions;
            }
            // Update compilation state for eagerly compiled functions.
            let kNotLazy = false;
            let default_tiers = GetDefaultTiersPerModule(
                (*this).native_module_,
                NativeModule::IsInDebugState((*this).native_module_),
                kNotLazy,
            );
            let progress_for_eager_functions =
                BitField_ExecutionTier_0_2_u8::base_encode_T_7926f::<{ base_kShift_185f4 }>(
                    default_tiers.blocking_tier,
                ) | BitField_ExecutionTier_2_2_u8::base_encode_T_7926f::<{ base_kShift_e82a8 }>(
                    default_tiers.nonblocking_tier,
                ) | BitField_ExecutionTier_4_2_u8::base_encode_T_7926f::<{ base_kShift_148a0 }>(execution_tier::kNone);
            for func_index in rt::values(eager_functions.begin(), eager_functions.end()) {
                // Check that {func_index} is not contained in {lazy_functions}.
                *UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                    &raw const (*this).compilation_progress_,
                    declared_function_index(module, func_index) as usize,
                ) = progress_for_eager_functions;
            }
            (*this).outstanding_blocking_units_ =
                (*this).outstanding_blocking_units_.wrapping_add(eager_functions.size() as i32);
            // Blocking compilation is done if we do not have any Liftoff functions to
            // compile.
            if eager_functions.empty() || (*v8_flags.p()).wasm_lazy_compilation.to_bool() {
                EnumSet::<u8, i32>::base_Add_T_7c411(
                    &raw mut (*this).finished_events_,
                    compilation_event::kFinishedBlockingCompilation,
                );
            }
        }
        let mut builder =
            make_unique_T_712::<CompilationUnitBuilder>(CompilationUnitBuilder::new((*this).native_module_));
        let _builder = rt::guard(&raw mut builder);
        Self::InitializeCompilationUnits(this, unique_ptr_CompilationUnitBuilder::new(&raw mut builder));
        if !(*v8_flags.p()).wasm_lazy_compilation.to_bool() {
            Self::WaitForBlockingCompileJob(this);
        }
    }

    /// Add the callback to be called on compilation events. Needs to be
    /// set before {CommitCompilationUnits} is run to ensure that it receives all
    /// events. The callback object must support being deleted from any thread.
    pub unsafe fn AddCallback(this: *mut Self, mut callback: unique_ptr_CompilationEventCallback) {
        let _callback = rt::guard(&raw mut callback);
        let _callbacks_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
        // Immediately trigger events that already happened.
        {
            let mut t_1 = rt::room!([CompilationEvent; 2]);
            *(&raw mut t_1 as *mut CompilationEvent) = compilation_event::kFinishedBlockingCompilation;
            *(&raw mut t_1 as *mut CompilationEvent).add(1) = compilation_event::kFailedCompilation;
            let range_1 = initializer_list::<u8> { __begin_: &raw mut t_1 as *const CompilationEvent, __size_: 2 };
            for event in rt::values(range_1.begin(), range_1.end()) {
                if (*this).finished_events_.base_contains_T_const_4261d(event) {
                    let this_2 = callback.op_arrow();
                    ((**(this_2 as *const *const CompilationEventCallback_vtable)).call)(this_2, event);
                }
            }
        }
        let kFinalEvents = EnumSet::<u8, i32> { bits_: 4, _of: std::marker::PhantomData };
        if !(*this).finished_events_.base_contains_any_T_const_f032b(kFinalEvents) {
            vector_f59a::__Cr_emplace_back_T_1091_e9251(&raw mut (*this).callbacks_, &raw mut callback);
        }
    }

    /// Inserts new functions to compile and kicks off compilation.
    pub unsafe fn CommitCompilationUnits(
        this: *mut Self,
        blocking_liftoff_units: base_Vector_02473<WasmCompilationUnit>,
        nonblocking_units: base_Vector_02473<WasmCompilationUnit>,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if !blocking_liftoff_units.empty() || !nonblocking_units.empty() {
            CompilationUnitQueues::AddUnits(
                &raw mut (*this).compilation_unit_queues_,
                blocking_liftoff_units,
                nonblocking_units,
                NativeModule::module((*this).native_module_),
            );
        }
        if !blocking_liftoff_units.empty() {
            let this_1 = (*this).blocking_liftoff_compile_job_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
        }
        if !nonblocking_units.empty() {
            let this_2 = (*this).nonblocking_compile_job_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_2);
        }
    }

    pub unsafe fn CommitNonblockingCompilationUnit(this: *mut Self, mut unit: WasmCompilationUnit) {
        Self::CommitCompilationUnits(
            this,
            base_Vector_02473::<WasmCompilationUnit>::new(),
            base_Vector_02473::<WasmCompilationUnit>::new_T_usize(&raw mut unit, 1),
        );
    }

    pub unsafe fn AddNonblockingPriorityCompilationUnit(this: *mut Self, unit: WasmCompilationUnit, priority: usize) {
        CompilationUnitQueues::AddNonblockingPriorityUnit(&raw mut (*this).compilation_unit_queues_, unit, priority);
        // We should not have a {CodeSpaceWriteScope} open at this point, as
        // {NotifyConcurrencyIncrease} can spawn new threads which could inherit PKU
        // permissions (which would be a security issue).
        let this_1 = (*this).nonblocking_compile_job_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
    }

    pub unsafe fn GetQueueForCompileTask(this: *mut Self, task_id: i32) -> *mut CompilationUnitQueues_Queue {
        CompilationUnitQueues::GetQueueForTask(&raw mut (*this).compilation_unit_queues_, task_id)
    }

    pub unsafe fn GetNextCompilationUnit(
        this: *mut Self,
        queue: *mut CompilationUnitQueues_Queue,
        phase: CompilationPhase,
    ) -> __Cr_optional_15d95<WasmCompilationUnit> {
        CompilationUnitQueues::GetNextUnit(&raw mut (*this).compilation_unit_queues_, queue, phase)
    }

    pub unsafe fn OnFinishedUnits(this: *mut Self, code_vector: base_Vector_02473<*mut WasmCode>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
        // Assume an order of execution tiers that represents the quality of their
        // generated code.
        if !FlagValues::wasm_jitless.to_bool() {}
        let mut has_nonblocking_code = false;
        for i in 0..code_vector.size() {
            let code = *code_vector.op_index(i);
            has_nonblocking_code |= WasmCode::tier(code) == execution_tier::kTurbofan;
            if WasmCode::index(code) < NativeModule::num_imported_functions((*this).native_module_) as i32 {
                // Import wrapper.
                (*this).outstanding_blocking_units_ = (*this).outstanding_blocking_units_.wrapping_sub(1);
            } else {
                // Function.
                // Read function's compilation progress.
                // This view on the compilation progress may differ from the actually
                // compiled code. Any lazily compiled function does not contribute to the
                // compilation progress but may publish code to the code manager.
                let function_progress = UniqueArray::<u8, *mut u8>::base_op_index_usize_const_9276d(
                    &raw const (*this).compilation_progress_,
                    declared_function_index(NativeModule::module((*this).native_module_), WasmCode::index(code))
                        as usize,
                );
                let required_blocking_tier = BitField_ExecutionTier_0_2_u8::base_decode_u8_f8263::<
                    { BitField_ExecutionTier_0_2_u8::base_kMask_eb7a0 },
                    { base_kShift_185f4 },
                >(*function_progress);
                let reached_tier = BitField_ExecutionTier_4_2_u8::base_decode_u8_f8263::<
                    { BitField_ExecutionTier_4_2_u8::base_kMask_b131c },
                    { base_kShift_148a0 },
                >(*function_progress);
                // Check whether required blocking tier is reached.
                if reached_tier < required_blocking_tier && required_blocking_tier <= WasmCode::tier(code) {
                    (*this).outstanding_blocking_units_ = (*this).outstanding_blocking_units_.wrapping_sub(1);
                }
                if WasmCode::tier(code) == execution_tier::kTurbofan {
                    (*this).bytes_since_last_chunk_ =
                        (*this).bytes_since_last_chunk_.wrapping_add(WasmCode::instructions(code).size());
                }
                // Update function's compilation progress.
                if WasmCode::tier(code) > reached_tier {
                    *function_progress = BitField_ExecutionTier_4_2_u8::update_ExecutionTier::<
                        { BitField_ExecutionTier_4_2_u8::base_kMask_b131c },
                        { base_kShift_148a0 },
                    >(*function_progress, WasmCode::tier(code));
                }
                // Allow another top-tier compilation if deopts are enabled and the
                // currently installed code object is a Liftoff object. We check the code
                // installed on {native_module_} rather than {code->tier()} because
                // blocking compilation can finish after nonblocking compilation (without
                // replacing the nonblocking code), and publishing code and updating
                // {compilation_progress_} are not synchronized.
                // Note: GetCode() acquires the NativeModule::allocation_mutex_, so this
                // could cause deadlocks if any other place acquires
                // NativeModule::allocation_mutex_ first and then
                // CompilationStateImpl::callbacks_mutex_!
                let published_code_is_liftoff = CompilationStateImpl_OnFinishedUnits_Lambda { this_: this };
                if (*v8_flags.p()).wasm_deopt.to_bool()
                    && CompilationStateImpl_OnFinishedUnits_Lambda::call(
                        &raw const published_code_is_liftoff,
                        WasmCode::index(code),
                    )
                {
                    // Setting the reached tier below the blocking tier would create an
                    // inconsistent state and has actually led to crashes before (see
                    // https://crbug.com/379086474).
                    *function_progress = BitField_ExecutionTier_4_2_u8::update_ExecutionTier::<
                        { BitField_ExecutionTier_4_2_u8::base_kMask_b131c },
                        { base_kShift_148a0 },
                    >(*function_progress, execution_tier::kLiftoff);
                    CompilationUnitQueues::AllowAnotherTopTierJob(
                        &raw mut (*this).compilation_unit_queues_,
                        WasmCode::index(code) as u32,
                    );
                }
            }
        }
        // Update the {last_nonblocking_compilation_timestamp_} if it is set (i.e. a
        // delayed task has already been spawned).
        if has_nonblocking_code && !(*this).last_nonblocking_compilation_timestamp_.base.IsNull() {
            (*this).last_nonblocking_compilation_timestamp_ = TimeTicks::Now();
        }
        Self::TriggerOutstandingCallbacks(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateImpl_OnFinishedUnits_Lambda {
    pub this_: *mut CompilationStateImpl,
}

impl CompilationStateImpl_OnFinishedUnits_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: i32) -> bool {
        let code = NativeModule::GetCode((*(*this).this_).native_module_, index as u32);
        if code.is_null() {
            return false;
        }
        WasmCode::is_liftoff(code)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerCodeCachingAfterTimeoutTask {
    pub base: Task,
    pub native_module_: weak_ptr<NativeModule>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerCodeCachingAfterTimeoutTask_vtable {
    pub destroy: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
    pub delete: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
    pub Run: unsafe fn(*mut TriggerCodeCachingAfterTimeoutTask),
}

pub static TriggerCodeCachingAfterTimeoutTask_VTABLE: rt::Const<(
    rt::VTable<TriggerCodeCachingAfterTimeoutTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TriggerCodeCachingAfterTimeoutTask_vtable {
        destroy: TriggerCodeCachingAfterTimeoutTask::dtor,
        delete: |p0| unsafe {
            TriggerCodeCachingAfterTimeoutTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: TriggerCodeCachingAfterTimeoutTask::Run,
    },
},));

impl TriggerCodeCachingAfterTimeoutTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TriggerCodeCachingAfterTimeoutTask_VTABLE.0.0.slots as *const rt::Table;
        weak_ptr::<NativeModule>::dtor(&raw mut (*this).native_module_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr<NativeModule>) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        let mut this = Self {
            base: Task::new(),
            native_module_: weak_ptr::<NativeModule>::__Cr_new_T_c68df(&raw mut native_module),
        };
        this.base.vptr = &raw const TriggerCodeCachingAfterTimeoutTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        {
            let mut native_module = weak_ptr::<NativeModule>::lock(&raw const (*this).native_module_);
            let _native_module = rt::guard(&raw mut native_module);
            if native_module.__Cr_to_bool_const_8afed() {
                CompilationStateImpl::TriggerCachingAfterTimeout(local_Impl_CompilationState_ptr_24dd7(
                    NativeModule::compilation_state(native_module.op_arrow()),
                ));
            }
        }
    }
}

impl CompilationStateImpl {
    /// Trigger callbacks according to the internal counters below
    /// (outstanding_...).
    /// Hold the {callbacks_mutex_} when calling this method.
    pub unsafe fn TriggerOutstandingCallbacks(this: *mut Self) {
        let mut triggered_events = EnumSet::<u8, i32>::base_new_a428f();
        if (*this).outstanding_blocking_units_ == 0 {
            EnumSet::<u8, i32>::base_Add_T_7c411(
                &raw mut triggered_events,
                compilation_event::kFinishedBlockingCompilation,
            );
        }
        // For dynamic tiering, trigger "compilation chunk finished" after a new chunk
        // of size {v8_flags.wasm_caching_threshold}.
        // Only emit the kFinishedCompilationChunk event after
        // kFinishedBlockingCompilation, and only when a non-zero amount of code has
        // been generated (the threshold flag could be set to zero).
        if (*v8_flags.p()).wasm_dynamic_tiering.to_bool()
            && (*this).outstanding_blocking_units_ == 0
            && (*this).bytes_since_last_chunk_ > 0
            && (*v8_flags.p()).wasm_caching_threshold.to_i32() as usize <= (*this).bytes_since_last_chunk_
        {
            // Trigger caching immediately if
            // - there is no timeout,
            // - the hard threshold was reached, or
            // - we are running single-threaded.
            if (*v8_flags.p()).single_threaded.to_bool()
                || (*v8_flags.p()).wasm_caching_timeout_ms.to_i32() <= 0
                || (*v8_flags.p()).wasm_caching_hard_threshold.to_i32() as usize <= (*this).bytes_since_last_chunk_
            {
                EnumSet::<u8, i32>::base_Add_T_7c411(
                    &raw mut triggered_events,
                    compilation_event::kFinishedCompilationChunk,
                );
                (*this).bytes_since_last_chunk_ = 0;
            } else if (*this).last_nonblocking_compilation_timestamp_.base.IsNull() {
                // Trigger a task after the given timeout; that task will only trigger
                // caching if no new code was added until then. Otherwise, it will
                // re-schedule itself.
                Platform::PostDelayedTaskOnWorkerThread(
                    V8::GetCurrentPlatform(),
                    task_priority::kUserVisible,
                    __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TriggerCodeCachingAfterTimeoutTask>(
                        &mut rt::scoped(make_unique_8200((*this).native_module_weak_)).0,
                    ),
                    1e-3 * (*v8_flags.p()).wasm_caching_timeout_ms.to_i32() as f64,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8bd06.p() }),
                );
                // Set the timestamp (will be updated by {OnFinishedUnits} if more
                // nonblocking compilation finished before the delayed task is being run).
                (*this).last_nonblocking_compilation_timestamp_ = TimeTicks::Now();
            }
        }
        if __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).compile_failed_.base,
            memory_order_relaxed,
        ) {
            // *Only* trigger the "failed" event.
            triggered_events = EnumSet::<u8, i32> { bits_: 4, _of: std::marker::PhantomData };
        }
        Self::TriggerCallbacks(this, triggered_events);
    }

    /// Trigger an exact set of callbacks. Hold the {callbacks_mutex_} when calling
    /// this method.
    pub unsafe fn TriggerCallbacks(this: *mut Self, mut events: EnumSet<u8, i32>) {
        if events.base_empty_const_4c3c9() {
            return;
        }
        // Don't trigger past events again.
        EnumSet::<u8, i32>::op_sub_assign(&raw mut events, (*this).finished_events_);
        // There can be multiple compilation chunks, thus do not store this.
        EnumSet::<u8, i32>::op_or_assign_EnumSet_CompilationEvent(
            &raw mut (*this).finished_events_,
            events.op_sub_CompilationEvent(compilation_event::kFinishedCompilationChunk),
        );
        {
            let mut t_1 = rt::room!([pair<CompilationEvent, *const i8>; 3]);
            *(&raw mut t_1 as *mut pair<CompilationEvent, *const i8>) =
                make_pair_T_i8_array_ref_525::<CompilationEvent, 23>(
                    compilation_event::kFailedCompilation,
                    c"wasm.CompilationFailed".as_ptr() as *const [i8; 23],
                );
            *(&raw mut t_1 as *mut pair<CompilationEvent, *const i8>).add(1) =
                make_pair_T_i8_array_ref_525::<CompilationEvent, 33>(
                    compilation_event::kFinishedBlockingCompilation,
                    c"wasm.BlockingCompilationFinished".as_ptr() as *const [i8; 33],
                );
            *(&raw mut t_1 as *mut pair<CompilationEvent, *const i8>).add(2) =
                make_pair_T_i8_array_ref_525::<CompilationEvent, 30>(
                    compilation_event::kFinishedCompilationChunk,
                    c"wasm.CompilationChunkFinished".as_ptr() as *const [i8; 30],
                );
            let range_1 = initializer_list_13e5 {
                __begin_: &raw mut t_1 as *const pair<CompilationEvent, *const i8>,
                __size_: 3,
            };
            for event in rt::values(range_1.begin(), range_1.end()) {
                if !events.base_contains_T_const_4261d(event.first) {
                    continue;
                }
                for callback in rt::each(
                    vector_f59a::begin(&raw mut (*this).callbacks_).__i_,
                    vector_f59a::end(&raw mut (*this).callbacks_).__i_,
                ) {
                    let this_2 = (*callback).op_arrow();
                    ((**(this_2 as *const *const CompilationEventCallback_vtable)).call)(this_2, event.first);
                }
            }
        }
        if (*this).outstanding_blocking_units_ == 0 {
            let new_end = remove_if_9047(
                vector_f59a::begin(&raw mut (*this).callbacks_),
                vector_f59a::end(&raw mut (*this).callbacks_),
                CompilationStateImpl_TriggerCallbacks_Lambda { _empty: 0 },
            );
            vector_f59a::erase___wrap_iter_43c2(
                &raw mut (*this).callbacks_,
                __wrap_iter::<*const unique_ptr_CompilationEventCallback>::new_T_56(new_end),
                __wrap_iter::<*const unique_ptr_CompilationEventCallback>::new_T_56(vector_f59a::end(
                    &raw mut (*this).callbacks_,
                )),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateImpl_TriggerCallbacks_Lambda {
    pub _empty: u8,
}

impl CompilationStateImpl_TriggerCallbacks_Lambda {
    #[inline]
    pub unsafe fn call_b590(
        this: *const Self,
        callback: unique_ptr_CompilationEventCallback,
    ) -> CompilationEventCallback_ReleaseAfterFinalEvent {
        let this_1 = callback.op_arrow();
        ((**(this_1 as *const *const CompilationEventCallback_vtable)).release_after_final_event)(this_1)
    }
}

impl CompilationStateImpl {
    /// Called from the delayed task to trigger caching if the timeout
    /// (--wasm-caching-timeout-ms) has passed since the last top-tier compilation.
    /// This either triggers caching or re-schedules the task if more code has
    /// been compiled to the top tier in the meantime.
    pub unsafe fn TriggerCachingAfterTimeout(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
        // It can happen that we reached the hard threshold while waiting for the
        // timeout to expire. In that case, {bytes_since_last_chunk_} was reset to
        // zero and might still be below the caching threshold (or zero), so there is
        // nothing new to cache yet.
        if (*this).bytes_since_last_chunk_ == 0
            || (*this).bytes_since_last_chunk_ < (*v8_flags.p()).wasm_caching_threshold.to_i32() as usize
        {
            (*this).last_nonblocking_compilation_timestamp_ = TimeTicks::new();
            return;
        }
        let caching_time =
            (*this).last_nonblocking_compilation_timestamp_.base.time_internal_op_add_TimeDelta_const_e8bf3(
                TimeDelta::FromMilliseconds((*v8_flags.p()).wasm_caching_timeout_ms.to_i32() as isize),
            );
        let time_until_caching = caching_time.base.op_sub_TimeTicks(TimeTicks::Now());
        // If we are still half a millisecond or more away from the timeout,
        // reschedule the task. Otherwise, call the caching callback.
        if op_ge_strong_ordering(
            time_until_caching.op_cmp(TimeDelta::FromMicroseconds(500)),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            let seconds_remaining = TimeDelta::InSecondsF(&raw const time_until_caching);
            Platform::PostDelayedTaskOnWorkerThread(
                V8::GetCurrentPlatform(),
                task_priority::kUserVisible,
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<TriggerCodeCachingAfterTimeoutTask>(
                    &mut rt::scoped(make_unique_8200((*this).native_module_weak_)).0,
                ),
                seconds_remaining,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_31075.p() }),
            );
            return;
        }
        Self::TriggerCallbacks(this, EnumSet::<u8, i32> { bits_: 2, _of: std::marker::PhantomData });
        (*this).last_nonblocking_compilation_timestamp_ = TimeTicks::new();
        (*this).bytes_since_last_chunk_ = 0;
    }

    pub unsafe fn OnDetectedFeatures(this: *mut Self, detected_features: WasmDetectedFeatures) {
        let new_detected_features = Self::UpdateDetectedFeatures(this, detected_features);
        if new_detected_features.base.base_empty_const_daccd() {
            return;
        }
        // New detected features can only happen during eager compilation (in
        // particular, streaming compilation delegates validation of eagerly compiled
        // functions to the compile job). Both --wasm-eager-tier-up-function and
        // compilation-priority hints trigger eager compilation of selected functions
        // even when --wasm-lazy-compilation is enabled. Check
        // --wasm-eager-tier-up-function before `compilation_priorities` so we do not
        // read `compilation_priorities` if a custom priority section is decoded after
        // the code section during streaming.
    }

    /// Update the set of detected features; returns all features that were not
    /// detected before.
    pub unsafe fn UpdateDetectedFeatures(
        this: *mut Self,
        detected_features: WasmDetectedFeatures,
    ) -> WasmDetectedFeatures {
        let mut old_features = __atomic_base_WasmDetectedFeatures_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).detected_features_.base,
            memory_order_relaxed,
        );
        while !__atomic_base_WasmDetectedFeatures_0::compare_exchange_weak(
            &raw mut (*this).detected_features_.base,
            &raw mut old_features,
            WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(
                old_features.base.base_op_or_T_const_10227(detected_features.base),
            ),
            memory_order_relaxed,
        ) {
            // Retry with updated {old_features}.
        }
        WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(
            detected_features.base.op_sub_EnumSet_WasmDetectedFeature_usize(old_features.base),
        )
    }

    pub unsafe fn PublishCompilationResults(this: *mut Self, unpublished_code: *mut vector_UnpublishedWasmCode) {
        if vector_UnpublishedWasmCode::empty(unpublished_code) {
            return;
        }
        {
            rt::temp!(t_1, vector_WasmCode_ptr);
            Self::PublishCode(t_1.p(), this, base_VectorOf_T_256_c0fd9::<UnpublishedWasmCode>(unpublished_code));
            t_1.live();
        }
    }

    pub unsafe fn PublishCode(
        ret: *mut vector_WasmCode_ptr,
        this: *mut Self,
        code: base_Vector_02473<UnpublishedWasmCode>,
    ) {
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        NativeModule::PublishCode_Vector_UnpublishedWasmCode(ret, (*this).native_module_, code);
        let _published_code = rt::guard(ret);
        // Defer logging code in case wire bytes were not fully received yet.
        if NativeModule::log_code((*this).native_module_) && NativeModule::HasWireBytes((*this).native_module_) {
            WasmEngine::LogCode(GetWasmEngine(), base_VectorOf_T_256_c0fd9::<*mut WasmCode>(ret));
        }
        Self::OnFinishedUnits(this, base_VectorOf_T_256_c0fd9::<*mut WasmCode>(ret));
        core::mem::forget(_published_code);
    }

    pub unsafe fn SchedulePublishCompilationResults(
        this: *mut Self,
        unpublished_code: *mut vector_UnpublishedWasmCode,
        phase: CompilationPhase,
    ) {
        let state = (&raw mut (*this).publish_state_ as *mut CompilationStateImpl_PublishState).offset(phase as isize);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*state).mutex_));
            if (*state).publisher_running_ {
                // Add new code to the queue and return.
                vector_UnpublishedWasmCode::__Cr_reserve_usize_790d2(
                    &raw mut (*state).publish_queue_,
                    vector_UnpublishedWasmCode::size(&raw const (*state).publish_queue_)
                        .wrapping_add(vector_UnpublishedWasmCode::size(unpublished_code)),
                );
                for c in rt::each(
                    vector_UnpublishedWasmCode::begin(unpublished_code).__i_,
                    vector_UnpublishedWasmCode::end(unpublished_code).__i_,
                ) {
                    vector_UnpublishedWasmCode::emplace_back_UnpublishedWasmCode(&raw mut (*state).publish_queue_, c);
                }
                return;
            }
            (*state).publisher_running_ = true;
        }
        loop {
            Self::PublishCompilationResults(
                this,
                &mut rt::scoped(vector_UnpublishedWasmCode::__Cr_new_T_8c437(unpublished_code)).0,
            );
            vector_UnpublishedWasmCode::__Cr_clear_a10cc(unpublished_code);
            // Keep publishing new code that came in.
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*state).mutex_));
            if vector_UnpublishedWasmCode::empty(&raw const (*state).publish_queue_) {
                (*state).publisher_running_ = false;
                return;
            }
            vector_UnpublishedWasmCode::swap(unpublished_code, &raw mut (*state).publish_queue_);
        }
    }

    pub unsafe fn NumOutstandingCompilations(this: *const Self, phase: CompilationPhase) -> usize {
        CompilationUnitQueues::GetSizeForPhase(&raw const (*this).compilation_unit_queues_, phase)
    }

    pub unsafe fn SetError(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).compile_cancelled_.base, true, memory_order_relaxed);
        if __atomic_base_bool_0::exchange(&raw mut (*this).compile_failed_.base, true, memory_order_relaxed) {
            // Already failed before.
            return;
        }
        let _callbacks_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).callbacks_mutex_));
        Self::TriggerOutstandingCallbacks(this);
        vector_f59a::__Cr_clear_8463a(&raw mut (*this).callbacks_);
    }

    pub unsafe fn WaitForBlockingCompileJob(this: *mut Self) {
        let this_1 = (*this).blocking_liftoff_compile_job_.op_arrow();
        if ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1) {
            let this_2 = (*this).blocking_liftoff_compile_job_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).Join)(this_2);
        }
    }

    pub unsafe fn TierUpAllFunctions(this: *mut Self) {
        let module = NativeModule::module((*this).native_module_);
        let num_wasm_functions = (*module).num_declared_functions;
        rt::local!(code_ref_scope, WasmCodeRefScope);
        WasmCodeRefScope::ctor(code_ref_scope);
        let _code_ref_scope = rt::guard(code_ref_scope);
        let mut builder = CompilationUnitBuilder::new((*this).native_module_);
        let _builder = rt::guard(&raw mut builder);
        for i in 0..num_wasm_functions {
            let func_index = (*module).num_imported_functions.wrapping_add(i) as i32;
            let code = NativeModule::GetCode((*this).native_module_, func_index as u32);
            if code.is_null() || !WasmCode::is_turbofan(code) {
                CompilationUnitBuilder::AddNonblockingUnit(
                    &raw mut builder,
                    func_index,
                    execution_tier::kTurbofan,
                    kAlreadyValidated,
                );
            }
        }
        CompilationUnitBuilder::Commit(&raw mut builder);
        // Join the compilation, until no compilation units are left anymore.
        let mut delegate = CompilationStateImpl_TierUpAllFunctions_DummyDelegate::new();
        ExecuteCompilationUnits(
            weak_ptr::<NativeModule>::__Cr_new_T_fe45d((*this).native_module_weak_),
            &raw mut delegate as *mut JobDelegate,
            kNonblocking,
        );
        // We cannot wait for other compilation threads to finish, so we explicitly
        // compile all functions which are not yet available as TurboFan code.
        for i in 0..num_wasm_functions {
            let func_index = (*module).num_imported_functions.wrapping_add(i);
            let code = NativeModule::GetCode((*this).native_module_, func_index);
            if code.is_null() || !WasmCode::is_turbofan(code) {
                WasmEngine::CompileFunction(
                    GetWasmEngine(),
                    (*this).native_module_,
                    func_index,
                    execution_tier::kTurbofan,
                );
            }
        }
    }
}

/// Join the compilation, until no compilation units are left anymore.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateImpl_TierUpAllFunctions_DummyDelegate_vtable {
    pub ShouldYield: unsafe fn(*mut CompilationStateImpl_TierUpAllFunctions_DummyDelegate) -> bool,
    pub NotifyConcurrencyIncrease: unsafe fn(*mut CompilationStateImpl_TierUpAllFunctions_DummyDelegate),
    pub GetTaskId: unsafe fn(*mut CompilationStateImpl_TierUpAllFunctions_DummyDelegate) -> u8,
    pub IsJoiningThread: unsafe fn(*const CompilationStateImpl_TierUpAllFunctions_DummyDelegate) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationStateImpl_TierUpAllFunctions_DummyDelegate {
    pub base: JobDelegate,
}

pub static CompilationStateImpl_TierUpAllFunctions_DummyDelegate_VTABLE: rt::Const<(
    rt::VTable<CompilationStateImpl_TierUpAllFunctions_DummyDelegate_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompilationStateImpl_TierUpAllFunctions_DummyDelegate_vtable {
        ShouldYield: CompilationStateImpl_TierUpAllFunctions_DummyDelegate::ShouldYield,
        NotifyConcurrencyIncrease: CompilationStateImpl_TierUpAllFunctions_DummyDelegate::NotifyConcurrencyIncrease,
        GetTaskId: CompilationStateImpl_TierUpAllFunctions_DummyDelegate::GetTaskId,
        IsJoiningThread: CompilationStateImpl_TierUpAllFunctions_DummyDelegate::IsJoiningThread,
    },
},));

impl CompilationStateImpl_TierUpAllFunctions_DummyDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: JobDelegate::new() };
        this.base.vptr =
            &raw const CompilationStateImpl_TierUpAllFunctions_DummyDelegate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ShouldYield(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn IsJoiningThread(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn NotifyConcurrencyIncrease(this: *mut Self) {
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    #[inline]
    pub unsafe fn GetTaskId(this: *mut Self) -> u8 { kMainTaskId }
}

pub unsafe fn CompileImportWrapperForTest(
    isolate: *mut Isolate,
    kind: ImportCallKind,
    sig: *const CanonicalSig,
    expected_arity: i32,
    suspend: Suspend,
) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
    if FlagValues::wasm_jitless.to_bool() {
        return shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_mutrtcvoid_870db(
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
    WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::GetCompiled(
        GetWasmImportWrapperCache() as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
        isolate,
        ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend),
    )
}

/// Encapsulates all the state and steps of an asynchronous compilation.
/// An asynchronous compile job consists of a number of tasks that are executed
/// as foreground and background tasks. Any phase that touches the V8 heap or
/// allocates on the V8 heap (e.g. creating the module object) must be a
/// foreground task. All other tasks (e.g. decoding and validating, the majority
/// of the work of compilation) can be background tasks.
///
/// An AsyncCompileJob can be used in two ways:
/// 1. Non-streaming: The entire wire bytes are available upfront.
///    {StartAsyncDecoding} is called to start the process.
/// 2. Streaming: Bytes arrive in chunks. {CreateStreamingDecoder} is called to
///    get a {StreamingDecoder} which is then used by the embedder to push bytes.
///    In this case, the {AsyncCompileJob} is driven by the {StreamingDecoder},
///    and the job's lifetime is tied to the completion or abortion of the
///    stream.
///
/// TODO(wasm): factor out common parts of this with the synchronous pipeline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob {
    /// `isolate_specific_info_` is initialized lazily, potentially after
    /// registering the `AsyncCompileJob` with the `WasmEngine`. In order to avoid
    /// data races, any thread which has not read or written the field before
    /// should read the `has_isolate_specific_info_` field first (with acquire
    /// semantics).
    pub has_isolate_specific_info_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub isolate_specific_info_: AsyncCompileJob_IsolateSpecificInfo,
    pub api_method_name_: *const i8,
    pub enabled_features_: WasmEnabledFeatures,
    pub detected_features_: WasmDetectedFeatures,
    pub compile_imports_: CompileTimeImports,
    pub start_time_: TimeTicks,
    pub compilation_finished_time_: TimeTicks,
    /// Copy of the module wire bytes, moved into the {new_native_module_} on its
    /// creation.
    pub bytes_copy_: UniqueArray<u8, *const u8>,
    /// Reference to the wire bytes (held in {bytes_copy_} or as part of
    /// {new_native_module_}).
    pub wire_bytes_: ModuleWireBytes,
    pub resolver_: shared_ptr<CompilationResultResolver, *mut CompilationResultResolver>,
    /// The {NativeModule} which was created for this async compilation.
    /// This is only set once, and stays alive as long as this job stays alive.
    /// Note that the finally used module can be different, if we find a module in
    /// the cache.
    pub new_native_module_: shared_ptr<NativeModule, *mut NativeModule>,
    /// Outstanding counter updates / metrics events, to be published when
    /// finishing (in a foreground task).
    pub delayed_counters_: DelayedCounterUpdates,
    pub decoding_metrics_event_: __Cr_optional_695cf<WasmModuleDecoded, __optional_move_base_WasmModuleDecoded_1>,
    pub step_: unique_ptr_CompileStep,
    pub background_task_manager_: CancelableTaskManager,
    /// For async compilation the AsyncCompileJob is the only finisher. For
    /// streaming compilation also the AsyncStreamingProcessor has to finish before
    /// compilation can be finished.
    pub outstanding_finishers_: atomic_i32,
    /// A reference to a pending foreground task, or {nullptr} if none is pending.
    pub pending_foreground_task_: *mut AsyncCompileJob_CompileTask,
    /// The AsyncCompileJob owns the StreamingDecoder because the StreamingDecoder
    /// contains data which is needed by the AsyncCompileJob for streaming
    /// compilation. The AsyncCompileJob does not actively use the
    /// StreamingDecoder.
    pub stream_: shared_ptr<StreamingDecoder, *mut StreamingDecoder>,
    /// The compilation id to identify trace events linked to this compilation.
    pub compilation_id_: i32,
    pub prepared_for_removal_: bool,
}

impl AsyncCompileJob {
    /// Return the isolate that this AsyncCompileJob belongs to, or `nullptr` if
    /// this is not associated to any isolate (yet).
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        if !__atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).has_isolate_specific_info_.base,
            memory_order_acquire,
        ) {
            return std::ptr::null_mut::<Isolate>();
        }
        (*this).isolate_specific_info_.isolate_
    }

    /// Return the context that this AsyncCompileJob belongs to, or an empty handle
    /// if this is not associated to any isolate and context (yet).
    #[inline]
    pub unsafe fn context(this: *const Self) -> MaybeDirectHandle<NativeContext> {
        if !__atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).has_isolate_specific_info_.base,
            memory_order_acquire,
        ) {
            return MaybeDirectHandle::<NativeContext>::new();
        }
        MaybeDirectHandle::<NativeContext>::new_T_263::<NativeContext>((*this).isolate_specific_info_.native_context_)
    }

    /// Decrements the number of outstanding finishers. The last caller of this
    /// function should finish the asynchronous compilation, see the comment on
    /// {outstanding_finishers_}.
    #[inline]
    pub unsafe fn DecrementAndCheckFinisherCount(this: *mut Self) -> bool {
        __Cr___atomic_base_b8bb1::<i32>::fetch_sub(
            &raw mut (*this).outstanding_finishers_.base,
            1,
            memory_order_seq_cst,
        ) == 1
    }
}

/// Some information is only provided late (after assigning an isolate). Store
/// that in a separate late-initialized field to avoid accidentally using a
/// field too early.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCompileJob_IsolateSpecificInfo {
    pub isolate_: *mut Isolate,
    pub native_context_: Handle<NativeContext>,
    /// TODO(clemensb): Move this out into the resolver.
    pub incumbent_context_: Handle<NativeContext>,
    pub context_id_: Recorder_ContextId,
    pub foreground_task_runner_: shared_ptr<TaskRunner, *mut TaskRunner>,
}

impl rt::Destroy for AsyncCompileJob_IsolateSpecificInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncCompileJob_IsolateSpecificInfo) {
        AsyncCompileJob_IsolateSpecificInfo::dtor(this)
    }
}

impl AsyncCompileJob_IsolateSpecificInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            isolate_: std::ptr::null_mut::<Isolate>(),
            native_context_: Handle::<NativeContext>::new(),
            incumbent_context_: Handle::<NativeContext>::new(),
            context_id_: Recorder_ContextId::new(),
            foreground_task_runner_: shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_2f63b(),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).isolate_ = (*p1).isolate_;
        (*this).native_context_ = (*p1).native_context_;
        (*this).incumbent_context_ = (*p1).incumbent_context_;
        (*this).context_id_ = (*p1).context_id_;
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).foreground_task_runner_,
            &raw mut (*p1).foreground_task_runner_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<TaskRunner, *mut TaskRunner>::dtor(&raw mut (*this).foreground_task_runner_);
    }
}

/// The main purpose of this class is to copy the feedback vectors that live in
/// `FixedArray`s on the JavaScript heap to a C++ datastructure on the `module`
/// that is accessible to the background compilation threads.
/// While we are at it, we also do some light processing here, e.g., mapping the
/// feedback to functions, identified by their function index, and filtering out
/// feedback for calls to imported functions (which we currently don't inline).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitiveTypeFeedbackProcessor {
    pub no_gc_scope_: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub isolate_: *mut Isolate,
    pub instance_data_: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    pub module_: *const WasmModule,
    /// TODO(jkummerow): Check if it makes a difference to apply any updates
    /// as a single batch at the end.
    pub mutex_guard: LockGuard<Mutex>,
    pub feedback_for_function_: *mut unordered_map_u32_FunctionTypeFeedback,
    pub queue_: set_i32,
}

impl rt::Destroy for TransitiveTypeFeedbackProcessor {
    #[inline(always)]
    unsafe fn destroy(this: *mut TransitiveTypeFeedbackProcessor) { TransitiveTypeFeedbackProcessor::dtor(this) }
}

impl TransitiveTypeFeedbackProcessor {
    #[inline]
    pub unsafe fn Process(
        isolate: *mut Isolate,
        trusted_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        func_index: i32,
    ) {
        rt::local!(ttfp, Self);
        Self::ctor(ttfp, isolate, trusted_instance_data);
        let _ttfp = rt::guard(ttfp);
        set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut (*ttfp).queue_, &raw const func_index);
        Self::ProcessQueue(ttfp);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        set_i32::__Cr_dtor_92975(&raw mut (*this).queue_);
        LockGuard::<Mutex>::base_dtor_4ba6f(&raw mut (*this).mutex_guard);
    }

    #[inline]
    pub unsafe fn ProcessQueue(this: *mut Self) {
        while !set_i32::__Cr_empty_const_bcfa1(&raw const (*this).queue_) {
            let next = set_i32::__Cr_cbegin_const_7fecb(&raw const (*this).queue_);
            Self::ProcessFunction(this, *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const next));
            set_i32::__Cr_erase_T_56d1d::<__Cr___tree_node_51565<i32, i32>>(&raw mut (*this).queue_, next);
        }
    }

    #[inline]
    pub unsafe fn EnqueueCallees(this: *mut Self, feedback: base_Vector_02473<CallSiteFeedback>) {
        for csf in rt::each(feedback.begin(), feedback.end()) {
            let mut j: i32 = 0;
            while j < CallSiteFeedback::num_cases(csf) {
                'next: {
                    let func = CallSiteFeedback::function_index(csf, j);
                    // Don't spend time on calls that have never been executed.
                    if CallSiteFeedback::call_count(csf, j) == 0 {
                        break 'next;
                    }
                    // Don't recompute feedback that has already been processed.
                    let existing = unordered_map_u32_FunctionTypeFeedback::__Cr_find_u32_ref_b6466(
                        (*this).feedback_for_function_,
                        &(func as u32),
                    );
                    if !__Cr_op_eq_T_T_95895::<u32, FunctionTypeFeedback>(
                        existing,
                        unordered_map_u32_FunctionTypeFeedback::end((*this).feedback_for_function_),
                    ) && !UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::empty(
                        &raw const (*existing.op_arrow()).second.feedback_vector,
                    ) {
                        if !(*existing.op_arrow()).second.needs_reprocessing_after_deopt() {
                            break 'next;
                        }
                        (*existing.op_arrow()).second.set_needs_reprocessing_after_deopt(false);
                    }
                    set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut (*this).queue_, &raw const func);
                }
                j = j.wrapping_add(1);
            }
        }
    }
}
