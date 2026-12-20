// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h, src/heap/local-heap.cc, src/heap/local-heap.h

use crate::include::cppgc::common::StackStartScope;
use crate::include::v8_platform::{Platform, ScopedBoostablePriority_vtable};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_WaitState_0};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_LocalHandles, unique_ptr_MarkingBarrier,
    unique_ptr_PersistentHandles, unique_ptr_ScopedBoostablePriority,
};
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_IgnoreLocalGCRequests_0, __optional_move_base_StackStartScope_0,
};
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::opaque::ClearRecordedSlotsTag;
use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_1_1_u8, BitField_bool_2_1_u8};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::Stack_StackSlot;
use crate::src::base::small_vector::{SmallVector_GCRootsProvider_ptr_4, base_kInlineSize_b0ac7};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, ThreadKind, thread_kind};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_MarkingBarrier_0;
use crate::src::execution::isolate::{Isolate, Isolate_Deinit_Lambda};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::local_handles::LocalHandles;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, kNullMaybeHandle};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::collection_barrier::{CollectionBarrier, CollectionBarrier_AwaitCollectionBackground_Lambda};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint, GCCallbacksInSafepoint_GCType, GCRootsProvider_vtable};
use crate::src::heap::gc_tracer::{GCTracer_Scope, GCTracer_Scope_ScopeId};
use crate::src::heap::heap::{Heap, IgnoreLocalGCRequests};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::parked_scope::{
    ParkedMutexGuardIf_ctor_Lambda, ParkedMutexGuard_ctor_Lambda, ParkedScope, ParkingSemaphore_ParkedWait_Lambda,
    ParkingThread_ParkedJoinAll_Lambda, ParkingThread_ParkedJoin_Lambda,
};
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::{
    GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392, IsolateSafepoint, IsolateSafepoint_LockMutex_Lambda,
};
use crate::src::init::v8::V8;
use crate::src::interpreter::interpreter::InterpreterCompilationJob_ExecuteJobImpl_Lambda;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray, TrustedWeakFixedArray,
    WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::objects::Object;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::RootVisitor;
use crate::src::parsing::parser::Parser_ParseOnBackground_Lambda;
use crate::src::runtime::runtime_test::__RT_impl_Runtime_WaitUntilBlocked_Lambda;
use crate::src::snapshot::snapshot::Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda;
use crate::src::wasm::wasm_objects::WasmDispatchTable;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::ConcurrentThread_Run_Lambda;

