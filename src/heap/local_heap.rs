// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h, src/heap/local-heap.cc, src/heap/local-heap.h

use crate::include::v8_platform::{Platform, ScopedBoostablePriority_vtable};
use crate::lib::__atomic::atomic::{__atomic_base_u8_0, __atomic_base_u8_1, atomic_u8};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_1_1_u8, BitField_bool_2_1_u8};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::Stack_StackSlot;
use crate::src::base::small_vector::SmallVector_GCRootsProvider_ptr_4;
use crate::src::base::strong_alias::ClearRecordedSlots;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType, ThreadKind, thread_kind};
use crate::src::common::ptr_compr::PtrComprCageAccessScope;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_MarkingBarrier_LocalHeap_ptr_0, unique_ptr_LocalHandles, unique_ptr_MarkingBarrier,
    unique_ptr_PersistentHandles, unique_ptr_ScopedBoostablePriority,
};
use crate::src::copies::lib::__optional::optional::{optional_IgnoreLocalGCRequests, optional_StackStartScope};
use crate::src::execution::isolate::{Isolate, Isolate_Deinit_Lambda};
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_CoverageInfo, DirectHandle_Script, DirectHandle_SharedFunctionInfo, Handle_4efa,
    Handle_5bfd, Handle_7884, Handle_9ed8, Handle_AllocationSite, Handle_ArrayBoilerplateDescription,
    Handle_BytecodeArray, Handle_Cell, Handle_ClosureFeedbackCellArray, Handle_Code, Handle_Context,
    Handle_CoverageInfo, Handle_DeoptimizationData, Handle_DescriptorArray, Handle_FeedbackCell, Handle_FieldType,
    Handle_FixedArray, Handle_FixedArrayBase, Handle_FunctionTemplateInfo, Handle_HeapNumber, Handle_HeapObject,
    Handle_InternalizedString, Handle_JSAny, Handle_JSArray, Handle_JSCallable, Handle_JSFunction,
    Handle_JSGlobalObject, Handle_JSGlobalProxy, Handle_JSModuleNamespace, Handle_JSObject, Handle_JSPrototype,
    Handle_Map, Handle_Name, Handle_NativeContext, Handle_Number, Handle_Object, Handle_ObjectBoilerplateDescription,
    Handle_PropertyCell, Handle_PrototypeInfo, Handle_RegExpBoilerplateDescription, Handle_ScopeInfo, Handle_Script,
    Handle_ScriptContextTable, Handle_SeqOneByteString, Handle_SeqTwoByteString, Handle_SharedFunctionInfo, Handle_Smi,
    Handle_String_, Handle_TemplateObjectDescription, Handle_TrustedByteArray, Handle_TrustedObject,
    Handle_Union_Smi_AllocationSite, Handle_Union_TheHole_JSObject, Handle_WasmInternalFunction,
    Handle_WasmTrustedInstanceData, Handle_WeakHomomorphicFixedArray, Handle_c4ac, Handle_dedd,
};
use crate::src::handles::local_handles::LocalHandles;
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_SharedFunctionInfo, MaybeHandle_Code, MaybeHandle_CoverageInfo, MaybeHandle_SharedFunctionInfo,
    kNullMaybeHandle,
};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::collection_barrier::{CollectionBarrier, CollectionBarrier_AwaitCollectionBackground_Lambda};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint, GCCallbacksInSafepoint_GCType, GCRootsProvider_vtable};
use crate::src::heap::gc_tracer::{GCTracer_Scope, GCTracer_Scope_ScopeId};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::parked_scope::{
    ParkedMutexGuardIf_ctor_Lambda, ParkedMutexGuard_ctor_Lambda, ParkedScope, ParkingSemaphore_ParkedWait_Lambda,
    ParkingThread_ParkedJoin_Lambda,
};
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::{
    GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392, IsolateSafepoint, IsolateSafepoint_LockMutex_Lambda,
};
use crate::src::init::v8::V8;
use crate::src::interpreter::interpreter::InterpreterCompilationJob_ExecuteJobImpl_Lambda;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda;
use crate::src::objects::tagged::{
    Tagged_1f9b, Tagged_5e7b, Tagged_69f1, Tagged_8a87, Tagged_AccessorInfo, Tagged_AllocationSite,
    Tagged_ArrayBoilerplateDescription, Tagged_ArrayList, Tagged_BytecodeArray, Tagged_Cell,
    Tagged_ClosureFeedbackCellArray, Tagged_Code, Tagged_Context, Tagged_CoverageInfo, Tagged_DeoptimizationData,
    Tagged_DescriptorArray, Tagged_DoubleStringCache, Tagged_FeedbackCell, Tagged_FieldType, Tagged_FixedArray,
    Tagged_FixedArrayBase, Tagged_FunctionTemplateInfo, Tagged_HeapNumber, Tagged_HeapObject,
    Tagged_InternalizedString, Tagged_JSAny, Tagged_JSArray, Tagged_JSCallable, Tagged_JSFunction,
    Tagged_JSGlobalObject, Tagged_JSGlobalProxy, Tagged_JSModuleNamespace, Tagged_JSObject, Tagged_JSPrototype,
    Tagged_Map, Tagged_Name, Tagged_NativeContext, Tagged_Number, Tagged_Object, Tagged_ObjectBoilerplateDescription,
    Tagged_PropertyCell, Tagged_ProtectedFixedArray, Tagged_ProtectedWeakFixedArray, Tagged_PrototypeInfo,
    Tagged_RegExpBoilerplateDescription, Tagged_RegisteredSymbolTable, Tagged_ScopeInfo, Tagged_Script,
    Tagged_ScriptContextTable, Tagged_SeqOneByteString, Tagged_SeqTwoByteString, Tagged_SharedFunctionInfo, Tagged_Smi,
    Tagged_SmiStringCache, Tagged_String_, Tagged_TemplateObjectDescription, Tagged_TrustedByteArray,
    Tagged_TrustedFixedArray, Tagged_TrustedObject, Tagged_TrustedWeakFixedArray, Tagged_Union_Smi_AllocationSite,
    Tagged_Union_TheHole_JSObject, Tagged_WasmDispatchTable, Tagged_WasmInternalFunction,
    Tagged_WasmTrustedInstanceData, Tagged_WeakArrayList, Tagged_WeakFixedArray, Tagged_WeakHomomorphicFixedArray,
    Tagged_accb, Tagged_b0e7,
};
use crate::src::objects::visitors::RootVisitor;
use crate::src::parsing::parser::Parser_ParseOnBackground_Lambda;
use crate::src::runtime::runtime_test::__RT_impl_Runtime_WaitUntilBlocked_Lambda;
use crate::src::snapshot::snapshot::Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda;