impl LocalHeap {
    #[inline]
    pub unsafe fn api_private_symbol_table(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject> {
        Heap::api_private_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject> {
        Heap::api_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::arguments_iterator_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::array_buffer_detaching_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::array_buffer_mutable_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::array_from_async_array_like_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::array_from_async_array_like_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::array_from_async_iterable_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::array_from_async_iterable_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::array_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::array_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::array_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_disposable_stack_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_disposable_stack_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_dispose_from_sync_dispose_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_function_await_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_function_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_generator_await_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_generator_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_generator_return_closed_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_generator_return_closed_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_generator_return_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_generator_yield_with_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::async_iterator_value_unwrap_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> internal_Tagged_c3d49<ArrayList, Tagged_HeapObject> {
        Heap::basic_block_profiling_data(Self::heap(this))
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::bound_function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::bound_function_name_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        Heap::builtins_constants_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn cached_bigint_divisor(this: *mut Self) -> Tagged_Object {
        Heap::cached_bigint_divisor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn construct_stub_create_deopt_pc_offset(this: *mut Self) -> Tagged_Smi {
        Heap::construct_stub_create_deopt_pc_offset(Self::heap(this))
    }

    #[inline]
    pub unsafe fn construct_stub_invoke_deopt_pc_offset(this: *mut Self) -> Tagged_Smi {
        Heap::construct_stub_invoke_deopt_pc_offset(Self::heap(this))
    }

    #[inline]
    pub unsafe fn current_microtask(this: *mut Self) -> Tagged_HeapObject { Heap::current_microtask(Self::heap(this)) }

    #[inline]
    pub unsafe fn deopt_pc_offset_after_adapt_shadow_stack(this: *mut Self) -> Tagged_Smi {
        Heap::deopt_pc_offset_after_adapt_shadow_stack(Self::heap(this))
    }

    #[inline]
    pub unsafe fn detached_contexts(this: *mut Self) -> internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject> {
        Heap::detached_contexts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> internal_Tagged_c3d49<DoubleStringCache, Tagged_HeapObject> {
        Heap::double_string_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject> {
        Heap::empty_protected_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject> {
        Heap::empty_protected_weak_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> internal_Tagged_c3d49<Script, Tagged_HeapObject> {
        Heap::empty_script(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject> {
        Heap::empty_trusted_byte_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject> {
        Heap::empty_trusted_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<TrustedWeakFixedArray, Tagged_HeapObject> {
        Heap::empty_trusted_weak_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject> {
        Heap::empty_wasm_dispatch_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject> {
        Heap::error_stack_getter_fun_template(Self::heap(this))
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject> {
        Heap::error_stack_setter_fun_template(Self::heap(this))
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> Tagged_Object {
        Heap::feedback_vectors_for_profiling_tools(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::function_name_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::function_prototype_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn functions_marked_for_disabled_eager_inlining(this: *mut Self) -> Tagged_Object {
        Heap::functions_marked_for_disabled_eager_inlining(Self::heap(this))
    }

    #[inline]
    pub unsafe fn functions_marked_for_manual_optimization(this: *mut Self) -> Tagged_Object {
        Heap::functions_marked_for_manual_optimization(Self::heap(this))
    }

    #[inline]
    pub unsafe fn interpreter_entry_return_pc_offset(this: *mut Self) -> Tagged_Smi {
        Heap::interpreter_entry_return_pc_offset(Self::heap(this))
    }

    #[inline]
    pub unsafe fn is_concat_spreadable_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::is_concat_spreadable_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject> {
        Heap::js_to_wasm_wrappers(Self::heap(this))
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> Tagged_Smi { Heap::last_debugging_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> Tagged_Smi { Heap::last_script_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> Tagged_Smi { Heap::last_stack_trace_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::lazy_closure_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> Tagged_HeapObject {
        Heap::locals_block_list_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::map_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        Heap::materialized_objects(Self::heap(this))
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::mega_dom_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> internal_Tagged_c3d49<ArrayList, Tagged_HeapObject> {
        Heap::message_listeners(Self::heap(this))
    }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::module_namespace_property_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn next_cached_bigint_divisor(this: *mut Self) -> Tagged_Object {
        Heap::next_cached_bigint_divisor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn next_template_serial_number(this: *mut Self) -> Tagged_Smi {
        Heap::next_template_serial_number(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_date_time_configuration_change_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::no_date_time_configuration_change_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::no_elements_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::no_profiling_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::no_undetectable_objects_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::number_string_not_regexp_like_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_all_resolve_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_all_settled_reject_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_all_settled_resolve_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_any_reject_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_capability_default_reject_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_capability_default_resolve_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_catch_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_get_capabilities_executor_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::promise_hook_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::promise_resolve_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::promise_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_then_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::promise_then_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_thrower_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::promise_value_thunk_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::proxy_revoke_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn public_symbol_table(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<RegisteredSymbolTable, Tagged_HeapObject> {
        Heap::public_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        Heap::regexp_match_global_atom_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        Heap::regexp_multiple_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::regexp_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        Heap::regexp_split_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject> {
        Heap::script_list(Self::heap(this))
    }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        Heap::serialized_global_proxy_sizes(Self::heap(this))
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> Tagged_HeapObject {
        Heap::serialized_objects(Self::heap(this))
    }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::set_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::shadow_realm_import_value_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject> {
        Heap::shared_wasm_memories(Self::heap(this))
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> internal_Tagged_c3d49<SmiStringCache, Tagged_HeapObject> {
        Heap::smi_string_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::source_text_module_execute_async_module_fulfilled_sfi(Self::heap(this))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        Heap::source_text_module_execute_async_module_rejected_sfi(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::string_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::string_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::string_length_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        Heap::string_split_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::string_wrapper_to_primitive_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<PropertyCell, Tagged_HeapObject> {
        Heap::typed_array_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::value_unavailable_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject> {
        Heap::wasm_canonical_rtts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<WeakFixedArray, Tagged_HeapObject> {
        Heap::wasm_shared_canonical_rtts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> Tagged_HeapObject {
        Heap::weak_refs_keep_during_job(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::wrapped_function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject> {
        Heap::wrapped_function_name_accessor(Self::heap(this))
    }

    /// Allocate an uninitialized object.
    #[inline]
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        HeapAllocator::AllocateRaw_AllocationType(
            &raw mut (*this).heap_allocator_,
            size_in_bytes,
            type_,
            origin,
            alignment,
            hint,
        )
    }

    /// Allocate an uninitialized object.
    pub unsafe fn AllocateRawWith<const MODE: u32>(
        this: *mut Self,
        mut object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        object_size = object_size;
        HeapAllocator::AllocateRawWith::<MODE>(
            &raw mut (*this).heap_allocator_,
            object_size,
            type_,
            origin,
            alignment,
            hint,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_59_1b5cd<T: Copy>(
        this: *mut Self,
        callback: ParkingThread_ParkedJoinAll_Lambda<
            __Cr_vector_a38e9<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkingThread_ParkedJoinAll_Lambda::<
            __Cr_vector_a38e9<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >::internal_call_ParkedScope_ref_const_99d9b(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_59_81ac3<Callback: Copy>(this: *mut Self, callback: Callback) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_59_b97e7<T: Copy>(
        this: *mut Self,
        callback: ConcurrentThread_Run_Lambda<T>,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ConcurrentThread_Run_Lambda::<T>::call(&raw const callback);
    }

    #[inline]
    pub unsafe fn internal_NewPersistentHandle_T_91_692fb<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::internal_NewHandle_T_36_5a981::<T>((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn internal_NewPersistentHandle_T_91_781e1<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_351e1<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::internal_NewHandle_T_36_ba94d::<T>((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn internal_NewPersistentHandle_T_91_824f5<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_351e1<T, Tagged_Object>,
    ) -> Handle<T> {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::internal_NewHandle_T_36_2ebd1::<T>((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn internal_NewPersistentHandle_T_99_9018f<T: Copy>(
        this: *mut Self,
        object: DirectHandle<T>,
    ) -> Handle<T> {
        Self::internal_NewPersistentHandle_T_91_692fb::<T>(this, object.internal_op_deref_const_6bcd5())
    }

    #[inline]
    pub unsafe fn internal_NewPersistentHandle_T_99_c82a9<T: Copy>(this: *mut Self, object: Handle<T>) -> Handle<T> {
        Self::internal_NewPersistentHandle_T_91_692fb::<T>(this, object.internal_op_deref_const_a21ff())
    }

    #[inline]
    pub unsafe fn NewPersistentMaybeHandle<T: Copy>(this: *mut Self, maybe_handle: MaybeHandle<T>) -> MaybeHandle<T> {
        let mut handle = DirectHandle::<T>::new();
        if maybe_handle.internal_ToHandle_T_const_35_257d1(&raw mut handle) {
            return MaybeHandle::<T>::new_T_39::<T>(Self::internal_NewPersistentHandle_T_99_9018f::<T>(this, handle));
        }
        MaybeHandle::<T>::new_NullMaybeHandleType(kNullMaybeHandle)
    }

    /// Allocates an uninitialized object and crashes when object
    /// cannot be allocated.
    #[inline]
    pub unsafe fn AllocateRawOrFail(
        this: *mut Self,
        object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> usize {
        Self::AllocateRawWith::<1>(this, object_size, type_, origin, alignment, hint).address()
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_de382(
        this: *mut Self,
        callback: OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_85a05(
        this: *mut Self,
        callback: Isolate_Deinit_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        Isolate_Deinit_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_154b3(
        this: *mut Self,
        callback: CollectionBarrier_AwaitCollectionBackground_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        CollectionBarrier_AwaitCollectionBackground_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_77fea(
        this: *mut Self,
        callback: ParkingThread_ParkedJoin_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkingThread_ParkedJoin_Lambda::call(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_ddb3e(
        this: *mut Self,
        callback: ParkedMutexGuard_ctor_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkedMutexGuard_ctor_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_f33a8(
        this: *mut Self,
        callback: ParkedMutexGuardIf_ctor_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkedMutexGuardIf_ctor_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_37518(
        this: *mut Self,
        callback: ParkingSemaphore_ParkedWait_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        ParkingSemaphore_ParkedWait_Lambda::call(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_ac41e(
        this: *mut Self,
        callback: IsolateSafepoint_LockMutex_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        IsolateSafepoint_LockMutex_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_50555(
        this: *mut Self,
        callback: GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_92a77(
        this: *mut Self,
        callback: InterpreterCompilationJob_ExecuteJobImpl_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        InterpreterCompilationJob_ExecuteJobImpl_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_54499(
        this: *mut Self,
        callback: MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_9b152(
        this: *mut Self,
        callback: Parser_ParseOnBackground_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        Parser_ParseOnBackground_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_c6c9b(
        this: *mut Self,
        callback: __RT_impl_Runtime_WaitUntilBlocked_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        __RT_impl_Runtime_WaitUntilBlocked_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_c130c(
        this: *mut Self,
        callback: Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_88047(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<IsolateSafepoint_LockMutex_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_17746(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_fac16(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_1f87a(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoin_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_bde33(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_14d1f(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_2ae06(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuardIf_ctor_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_e145c(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_ca8a4(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_51602(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<CollectionBarrier_AwaitCollectionBackground_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_b0f1b(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_7f70b(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_a9d9f(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingSemaphore_ParkedWait_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_508dd(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_eeb88(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_56ac9(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_2ad11(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_3d9ee(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_aea10(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuard_ctor_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_27b87(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_2e722(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_551d9(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<__RT_impl_Runtime_WaitUntilBlocked_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_151ff(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_98b4a(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_add9e(
        this: *mut Self,
        callback: LocalHeap_SleepInSafepoint_Lambda,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_58a4e(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_2123c(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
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
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_6abec(
        this: *mut Self,
        callback: CollectionBarrier_AwaitCollectionBackground_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_51602(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<CollectionBarrier_AwaitCollectionBackground_Lambda> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_f9b9d(
        this: *mut Self,
        callback: ParkingThread_ParkedJoin_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_1f87a(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoin_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_e9ba3(
        this: *mut Self,
        callback: ParkedMutexGuard_ctor_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_aea10(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<ParkedMutexGuard_ctor_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_ddb53(
        this: *mut Self,
        callback: ParkedMutexGuardIf_ctor_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_2ae06(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<ParkedMutexGuardIf_ctor_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_0cdff(
        this: *mut Self,
        callback: ParkingSemaphore_ParkedWait_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_a9d9f(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<ParkingSemaphore_ParkedWait_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_7e685(
        this: *mut Self,
        callback: IsolateSafepoint_LockMutex_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_88047(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<IsolateSafepoint_LockMutex_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_cb762(
        this: *mut Self,
        callback: GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_56ac9(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_645a0(
        this: *mut Self,
        callback: __RT_impl_Runtime_WaitUntilBlocked_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_551d9(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<__RT_impl_Runtime_WaitUntilBlocked_Lambda> { this_: this, callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_ExecuteWhileParked_Lambda<Callback> {
    pub this_: *mut LocalHeap,
    pub callback: Callback,
}

impl LocalHeap_ExecuteWhileParked_Lambda<CollectionBarrier_AwaitCollectionBackground_Lambda> {
    #[inline]
    pub unsafe fn internal_call_3c189(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_154b3((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoin_Lambda> {
    #[inline]
    pub unsafe fn internal_call_b6727(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_77fea((*this).this_, (*this).callback);
    }
}

impl<T: Copy>
    LocalHeap_ExecuteWhileParked_Lambda<
        ParkingThread_ParkedJoinAll_Lambda<
            __Cr_vector_a38e9<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn internal_call_c4b33(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_59_1b5cd::<T>((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuard_ctor_Lambda> {
    #[inline]
    pub unsafe fn internal_call_9a88a(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ddb3e((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuardIf_ctor_Lambda> {
    #[inline]
    pub unsafe fn internal_call_698ad(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_f33a8((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<ParkingSemaphore_ParkedWait_Lambda> {
    #[inline]
    pub unsafe fn internal_call_251ce(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_37518((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<IsolateSafepoint_LockMutex_Lambda> {
    #[inline]
    pub unsafe fn internal_call_dd494(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ac41e((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392> {
    #[inline]
    pub unsafe fn internal_call_956ca(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_50555((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<__RT_impl_Runtime_WaitUntilBlocked_Lambda> {
    #[inline]
    pub unsafe fn internal_call_96a47(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_c6c9b((*this).this_, (*this).callback);
    }
}

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_10721(
        this: *mut Self,
        callback: OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_fc6ec(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<
                OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda,
            > {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_91df2(
        this: *mut Self,
        callback: Isolate_Deinit_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_a17a2(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<Isolate_Deinit_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_6c0a7(
        this: *mut Self,
        callback: MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_2e86b(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_949ea(
        this: *mut Self,
        callback: Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_f2582(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda> {
                this_: this,
                callback,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_ExecuteMainThreadWhileParked_Lambda<Callback> {
    pub this_: *mut LocalHeap,
    pub callback: Callback,
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda> {
    #[inline]
    pub unsafe fn internal_call_5d9ee(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_de382((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<Isolate_Deinit_Lambda> {
    #[inline]
    pub unsafe fn internal_call_86ba9(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_85a05((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda> {
    #[inline]
    pub unsafe fn internal_call_63ec6(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_54499((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda> {
    #[inline]
    pub unsafe fn internal_call_bb849(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_c130c((*this).this_, (*this).callback);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> LocalHeap_ExecuteMainThreadWhileParked_Lambda<ConcurrentThread_Run_Lambda<T>> {
    #[inline]
    pub unsafe fn internal_call_a7025(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_59_b97e7::<T>((*this).this_, (*this).callback);
    }
}

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn internal_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_103_40fb8(
        this: *mut Self,
        callback: InterpreterCompilationJob_ExecuteJobImpl_Lambda,
    ) {
        Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_03b11(
            Heap::stack(Self::heap(this)),
            ThreadId::Current().ToInteger(),
            LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda::<InterpreterCompilationJob_ExecuteJobImpl_Lambda> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_103_beddf(
        this: *mut Self,
        callback: Parser_ParseOnBackground_Lambda,
    ) {
        Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_f5b19(
            Heap::stack(Self::heap(this)),
            ThreadId::Current().ToInteger(),
            LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda::<Parser_ParseOnBackground_Lambda> {
                this_: this,
                callback,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<Callback> {
    pub this_: *mut LocalHeap,
    pub callback: Callback,
}

impl LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<InterpreterCompilationJob_ExecuteJobImpl_Lambda> {
    #[inline]
    pub unsafe fn internal_call_4d0c5(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_92a77((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<Parser_ParseOnBackground_Lambda> {
    #[inline]
    pub unsafe fn internal_call_30719(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_9b152((*this).this_, (*this).callback);
    }
}

impl SetCurrentLocalHeapScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self::new_LocalHeap_ptr(Isolate::main_thread_local_heap(isolate))
    }

    #[inline]
    pub unsafe fn new_LocalHeap_ptr(local_heap: *mut LocalHeap) -> Self {
        let this = Self { saved_local_heap_: LocalHeap::TryGetCurrent() };
        LocalHeap::SetCurrent(local_heap);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalHeap::SetCurrent((*this).saved_local_heap_); }
}

rt::thread_local! { pub static g_current_local_heap_: *mut LocalHeap; }

impl LocalHeap {
    pub unsafe fn SetCurrent(local_heap: *mut Self) { *g_current_local_heap_.p() = local_heap; }

    /// The parameter `stack_start` is only used for stack-allocated instances,
    /// where `kind == ThreadKind::kBackground`.
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        kind: ThreadKind,
        mut persistent_handles: unique_ptr_PersistentHandles,
        mut stack_start: Stack_StackSlot,
    ) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        (*this).heap_ = heap;
        _ = PtrComprCageAccessScope::new(Heap::isolate(heap));
        (*this).is_main_thread_ = kind == thread_kind::kMain;
        (*this).state_ = LocalHeap_AtomicThreadState::new(LocalHeap_ThreadState::Parked());
        (*this).allocation_failed_ = false;
        (*this).nested_parked_scopes_ = 0;
        (*this).saved_current_local_heap_ = std::ptr::null_mut::<Self>();
        (*this).saved_current_isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).prev_ = std::ptr::null_mut::<Self>();
        (*this).next_ = std::ptr::null_mut::<Self>();
        let p_1 = rt::operator_new(size_of::<LocalHandles>()) as *mut LocalHandles;
        LocalHandles::ctor(p_1);
        (*this).handles_ = unique_ptr_LocalHandles::new_165(p_1);
        (*this).persistent_handles_ = unique_ptr_PersistentHandles::new(&raw mut persistent_handles);
        (*this).marking_barrier_ = unique_ptr_MarkingBarrier::new_157();
        (*this).boostable_priority_ = unique_ptr_ScopedBoostablePriority::new_157();
        (*this).gc_epilogue_callbacks_ = GCCallbacksInSafepoint::new();
        SmallVector_GCRootsProvider_ptr_4::ctor::<{ base_kInlineSize_b0ac7 }>(&raw mut (*this).roots_providers_);
        HeapAllocator::ctor(&raw mut (*this).heap_allocator_, this);
        (*this).saved_marking_barrier_ = std::ptr::null_mut::<MarkingBarrier>();
        Stack::ctor(&raw mut (*this).stack_);
        (*this).stack_start_scope_ =
            __Cr_optional_695cf::<StackStartScope, __optional_move_base_StackStartScope_0>::__Cr_new_5e35f();
        if !Self::is_main_thread(this) {
            HeapAllocator::Setup(&raw mut (*this).heap_allocator_);
            Self::SetUpMarkingBarrier(this);
            let this_2 = V8::GetCurrentPlatform();
            unique_ptr_ScopedBoostablePriority::op_assign_unique_ptr_ScopedBoostablePriority_ref(
                &raw mut (*this).boostable_priority_,
                &mut rt::scoped(Platform::CreateBoostablePriorityScope(this_2)).0,
            );
        }
        IsolateSafepoint::AddLocalHeap_Lambda(
            Heap::safepoint((*this).heap_),
            this,
            LocalHeap_ctor_Lambda { this_: this },
        );
        (*this).persistent_handles_.to_bool();
        if !Self::is_main_thread(this) {
            (*this).saved_current_local_heap_ = Self::TryGetCurrent();
            // Set the stack start for the outermost background `LocalHeap` on this
            // thread. When `saved_current_local_heap_->is_main_thread()` is true, a
            // parked main thread is constructing a background `LocalHeap` (whose
            // segment in `Stack::background_stacks_` is separate from the main thread's
            // `Stack::current_segment_`). For nested background `LocalHeap`s, keep the
            // outermost stack start because `Stack::background_stacks_` only stores a
            // single segment per thread.
            if (*this).saved_current_local_heap_.is_null() || Self::is_main_thread((*this).saved_current_local_heap_) {
                __Cr_optional_695cf::<StackStartScope, __optional_move_base_StackStartScope_0>::emplace_StackSlot_ref_0(
                    &raw mut (*this).stack_start_scope_,
                    &raw mut stack_start,
                );
            }
            (*this).saved_current_isolate_ = Isolate::TryGetCurrent();
            Isolate::SetCurrent(Heap::isolate((*this).heap_));
            Self::SetCurrent(this);
        }
        Stack::SetScanSimulatorCallback(&raw mut (*this).stack_, Some(Isolate::IterateRegistersAndStackOfSimulator));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_ctor_Lambda {
    pub this_: *mut LocalHeap,
}

impl LocalHeap_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if !LocalHeap::is_main_thread((*this).this_) {
            (*(*this).this_).saved_marking_barrier_ =
                WriteBarrier::SetForThread((*(*this).this_).marking_barrier_.get());
            if IncrementalMarking::IsMarking(Heap::incremental_marking((*(*this).this_).heap_)) {
                MarkingBarrier::Activate(
                    (*(*this).this_).marking_barrier_.op_arrow(),
                    IncrementalMarking::IsCompacting(Heap::incremental_marking((*(*this).this_).heap_)),
                    IncrementalMarking::marking_mode(Heap::incremental_marking((*(*this).this_).heap_)),
                );
            }
            LocalHeap::SetUpSharedMarking((*this).this_);
        }
    }
}

impl LocalHeap {
    pub unsafe fn dtor(this: *mut Self) {
        // Park thread since removing the local heap could block.
        Self::EnsureParkedBeforeDestruction(this);
        IsolateSafepoint::RemoveLocalHeap_Lambda(
            Heap::safepoint((*this).heap_),
            this,
            LocalHeap_dtor_Lambda { this_: this },
        );
        if !Self::is_main_thread(this) {
            Isolate::SetCurrent((*this).saved_current_isolate_);
            Self::SetCurrent((*this).saved_current_local_heap_);
        }
        __Cr_optional_695cf::<StackStartScope, __optional_move_base_StackStartScope_0>::__Cr_dtor_b3bc1(
            &raw mut (*this).stack_start_scope_,
        );
        Stack::dtor(&raw mut (*this).stack_);
        HeapAllocator::dtor(&raw mut (*this).heap_allocator_);
        SmallVector_GCRootsProvider_ptr_4::base_dtor_3888b(&raw mut (*this).roots_providers_);
        GCCallbacksInSafepoint::dtor(&raw mut (*this).gc_epilogue_callbacks_);
        unique_ptr_ScopedBoostablePriority::__Cr_dtor_87555(&raw mut (*this).boostable_priority_);
        unique_ptr_MarkingBarrier::__Cr_dtor_61800(&raw mut (*this).marking_barrier_);
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).persistent_handles_);
        unique_ptr_LocalHandles::__Cr_dtor_efc4d(&raw mut (*this).handles_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_dtor_Lambda {
    pub this_: *mut LocalHeap,
}

impl LocalHeap_dtor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        LocalHeap::FreeLinearAllocationAreas((*this).this_);
        if !LocalHeap::is_main_thread((*this).this_) {
            MarkingBarrier::PublishIfNeeded((*(*this).this_).marking_barrier_.op_arrow());
            MarkingBarrier::PublishSharedIfNeeded((*(*this).this_).marking_barrier_.op_arrow());
            WriteBarrier::SetForThread((*(*this).this_).saved_marking_barrier_);
        }
    }
}

impl LocalHeap {
    /// Used to make SetupMainThread() available to unit tests.
    pub unsafe fn SetUpMainThreadForTesting(this: *mut Self) {
        Self::Unpark(this);
        HeapAllocator::Setup(&raw mut (*this).heap_allocator_);
        Self::SetUpMarkingBarrier(this);
        Self::SetUpSharedMarking(this);
    }

    /// Set up this LocalHeap as main thread.
    pub unsafe fn SetUpMainThread(this: *mut Self) {
        HeapAllocator::Setup(&raw mut (*this).heap_allocator_);
        Self::SetUpMarkingBarrier(this);
        Self::SetUpSharedMarking(this);
    }

    pub unsafe fn BoostPriority(this: *mut Self) {
        if (*this).boostable_priority_.to_bool() {
            let this_1 = (*this).boostable_priority_.op_arrow();
            ((**(this_1 as *const *const ScopedBoostablePriority_vtable)).BoostPriority)(this_1);
        }
    }

    pub unsafe fn ResetPriority(this: *mut Self) {
        if (*this).boostable_priority_.to_bool() {
            let this_1 = (*this).boostable_priority_.op_arrow();
            ((**(this_1 as *const *const ScopedBoostablePriority_vtable)).Reset)(this_1);
        }
    }

    pub unsafe fn SetUpMarkingBarrier(this: *mut Self) {
        unique_ptr_MarkingBarrier::op_assign_unique_ptr_MarkingBarrier_ref(
            &raw mut (*this).marking_barrier_,
            &mut rt::scoped(make_unique_MarkingBarrier_0(this)).0,
        );
    }

    pub unsafe fn SetUpSharedMarking(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap_);
        if Isolate::has_shared_space(isolate) && !Isolate::is_shared_space_isolate(isolate) {
            if IncrementalMarking::IsMajorMarking(Heap::incremental_marking(Isolate::heap(
                Isolate::shared_space_isolate(isolate),
            ))) {
                MarkingBarrier::ActivateShared((*this).marking_barrier_.op_arrow());
            }
        }
    }

    pub unsafe fn EnsurePersistentHandles(this: *mut Self) {
        if !(*this).persistent_handles_.to_bool() {
            unique_ptr_PersistentHandles::op_assign_unique_ptr_PersistentHandles_ref(
                &raw mut (*this).persistent_handles_,
                &mut rt::scoped(Isolate::NewPersistentHandles(Heap::isolate((*this).heap_))).0,
            );
        }
    }

    pub unsafe fn AttachPersistentHandles(this: *mut Self, mut persistent_handles: unique_ptr_PersistentHandles) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        unique_ptr_PersistentHandles::op_assign_unique_ptr_PersistentHandles_ref(
            &raw mut (*this).persistent_handles_,
            &raw mut persistent_handles,
        );
    }

    pub unsafe fn DetachPersistentHandles(this: *mut Self) -> unique_ptr_PersistentHandles {
        (*this).persistent_handles_.to_bool();
        unique_ptr_PersistentHandles::new(&raw mut (*this).persistent_handles_)
    }

    pub unsafe fn IsParked(this: *const Self) -> bool {
        LocalHeap_AtomicThreadState::load_relaxed(&raw const (*this).state_).IsParked()
    }

    pub unsafe fn IsRunning(this: *const Self) -> bool {
        LocalHeap_AtomicThreadState::load_relaxed(&raw const (*this).state_).IsRunning()
    }

    pub unsafe fn ParkSlowPath(this: *mut Self) {
        loop {
            let mut current_state = LocalHeap_ThreadState::Running();
            if LocalHeap_AtomicThreadState::CompareExchangeStrong(
                &raw mut (*this).state_,
                &raw mut current_state,
                LocalHeap_ThreadState::Parked(),
            ) {
                return;
            }
            // CAS above failed, so state is Running with some additional flag.
            if Self::is_main_thread(this) {
                if current_state.IsSafepointRequested() {
                    let old_state = LocalHeap_AtomicThreadState::SetParked(&raw mut (*this).state_);
                    IsolateSafepoint::NotifyPark(Heap::safepoint((*this).heap_));
                    if old_state.IsCollectionRequested() {
                        CollectionBarrier::CancelCollectionAndResumeThreads(
                            (*(*this).heap_).collection_barrier_.op_arrow(),
                        );
                    }
                    return;
                }
                if current_state.IsCollectionRequested() {
                    if !Heap::ignore_local_gc_requests(Self::heap(this)) {
                        Heap::PerformRequestedGC((*this).heap_, this);
                        continue;
                    }
                    if LocalHeap_AtomicThreadState::CompareExchangeStrong(
                        &raw mut (*this).state_,
                        &raw mut current_state,
                        current_state.SetParked(),
                    ) {
                        CollectionBarrier::CancelCollectionAndResumeThreads(
                            (*(*this).heap_).collection_barrier_.op_arrow(),
                        );
                        return;
                    }
                }
            } else {
                let old_state = LocalHeap_AtomicThreadState::SetParked(&raw mut (*this).state_);
                rt::check!(old_state.IsRunning(), V8_Fatal, c"old_state.IsRunning()");
                rt::check!(old_state.IsSafepointRequested(), V8_Fatal, c"old_state.IsSafepointRequested()");
                rt::check!(!old_state.IsCollectionRequested(), V8_Fatal, c"!old_state.IsCollectionRequested()");
                IsolateSafepoint::NotifyPark(Heap::safepoint((*this).heap_));
                return;
            }
        }
    }

    pub unsafe fn UnparkSlowPath(this: *mut Self) {
        loop {
            let mut current_state = LocalHeap_ThreadState::Parked();
            if LocalHeap_AtomicThreadState::CompareExchangeStrong(
                &raw mut (*this).state_,
                &raw mut current_state,
                LocalHeap_ThreadState::Running(),
            ) {
                return;
            }
            // CAS above failed, so state is Parked with some additional flag.
            if Self::is_main_thread(this) {
                if current_state.IsSafepointRequested() {
                    Self::SleepInUnpark(this);
                    continue;
                }
                if current_state.IsCollectionRequested() {
                    if !LocalHeap_AtomicThreadState::CompareExchangeStrong(
                        &raw mut (*this).state_,
                        &raw mut current_state,
                        current_state.SetRunning(),
                    ) {
                        continue;
                    }
                    if !Heap::ignore_local_gc_requests(Self::heap(this)) {
                        Heap::PerformRequestedGC((*this).heap_, this);
                    }
                    return;
                }
            } else {
                Self::SleepInUnpark(this);
            }
        }
    }

    pub unsafe fn SleepInUnpark(this: *mut Self) {
        let scope_id: GCTracer_Scope_ScopeId;
        let thread_kind: ThreadKind;
        if Self::is_main_thread(this) {
            scope_id = GCTracer_Scope::UNPARK;
            thread_kind = thread_kind::kMain;
        } else {
            scope_id = GCTracer_Scope::BACKGROUND_UNPARK;
            thread_kind = thread_kind::kBackground;
        }
        let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), scope_id, thread_kind));
        IsolateSafepoint::WaitInUnpark(Heap::safepoint((*this).heap_));
    }

    pub unsafe fn EnsureParkedBeforeDestruction(this: *mut Self) {}

    pub unsafe fn SafepointSlowPath(this: *mut Self) {
        let current_state = LocalHeap_AtomicThreadState::load_relaxed(&raw const (*this).state_);
        if Self::is_main_thread(this) {
            if current_state.IsSafepointRequested() {
                Self::SleepInSafepoint(this);
            }
            if current_state.IsCollectionRequested() {
                Heap::PerformRequestedGC((*this).heap_, this);
            }
        } else {
            Self::SleepInSafepoint(this);
        }
    }

    pub unsafe fn SleepInSafepoint(this: *mut Self) {
        let scope_id: GCTracer_Scope_ScopeId;
        let thread_kind: ThreadKind;
        if Self::is_main_thread(this) {
            scope_id = GCTracer_Scope::SAFEPOINT;
            thread_kind = thread_kind::kMain;
        } else {
            scope_id = GCTracer_Scope::BACKGROUND_SAFEPOINT;
            thread_kind = thread_kind::kBackground;
        }
        let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(Heap::tracer((*this).heap_), scope_id, thread_kind));
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_add9e(
            this,
            LocalHeap_SleepInSafepoint_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_SleepInSafepoint_Lambda {
    pub this_: *mut LocalHeap,
}

impl LocalHeap_SleepInSafepoint_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Parking the running thread here is an optimization. We do not need to
        // wake this thread up to reach the next safepoint.
        let old_state = LocalHeap_AtomicThreadState::SetParked(&raw mut (*(*this).this_).state_);
        rt::check!(old_state.IsRunning(), V8_Fatal, c"old_state.IsRunning()");
        rt::check!(old_state.IsSafepointRequested(), V8_Fatal, c"old_state.IsSafepointRequested()");
        rt::check!(
            !old_state.IsCollectionRequested() || LocalHeap::is_main_thread((*this).this_),
            V8_Fatal,
            c"old_state.IsCollectionRequested() implies is_main_thread()"
        );
        IsolateSafepoint::WaitInSafepoint(Heap::safepoint((*(*this).this_).heap_));
        let mut ignore_gc_requests =
            __Cr_optional_695cf::<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0>::__Cr_new_5e35f(
            );
        let _ignore_gc_requests = rt::guard(&raw mut ignore_gc_requests);
        if LocalHeap::is_main_thread((*this).this_) {
            __Cr_optional_695cf::<IgnoreLocalGCRequests, __optional_move_base_IgnoreLocalGCRequests_0>::__Cr_emplace_Heap_ptr_0_Heap_ptr_ref_467_ab978(&raw mut ignore_gc_requests, &mut LocalHeap::heap((*this).this_));
        }
        LocalHeap::Unpark((*this).this_);
    }
}

impl LocalHeap {
    /// Give up all LABs. Used for e.g. full GCs.
    pub unsafe fn FreeLinearAllocationAreas(this: *mut Self) {
        HeapAllocator::FreeLinearAllocationAreas(&raw mut (*this).heap_allocator_);
    }

    /// Make all LABs iterable.
    pub unsafe fn MakeLinearAllocationAreasIterable(this: *mut Self) {
        HeapAllocator::MakeLinearAllocationAreasIterable(&raw mut (*this).heap_allocator_);
    }

    /// Mark/Unmark all LABs except for new and shared space. Use for black
    /// allocation.
    pub unsafe fn MarkLinearAllocationAreasBlack(this: *mut Self) {
        HeapAllocator::MarkLinearAllocationAreasBlack(&raw mut (*this).heap_allocator_);
    }

    /// Mark/Unmark linear allocation areas in shared heap black. Used for black
    /// allocation.
    pub unsafe fn MarkSharedLinearAllocationAreasBlack(this: *mut Self) {
        if !HeapAllocator::shared_space_allocator(&raw mut (*this).heap_allocator_).is_null() {
            MainAllocator::MarkLinearAllocationAreaBlack(HeapAllocator::shared_space_allocator(
                &raw mut (*this).heap_allocator_,
            ));
        }
    }

    /// Free all LABs and reset free-lists except for the new and shared space.
    /// Used on black allocation.
    pub unsafe fn FreeLinearAllocationAreasAndResetFreeLists(this: *mut Self) {
        HeapAllocator::FreeLinearAllocationAreasAndResetFreeLists(&raw mut (*this).heap_allocator_);
    }

    pub unsafe fn FreeSharedLinearAllocationAreasAndResetFreeLists(this: *mut Self) {
        if !HeapAllocator::shared_space_allocator(&raw mut (*this).heap_allocator_).is_null() {
            MainAllocator::FreeLinearAllocationAreaAndResetFreeList(HeapAllocator::shared_space_allocator(
                &raw mut (*this).heap_allocator_,
            ));
        }
    }

    /// Adds a callback that is invoked with the given |data| after each GC.
    /// The callback is invoked on the main thread before any background thread
    /// resumes. The callback must not allocate or make any other calls that
    /// can trigger GC.
    pub unsafe fn AddGCEpilogueCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepoint_GCType,
    ) {
        GCCallbacksInSafepoint::Add(&raw mut (*this).gc_epilogue_callbacks_, callback, data, gc_type);
    }

    pub unsafe fn RemoveGCEpilogueCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        GCCallbacksInSafepoint::Remove(&raw mut (*this).gc_epilogue_callbacks_, callback, data);
    }

    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor) {
        LocalHandles::Iterate((*this).handles_.op_arrow(), visitor);
        for provider in rt::values(
            SmallVector_GCRootsProvider_ptr_4::begin(&raw mut (*this).roots_providers_),
            SmallVector_GCRootsProvider_ptr_4::end(&raw mut (*this).roots_providers_),
        ) {
            ((**(provider as *const *const GCRootsProvider_vtable)).Iterate)(provider, visitor);
        }
    }

    pub unsafe fn InvokeGCEpilogueCallbacksInSafepoint(this: *mut Self, gc_type: GCCallbacksInSafepoint_GCType) {
        GCCallbacksInSafepoint::Invoke(&raw const (*this).gc_epilogue_callbacks_, gc_type);
    }

    pub unsafe fn NotifyObjectSizeChange(
        this: *mut Self,
        object: Tagged_HeapObject,
        old_size: i32,
        new_size: i32,
        clear_recorded_slots: StrongAlias<ClearRecordedSlotsTag, bool>,
    ) {
        Heap::NotifyObjectSizeChange(Self::heap(this), object, old_size, new_size, clear_recorded_slots);
    }
}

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
    pub heap_: *mut Heap,
    pub is_main_thread_: bool,
    pub state_: LocalHeap_AtomicThreadState,
    pub allocation_failed_: bool,
    pub nested_parked_scopes_: i32,
    pub saved_current_local_heap_: *mut LocalHeap,
    pub saved_current_isolate_: *mut Isolate,
    pub prev_: *mut LocalHeap,
    pub next_: *mut LocalHeap,
    pub handles_: unique_ptr_LocalHandles,
    pub persistent_handles_: unique_ptr_PersistentHandles,
    pub marking_barrier_: unique_ptr_MarkingBarrier,
    pub boostable_priority_: unique_ptr_ScopedBoostablePriority,
    pub gc_epilogue_callbacks_: GCCallbacksInSafepoint,
    pub roots_providers_: SmallVector_GCRootsProvider_ptr_4,
    pub heap_allocator_: HeapAllocator,
    pub saved_marking_barrier_: *mut MarkingBarrier,
    /// Stack information for the thread using this local heap.
    pub stack_: Stack,
    pub stack_start_scope_: __Cr_optional_695cf<StackStartScope, __optional_move_base_StackStartScope_0>,
}

impl rt::Destroy for LocalHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalHeap) { LocalHeap::dtor(this) }
}

impl LocalHeap {
    /// Frequently invoked by local thread to check whether safepoint was requested
    /// from the main thread.
    #[inline]
    pub unsafe fn Safepoint(this: *mut Self) {
        let current = LocalHeap_AtomicThreadState::load_relaxed(&raw const (*this).state_);
        if current.IsRunningWithSlowPathFlag() {
            Self::SafepointSlowPath(this);
        }
    }

    #[inline]
    pub unsafe fn handles(this: *mut Self) -> *mut LocalHandles { (*this).handles_.get() }

    #[inline]
    pub unsafe fn NewPersistentHandle_FieldType(
        this: *mut Self,
        object: internal_Tagged_c3d49<FieldType, Tagged_Object>,
    ) -> Handle<FieldType> {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_FieldType((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_HeapObject(this: *mut Self, object: Tagged_HeapObject) -> Handle<HeapObject> {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_HeapObject((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Object(this: *mut Self, object: Tagged_Object) -> Handle<Object> {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Object((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Smi(this: *mut Self, object: Tagged_Smi) -> Handle<Smi> {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Smi((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentMaybeHandle_3424(
        this: *mut Self,
        maybe_handle: MaybeDirectHandle<SharedFunctionInfo>,
    ) -> MaybeHandle<SharedFunctionInfo> {
        let mut handle = DirectHandle::<SharedFunctionInfo>::new();
        if maybe_handle.internal_ToHandle_T_const_282_87837(&raw mut handle) {
            return MaybeHandle::<SharedFunctionInfo>::new_T_39::<SharedFunctionInfo>(
                Self::internal_NewPersistentHandle_T_99_9018f::<SharedFunctionInfo>(this, handle),
            );
        }
        MaybeHandle::<SharedFunctionInfo>::new_NullMaybeHandleType(kNullMaybeHandle)
    }

    #[inline]
    pub unsafe fn IsRetryOfFailedAllocation(this: *const Self) -> bool { (*this).allocation_failed_ }

    #[inline]
    pub unsafe fn SetRetryOfFailedAllocation(this: *mut Self, value: bool) { (*this).allocation_failed_ = value; }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }

    #[inline]
    pub unsafe fn AsHeap(this: *const Self) -> *mut Heap { Self::heap(this) }

    #[inline]
    pub unsafe fn marking_barrier(this: *mut Self) -> *mut MarkingBarrier { (*this).marking_barrier_.get() }

    /// Fetches a pointer to the current LocalHeap from the TLS variable or returns
    /// nullptr if not set.
    #[inline(always)]
    pub unsafe fn TryGetCurrent() -> *mut Self {
        // Fetches a pointer to the current LocalHeap from the TLS variable or returns
        // nullptr if not set.
        *g_current_local_heap_.p()
    }

    /// Fetches a pointer to the current LocalHeap from the TLS variable. DHECKs
    /// that LocalHeap is non-null.
    #[inline]
    pub unsafe fn Current() -> *mut Self {
        let local_heap = Self::TryGetCurrent();
        local_heap
    }

    #[inline]
    pub unsafe fn is_main_thread(this: *const Self) -> bool { (*this).is_main_thread_ }

    #[inline]
    pub unsafe fn is_main_thread_for(this: *const Self, heap: *mut Heap) -> bool {
        Self::is_main_thread(this) && (*this).heap_ == heap
    }

    #[inline]
    pub unsafe fn read_only_space(this: *mut Self) -> *mut ReadOnlySpace { Heap::read_only_space((*this).heap_) }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut HeapAllocator { &raw mut (*this).heap_allocator_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_ThreadState {
    pub raw_state_: u8,
}

impl LocalHeap_ThreadState {
    #[inline]
    pub unsafe fn Parked() -> Self { Self::new(BitField_bool_0_1_u8::base_kMask_b9260) }

    #[inline]
    pub unsafe fn Running() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn IsRunning(self) -> bool {
        !BitField_bool_0_1_u8::base_decode_u8_9a98b::<{ BitField_bool_0_1_u8::base_kMask_b9260 }>(self.raw_state_)
    }

    #[inline]
    pub unsafe fn SetRunning(self) -> Self { Self::new(self.raw_state_ & !BitField_bool_0_1_u8::base_kMask_b9260) }

    #[inline]
    pub unsafe fn IsParked(self) -> bool {
        BitField_bool_0_1_u8::base_decode_u8_9a98b::<{ BitField_bool_0_1_u8::base_kMask_b9260 }>(self.raw_state_)
    }

    #[inline]
    pub unsafe fn SetParked(self) -> Self { Self::new(BitField_bool_0_1_u8::base_kMask_b9260 | self.raw_state_) }

    #[inline]
    pub unsafe fn IsSafepointRequested(self) -> bool {
        BitField_bool_1_1_u8::base_decode_u8_9a98b::<{ BitField_bool_1_1_u8::base_kMask_66d35 }>(self.raw_state_)
    }

    #[inline]
    pub unsafe fn IsCollectionRequested(self) -> bool {
        BitField_bool_2_1_u8::base_decode_u8_9a98b::<{ BitField_bool_2_1_u8::base_kMask_4746c }>(self.raw_state_)
    }

    #[inline]
    pub unsafe fn IsRunningWithSlowPathFlag(self) -> bool {
        self.IsRunning()
            && (self.raw_state_ as i32
                & (BitField_bool_1_1_u8::base_kMask_66d35 as i32 | BitField_bool_2_1_u8::base_kMask_4746c as i32))
                != 0
    }

    #[inline]
    pub unsafe fn new(value: u8) -> Self { Self { raw_state_: value } }

    #[inline]
    pub unsafe fn raw(self) -> u8 { self.raw_state_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_AtomicThreadState {
    pub raw_state_: __Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>>,
}

impl LocalHeap_AtomicThreadState {
    #[inline]
    pub unsafe fn new(state: LocalHeap_ThreadState) -> Self {
        Self { raw_state_: __Cr_atomic_d82f7::<u8, __Cr___atomic_base_b8bb1<u8>>::__Cr_new_T_c444d(state.raw()) }
    }

    #[inline]
    pub unsafe fn CompareExchangeStrong(
        this: *mut Self,
        expected: *mut LocalHeap_ThreadState,
        updated: LocalHeap_ThreadState,
    ) -> bool {
        __atomic_base_WaitState_0::compare_exchange_strong(
            &raw mut (*this).raw_state_.base.base,
            &raw mut (*expected).raw_state_,
            updated.raw(),
            memory_order_seq_cst,
        )
    }

    #[inline]
    pub unsafe fn CompareExchangeWeak(
        this: *mut Self,
        expected: *mut LocalHeap_ThreadState,
        updated: LocalHeap_ThreadState,
    ) -> bool {
        __atomic_base_WaitState_0::compare_exchange_weak(
            &raw mut (*this).raw_state_.base.base,
            &raw mut (*expected).raw_state_,
            updated.raw(),
            memory_order_seq_cst,
        )
    }

    #[inline]
    pub unsafe fn SetParked(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__Cr___atomic_base_b8bb1::<u8>::fetch_or(
            &raw mut (*this).raw_state_.base,
            BitField_bool_0_1_u8::base_kMask_b9260,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn SetSafepointRequested(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__Cr___atomic_base_b8bb1::<u8>::fetch_or(
            &raw mut (*this).raw_state_.base,
            BitField_bool_1_1_u8::base_kMask_66d35,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn ClearSafepointRequested(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__Cr___atomic_base_b8bb1::<u8>::fetch_and(
            &raw mut (*this).raw_state_.base,
            !BitField_bool_1_1_u8::base_kMask_66d35,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn SetCollectionRequested(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__Cr___atomic_base_b8bb1::<u8>::fetch_or(
            &raw mut (*this).raw_state_.base,
            BitField_bool_2_1_u8::base_kMask_4746c,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn ClearCollectionRequested(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__Cr___atomic_base_b8bb1::<u8>::fetch_and(
            &raw mut (*this).raw_state_.base,
            !BitField_bool_2_1_u8::base_kMask_4746c,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn load_relaxed(this: *const Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__atomic_base_WaitState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).raw_state_.base.base,
            memory_order_relaxed,
        ))
    }
}

impl LocalHeap {
    #[inline]
    pub unsafe fn Park(this: *mut Self) {
        let mut expected = LocalHeap_ThreadState::Running();
        if !LocalHeap_AtomicThreadState::CompareExchangeWeak(
            &raw mut (*this).state_,
            &raw mut expected,
            LocalHeap_ThreadState::Parked(),
        ) {
            Self::ParkSlowPath(this);
        }
    }

    #[inline]
    pub unsafe fn Unpark(this: *mut Self) {
        let mut expected = LocalHeap_ThreadState::Parked();
        if !LocalHeap_AtomicThreadState::CompareExchangeWeak(
            &raw mut (*this).state_,
            &raw mut expected,
            LocalHeap_ThreadState::Running(),
        ) {
            Self::UnparkSlowPath(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCurrentLocalHeapScope {
    pub saved_local_heap_: *mut LocalHeap,
}

impl rt::Destroy for SetCurrentLocalHeapScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCurrentLocalHeapScope) { SetCurrentLocalHeapScope::dtor(this) }
}