impl LocalHeap {
    #[inline]
    pub unsafe fn api_private_symbol_table(this: *mut Self) -> Tagged_RegisteredSymbolTable {
        Heap::api_private_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn api_symbol_table(this: *mut Self) -> Tagged_RegisteredSymbolTable {
        Heap::api_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn arguments_iterator_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::arguments_iterator_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_buffer_detaching_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::array_buffer_detaching_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_buffer_mutable_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::array_buffer_mutable_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_fulfilled_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::array_from_async_array_like_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_array_like_on_rejected_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::array_from_async_array_like_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_fulfilled_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::array_from_async_iterable_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_from_async_iterable_on_rejected_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::array_from_async_iterable_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_iterator_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::array_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_length_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::array_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn array_species_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::array_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_fulfilled_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_disposable_stack_on_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_disposable_stack_on_rejected_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_disposable_stack_on_rejected_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_dispose_from_sync_dispose_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_dispose_from_sync_dispose_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_from_sync_iterator_close_sync_and_rethrow_shared_fun(
        this: *mut Self,
    ) -> Tagged_SharedFunctionInfo {
        Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_function_await_reject_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_function_await_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_function_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_function_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_await_reject_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_generator_await_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_await_resolve_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_generator_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_reject_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged_SharedFunctionInfo {
        Heap::async_generator_return_closed_reject_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_closed_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged_SharedFunctionInfo {
        Heap::async_generator_return_closed_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_return_resolve_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_generator_return_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_generator_yield_with_await_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged_SharedFunctionInfo {
        Heap::async_generator_yield_with_await_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_iterator_prototype_async_dispose_resolve_closure_shared_fun(
        this: *mut Self,
    ) -> Tagged_SharedFunctionInfo {
        Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn async_iterator_value_unwrap_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::async_iterator_value_unwrap_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn basic_block_profiling_data(this: *mut Self) -> Tagged_ArrayList {
        Heap::basic_block_profiling_data(Self::heap(this))
    }

    #[inline]
    pub unsafe fn bound_function_length_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::bound_function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn bound_function_name_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::bound_function_name_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn builtins_constants_table(this: *mut Self) -> Tagged_FixedArray {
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
    pub unsafe fn detached_contexts(this: *mut Self) -> Tagged_WeakArrayList {
        Heap::detached_contexts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn double_string_cache(this: *mut Self) -> Tagged_DoubleStringCache {
        Heap::double_string_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_protected_fixed_array(this: *mut Self) -> Tagged_ProtectedFixedArray {
        Heap::empty_protected_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_protected_weak_fixed_array(this: *mut Self) -> Tagged_ProtectedWeakFixedArray {
        Heap::empty_protected_weak_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_script(this: *mut Self) -> Tagged_Script { Heap::empty_script(Self::heap(this)) }

    #[inline]
    pub unsafe fn empty_trusted_byte_array(this: *mut Self) -> Tagged_TrustedByteArray {
        Heap::empty_trusted_byte_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_fixed_array(this: *mut Self) -> Tagged_TrustedFixedArray {
        Heap::empty_trusted_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_trusted_weak_fixed_array(this: *mut Self) -> Tagged_TrustedWeakFixedArray {
        Heap::empty_trusted_weak_fixed_array(Self::heap(this))
    }

    #[inline]
    pub unsafe fn empty_wasm_dispatch_table(this: *mut Self) -> Tagged_WasmDispatchTable {
        Heap::empty_wasm_dispatch_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn error_stack_getter_fun_template(this: *mut Self) -> Tagged_FunctionTemplateInfo {
        Heap::error_stack_getter_fun_template(Self::heap(this))
    }

    #[inline]
    pub unsafe fn error_stack_setter_fun_template(this: *mut Self) -> Tagged_FunctionTemplateInfo {
        Heap::error_stack_setter_fun_template(Self::heap(this))
    }

    #[inline]
    pub unsafe fn feedback_vectors_for_profiling_tools(this: *mut Self) -> Tagged_Object {
        Heap::feedback_vectors_for_profiling_tools(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_length_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_name_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::function_name_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn function_prototype_accessor(this: *mut Self) -> Tagged_AccessorInfo {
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
    pub unsafe fn is_concat_spreadable_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::is_concat_spreadable_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn js_to_wasm_wrappers(this: *mut Self) -> Tagged_ProtectedWeakFixedArray {
        Heap::js_to_wasm_wrappers(Self::heap(this))
    }

    #[inline]
    pub unsafe fn last_debugging_id(this: *mut Self) -> Tagged_Smi { Heap::last_debugging_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn last_script_id(this: *mut Self) -> Tagged_Smi { Heap::last_script_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn last_stack_trace_id(this: *mut Self) -> Tagged_Smi { Heap::last_stack_trace_id(Self::heap(this)) }

    #[inline]
    pub unsafe fn lazy_closure_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::lazy_closure_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn locals_block_list_cache(this: *mut Self) -> Tagged_HeapObject {
        Heap::locals_block_list_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn map_iterator_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::map_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn materialized_objects(this: *mut Self) -> Tagged_FixedArray {
        Heap::materialized_objects(Self::heap(this))
    }

    #[inline]
    pub unsafe fn mega_dom_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::mega_dom_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn message_listeners(this: *mut Self) -> Tagged_ArrayList { Heap::message_listeners(Self::heap(this)) }

    #[inline]
    pub unsafe fn module_namespace_property_accessor(this: *mut Self) -> Tagged_AccessorInfo {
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
    pub unsafe fn no_date_time_configuration_change_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::no_date_time_configuration_change_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_elements_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::no_elements_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_profiling_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::no_profiling_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn no_undetectable_objects_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::no_undetectable_objects_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn number_string_not_regexp_like_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::number_string_not_regexp_like_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_all_resolve_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_settled_reject_element_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_all_settled_reject_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_all_settled_resolve_element_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_all_settled_resolve_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_any_reject_element_closure_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_any_reject_element_closure_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_capability_default_reject_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_capability_default_reject_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_capability_default_resolve_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_capability_default_resolve_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_catch_finally_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_catch_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_get_capabilities_executor_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_get_capabilities_executor_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_hook_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::promise_hook_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_resolve_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::promise_resolve_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_species_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::promise_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_then_finally_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_then_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_then_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::promise_then_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_thrower_finally_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_thrower_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn promise_value_thunk_finally_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::promise_value_thunk_finally_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn proxy_revoke_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::proxy_revoke_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn public_symbol_table(this: *mut Self) -> Tagged_RegisteredSymbolTable {
        Heap::public_symbol_table(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_match_global_atom_cache(this: *mut Self) -> Tagged_FixedArray {
        Heap::regexp_match_global_atom_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_multiple_cache(this: *mut Self) -> Tagged_FixedArray {
        Heap::regexp_multiple_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_species_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::regexp_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn regexp_split_cache(this: *mut Self) -> Tagged_FixedArray {
        Heap::regexp_split_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn script_list(this: *mut Self) -> Tagged_WeakArrayList { Heap::script_list(Self::heap(this)) }

    #[inline]
    pub unsafe fn serialized_global_proxy_sizes(this: *mut Self) -> Tagged_FixedArray {
        Heap::serialized_global_proxy_sizes(Self::heap(this))
    }

    #[inline]
    pub unsafe fn serialized_objects(this: *mut Self) -> Tagged_HeapObject {
        Heap::serialized_objects(Self::heap(this))
    }

    #[inline]
    pub unsafe fn set_iterator_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::set_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn shadow_realm_import_value_fulfilled_shared_fun(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::shadow_realm_import_value_fulfilled_shared_fun(Self::heap(this))
    }

    #[inline]
    pub unsafe fn shared_wasm_memories(this: *mut Self) -> Tagged_WeakArrayList {
        Heap::shared_wasm_memories(Self::heap(this))
    }

    #[inline]
    pub unsafe fn smi_string_cache(this: *mut Self) -> Tagged_SmiStringCache {
        Heap::smi_string_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_fulfilled_sfi(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::source_text_module_execute_async_module_fulfilled_sfi(Self::heap(this))
    }

    #[inline]
    pub unsafe fn source_text_module_execute_async_module_rejected_sfi(this: *mut Self) -> Tagged_SharedFunctionInfo {
        Heap::source_text_module_execute_async_module_rejected_sfi(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_iterator_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::string_iterator_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_length_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::string_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_length_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::string_length_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_split_cache(this: *mut Self) -> Tagged_FixedArray {
        Heap::string_split_cache(Self::heap(this))
    }

    #[inline]
    pub unsafe fn string_wrapper_to_primitive_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::string_wrapper_to_primitive_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn typed_array_species_protector(this: *mut Self) -> Tagged_PropertyCell {
        Heap::typed_array_species_protector(Self::heap(this))
    }

    #[inline]
    pub unsafe fn value_unavailable_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::value_unavailable_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wasm_canonical_rtts(this: *mut Self) -> Tagged_WeakFixedArray {
        Heap::wasm_canonical_rtts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_rtts(this: *mut Self) -> Tagged_WeakFixedArray {
        Heap::wasm_shared_canonical_rtts(Self::heap(this))
    }

    #[inline]
    pub unsafe fn weak_refs_keep_during_job(this: *mut Self) -> Tagged_HeapObject {
        Heap::weak_refs_keep_during_job(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wrapped_function_length_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::wrapped_function_length_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn wrapped_function_name_accessor(this: *mut Self) -> Tagged_AccessorInfo {
        Heap::wrapped_function_name_accessor(Self::heap(this))
    }

    #[inline]
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> AllocationResult {
        HeapAllocator::AllocateRaw(&raw mut (*this).heap_allocator_, size_in_bytes, type_, origin, alignment, hint)
    }

    pub unsafe fn AllocateRawWith_0(
        this: *mut Self,
        mut object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        object_size = object_size;
        HeapAllocator::AllocateRawWith_0(&raw mut (*this).heap_allocator_, object_size, type_, origin, alignment, hint)
    }

    pub unsafe fn AllocateRawWith_1(
        this: *mut Self,
        mut object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> Tagged_HeapObject {
        object_size = object_size;
        HeapAllocator::AllocateRawWith_1(&raw mut (*this).heap_allocator_, object_size, type_, origin, alignment, hint)
    }

    #[inline]
    pub unsafe fn AllocateRawOrFail(
        this: *mut Self,
        object_size: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
        alignment: AllocationAlignment,
        hint: AllocationHint,
    ) -> usize {
        Self::AllocateRawWith_1(this, object_size, type_, origin, alignment, hint).address()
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
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_a3349(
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce,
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
        callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0,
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

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_6abec(
        this: *mut Self,
        callback: CollectionBarrier_AwaitCollectionBackground_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_51602(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_f9b9d(
        this: *mut Self,
        callback: ParkingThread_ParkedJoin_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_1f87a(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_e9ba3(
        this: *mut Self,
        callback: ParkedMutexGuard_ctor_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_aea10(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_ddb53(
        this: *mut Self,
        callback: ParkedMutexGuardIf_ctor_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_2ae06(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_0cdff(
        this: *mut Self,
        callback: ParkingSemaphore_ParkedWait_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_a9d9f(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_7e685(
        this: *mut Self,
        callback: IsolateSafepoint_LockMutex_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_88047(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_cb762(
        this: *mut Self,
        callback: GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_56ac9(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_645a0(
        this: *mut Self,
        callback: __RT_impl_Runtime_WaitUntilBlocked_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_551d9(
            this,
            internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0 { this_: this, callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3 {
    pub this_: *mut LocalHeap,
    pub callback: ParkedMutexGuardIf_ctor_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785 {
    pub this_: *mut LocalHeap,
    pub callback: ParkingThread_ParkedJoin_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0 {
    pub this_: *mut LocalHeap,
    pub callback: __RT_impl_Runtime_WaitUntilBlocked_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce {
    pub this_: *mut LocalHeap,
    pub callback: ParkedMutexGuard_ctor_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00 {
    pub this_: *mut LocalHeap,
    pub callback: CollectionBarrier_AwaitCollectionBackground_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d {
    pub this_: *mut LocalHeap,
    pub callback: GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61 {
    pub this_: *mut LocalHeap,
    pub callback: IsolateSafepoint_LockMutex_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f {
    pub this_: *mut LocalHeap,
    pub callback: ParkingSemaphore_ParkedWait_Lambda,
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_154b3((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_77fea((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ddb3e((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_f33a8((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_37518((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_ac41e((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_50555((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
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
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_71b94 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_8dac9(
        this: *mut Self,
        callback: Isolate_Deinit_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_3c1bf(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b83ff { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_6c0a7(
        this: *mut Self,
        callback: MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_2e86b(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_62028 { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_949ea(
        this: *mut Self,
        callback: Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_f2582(
            Heap::stack(Self::heap(this)),
            internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4f1fe { this_: this, callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4f1fe {
    pub this_: *mut LocalHeap,
    pub callback: Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_62028 {
    pub this_: *mut LocalHeap,
    pub callback: MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_71b94 {
    pub this_: *mut LocalHeap,
    pub callback: OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b83ff {
    pub this_: *mut LocalHeap,
    pub callback: Isolate_Deinit_Lambda,
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_71b94 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_de382((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_b83ff {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_a3349((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_62028 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_54499((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4f1fe {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_c130c((*this).this_, (*this).callback);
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
            internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_6d262 { this_: this, callback },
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
            internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_d58a4 { this_: this, callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_6d262 {
    pub this_: *mut LocalHeap,
    pub callback: InterpreterCompilationJob_ExecuteJobImpl_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_d58a4 {
    pub this_: *mut LocalHeap,
    pub callback: Parser_ParseOnBackground_Lambda,
}

impl internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_6d262 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_92a77((*this).this_, (*this).callback);
    }
}

impl internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_d58a4 {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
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
    // static
    pub unsafe fn SetCurrent(local_heap: *mut Self) { *g_current_local_heap_.p() = local_heap; }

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
        (*this).handles_ = unique_ptr_LocalHandles::new_default_delete_LocalHandles_0(p_1);
        (*this).persistent_handles_ = unique_ptr_PersistentHandles::new(&raw mut persistent_handles);
        (*this).marking_barrier_ = unique_ptr_MarkingBarrier::new_default_delete_MarkingBarrier_0();
        (*this).boostable_priority_ = unique_ptr_ScopedBoostablePriority::new_c1b2();
        (*this).gc_epilogue_callbacks_ = GCCallbacksInSafepoint::new();
        SmallVector_GCRootsProvider_ptr_4::ctor(&raw mut (*this).roots_providers_);
        HeapAllocator::ctor(&raw mut (*this).heap_allocator_, this);
        (*this).saved_marking_barrier_ = std::ptr::null_mut::<MarkingBarrier>();
        Stack::ctor(&raw mut (*this).stack_);
        (*this).stack_start_scope_ = optional_StackStartScope::new();
        if !Self::is_main_thread(this) {
            HeapAllocator::Setup(&raw mut (*this).heap_allocator_);
            Self::SetUpMarkingBarrier(this);
            let this_2 = V8::GetCurrentPlatform();
            unique_ptr_ScopedBoostablePriority::op_assign(
                &raw mut (*this).boostable_priority_,
                &mut rt::scoped(Platform::CreateBoostablePriorityScope(this_2)).0,
            );
        }
        IsolateSafepoint::AddLocalHeap_Lambda(
            Heap::safepoint((*this).heap_),
            this,
            LocalHeap_ctor_Lambda { this_: this },
        );
        if (*this).persistent_handles_.to_bool() {}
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
                optional_StackStartScope::emplace_StackSlot_ref_0(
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
        optional_StackStartScope::dtor(&raw mut (*this).stack_start_scope_);
        Stack::dtor(&raw mut (*this).stack_);
        HeapAllocator::dtor(&raw mut (*this).heap_allocator_);
        SmallVector_GCRootsProvider_ptr_4::dtor(&raw mut (*this).roots_providers_);
        GCCallbacksInSafepoint::dtor(&raw mut (*this).gc_epilogue_callbacks_);
        unique_ptr_ScopedBoostablePriority::dtor(&raw mut (*this).boostable_priority_);
        unique_ptr_MarkingBarrier::dtor(&raw mut (*this).marking_barrier_);
        unique_ptr_PersistentHandles::dtor(&raw mut (*this).persistent_handles_);
        unique_ptr_LocalHandles::dtor(&raw mut (*this).handles_);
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
            let overwritten = WriteBarrier::SetForThread((*(*this).this_).saved_marking_barrier_);
        }
    }
}

impl LocalHeap {
    pub unsafe fn SetUpMainThreadForTesting(this: *mut Self) {
        Self::Unpark(this);
        HeapAllocator::Setup(&raw mut (*this).heap_allocator_);
        Self::SetUpMarkingBarrier(this);
        Self::SetUpSharedMarking(this);
    }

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
        unique_ptr_MarkingBarrier::op_assign(
            &raw mut (*this).marking_barrier_,
            &mut rt::scoped(make_unique_MarkingBarrier_LocalHeap_ptr_0(this)).0,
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
            unique_ptr_PersistentHandles::op_assign(
                &raw mut (*this).persistent_handles_,
                &mut rt::scoped(Isolate::NewPersistentHandles(Heap::isolate((*this).heap_))).0,
            );
        }
    }

    pub unsafe fn AttachPersistentHandles(this: *mut Self, mut persistent_handles: unique_ptr_PersistentHandles) {
        let _persistent_handles = rt::guard(&raw mut persistent_handles);
        unique_ptr_PersistentHandles::op_assign(&raw mut (*this).persistent_handles_, &raw mut persistent_handles);
    }

    pub unsafe fn DetachPersistentHandles(this: *mut Self) -> unique_ptr_PersistentHandles {
        if (*this).persistent_handles_.to_bool() {}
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
        let mut scope_id: GCTracer_Scope_ScopeId = 0;
        let mut thread_kind: ThreadKind = 0;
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
        let mut scope_id: GCTracer_Scope_ScopeId = 0;
        let mut thread_kind: ThreadKind = 0;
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
        let mut ignore_gc_requests = optional_IgnoreLocalGCRequests::new();
        let _ignore_gc_requests = rt::guard(&raw mut ignore_gc_requests);
        if LocalHeap::is_main_thread((*this).this_) {
            optional_IgnoreLocalGCRequests::emplace_Heap_ptr_0(
                &raw mut ignore_gc_requests,
                &mut LocalHeap::heap((*this).this_),
            );
        }
        LocalHeap::Unpark((*this).this_);
    }
}

impl LocalHeap {
    pub unsafe fn FreeLinearAllocationAreas(this: *mut Self) {
        HeapAllocator::FreeLinearAllocationAreas(&raw mut (*this).heap_allocator_);
    }

    pub unsafe fn MakeLinearAllocationAreasIterable(this: *mut Self) {
        HeapAllocator::MakeLinearAllocationAreasIterable(&raw mut (*this).heap_allocator_);
    }

    pub unsafe fn MarkLinearAllocationAreasBlack(this: *mut Self) {
        HeapAllocator::MarkLinearAllocationAreasBlack(&raw mut (*this).heap_allocator_);
    }

    pub unsafe fn MarkSharedLinearAllocationAreasBlack(this: *mut Self) {
        if !HeapAllocator::shared_space_allocator(&raw mut (*this).heap_allocator_).is_null() {
            MainAllocator::MarkLinearAllocationAreaBlack(HeapAllocator::shared_space_allocator(
                &raw mut (*this).heap_allocator_,
            ));
        }
    }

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
        clear_recorded_slots: ClearRecordedSlots,
    ) {
        Heap::NotifyObjectSizeChange(Self::heap(this), object, old_size, new_size, clear_recorded_slots);
    }
}

// LocalHeap is used by the GC to track all threads with heap access in order to
// stop them before performing a collection. LocalHeaps can be either Parked or
// Running and are in Parked mode when initialized.
//   Running: Thread is allowed to access the heap but needs to give the GC the
//            chance to run regularly by manually invoking Safepoint(). The
//            thread can be parked using ParkedScope.
//   Parked:  Heap access is not allowed, so the GC will not stop this thread
//            for a collection. Useful when threads do not need heap access for
//            some time or for blocking operations like locking a mutex.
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
    // Stack information for the thread using this local heap.
    pub stack_: Stack,
    pub stack_start_scope_: optional_StackStartScope,
}

impl rt::Destroy for LocalHeap {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalHeap) { LocalHeap::dtor(this) }
}

impl LocalHeap {
    // Frequently invoked by local thread to check whether safepoint was requested
    // from the main thread.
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
    pub unsafe fn NewPersistentHandle_AllocationSite(
        this: *mut Self,
        object: Tagged_AllocationSite,
    ) -> Handle_AllocationSite {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_AllocationSite((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_ArrayBoilerplateDescription(
        this: *mut Self,
        object: Tagged_ArrayBoilerplateDescription,
    ) -> Handle_ArrayBoilerplateDescription {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_ArrayBoilerplateDescription((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_BytecodeArray(
        this: *mut Self,
        object: Tagged_BytecodeArray,
    ) -> Handle_BytecodeArray {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_BytecodeArray((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Cell(this: *mut Self, object: Tagged_Cell) -> Handle_Cell {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Cell((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_ClosureFeedbackCellArray(
        this: *mut Self,
        object: Tagged_ClosureFeedbackCellArray,
    ) -> Handle_ClosureFeedbackCellArray {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_ClosureFeedbackCellArray((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Code(this: *mut Self, object: Tagged_Code) -> Handle_Code {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Code((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Context(this: *mut Self, object: Tagged_Context) -> Handle_Context {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Context((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_CoverageInfo(
        this: *mut Self,
        object: Tagged_CoverageInfo,
    ) -> Handle_CoverageInfo {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_CoverageInfo((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_DeoptimizationData(
        this: *mut Self,
        object: Tagged_DeoptimizationData,
    ) -> Handle_DeoptimizationData {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_DeoptimizationData((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_DescriptorArray(
        this: *mut Self,
        object: Tagged_DescriptorArray,
    ) -> Handle_DescriptorArray {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_DescriptorArray((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_FeedbackCell(
        this: *mut Self,
        object: Tagged_FeedbackCell,
    ) -> Handle_FeedbackCell {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_FeedbackCell((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_FieldType(this: *mut Self, object: Tagged_FieldType) -> Handle_FieldType {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_FieldType((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_FixedArray(this: *mut Self, object: Tagged_FixedArray) -> Handle_FixedArray {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_FixedArray((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_FixedArrayBase(
        this: *mut Self,
        object: Tagged_FixedArrayBase,
    ) -> Handle_FixedArrayBase {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_FixedArrayBase((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_FunctionTemplateInfo(
        this: *mut Self,
        object: Tagged_FunctionTemplateInfo,
    ) -> Handle_FunctionTemplateInfo {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_FunctionTemplateInfo((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_HeapNumber(this: *mut Self, object: Tagged_HeapNumber) -> Handle_HeapNumber {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_HeapNumber_Tagged_HeapNumber((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_HeapObject(this: *mut Self, object: Tagged_HeapObject) -> Handle_HeapObject {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_HeapObject((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_InternalizedString(
        this: *mut Self,
        object: Tagged_InternalizedString,
    ) -> Handle_InternalizedString {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_InternalizedString((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSArray(this: *mut Self, object: Tagged_JSArray) -> Handle_JSArray {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSArray_Tagged_JSArray((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSFunction(this: *mut Self, object: Tagged_JSFunction) -> Handle_JSFunction {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSFunction((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSGlobalObject(
        this: *mut Self,
        object: Tagged_JSGlobalObject,
    ) -> Handle_JSGlobalObject {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSGlobalObject((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSGlobalProxy(
        this: *mut Self,
        object: Tagged_JSGlobalProxy,
    ) -> Handle_JSGlobalProxy {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSGlobalProxy((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSModuleNamespace(
        this: *mut Self,
        object: Tagged_JSModuleNamespace,
    ) -> Handle_JSModuleNamespace {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSModuleNamespace((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSObject(this: *mut Self, object: Tagged_JSObject) -> Handle_JSObject {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSObject_Tagged_JSObject((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Map(this: *mut Self, object: Tagged_Map) -> Handle_Map {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Map_Tagged_Map((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Name(this: *mut Self, object: Tagged_Name) -> Handle_Name {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Name((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_NativeContext(
        this: *mut Self,
        object: Tagged_NativeContext,
    ) -> Handle_NativeContext {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_NativeContext_Tagged_NativeContext((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Object(this: *mut Self, object: Tagged_Object) -> Handle_Object {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Object((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_ObjectBoilerplateDescription(
        this: *mut Self,
        object: Tagged_ObjectBoilerplateDescription,
    ) -> Handle_ObjectBoilerplateDescription {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_ObjectBoilerplateDescription((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_PropertyCell(
        this: *mut Self,
        object: Tagged_PropertyCell,
    ) -> Handle_PropertyCell {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_PropertyCell((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_PrototypeInfo(
        this: *mut Self,
        object: Tagged_PrototypeInfo,
    ) -> Handle_PrototypeInfo {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_PrototypeInfo((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_RegExpBoilerplateDescription(
        this: *mut Self,
        object: Tagged_RegExpBoilerplateDescription,
    ) -> Handle_RegExpBoilerplateDescription {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_RegExpBoilerplateDescription((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_ScopeInfo(this: *mut Self, object: Tagged_ScopeInfo) -> Handle_ScopeInfo {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_ScopeInfo((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Script(this: *mut Self, object: Tagged_Script) -> Handle_Script {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Script((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_ScriptContextTable(
        this: *mut Self,
        object: Tagged_ScriptContextTable,
    ) -> Handle_ScriptContextTable {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_ScriptContextTable_Tagged_ScriptContextTable(
            (*this).persistent_handles_.op_arrow(),
            object,
        )
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_SeqOneByteString(
        this: *mut Self,
        object: Tagged_SeqOneByteString,
    ) -> Handle_SeqOneByteString {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_SeqOneByteString((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_SeqTwoByteString(
        this: *mut Self,
        object: Tagged_SeqTwoByteString,
    ) -> Handle_SeqTwoByteString {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_SeqTwoByteString((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_SharedFunctionInfo(
        this: *mut Self,
        object: Tagged_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_SharedFunctionInfo_Tagged_SharedFunctionInfo(
            (*this).persistent_handles_.op_arrow(),
            object,
        )
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Smi(this: *mut Self, object: Tagged_Smi) -> Handle_Smi {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Smi((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_String_(this: *mut Self, object: Tagged_String_) -> Handle_String_ {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_String__Tagged_String_((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_TemplateObjectDescription(
        this: *mut Self,
        object: Tagged_TemplateObjectDescription,
    ) -> Handle_TemplateObjectDescription {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_TemplateObjectDescription((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_TrustedByteArray(
        this: *mut Self,
        object: Tagged_TrustedByteArray,
    ) -> Handle_TrustedByteArray {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_TrustedByteArray((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_TrustedObject(
        this: *mut Self,
        object: Tagged_TrustedObject,
    ) -> Handle_TrustedObject {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_TrustedObject((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSCallable(this: *mut Self, object: Tagged_JSCallable) -> Handle_JSCallable {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSCallable((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_d98e(this: *mut Self, object: Tagged_5e7b) -> Handle_c4ac {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_2e84((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSPrototype(this: *mut Self, object: Tagged_JSPrototype) -> Handle_JSPrototype {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSPrototype((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Union_Smi_AllocationSite(
        this: *mut Self,
        object: Tagged_Union_Smi_AllocationSite,
    ) -> Handle_Union_Smi_AllocationSite {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Union_Smi_AllocationSite((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_2ab0(this: *mut Self, object: Tagged_accb) -> Handle_9ed8 {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_52dd((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_JSAny(this: *mut Self, object: Tagged_JSAny) -> Handle_JSAny {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_JSAny((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Number(this: *mut Self, object: Tagged_Number) -> Handle_Number {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Number((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_a28c(this: *mut Self, object: Tagged_b0e7) -> Handle_5bfd {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_4277((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_bc84(this: *mut Self, object: Tagged_1f9b) -> Handle_4efa {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_9fd5((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Union_TheHole_JSObject(
        this: *mut Self,
        object: Tagged_Union_TheHole_JSObject,
    ) -> Handle_Union_TheHole_JSObject {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_Union_TheHole_JSObject((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_d35c(this: *mut Self, object: Tagged_69f1) -> Handle_dedd {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_9e85((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_af93(this: *mut Self, object: Tagged_8a87) -> Handle_7884 {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_b9ef((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_WasmInternalFunction(
        this: *mut Self,
        object: Tagged_WasmInternalFunction,
    ) -> Handle_WasmInternalFunction {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_WasmInternalFunction((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_WasmTrustedInstanceData(
        this: *mut Self,
        object: Tagged_WasmTrustedInstanceData,
    ) -> Handle_WasmTrustedInstanceData {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_WasmTrustedInstanceData((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_WeakHomomorphicFixedArray(
        this: *mut Self,
        object: Tagged_WeakHomomorphicFixedArray,
    ) -> Handle_WeakHomomorphicFixedArray {
        if !(*this).persistent_handles_.to_bool() {
            Self::EnsurePersistentHandles(this);
        }
        PersistentHandles::NewHandle_WeakHomomorphicFixedArray((*this).persistent_handles_.op_arrow(), object)
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Code_DirectHandle(this: *mut Self, object: DirectHandle_Code) -> Handle_Code {
        Self::NewPersistentHandle_Code(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Code_Handle(this: *mut Self, object: Handle_Code) -> Handle_Code {
        Self::NewPersistentHandle_Code(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_CoverageInfo_DirectHandle(
        this: *mut Self,
        object: DirectHandle_CoverageInfo,
    ) -> Handle_CoverageInfo {
        Self::NewPersistentHandle_CoverageInfo(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_DeoptimizationData_Handle(
        this: *mut Self,
        object: Handle_DeoptimizationData,
    ) -> Handle_DeoptimizationData {
        Self::NewPersistentHandle_DeoptimizationData(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Script_DirectHandle(
        this: *mut Self,
        object: DirectHandle_Script,
    ) -> Handle_Script {
        Self::NewPersistentHandle_Script(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_Script_Handle(this: *mut Self, object: Handle_Script) -> Handle_Script {
        Self::NewPersistentHandle_Script(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_SharedFunctionInfo_DirectHandle(
        this: *mut Self,
        object: DirectHandle_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        Self::NewPersistentHandle_SharedFunctionInfo(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_SharedFunctionInfo_Handle(
        this: *mut Self,
        object: Handle_SharedFunctionInfo,
    ) -> Handle_SharedFunctionInfo {
        Self::NewPersistentHandle_SharedFunctionInfo(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentHandle_String__Handle(this: *mut Self, object: Handle_String_) -> Handle_String_ {
        Self::NewPersistentHandle_String_(this, object.op_deref())
    }

    #[inline]
    pub unsafe fn NewPersistentMaybeHandle_Code_MaybeHandle(
        this: *mut Self,
        maybe_handle: MaybeHandle_Code,
    ) -> MaybeHandle_Code {
        let mut handle = DirectHandle_Code::new();
        if maybe_handle.ToHandle_Code_DirectHandle_Code_ptr(&raw mut handle) {
            return MaybeHandle_Code::new_Code(Self::NewPersistentHandle_Code_DirectHandle(this, handle));
        }
        MaybeHandle_Code::new_NullMaybeHandleType(kNullMaybeHandle)
    }

    #[inline]
    pub unsafe fn NewPersistentMaybeHandle_CoverageInfo_MaybeHandle(
        this: *mut Self,
        maybe_handle: MaybeHandle_CoverageInfo,
    ) -> MaybeHandle_CoverageInfo {
        let mut handle = DirectHandle_CoverageInfo::new();
        if maybe_handle.ToHandle_CoverageInfo(&raw mut handle) {
            return MaybeHandle_CoverageInfo::new_CoverageInfo(Self::NewPersistentHandle_CoverageInfo_DirectHandle(
                this, handle,
            ));
        }
        MaybeHandle_CoverageInfo::new_NullMaybeHandleType(kNullMaybeHandle)
    }

    #[inline]
    pub unsafe fn NewPersistentMaybeHandle_3424(
        this: *mut Self,
        maybe_handle: MaybeDirectHandle_SharedFunctionInfo,
    ) -> MaybeHandle_SharedFunctionInfo {
        let mut handle = DirectHandle_SharedFunctionInfo::new();
        if maybe_handle.ToHandle_SharedFunctionInfo(&raw mut handle) {
            return MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                Self::NewPersistentHandle_SharedFunctionInfo_DirectHandle(this, handle),
            );
        }
        MaybeHandle_SharedFunctionInfo::new_NullMaybeHandleType(kNullMaybeHandle)
    }

    #[inline]
    pub unsafe fn NewPersistentMaybeHandle_SharedFunctionInfo_MaybeHandle(
        this: *mut Self,
        maybe_handle: MaybeHandle_SharedFunctionInfo,
    ) -> MaybeHandle_SharedFunctionInfo {
        let mut handle = DirectHandle_SharedFunctionInfo::new();
        if maybe_handle.ToHandle_SharedFunctionInfo_DirectHandle_SharedFunctionInfo_ptr(&raw mut handle) {
            return MaybeHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                Self::NewPersistentHandle_SharedFunctionInfo_DirectHandle(this, handle),
            );
        }
        MaybeHandle_SharedFunctionInfo::new_NullMaybeHandleType(kNullMaybeHandle)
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

    #[inline(always)]
    pub unsafe fn TryGetCurrent() -> *mut Self { *g_current_local_heap_.p() }

    // Fetches a pointer to the current LocalHeap from the TLS variable. DHECKs
    // that LocalHeap is non-null.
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
    pub unsafe fn Parked() -> Self { Self::new(BitField_bool_0_1_u8::kMask) }

    #[inline]
    pub unsafe fn Running() -> Self { Self::new(0) }

    #[inline]
    pub unsafe fn IsRunning(self) -> bool { !BitField_bool_0_1_u8::decode(self.raw_state_) }

    #[inline]
    pub unsafe fn SetRunning(self) -> Self { Self::new(self.raw_state_ & !BitField_bool_0_1_u8::kMask) }

    #[inline]
    pub unsafe fn IsParked(self) -> bool { BitField_bool_0_1_u8::decode(self.raw_state_) }

    #[inline]
    pub unsafe fn SetParked(self) -> Self { Self::new(BitField_bool_0_1_u8::kMask | self.raw_state_) }

    #[inline]
    pub unsafe fn IsSafepointRequested(self) -> bool { BitField_bool_1_1_u8::decode(self.raw_state_) }

    #[inline]
    pub unsafe fn IsCollectionRequested(self) -> bool { BitField_bool_2_1_u8::decode(self.raw_state_) }

    #[inline]
    pub unsafe fn IsRunningWithSlowPathFlag(self) -> bool {
        self.IsRunning()
            && (self.raw_state_ as i32 & (BitField_bool_1_1_u8::kMask as i32 | BitField_bool_2_1_u8::kMask as i32)) != 0
    }

    #[inline]
    pub unsafe fn new(value: u8) -> Self { Self { raw_state_: value } }

    #[inline]
    pub unsafe fn raw(self) -> u8 { self.raw_state_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_AtomicThreadState {
    pub raw_state_: atomic_u8,
}

impl LocalHeap_AtomicThreadState {
    #[inline]
    pub unsafe fn new(state: LocalHeap_ThreadState) -> Self { Self { raw_state_: atomic_u8::new_u8(state.raw()) } }

    #[inline]
    pub unsafe fn CompareExchangeStrong(
        this: *mut Self,
        expected: *mut LocalHeap_ThreadState,
        updated: LocalHeap_ThreadState,
    ) -> bool {
        __atomic_base_u8_0::compare_exchange_strong(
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
        __atomic_base_u8_0::compare_exchange_weak(
            &raw mut (*this).raw_state_.base.base,
            &raw mut (*expected).raw_state_,
            updated.raw(),
            memory_order_seq_cst,
        )
    }

    #[inline]
    pub unsafe fn SetParked(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__atomic_base_u8_1::fetch_or(
            &raw mut (*this).raw_state_.base,
            BitField_bool_0_1_u8::kMask,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn SetSafepointRequested(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__atomic_base_u8_1::fetch_or(
            &raw mut (*this).raw_state_.base,
            BitField_bool_1_1_u8::kMask,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn ClearSafepointRequested(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__atomic_base_u8_1::fetch_and(
            &raw mut (*this).raw_state_.base,
            !BitField_bool_1_1_u8::kMask,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn SetCollectionRequested(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__atomic_base_u8_1::fetch_or(
            &raw mut (*this).raw_state_.base,
            BitField_bool_2_1_u8::kMask,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn ClearCollectionRequested(this: *mut Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__atomic_base_u8_1::fetch_and(
            &raw mut (*this).raw_state_.base,
            !BitField_bool_2_1_u8::kMask,
            memory_order_seq_cst,
        ))
    }

    #[inline]
    pub unsafe fn load_relaxed(this: *const Self) -> LocalHeap_ThreadState {
        LocalHeap_ThreadState::new(__atomic_base_u8_0::load(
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
