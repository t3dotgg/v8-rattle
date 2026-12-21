// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-inl.h, src/execution/isolate.cc, src/execution/isolate.h

use crate::builtin::__va_list_tag;
use crate::builtin_definitions::builtin;
use crate::imports::{
    construct_3, fopen, fputs, get_name, stderr, stdout, strcmp, v8_default_embedded_blob_code_,
    v8_default_embedded_blob_code_size_, v8_default_embedded_blob_data_, v8_default_embedded_blob_data_size_,
};
use crate::include::{v8_data, v8_isolate, v8_local_handle, v8_object};
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{AccessType, CrashKeySize, ModuleImportPhase, OOMDetails, WasmAsyncSuccess};
use crate::include::v8_context::BackupIncumbentScope;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_debug::{ScriptIdAndContext, StackTrace, StackTraceOptions, StackTraceScriptData};
use crate::include::v8_exception::{ExceptionContext, ExceptionPropagationMessage, TryCatch};
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_inspector::V8Inspector;
use crate::include::v8_internal::{
    HEAP_OBJECT_TAG, HandleScopeData, Internals, KB, MB, NULL_ADDRESS, PTR_COMPR_CAGE_RESERVATION_SIZE,
};
use crate::include::v8_isolate::{IsolatePriority, SuppressMicrotaskExecutionScope, UseCounterFeature};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, NewWithZone, just, nothing};
use crate::include::v8_message::Message;
use crate::include::v8_metrics::{LongTaskStats, RecorderContextId};
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_platform::{Allocator, PageAllocator, TaskRunner};
use crate::include::v8_profiler::HeapProfiler;
use crate::include::v8_promise::{
    Promise, PromiseHookType, PromiseRejectEvent, PromiseRejectMessage, PromiseResolver, PromiseState,
};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{MemoryRange, StateTag};
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::WeakCallbackType;
use crate::lib::unordered_map;
use crate::lib::algorithm::copy;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, AtomicCoverageMode, AtomicIsolatePriority, AtomicPtr, MEMORY_ORDER_ACQUIRE,
    MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::fstream::ofstream;
use crate::lib::functional::{__hash_impl, __policy_storage, function};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec_plain, hex_plain, ios_base};
use crate::lib::iterator::{__wrap_iter, back_inserter, ne, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::map::{MapUsizePairString, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, eq_value_ptrrtcvoid, shared_ptr, unique_ptr};
use crate::lib::optional::{OptionalRecursiveMutexGuard, optional_2};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::queue::QueueFn;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_103_VALUE, SOURCE_LOCATION_IMPL_692_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::{eq, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::tree::TreeNodeUsizePairString;
use crate::lib::tuple::{IGNORE_STATIC, forward_as_tuple_with_2_args_2, forward_as_tuple_with_arg};
use crate::lib::unordered_map::{UnorderedMapContext, UnorderedMapPerIsolateThreadData};
use crate::lib::unordered_set::UnorderedSetI32Ptr;
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, exchange_2, make_pair};
use crate::lib::vector::{
    VectorHeapObjectHandle, VectorMicrotaskQueue, VectorSharedFunctionInfoHandle, VectorStackMemory, vector,
};
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{PerIsolateCompilerCache, UnicodeCache};
use crate::src::api::api::{Utils, to_api_handle, to_c_data_api_access_check_callback_tag};
use crate::src::api::api_arguments::{FunctionCallbackArguments, PropertyCallbackArguments};
use crate::src::ast::ast_value_factory::AstStringConstants;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BitField};
use crate::src::base::build_config::MINIMUM_OS_PAGE_SIZE;
use crate::src::base::flags::FlagsIsolateExecutionModeFlag;
use crate::src::base::hashing::{hash_combine, hash_combine_usize_2, hash_combine_with_2_args};
use crate::src::base::iterator::reversed;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{
    check, check_eq, check_eq_4, check_eq_5, check_ge, check_implies, check_ne, check_not_null, check_with_msg,
    cmp_eq_impl_6, cmp_lt_impl, fatal, fatal_no_security_impact, unreachable, v8_fatal,
};
use crate::src::base::macros::{arraysize, is_aligned};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_u32;
use crate::src::base::platform::platform;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::memory::{aligned_alloc, aligned_free};
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::platform::platform::{OS, PreventNonDefaultParameters, default_current_frame_address};
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{AllowAllocation, JSDispatchHandle};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{Vector, vector_of_initializer_list, vector_of_with_size};
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::bigint::bigint::{Platform, Processor};
use crate::src::builtins::builtins;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_effects_analyzer::BuiltinsEffectsAnalyzer;
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::codegen::x64::constants_x64::MAX_PC_RELATIVE_CODE_RANGE_IN_MB;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, BlockingBehavior, GarbageCollectionReason, ISOLATE_DATA_ALIGNMENT,
    IsolateExecutionModeFlag, MinimumCapacity, NULL_JS_DISPATCH_HANDLE, NewJSObjectType, PLATFORM_REQUIRES_CODE_RANGE,
    PtrComprCageBase, RELAXED_LOAD, SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD, SYSTEM_POINTER_SIZE, ShouldThrow,
    StoreOrigin, TAGGED_SIZE, ThreadKind, is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, PtrComprCageAccessScope, V8HeapCompressionScheme};
use crate::src::compiler::node_observer::NodeObserver;
use crate::src::compiler::turboshaft::wasm_revec_phase::WasmRevecVerifier;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::flags::bitand_isolate_execution_mode_flag_2;
use crate::src::copies::base::logging::cmp_ne_impl_u32;
use crate::src::copies::lib::algorithm::{merge, remove_if_compact_microtask_queues_closure};
use crate::src::copies::lib::memory::{
    make_shared_counters, make_shared_recorder, make_unique_lazy_compile_dispatcher, make_unique_persistent_handles,
    make_unique_string_forwarding_table, make_unique_string_table,
};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::date::date::DateCache;
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_interface::AsyncEventDelegate;
use crate::src::debug::interface_types::{ConsoleDelegate, CoverageMode, DebugAsyncActionType};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::materialized_object_store::MaterializedObjectStore;
use crate::src::diagnostics::basic_block_profiler::BasicBlockProfiler;
use crate::src::diagnostics::code_tracer::CodeTracer;
use crate::src::diagnostics::compilation_statistics::{
    AsPrintableStatistics, CompilationStatistics, print_as_printable_statistics,
};
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::frame_constants::{CommonFrameConstants, ExitFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::{
    ApiCallbackExitFrame, ApiNamedAccessorExitFrame, BaselineFrame, BuiltinFrame, BuiltinFrameSummary, CommonFrame,
    DebuggableStackFrameIterator, FrameSummaries, FrameSummary, InnerPointerToCodeCache, InterpretedFrame,
    JavaScriptBuiltinContinuationWithCatchFrame, JavaScriptFrame, JavaScriptFrameSummary, JavaScriptStackFrameIterator,
    OptimizedJSFrame, StackFrame, StackFrameIterator, StackFramePrintMode, StackHandlerConstants, StubFrame,
    UnoptimizedJSFrame, WasmFrame, WasmFrameSummary, WasmInlinedFrameSummary,
};
use crate::src::execution::futex_emulation::{FutexEmulation, FutexWaitListNode};
use crate::src::execution::isolate_data::{IsolateData, JSBuiltinDispatchHandleRoot, JSBuiltinDispatchHandleRootIdx};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::{
    ErrorUtils, FrameSkipMode, MessageFormatter, MessageHandler, MessageLocation, StackTraceCollection,
};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::simulator::SimulatorStack;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::tiering_manager::TieringManager;
use crate::src::execution::v8threads::{ThreadManager, ThreadState, ThreadVisitor};
use crate::src::execution::vm_state::{ExternalCallbackScope, VMState};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::{EternalHandles, GlobalHandles};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleCode, DirectHandleFunctionTemplateInfo, DirectHandleSharedFunctionInfo,
    DirectHandleSmiJSFunction, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesList};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::{
    AlwaysAllocateScope, Heap, HeapObjectIterator, HeapObjectsFiltering, HeapState, IgnoreLocalGCRequests,
    LeaveHeapState,
};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::heap::safepoint::GlobalSafepoint;
use crate::src::ic::stub_cache::StubCache;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::interpreter::Interpreter;
use crate::src::logging::code_events::Logger;
use crate::src::logging::counters::Counters;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::metrics::Recorder;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::numbers::conversions::fast_d2_i_checked;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{heap_object, instance_type};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::AllocationSiteCache;
use crate::src::objects::api_callbacks::AccessCheckInfo;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::call_site_info::{
    CallSiteInfo, CallSiteInfoFields, CallSiteInfoFlag, serialize_call_site_info_should_throw,
};
use crate::src::objects::casting::{
    CastTraitsImpl, cast, is, trusted_cast, try_cast, try_cast_direct_handle, try_cast_direct_handle_union,
    try_cast_tagged_union,
};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKind, code_kind_can_deoptimize};
use crate::src::objects::contexts::{ContextField, NativeContext};
use crate::src::objects::debug_objects::{ErrorStackData, ExecutionMode, StackFrameInfo, StackTraceInfo};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray, WeakArrayList};
use crate::src::objects::function_kind::is_async_function;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase, RegisteredSymbolTable,
    RegisteredSymbolTableShape,
};
use crate::src::objects::heap_object::{
    CastTraitsScript, CastTraitsTuple2, HeapObject, is_async_resume_task, is_error_stack_data,
    is_feedback_vector_heap_object, is_fixed_array, is_function_template_info, is_js_async_function_object,
    is_js_error, is_js_function_heap_object, is_js_generator_object_heap_object, is_js_global_proxy_heap_object,
    is_js_object, is_js_primitive_wrapper_heap_object, is_js_promise, is_js_promise_heap_object, is_js_receiver,
    is_map, is_native_context_heap_object, is_promise_capability_heap_object, is_promise_reaction,
    is_promise_reaction_job_task, is_promise_reaction_job_task_heap_object, is_promise_resolve_thenable_job_task,
    is_promise_resolve_thenable_job_task_heap_object, is_script, is_shared_function_info,
    is_shared_function_info_heap_object, is_string,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::{
    is_access_check_info, is_access_check_info_map, is_accessor_info, is_accessor_info_map, is_accessor_pair,
    is_accessor_pair_map, is_aliased_arguments_entry, is_aliased_arguments_entry_map, is_allocation_site,
    is_allocation_site_map, is_array_boilerplate_description, is_array_boilerplate_description_map, is_array_list,
    is_array_list_map, is_async_generator_request, is_async_generator_request_map, is_async_resume_task_map,
    is_atom_regexp_data, is_atom_regexp_data_map, is_await_context, is_await_context_map, is_bigint,
    is_bigint64_typed_array_constructor, is_bigint64_typed_array_constructor_map, is_bigint_base, is_bigint_base_map,
    is_bigint_map, is_biguint64_typed_array_constructor, is_biguint64_typed_array_constructor_map, is_block_context,
    is_block_context_map, is_break_point, is_break_point_info, is_break_point_info_map, is_break_point_map,
    is_byte_array, is_byte_array_map, is_bytecode_array, is_bytecode_array_map, is_bytecode_wrapper,
    is_bytecode_wrapper_map, is_call_site_info, is_call_site_info_map, is_callable_js_function,
    is_callable_js_function_map, is_callable_task, is_callable_task_map, is_callback_task, is_callback_task_map,
    is_catch_context, is_catch_context_map, is_cell, is_cell_map, is_class_boilerplate, is_class_boilerplate_map,
    is_class_positions, is_class_positions_map, is_closure_feedback_cell_array, is_closure_feedback_cell_array_map,
    is_code, is_code_map, is_code_wrapper, is_code_wrapper_map, is_cons_string, is_cons_string_map, is_context,
    is_context_cell, is_context_cell_map, is_context_map_, is_coverage_info, is_coverage_info_map,
    is_cpp_gc_managed_base, is_cpp_gc_managed_base_map, is_cpp_heap_external_object, is_cpp_heap_external_object_map,
    is_data_handler, is_data_handler_map, is_debug_evaluate_context, is_debug_evaluate_context_map, is_debug_info,
    is_debug_info_map, is_debug_script_scope_info, is_debug_script_scope_info_map, is_descriptor_array,
    is_descriptor_array_map, is_dictionary_template_info, is_dictionary_template_info_map, is_double_string_cache,
    is_double_string_cache_map, is_embedder_data_array, is_embedder_data_array_map, is_enum_cache, is_enum_cache_map,
    is_ephemeron_hash_table, is_ephemeron_hash_table_map, is_error_stack_data_map, is_eval_context,
    is_eval_context_map, is_exposed_trusted_object, is_exposed_trusted_object_map, is_external_string,
    is_external_string_map, is_feedback_cell, is_feedback_cell_map, is_feedback_metadata, is_feedback_metadata_map,
    is_feedback_vector, is_feedback_vector_map, is_filler, is_filler_map, is_fixed_array_base, is_fixed_array_base_map,
    is_fixed_array_exact, is_fixed_array_exact_map, is_fixed_array_map, is_fixed_double_array,
    is_fixed_double_array_map, is_float16_typed_array_constructor, is_float16_typed_array_constructor_map,
    is_float32_typed_array_constructor, is_float32_typed_array_constructor_map, is_float64_typed_array_constructor,
    is_float64_typed_array_constructor_map, is_for_in_enumerator_holder, is_for_in_enumerator_holder_map, is_foreign,
    is_foreign_map, is_free_space, is_free_space_map, is_function_context, is_function_context_map,
    is_function_template_info_map, is_function_template_rare_data, is_function_template_rare_data_map,
    is_global_dictionary, is_global_dictionary_map, is_hash_seed_wrapper, is_hash_seed_wrapper_map, is_hash_table,
    is_hash_table_map, is_heap_number, is_heap_number_map_, is_hole, is_hole_map, is_instruction_stream,
    is_instruction_stream_map, is_int16_typed_array_constructor, is_int16_typed_array_constructor_map,
    is_int32_typed_array_constructor, is_int32_typed_array_constructor_map, is_int8_typed_array_constructor,
    is_int8_typed_array_constructor_map, is_interceptor_info, is_interceptor_info_map, is_internalized_string,
    is_internalized_string_map, is_interpreter_data, is_interpreter_data_map, is_ir_regexp_data, is_ir_regexp_data_map,
    is_js_api_object, is_js_api_object_map, is_js_arguments_object, is_js_arguments_object_map_, is_js_array,
    is_js_array_buffer, is_js_array_buffer_map, is_js_array_buffer_view, is_js_array_buffer_view_map,
    is_js_array_constructor, is_js_array_constructor_map, is_js_array_iterator, is_js_array_iterator_map,
    is_js_array_iterator_prototype, is_js_array_iterator_prototype_map, is_js_array_map_, is_js_async_disposable_stack,
    is_js_async_disposable_stack_map, is_js_async_from_sync_iterator, is_js_async_from_sync_iterator_map,
    is_js_async_function_object_map, is_js_async_generator_object, is_js_async_generator_object_map,
    is_js_bound_function, is_js_bound_function_map, is_js_class_constructor, is_js_class_constructor_map,
    is_js_collator, is_js_collator_map, is_js_collection, is_js_collection_iterator, is_js_collection_iterator_map,
    is_js_collection_map, is_js_context_extension_object, is_js_context_extension_object_map,
    is_js_custom_elements_object, is_js_custom_elements_object_map, is_js_data_view, is_js_data_view_map,
    is_js_data_view_or_rab_gsab_data_view, is_js_data_view_or_rab_gsab_data_view_map, is_js_date, is_js_date_map,
    is_js_date_time_format, is_js_date_time_format_map, is_js_deferred_module_namespace,
    is_js_deferred_module_namespace_map, is_js_detached_typed_array, is_js_detached_typed_array_map,
    is_js_display_names, is_js_display_names_map, is_js_disposable_stack_base, is_js_disposable_stack_base_map,
    is_js_duration_format, is_js_duration_format_map, is_js_error_map_, is_js_external_object,
    is_js_external_object_map, is_js_finalization_registry, is_js_finalization_registry_map, is_js_function,
    is_js_function_map, is_js_function_or_bound_function_or_wrapped_function,
    is_js_function_or_bound_function_or_wrapped_function_map, is_js_function_with_prototype,
    is_js_function_with_prototype_map, is_js_function_without_prototype, is_js_function_without_prototype_map_,
    is_js_generator_object, is_js_generator_object_map, is_js_global_object, is_js_global_object_map_,
    is_js_global_proxy, is_js_global_proxy_map_, is_js_internal_prototype_base, is_js_internal_prototype_base_map,
    is_js_iterator_concat_helper, is_js_iterator_concat_helper_map, is_js_iterator_drop_helper,
    is_js_iterator_drop_helper_map, is_js_iterator_filter_helper, is_js_iterator_filter_helper_map,
    is_js_iterator_flat_map_helper, is_js_iterator_flat_map_helper_map, is_js_iterator_helper,
    is_js_iterator_helper_map, is_js_iterator_helper_simple, is_js_iterator_helper_simple_map,
    is_js_iterator_map_helper, is_js_iterator_map_helper_map, is_js_iterator_prototype, is_js_iterator_prototype_map,
    is_js_iterator_take_helper, is_js_iterator_take_helper_map, is_js_iterator_zip_helper,
    is_js_iterator_zip_helper_map, is_js_iterator_zip_keyed_helper, is_js_iterator_zip_keyed_helper_map,
    is_js_last_dummy_api_object, is_js_last_dummy_api_object_map, is_js_list_format, is_js_list_format_map,
    is_js_locale, is_js_locale_map, is_js_map, is_js_map_iterator, is_js_map_iterator_map,
    is_js_map_iterator_prototype, is_js_map_iterator_prototype_map, is_js_map_key_iterator, is_js_map_key_iterator_map,
    is_js_map_key_value_iterator, is_js_map_key_value_iterator_map, is_js_map_map, is_js_map_value_iterator,
    is_js_map_value_iterator_map, is_js_message_object, is_js_message_object_map, is_js_module_namespace,
    is_js_module_namespace_map_, is_js_number_format, is_js_number_format_map, is_js_object_exact,
    is_js_object_exact_map, is_js_object_map_, is_js_object_prototype, is_js_object_prototype_map,
    is_js_object_with_embedder_slots, is_js_object_with_embedder_slots_map, is_js_plural_rules, is_js_plural_rules_map,
    is_js_primitive_wrapper, is_js_primitive_wrapper_map, is_js_promise_constructor, is_js_promise_constructor_map,
    is_js_promise_map, is_js_promise_prototype, is_js_promise_prototype_map, is_js_proxy, is_js_proxy_map_,
    is_js_rab_gsab_data_view, is_js_rab_gsab_data_view_map, is_js_raw_json, is_js_raw_json_map, is_js_receiver_map_,
    is_js_regexp, is_js_regexp_constructor, is_js_regexp_constructor_map, is_js_regexp_map, is_js_regexp_prototype,
    is_js_regexp_prototype_map, is_js_regexp_string_iterator, is_js_regexp_string_iterator_map,
    is_js_relative_time_format, is_js_relative_time_format_map, is_js_segment_iterator, is_js_segment_iterator_map,
    is_js_segmenter, is_js_segmenter_map, is_js_segments, is_js_segments_map, is_js_set, is_js_set_iterator,
    is_js_set_iterator_map, is_js_set_iterator_prototype, is_js_set_iterator_prototype_map,
    is_js_set_key_value_iterator, is_js_set_key_value_iterator_map, is_js_set_map, is_js_set_prototype,
    is_js_set_prototype_map, is_js_set_value_iterator, is_js_set_value_iterator_map, is_js_shadow_realm,
    is_js_shadow_realm_map, is_js_special_api_object, is_js_special_api_object_map, is_js_special_object,
    is_js_special_object_map, is_js_string_iterator, is_js_string_iterator_map, is_js_string_iterator_prototype,
    is_js_string_iterator_prototype_map, is_js_sync_disposable_stack, is_js_sync_disposable_stack_map,
    is_js_temporal_duration, is_js_temporal_duration_map, is_js_temporal_instant, is_js_temporal_instant_map,
    is_js_temporal_plain_date, is_js_temporal_plain_date_map, is_js_temporal_plain_date_time,
    is_js_temporal_plain_date_time_map, is_js_temporal_plain_month_day, is_js_temporal_plain_month_day_map,
    is_js_temporal_plain_time, is_js_temporal_plain_time_map, is_js_temporal_plain_year_month,
    is_js_temporal_plain_year_month_map, is_js_temporal_zoned_date_time, is_js_temporal_zoned_date_time_map,
    is_js_typed_array, is_js_typed_array_map_, is_js_typed_array_prototype, is_js_typed_array_prototype_map,
    is_js_valid_iterator_wrapper, is_js_valid_iterator_wrapper_map, is_js_weak_collection, is_js_weak_collection_map,
    is_js_weak_map, is_js_weak_map_map, is_js_weak_ref, is_js_weak_ref_map, is_js_weak_set, is_js_weak_set_map,
    is_js_wrapped_function, is_js_wrapped_function_map, is_jsapi_object_with_embedder_slots,
    is_jsapi_object_with_embedder_slots_map, is_jsv8_break_iterator, is_jsv8_break_iterator_map, is_load_handler,
    is_load_handler_map, is_map_map, is_mega_dom_handler, is_mega_dom_handler_map, is_microtask, is_microtask_map,
    is_module, is_module_context, is_module_context_map, is_module_map, is_module_request, is_module_request_map,
    is_name, is_name_dictionary, is_name_dictionary_map, is_name_map, is_name_to_index_hash_table,
    is_name_to_index_hash_table_map, is_native_context, is_native_context_map, is_number_dictionary,
    is_number_dictionary_map, is_object_boilerplate_description, is_object_boilerplate_description_map,
    is_object_template_info, is_object_template_info_map, is_oddball, is_oddball_map,
    is_on_heap_basic_block_profiler_data, is_on_heap_basic_block_profiler_data_map, is_one_byte_string,
    is_one_byte_string_map, is_ordered_hash_map, is_ordered_hash_map_map, is_ordered_hash_set, is_ordered_hash_set_map,
    is_ordered_name_dictionary, is_ordered_name_dictionary_map, is_preparse_data, is_preparse_data_map,
    is_primitive_heap_object, is_primitive_heap_object_map, is_promise_capability, is_promise_capability_map,
    is_promise_fulfill_reaction_job_task, is_promise_fulfill_reaction_job_task_map, is_promise_reaction_job_task_map,
    is_promise_reaction_map, is_promise_reject_reaction_job_task, is_promise_reject_reaction_job_task_map,
    is_promise_resolve_thenable_job_task_map, is_property_array, is_property_array_map, is_property_cell,
    is_property_cell_map, is_property_descriptor_object, is_property_descriptor_object_map, is_protected_fixed_array,
    is_protected_fixed_array_map, is_protected_weak_fixed_array, is_protected_weak_fixed_array_map, is_prototype_info,
    is_prototype_info_map, is_prototype_shared_closure_info, is_prototype_shared_closure_info_map,
    is_regexp_boilerplate_description, is_regexp_boilerplate_description_map, is_regexp_data, is_regexp_data_map,
    is_regexp_data_wrapper, is_regexp_data_wrapper_map, is_regexp_match_info, is_regexp_match_info_map,
    is_registered_symbol_table, is_registered_symbol_table_map, is_scope_info, is_scope_info_map, is_script_context,
    is_script_context_map, is_script_context_table, is_script_context_table_map, is_script_map, is_script_or_module,
    is_script_or_module_map, is_seq_string, is_seq_string_map, is_shared_function_info_map,
    is_shared_function_info_wrapper, is_shared_function_info_wrapper_map, is_shared_string, is_shared_string_map,
    is_simple_name_dictionary, is_simple_name_dictionary_map, is_simple_number_dictionary,
    is_simple_number_dictionary_map, is_sliced_string, is_sliced_string_map, is_sloppy_arguments_elements,
    is_sloppy_arguments_elements_map, is_small_ordered_hash_map, is_small_ordered_hash_map_map,
    is_small_ordered_hash_set, is_small_ordered_hash_set_map, is_small_ordered_hash_table,
    is_small_ordered_hash_table_map, is_small_ordered_name_dictionary, is_small_ordered_name_dictionary_map,
    is_sort_state, is_sort_state_map, is_source_text_module, is_source_text_module_info_entry,
    is_source_text_module_info_entry_map, is_source_text_module_map, is_stack_frame_info, is_stack_frame_info_map,
    is_stack_trace_info, is_stack_trace_info_map, is_store_handler, is_store_handler_map, is_string_map_, is_struct,
    is_struct_map, is_swiss_name_dictionary, is_swiss_name_dictionary_map, is_symbol, is_symbol_map,
    is_synthetic_module, is_synthetic_module_map, is_template_info, is_template_info_map,
    is_template_info_with_properties, is_template_info_with_properties_map, is_template_object_description,
    is_template_object_description_map, is_thin_string, is_thin_string_map, is_transition_array,
    is_transition_array_map, is_trusted_byte_array, is_trusted_byte_array_map, is_trusted_fixed_array,
    is_trusted_fixed_array_base, is_trusted_fixed_array_base_map, is_trusted_fixed_array_map, is_trusted_foreign,
    is_trusted_foreign_map, is_trusted_object, is_trusted_object_map, is_trusted_weak_fixed_array,
    is_trusted_weak_fixed_array_map, is_tuple2, is_tuple2_map, is_turbofan_bitset_type, is_turbofan_bitset_type_map,
    is_turbofan_heap_constant_type, is_turbofan_heap_constant_type_map, is_turbofan_other_number_constant_type,
    is_turbofan_other_number_constant_type_map, is_turbofan_range_type, is_turbofan_range_type_map, is_turbofan_type,
    is_turbofan_type_map, is_turbofan_union_type, is_turbofan_union_type_map, is_turboshaft_float64_range_type,
    is_turboshaft_float64_range_type_map, is_turboshaft_float64_set_type, is_turboshaft_float64_set_type_map,
    is_turboshaft_float64_type, is_turboshaft_float64_type_map, is_turboshaft_type, is_turboshaft_type_map,
    is_turboshaft_word32_range_type, is_turboshaft_word32_range_type_map, is_turboshaft_word32_set_type,
    is_turboshaft_word32_set_type_map, is_turboshaft_word32_type, is_turboshaft_word32_type_map,
    is_turboshaft_word64_range_type, is_turboshaft_word64_range_type_map, is_turboshaft_word64_set_type,
    is_turboshaft_word64_set_type_map, is_turboshaft_word64_type, is_turboshaft_word64_type_map, is_two_byte_string,
    is_two_byte_string_map, is_typed_array_constructor, is_typed_array_constructor_map,
    is_uint16_typed_array_constructor, is_uint16_typed_array_constructor_map, is_uint32_typed_array_constructor,
    is_uint32_typed_array_constructor_map, is_uint8_clamped_typed_array_constructor,
    is_uint8_clamped_typed_array_constructor_map, is_uint8_typed_array_constructor,
    is_uint8_typed_array_constructor_map, is_uncached_external_string, is_uncached_external_string_map,
    is_uncompiled_data, is_uncompiled_data_map, is_uncompiled_data_with_preparse_data,
    is_uncompiled_data_with_preparse_data_and_job, is_uncompiled_data_with_preparse_data_and_job_map,
    is_uncompiled_data_with_preparse_data_map, is_uncompiled_data_without_preparse_data,
    is_uncompiled_data_without_preparse_data_map, is_uncompiled_data_without_preparse_data_with_job,
    is_uncompiled_data_without_preparse_data_with_job_map, is_uninitialized_heap_number,
    is_uninitialized_heap_number_map, is_wasm_array, is_wasm_array_map, is_wasm_capi_function_data,
    is_wasm_capi_function_data_map, is_wasm_continuation_object, is_wasm_continuation_object_map, is_wasm_custom_map,
    is_wasm_custom_map_map_, is_wasm_custom_map_wrapper, is_wasm_custom_map_wrapper_map, is_wasm_dispatch_table,
    is_wasm_dispatch_table_for_imports, is_wasm_dispatch_table_for_imports_map, is_wasm_dispatch_table_map,
    is_wasm_exception_package, is_wasm_exception_package_map, is_wasm_exception_tag, is_wasm_exception_tag_map,
    is_wasm_exported_function_data, is_wasm_exported_function_data_map, is_wasm_fast_api_call_data,
    is_wasm_fast_api_call_data_map, is_wasm_func_ref, is_wasm_func_ref_map, is_wasm_function_data,
    is_wasm_function_data_map, is_wasm_global_object, is_wasm_global_object_map, is_wasm_import_data,
    is_wasm_import_data_map, is_wasm_instance_object, is_wasm_instance_object_map, is_wasm_internal_function,
    is_wasm_internal_function_map, is_wasm_memory_object, is_wasm_memory_object_map, is_wasm_module_object,
    is_wasm_module_object_map, is_wasm_object, is_wasm_object_map_, is_wasm_resume_data, is_wasm_resume_data_map,
    is_wasm_stack_object, is_wasm_stack_object_map, is_wasm_string_view_iter, is_wasm_string_view_iter_map,
    is_wasm_struct, is_wasm_struct_map, is_wasm_suspender_object, is_wasm_suspender_object_map,
    is_wasm_suspending_object, is_wasm_suspending_object_map, is_wasm_table_object, is_wasm_table_object_map,
    is_wasm_tag_object, is_wasm_tag_object_map, is_wasm_trusted_instance_data, is_wasm_trusted_instance_data_map,
    is_wasm_type_info, is_wasm_type_info_map, is_wasm_value_object, is_wasm_value_object_map, is_weak_array_list,
    is_weak_array_list_map, is_weak_cell, is_weak_cell_map, is_weak_fixed_array, is_weak_fixed_array_map,
    is_weak_homomorphic_fixed_array, is_weak_homomorphic_fixed_array_map, is_with_context, is_with_context_map,
};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{
    AsyncGeneratorRequest, JSAsyncFunctionObject, JSAsyncGeneratorObject, JSGeneratorObject,
};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::managed::ManagedPtrDestructor;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::{AsyncResumeTask, AsyncResumeTaskKind, Microtask};
use crate::src::objects::module::Module;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{
    CastTraitsBytecodeArray, CastTraitsCode, CastTraitsJSFunction, CastTraitsJSPromise, Object, Relocatable,
    WriteBarrierMode, is_constructor_heap_object, is_string_set, is_string_wrapper, is_string_wrapper_heap_object,
    print,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    is_null_or_undefined, is_tdz_hole_object, is_the_hole_object, is_the_hole_tagged, is_undefined, is_undefined_object,
};
use crate::src::objects::promise::{
    PromiseCapability, PromiseReaction, PromiseReactionJobTask, PromiseResolveThenableJobTask,
};
use crate::src::objects::property_details::{DONT_ENUM, ENUMERABLE_STRINGS, NONE};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::EqualityType;
use crate::src::objects::string_forwarding_table::StringForwardingTable;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, make_weak};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, Number, Union, UnionJSFunction, UnionJSProxyJSGeneratorObject, UnionStringHole};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::profiler::tracing_cpu_profiler::TracingCpuProfilerImpl;
use crate::src::regexp::regexp_stack::Stack;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, inc};
use crate::src::runtime::runtime::RuntimeState;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableEntry};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTableEntry, ExternalPointerTableSpace,
};
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::sandbox::segmented_table::{SegmentedTable, SegmentedTableBase, UnsealReadOnlySegmentScope};
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::snapshot::embedded::embedded_file_writer_interface::EmbeddedFileWriterInterface;
use crate::src::snapshot::shared_heap_deserializer::SharedHeapDeserializer;
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::startup_deserializer::StartupDeserializer;
use crate::src::strings::string_stream::{FixedStringAllocator, HeapStringAllocator, ObjectPrintMode, StringStream};
use crate::src::tasks::cancelable_task::CancelableTaskManager;
use crate::src::trap_handler::handler_outside::set_landing_pad;
use crate::src::utils::address_map::{AddressToIndexHashMap, HeapObjectToIndexHashMap};
use crate::src::utils::allocation::{Malloced, VirtualMemoryCage};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::{get_current_stack_position, print_isolate, printf, printf_io_file};
use crate::src::wasm::stacks::{StackMemory, StackPool, StackState};
use crate::src::wasm::wasm_code_manager::{WasmCodeKind, WasmCodeLookupCache, WasmCodeRefScope};
use crate::src::wasm::wasm_engine::{WasmEngine, WasmOrphanedGlobalHandle, get_wasm_code_manager, get_wasm_engine};
use crate::src::wasm::wasm_objects::{WasmMemoryObject, WasmSuspenderObject};
use crate::src::zone::accounting_allocator::{AccountingAllocator, TracingAccountingAllocator};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_callbacks::ModifyCodeGenerationFromStringsResult;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::Context;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::String;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_weak_callback_info::WeakCallbackInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::find_wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{function_4, function_5};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::eq_wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts;
#[cfg(feature = "libv8.so")]
use crate::src::objects::contexts::Context;
#[cfg(feature = "libv8.so")]
use crate::src::objects::string::String;
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_unwinder, src::common::assert_scope::AllowExceptions, src::execution::frames::StackFrameIteratorBase,
    src::heap::base_space::BaseSpace, src::heap::heap_layout::HeapLayout,
    src::objects::heap_object::is_context_heap_object, src::objects::oddball_predicates::is_exception_hole_object,
    src::objects::oddball_predicates::is_termination_exception_object,
};

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn default_wasm_async_resolve_promise_callback_plain(
    p0: *mut v8_isolate::Isolate,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) {
    default_wasm_async_resolve_promise_callback(
        Ptr::new(p0),
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        WasmAsyncSuccess::from_raw(p4),
    )
}

macro_rules! return_failure_if_exception {
    ($isolate:expr) => {
        if $isolate.has_exception() {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use return_failure_if_exception;

macro_rules! return_failure_if_exception_detector {
    ($isolate:expr) => {
        if $isolate.has_exception() {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use return_failure_if_exception_detector;

macro_rules! return_exception_if_exception {
    ($isolate:expr) => {
        if $isolate.has_exception() {
            return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use return_exception_if_exception;

// RETURN_RESULT_OR_FAILURE is used in functions with return type Object (such
// as "RUNTIME_FUNCTION(...) {...}" or "BUILTIN(...) {...}" ) to return either
// the contents of a MaybeHandle<X>, or the "exception" sentinel value.
// Example usage:
//
// RUNTIME_FUNCTION(Runtime_Func) {
//  ...
//  RETURN_RESULT_OR_FAILURE(
//      isolate,
//      FunctionWithReturnTypeMaybeHandleX(...));
// }
//
// If inside a function with return type MaybeHandle<X> use RETURN_ON_EXCEPTION
// instead.
// If inside a function with return type Handle<X>, or Maybe<X> use
// RETURN_ON_EXCEPTION_VALUE instead.
macro_rules! return_result_or_failure {
    ($isolate:expr, $call:expr) => {
        let mut result = crate::src::handles::handles::DirectHandle::<
            crate::src::objects::objects::Object,
            crate::src::handles::handles::Handle<crate::src::objects::objects::Object>,
        >::new();
        if !$call.to_direct_handle_ptr(result.p()) {
            // DCHECK(__isolate__->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        // DCHECK(!__isolate__->has_exception());
        return result.deref_object();
    };
    ($isolate:expr, $call:expr, $t:ty) => {
        let mut result = crate::src::handles::handles::Handle_2::<$t>::new();
        if !$call.to(result.p()) {
            // DCHECK(__isolate__->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        // DCHECK(!__isolate__->has_exception());
        return crate::src::objects::tagged::TaggedObject::from_tagged_impl(result.deref().base.base);
    };
}
pub(crate) use return_result_or_failure;

macro_rules! return_result_or_failure_2 {
    ($isolate:expr, $call:expr) => {
        let mut result = <crate::src::handles::handles::DirectHandle<crate::src::objects::string::String>>::new();
        if !$call.to(result.p()) {
            // DCHECK(__isolate__->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        // DCHECK(!__isolate__->has_exception());
        return crate::src::objects::tagged::TaggedObject::from_tagged_impl(result.deref().base.base);
    };
    ($result:ident, $isolate:expr, $call:expr) => {
        let mut $result = crate::src::handles::handles::DirectHandle::<
            crate::src::objects::objects::Object,
            crate::src::handles::handles::Handle<crate::src::objects::objects::Object>,
        >::new();
        if !$call.to_direct_handle_ptr($result.p()) {
            // DCHECK(__isolate__->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        // DCHECK(!__isolate__->has_exception());
        return $result.deref_object();
    };
}
pub(crate) use return_result_or_failure_2;

macro_rules! return_result_or_failure_3 {
    ($isolate:expr, $call:expr) => {
        let mut result = <crate::src::handles::handles::DirectHandle<crate::src::objects::js_objects::JSObject>>::new();
        if !$call.to(result.p()) {
            // DCHECK(__isolate__->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        // DCHECK(!__isolate__->has_exception());
        return crate::src::objects::tagged::TaggedObject::from_tagged_impl(result.deref().base.base);
    };
}
pub(crate) use return_result_or_failure_3;

macro_rules! return_result_or_failure_4 {
    ($isolate:expr, $call:expr) => {
        let mut result = <crate::src::handles::handles::DirectHandle<crate::src::objects::js_array::JSArray>>::new();
        if !$call.to(result.p()) {
            // DCHECK(__isolate__->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        // DCHECK(!__isolate__->has_exception());
        return crate::src::objects::tagged::TaggedObject::from_tagged_impl(result.deref().base.base);
    };
}
pub(crate) use return_result_or_failure_4;

macro_rules! return_result_or_failure_5 {
    ($isolate:expr, $call:expr) => {
        let mut result = crate::src::handles::handles::Handle::<crate::src::objects::objects::Object>::new();
        if !$call.to_2(result.p()) {
            // DCHECK(__isolate__->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        // DCHECK(!__isolate__->has_exception());
        return result.deref_object();
    };
}
pub(crate) use return_result_or_failure_5;

macro_rules! return_result_or_failure_6 {
    ($isolate:expr, $call:expr) => {
        let mut result = <crate::src::handles::handles::DirectHandle<crate::src::objects::bigint::BigInt>>::new();
        if !$call.to(result.p()) {
            // DCHECK(__isolate__->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        // DCHECK(!__isolate__->has_exception());
        return crate::src::objects::tagged::TaggedObject::from_tagged_impl(result.deref().base.base);
    };
}
pub(crate) use return_result_or_failure_6;

macro_rules! assign_return_failure_on_exception {
    ($isolate:expr, $dst:expr, $call:expr) => {
        if !$call.to($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
    ($isolate:expr, $dst:expr, $call:expr, $t:ty) => {
        if !$call.to_3::<_, $t>($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception;

macro_rules! assign_return_failure_on_exception_2 {
    ($isolate:expr, $dst:expr, $call:expr) => {
        if !$call.to_direct_handle_direct_handle_ptr($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception_2;

macro_rules! assign_return_failure_on_exception_3 {
    ($isolate:expr, $dst:expr, $call:expr) => {
        if !$call.to_number($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception_3;

macro_rules! assign_return_failure_on_exception_4 {
    ($isolate:expr, $dst:expr, $call:expr) => {
        if !$call.to_direct_handle($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception_4;

macro_rules! assign_return_failure_on_exception_5 {
    ($isolate:expr, $dst:expr, $call:expr) => {
        if !$call.to_direct_handle_ptr($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception_5;

macro_rules! assign_return_failure_on_exception_6 {
    ($isolate:expr, $dst:expr, $call:expr) => {
        if !$call.to_direct_handle_number($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception_6;

macro_rules! assign_return_on_exception {
    ($dst:expr, $call:expr) => {
        if !$call.to($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
    ($dst:expr, $call:expr, $t:ty) => {
        if !$call.to_3::<_, $t>($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception;

macro_rules! assign_return_on_exception_2 {
    ($dst:expr, $call:expr) => {
        if !$call.to_direct_handle($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception_2;

macro_rules! assign_return_on_exception_3 {
    ($dst:expr, $call:expr) => {
        if !$call.to($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception_3;

macro_rules! assign_return_on_exception_4 {
    ($dst:expr, $call:expr) => {
        // DCHECK((isolate)->has_exception());
        if !$call.to_ptr($dst) {
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception_4;

macro_rules! assign_return_on_exception_5 {
    ($dst:expr, $call:expr) => {
        // DCHECK((isolate)->has_exception());
        if !$call.to_direct_handle($dst) {
            return crate::include::v8_maybe::Maybe::<bool>::from_null_maybe_type_bool(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception_5;

macro_rules! assign_return_on_exception_6 {
    ($dst:expr, $call:expr) => {
        if !$call.to_direct_handle_ptr($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception_6;

macro_rules! throw_new_error_return_failure {
    ($isolate:expr, $call:ident($a:expr, $b:expr)) => {
        return $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
    };
    ($isolate:expr, $call:ident($a:expr)) => {
        return $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl($isolate.factory().$call($a).deref().base.base),
            Ptr::null(),
            false,
        );
    };
    ($isolate:expr, $call:ident($a:expr, $b:expr, $c:expr)) => {
        return $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b, $c).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
    };
}
pub(crate) use throw_new_error_return_failure;

macro_rules! throw_new_error {
    ($isolate:expr, $call:ident($a:expr, $b:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $call:ident($a:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl($isolate.factory().$call($a).deref().base.base),
            Ptr::null(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $call:ident($a:expr, $b:expr, $c:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b, $c).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $call:ident($a:expr, $b:expr), $ret:expr) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        *$ret.m() = crate::include::v8_maybe::Maybe::from_null_maybe_type(crate::include::v8_maybe::NULL_MAYBE);
        return;
    };
    ($isolate:expr, $call:ident()) => {
        let isolate = $isolate;
        isolate.throw(isolate.factory().$call().deref_object(), Ptr::null(), false);
        return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $call:ident($a:expr), $ret:expr) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl($isolate.factory().$call($a).deref().base.base),
            Ptr::null(),
            false,
        );
        *$ret.m() = crate::include::v8_maybe::Maybe::<
            crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString,
        >::from_null_maybe_type_unicode_string(crate::include::v8_maybe::NULL_MAYBE);
        return;
    };
    ($isolate:expr, $call:ident($a:expr, $b:expr, $c:expr, $d:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b, $c, $d).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
}
pub(crate) use throw_new_error;

macro_rules! throw_new_error_2 {
    ($isolate:expr, $call:ident($a:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl($isolate.factory().$call($a).deref().base.base),
            Ptr::null(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $call:ident($a:expr, $b:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return crate::include::v8_maybe::Maybe::from_null_maybe_type_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $call:ident()) => {
        let isolate = $isolate;
        isolate.throw(isolate.factory().$call().deref_object(), Ptr::null(), false);
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $call:ident($a:expr), $ret:expr) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl($isolate.factory().$call($a).deref().base.base),
            Ptr::null(),
            false,
        );
        *$ret.m() = crate::include::v8_maybe::Maybe::from_null_maybe_type(crate::include::v8_maybe::NULL_MAYBE);
        return;
    };
    ($isolate:expr, $call:ident($a:expr, $b:expr, $c:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b, $c).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return crate::include::v8_maybe::Maybe::from_null_maybe_type(crate::include::v8_maybe::NULL_MAYBE);
    };
}
pub(crate) use throw_new_error_2;

macro_rules! throw_new_error_3 {
    ($isolate:expr, $call:ident($a:expr, $b:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return crate::include::v8_maybe::Maybe::from_null_maybe_type(crate::include::v8_maybe::NULL_MAYBE);
    };
    ($isolate:expr, $call:ident($a:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl($isolate.factory().$call($a).deref().base.base),
            Ptr::null(),
            false,
        );
        return crate::lib::optional::optional_3::from_value_null_maybe_type(crate::include::v8_maybe::NULL_MAYBE);
    };
}
pub(crate) use throw_new_error_3;

macro_rules! throw_new_error_4 {
    ($isolate:expr, $call:ident($a:expr, $b:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                $isolate.factory().$call($a, $b).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $call:ident($a:expr)) => {
        $isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl($isolate.factory().$call($a).deref().base.base),
            Ptr::null(),
            false,
        );
        return crate::include::v8_maybe::Maybe::from_null_maybe_type_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
}
pub(crate) use throw_new_error_4;

macro_rules! throw_new_error_5 {
    ($isolate:expr, $call:ident($a:expr)) => {
        let isolate = $isolate;
        isolate.throw(
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(isolate.factory().$call($a).deref().base.base),
            Ptr::null(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
}
pub(crate) use throw_new_error_5;

// RETURN_ON_EXCEPTION conditionally returns an empty MaybeHandle<T> if the
// given MaybeHandle is empty. Use it to return immediately from a function with
// return type MaybeHandle when an exception was thrown. Example usage:
//
// MaybeHandle<X> Func() {
//  ...
//  RETURN_ON_EXCEPTION(
//      isolate,
//      FunctionWithReturnTypeMaybeHandleY(...),
//      X);
//  // code to handle non exception
//  ...
// }
//
// If inside a function with return type Object, use
// RETURN_FAILURE_ON_EXCEPTION instead.
// If inside a function with return type
// Maybe<X> or Handle<X>, use RETURN_ON_EXCEPTION_VALUE instead.
macro_rules! return_on_exception {
    ($call:expr) => {
        if $call.is_empty() {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use return_on_exception;

macro_rules! return_on_exception_2 {
    ($call:expr) => {
        if $call.is_empty() {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use return_on_exception_2;

macro_rules! return_failure {
    ($isolate:expr, $should_throw:expr, $call:ident($a:expr, $b:expr)) => {
        if matches!($should_throw, crate::src::common::globals::ShouldThrow::DontThrow) {
            return crate::include::v8_maybe::just(false);
        } else {
            $isolate.throw(
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    $isolate.factory().$call($a, $b).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return crate::include::v8_maybe::nothing::<bool>();
        }
    };
    ($isolate:expr, $should_throw:expr, $call:ident($a:expr, $b:expr, $c:expr)) => {
        if matches!($should_throw, crate::src::common::globals::ShouldThrow::DontThrow) {
            return crate::include::v8_maybe::just(false);
        } else {
            $isolate.throw(
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    $isolate.factory().$call($a, $b, $c).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return crate::include::v8_maybe::nothing::<bool>();
        }
    };
    ($isolate:expr, $should_throw:expr, $call:ident($a:expr)) => {
        if $should_throw == crate::src::common::globals::ShouldThrow::DontThrow {
            return crate::include::v8_maybe::just(false);
        } else {
            $isolate.throw(
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    $isolate.factory().$call($a).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return crate::include::v8_maybe::nothing::<bool>();
        }
    };
}
pub(crate) use return_failure;

macro_rules! return_failure_2 {
    ($isolate:expr, $should_throw:expr, $call:ident($a:expr)) => {
        if matches!($should_throw, crate::src::common::globals::ShouldThrow::DontThrow) {
            return crate::include::v8_maybe::just(false);
        } else {
            $isolate.throw(
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    $isolate.factory().$call($a).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return crate::include::v8_maybe::nothing::<bool>();
        }
    };
}
pub(crate) use return_failure_2;

macro_rules! maybe_return {
    ($call:expr, $value:expr) => {
        if $call.is_empty() {
            return $value;
        }
    };
}
pub(crate) use maybe_return;

macro_rules! maybe_return_null {
    ($call:expr) => {
        if $call.is_empty() {
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use maybe_return_null;

// Like ASSIGN_RETURN_ON_EXCEPTION_VALUE, but moves out of the call
// instead of performing copy-assignment
macro_rules! move_return_on_exception {
    ($dst:expr, $call:expr) => {
        if !Ptr::to(&mut rt::scoped($call).0).move_to($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
    ($dst:expr, $isolate:expr, $kind:expr, $options_recvr:expr, $flags:expr) => {
        if {
            rt::object!(
                crate::include::v8_maybe::Maybe<crate::src::objects::js_temporal_objects::CombinedRecord>,
                t = crate::src::objects::js_temporal_objects::prepare_calendar_fields(
                    $isolate,
                    $kind,
                    $options_recvr,
                    $flags,
                    crate::src::objects::js_temporal_objects::RequiredFields::Partial
                )
            );
            !t.move_to($dst)
        } {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use move_return_on_exception;

macro_rules! move_return_on_exception_2 {
    ($dst:expr, $call:expr) => {
        if !Ptr::to(&mut $call).move_to($dst) {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use move_return_on_exception_2;

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Isolate {
    /// This class contains a collection of data accessible from both C++ runtime
    /// and compiled code (including assembly stubs, builtins, interpreter bytecode
    /// handlers and optimized code).
    pub isolate_data: IsolateData,
    /// Set to true if this isolate is used as main isolate with a shared space.
    pub is_shared_space_isolate: bool,
    pub isolate_group: Ptr<IsolateGroup>,
    pub heap: Heap,
    pub read_only_heap: Ptr<ReadOnlyHeap>,
    /// These are guaranteed empty when !owns_string_tables().
    pub string_table: unique_ptr<StringTable, default_delete<StringTable>>,
    pub string_forwarding_table: unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>>,
    pub id: i32,
    pub entry_stack: AtomicPtr<Ptr<EntryStackItem>>,
    pub stack_trace_nesting_level: i32,
    pub was_locker_ever_used: AtomicBool,
    pub incomplete_message: Ptr<StringStream>,
    pub bootstrapper: Ptr<Bootstrapper>,
    pub tiering_manager: Ptr<TieringManager>,
    pub compilation_cache: Ptr<CompilationCache>,
    pub async_counters: shared_ptr<Counters>,
    pub break_access: RecursiveMutex,
    pub feedback_vector_access: Mutex,
    pub internalized_string_access: Mutex,
    pub full_transition_array_access: Mutex,
    pub shared_function_info_access: Mutex,
    pub map_updater_access: Mutex,
    pub boilerplate_migration_access: Mutex,
    pub v8_file_logger: Ptr<V8FileLogger>,
    pub load_stub_cache: Ptr<StubCache>,
    pub store_stub_cache: Ptr<StubCache>,
    pub define_own_stub_cache: Ptr<StubCache>,
    pub has_stub_cache: Ptr<StubCache>,
    pub current_deoptimizer: Ptr<Deoptimizer>,
    pub deoptimizer_lazy_throw: bool,
    pub materialized_object_store: Ptr<MaterializedObjectStore>,
    pub capture_stack_trace_for_uncaught_exceptions: bool,
    pub stack_trace_for_uncaught_exceptions_frame_limit: i32,
    pub stack_trace_for_uncaught_exceptions_options: StackTraceOptions,
    pub descriptor_lookup_cache: Ptr<DescriptorLookupCache>,
    pub unicode_cache: Ptr<UnicodeCache>,
    pub allocator: Ptr<AccountingAllocator>,
    pub inner_pointer_to_code_cache: Ptr<InnerPointerToCodeCache>,
    pub global_handles: Ptr<GlobalHandles>,
    pub traced_handles: TracedHandles,
    pub eternal_handles: Ptr<EternalHandles>,
    pub thread_manager: Ptr<ThreadManager>,
    pub bigint_processor: Ptr<Processor>,
    pub runtime_state: RuntimeState,
    pub builtins: Builtins,
    pub builtins_effects_analyzer: Ptr<BuiltinsEffectsAnalyzer>,
    pub setup_delegate: Ptr<SetupIsolateDelegate>,
    pub num_active_deserializers: atomic<i32, __atomic_base<i32>>,
    pub regexp_stack: Ptr<Stack>,
    pub regexp_indices: vector<i32, allocator<i32>>,
    /// Necessary in order to avoid memory leaks in the presence of
    /// TerminateExecution exceptions.
    pub active_dynamic_regexp_result_vectors: UnorderedSetI32Ptr,
    pub date_cache: Ptr<DateCache>,
    pub random_number_generator: Ptr<RandomNumberGenerator>,
    pub fuzzer_rng: Ptr<RandomNumberGenerator>,
    pub release_cpp_heap_callback: Option<unsafe fn(usize)>,
    pub promise_hook: Option<unsafe fn(i32, usize, usize)>,
    pub host_import_module_dynamically_callback:
        Option<unsafe fn(usize, usize, usize, usize, usize) -> MaybeLocal<Promise>>,
    pub host_import_module_with_phase_dynamically_callback:
        Option<unsafe fn(usize, usize, usize, usize, i32, usize) -> MaybeLocal<Promise>>,
    pub code_coverage_mode: AtomicCoverageMode,
    pub battery_saver_mode_enabled: AtomicBool,
    pub memory_saver_mode_enabled: AtomicBool,
    pub context_slot_not_assigned_is_unreliable: AtomicBool,
    pub host_initialize_import_meta_object_callback: Option<unsafe fn(usize, usize, usize)>,
    pub host_create_shadow_realm_context_callback: Option<unsafe fn(usize) -> MaybeLocal<Context>>,
    pub default_locale: string,
    pub icu_object_cache: [ICUObjectCacheEntry; Isolate::ICU_OBJECT_CACHE_TYPE_COUNT as usize],
    /// Whether the isolate has been created for snapshotting.
    pub serializer_enabled: bool,
    /// True if fatal error has been signaled for this isolate.
    pub has_fatal_error: bool,
    /// True if this isolate was initialized from a snapshot.
    pub initialized_from_snapshot: bool,
    /// True if short builtin calls optimization is enabled.
    pub is_short_builtin_calls_enabled: bool,
    /// The isolate current's priority. This flag is used to prioritize
    /// between memory usage and latency.
    pub priority: AtomicIsolatePriority,
    /// Indicates whether the isolate owns shareable data.
    /// Only false for client isolates attached to a shared isolate.
    pub owns_shareable_data: bool,
    pub log_object_relocation: bool,
    /// Base address of the pointer compression cage containing external code
    /// space, when external code space is enabled.
    pub code_cage_base: usize,
    /// Time stamp at initialization.
    pub time_millis_at_init: f64,
    pub debug: Ptr<Debug>,
    pub logger: Ptr<Logger>,
    pub ast_string_constants: Ptr<AstStringConstants>,
    pub interpreter: Ptr<Interpreter>,
    pub compiler_cache: Ptr<PerIsolateCompilerCache>,
    /// The following zone is for compiler-related objects that should live
    /// through all compilations (and thus all JSHeapBroker instances).
    pub compiler_zone: Ptr<Zone>,
    pub lazy_compile_dispatcher: unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>,
    pub baseline_batch_compiler: Ptr<BaselineBatchCompiler>,
    pub maglev_concurrent_dispatcher: Ptr<MaglevConcurrentDispatcher>,
    pub api_interrupts_queue: QueueFn,
    pub api_interrupt_depth: i32,
    pub exception_behavior: Option<unsafe fn(*const i8, *const i8)>,
    pub oom_behavior: Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    pub oom_callback_data: Ptr<rt::c_void>,
    pub event_logger: Option<unsafe fn(*const i8, i32)>,
    pub modify_code_gen_callback: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    pub dynamic_script_callback: Option<unsafe fn(usize, i32)>,
    pub allow_wasm_code_gen_callback: Option<unsafe fn(usize, usize) -> bool>,
    pub wasm_module_callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    pub deprecated_wasm_module_callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    pub wasm_instance_callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    pub deprecated_wasm_instance_callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    pub sharedarraybuffer_constructor_enabled_callback: Option<unsafe fn(usize) -> bool>,
    pub wasm_streaming_callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    pub wasm_async_resolve_promise_callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)>,
    pub wasm_load_source_map_callback: Option<unsafe fn(*mut v8_isolate::Isolate, *const i8) -> Local<String>>,
    pub wasm_custom_descriptors_enabled_callback: Option<unsafe fn(usize) -> bool>,
    pub is_js_api_wrapper_native_error_callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    pub array_buffer_detach_callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize)>,
    pub relocatable_top: Ptr<Relocatable>,
    pub string_stream_debug_object_cache: Ptr<VectorHeapObjectHandle>,
    pub string_stream_current_security_token: TaggedObject,
    pub api_external_references: Ptr<isize>,
    pub external_reference_map: Ptr<AddressToIndexHashMap>,
    pub root_index_map: Ptr<HeapObjectToIndexHashMap>,
    pub code_tracer: Ptr<CodeTracer>,
    pub promise_reject_callback: Option<unsafe fn(PromiseRejectMessage)>,
    pub exception_propagation_callback: Option<unsafe fn(ExceptionPropagationMessage)>,
    pub snapshot_blob: Ptr<StartupData>,
    pub code_and_metadata_size: i32,
    pub bytecode_and_metadata_size: i32,
    pub external_script_source_size: i32,
    pub num_cpu_profilers: usize,
    pub formatting_stack_trace: bool,
    pub disable_bytecode_flushing: bool,
    pub last_console_context_id: i32,
    pub inspector: Ptr<V8Inspector>,
    pub node_observer: Ptr<NodeObserver>,
    pub javascript_execution_assert: bool,
    pub javascript_execution_throws: bool,
    pub javascript_execution_dump: bool,
    pub javascript_execution_counter: u32,
    pub deoptimization_assert: bool,
    pub compilation_assert: bool,
    pub no_exception_assert: bool,
    pub js_object_modification_assert: bool,
    pub allow_side_effects_in_interrupt_handler: bool,
    pub wasm_switch_to_the_central_stack_counter: u32,
    pub jsregexp_static_offsets_vector: [i32; Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE as usize],
    pub bad_char_shift_table: [i32; Isolate::UC16_ALPHABET_SIZE as usize],
    pub good_suffix_shift_table: [i32; (Isolate::BM_MAX_SHIFT + 1) as usize],
    pub suffix_table: [i32; (Isolate::BM_MAX_SHIFT + 1) as usize],
    pub default_microtask_queue: BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>,
    /// This list is used for visiting Microtask objects within live
    /// microtask queues during atomic pause.
    pub microtask_queues: VectorMicrotaskQueue,
    pub detailed_source_positions_for_profiling: bool,
    pub preprocessing_exception: bool,
    pub optimizing_compile_dispatcher: Ptr<OptimizingCompileDispatcher>,
    pub persistent_handles_list: unique_ptr<PersistentHandlesList, default_delete<PersistentHandlesList>>,
    pub force_slow_path: bool,
    /// Certain objects may be allocated in RO space if suitable for the snapshot.
    pub enable_ro_allocation_for_snapshot: bool,
    pub initialized: bool,
    pub jitless: bool,
    pub next_optimization_id: atomic<i32, __atomic_base<i32>>,
    pub next_unique_sfi_id: atomic<u32, __atomic_base<u32>>,
    pub next_module_async_evaluation_ordinal: u32,
    /// Vector of callbacks before a Call starts execution.
    pub before_call_entered_callbacks:
        vector<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>,
    /// Vector of callbacks when a Call completes.
    pub call_completed_callbacks:
        vector<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>,
    pub use_counter_callback: Option<unsafe fn(*mut v8_isolate::Isolate, u32)>,
    pub turbo_statistics: shared_ptr<CompilationStatistics>,
    pub maglev_statistics: shared_ptr<CompilationStatistics>,
    pub metrics_recorder: shared_ptr<Recorder>,
    pub last_recorder_context_id: usize,
    pub recorder_context_id_map: UnorderedMapContext,
    pub last_long_task_stats_counter: usize,
    pub long_task_stats: LongTaskStats,
    pub startup_object_cache: vector<TaggedObject, allocator<TaggedObject>>,
    /// When sharing data among Isolates (e.g. v8_flags.shared_string_table), only
    /// the shared Isolate populates this and client Isolates reference that copy.
    ///
    /// Otherwise this is populated for all Isolates.
    pub shared_heap_object_cache: vector<TaggedObject, allocator<TaggedObject>>,
    /// Used during builtins compilation to build the builtins constants table,
    /// which is stored on the root list prior to serialization.
    pub builtins_constants_table_builder: Ptr<BuiltinsConstantsTableBuilder>,
    pub embedded_blob_code: Ptr<u8>,
    pub embedded_blob_code_size: u32,
    pub embedded_blob_data: Ptr<u8>,
    pub embedded_blob_data_size: u32,
    pub array_buffer_allocator: Ptr<ArrayBufferAllocator>,
    pub array_buffer_allocator_shared: shared_ptr<ArrayBufferAllocator>,
    pub array_buffer_max_size: usize,
    pub task_runner: shared_ptr<TaskRunner>,
    pub futex_wait_list_node: FutexWaitListNode,
    pub cancelable_task_manager: Ptr<CancelableTaskManager>,
    pub console_delegate: BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>,
    pub async_event_delegate: Ptr<AsyncEventDelegate>,
    pub promise_hook_flags: u32,
    pub current_async_task_id: u32,
    pub main_thread_local_isolate: unique_ptr<LocalIsolate, default_delete<LocalIsolate>>,
    pub abort_on_uncaught_exception_callback: Option<unsafe fn(*mut v8_isolate::Isolate) -> bool>,
    pub allow_atomics_wait: bool,
    pub managed_ptr_destructors_mutex: Mutex,
    pub managed_ptr_destructors_head: Ptr<ManagedPtrDestructor>,
    /// This is only maintained by the shared-space isolate, otherwise it is
    /// always null.
    pub shared_managed_ptr_destructors_head: Ptr<ManagedPtrDestructor>,
    pub elements_deletion_counter: usize,
    pub tracing_cpu_profiler: unique_ptr<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>,
    pub embedded_file_writer: Ptr<EmbeddedFileWriterInterface>,
    pub prepare_stack_trace_callback: Option<unsafe fn(usize, usize, usize) -> MaybeLocal<Value>>,
    /// TODO(kenton@cloudflare.com): This mutex can be removed if
    /// thread_data_table is always accessed under the isolate lock. I do not
    /// know if this is the case, so I'm preserving it for now.
    pub thread_data_table_mutex: Mutex,
    pub thread_data_table: ThreadDataTable,
    /// Stores the isolate containing the shared space.
    pub shared_space_isolate: optional_2<Ptr<Isolate>>,
    /// Stores the external pointer table space for the shared external pointer
    /// table.
    pub shared_external_pointer_space: Ptr<ExternalPointerTableSpace>,
    /// Stores the trusted pointer table space for the shared trusted pointer
    /// table.
    pub shared_trusted_pointer_space: Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>,
    /// Client isolates list managed by GlobalSafepoint.
    pub global_safepoint_prev_client_isolate: Ptr<Isolate>,
    pub global_safepoint_next_client_isolate: Ptr<Isolate>,
    /// A signal-safe vector of heap pages containing code. Used with the
    /// v8::Unwinder API.
    pub code_pages: AtomicPtr<Ptr<vector<MemoryRange, allocator<MemoryRange>>>>,
    pub code_pages_buffer1: vector<MemoryRange, allocator<MemoryRange>>,
    pub code_pages_buffer2: vector<MemoryRange, allocator<MemoryRange>>,
    /// The mutex only guards adding pages, the retrieval is signal safe.
    pub code_pages_mutex: Mutex,
    /// Stack size set with ResourceConstraints or Isolate::set_stack_limit, in
    /// bytes. This is initialized with value of --stack-size.
    pub stack_size: usize,
    pub wasm_shared_canonical_types_mutex: Mutex,
    pub wasm_code_look_up_cache: Ptr<WasmCodeLookupCache>,
    pub wasm_stacks: VectorStackMemory,
    pub wasm_orphaned_handle: Ptr<WasmOrphanedGlobalHandle>,
    pub stack_pool: StackPool,
    pub allocate_crash_key_string_callback: function_4<*const i8, i32, *mut rt::c_void>,
    pub set_crash_key_string_callback: function_5<*const __policy_storage, *mut rt::c_void, *mut string_view>,
    pub wasm_revec_verifier_for_test: Ptr<WasmRevecVerifier>,
    pub is_frozen: bool,
}

/// A thread has a PerIsolateThreadData instance for each isolate that it has
/// entered. That instance is allocated when the isolate is initially entered
/// and reused on subsequent entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateThreadData {
    pub isolate: Ptr<Isolate>,
    pub thread_id: ThreadId,
    pub stack_limit: usize,
    pub thread_state: Ptr<ThreadState>,
}

impl PerIsolateThreadData {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, thread_id: ThreadId) -> Self {
        Self { isolate, thread_id, stack_limit: 0, thread_state: Ptr::null() }
    }

    #[inline]
    pub unsafe fn thread_id(&self) -> ThreadId { self.thread_id }

    #[inline]
    pub unsafe fn set_stack_limit(&self, v: usize) { self.m().stack_limit = v; }

    #[inline]
    pub unsafe fn stack_limit(&self) -> usize { self.stack_limit }

    #[inline]
    pub unsafe fn set_thread_state(&self, v: Ptr<ThreadState>) { self.m().thread_state = v; }

    #[inline]
    pub unsafe fn thread_state(&self) -> Ptr<ThreadState> { self.thread_state }
}

/// Used for walking the promise tree for catch prediction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseHandler {
    pub function_info: Tagged<SharedFunctionInfo>,
    pub async_: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExceptionHandlerType {
    JavaScriptHandler,
    ExternalTryCatch,
    None,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionScope {
    pub isolate: Ptr<Isolate>,
    pub exception: Handle<Object>,
}

impl rt::Destroy for ExceptionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionScope) { ExceptionScope::destroy(&*this) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrintStackMode {
    PrintStackConcise,
    PrintStackVerbose,
}

/// Tries to predict whether an exception will be caught. Note that this can
/// only produce an estimate, because it is undecidable whether a finally
/// clause will consume or re-throw an exception.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatchType {
    NOT_CAUGHT,
    CAUGHT_BY_JAVASCRIPT,
    CAUGHT_BY_EXTERNAL,
    CAUGHT_BY_PROMISE,
    CAUGHT_BY_ASYNC_AWAIT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseApiInterruptScopeForTesting {
    pub isolate: Ptr<Isolate>,
    pub saved_depth: i32,
}

impl PauseApiInterruptScopeForTesting {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate, saved_depth: isolate.api_interrupt_depth };
        rt::dcheck!(0 < this.saved_depth);
        this.isolate.m().api_interrupt_depth = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(0 == self.isolate.api_interrupt_depth);
        self.isolate.m().api_interrupt_depth = self.saved_depth;
    }
}

impl rt::Destroy for PauseApiInterruptScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseApiInterruptScopeForTesting) { PauseApiInterruptScopeForTesting::destroy(&*this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ICUObjectCacheType {
    DefaultCollator,
    DefaultNumberFormat,
    DefaultSimpleDateFormat,
    DefaultSimpleDateFormatForTime,
    DefaultSimpleDateFormatForDate,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KnownPrototype {
    None,
    Object,
    Array,
    String,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableRoAllocationForSnapshotScope {
    pub isolate: Ptr<Isolate>,
}

impl EnableRoAllocationForSnapshotScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate };
        check!(!this.isolate.enable_ro_allocation_for_snapshot, c"!isolate_->enable_ro_allocation_for_snapshot_");
        this.isolate.m().enable_ro_allocation_for_snapshot = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        check!(self.isolate.enable_ro_allocation_for_snapshot, c"isolate_->enable_ro_allocation_for_snapshot_");
        self.isolate.m().enable_ro_allocation_for_snapshot = false;
    }
}

impl rt::Destroy for EnableRoAllocationForSnapshotScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnableRoAllocationForSnapshotScope) {
        EnableRoAllocationForSnapshotScope::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadDataTable {
    pub table: UnorderedMapPerIsolateThreadData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadDataTableHasher {
    pub _empty: u8,
}

impl ThreadDataTableHasher {
    #[inline]
    pub unsafe fn call(self, t: ThreadId) -> usize {
        __hash_impl::<i32> { _empty: 0, _of: PhantomData }.call(t.to_integer())
    }
}

impl ThreadDataTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { table: UnorderedMapPerIsolateThreadData::new() } }
}

/// These items form a stack synchronously with threads Enter'ing and Exit'ing
/// the Isolate. The top of the stack points to a thread which is currently
/// running the Isolate. When the stack is empty, the Isolate is considered
/// not entered by any thread and can be Disposed.
/// If the same thread enters the Isolate more than once, the entry_count
/// is incremented rather then a new item pushed to the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryStackItem {
    pub entry_count: i32,
    pub previous_thread_data: Ptr<PerIsolateThreadData>,
    pub previous_isolate: Ptr<Isolate>,
    pub previous_item: Ptr<EntryStackItem>,
}

impl EntryStackItem {
    #[inline]
    pub unsafe fn new(
        previous_thread_data: Ptr<PerIsolateThreadData>,
        previous_isolate: Ptr<Isolate>,
        previous_item: Ptr<Self>,
    ) -> Self {
        Self { entry_count: 1, previous_thread_data, previous_isolate, previous_item }
    }
}

/// The cache stores the most recently accessed {locales,obj} pair for each
/// cache type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICUObjectCacheEntry {
    pub locales: string,
    pub obj: shared_ptr<UMemory>,
}

impl ICUObjectCacheEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { locales: string::new(), obj: shared_ptr::new() } }

    #[inline]
    pub unsafe fn with_locales(locales: Ptr<string>, mut obj: shared_ptr<UMemory>) -> Self {
        let _obj = rt::guard(obj.p());
        Self { locales: string::new_copy(locales), obj: shared_ptr::new_move(obj.p()) }
    }
}

impl rt::Destroy for ICUObjectCacheEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut ICUObjectCacheEntry) { ICUObjectCacheEntry::destroy(&*this) }
}

impl Isolate {
    /// Returns the isolate inside which the current thread is running or nullptr.
    #[inline(always)]
    pub unsafe fn try_get_current() -> Ptr<Self> {
        // Returns the isolate inside which the current thread is running or nullptr.
        *G_CURRENT_ISOLATE.p()
    }

    /// Returns the isolate inside which the current thread is running.
    #[inline(always)]
    pub unsafe fn Current() -> Ptr<Self> {
        let isolate = Self::try_get_current();
        rt::dcheck!(!isolate.is_null());
        isolate
    }

    /// True if at least one thread Enter'ed this isolate.
    #[inline]
    pub unsafe fn is_in_use(&self) -> bool { !self.entry_stack.to_value().is_null() }

    /// Mutex for serializing access to break control structures.
    #[inline]
    pub unsafe fn break_access(&self) -> Ptr<RecursiveMutex> { self.break_access.p() }

    /// Shared mutex for allowing thread-safe concurrent reads of FeedbackVectors.
    #[inline]
    pub unsafe fn feedback_vector_access(&self) -> Ptr<Mutex> { self.feedback_vector_access.p() }

    /// Shared mutex for allowing thread-safe concurrent reads of
    /// InternalizedStrings.
    #[inline]
    pub unsafe fn internalized_string_access(&self) -> Ptr<Mutex> { self.internalized_string_access.p() }

    /// Shared mutex for allowing thread-safe concurrent reads of TransitionArrays
    /// of kind FullTransitionArray.
    #[inline]
    pub unsafe fn full_transition_array_access(&self) -> Ptr<Mutex> { self.full_transition_array_access.p() }

    /// Shared mutex for allowing thread-safe concurrent reads of
    /// SharedFunctionInfos.
    #[inline]
    pub unsafe fn shared_function_info_access(&self) -> Ptr<Mutex> { self.shared_function_info_access.p() }

    /// Protects (most) map update operations, see also MapUpdater.
    #[inline]
    pub unsafe fn map_updater_access(&self) -> Ptr<Mutex> { self.map_updater_access.p() }

    /// Protects JSObject boilerplate migrations (i.e. calls to migrate_instance on
    /// boilerplate objects; elements kind transitions are *not* protected).
    /// Note this lock interacts with `map_updater_access` as follows
    ///
    /// - boilerplate migrations may trigger map updates.
    /// - if so, `boilerplate_migration_access` is locked before
    ///   `map_updater_access`.
    /// - backgrounds threads must use the same lock order to avoid deadlocks.
    #[inline]
    pub unsafe fn boilerplate_migration_access(&self) -> Ptr<Mutex> { self.boilerplate_migration_access.p() }

    #[inline]
    pub unsafe fn wasm_shared_canonical_types_mutex(&self) -> Ptr<Mutex> { self.wasm_shared_canonical_types_mutex.p() }

    #[inline]
    pub unsafe fn read_only_artifacts(&self) -> Ptr<ReadOnlyArtifacts> {
        let artifacts = self.isolate_group().read_only_artifacts();
        rt::dcheck!(!artifacts.is_null());
        artifacts
    }

    /// The isolate's string table.
    #[inline]
    pub unsafe fn string_table(&self) -> Ptr<StringTable> {
        if self.owns_string_tables() { self.string_table.get() } else { self.shared_space_isolate().string_table.get() }
    }

    pub unsafe fn string_table_raw(p0: *const Self) -> *mut StringTable { (*p0).string_table().raw() }

    #[inline]
    pub unsafe fn string_forwarding_table(&self) -> Ptr<StringForwardingTable> {
        if self.owns_string_tables() {
            self.string_forwarding_table.get()
        } else {
            self.shared_space_isolate().string_forwarding_table.get()
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Access to top context (where the current function object was created).
    #[inline]
    pub unsafe fn context(&self) -> Tagged<contexts::Context> { self.thread_local_top().context }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn context_address(&self) -> Ptr<Tagged<contexts::Context>> { self.thread_local_top_mut().context.p() }

    #[cfg(not(feature = "libv8.so"))]
    /// The "topmost script-having execution context" from the Web IDL spec
    /// (i.e. the context of the topmost user JavaScript code, see
    /// https://html.spec.whatwg.org/multipage/webappapis.html#topmost-script-having-execution-context)
    /// if known or Context::NO_CONTEXT otherwise.
    #[inline]
    pub unsafe fn topmost_script_having_context(&self) -> Tagged<contexts::Context> {
        self.thread_local_top().topmost_script_having_context
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn topmost_script_having_context_address(&self) -> Ptr<Tagged<contexts::Context>> {
        self.thread_local_top_mut().topmost_script_having_context.p()
    }

    #[inline]
    pub unsafe fn set_last_entered_context(&self, value: Tagged<NativeContext>) {
        self.thread_local_top_mut().m().last_entered_context = value;
    }

    /// Access to current thread id.
    #[inline]
    pub unsafe fn set_thread_id(&self, id: ThreadId) {
        AtomicBaseFalse::<ThreadId, __cxx_atomic_base_impl<ThreadId>>::store(
            &self.thread_local_top_mut().thread_id,
            id,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn thread_id(&self) -> ThreadId {
        AtomicBaseFalse::<ThreadId, __cxx_atomic_base_impl<ThreadId>>::load(
            &self.thread_local_top().thread_id,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn try_catch_handler(&self) -> Ptr<TryCatch> { self.thread_local_top_mut().try_catch_handler }

    /// Interface to exception.
    #[inline]
    pub unsafe fn exception_address(&self) -> Ptr<TaggedObject> {
        // Interface to exception.
        self.thread_local_top_mut().exception.p()
    }

    #[inline]
    pub unsafe fn pending_message_address(&self) -> Ptr<TaggedObject> {
        self.thread_local_top_mut().pending_message.p()
    }

    /// JS execution stack (see frames.h).
    #[inline]
    pub unsafe fn c_entry_fp(thread: Ptr<ThreadLocalTop>) -> usize { thread.c_entry_fp }

    #[inline]
    pub unsafe fn handler(thread: Ptr<ThreadLocalTop>) -> usize { thread.handler }

    #[inline]
    pub unsafe fn c_function(&self) -> usize { self.thread_local_top_mut().c_function }

    #[inline]
    pub unsafe fn c_entry_fp_address(&self) -> Ptr<usize> { self.thread_local_top_mut().c_entry_fp.p() }

    /// Count the number of active deserializers. This is necessary for:
    /// - This is needed as the verifier currently doesn't support verifying
    ///   objects which are partially deserialized.
    /// - The snapshot generator being invoked on GC can trigger DCHECKs where the
    ///   graph is not yet consistent.
    ///
    /// TODO(leszeks): Make the verifier a bit more deserialization compatible.
    #[inline]
    pub unsafe fn register_deserializer_started(&self) { self.num_active_deserializers.inc(); }

    #[inline]
    pub unsafe fn register_deserializer_finished(&self) {
        check_ge!(self.num_active_deserializers.dec(), 0, c"--num_active_deserializers_ >= 0");
    }

    #[inline]
    pub unsafe fn has_active_deserializer(&self) -> bool {
        self.num_active_deserializers.load(MEMORY_ORDER_ACQUIRE) > 0
    }

    /// Bottom JS entry.
    #[inline]
    pub unsafe fn js_entry_sp(&self) -> usize { self.thread_local_top_mut().js_entry_sp }

    #[inline]
    pub unsafe fn js_entry_sp_address(&self) -> Ptr<usize> { self.thread_local_top_mut().js_entry_sp.p() }

    #[inline]
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<ThreadLocalTop>() as i32 }

    #[inline]
    pub unsafe fn free_thread_resources(&self) { self.thread_local_top_mut().free(); }

    #[inline]
    pub unsafe fn fatal_process_out_of_heap_memory(&self, location: Ptr<i8>) {
        self.heap_mut().fatal_process_out_of_memory(location)
    }

    #[inline]
    pub unsafe fn set_console_delegate(&self, delegate: Ptr<ConsoleDelegate>) {
        self.console_delegate.assign_2(delegate);
    }

    #[inline]
    pub unsafe fn console_delegate(&self) -> Ptr<ConsoleDelegate> { self.console_delegate.get() }

    #[inline]
    pub unsafe fn set_async_event_delegate(&self, delegate: Ptr<AsyncEventDelegate>) {
        self.m().async_event_delegate = delegate;
        self.promise_hook_state_updated();
    }

    #[inline]
    pub unsafe fn microtask_queues(&self) -> Ptr<VectorMicrotaskQueue> { self.microtask_queues.p() }

    #[inline]
    pub unsafe fn is_executing_api_interrupt(&self) -> bool { self.api_interrupt_depth > 0 }

    /// See StringSearchBase.
    pub const UC16_ALPHABET_SIZE: i32 = 256;

    /// See StringSearchBase.
    pub const BM_MAX_SHIFT: i32 = 250;

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn allow_side_effects_in_interrupt_handler(&self) -> bool {
        self.allow_side_effects_in_interrupt_handler
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn allow_wasm_code_gen_callback(&self) -> Option<unsafe fn(usize, usize) -> bool> {
        self.allow_wasm_code_gen_callback
    }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn api_external_references(&self) -> Ptr<isize> { self.api_external_references }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn array_buffer_detach_callback(&self) -> Option<unsafe fn(*mut v8_isolate::Isolate, usize)> {
        self.array_buffer_detach_callback
    }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn bytecode_and_metadata_size(&self) -> i32 { self.bytecode_and_metadata_size }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn code_and_metadata_size(&self) -> i32 { self.code_and_metadata_size }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn code_tracer(&self) -> Ptr<CodeTracer> { self.code_tracer }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn compilation_assert(&self) -> bool { self.compilation_assert }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn deoptimization_assert(&self) -> bool { self.deoptimization_assert }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn deprecated_wasm_instance_callback(
        &self,
    ) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool> {
        self.deprecated_wasm_instance_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn deprecated_wasm_module_callback(
        &self,
    ) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool> {
        self.deprecated_wasm_module_callback
    }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn disable_bytecode_flushing(&self) -> bool { self.disable_bytecode_flushing }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn dynamic_script_callback(&self) -> Option<unsafe fn(usize, i32)> { self.dynamic_script_callback }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn event_logger(&self) -> Option<unsafe fn(*const i8, i32)> { self.event_logger }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn exception_behavior(&self) -> Option<unsafe fn(*const i8, *const i8)> { self.exception_behavior }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn external_reference_map(&self) -> Ptr<AddressToIndexHashMap> { self.external_reference_map }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn external_script_source_size(&self) -> i32 { self.external_script_source_size }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn formatting_stack_trace(&self) -> bool { self.formatting_stack_trace }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn inspector(&self) -> Ptr<V8Inspector> { self.inspector }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn javascript_execution_assert(&self) -> bool { self.javascript_execution_assert }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn javascript_execution_dump(&self) -> bool { self.javascript_execution_dump }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn javascript_execution_throws(&self) -> bool { self.javascript_execution_throws }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn js_object_modification_assert(&self) -> bool { self.js_object_modification_assert }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn last_console_context_id(&self) -> i32 { self.last_console_context_id }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn modify_code_gen_callback(
        &self,
    ) -> Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult> {
        self.modify_code_gen_callback
    }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn no_exception_assert(&self) -> bool { self.no_exception_assert }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn node_observer(&self) -> Ptr<NodeObserver> { self.node_observer }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn num_cpu_profilers(&self) -> usize { self.num_cpu_profilers }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn oom_behavior(&self) -> Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)> {
        self.oom_behavior
    }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn oom_callback_data(&self) -> Ptr<rt::c_void> { self.oom_callback_data }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn relocatable_top(&self) -> Ptr<Relocatable> { self.relocatable_top }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn root_index_map(&self) -> Ptr<HeapObjectToIndexHashMap> { self.root_index_map }

    #[inline]
    pub unsafe fn set_allow_side_effects_in_interrupt_handler(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().allow_side_effects_in_interrupt_handler = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_allow_wasm_code_gen_callback(&self, value: Option<unsafe fn(usize, usize) -> bool>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().allow_wasm_code_gen_callback = value;
    }

    #[inline]
    pub unsafe fn set_api_external_references(&self, value: Ptr<isize>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().api_external_references = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_array_buffer_detach_callback(&self, value: Option<unsafe fn(*mut v8_isolate::Isolate, usize)>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().array_buffer_detach_callback = value;
    }

    #[inline]
    pub unsafe fn set_bytecode_and_metadata_size(&self, value: i32) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().bytecode_and_metadata_size = value;
    }

    #[inline]
    pub unsafe fn set_code_and_metadata_size(&self, value: i32) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().code_and_metadata_size = value;
    }

    #[inline]
    pub unsafe fn set_code_tracer(&self, value: Ptr<CodeTracer>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().code_tracer = value;
    }

    #[inline]
    pub unsafe fn set_compilation_assert(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().compilation_assert = value;
    }

    #[inline]
    pub unsafe fn set_deoptimization_assert(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().deoptimization_assert = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_deprecated_wasm_instance_callback(
        &self,
        value: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().deprecated_wasm_instance_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_deprecated_wasm_module_callback(
        &self,
        value: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().deprecated_wasm_module_callback = value;
    }

    #[inline]
    pub unsafe fn set_disable_bytecode_flushing(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().disable_bytecode_flushing = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_dynamic_script_callback(&self, value: Option<unsafe fn(usize, i32)>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().dynamic_script_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_event_logger(&self, value: Option<unsafe fn(*const i8, i32)>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().event_logger = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_exception_behavior(&self, value: Option<unsafe fn(*const i8, *const i8)>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().exception_behavior = value;
    }

    #[inline]
    pub unsafe fn set_external_reference_map(&self, value: Ptr<AddressToIndexHashMap>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().external_reference_map = value;
    }

    #[inline]
    pub unsafe fn set_external_script_source_size(&self, value: i32) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().external_script_source_size = value;
    }

    #[inline]
    pub unsafe fn set_formatting_stack_trace(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().formatting_stack_trace = value;
    }

    #[inline]
    pub unsafe fn set_inspector(&self, value: Ptr<V8Inspector>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().inspector = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_is_js_api_wrapper_native_error_callback(
        &self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().is_js_api_wrapper_native_error_callback = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_assert(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().javascript_execution_assert = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_dump(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().javascript_execution_dump = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_throws(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().javascript_execution_throws = value;
    }

    #[inline]
    pub unsafe fn set_js_object_modification_assert(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().js_object_modification_assert = value;
    }

    #[inline]
    pub unsafe fn set_last_console_context_id(&self, value: i32) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().last_console_context_id = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_modify_code_gen_callback(
        &self,
        value: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    ) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().modify_code_gen_callback = value;
    }

    #[inline]
    pub unsafe fn set_no_exception_assert(&self, value: bool) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().no_exception_assert = value;
    }

    #[inline]
    pub unsafe fn set_node_observer(&self, value: Ptr<NodeObserver>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().node_observer = value;
    }

    #[inline]
    pub unsafe fn set_num_cpu_profilers(&self, value: usize) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().num_cpu_profilers = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_oom_behavior(&self, value: Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().oom_behavior = value;
    }

    #[inline]
    pub unsafe fn set_oom_callback_data(&self, value: Ptr<rt::c_void>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().oom_callback_data = value;
    }

    #[inline]
    pub unsafe fn set_relocatable_top(&self, value: Ptr<Relocatable>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().relocatable_top = value;
    }

    #[inline]
    pub unsafe fn set_root_index_map(&self, value: Ptr<HeapObjectToIndexHashMap>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().root_index_map = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_sharedarraybuffer_constructor_enabled_callback(&self, value: Option<unsafe fn(usize) -> bool>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().sharedarraybuffer_constructor_enabled_callback = value;
    }

    #[inline]
    pub unsafe fn set_snapshot_blob(&self, value: Ptr<StartupData>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().snapshot_blob = value;
    }

    #[inline]
    pub unsafe fn set_string_stream_current_security_token(&self, value: TaggedObject) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().string_stream_current_security_token = value;
    }

    #[inline]
    pub unsafe fn set_string_stream_debug_object_cache(&self, value: Ptr<VectorHeapObjectHandle>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().string_stream_debug_object_cache = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_async_resolve_promise_callback(
        &self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)>,
    ) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().wasm_async_resolve_promise_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_custom_descriptors_enabled_callback(&self, value: Option<unsafe fn(usize) -> bool>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().wasm_custom_descriptors_enabled_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_instance_callback(&self, value: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().wasm_instance_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_load_source_map_callback(
        &self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, *const i8) -> Local<String>>,
    ) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().wasm_load_source_map_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_module_callback(&self, value: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().wasm_module_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_streaming_callback(&self, value: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().wasm_streaming_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_switch_to_the_central_stack_counter(&self, value: u32) {
        // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
        self.m().wasm_switch_to_the_central_stack_counter = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn sharedarraybuffer_constructor_enabled_callback(&self) -> Option<unsafe fn(usize) -> bool> {
        self.sharedarraybuffer_constructor_enabled_callback
    }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn snapshot_blob(&self) -> Ptr<StartupData> { self.snapshot_blob }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn string_stream_current_security_token(&self) -> TaggedObject {
        self.string_stream_current_security_token
    }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn string_stream_debug_object_cache(&self) -> Ptr<VectorHeapObjectHandle> {
        self.string_stream_debug_object_cache
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn wasm_async_resolve_promise_callback(
        &self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)> {
        self.wasm_async_resolve_promise_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn wasm_custom_descriptors_enabled_callback(&self) -> Option<unsafe fn(usize) -> bool> {
        self.wasm_custom_descriptors_enabled_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn wasm_instance_callback(&self) -> Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool> {
        self.wasm_instance_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn wasm_load_source_map_callback(
        &self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, *const i8) -> Local<String>> {
        self.wasm_load_source_map_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn wasm_module_callback(&self) -> Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool> {
        self.wasm_module_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn wasm_streaming_callback(&self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        self.wasm_streaming_callback
    }

    #[inline]
    // DCHECK_EQ(OFFSET_OF(Isolate, name##_), name##_debug_offset_);
    pub unsafe fn wasm_switch_to_the_central_stack_counter(&self) -> u32 {
        self.wasm_switch_to_the_central_stack_counter
    }

    #[inline]
    pub unsafe fn set_detailed_source_positions_for_profiling(&self, value: bool) {
        if value {
            self.collect_source_positions_for_all_bytecode_arrays();
        }
        self.m().detailed_source_positions_for_profiling = value;
    }

    #[inline]
    pub unsafe fn detailed_source_positions_for_profiling(&self) -> bool {
        self.detailed_source_positions_for_profiling
    }

    #[inline]
    // DCHECK(OFFSET_OF(Isolate, name##_) == name##_debug_offset_);
    pub unsafe fn bad_char_shift_table(&self) -> Ptr<i32> { self.bad_char_shift_table[0].p() }

    #[inline]
    // DCHECK(OFFSET_OF(Isolate, name##_) == name##_debug_offset_);
    pub unsafe fn good_suffix_shift_table(&self) -> Ptr<i32> { self.good_suffix_shift_table[0].p() }

    #[inline]
    // DCHECK(OFFSET_OF(Isolate, name##_) == name##_debug_offset_);
    pub unsafe fn jsregexp_static_offsets_vector(&self) -> Ptr<i32> { self.jsregexp_static_offsets_vector[0].p() }

    #[inline]
    // DCHECK(OFFSET_OF(Isolate, name##_) == name##_debug_offset_);
    pub unsafe fn suffix_table(&self) -> Ptr<i32> { self.suffix_table[0].p() }

    pub unsafe fn range_error_function_plain(p0: *mut Self) -> Handle_2<JSFunction> { (*p0).range_error_function() }

    pub unsafe fn type_error_function_plain(p0: *mut Self) -> Handle_2<JSFunction> { (*p0).type_error_function() }

    #[inline]
    pub unsafe fn bootstrapper(&self) -> Ptr<Bootstrapper> { self.bootstrapper }

    pub unsafe fn bootstrapper_raw(p0: *mut Self) -> *mut Bootstrapper { (*p0).bootstrapper().raw() }

    /// Use for updating counters on a foreground thread.
    #[inline]
    pub unsafe fn counters(&self) -> Ptr<Counters> { self.async_counters().get() }

    /// Use for updating counters on a background thread.
    #[inline]
    pub unsafe fn async_counters(&self) -> Ptr<shared_ptr<Counters>> {
        // Make sure initialize_counters() has been called.
        // DCHECK_NOT_NULL(async_counters.get());
        self.async_counters.p()
    }

    #[inline]
    pub unsafe fn metrics_recorder(&self) -> Ptr<shared_ptr<Recorder>> { self.metrics_recorder.p() }

    #[inline]
    pub unsafe fn tiering_manager(&self) -> Ptr<TieringManager> { self.tiering_manager }

    #[inline]
    pub unsafe fn compilation_cache(&self) -> Ptr<CompilationCache> { self.compilation_cache }

    #[inline]
    pub unsafe fn v8_file_logger(&self) -> Ptr<V8FileLogger> {
        // Call initialize_logging_and_counters() if logging is needed before
        // the isolate is fully initialized.
        rt::dcheck!(!self.v8_file_logger.is_null());
        self.v8_file_logger
    }

    #[inline]
    pub unsafe fn stack_guard(&self) -> Ptr<StackGuard> { self.isolate_data_mut().stack_guard() }

    #[inline]
    pub unsafe fn heap_mut(&self) -> Ptr<Heap> { self.heap.p() }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap.p() }

    #[inline]
    pub unsafe fn read_only_heap(&self) -> Ptr<ReadOnlyHeap> { self.read_only_heap }

    #[inline]
    pub unsafe fn from_heap(heap: Ptr<Heap>) -> Ptr<Self> {
        Ptr::new((heap.raw() as usize).wrapping_sub(offset_of!(Self, heap)) as *mut Self)
    }

    #[inline]
    pub unsafe fn from_handle_scope_implementer(handle_scope_implementer: Ptr<HandleScopeImplementer>) -> Ptr<Self> {
        let hsi_addr = handle_scope_implementer.raw() as usize;
        let isolate_addr = hsi_addr
            .wrapping_sub(IsolateData::HANDLE_SCOPE_IMPLEMENTER_OFFSET as usize)
            .wrapping_sub(offset_of!(Self, isolate_data));
        Ptr::new(isolate_addr as *mut Self)
    }

    #[inline]
    pub unsafe fn isolate_data(&self) -> Ptr<IsolateData> { self.isolate_data.p() }

    #[inline]
    pub unsafe fn isolate_data_mut(&self) -> Ptr<IsolateData> { self.isolate_data.p() }

    /// When pointer compression is on, this is the base address of the pointer
    /// compression cage, and the PTR_COMPR_CAGE_BASE_REGISTER is set to this
    /// value. When pointer compression is off, this is always NULL_ADDRESS.
    #[inline]
    // DCHECK_IMPLIES(!COMPRESS_POINTERS_BOOL, isolate_data()->cage_base() == NULL_ADDRESS);
    pub unsafe fn cage_base(&self) -> usize { self.isolate_data().cage_base() }

    /// When pointer compression and external code space are on, this is the base
    /// address of the cage where the code space is allocated. Otherwise, it
    /// defaults to cage_base().
    #[inline]
    pub unsafe fn code_cage_base(&self) -> usize { self.code_cage_base }

    #[inline]
    pub unsafe fn trusted_cage_base(&self) -> usize { self.isolate_data().trusted_cage_base }

    #[inline]
    pub unsafe fn isolate_group(&self) -> Ptr<IsolateGroup> { self.isolate_group }

    /// Generated code can embed this address to get access to the isolate-specific
    /// data (for example, roots, external references, builtins, etc.).
    /// The ROOT_REGISTER is set to this value.
    #[inline]
    pub unsafe fn isolate_root(&self) -> usize { self.isolate_data().isolate_root() }

    #[inline]
    pub unsafe fn roots_table(&self) -> Ptr<RootsTable> { self.isolate_data_mut().roots_mut() }

    #[inline]
    pub unsafe fn roots_table_2(&self) -> Ptr<RootsTable> { self.isolate_data().roots() }

    /// A sub-region of the Isolate object that has "predictable" layout which
    /// depends only on the pointer size and therefore it's guaranteed that there
    /// will be no compatibility issues because of different compilers used for
    /// snapshot generator and actual V8 code.
    /// Thus, ROOT_REGISTER may be used to address any location that falls into
    /// this region.
    /// See IsolateData::AssertPredictableLayout() for details.
    #[inline]
    pub unsafe fn root_register_addressable_region(&self) -> AddressRegion {
        AddressRegion::with_address(self.isolate_data.p().raw() as usize, size_of::<IsolateData>())
    }

    #[inline]
    pub unsafe fn root(&self, index: RootIndex) -> TaggedObject {
        TaggedObject::with_usize(*self.roots_table_2().index(index))
    }

    #[inline]
    pub unsafe fn root_handle(&self, index: RootIndex) -> Handle<Object> {
        Handle::with_location(self.roots_table().index_mut(index))
    }

    #[inline]
    // DCHECK(isolate_data()->external_reference_table()->is_initialized());
    pub unsafe fn external_reference_table(&self) -> Ptr<ExternalReferenceTable> {
        self.isolate_data_mut().external_reference_table()
    }

    #[inline]
    pub unsafe fn external_reference_table_unsafe(&self) -> Ptr<ExternalReferenceTable> {
        // The table may only be partially initialized at this point.
        self.isolate_data_mut().external_reference_table()
    }

    #[inline]
    pub unsafe fn builtin_entry_table(&self) -> Ptr<usize> { self.isolate_data.builtin_entry_table() }

    #[inline(always)]
    pub unsafe fn builtin_dispatch_handle(&self, idx: JSBuiltinDispatchHandleRootIdx) -> JSDispatchHandle {
        JSDispatchTable::get_static_handle_for_read_only_segment_entry(idx as i32)
    }

    #[inline(always)]
    pub unsafe fn builtin_dispatch_handle_builtin(&self, builtin: Builtin) -> JSDispatchHandle {
        self.builtin_dispatch_handle(JSBuiltinDispatchHandleRoot::to_idx(builtin))
    }

    #[inline]
    // DCHECK(!ReadOnlyHeap::Contains(owning_slot));
    pub unsafe fn get_js_dispatch_table_space_for(
        &self,
        owning_slot: usize,
    ) -> Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>> {
        self.heap_mut().js_dispatch_table_space()
    }

    #[inline(always)]
    pub unsafe fn builtin_table(&self) -> Ptr<usize> { self.isolate_data.builtin_table() }

    #[inline(always)]
    pub unsafe fn builtin_tier0_table(&self) -> Ptr<usize> { self.isolate_data.builtin_tier0_table() }

    #[inline]
    pub unsafe fn load_stub_cache(&self) -> Ptr<StubCache> { self.load_stub_cache }

    #[inline]
    pub unsafe fn store_stub_cache(&self) -> Ptr<StubCache> { self.store_stub_cache }

    #[inline]
    pub unsafe fn define_own_stub_cache(&self) -> Ptr<StubCache> { self.define_own_stub_cache }

    #[inline]
    pub unsafe fn has_stub_cache(&self) -> Ptr<StubCache> { self.has_stub_cache }

    #[inline]
    pub unsafe fn get_and_clear_current_deoptimizer(&self) -> Ptr<Deoptimizer> {
        let result = self.current_deoptimizer;
        check_not_null!(result, c"(result) != nullptr");
        self.m().current_deoptimizer = Ptr::null();
        result
    }

    #[inline]
    pub unsafe fn set_current_deoptimizer(&self, deoptimizer: Ptr<Deoptimizer>) {
        rt::dcheck!(self.current_deoptimizer.is_null());
        rt::dcheck!(!deoptimizer.is_null());
        self.m().current_deoptimizer = deoptimizer;
    }

    #[inline]
    pub unsafe fn deoptimizer_lazy_throw(&self) -> bool { self.deoptimizer_lazy_throw }

    #[inline]
    pub unsafe fn set_deoptimizer_lazy_throw(&self, value: bool) { self.m().deoptimizer_lazy_throw = value; }

    #[inline]
    pub unsafe fn thread_local_top_mut(&self) -> Ptr<ThreadLocalTop> { self.isolate_data.thread_local_top.p() }

    #[inline]
    pub unsafe fn thread_local_top(&self) -> Ptr<ThreadLocalTop> { self.isolate_data.thread_local_top.p() }

    #[inline]
    pub unsafe fn error_message_param(&self) -> u8 { self.isolate_data.error_message_param }

    #[inline]
    pub unsafe fn materialized_object_store(&self) -> Ptr<MaterializedObjectStore> { self.materialized_object_store }

    #[inline]
    pub unsafe fn descriptor_lookup_cache(&self) -> Ptr<DescriptorLookupCache> { self.descriptor_lookup_cache }

    pub unsafe fn descriptor_lookup_cache_raw(p0: *const Self) -> *mut DescriptorLookupCache {
        (*p0).descriptor_lookup_cache().raw()
    }

    #[inline]
    pub unsafe fn allocation_site_cache(&self) -> Ptr<AllocationSiteCache> { self.isolate_data.allocation_site_cache() }

    #[inline(always)]
    pub unsafe fn handle_scope_data(&self) -> Ptr<HandleScopeData> { self.isolate_data.handle_scope_data.p() }

    #[inline]
    pub unsafe fn handle_scope_implementer(&self) -> Ptr<HandleScopeImplementer> {
        self.isolate_data.handle_scope_implementer()
    }

    #[inline]
    pub unsafe fn inner_pointer_to_code_cache(&self) -> Ptr<InnerPointerToCodeCache> {
        self.inner_pointer_to_code_cache
    }

    #[inline]
    pub unsafe fn wasm_code_look_up_cache(&self) -> Ptr<WasmCodeLookupCache> { self.wasm_code_look_up_cache }

    #[inline]
    pub unsafe fn stack_pool(&self) -> Ptr<StackPool> { self.stack_pool.p() }

    #[inline]
    pub unsafe fn global_handles(&self) -> Ptr<GlobalHandles> { self.global_handles }

    #[inline]
    pub unsafe fn traced_handles(&self) -> Ptr<TracedHandles> { self.traced_handles.p() }

    #[inline]
    pub unsafe fn eternal_handles(&self) -> Ptr<EternalHandles> { self.eternal_handles }

    #[inline]
    pub unsafe fn thread_manager(&self) -> Ptr<ThreadManager> { self.thread_manager }

    #[inline]
    pub unsafe fn bigint_processor(&self) -> Ptr<Processor> { self.bigint_processor }

    #[inline]
    pub unsafe fn runtime_state(&self) -> Ptr<RuntimeState> { self.runtime_state.p() }

    #[inline]
    pub unsafe fn builtins(&self) -> Ptr<Builtins> { self.builtins.p() }

    #[inline]
    pub unsafe fn builtins_effects_analyzer(&self) -> Ptr<BuiltinsEffectsAnalyzer> { self.builtins_effects_analyzer }

    #[inline]
    pub unsafe fn set_builtins_effects_analyzer(&self, builtins_effects_analyzer: Ptr<BuiltinsEffectsAnalyzer>) {
        // One of builtins_effects_analyzer and builtins_effects_analyzer should be
        // nullptr, but not both.
        rt::dcheck!(self.builtins_effects_analyzer.is_null() ^ builtins_effects_analyzer.is_null());
        self.m().builtins_effects_analyzer = builtins_effects_analyzer;
    }

    #[inline]
    pub unsafe fn regexp_stack(&self) -> Ptr<Stack> { self.regexp_stack }

    /// Either points to jsregexp_static_offsets_vector, or nullptr if the static
    /// vector is in use.
    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector(&self) -> Ptr<i32> {
        self.isolate_data().regexp_static_result_offsets_vector()
    }

    #[inline]
    pub unsafe fn set_regexp_static_result_offsets_vector(&self, value: Ptr<i32>) {
        rt::dcheck!(value.is_null() == !self.regexp_static_result_offsets_vector().is_null());
        self.isolate_data_mut().set_regexp_static_result_offsets_vector(value);
    }

    #[inline]
    pub unsafe fn address_of_regexp_static_result_offsets_vector(&self) -> usize {
        self.isolate_data().regexp_static_result_offsets_vector_address()
    }

    #[inline]
    pub unsafe fn active_dynamic_regexp_result_vectors(&self) -> Ptr<UnorderedSetI32Ptr> {
        self.active_dynamic_regexp_result_vectors.p()
    }

    /// This data structure is only used for an optimization in StringSplit.
    /// TODO(jgruber): Consider removing it.
    #[inline]
    pub unsafe fn regexp_indices(&self) -> Ptr<vector<i32, allocator<i32>>> { self.regexp_indices.p() }

    #[inline]
    pub unsafe fn debug(&self) -> Ptr<Debug> { self.debug }

    #[inline]
    pub unsafe fn is_profiling(&self) -> bool {
        rt::local!(FlagsIsolateExecutionModeFlag, mut t = bitand_isolate_execution_mode_flag_2(self.isolate_data.execution_mode.p(), IsolateExecutionModeFlag::IsProfiling));
        t.to_mask_type_isolate_execution_mode_flag() != 0
    }

    #[inline]
    pub unsafe fn set_is_profiling(&self, enabled: bool) {
        if enabled {
            self.collect_source_positions_for_all_bytecode_arrays();
            self.request_invalidate_no_profiling_protector();
        }
        self.isolate_data
            .execution_mode
            .set_isolate_execution_mode_flag(IsolateExecutionModeFlag::IsProfiling, enabled);
        self.update_log_object_relocation();
    }

    /// Perform side effect checks on function calls and API callbacks.
    /// See Debug::start_side_effect_check_mode().
    #[inline]
    pub unsafe fn should_check_side_effects(&self) -> bool {
        rt::local!(FlagsIsolateExecutionModeFlag, mut t = bitand_isolate_execution_mode_flag_2(self.isolate_data.execution_mode.p(), IsolateExecutionModeFlag::CheckSideEffects));
        t.to_mask_type_isolate_execution_mode_flag() != 0
    }

    #[inline]
    pub unsafe fn debug_execution_mode(&self) -> ExecutionMode {
        if self.should_check_side_effects() { ExecutionMode::SideEffects } else { ExecutionMode::Breakpoints }
    }

    #[inline]
    pub unsafe fn set_debug_execution_mode(&self, debug_execution_mode: ExecutionMode) {
        let check_side_effects = matches!(debug_execution_mode, ExecutionMode::SideEffects);
        self.isolate_data
            .execution_mode
            .set_isolate_execution_mode_flag(IsolateExecutionModeFlag::CheckSideEffects, check_side_effects);
    }

    #[inline]
    pub unsafe fn logger(&self) -> Ptr<Logger> { self.logger }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> {
        // Upcast to the privately inherited base-class using c-style casts to avoid
        // undefined behavior (as static_cast cannot cast across private bases).
        self.p().cast()
    }

    pub unsafe fn factory_raw(p0: *mut Self) -> *mut Factory { (*p0).factory().raw() }

    pub const JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE: i32 = 128;

    #[inline]
    pub unsafe fn external_callback_scope(&self) -> Ptr<ExternalCallbackScope> {
        self.thread_local_top().external_callback_scope
    }

    #[inline]
    pub unsafe fn set_external_callback_scope(&self, v: Ptr<ExternalCallbackScope>) {
        self.thread_local_top_mut().m().external_callback_scope = v;
    }

    #[inline]
    pub unsafe fn current_vm_state(&self) -> StateTag { self.thread_local_top().current_vm_state }

    #[inline]
    pub unsafe fn set_current_vm_state(&self, v: StateTag) { self.thread_local_top_mut().m().current_vm_state = v; }

    #[inline]
    pub unsafe fn current_embedder_state(&self) -> Ptr<EmbedderState> { self.thread_local_top().current_embedder_state }

    #[inline]
    pub unsafe fn set_current_embedder_state(&self, v: Ptr<EmbedderState>) {
        self.thread_local_top_mut().m().current_embedder_state = v;
    }

    #[inline]
    // DCHECK_LT(slot, Internals::NUM_ISOLATE_DATA_SLOTS);
    pub unsafe fn get_data(&self, slot: u32) -> Ptr<rt::c_void> {
        *self.isolate_data.embedder_data.p().cast::<Ptr<rt::c_void>>().offset(slot as isize)
    }

    #[inline]
    pub unsafe fn serializer_enabled(&self) -> bool { self.serializer_enabled }

    #[inline]
    pub unsafe fn enable_serializer(&self) { self.m().serializer_enabled = true; }

    #[inline]
    pub unsafe fn snapshot_available(&self) -> bool {
        !self.snapshot_blob.is_null() && self.snapshot_blob.raw_size != 0
    }

    #[inline]
    pub unsafe fn is_dead(&self) -> bool { self.has_fatal_error }

    #[inline]
    pub unsafe fn signal_fatal_error(&self) { self.m().has_fatal_error = true; }

    #[inline]
    pub unsafe fn initialized_from_snapshot(&self) -> bool { self.initialized_from_snapshot }

    #[inline]
    pub unsafe fn is_best_effort_code_coverage(&self) -> bool {
        matches!(self.code_coverage_mode(), CoverageMode::BestEffort)
    }

    #[inline]
    pub unsafe fn requires_bytecode_for_code_coverage(&self) -> bool { !self.is_best_effort_code_coverage() }

    #[inline]
    pub unsafe fn is_precise_count_code_coverage(&self) -> bool {
        matches!(self.code_coverage_mode(), CoverageMode::PreciseCount)
    }

    #[inline]
    pub unsafe fn is_precise_binary_code_coverage(&self) -> bool {
        matches!(self.code_coverage_mode(), CoverageMode::PreciseBinary)
    }

    #[inline]
    pub unsafe fn is_block_count_code_coverage(&self) -> bool {
        matches!(self.code_coverage_mode(), CoverageMode::BlockCount)
    }

    #[inline]
    pub unsafe fn is_block_binary_code_coverage(&self) -> bool {
        matches!(self.code_coverage_mode(), CoverageMode::BlockBinary)
    }

    #[inline]
    pub unsafe fn is_block_code_coverage(&self) -> bool {
        self.is_block_count_code_coverage() || self.is_block_binary_code_coverage()
    }

    #[inline]
    pub unsafe fn time_millis_since_init(&self) -> f64 {
        self.heap.monotonically_increasing_time_in_ms() - self.time_millis_at_init
    }

    #[inline]
    pub unsafe fn date_cache(&self) -> Ptr<DateCache> { self.date_cache }

    /// Cache stamp used for invalidating caches in JSDate.
    /// We increment the stamp each time when the timezone information changes.
    /// JSDate objects perform stamp check and invalidate their caches if
    /// their saved stamp is not equal to the current stamp.
    /// See v8::Isolate::date_time_configuration_change_notification(..).
    #[inline]
    pub unsafe fn date_cache_stamp(&self) -> TaggedSmi { Smi::from_int(self.isolate_data().date_cache_stamp) }

    /// Returns current date_cache_stamp value and records the fact that the
    /// date cache is used (i.e. there are JSDate instances created).
    #[inline]
    pub unsafe fn get_date_cache_stamp_and_record_usage(&self) -> TaggedSmi {
        self.isolate_data_mut().m().is_date_cache_used = true as u8;
        self.date_cache_stamp()
    }

    #[inline]
    pub unsafe fn default_locale_may_require_special_case_mapping(&self) -> bool {
        self.isolate_data.default_locale_may_require_special_case_mapping != 0
    }
}

impl ICUObjectCacheType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::DefaultCollator as i32 || number > Self::DefaultSimpleDateFormatForDate as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Isolate {
    pub const ICU_OBJECT_CACHE_TYPE_COUNT: i32 = 5;

    #[inline]
    pub unsafe fn update_no_elements_protector_on_set_length(&self, object: DirectHandle<JSObject>) {
        self.update_no_elements_protector_on_set_element(object);
    }

    #[inline]
    pub unsafe fn update_no_elements_protector_on_set_prototype(&self, object: DirectHandle<JSObject>) {
        self.update_no_elements_protector_on_set_element(object);
    }

    #[inline]
    pub unsafe fn update_no_elements_protector_on_normalize_elements(&self, object: DirectHandle<JSObject>) {
        self.update_no_elements_protector_on_set_element(object);
    }

    #[inline]
    pub unsafe fn persistent_handles_list(&self) -> Ptr<PersistentHandlesList> { self.persistent_handles_list.get() }

    #[inline]
    // DCHECK_NOT_NULL(baseline_batch_compiler);
    pub unsafe fn baseline_batch_compiler(&self) -> Ptr<BaselineBatchCompiler> { self.baseline_batch_compiler }

    #[inline]
    // DCHECK_NOT_NULL(maglev_concurrent_dispatcher);
    pub unsafe fn maglev_concurrent_dispatcher(&self) -> Ptr<MaglevConcurrentDispatcher> {
        self.maglev_concurrent_dispatcher
    }

    #[inline]
    pub unsafe fn concurrent_recompilation_enabled(&self) -> bool {
        // Thread is only available with flag enabled.
        // DCHECK(optimizing_compile_dispatcher == nullptr || v8_flags.concurrent_recompilation);
        !self.optimizing_compile_dispatcher.is_null()
    }

    #[inline]
    // DCHECK_NOT_NULL(optimizing_compile_dispatcher);
    pub unsafe fn optimizing_compile_dispatcher(&self) -> Ptr<OptimizingCompileDispatcher> {
        self.optimizing_compile_dispatcher
    }

    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id }

    #[inline]
    pub unsafe fn was_locker_ever_used(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.was_locker_ever_used, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_was_locker_ever_used(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.was_locker_ever_used,
            true,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn set_force_slow_path(&self, v: bool) { self.m().force_slow_path = v; }

    #[inline]
    pub unsafe fn force_slow_path(&self) -> bool { self.force_slow_path }

    #[inline]
    pub unsafe fn force_slow_path_address(&self) -> Ptr<bool> { self.force_slow_path.p() }

    #[inline]
    pub unsafe fn stack_size(&self) -> usize { self.stack_size }

    #[inline]
    pub unsafe fn next_optimization_id(&self) -> i32 {
        let mut id = self.next_optimization_id.load(MEMORY_ORDER_SEQ_CST);
        loop {
            let mut next_id = id.wrapping_add(1);
            if !Smi::is_valid(next_id) {
                next_id = 0;
            }
            if self.next_optimization_id.compare_exchange_strong(id.p(), next_id, MEMORY_ORDER_SEQ_CST) {
                return id;
            }
        }
    }

    /// https://tc39.es/ecma262/#sec-async-module-execution-fulfilled step 10
    ///
    /// According to the spec, modules that depend on async modules (i.e. modules
    /// with top-level await) must be evaluated in order in which their
    /// [[AsyncEvaluation]] flags were set to true. V8 tracks this global total
    /// order with next_module_async_evaluation_ordinal. Each module that sets its
    /// [[AsyncEvaluation]] to true grabs the next ordinal.
    #[inline]
    pub unsafe fn next_module_async_evaluation_ordinal(&self) -> u32 {
        // For simplicity, V8 allows this ordinal to overflow. Overflow will result
        // in incorrect module loading behavior for module graphs with top-level
        // await.
        let v = self.next_module_async_evaluation_ordinal;
        self.m().next_module_async_evaluation_ordinal = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn fire_call_completed_callback(&self, microtask_queue: Ptr<MicrotaskQueue>) {
        if !self.thread_local_top_mut().call_depth_is_zero() {
            return;
        }
        self.fire_call_completed_callback_internal(microtask_queue);
    }

    #[inline]
    pub unsafe fn next_unique_sfi_id(&self) -> u32 { self.next_unique_sfi_id.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn get_and_inc_next_unique_sfi_id(&self) -> u32 {
        self.next_unique_sfi_id.fetch_add(1, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn initialize_next_unique_sfi_id(&self, id: u32) {
        let mut expected: u32 = 0; // Called at most once per Isolate on startup.
        let successfully_exchanged = self.next_unique_sfi_id.compare_exchange_strong_with_memory_order(
            expected.p(),
            id,
            MEMORY_ORDER_RELAXED,
            MEMORY_ORDER_RELAXED,
        );
        check!(successfully_exchanged, c"successfully_exchanged");
    }

    #[inline]
    pub unsafe fn promise_hook_flags_address(&self) -> usize { self.promise_hook_flags.p().raw() as usize }

    #[inline]
    pub unsafe fn promise_hook_flags_offset() -> i32 { offset_of!(Self, promise_hook_flags) as i32 }

    #[inline]
    pub unsafe fn promise_hook_address(&self) -> usize { self.promise_hook.p().raw() as usize }

    #[inline]
    pub unsafe fn async_event_delegate_address(&self) -> usize { self.async_event_delegate.p().raw() as usize }

    #[inline]
    pub unsafe fn increment_javascript_execution_counter(&self) {
        self.m().javascript_execution_counter = self.javascript_execution_counter.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn startup_object_cache(&self) -> Ptr<vector<TaggedObject, allocator<TaggedObject>>> {
        self.startup_object_cache.p()
    }

    /// With a shared heap, this cache is shared among all isolates. Otherwise this
    /// object cache is per-Isolate like the startup object cache. TODO(372493838):
    /// This cache can only contain strings. Update name to reflect this.
    #[inline]
    pub unsafe fn shared_heap_object_cache(&self) -> Ptr<vector<TaggedObject, allocator<TaggedObject>>> {
        if self.owns_string_tables() {
            self.shared_heap_object_cache.p()
        } else {
            self.shared_space_isolate().shared_heap_object_cache.p()
        }
    }

    #[inline]
    pub unsafe fn is_generating_embedded_builtins(&self) -> bool { !self.builtins_constants_table_builder().is_null() }

    #[inline]
    pub unsafe fn builtins_constants_table_builder(&self) -> Ptr<BuiltinsConstantsTableBuilder> {
        self.builtins_constants_table_builder
    }

    /// Returns true if short builtin calls optimization is enabled for the
    /// Isolate.
    #[inline]
    pub unsafe fn is_short_builtin_calls_enabled(&self) -> bool { self.is_short_builtin_calls_enabled }

    #[inline]
    pub unsafe fn set_array_buffer_allocator(&self, allocator: Ptr<ArrayBufferAllocator>) {
        self.m().array_buffer_allocator = allocator;
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(&self) -> Ptr<ArrayBufferAllocator> { self.array_buffer_allocator }

    #[inline]
    pub unsafe fn set_array_buffer_allocator_shared(&self, mut allocator: shared_ptr<ArrayBufferAllocator>) {
        let _allocator = rt::guard(allocator.p());
        self.array_buffer_allocator_shared.assign_move(allocator.p());
    }

    #[inline]
    pub unsafe fn array_buffer_allocator_shared(&self) -> shared_ptr<ArrayBufferAllocator> {
        shared_ptr::new_copy(self.array_buffer_allocator_shared)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn array_buffer_max_size_address(&self) -> Ptr<usize> {
        if self.array_buffer_max_size == 0 {
            self.m().array_buffer_max_size = self.array_buffer_allocator.dyn_max_allocation_size();
        }
        self.array_buffer_max_size.p()
    }

    #[inline]
    pub unsafe fn futex_wait_list_node(&self) -> Ptr<FutexWaitListNode> { self.futex_wait_list_node.p() }

    #[inline]
    pub unsafe fn cancelable_task_manager(&self) -> Ptr<CancelableTaskManager> { self.cancelable_task_manager }

    #[inline]
    pub unsafe fn ast_string_constants(&self) -> Ptr<AstStringConstants> { self.ast_string_constants }

    #[inline]
    pub unsafe fn interpreter(&self) -> Ptr<Interpreter> { self.interpreter }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<AccountingAllocator> { self.allocator }

    #[inline]
    pub unsafe fn lazy_compile_dispatcher(&self) -> Ptr<LazyCompileDispatcher> { self.lazy_compile_dispatcher.get() }

    #[inline]
    pub unsafe fn register_embedded_file_writer(&self, writer: Ptr<EmbeddedFileWriterInterface>) {
        self.m().embedded_file_writer = writer;
    }

    #[inline]
    pub unsafe fn interpreted_frames_native_stack(&self) -> bool { V8_FLAGS.interpreted_frames_native_stack.to_value() }

    #[inline]
    pub unsafe fn set_code_coverage_mode(&self, coverage_mode: CoverageMode) {
        AtomicBaseFalse::<CoverageMode, __cxx_atomic_base_impl<CoverageMode>>::store(
            &self.code_coverage_mode,
            coverage_mode,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn code_coverage_mode(&self) -> CoverageMode {
        AtomicBaseFalse::<CoverageMode, __cxx_atomic_base_impl<CoverageMode>>::load(
            &self.code_coverage_mode,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn priority(&self) -> IsolatePriority {
        AtomicBaseFalse::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_value(&self.priority)
    }

    #[inline]
    pub unsafe fn is_backgrounded(&self) -> bool {
        matches!(
            AtomicBaseFalse::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_value(&self.priority),
            IsolatePriority::BestEffort
        )
    }

    /// When efficiency mode is enabled we can favor single core throughput without
    /// latency requirements. Any decision based on this flag must be quickly
    /// reversible as we have to expect to migrate out of efficiency mode on short
    /// notice. E.g., it would not be advisable to generate worse code in
    /// efficiency mode. The decision when to enable efficiency mode is steered by
    /// the embedder. Currently the only signal (potentially) being considered is
    /// if an isolate is in foreground or background mode.
    #[inline]
    pub unsafe fn efficiency_mode_enabled(&self) -> bool {
        if V8_FLAGS.efficiency_mode.value().has_value() {
            return *(*Ptr::to(&mut V8_FLAGS.efficiency_mode.value())).deref_move();
        }
        !matches!(
            AtomicBaseFalse::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_value(&self.priority),
            IsolatePriority::UserBlocking
        )
    }

    /// In battery saver mode we optimize to reduce total cpu cycles spent. Battery
    /// saver mode is opt-in by the embedder. As with efficiency mode we must
    /// expect that the mode is toggled off again and we should be able to ramp up
    /// quickly after that.
    #[inline]
    pub unsafe fn battery_saver_mode_enabled(&self) -> bool {
        if V8_FLAGS.battery_saver_mode.value().has_value() {
            return *(*Ptr::to(&mut V8_FLAGS.battery_saver_mode.value())).deref_move();
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.battery_saver_mode_enabled)
    }

    #[inline]
    pub unsafe fn memory_saver_mode_enabled(&self) -> bool {
        if V8_FLAGS.optimize_for_size.to_value() {
            return true;
        }
        if V8_FLAGS.memory_saver_mode.value().has_value() {
            return *(*Ptr::to(&mut V8_FLAGS.memory_saver_mode.value())).deref_move();
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.memory_saver_mode_enabled)
    }

    #[inline]
    pub unsafe fn set_allow_atomics_wait(&self, set: bool) { self.m().allow_atomics_wait = set; }

    #[inline]
    pub unsafe fn allow_atomics_wait(&self) -> bool { self.allow_atomics_wait }

    #[inline]
    pub unsafe fn elements_deletion_counter(&self) -> usize { self.elements_deletion_counter }

    #[inline]
    pub unsafe fn set_elements_deletion_counter(&self, value: usize) { self.m().elements_deletion_counter = value; }

    #[inline]
    pub unsafe fn top_backup_incumbent_scope(&self) -> Ptr<BackupIncumbentScope> {
        self.thread_local_top().top_backup_incumbent_scope
    }

    #[inline]
    pub unsafe fn set_top_backup_incumbent_scope(&self, top_backup_incumbent_scope: Ptr<BackupIncumbentScope>) {
        self.thread_local_top_mut().m().top_backup_incumbent_scope = top_backup_incumbent_scope;
    }

    #[inline]
    pub unsafe fn main_thread_local_isolate(&self) -> Ptr<LocalIsolate> { self.main_thread_local_isolate.get() }

    #[inline]
    pub unsafe fn as_isolate(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn as_local_isolate(&self) -> Ptr<LocalIsolate> { self.main_thread_local_isolate() }

    #[inline]
    pub unsafe fn get_main_thread_isolate_unsafe(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn external_pointer_table(&self) -> Ptr<ExternalPointerTable> {
        self.isolate_data.external_pointer_table.p()
    }

    #[inline]
    pub unsafe fn shared_external_pointer_table(&self) -> Ptr<ExternalPointerTable> {
        self.isolate_data.shared_external_pointer_table
    }

    #[inline]
    pub unsafe fn shared_external_pointer_space(&self) -> Ptr<ExternalPointerTableSpace> {
        self.shared_external_pointer_space
    }

    #[inline]
    pub unsafe fn shared_external_pointer_table_address_address(&self) -> usize {
        self.isolate_data.shared_external_pointer_table.p().raw() as usize
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_table(&self) -> Ptr<CppHeapPointerTable> {
        self.isolate_data.cpp_heap_pointer_table.p()
    }

    #[inline]
    pub unsafe fn trusted_pointer_table(&self) -> Ptr<TrustedPointerTable> {
        self.isolate_data.trusted_pointer_table.p()
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_table(&self) -> Ptr<TrustedPointerTable> {
        self.isolate_data.shared_trusted_pointer_table
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_space(
        &self,
    ) -> Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>> {
        self.shared_trusted_pointer_space
    }

    #[inline]
    pub unsafe fn trusted_pointer_publishing_scope(&self) -> Ptr<TrustedPointerPublishingScope> {
        self.isolate_data.trusted_pointer_publishing_scope
    }

    #[inline]
    pub unsafe fn set_trusted_pointer_publishing_scope(&self, scope: Ptr<TrustedPointerPublishingScope>) {
        rt::dcheck!(self.trusted_pointer_publishing_scope().is_null() != scope.is_null());
        self.m().isolate_data.trusted_pointer_publishing_scope = scope;
    }

    #[inline]
    pub unsafe fn js_dispatch_table(&self) -> Ptr<JSDispatchTable> { self.isolate_data.js_dispatch_table.p() }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_address(&self) -> usize {
        self.isolate_data.continuation_preserved_embedder_data.p().raw() as usize
    }

    #[inline]
    pub unsafe fn current_microtask_native_context(&self) -> TaggedObject {
        self.isolate_data.current_microtask_native_context
    }

    #[inline]
    pub unsafe fn set_current_microtask_native_context(&self, context: TaggedObject) {
        self.m().isolate_data.current_microtask_native_context = context;
    }

    #[inline]
    pub unsafe fn clear_current_microtask_queue(&self) {
        self.set_current_microtask_native_context(TaggedObject::from_tagged_impl(Smi::zero().base));
        self.isolate_data.set_current_microtask_queue(Ptr::null());
    }

    #[inline]
    pub unsafe fn current_microtask_native_context_address(&self) -> usize {
        self.isolate_data.current_microtask_native_context.p().raw() as usize
    }

    /// Returns true when this isolate contains the shared spaces.
    #[inline]
    // DCHECK(is_shared_space_isolate_initialized);
    pub unsafe fn is_shared_space_isolate(&self) -> bool { self.is_shared_space_isolate }

    /// Returns the isolate that owns the shared spaces.
    #[inline]
    // DCHECK(has_shared_space());
    pub unsafe fn shared_space_isolate(&self) -> Ptr<Self> { *self.shared_space_isolate.value() }

    /// Returns true when this isolate supports allocation in shared spaces.
    #[inline]
    pub unsafe fn has_shared_space(&self) -> bool { !(*self.shared_space_isolate.value()).is_null() }

    pub unsafe fn has_shared_space_raw(p0: *const Self) -> bool { (*p0).has_shared_space() }

    #[inline]
    pub unsafe fn global_safepoint(&self) -> Ptr<GlobalSafepoint> { self.isolate_group().global_safepoint() }

    #[inline]
    pub unsafe fn owns_shareable_data(&self) -> bool { self.owns_shareable_data }

    #[inline]
    pub unsafe fn log_object_relocation(&self) -> bool { self.log_object_relocation }

    /// TODO(pthier): Unify with owns_shareable_data() once the flag
    /// --shared-string-table is removed.
    #[inline]
    pub unsafe fn owns_string_tables(&self) -> bool {
        !FlagValues::SHARED_STRING_TABLE.to_value() || self.is_shared_space_isolate()
    }

    #[inline]
    pub unsafe fn wasm_stacks(&self) -> Ptr<VectorStackMemory> { self.wasm_stacks.p() }

    #[inline]
    pub unsafe fn enable_ro_allocation_for_snapshot(&self) -> bool { self.enable_ro_allocation_for_snapshot }

    #[inline]
    pub unsafe fn set_battery_saver_mode_enabled(&self, battery_saver_mode_enabled: bool) {
        self.battery_saver_mode_enabled.assign(battery_saver_mode_enabled);
    }

    #[inline]
    pub unsafe fn set_memory_saver_mode_enabled(&self, memory_saver_mode_enabled: bool) {
        self.memory_saver_mode_enabled.assign(memory_saver_mode_enabled);
    }

    /// Returns true if the debugger has mutated a context slot marked as
    /// NotAssigned in ScopeInfo, making the NotAssigned flag unreliable for
    /// constant-folding optimizations in this isolate.
    #[inline]
    pub unsafe fn is_context_slot_not_assigned_unreliable(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(
            &self.context_slot_not_assigned_is_unreliable,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_wasm_revec_verifier_for_test(&self, verifier: Ptr<WasmRevecVerifier>) {
        self.m().wasm_revec_verifier_for_test = verifier;
    }

    #[inline]
    pub unsafe fn wasm_revec_verifier_for_test(&self) -> Ptr<WasmRevecVerifier> { self.wasm_revec_verifier_for_test }

    #[inline]
    pub unsafe fn is_frozen(&self) -> bool { self.is_frozen }

    #[inline]
    pub unsafe fn freeze(&self, is_frozen: bool) {
        self.m().is_frozen = is_frozen;
        if V8_FLAGS.freeze_forces_marking_finalization.to_value() && self.is_frozen() {
            // We will either finalize an ongoing GC, or simply do a GC to reclaim
            // any unreachable memory.
            self.heap_mut().finalize_incremental_marking_atomically_if_running(GarbageCollectionReason::Frozen);
        }
    }

    pub unsafe fn iterate_registers_and_stack_of_simulator_plain(p0: *mut StackVisitor) {
        Self::iterate_registers_and_stack_of_simulator(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn task_runner(&self) -> shared_ptr<TaskRunner> { shared_ptr::new_copy(self.task_runner) }

    /// See IsolateForSandbox.
    #[inline]
    pub unsafe fn for_sandbox(&self) -> Ptr<Self> { self.p() }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_context_id_callback_plain(p0: *const WeakCallbackInfo<(), rt::c_void>) {
        Self::remove_context_id_callback(Ptr::new(p0))
    }
}

impl ThreadDataTable {
    #[inline]
    pub unsafe fn destroy(&self) { self.table.destroy_2(); }
}

impl Isolate {
    #[inline]
    pub unsafe fn has_isolate_promise_hooks(&self) -> bool {
        <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>(self.promise_hook_flags)
    }

    #[inline]
    pub unsafe fn has_async_event_delegate(&self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(self.promise_hook_flags)
    }
}

impl ICUObjectCacheEntry {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.locales.assign_move(other.locales.p());
        self.obj.assign_move(other.obj.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.obj.destroy();
        self.locales.destroy();
    }
}

#[cfg(not(feature = "libv8.so"))]
/// SaveContext scopes save the current context on the Isolate on creation, and
/// restore it on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveContext {
    pub isolate: Ptr<Isolate>,
    pub context: Handle_2<contexts::Context>,
    pub topmost_script_having_context: Handle_2<contexts::Context>,
}

impl rt::Destroy for SaveContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveContext) { SaveContext::destroy(&*this) }
}

/// Like SaveContext, but also switches the Context to a new one in the
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAndSwitchContext {
    pub base: SaveContext,
}

rt::derives!(SaveAndSwitchContext, base: SaveContext);

impl SaveAndSwitchContext {
    #[inline]
    pub unsafe fn destroy(&self) { SaveContext::destroy(self); }
}

impl rt::Destroy for SaveAndSwitchContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAndSwitchContext) { SaveAndSwitchContext::destroy(&*this) }
}

/// A scope which sets the given isolate's context to null for its lifetime to
/// ensure that code does not make assumptions on a context being available.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullContextScope {
    pub base: SaveAndSwitchContext,
}

rt::derives!(NullContextScope, base: SaveAndSwitchContext);

impl NullContextScope {
    #[inline]
    pub unsafe fn destroy(&self) { SaveAndSwitchContext::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        SaveAndSwitchContext::construct(self, isolate, Tagged::new());
    }
}

impl rt::Destroy for NullContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullContextScope) { NullContextScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionAccess {
    pub isolate: Ptr<Isolate>,
}

impl ExecutionAccess {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate };
        Self::lock(isolate);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Self::unlock(self.isolate); }

    #[inline]
    pub unsafe fn lock(isolate: Ptr<Isolate>) { isolate.break_access().lock(); }

    #[inline]
    pub unsafe fn unlock(isolate: Ptr<Isolate>) { isolate.break_access().unlock(); }
}

impl rt::Destroy for ExecutionAccess {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionAccess) { ExecutionAccess::destroy(&*this) }
}

/// Support for checking for stack-overflows.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackLimitCheck {
    pub isolate: Ptr<Isolate>,
}

impl StackLimitCheck {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate } }

    /// Use this to check for stack-overflows in C++ code.
    #[inline]
    pub unsafe fn has_overflowed(self) -> bool {
        let stack_guard = self.isolate.stack_guard();
        get_current_stack_position() < stack_guard.real_climit()
    }

    /// Use this to check for interrupt request in C++ code.
    #[inline(always)]
    pub unsafe fn interrupt_requested(&self, level_: InterruptLevel) -> bool {
        let stack_guard = self.isolate.stack_guard();
        if matches!(level_, InterruptLevel::AnyEffect) {
            return get_current_stack_position() < stack_guard.climit();
        }
        stack_guard.check_interrupt(StackGuard::interrupt_level_mask(level_))
    }
}

// This macro may be used in context that disallows JS execution.
// That is why it checks only for a stack overflow and termination.
macro_rules! stack_check {
    ($isolate:expr, $result_value:expr) => {
        let stack_check = crate::src::execution::isolate::StackLimitCheck::new($isolate);
        if stack_check.interrupt_requested(crate::src::execution::stack_guard::InterruptLevel::AnyEffect)
            && stack_check.handle_stack_overflow_and_termination_request()
        {
            return $result_value;
        }
    };
}
pub(crate) use stack_check;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceFailureMessage {
    pub start_marker: usize,
    pub isolate: Ptr<Isolate>,
    pub ptrs: [usize; 64],
    pub middle_marker: usize,
    pub code_objects: [usize; 4],
    pub js_stack_trace: [i8; StackTraceFailureMessage::STACKTRACE_BUFFER_SIZE as usize],
    pub end_marker: usize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackTraceMode {
    IncludeStackTrace,
    DontIncludeStackTrace,
}

impl StackTraceFailureMessage {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        mode: StackTraceMode,
        ptrs: initializer_list<Ptr<rt::c_void>>,
    ) {
        self.construct_usize(isolate, mode, ptrs.begin().cast(), ptrs.size());
    }

    pub const START_MARKER: usize = 0xdecade30;

    pub const MIDDLE_MARKER: usize = 0xdecade33;

    pub const END_MARKER: usize = 0xdecade36;

    pub const STACKTRACE_BUFFER_SIZE: i32 = 32 * KB;
}

/// Set the current isolate for the thread *without* entering the isolate. Used
/// e.g. by background GC threads to be able to access pointer tables.
/// This subsumes a `PtrComprCageAccessScope` which is needed in the same
/// contexts in order to be able to access on-heap objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCurrentIsolateScope {
    pub previous_isolate: Ptr<Isolate>,
}

impl rt::Destroy for SetCurrentIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCurrentIsolateScope) { SetCurrentIsolateScope::destroy(&*this) }
}

impl Isolate {
    // Include the non-inl header before the rest of the headers.

    /// Returns the PerIsolateThreadData for the current thread (or nullptr if one
    /// is not currently set).
    #[inline(always)]
    pub unsafe fn current_per_isolate_thread_data() -> Ptr<PerIsolateThreadData> {
        *G_CURRENT_PER_ISOLATE_THREAD_DATA.p()
    }

    #[inline]
    pub unsafe fn is_current(&self) -> bool { self.p() == Self::try_get_current() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_context(&self, context: Tagged<contexts::Context>) {
        rt::dcheck!(context.base.is_null() || is_context_heap_object(context.base));
        self.thread_local_top_mut().m().context = context;
    }

    /// Returns the current native context.
    #[inline]
    // DCHECK(!context().is_null());
    pub unsafe fn native_context(&self) -> Handle_2<NativeContext> { handle(self.context().native_context(), self.p()) }

    #[inline]
    // DCHECK(!context().is_null());
    pub unsafe fn raw_native_context(&self) -> Tagged<NativeContext> { self.context().native_context() }

    pub unsafe fn raw_native_context_raw(p0: *mut Self) -> Tagged<NativeContext> { (*p0).raw_native_context() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_topmost_script_having_context(&self, context: Tagged<contexts::Context>) {
        rt::dcheck!(context.base.is_null() || is_context_heap_object(context.base));
        self.thread_local_top_mut().m().topmost_script_having_context = context;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn clear_topmost_script_having_context(&self) {
        const { assert!(contexts::Context::NO_CONTEXT == 0) };
        self.thread_local_top_mut().m().topmost_script_having_context = <Tagged<contexts::Context>>::new();
    }

    #[inline]
    pub unsafe fn get_incumbent_context(&self) -> DirectHandle<NativeContext> {
        let maybe_topmost_script_having_context = self.topmost_script_having_context();
        if !maybe_topmost_script_having_context.base.is_null() {
            // The topmost script-having context value is guaranteed to be valid only
            // inside the Api callback however direct calls of Api callbacks from
            // builtins or optimized code do not change the current VM state, so we
            // allow JS VM state too.
            rt::dcheck!(
                matches!(self.current_vm_state(), StateTag::EXTERNAL)
                    || matches!(self.current_vm_state(), StateTag::JS)
            ); // called from JS code directly
            let incumbent_context = maybe_topmost_script_having_context.native_context();
            // DCHECK_EQ(incumbent_context, *get_incumbent_context_slow());
            return direct_handle_tagged(incumbent_context, self.p());
        }
        self.get_incumbent_context_slow()
    }

    #[inline]
    pub unsafe fn set_pending_message(&self, message_obj: TaggedObject) {
        rt::dcheck!(
            is_the_hole_object(message_obj) || crate::src::objects::heap_object::is_js_message_object(message_obj)
        );
        self.thread_local_top_mut().m().pending_message = message_obj;
    }

    #[inline]
    pub unsafe fn pending_message(&self) -> TaggedObject { self.thread_local_top_mut().pending_message }

    #[inline]
    pub unsafe fn clear_pending_message(&self) {
        self.set_pending_message(TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(self.p()).the_hole_value().base.base.base,
        ));
    }

    #[inline]
    pub unsafe fn has_pending_message(&self) -> bool { !is_the_hole_object(self.pending_message()) }

    #[inline]
    pub unsafe fn exception(&self) -> TaggedObject {
        check!(self.has_exception(), c"has_exception()");
        rt::dcheck!(!is_exception_hole_object(self.thread_local_top_mut().exception));
        self.thread_local_top_mut().exception
    }

    #[inline]
    pub unsafe fn set_exception(&self, exception_obj: TaggedObject) {
        rt::dcheck!(!is_exception_hole_object(exception_obj));
        self.thread_local_top_mut().m().exception = exception_obj;
    }

    /// Clear the exception only from V8, not from a possible external try-catch.
    #[inline]
    pub unsafe fn clear_internal_exception(&self) {
        rt::dcheck!(!is_exception_hole_object(self.thread_local_top_mut().exception));
        self.thread_local_top_mut()
            .exception
            .assign(ReadOnlyRoots::from_isolate(self.p()).the_hole_value().base.base.base);
    }

    /// Clear thrown exception from V8 and a possible TryCatch.
    #[inline]
    pub unsafe fn clear_exception(&self) {
        self.clear_internal_exception();
        if !self.try_catch_handler().is_null() {
            self.try_catch_handler().reset();
        }
    }

    #[inline]
    pub unsafe fn has_exception(&self) -> bool {
        let top = self.thread_local_top_mut();
        rt::dcheck!(!is_exception_hole_object(top.exception));
        !is_the_hole_object(top.exception)
    }

    #[inline]
    pub unsafe fn is_execution_terminating(&self) -> bool {
        self.thread_local_top_mut().exception.eq(ReadOnlyRoots::from_isolate(self.p())
            .termination_exception()
            .base
            .base
            .base)
    }

    #[inline]
    pub unsafe fn is_javascript_execution_allowed(&self) -> bool {
        self.javascript_execution_assert() && self.javascript_execution_throws() && self.javascript_execution_dump()
    }

    #[inline]
    pub unsafe fn is_catchable_by_javascript(&self, exception: TaggedObject) -> bool {
        exception.ne(ReadOnlyRoots::from_heap(self.heap_mut()).termination_exception().base.base.base)
    }

    #[inline]
    pub unsafe fn is_catchable_by_wasm(&self, exception: TaggedObject) -> bool {
        if !self.is_catchable_by_javascript(exception) {
            return false;
        }
        if !is_js_object(exception) {
            return true;
        }
        !LookupIterator::has_internal_marker_property(
            self.p(),
            cast::<JSReceiver, Object, _, _>(exception),
            DirectHandle::from_handle(self.factory().wasm_uncatchable_symbol()),
        )
    }

    #[inline]
    pub unsafe fn fire_before_call_entered_callback(&self) {
        for callback in rt::each(
            self.before_call_entered_callbacks.begin_mut().__i,
            self.before_call_entered_callbacks.end_mut().__i,
        ) {
            rt::known(*callback)(self.p().raw() as *mut v8_isolate::Isolate);
        }
    }

    #[inline]
    pub unsafe fn default_microtask_queue(&self) -> Ptr<MicrotaskQueue> { self.default_microtask_queue.to_ptr() }

    #[inline]
    pub unsafe fn set_default_microtask_queue(&self, value: Ptr<MicrotaskQueue>) {
        self.default_microtask_queue.assign_2(value);
    }

    /// Returns the global object of the current context. It could be
    /// a builtin object, or a JS global object.
    #[inline]
    pub unsafe fn global_object(&self) -> Handle_2<JSGlobalObject> { handle(self.context().global_object(), self.p()) }

    /// Returns the global proxy object of the current context.
    #[inline]
    pub unsafe fn global_proxy(&self) -> Handle_2<JSGlobalProxy> { handle(self.context().global_proxy(), self.p()) }
}

impl ExceptionScope {
    /// Scope currently can only be used for regular exceptions,
    /// not termination exception.
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { isolate, exception: rt::room!(Handle<Object>) };
        this.exception = Handle::<Object>::with_object_object(this.isolate.exception(), this.isolate);
        this.isolate.clear_internal_exception();
        this
    }
}

rt::forward!(ExceptionScope as NewWithZone<Ptr<Isolate>, false, (), (), (), false>: new(isolate: Ptr<Isolate>) -> Self = Self::new);

impl ExceptionScope {
    #[inline]
    pub unsafe fn destroy(&self) {
        // Do not interrupt termination.
        if self.isolate.is_execution_terminating() {
            return;
        }
        self.isolate.set_exception(self.exception.deref_object());
    }
}

impl Isolate {
    /// Returns true if array is the initial array prototype of its own creation
    /// context.
    #[inline]
    pub unsafe fn is_initial_array_prototype(&self, array: Tagged<JSArray>) -> bool {
        self.is_in_creation_context(Tagged::from_tagged(array), ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as u32)
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn accessor_property_descriptor_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().accessor_property_descriptor_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn aggregate_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().aggregate_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn array_buffer_fun(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().array_buffer_fun(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn array_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().array_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn async_function_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().async_function_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn async_function_with_name_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().async_function_with_name_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn bigint_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().bigint_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn block_context_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().block_context_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn boolean_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().boolean_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn bound_function_with_constructor_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().bound_function_with_constructor_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn bound_function_without_constructor_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().bound_function_without_constructor_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn callsite_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().callsite_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn catch_context_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().catch_context_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn class_function_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().class_function_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn context_extension_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().context_extension_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn data_property_descriptor_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().data_property_descriptor_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn date_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().date_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn debug_evaluate_context_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().debug_evaluate_context_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn empty_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().empty_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn error_to_string(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().error_to_string(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn eval_context_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().eval_context_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn eval_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().eval_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn function_context_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().function_context_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn function_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().function_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn function_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().function_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn function_prototype_apply(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().function_prototype_apply(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn function_to_string(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().function_to_string(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn function_with_name_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().function_with_name_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn function_with_readonly_prototype_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().function_with_readonly_prototype_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn function_without_prototype_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().function_without_prototype_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn global_parse_float_fun(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().global_parse_float_fun(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn global_parse_int_fun(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().global_parse_int_fun(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn initial_array_prototype(&self) -> Handle_2<JSObject> {
        Handle_2::with_object(self.raw_native_context().initial_array_prototype(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn initial_object_prototype(&self) -> Handle_2<JSObject> {
        Handle_2::with_object(self.raw_native_context().initial_object_prototype(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn intl_date_time_format_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().intl_date_time_format_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn intl_number_format_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().intl_number_format_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn js_deferred_module_namespace_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().js_deferred_module_namespace_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn js_module_namespace_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().js_module_namespace_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn js_raw_json_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().js_raw_json_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn map_delete(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().map_delete(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn map_get(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().map_get(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn map_has(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().map_has(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn map_set(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().map_set(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn meta_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().meta_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn module_context_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().module_context_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn number_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().number_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn object_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().object_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn object_function_prototype(&self) -> Handle_2<JSObject> {
        Handle_2::with_object(self.raw_native_context().object_function_prototype(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn object_function_prototype_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().object_function_prototype_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn object_to_string(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().object_to_string(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn perform_promise_then(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().perform_promise_then(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn promise_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().promise_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn promise_resolve(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().promise_resolve(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn proxy_callable_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().proxy_callable_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn proxy_constructor_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().proxy_constructor_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn proxy_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().proxy_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn range_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().range_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn reference_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().reference_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn regexp_exec_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().regexp_exec_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn regexp_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().regexp_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn regexp_last_match_info(&self) -> Handle_2<RegExpMatchInfo> {
        Handle_2::with_object(self.raw_native_context().regexp_last_match_info(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn regexp_prototype_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().regexp_prototype_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn regexp_result_indices_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().regexp_result_indices_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn set_add(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().set_add(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn set_delete(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().set_delete(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn set_has(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().set_has(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn shared_array_buffer_fun(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().shared_array_buffer_fun(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn sloppy_arguments_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().sloppy_arguments_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn slow_object_with_null_prototype_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().slow_object_with_null_prototype_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn slow_object_with_object_prototype_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().slow_object_with_object_prototype_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn strict_arguments_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().strict_arguments_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn string_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().string_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn syntax_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().syntax_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn type_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().type_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn typed_array_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().typed_array_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn typed_array_prototype(&self) -> Handle_2<JSObject> {
        Handle_2::with_object(self.raw_native_context().typed_array_prototype(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn uri_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().uri_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn wasm_compile_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().wasm_compile_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn wasm_debug_maps(&self) -> Handle_2<FixedArray> {
        Handle_2::with_object(self.raw_native_context().wasm_debug_maps(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn wasm_exported_function_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().wasm_exported_function_map(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn wasm_link_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().wasm_link_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn wasm_module_constructor(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().wasm_module_constructor(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn wasm_runtime_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().wasm_runtime_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn wasm_suspend_error_function(&self) -> Handle_2<JSFunction> {
        Handle_2::with_object(self.raw_native_context().wasm_suspend_error_function(), self.p())
    }

    #[inline]
    // DCHECK(!raw_native_context().is_null());
    pub unsafe fn with_context_map(&self) -> Handle_2<Map> {
        Handle_2::with_object(self.raw_native_context().with_context_map(), self.p())
    }
}

impl SetCurrentIsolateScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        _ = PtrComprCageAccessScope::new(isolate);
        let this = Self { previous_isolate: Isolate::try_get_current() };
        Isolate::set_current(isolate);
        this
    }
}

rt::forward!(SetCurrentIsolateScope as NewWithZone<Ptr<Isolate>, false, (), (), (), false>: new(isolate: Ptr<Isolate>) -> Self = Self::new);

impl SetCurrentIsolateScope {
    #[inline]
    pub unsafe fn destroy(&self) { Isolate::set_current(self.previous_isolate); }
}

pub unsafe fn default_embedded_blob_code() -> Ptr<u8> { v8_default_embedded_blob_code_.p().cast() }

pub unsafe fn default_embedded_blob_code_size() -> u32 { *v8_default_embedded_blob_code_size_.p() }

pub unsafe fn default_embedded_blob_data() -> Ptr<u8> { v8_default_embedded_blob_data_.p().cast() }

pub unsafe fn default_embedded_blob_data_size() -> u32 { *v8_default_embedded_blob_data_size_.p() }

// These variables provide access to the current embedded blob without requiring
// an isolate instance. This is needed e.g. by
// InstructionStream::instruction_start, which may not have access to an isolate
// but still needs to access the embedded blob. The variables are initialized by
// each isolate in Init(). Writes and reads are relaxed since we can guarantee
// that the current thread has initialized these variables before accessing
// them. Different threads may race, but this is fine since they all attempt to
// set the same values of the blob pointer and size.

#[cfg(not(feature = "libv8.so"))]
pub static CURRENT_EMBEDDED_BLOB_CODE: rt::Global<AtomicPtr<Ptr<u8>>> = rt::Global::zeroed();

pub static CURRENT_EMBEDDED_BLOB_CODE_SIZE: rt::Global<atomic<u32, __atomic_base<u32>>> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
pub static CURRENT_EMBEDDED_BLOB_DATA: rt::Global<AtomicPtr<Ptr<u8>>> = rt::Global::zeroed();

pub static CURRENT_EMBEDDED_BLOB_DATA_SIZE: rt::Global<atomic<u32, __atomic_base<u32>>> = rt::Global::zeroed();

// The various workflows around embedded snapshots are fairly complex. We need
// to support plain old snapshot builds, nosnap builds, and the requirements of
// subtly different serialization tests. There's two related knobs to twiddle:
//
// - The default embedded blob may be overridden by setting the sticky embedded
// blob. This is set automatically whenever we create a new embedded blob.
//
// - Lifecycle management can be either manual or set to refcounting.
//
// A few situations to demonstrate their use:
//
// - A plain old snapshot build neither overrides the default blob nor
// refcounts.
//
// - mksnapshot sets the sticky blob and manually frees the embedded
// blob once done.
//
// - Most serializer tests do the same.
//
// - Nosnapshot builds set the sticky blob and enable refcounting.

/// This mutex protects access to the following variables:
/// - sticky_embedded_blob_code
/// - sticky_embedded_blob_code_size
/// - sticky_embedded_blob_data
/// - sticky_embedded_blob_data_size
/// - enable_embedded_blob_refcounting
/// - current_embedded_blob_refs
pub static CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static STICKY_EMBEDDED_BLOB_CODE: rt::Global<Ptr<u8>> = rt::Global::new(Ptr::null());

pub static STICKY_EMBEDDED_BLOB_CODE_SIZE: rt::Global<u32> = rt::Global::new(0);

pub static STICKY_EMBEDDED_BLOB_DATA: rt::Global<Ptr<u8>> = rt::Global::new(Ptr::null());

pub static STICKY_EMBEDDED_BLOB_DATA_SIZE: rt::Global<u32> = rt::Global::new(0);

pub static ENABLE_EMBEDDED_BLOB_REFCOUNTING: rt::Global<bool> = rt::Global::new(true);

pub static CURRENT_EMBEDDED_BLOB_REFS: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn sticky_embedded_blob_code() -> Ptr<u8> { *STICKY_EMBEDDED_BLOB_CODE.p() }

pub unsafe fn sticky_embedded_blob_code_size() -> u32 { *STICKY_EMBEDDED_BLOB_CODE_SIZE.p() }

pub unsafe fn sticky_embedded_blob_data() -> Ptr<u8> { *STICKY_EMBEDDED_BLOB_DATA.p() }

pub unsafe fn sticky_embedded_blob_data_size() -> u32 { *STICKY_EMBEDDED_BLOB_DATA_SIZE.p() }

pub unsafe fn set_sticky_embedded_blob(code: Ptr<u8>, code_size: u32, data: Ptr<u8>, data_size: u32) {
    *STICKY_EMBEDDED_BLOB_CODE.p().m() = code;
    *STICKY_EMBEDDED_BLOB_CODE_SIZE.p().m() = code_size;
    *STICKY_EMBEDDED_BLOB_DATA.p().m() = data;
    *STICKY_EMBEDDED_BLOB_DATA_SIZE.p().m() = data_size;
}

pub unsafe fn disable_embedded_blob_refcounting() {
    let _guard = rt::scoped(MutexGuard::new(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p().pointer::<8>()));
    *ENABLE_EMBEDDED_BLOB_REFCOUNTING.p().m() = false;
}

pub unsafe fn free_current_embedded_blob() {
    check!(!*ENABLE_EMBEDDED_BLOB_REFCOUNTING.p(), c"!enable_embedded_blob_refcounting_");
    let _guard = rt::scoped(MutexGuard::new(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p().pointer::<8>()));
    if sticky_embedded_blob_code().is_null() {
        return;
    }
    check_eq!(
        sticky_embedded_blob_code(),
        Isolate::current_embedded_blob_code(),
        c"StickyEmbeddedBlobCode() == Isolate::CurrentEmbeddedBlobCode()"
    );
    check_eq!(
        sticky_embedded_blob_data(),
        Isolate::current_embedded_blob_data(),
        c"StickyEmbeddedBlobData() == Isolate::CurrentEmbeddedBlobData()"
    );
    OffHeapInstructionStream::free_off_heap_off_heap_instruction_stream(
        Isolate::current_embedded_blob_code(),
        Isolate::current_embedded_blob_code_size(),
        Isolate::current_embedded_blob_data(),
        Isolate::current_embedded_blob_data_size(),
    );
    CURRENT_EMBEDDED_BLOB_CODE.p().store(Ptr::null(), MEMORY_ORDER_RELAXED);
    CURRENT_EMBEDDED_BLOB_CODE_SIZE.p().store(0, MEMORY_ORDER_RELAXED);
    CURRENT_EMBEDDED_BLOB_DATA.p().store(Ptr::null(), MEMORY_ORDER_RELAXED);
    CURRENT_EMBEDDED_BLOB_DATA_SIZE.p().store(0, MEMORY_ORDER_RELAXED);
    *STICKY_EMBEDDED_BLOB_CODE.p().m() = Ptr::null();
    *STICKY_EMBEDDED_BLOB_CODE_SIZE.p().m() = 0;
    *STICKY_EMBEDDED_BLOB_DATA.p().m() = Ptr::null();
    *STICKY_EMBEDDED_BLOB_DATA_SIZE.p().m() = 0;
}

impl Isolate {
    pub unsafe fn current_embedded_blob_is_binary_embedded() -> bool {
        // In some situations, we must be able to rely on the embedded blob being
        // immortal immovable. This is the case if the blob is binary-embedded.
        // See blob lifecycle controls above for descriptions of when the current
        // embedded blob may change (e.g. in tests or mksnapshot). If the blob is
        // binary-embedded, it is immortal immovable.
        let code = CURRENT_EMBEDDED_BLOB_CODE.p().load(MEMORY_ORDER_RELAXED);
        if code.is_null() {
            return false;
        }
        code == default_embedded_blob_code()
    }

    pub unsafe fn set_embedded_blob(&self, code: Ptr<u8>, code_size: u32, data: Ptr<u8>, data_size: u32) {
        check_not_null!(code, c"(code) != nullptr");
        check_not_null!(data, c"(data) != nullptr");
        self.m().embedded_blob_code = code;
        self.m().embedded_blob_code_size = code_size;
        self.m().embedded_blob_data = data;
        self.m().embedded_blob_data_size = data_size;
        CURRENT_EMBEDDED_BLOB_CODE.p().store(code, MEMORY_ORDER_RELAXED);
        CURRENT_EMBEDDED_BLOB_CODE_SIZE.p().store(code_size, MEMORY_ORDER_RELAXED);
        CURRENT_EMBEDDED_BLOB_DATA.p().store(data, MEMORY_ORDER_RELAXED);
        CURRENT_EMBEDDED_BLOB_DATA_SIZE.p().store(data_size, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn clear_embedded_blob(&self) {
        check!(*ENABLE_EMBEDDED_BLOB_REFCOUNTING.p(), c"enable_embedded_blob_refcounting_");
        check_eq!(
            self.embedded_blob_code,
            Self::current_embedded_blob_code(),
            c"embedded_blob_code_ == CurrentEmbeddedBlobCode()"
        );
        check_eq!(
            self.embedded_blob_code,
            sticky_embedded_blob_code(),
            c"embedded_blob_code_ == StickyEmbeddedBlobCode()"
        );
        check_eq!(
            self.embedded_blob_data,
            Self::current_embedded_blob_data(),
            c"embedded_blob_data_ == CurrentEmbeddedBlobData()"
        );
        check_eq!(
            self.embedded_blob_data,
            sticky_embedded_blob_data(),
            c"embedded_blob_data_ == StickyEmbeddedBlobData()"
        );
        self.m().embedded_blob_code = Ptr::null();
        self.m().embedded_blob_code_size = 0;
        self.m().embedded_blob_data = Ptr::null();
        self.m().embedded_blob_data_size = 0;
        CURRENT_EMBEDDED_BLOB_CODE.p().store(Ptr::null(), MEMORY_ORDER_RELAXED);
        CURRENT_EMBEDDED_BLOB_CODE_SIZE.p().store(0, MEMORY_ORDER_RELAXED);
        CURRENT_EMBEDDED_BLOB_DATA.p().store(Ptr::null(), MEMORY_ORDER_RELAXED);
        CURRENT_EMBEDDED_BLOB_DATA_SIZE.p().store(0, MEMORY_ORDER_RELAXED);
        *STICKY_EMBEDDED_BLOB_CODE.p().m() = Ptr::null();
        *STICKY_EMBEDDED_BLOB_CODE_SIZE.p().m() = 0;
        *STICKY_EMBEDDED_BLOB_DATA.p().m() = Ptr::null();
        *STICKY_EMBEDDED_BLOB_DATA_SIZE.p().m() = 0;
    }

    /// These always return the same result as static methods above, but don't
    /// access the global atomic variable (and thus *might be* slightly faster).
    pub unsafe fn embedded_blob_code(&self) -> Ptr<u8> { self.embedded_blob_code }

    pub unsafe fn embedded_blob_code_size(&self) -> u32 { self.embedded_blob_code_size }

    pub unsafe fn embedded_blob_data(&self) -> Ptr<u8> { self.embedded_blob_data }

    pub unsafe fn embedded_blob_data_size(&self) -> u32 { self.embedded_blob_data_size }

    pub unsafe fn current_embedded_blob_code() -> Ptr<u8> { CURRENT_EMBEDDED_BLOB_CODE.p().load(MEMORY_ORDER_RELAXED) }

    pub unsafe fn current_embedded_blob_code_size() -> u32 {
        CURRENT_EMBEDDED_BLOB_CODE_SIZE.p().load(MEMORY_ORDER_RELAXED)
    }

    pub unsafe fn current_embedded_blob_data() -> Ptr<u8> { CURRENT_EMBEDDED_BLOB_DATA.p().load(MEMORY_ORDER_RELAXED) }

    pub unsafe fn current_embedded_blob_data_size() -> u32 {
        CURRENT_EMBEDDED_BLOB_DATA_SIZE.p().load(MEMORY_ORDER_RELAXED)
    }

    /// Returns a region from which it's possible to make pc-relative (short)
    /// calls/jumps to embedded builtins or empty region if there's no embedded
    /// blob or if pc-relative calls are not supported.
    pub unsafe fn get_short_builtins_call_region() -> AddressRegion {
        // Update calculations below if the assert fails.
        const { assert!(MAX_PC_RELATIVE_CODE_RANGE_IN_MB <= 4096) };
        if MAX_PC_RELATIVE_CODE_RANGE_IN_MB == 0 {
            // Return empty region if pc-relative calls/jumps are not supported.
            return AddressRegion::with_address(NULL_ADDRESS, 0);
        }
        let max_size: usize = usize::MAX;
        if MAX_PC_RELATIVE_CODE_RANGE_IN_MB * MB as usize > max_size {
            // The whole addressable space is reachable with pc-relative calls/jumps.
            return AddressRegion::with_address(NULL_ADDRESS, max_size);
        }
        let radius = MAX_PC_RELATIVE_CODE_RANGE_IN_MB * MB as usize;
        rt::dcheck!((Self::current_embedded_blob_code_size() as usize) < radius);
        let embedded_blob_code_start = Self::current_embedded_blob_code().raw() as usize;
        if embedded_blob_code_start == NULL_ADDRESS {
            // Return empty region if there's no embedded blob.
            return AddressRegion::with_address(NULL_ADDRESS, 0);
        }
        let embedded_blob_code_end =
            embedded_blob_code_start.wrapping_add(Self::current_embedded_blob_code_size() as usize);
        let region_start: usize = if embedded_blob_code_end > radius { embedded_blob_code_end - radius } else { 0 };
        let mut region_end = embedded_blob_code_start.wrapping_add(radius);
        if region_end < embedded_blob_code_start {
            region_end = usize::MAX;
        }
        AddressRegion::with_address(region_start, region_end.wrapping_sub(region_start))
    }

    /// Hashes bits of the Isolate that are relevant for embedded builtins. In
    /// particular, the embedded blob requires builtin InstructionStream object
    /// layout and the builtins constants table to remain unchanged from
    /// build-time.
    pub unsafe fn hash_isolate_for_embedded_blob(&self) -> usize {
        // DCHECK(builtins.is_initialized());
        // DCHECK(Builtins::AllBuiltinsAreIsolateIndependent());
        let mut hash = HASH_ISOLATE_FOR_EMBEDDED_BLOB_SEED;
        // Hash static entries of the roots table.
        hash = hash_combine_with_2_args(hash, Ptr::to(&mut true));
        hash = hash_combine(hash, Ptr::to(&mut (RootIndex::READ_ONLY_ROOTS_COUNT as i32)));
        // As many lines as before: heap snapshots print the number of one below.
        let mut i = RootIndex::FIRST_READ_ONLY_ROOT;
        while i as u16 <= RootIndex::LAST_READ_ONLY_ROOT as u16 {
            hash = hash_combine_with_2_args(crate::static_roots::AddressOf(i), hash.p());
            inc(i.p());
        }
        // Hash data sections of builtin code objects.
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = self.builtins().code(builtin);
            // DCHECK(Internals::has_heap_object_tag(code.ptr()));
            let code_ptr = Ptr::new(code.base.address() as *mut u8);
            // These static asserts ensure we don't miss relevant fields. We don't hash
            // instruction_start, but other data fields must remain the same.
            const { assert!(Code::END_OF_STRONG_FIELDS_OFFSET as i32 == Code::INSTRUCTION_START_OFFSET as i32) };
            const { assert!(Code::FLAGS_OFFSET_END as i32 + 1 == Code::INSTRUCTION_SIZE_OFFSET as i32) };
            const { assert!(Code::INSTRUCTION_SIZE_OFFSET_END as i32 + 1 == Code::METADATA_SIZE_OFFSET as i32) };
            const { assert!(Code::METADATA_SIZE_OFFSET_END as i32 + 1 == Code::INLINED_BYTECODE_SIZE_OFFSET as i32) };
            const { assert!(Code::INLINED_BYTECODE_SIZE_OFFSET_END as i32 + 1 == Code::OSR_OFFSET_OFFSET as i32) };
            const { assert!(Code::OSR_OFFSET_OFFSET_END as i32 + 1 == Code::HANDLER_TABLE_OFFSET_OFFSET as i32) };
            const { assert!(Code::HANDLER_TABLE_OFFSET_OFFSET_END as i32 + 1 == Code::UNWINDING_INFO_OFFSET_OFFSET as i32) };
            const { assert!(Code::UNWINDING_INFO_OFFSET_OFFSET_END as i32 + 1 == Code::CONSTANT_POOL_OFFSET_OFFSET as i32) };
            const { assert!(Code::CONSTANT_POOL_OFFSET_OFFSET_END as i32 + 1 == Code::CODE_COMMENTS_OFFSET_OFFSET as i32) };
            const { assert!(Code::CODE_COMMENTS_OFFSET_OFFSET_END as i32 + 1 == Code::JUMP_TABLE_INFO_OFFSET_OFFSET as i32) };
            const { assert!(Code::JUMP_TABLE_INFO_OFFSET_OFFSET_END as i32 + 1 == Code::PARAMETER_COUNT_OFFSET as i32) };
            const { assert!(Code::PARAMETER_COUNT_OFFSET_END as i32 + 1 == Code::BUILTIN_ID_OFFSET as i32) };
            const { assert!(Code::BUILTIN_ID_OFFSET_END as i32 + 1 == Code::UNALIGNED_SIZE as i32) };
            // Hash Code::flags field ignoring the Code::IsDisabledBuiltinField bit.
            // This bit is set for certain builtins during RO heap deserialization
            // and thus might differ from the default state.
            let mut flags = code.flags(RELAXED_LOAD);
            flags &= !<BitField<bool, 4, 1>>::MASK_BOOL;
            hash = hash_combine_with_2_args(hash, flags.p());
            // Proceed past the flags field.
            for j in START_OFFSET..Code::UNALIGNED_SIZE as i32 {
                hash = hash_combine_usize_2(hash, *code_ptr.offset(j as isize) as usize);
            }
            builtins::inc(builtin.p());
        }
        // The builtins constants table is also tightly tied to embedded builtins.
        hash =
            hash_combine_with_2_args(hash, Ptr::to(&mut self.heap.builtins_constants_table().ulength()).value_move());
        hash
    }
}

pub const HASH_ISOLATE_FOR_EMBEDDED_BLOB_SEED: usize = 0;

/// Proceed past the flags field.
pub const START_OFFSET: i32 = Code::INSTRUCTION_SIZE_OFFSET as i32;

rt::thread_local! { pub static G_CURRENT_PER_ISOLATE_THREAD_DATA: Ptr<PerIsolateThreadData>; }

rt::thread_local! { pub static G_CURRENT_ISOLATE: Ptr<Isolate>; }

impl Isolate {
    pub unsafe fn set_current(isolate: Ptr<Self>) { *G_CURRENT_ISOLATE.p().m() = isolate; }
}

/// A global counter for all generated Isolates, might overflow.
pub static ISOLATE_COUNTER: rt::Global<atomic<i32, __atomic_base<i32>>> = rt::Global::zeroed();

impl Isolate {
    /// Find the PerThread for this particular (isolate, thread) combination.
    /// If one does not yet exist, allocate a new one.
    pub unsafe fn find_or_allocate_per_thread_data_for_this_thread(&self) -> Ptr<PerIsolateThreadData> {
        let thread_id = ThreadId::current();
        let mut per_thread: Ptr<PerIsolateThreadData>;
        {
            let _lock_guard = rt::scoped(MutexGuard::new(self.thread_data_table_mutex.p()));
            per_thread = self.thread_data_table.lookup(thread_id);
            if per_thread.is_null() {
                if V8_FLAGS.adjust_os_scheduling_parameters.to_value() {
                    OS::adjust_scheduling_params();
                }
                per_thread = rt::new_at(
                    rt::operator_new(size_of::<PerIsolateThreadData>()).cast::<PerIsolateThreadData>(),
                    PerIsolateThreadData::new(self.p(), thread_id),
                );
                self.thread_data_table.insert(per_thread);
            }
            rt::dcheck!(self.thread_data_table.lookup(thread_id) == per_thread);
        }
        per_thread
    }

    /// Discard the PerThread for this particular (isolate, thread) combination
    /// If one does not yet exist, no-op.
    pub unsafe fn discard_per_thread_data_for_this_thread(&self) {
        let thread_id = ThreadId::try_get_current();
        if thread_id.is_valid() {
            // DCHECK_NE(thread_manager->mutex_owner.load(std::memory_order_relaxed), thread_id);
            let _lock_guard = rt::scoped(MutexGuard::new(self.thread_data_table_mutex.p()));
            let per_thread = self.thread_data_table.lookup(thread_id);
            if !per_thread.is_null() {
                rt::dcheck!(per_thread.thread_state.is_null());
                self.thread_data_table.remove(per_thread);
            }
        }
    }

    /// Find the PerThread for this particular (isolate, thread) combination
    /// If one does not yet exist, return null.
    pub unsafe fn find_per_thread_data_for_this_thread(&self) -> Ptr<PerIsolateThreadData> {
        let thread_id = ThreadId::current();
        self.find_per_thread_data_for_thread(thread_id)
    }

    /// Find the PerThread for given (isolate, thread) combination
    /// If one does not yet exist, return null.
    pub unsafe fn find_per_thread_data_for_thread(&self, thread_id: ThreadId) -> Ptr<PerIsolateThreadData> {
        let per_thread: Ptr<PerIsolateThreadData> = {
            let _lock_guard = rt::scoped(MutexGuard::new(self.thread_data_table_mutex.p()));
            self.thread_data_table.lookup(thread_id)
        };
        per_thread
    }

    pub unsafe fn initialize_once_per_process() { Heap::initialize_once_per_process(); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn iterate_with_thread_storage(&self, v: Ptr<RootVisitor>, thread_storage: Ptr<i8>) -> Ptr<i8> {
        let thread = thread_storage.cast::<ThreadLocalTop>();
        self.iterate_with_thread(v, thread);
        // Normally, ThreadLocalTop::topmost_script_having_context is visited weakly
        // but in order to simplify handling of frozen threads we just clear it.
        // Otherwise, we'd need to traverse the thread_storage again just to find this
        // one field.
        thread.m().topmost_script_having_context = <Tagged<contexts::Context>>::new();
        thread_storage.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn iterate_thread(&self, v: Ptr<ThreadVisitor>, t: Ptr<i8>) {
        let thread = t.cast::<ThreadLocalTop>();
        v.visit_thread(self.p(), thread);
    }

    pub unsafe fn iterate_with_thread(&self, v: Ptr<RootVisitor>, thread: Ptr<ThreadLocalTop>) {
        // Visit the roots from the top for a given thread.
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_object(thread.exception.p().cast()),
        );
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_object(thread.pending_message.p().cast()),
        );
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_object(thread.context.base.base.p()),
        );
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_object(thread.last_entered_context.base.base.p()),
        );
        let mut block = thread.try_catch_handler;
        while !block.is_null() {
            // TODO(3770): Make TryCatch::exception an Address (and message_obj too).
            v.dyn_visit_root_pointer(
                Root::StackRoots,
                Ptr::null(),
                FullObjectSlot::with_ptr(block.exception.p().raw() as usize),
            );
            v.dyn_visit_root_pointer(
                Root::StackRoots,
                Ptr::null(),
                FullObjectSlot::with_ptr(block.message_obj.p().raw() as usize),
            );
            block = block.next;
        }
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_ptr(self.continuation_preserved_embedder_data_address()),
        );
        v.dyn_visit_root_pointer(
            Root::StackRoots,
            Ptr::null(),
            FullObjectSlot::with_object(self.isolate_data_mut().active_suspender.base.base.p()),
        );
        // Iterate over pointers on native execution stack.
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        // The vector contains at least the active Wasm/JS stack:
        // DCHECK_GE(wasm_stacks.size(), 1);
        for stack in rt::each(self.wasm_stacks.begin_mut().__i, self.wasm_stacks.end_mut().__i) {
            stack.iterate(v, self.p(), thread);
        }
    }

    /// Administration
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        let current_t = self.thread_local_top_mut();
        self.iterate_with_thread(v, current_t);
    }

    pub unsafe fn register_try_catch_handler(&self, that: Ptr<TryCatch>) {
        self.thread_local_top_mut().m().try_catch_handler = that;
    }

    pub unsafe fn unregister_try_catch_handler(&self, that: Ptr<TryCatch>) {
        rt::dcheck!(self.thread_local_top_mut().try_catch_handler == that);
        self.thread_local_top_mut().m().try_catch_handler = that.next;
    }

    pub unsafe fn mark_try_catch_internal(that: Ptr<TryCatch>) { that.set_is_internal(true); }

    pub unsafe fn is_internal_try_catch(that: Ptr<TryCatch>) -> bool { that.is_internal() }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn stack_trace_string(&self) -> DirectHandle<crate::src::objects::string::String> {
        if self.stack_trace_nesting_level == 0 {
            self.m().stack_trace_nesting_level = self.stack_trace_nesting_level.wrapping_add(1);
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            StringStream::clear_mentioned_object_cache(self.p());
            let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
            self.m().incomplete_message = accumulator.p();
            self.print_stack_string_stream(
                accumulator.p(),
                PrintStackMode::PrintStackVerbose,
                AllowAllocation::new(true),
            );
            let stack_trace = accumulator.to_string(self.p());
            self.m().incomplete_message = Ptr::null();
            self.m().stack_trace_nesting_level = 0;
            stack_trace
        } else if self.stack_trace_nesting_level == 1 {
            self.m().stack_trace_nesting_level = self.stack_trace_nesting_level.wrapping_add(1);
            OS::print_error(c"\n\nAttempt to print stack while printing stack (double fault)\n".p(), rt::va!());
            OS::print_error(c"If you are lucky you may find a partial stack dump on stdout.\n\n".p(), rt::va!());
            self.incomplete_message.output_to_std_out();
            <DirectHandle<crate::src::objects::string::String>>::from_handle_internalized_string(
                self.factory().empty_string(),
            )
        } else {
            OS::abort()
        }
    }

    /// Stores a stack trace in a stack-allocated temporary buffer which will
    /// end up in the minidump for debugging purposes.
    #[inline(never)]
    pub unsafe fn push_stack_trace_and_die(
        &self,
        reason: Ptr<i8>,
        ptr1: Ptr<rt::c_void>,
        ptr2: Ptr<rt::c_void>,
        ptr3: Ptr<rt::c_void>,
        ptr4: Ptr<rt::c_void>,
        ptr5: Ptr<rt::c_void>,
        ptr6: Ptr<rt::c_void>,
    ) -> ! {
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &*PUSH_STACK_TRACE_AND_DIE_RECURSIVE.p(),
            true,
            MEMORY_ORDER_SEQ_CST,
        ) {
            PushStackTraceAndDieClosure { _empty: 0 }.call();
            rt::unreachable();
        }
        // Constructing the stack trace requires allocations and handles and is
        // therefore only supported on the main thread.
        check!(LocalHeap::current().is_main_thread(), c"LocalHeap::Current()->is_main_thread()");
        rt::local!(
            message = StackTraceFailureMessage::construct(
                self.p(),
                StackTraceMode::IncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        message.print();
        // Print an error message similar to hitting v8_fatal under
        // `v8::base::controlled_crashes_are_harmless()`, for fuzzers / Clusterfuzz but
        // also humans investigating externally reported crashes.
        OS::print_error(
            c"\n\n#\n# Safely terminating process due to hitting Isolate::PushStackTraceAndDie\n#\n".p(),
            rt::va!(),
        );
        // Give the embedder a chance to handle the fatal error.
        let callback = self.exception_behavior();
        if callback.is_some() {
            rt::known(callback)(c"Isolate::PushStackTraceAndDie".as_ptr(), reason.raw());
        }
        OS::abort()
    }
}

pub static PUSH_STACK_TRACE_AND_DIE_RECURSIVE: rt::Global<AtomicBool> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushStackTraceAndDieClosure {
    pub _empty: u8,
}

impl PushStackTraceAndDieClosure {
    #[inline]
    pub unsafe fn call(&self) {
        rt::debug_break();
        rt::trap();
    }
}

impl Isolate {
    /// Similar to the above but without collecting the stack trace.
    #[inline(never)]
    pub unsafe fn push_params_and_die(
        &self,
        reason: Ptr<i8>,
        ptr1: Ptr<rt::c_void>,
        ptr2: Ptr<rt::c_void>,
        ptr3: Ptr<rt::c_void>,
        ptr4: Ptr<rt::c_void>,
        ptr5: Ptr<rt::c_void>,
        ptr6: Ptr<rt::c_void>,
    ) -> ! {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                self.p(),
                StackTraceMode::DontIncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        message.print();
        // Print an error message similar to hitting v8_fatal under
        // `v8::base::controlled_crashes_are_harmless()`, for fuzzers / Clusterfuzz but
        // also humans investigating externally reported crashes.
        OS::print_error(
            c"\n\n#\n# Safely terminating process due to hitting Isolate::PushParamsAndDie\n#\n".p(),
            rt::va!(),
        );
        // Give the embedder a chance to handle the fatal error.
        let callback = self.exception_behavior();
        if callback.is_some() {
            rt::known(callback)(c"Isolate::PushParamsAndDie".as_ptr(), reason.raw());
        }
        OS::abort()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Like push_stack_trace_and_die but uses dump_without_crashing to continue
    /// execution.
    #[inline(never)]
    pub unsafe fn push_stack_trace_and_continue(
        &self,
        ptr1: Ptr<rt::c_void>,
        ptr2: Ptr<rt::c_void>,
        ptr3: Ptr<rt::c_void>,
        ptr4: Ptr<rt::c_void>,
        ptr5: Ptr<rt::c_void>,
        ptr6: Ptr<rt::c_void>,
    ) {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                self.p(),
                StackTraceMode::IncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        message.print();
        V8::get_current_platform().dyn_dump_without_crashing();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Like push_params_and_die but uses dump_without_crashing to continue
    /// execution.
    #[inline(never)]
    pub unsafe fn push_params_and_continue(
        &self,
        ptr1: Ptr<rt::c_void>,
        ptr2: Ptr<rt::c_void>,
        ptr3: Ptr<rt::c_void>,
        ptr4: Ptr<rt::c_void>,
        ptr5: Ptr<rt::c_void>,
        ptr6: Ptr<rt::c_void>,
    ) {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                self.p(),
                StackTraceMode::DontIncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        message.print();
        V8::get_current_platform().dyn_dump_without_crashing();
    }
}

impl StackTraceFailureMessage {
    #[inline(never)]
    pub unsafe fn print(&self) {
        // Print the details of this failure message object, including its own address
        // to force stack allocation.
        OS::print_error(c"Stacktrace:\n    ptr0=%p\n    ptr1=%p\n    ptr2=%p\n    ptr3=%p\n    ptr4=%p\n    ptr5=%p\n    failure_message_object=%p\n%s".p(), rt::va!(Ptr::new(rt::load_volatile(self.ptrs[0].p()) as *mut rt::c_void), Ptr::new(rt::load_volatile(self.ptrs[1].p()) as *mut rt::c_void), Ptr::new(rt::load_volatile(self.ptrs[2].p()) as *mut rt::c_void), Ptr::new(rt::load_volatile(self.ptrs[3].p()) as *mut rt::c_void), Ptr::new(rt::load_volatile(self.ptrs[4].p()) as *mut rt::c_void), Ptr::new(rt::load_volatile(self.ptrs[5].p()) as *mut rt::c_void), self.p(), self.js_stack_trace[0].p()));
    }

    pub unsafe fn construct_usize(
        &self,
        isolate: Ptr<Isolate>,
        mode: StackTraceMode,
        ptrs: Ptr<usize>,
        ptrs_count: usize,
    ) {
        self.m().start_marker = Self::START_MARKER;
        self.m().isolate = isolate;
        self.m().ptrs = [0; 64];
        self.m().middle_marker = Self::MIDDLE_MARKER;
        self.m().code_objects = [0; 4];
        self.m().js_stack_trace = [0; Self::STACKTRACE_BUFFER_SIZE as usize];
        self.m().end_marker = Self::END_MARKER;
        let ptrs_size: usize = arraysize!(self.ptrs).min(ptrs_count);
        copy::<_, _, usize>(ptrs, ptrs.add(ptrs_size), self.ptrs[0].p());
        if matches!(mode, StackTraceMode::IncludeStackTrace) {
            // Write a stracktrace into the {js_stack_trace} buffer.
            let buffer_length: usize = arraysize!(self.js_stack_trace);
            let mut fixed = FixedStringAllocator::new(self.js_stack_trace[0].p(), (buffer_length - 1) as u32);
            let mut accumulator = StringStream::new(fixed.p().cast(), ObjectPrintMode::PrintObjectConcise);
            self.isolate.print_stack_string_stream(
                accumulator.p(),
                PrintStackMode::PrintStackVerbose,
                AllowAllocation::new(false),
            );
            // Keeping a reference to the last code objects to increase likelihood that
            // they get included in the minidump.
            let code_objects_length: usize = arraysize!(self.code_objects);
            let mut i: usize = 0;
            rt::local!(it = StackFrameIterator::construct(self.isolate));
            while !it.done() && i < code_objects_length {
                *self
                    .code_objects
                    .p()
                    .cast::<usize>()
                    .add({
                        let v = i;
                        i += 1;
                        v
                    })
                    .m() = it.frame().unchecked_code().base.ptr();
                it.advance();
            }
        }
    }
}

pub unsafe fn is_builtin_function(isolate: Ptr<Isolate>, object: TaggedHeapObject, builtin: Builtin) -> bool {
    if !is_js_function_heap_object(object) {
        return false;
    }
    let function = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(object);
    // Currently we have to use full pointer comparison here as builtin Code
    // objects are still inside the sandbox while runtime-generated Code objects
    // are in trusted space.
    function
        .code(IsolateForSandbox::from_isolate(isolate))
        .base
        .base
        .safe_equals(isolate.builtins().code(builtin).base.base)
}

/// Check if the function is one of the known async function or
/// async generator fulfill handlers.
pub unsafe fn is_builtin_async_fulfill_handler(isolate: Ptr<Isolate>, object: TaggedHeapObject) -> bool {
    is_builtin_function(isolate, object, builtin::AsyncFunctionAwaitResolveClosure)
        || is_builtin_function(isolate, object, builtin::AsyncGeneratorAwaitResolveClosure)
        || is_builtin_function(isolate, object, builtin::AsyncGeneratorYieldWithAwaitResolveClosure)
}

/// Check if the function is one of the known async function or
/// async generator fulfill handlers.
pub unsafe fn is_builtin_async_reject_handler(isolate: Ptr<Isolate>, object: TaggedHeapObject) -> bool {
    is_builtin_function(isolate, object, builtin::AsyncFunctionAwaitRejectClosure)
        || is_builtin_function(isolate, object, builtin::AsyncGeneratorAwaitRejectClosure)
}

/// Check if the function is one of the known builtin rejection handlers that
/// rethrows the exception instead of catching it.
pub unsafe fn is_builtin_forwarding_reject_handler(isolate: Ptr<Isolate>, object: TaggedHeapObject) -> bool {
    if is_builtin_function(isolate, object, builtin::PromiseCatchFinally)
        || is_builtin_function(isolate, object, builtin::AsyncFromSyncIteratorCloseSyncAndRethrow)
    {
        return true;
    }
    if is_builtin_function(isolate, object, builtin::WasmReject) {
        return true;
    }
    false
}

pub unsafe fn try_get_async_generator(
    isolate: Ptr<Isolate>,
    reaction: DirectHandle<PromiseReaction>,
) -> MaybeHandle<JSGeneratorObject> {
    let fulfill_handler = reaction.fulfill_handler().base;
    if is_js_generator_object_heap_object(fulfill_handler) {
        return MaybeHandle::from_handle(handle::<_, Handle_2<JSGeneratorObject>>(
            cast::<JSGeneratorObject, HeapObject, _, Tagged<JSGeneratorObject>>(fulfill_handler),
            isolate,
        ));
    }
    // Check if the {reaction} has one of the known async function or
    // async generator continuations as its fulfill handler.
    if is_builtin_async_fulfill_handler(isolate, fulfill_handler) {
        // Now peek into the handlers' AwaitContext to get to
        // the JSGeneratorObject for the async function.
        let context = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(fulfill_handler).context();
        let generator_object = Handle_2::with_object(
            cast::<JSGeneratorObject, HeapObject, _, Tagged<JSGeneratorObject>>(context.extension()),
            isolate,
        );
        return MaybeHandle::from_handle(generator_object);
    }
    MaybeHandle::new()
}

pub unsafe fn try_get_wasm_suspender(
    isolate: Ptr<Isolate>,
    handler: TaggedHeapObject,
) -> MaybeDirectHandle<WasmSuspenderObject> {
    // Check if the {handler} is WasmResume.
    if is_builtin_function(isolate, handler, builtin::WasmResume) {
        // Now peek into the handlers' AwaitContext to get to
        // the JSGeneratorObject for the async function.
        let shared = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(handler).shared();
        if shared.has_wasm_resume_data() {
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                WasmSuspenderObject,
                _,
                Handle_2<WasmSuspenderObject>,
            >(
                trusted_cast::<WasmSuspenderObject, WasmSuspenderObject, _, Tagged<WasmSuspenderObject>>(
                    shared.wasm_resume_data().trusted_suspender(IsolateForSandbox::from_isolate(isolate)),
                ),
                isolate,
            ));
        }
    }
    MaybeDirectHandle::new()
}

pub unsafe fn get_generator_bytecode_offset(generator_object: DirectHandle<JSGeneratorObject>) -> i32 {
    // The stored bytecode offset is relative to a different base than what
    // is used in the source position table, hence the subtraction.
    Smi::to_int(generator_object.input_or_debug_pos()).wrapping_sub(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteBuilder {
    pub isolate: Ptr<Isolate>,
    pub mode: FrameSkipMode,
    pub index: u32,
    pub limit: u32,
    pub caller: Handle<Object>,
    pub skip_next_frame: bool,
    pub skipped_prev_frame: bool,
    pub encountered_strict_function: bool,
    pub elements: Handle_2<FixedArray>,
}

impl CallSiteBuilder {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, mode: FrameSkipMode, limit: u32, caller: Handle<Object>) {
        self.m().isolate = isolate;
        self.m().mode = mode;
        self.m().index = 0;
        self.m().limit = limit;
        self.m().caller = caller;
        self.m().skip_next_frame = !matches!(mode, FrameSkipMode::SKIP_NONE);
        self.m().skipped_prev_frame = false;
        self.m().encountered_strict_function = false;
        self.m().elements = Handle_2::<FixedArray>::new();
        rt::dcheck!(
            !matches!(self.mode, FrameSkipMode::SKIP_UNTIL_SEEN)
                || crate::src::objects::heap_object::is_js_function(self.caller.deref_object())
        );
        // Modern web applications are usually built with multiple layers of
        // framework and library code, and stack depth tends to be more than
        // a dozen frames, so we over-allocate a bit here to avoid growing
        // the elements array in the common case.
        self.m().elements = isolate.factory().new_fixed_array(
            (CallSiteInfoFields::Count as u32).wrapping_mul(self.limit.min(64)),
            AllocationType::Young,
            AllocationHint::new(),
        );
    }

    #[inline]
    pub unsafe fn set_prev_frame_as_construct_call(&self) {
        if self.skipped_prev_frame {
            return;
        }
        rt::dcheck!(self.index > 0);
        let base_index = self.index.wrapping_sub(1).wrapping_mul(CallSiteInfoFields::Count as u32) as i32;
        let flags = Smi::to_int(self.elements.get(base_index.wrapping_add(CallSiteInfoFields::Flags as i32) as u32));
        if (flags & CallSiteInfoFlag::IsWasm as i32) as u32 != 0 {
            return;
        }
        self.elements.set(
            base_index.wrapping_add(CallSiteInfoFields::Flags as i32) as u32,
            Smi::from_int(flags | CallSiteInfoFlag::IsConstructor as i32),
        );
    }

    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        if self.full() {
            return false;
        }
        if summary.is_wasm() {
            self.append_wasm_frame(summary.as_wasm());
            return true;
        }
        if summary.is_wasm_inlined() {
            self.append_wasm_inlined_frame(summary.as_wasm_inlined());
            return true;
        }
        if summary.is_builtin() {
            self.append_builtin_frame(summary.as_builtin());
            return true;
        }
        self.append_java_script_frame(summary.as_java_script());
        true
    }

    #[inline]
    pub unsafe fn append_async_frame(&self, generator_object: DirectHandle<JSGeneratorObject>) {
        let function = <DirectHandle<JSFunction>>::with_object(generator_object.function(), self.isolate);
        if !self.is_visible_in_stack_trace(function) {
            self.m().skipped_prev_frame = true;
            return;
        }
        let mut flags = CallSiteInfoFlag::IsAsync as i32;
        if self.is_strict_frame(function) {
            flags |= CallSiteInfoFlag::IsStrict as i32;
        }
        let receiver = DirectHandle::<JSAny, Handle<JSAny>>::with_object(generator_object.receiver(), self.isolate);
        let code = <DirectHandle<BytecodeArray>>::with_object(
            function.shared().get_bytecode_array_isolate(self.isolate),
            self.isolate,
        );
        let offset = get_generator_bytecode_offset(generator_object);
        self.append_frame(
            DirectHandle::from_direct_handle_js_any(receiver),
            DirectHandleSmiJSFunction::from_direct_handle_js_function(function),
            DirectHandleCode::from_direct_handle_bytecode_array(code),
            offset,
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_promise_combinator_frame(
        &self,
        element_function: DirectHandle<JSFunction>,
        combinator: DirectHandle<JSFunction>,
    ) {
        if !self.is_visible_in_stack_trace(combinator) {
            self.m().skipped_prev_frame = true;
            return;
        }
        let flags = CallSiteInfoFlag::IsAsync as i32 | CallSiteInfoFlag::IsSourcePositionComputed as i32;
        let receiver =
            <DirectHandle<JSFunction>>::with_object(combinator.native_context().promise_function(), self.isolate);
        let code = <DirectHandle<Code>>::with_object(
            combinator.code(IsolateForSandbox::from_isolate(self.isolate)),
            self.isolate,
        );
        // TODO(mmarchini) save Promises list from the Promise combinator

        // We store the offset of the promise into the element function's
        // hash field for element callbacks.
        let promise_index = Smi::to_int(
            cast::<JSReceiver, JSFunction, _, DirectHandle<JSReceiver>>(element_function).get_identity_hash(),
        )
        .wrapping_sub(1);
        self.append_frame(
            DirectHandle::from_direct_handle_js_function(receiver),
            DirectHandleSmiJSFunction::from_direct_handle_js_function(combinator),
            DirectHandleCode::from_direct_handle_code(code),
            promise_index,
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_java_script_frame(&self, summary: Ptr<JavaScriptFrameSummary>) {
        // Filter out internal frames that we do not want to show.
        if !self.is_visible_in_stack_trace(DirectHandle::from_handle(summary.function())) {
            self.m().skipped_prev_frame = true;
            return;
        }
        let mut flags: i32 = 0;
        let function = <DirectHandle<JSFunction>>::from_handle(summary.function());
        if self.is_strict_frame(function) {
            flags |= CallSiteInfoFlag::IsStrict as i32;
        }
        if summary.is_constructor() {
            flags |= CallSiteInfoFlag::IsConstructor as i32;
        }
        self.append_frame(
            DirectHandle::from_handle(cast::<UnionStringHole, Object, _, Handle<UnionStringHole>>(summary.receiver())),
            DirectHandleSmiJSFunction::from_direct_handle_js_function(function),
            DirectHandleCode::from_handle_code_union(handle(summary.abstract_code().to_union_type(), self.isolate)),
            summary.code_offset(),
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_wasm_frame(&self, summary: Ptr<WasmFrameSummary>) {
        if !matches!(summary.code().kind(), WasmCodeKind::WasmFunction) {
            return;
        }
        let instance = summary.wasm_instance();
        let flags = CallSiteInfoFlag::IsWasm as i32;
        let code = <DirectHandle<Undefined>>::from_handle(self.isolate.factory().undefined_value());
        self.append_frame(
            DirectHandle::from_direct_handle_wasm_instance_object(instance),
            DirectHandleSmiJSFunction::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(summary.function_index() as i32),
                self.isolate,
            )),
            DirectHandleCode::from_direct_handle_undefined(code),
            summary.code_offset(),
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_wasm_inlined_frame(&self, summary: Ptr<WasmInlinedFrameSummary>) {
        let code = <DirectHandle<Undefined>>::from_handle(self.isolate.factory().undefined_value());
        let flags = CallSiteInfoFlag::IsWasm as i32;
        self.append_frame(
            DirectHandle::from_direct_handle_wasm_instance_object(summary.wasm_instance()),
            DirectHandleSmiJSFunction::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(summary.function_index() as i32),
                self.isolate,
            )),
            DirectHandleCode::from_direct_handle_undefined(code),
            summary.code_offset(),
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_builtin_frame(&self, summary: Ptr<BuiltinFrameSummary>) {
        let builtin = summary.builtin();
        let code = <DirectHandle<Code>>::from_handle(self.isolate.builtins().code_handle(builtin));
        let function = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(builtin), self.isolate);
        let flags = CallSiteInfoFlag::IsBuiltin as i32;
        self.append_frame(
            DirectHandle::from_handle(cast::<UnionStringHole, Object, _, Handle<UnionStringHole>>(summary.receiver())),
            DirectHandleSmiJSFunction::from_direct_handle_smi(function),
            DirectHandleCode::from_direct_handle_code(code),
            summary.code_offset(),
            flags,
        );
    }

    #[inline]
    pub unsafe fn full(&self) -> bool { self.index >= self.limit }

    #[inline]
    pub unsafe fn build(&self) -> Handle_2<FixedArray> {
        FixedArray::right_trim_or_empty_handle(
            self.isolate,
            self.elements,
            (CallSiteInfoFields::Count as u32).wrapping_mul(self.index),
        )
    }

    /// Poison stack frames below the first strict mode frame.
    /// The stack trace API should not expose receivers and function
    /// objects on frames deeper than the top-most one with a strict mode
    /// function.
    #[inline]
    pub unsafe fn is_strict_frame(&self, function: DirectHandle<JSFunction>) -> bool {
        if !self.encountered_strict_function {
            self.m().encountered_strict_function =
                is_strict(function.shared().language_mode()) || function.shared().is_api_function();
        }
        self.encountered_strict_function
    }

    /// Determines whether the given stack frame should be displayed in a stack
    /// trace.
    #[inline]
    pub unsafe fn is_visible_in_stack_trace(&self, function: DirectHandle<JSFunction>) -> bool {
        self.should_include_frame(function)
            && self.is_not_hidden(function)
            && function.native_context().has_same_security_token_as(self.isolate.raw_native_context())
    }

    /// This mechanism excludes a number of uninteresting frames from the stack
    /// trace. This can be be the first frame (which will be a builtin-exit frame
    /// for the error constructor builtin) or every frame until encountering a
    /// user-specified function.
    #[inline]
    pub unsafe fn should_include_frame(&self, function: DirectHandle<JSFunction>) -> bool {
        match self.mode {
            FrameSkipMode::SKIP_NONE => true,
            FrameSkipMode::SKIP_FIRST => {
                if !self.skip_next_frame {
                    return true;
                }
                self.m().skip_next_frame = false;
                false
            }
            FrameSkipMode::SKIP_UNTIL_SEEN => {
                if self.skip_next_frame && function.deref().base.base.eq(self.caller.deref_object().base) {
                    self.m().skip_next_frame = false;
                    return false;
                }
                !self.skip_next_frame
            }
        }
    }

    #[inline]
    pub unsafe fn is_not_hidden(&self, function: DirectHandle<JSFunction>) -> bool {
        // TODO(szuend): Remove this check once the flag is enabled
        //               by default.
        if !V8_FLAGS.experimental_stack_trace_frames.to_value() && function.shared().is_api_function() {
            return false;
        }
        // Functions defined not in user scripts are not visible unless directly
        // exposed, in which case the native flag is set.
        // The --builtins-in-stack-traces command line flag allows including
        // internal call sites in the stack trace for debugging purposes.
        if !V8_FLAGS.builtins_in_stack_traces.to_value() && !function.shared().is_user_java_script() {
            return function.shared().native() || function.shared().is_api_function();
        }
        true
    }

    /// Store a deferred entry for a baseline frame.
    /// Stores the Code + raw PC offset; bytecode offset resolution
    /// happens lazily in expand_deferred_frames().
    #[inline]
    pub unsafe fn append_deferred_frame(&self, frame: Ptr<JavaScriptFrame>, deferred_flag: i32) -> bool {
        if self.full() {
            return false;
        }
        let function = <DirectHandle<JSFunction>>::with_object(frame.function(), self.isolate);
        if !self.is_visible_in_stack_trace(function) {
            self.m().skipped_prev_frame = true;
            return true;
        }
        let mut flags = deferred_flag;
        if self.is_strict_frame(function) {
            flags |= CallSiteInfoFlag::IsStrict as i32;
        }
        if frame.is_constructor() {
            flags |= CallSiteInfoFlag::IsConstructor as i32;
        }
        let code = frame.lookup_code();
        let pc_offset = frame.pc().wrapping_sub(code.instruction_start()) as i32;
        self.append_frame(
            DirectHandle::from_handle(cast::<UnionStringHole, Object, _, Handle<UnionStringHole>>(handle::<
                _,
                Handle<Object>,
            >(
                frame.receiver(),
                self.isolate,
            ))),
            DirectHandleSmiJSFunction::from_direct_handle_js_function(function),
            DirectHandleCode::from_handle_code(handle(code, self.isolate)),
            pc_offset,
            flags,
        );
        true
    }

    #[inline]
    pub unsafe fn append_frame(
        &self,
        mut receiver_or_instance: DirectHandle<UnionStringHole, Handle<UnionStringHole>>,
        function: DirectHandleSmiJSFunction,
        code_obj: DirectHandleCode,
        offset: i32,
        flags: i32,
    ) {
        // DCHECK(!is_the_hole(*receiver_or_instance));
        if is_tdz_hole_object(receiver_or_instance.deref().base) {
            // TODO(jgruber): Fix all cases in which frames give us a hole value
            // (e.g. the receiver in RegExp constructor frames).
            receiver_or_instance = DirectHandle::<UnionStringHole, Handle<UnionStringHole>>::from_handle_undefined(
                self.isolate.factory().undefined_value(),
            );
        }
        let base_index = self.index.wrapping_mul(CallSiteInfoFields::Count as u32) as i32;
        // Set the last field first and grow the array if needed.
        const { assert!(CallSiteInfoFields::Flags as i32 == CallSiteInfoFields::Count as i32 - 1) };
        self.m().elements = FixedArray::set_and_grow_smi_handle(
            self.isolate,
            self.elements,
            base_index.wrapping_add(CallSiteInfoFields::Flags as i32) as u32,
            Smi::from_int(flags),
        );
        self.elements.set_value(
            base_index.wrapping_add(CallSiteInfoFields::Receiver as i32) as u32,
            receiver_or_instance.deref().base,
            DEFAULT_MODE,
        );
        self.elements.set_value(
            base_index.wrapping_add(CallSiteInfoFields::Function as i32) as u32,
            function.deref().base,
            DEFAULT_MODE,
        );
        let mut code = <DirectHandle<Code>>::new();
        if try_cast_direct_handle_union::<_, _, TaggedHeapObject, CastTraitsCode>(code_obj, code.p()) {
            self.elements.set_value(
                (base_index + CallSiteInfoFields::Code as i32) as u32,
                TaggedObject::from_tagged_impl(code.wrapper().base.base),
                DEFAULT_MODE,
            );
        } else {
            let mut bytecode = <DirectHandle<BytecodeArray>>::new();
            if try_cast_direct_handle_union::<_, _, TaggedHeapObject, CastTraitsBytecodeArray>(code_obj, bytecode.p()) {
                self.elements.set_value(
                    (base_index + CallSiteInfoFields::Code as i32) as u32,
                    TaggedObject::from_tagged_impl(bytecode.wrapper().base.base),
                    DEFAULT_MODE,
                );
            } else {
                self.elements.set_value(
                    (base_index + CallSiteInfoFields::Code as i32) as u32,
                    TaggedObject::from_tagged_impl(self.isolate.factory().undefined_value().deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        self.elements.set(base_index.wrapping_add(CallSiteInfoFields::Offset as i32) as u32, Smi::from_int(offset));
        self.m().index = self.index.wrapping_add(1);
        self.m().skipped_prev_frame = false;
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn capture_async_stack_trace_js_promise(
    isolate: Ptr<Isolate>,
    mut promise: DirectHandle<JSPromise>,
    builder: Ptr<CallSiteBuilder>,
) {
    while !builder.full() {
        // Check that the {promise} is not settled.
        if !matches!(promise.status(), PromiseState::Pending) {
            return;
        }
        // Check that we have exactly one PromiseReaction on the {promise}.
        if !is_promise_reaction(promise.reactions()) {
            return;
        }
        let reaction = <DirectHandle<PromiseReaction>>::with_object(
            cast::<PromiseReaction, Object, _, Tagged<PromiseReaction>>(promise.reactions()),
            isolate,
        );
        if !is_smi_object(reaction.next().base) {
            return;
        }
        let mut generator_object = Handle_2::<JSGeneratorObject>::new();
        if try_get_async_generator(isolate, reaction).to_handle(generator_object.p()) {
            check!(generator_object.is_suspended(), c"generator_object->is_suspended()");
            // Append async frame corresponding to the {generator_object}.
            builder.append_async_frame(DirectHandle::from_handle(generator_object));
            // Try to continue from here.
            if is_js_async_function_object(generator_object.deref().base) {
                let async_function_object =
                    cast::<JSAsyncFunctionObject, JSGeneratorObject, _, Handle_2<JSAsyncFunctionObject>>(
                        generator_object,
                    );
                promise =
                    direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(async_function_object.promise(), isolate);
            } else {
                let async_generator_object =
                    cast::<JSAsyncGeneratorObject, JSGeneratorObject, _, Handle_2<JSAsyncGeneratorObject>>(
                        generator_object,
                    );
                if is_undefined(async_generator_object.queue().base) {
                    return;
                }
                let async_generator_request = <DirectHandle<AsyncGeneratorRequest>>::with_object(
                    cast::<
                        AsyncGeneratorRequest,
                        Union<AsyncGeneratorRequest, Undefined>,
                        _,
                        Tagged<AsyncGeneratorRequest>,
                    >(async_generator_object.queue()),
                    isolate,
                );
                promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                    cast::<JSPromise, JSPromise, _, Tagged<JSPromise>>(async_generator_request.promise()),
                    isolate,
                );
            }
        } else if is_builtin_function(
            isolate,
            reaction.fulfill_handler().base,
            builtin::PromiseAllResolveElementClosure,
        ) {
            let function = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(reaction.fulfill_handler()),
                isolate,
            );
            let context = <DirectHandle<contexts::Context>>::with_object(function.context(), isolate);
            let combinator = <DirectHandle<JSFunction>>::with_object(context.native_context().promise_all(), isolate);
            builder.append_promise_combinator_frame(function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.all() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = <DirectHandle<PromiseCapability>>::with_object(
                cast::<PromiseCapability, Object, _, Tagged<PromiseCapability>>(context.get_no_cell(index)),
                isolate,
            );
            if !is_js_promise_heap_object(capability.promise().base) {
                return;
            }
            promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                cast::<JSPromise, Union<JSReceiver, Undefined>, _, Tagged<JSPromise>>(capability.promise()),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            reaction.fulfill_handler().base,
            builtin::PromiseAllSettledResolveElementClosure,
        ) {
            let function = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(reaction.fulfill_handler()),
                isolate,
            );
            let context = <DirectHandle<contexts::Context>>::with_object(function.context(), isolate);
            let combinator =
                <DirectHandle<JSFunction>>::with_object(context.native_context().promise_all_settled(), isolate);
            builder.append_promise_combinator_frame(function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.allSettled() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = <DirectHandle<PromiseCapability>>::with_object(
                cast::<PromiseCapability, Object, _, Tagged<PromiseCapability>>(context.get_no_cell(index)),
                isolate,
            );
            if !is_js_promise_heap_object(capability.promise().base) {
                return;
            }
            promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                cast::<JSPromise, Union<JSReceiver, Undefined>, _, Tagged<JSPromise>>(capability.promise()),
                isolate,
            );
        } else if is_builtin_function(isolate, reaction.reject_handler().base, builtin::PromiseAnyRejectElementClosure)
        {
            let function = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(reaction.reject_handler()),
                isolate,
            );
            let context = <DirectHandle<contexts::Context>>::with_object(function.context(), isolate);
            let combinator = <DirectHandle<JSFunction>>::with_object(context.native_context().promise_any(), isolate);
            builder.append_promise_combinator_frame(function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.any() reject element context to
            // find the promise capability that's being resolved when any of
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ANY_REJECT_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = <DirectHandle<PromiseCapability>>::with_object(
                cast::<PromiseCapability, Object, _, Tagged<PromiseCapability>>(context.get_no_cell(index)),
                isolate,
            );
            if !is_js_promise_heap_object(capability.promise().base) {
                return;
            }
            promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                cast::<JSPromise, Union<JSReceiver, Undefined>, _, Tagged<JSPromise>>(capability.promise()),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            reaction.fulfill_handler().base,
            builtin::PromiseCapabilityDefaultResolve,
        ) {
            let function = <DirectHandle<JSFunction>>::with_object(
                cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(reaction.fulfill_handler()),
                isolate,
            );
            let context = <DirectHandle<contexts::Context>>::with_object(function.context(), isolate);
            let promise_or_undefined = context.get_no_cell(PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32);
            if !try_cast_direct_handle::<
                _,
                _,
                _,
                _,
                TaggedObject,
                CastTraitsImpl<JSPromise>,
                CastTraitsJSPromise,
                CastTraitsJSPromise,
                (),
                _,
                _,
            >(
                direct_handle_tagged::<Object, _, Handle<Object>>(promise_or_undefined, isolate), promise.p()
            ) {
                rt::dcheck!(is_undefined_object(promise_or_undefined));
                return;
            }
        } else {
            let mut suspender = <DirectHandle<WasmSuspenderObject>>::new();
            if try_get_wasm_suspender(isolate, reaction.fulfill_handler().base).to_handle(suspender.p()) {
                let _cmp = !suspender.stack().is_null();
                rt::check!(_cmp, v8_fatal, c"suspender->stack() != nullptr");
                let _cmp = matches!(suspender.stack().jmpbuf().state, StackState::Suspended);
                rt::check!(_cmp, v8_fatal, c"suspender->stack()->jmpbuf()->state == wasm::JumpBuffer::Suspended");
                {
                    rt::local!(it = StackFrameIterator::construct_with_stack(isolate, suspender.stack()));
                    while !it.done() {
                        let frame = it.frame();
                        if frame.is_wasm() {
                            rt::local!(summaries, FrameSummaries);
                            CommonFrame::cast(frame).dyn_summarize(summaries, AllowAllocation::new(true));
                            let _summaries = rt::guard(summaries);
                            let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                                summaries.frames.p(),
                            );
                            let begin = range.begin_2();
                            let end = range.end_2();
                            while ne(begin, end) {
                                'next: {
                                    let summary = begin.deref();
                                    if !summary
                                        .native_context()
                                        .has_same_security_token_as(isolate.raw_native_context())
                                    {
                                        break 'next;
                                    }
                                    if !builder.visit(summary) {
                                        return;
                                    }
                                }
                                begin.inc();
                            }
                        }
                        it.advance();
                    }
                }
                let promise_obj = TaggedObject::from_tagged_impl(suspender.promise().base.base);
                if is_js_promise(promise_obj) {
                    promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                        cast::<JSPromise, Object, _, Tagged<JSPromise>>(promise_obj),
                        isolate,
                    );
                } else {
                    return;
                }
            } else {
                // We have some generic promise chain here, so try to
                // continue with the chained promise on the reaction
                // (only works for native promise chains).
                let promise_or_capability =
                    Handle_2::<HeapObject>::with_object_heap_object(reaction.promise_or_capability().base, isolate);
                if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                    promise =
                        <DirectHandle<JSPromise>>::from_handle(cast::<JSPromise, HeapObject, _, Handle_2<JSPromise>>(
                            promise_or_capability,
                        ));
                } else if is_promise_capability_heap_object(promise_or_capability.deref_heap_object()) {
                    let capability =
                        cast::<PromiseCapability, HeapObject, _, Handle_2<PromiseCapability>>(promise_or_capability);
                    if !is_js_promise_heap_object(capability.promise().base) {
                        return;
                    }
                    promise = direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                        cast::<JSPromise, Union<JSReceiver, Undefined>, _, Tagged<JSPromise>>(capability.promise()),
                        isolate,
                    );
                } else {
                    // Otherwise the {promise_or_capability} must be undefined here.
                    check!(
                        is_undefined(promise_or_capability.deref_heap_object()),
                        c"IsUndefined(*promise_or_capability)"
                    );
                    return;
                }
            }
        }
    }
}

pub unsafe fn try_get_current_task_promise(isolate: Ptr<Isolate>) -> MaybeDirectHandle<JSPromise> {
    let current_microtask = Handle::<Object>::from_handle(isolate.factory().current_microtask());
    if is_promise_reaction_job_task(current_microtask.deref_object()) {
        let promise_reaction_job_task =
            cast::<PromiseReactionJobTask, Object, _, Handle_2<PromiseReactionJobTask>>(current_microtask);
        // Check if the {reaction} has one of the known async function or
        // async generator continuations as its fulfill handler.
        let mut generator_object = <Tagged<JSGeneratorObject>>::new();
        if is_js_generator_object_heap_object(promise_reaction_job_task.handler().base) {
            generator_object = cast::<JSGeneratorObject, UnionJSFunction, _, Tagged<JSGeneratorObject>>(
                promise_reaction_job_task.handler(),
            );
        } else if is_builtin_async_fulfill_handler(isolate, promise_reaction_job_task.handler().base)
            || is_builtin_async_reject_handler(isolate, promise_reaction_job_task.handler().base)
        {
            // Now peek into the handlers' AwaitContext to get to
            // the JSGeneratorObject for the async function.
            let context =
                cast::<JSFunction, UnionJSFunction, _, Tagged<JSFunction>>(promise_reaction_job_task.handler())
                    .context();
            generator_object = cast::<JSGeneratorObject, HeapObject, _, Tagged<JSGeneratorObject>>(context.extension());
        }
        if !generator_object.base.is_null() {
            if generator_object.is_executing() {
                if is_js_async_function_object(generator_object.base) {
                    let async_function_object =
                        cast::<JSAsyncFunctionObject, JSGeneratorObject, _, Tagged<JSAsyncFunctionObject>>(
                            generator_object,
                        );
                    let promise = <DirectHandle<JSPromise>>::with_object(async_function_object.promise(), isolate);
                    return MaybeDirectHandle::from_direct_handle(promise);
                } else {
                    let async_generator_object =
                        cast::<JSAsyncGeneratorObject, JSGeneratorObject, _, Tagged<JSAsyncGeneratorObject>>(
                            generator_object,
                        );
                    let queue = TaggedObject::from_tagged_impl(async_generator_object.queue().base.base);
                    if !is_undefined_object(queue) {
                        let async_generator_request =
                            cast::<AsyncGeneratorRequest, Object, _, Tagged<AsyncGeneratorRequest>>(queue);
                        let promise = <DirectHandle<JSPromise>>::with_object(
                            cast::<JSPromise, JSPromise, _, Tagged<JSPromise>>(async_generator_request.promise()),
                            isolate,
                        );
                        return MaybeDirectHandle::from_direct_handle(promise);
                    }
                }
            }
        } else {
            let mut suspender = <DirectHandle<WasmSuspenderObject>>::new();
            if try_get_wasm_suspender(isolate, promise_reaction_job_task.handler().base).to_handle(suspender.p()) {
                // The {promise_reaction_job_task} belongs to a suspended Wasm stack
                return MaybeDirectHandle::from_direct_handle(
                    direct_handle_tagged::<JSPromise, _, Handle_2<JSPromise>>(
                        cast::<JSPromise, Union<JSPromise, Undefined>, _, Tagged<JSPromise>>(suspender.promise()),
                        isolate,
                    ),
                );
            }
            // The {promise_reaction_job_task} doesn't belong to an await (or
            // yield inside an async generator) or a suspended Wasm stack,
            // but we might still be able to find an async frame if we follow
            // along the chain of promises on the {promise_reaction_job_task}.
            let promise_or_capability = <DirectHandle<HeapObject>>::with_object_heap_object(
                promise_reaction_job_task.promise_or_capability().base,
                isolate,
            );
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                let promise = cast::<JSPromise, HeapObject, _, DirectHandle<JSPromise>>(promise_or_capability);
                return MaybeDirectHandle::from_direct_handle(promise);
            }
        }
    } else if is_promise_resolve_thenable_job_task(current_microtask.deref_object()) {
        let promise_resolve_thenable_job_task =
            cast::<PromiseResolveThenableJobTask, Object, _, Handle_2<PromiseResolveThenableJobTask>>(
                current_microtask,
            );
        let promise =
            <DirectHandle<JSPromise>>::with_object(promise_resolve_thenable_job_task.promise_to_resolve(), isolate);
        return MaybeDirectHandle::from_direct_handle(promise);
    } else if is_async_resume_task(current_microtask.deref_object()) {
        let async_resume_task = cast::<AsyncResumeTask, Object, _, Handle_2<AsyncResumeTask>>(current_microtask);
        let mut generator_object = async_resume_task.generator();
        if generator_object.is_executing() {
            let kind = async_resume_task.kind();
            if kind == AsyncResumeTaskKind::AsyncFunctionAwait as i32 {
                rt::dcheck!(is_js_async_function_object(generator_object.base));
                let async_function_object =
                    cast::<JSAsyncFunctionObject, JSGeneratorObject, _, Tagged<JSAsyncFunctionObject>>(
                        generator_object,
                    );
                let promise = <DirectHandle<JSPromise>>::with_object(async_function_object.promise(), isolate);
                return MaybeDirectHandle::from_direct_handle(promise);
            } else {
                rt::dcheck!(kind == AsyncResumeTaskKind::Yield as i32);
                rt::dcheck!(crate::src::objects::heap_object::is_js_async_generator_object(generator_object.base));
                let async_generator_object =
                    cast::<JSAsyncGeneratorObject, JSGeneratorObject, _, Tagged<JSAsyncGeneratorObject>>(
                        generator_object,
                    );
                let queue = TaggedObject::from_tagged_impl(async_generator_object.queue().base.base);
                // The queue may legitimately be empty here. The Yield dispatch calls
                // async_generator_resolve (which pops the yield request) followed by
                // AsyncGeneratorResumeNext, which may immediately resume the generator
                // with a subsequent queued throw/return. That resumed execution pops
                // its own request via AsyncGeneratorReject/Resolve before reject_promise
                // triggers this stack capture. V8 has no separate ~draining-queue~
                // state (spec sec-asyncgeneratorstart), so is_executing() remains true
                // throughout; the empty queue is the tell that we're in that phase.
                if is_undefined_object(queue) {
                    return MaybeDirectHandle::new();
                }
                let async_generator_request =
                    cast::<AsyncGeneratorRequest, Object, _, Tagged<AsyncGeneratorRequest>>(queue);
                let promise = <DirectHandle<JSPromise>>::with_object(
                    cast::<JSPromise, JSPromise, _, Tagged<JSPromise>>(async_generator_request.promise()),
                    isolate,
                );
                return MaybeDirectHandle::from_direct_handle(promise);
            }
        }
    }
    MaybeDirectHandle::new()
}

pub unsafe fn capture_async_stack_trace(isolate: Ptr<Isolate>, builder: Ptr<CallSiteBuilder>) {
    let mut promise = <DirectHandle<JSPromise>>::new();
    if try_get_current_task_promise(isolate).to_handle(promise.p()) {
        capture_async_stack_trace_js_promise(isolate, promise, builder);
    }
}

/// Summarize a single frame and pass each logical frame to the visitor.
pub unsafe fn visit_stack_current_script_data_stack_visitor(
    isolate: Ptr<Isolate>,
    visitor: Ptr<CurrentScriptDataStackVisitor>,
    options: StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    rt::local!(it = StackFrameIterator::construct(isolate));
    while !it.done() {
        let frame = it.frame();
        match frame.type_() {
            StackFrame::BASELINE
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::API_CONSTRUCT_EXIT
            | StackFrame::BUILTIN_EXIT
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
            | StackFrame::TURBOFAN_JS
            | StackFrame::MAGLEV
            | StackFrame::INTERPRETED
            | StackFrame::BUILTIN
            | StackFrame::STUB
            | StackFrame::WASM => {
                // A standard frame may include many summarized frames (due to
                // inlining).
                rt::local!(summaries, FrameSummaries);
                CommonFrame::cast(frame).dyn_summarize(summaries, allow_allocation);
                let _summaries = rt::guard(summaries);
                let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                    summaries.frames.p(),
                );
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    'next: {
                        let summary = begin.deref();
                        // Skip frames from other origins when asked to do so.
                        if (options & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32 == 0
                            && !summary.native_context().has_same_security_token_as(isolate.raw_native_context())
                        {
                            break 'next;
                        }
                        if !visitor.visit(summary) {
                            return;
                        }
                    }
                    begin.inc();
                }
            }
            _ => {}
        }
        it.advance();
    }
}

pub unsafe fn visit_stack_current_script_id_stack_visitor(
    isolate: Ptr<Isolate>,
    visitor: Ptr<CurrentScriptIdStackVisitor>,
    options: StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    rt::local!(it = StackFrameIterator::construct(isolate));
    while !it.done() {
        let frame = it.frame();
        match frame.type_() {
            StackFrame::BASELINE
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::API_CONSTRUCT_EXIT
            | StackFrame::BUILTIN_EXIT
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
            | StackFrame::TURBOFAN_JS
            | StackFrame::MAGLEV
            | StackFrame::INTERPRETED
            | StackFrame::BUILTIN
            | StackFrame::STUB
            | StackFrame::WASM => {
                // A standard frame may include many summarized frames (due to
                // inlining).
                rt::local!(summaries, FrameSummaries);
                CommonFrame::cast(frame).dyn_summarize(summaries, allow_allocation);
                let _summaries = rt::guard(summaries);
                let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                    summaries.frames.p(),
                );
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    'next: {
                        let summary = begin.deref();
                        // Skip frames from other origins when asked to do so.
                        if (options & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32 == 0
                            && !summary.native_context().has_same_security_token_as(isolate.raw_native_context())
                        {
                            break 'next;
                        }
                        if !visitor.visit(summary) {
                            return;
                        }
                    }
                    begin.inc();
                }
            }
            _ => {}
        }
        it.advance();
    }
}

pub unsafe fn visit_stack_current_script_ids_and_contexts_stack_visitor(
    isolate: Ptr<Isolate>,
    visitor: Ptr<CurrentScriptIdsAndContextsStackVisitor>,
    options: StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    rt::local!(it = StackFrameIterator::construct(isolate));
    while !it.done() {
        let frame = it.frame();
        match frame.type_() {
            StackFrame::BASELINE
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::API_CONSTRUCT_EXIT
            | StackFrame::BUILTIN_EXIT
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
            | StackFrame::TURBOFAN_JS
            | StackFrame::MAGLEV
            | StackFrame::INTERPRETED
            | StackFrame::BUILTIN
            | StackFrame::STUB
            | StackFrame::WASM => {
                // A standard frame may include many summarized frames (due to
                // inlining).
                rt::local!(summaries, FrameSummaries);
                CommonFrame::cast(frame).dyn_summarize(summaries, allow_allocation);
                let _summaries = rt::guard(summaries);
                let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                    summaries.frames.p(),
                );
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    'next: {
                        let summary = begin.deref();
                        // Skip frames from other origins when asked to do so.
                        if (options & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32 == 0
                            && !summary.native_context().has_same_security_token_as(isolate.raw_native_context())
                        {
                            break 'next;
                        }
                        if !visitor.visit(summary) {
                            return;
                        }
                    }
                    begin.inc();
                }
            }
            _ => {}
        }
        it.advance();
    }
}

pub unsafe fn visit_stack_current_script_name_stack_visitor(
    isolate: Ptr<Isolate>,
    visitor: Ptr<CurrentScriptNameStackVisitor>,
    options: StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    rt::local!(it = StackFrameIterator::construct(isolate));
    while !it.done() {
        let frame = it.frame();
        match frame.type_() {
            StackFrame::BASELINE
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::API_CONSTRUCT_EXIT
            | StackFrame::BUILTIN_EXIT
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
            | StackFrame::TURBOFAN_JS
            | StackFrame::MAGLEV
            | StackFrame::INTERPRETED
            | StackFrame::BUILTIN
            | StackFrame::STUB
            | StackFrame::WASM => {
                // A standard frame may include many summarized frames (due to
                // inlining).
                rt::local!(summaries, FrameSummaries);
                CommonFrame::cast(frame).dyn_summarize(summaries, allow_allocation);
                let _summaries = rt::guard(summaries);
                let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                    summaries.frames.p(),
                );
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    'next: {
                        let summary = begin.deref();
                        // Skip frames from other origins when asked to do so.
                        if (options & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32 == 0
                            && !summary.native_context().has_same_security_token_as(isolate.raw_native_context())
                        {
                            break 'next;
                        }
                        if !visitor.visit(summary) {
                            return;
                        }
                    }
                    begin.inc();
                }
            }
            _ => {}
        }
        it.advance();
    }
}

pub unsafe fn visit_stack_current_script_stack_visitor(
    isolate: Ptr<Isolate>,
    visitor: Ptr<CurrentScriptStackVisitor>,
    options: StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    rt::local!(it = StackFrameIterator::construct(isolate));
    while !it.done() {
        let frame = it.frame();
        match frame.type_() {
            StackFrame::BASELINE
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::API_CONSTRUCT_EXIT
            | StackFrame::BUILTIN_EXIT
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
            | StackFrame::TURBOFAN_JS
            | StackFrame::MAGLEV
            | StackFrame::INTERPRETED
            | StackFrame::BUILTIN
            | StackFrame::STUB
            | StackFrame::WASM => {
                // A standard frame may include many summarized frames (due to
                // inlining).
                rt::local!(summaries, FrameSummaries);
                CommonFrame::cast(frame).dyn_summarize(summaries, allow_allocation);
                let _summaries = rt::guard(summaries);
                let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                    summaries.frames.p(),
                );
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    'next: {
                        let summary = begin.deref();
                        // Skip frames from other origins when asked to do so.
                        if (options & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32 == 0
                            && !summary.native_context().has_same_security_token_as(isolate.raw_native_context())
                        {
                            break 'next;
                        }
                        if !visitor.visit(summary) {
                            return;
                        }
                    }
                    begin.inc();
                }
            }
            _ => {}
        }
        it.advance();
    }
}

pub unsafe fn visit_stack_minimal_stack_printer(
    isolate: Ptr<Isolate>,
    visitor: Ptr<MinimalStackPrinter>,
    options: StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    rt::local!(it = StackFrameIterator::construct(isolate));
    while !it.done() {
        let frame = it.frame();
        match frame.type_() {
            StackFrame::BASELINE
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::API_CONSTRUCT_EXIT
            | StackFrame::BUILTIN_EXIT
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
            | StackFrame::TURBOFAN_JS
            | StackFrame::MAGLEV
            | StackFrame::INTERPRETED
            | StackFrame::BUILTIN
            | StackFrame::STUB
            | StackFrame::WASM => {
                // A standard frame may include many summarized frames (due to
                // inlining).
                rt::local!(summaries, FrameSummaries);
                CommonFrame::cast(frame).dyn_summarize(summaries, allow_allocation);
                let _summaries = rt::guard(summaries);
                let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                    summaries.frames.p(),
                );
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    'next: {
                        let summary = begin.deref();
                        // Skip frames from other origins when asked to do so.
                        if (options & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32 == 0
                            && !summary.native_context().has_same_security_token_as(isolate.raw_native_context())
                        {
                            break 'next;
                        }
                        if !visitor.visit(summary) {
                            return;
                        }
                    }
                    begin.inc();
                }
            }
            _ => {}
        }
        it.advance();
    }
}

pub unsafe fn visit_stack_stack_frame_builder(
    isolate: Ptr<Isolate>,
    visitor: Ptr<StackFrameBuilder>,
    options: StackTraceOptions,
    allow_allocation: AllowAllocation,
) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    rt::local!(it = StackFrameIterator::construct(isolate));
    while !it.done() {
        let frame = it.frame();
        match frame.type_() {
            StackFrame::BASELINE
            | StackFrame::API_CALLBACK_EXIT
            | StackFrame::API_CONSTRUCT_EXIT
            | StackFrame::BUILTIN_EXIT
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
            | StackFrame::TURBOFAN_JS
            | StackFrame::MAGLEV
            | StackFrame::INTERPRETED
            | StackFrame::BUILTIN
            | StackFrame::STUB
            | StackFrame::WASM => {
                // A standard frame may include many summarized frames (due to
                // inlining).
                rt::local!(summaries, FrameSummaries);
                CommonFrame::cast(frame).dyn_summarize(summaries, allow_allocation);
                let _summaries = rt::guard(summaries);
                let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                    summaries.frames.p(),
                );
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    'next: {
                        let summary = begin.deref();
                        // Skip frames from other origins when asked to do so.
                        if (options & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32 == 0
                            && !summary.native_context().has_same_security_token_as(isolate.raw_native_context())
                        {
                            break 'next;
                        }
                        if !visitor.visit(summary) {
                            return;
                        }
                    }
                    begin.inc();
                }
            }
            _ => {}
        }
        it.advance();
    }
}

/// Specialized stack walk for CallSiteBuilder, handling deferred baseline
/// frames and the construct-call flag on the previous frame.
pub unsafe fn visit_stack_for_call_site_builder(isolate: Ptr<Isolate>, visitor: Ptr<CallSiteBuilder>) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    // Track whether the last physical frame produced any visited summarized
    // frames. Used to correctly attribute construct-call flags.
    let mut skipped_last_frame = true;
    rt::local!(it = StackFrameIterator::construct(isolate));
    while !it.done() {
        let frame = it.frame();
        match frame.type_() {
            StackFrame::BASELINE => {
                // Baseline frames are captured as deferred entries so they can be
                // expanded later without blocking the stack capture path.
                if !visitor.append_deferred_frame(
                    JavaScriptFrame::cast(frame),
                    CallSiteInfoFlag::IsDeferredBaselineFrame as i32,
                ) {
                    return;
                }
                // Visibility (incl. security origin) is tracked by skipped_prev_frame
                // in append_deferred_frame; count this frame as appended so the caller's
                // inlined construct stub can still flag it.
                skipped_last_frame = false;
            }
            StackFrame::API_CALLBACK_EXIT
            | StackFrame::API_CONSTRUCT_EXIT
            | StackFrame::BUILTIN_EXIT
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION
            | StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH
            | StackFrame::TURBOFAN_JS
            | StackFrame::MAGLEV
            | StackFrame::INTERPRETED
            | StackFrame::BUILTIN
            | StackFrame::STUB
            | StackFrame::WASM => {
                // A standard frame may include many summarized frames (due to
                // inlining).
                rt::local!(summaries, FrameSummaries);
                CommonFrame::cast(frame).dyn_summarize(summaries, AllowAllocation::new(true));
                let _summaries = rt::guard(summaries);
                if summaries.top_frame_is_construct_call && !skipped_last_frame {
                    visitor.set_prev_frame_as_construct_call();
                }
                skipped_last_frame = true;
                let range = reversed::<_, reverse_iterator<Ptr<FrameSummary>>, SmallVector<FrameSummary, 3>>(
                    summaries.frames.p(),
                );
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    'next: {
                        let summary = begin.deref();
                        // capture_simple_stack_trace uses kDetailed, which does not expose
                        // frames across security origins.
                        if !summary.native_context().has_same_security_token_as(isolate.raw_native_context()) {
                            break 'next;
                        }
                        if !visitor.visit(summary) {
                            return;
                        }
                        skipped_last_frame = false;
                    }
                    begin.inc();
                }
            }
            _ => {}
        }
        it.advance();
    }
}

pub unsafe fn capture_simple_stack_trace(
    isolate: Ptr<Isolate>,
    limit: i32,
    mode: FrameSkipMode,
    caller: Handle<Object>,
) -> Handle_2<FixedArray> {
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(builder = CallSiteBuilder::construct(isolate, mode, limit as u32, caller));
    visit_stack_for_call_site_builder(isolate, builder);
    // If --async-stack-traces are enabled and the "current microtask" is a
    // PromiseReactionJobTask, we try to enrich the stack trace with async
    // frames.
    if V8_FLAGS.async_stack_traces.to_value() {
        capture_async_stack_trace(isolate, builder);
    }
    let stack_trace = builder.build();
    stack_trace
}

pub unsafe fn get_detailed_stack_trace_from_call_site_infos(
    isolate: Ptr<Isolate>,
    mut raw_data_for_call_site_infos: DirectHandle<FixedArray>,
    limit: u32,
) -> DirectHandle<StackTraceInfo> {
    let expanded = CallSiteInfo::expand_deferred_frames(isolate, handle(raw_data_for_call_site_infos.deref(), isolate));
    raw_data_for_call_site_infos = <DirectHandle<FixedArray>>::from_handle(expanded);
    let call_site_infos_len =
        *Ptr::to(&mut raw_data_for_call_site_infos.ulength()).value_move() / CallSiteInfoFields::Count as u32;
    let mut frames =
        isolate.factory().new_fixed_array(limit.min(call_site_infos_len), AllocationType::Young, AllocationHint::new());
    let mut index: u32 = 0;
    let mut i: u32 = 0;
    'outer: while i < call_site_infos_len && index < limit {
        'next: {
            let call_site_info = CallSiteInfo::construct_from_raw_data(isolate, raw_data_for_call_site_infos, i as i32);
            if call_site_info.is_async() {
                break 'outer;
            }
            let mut script = <DirectHandle<Script>>::new();
            if !CallSiteInfo::get_script_with_isolate(isolate, call_site_info).to_handle(script.p())
                || !script.is_subject_to_debugging()
            {
                break 'next;
            }
            let stack_frame_info = isolate.factory().new_stack_frame_info(
                DirectHandleSharedFunctionInfo::from_direct_handle_script(script),
                CallSiteInfo::get_source_position(call_site_info),
                CallSiteInfo::get_function_debug_name(call_site_info),
                is_constructor_heap_object(call_site_info.deref().base),
            );
            frames.set_value(index, TaggedObject::from_tagged_impl(stack_frame_info.deref().base.base), DEFAULT_MODE);
            index += 1;
        }
        i += 1;
    }
    frames = FixedArray::right_trim_or_empty_handle(isolate, frames, index);
    DirectHandle::from_handle(isolate.factory().new_stack_trace_info(DirectHandle::from_handle(frames)))
}

impl Isolate {
    pub unsafe fn capture_and_set_error_stack(
        &self,
        error_object: DirectHandle<JSObject>,
        mode: FrameSkipMode,
        caller: Handle<Object>,
    ) -> MaybeDirectHandle<JSObject> {
        let mut call_site_infos_or_formatted_stack =
            Handle::<Union<Undefined, FixedArray>>::from_handle(self.factory().undefined_value());
        // Capture the "simple stack trace" for the error.stack property,
        // which can be disabled by setting Error.stackTraceLimit to a non
        // number value or simply deleting the property. If the inspector
        // is active, and requests more stack frames than the JavaScript
        // program itself, we collect up to the maximum.
        let mut stack_trace_limit: i32 = 0;
        if self.get_stack_trace_limit(self.p(), stack_trace_limit.p()) {
            let mut limit = stack_trace_limit;
            if self.capture_stack_trace_for_uncaught_exceptions
                && (self.stack_trace_for_uncaught_exceptions_options
                    & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32
                    == 0
            {
                // Collect up to the maximum of what the JavaScript program and
                // the inspector want. There's a special case here where the API
                // can ask the stack traces to also include cross-origin frames,
                // in which case we collect a separate trace below. Note that
                // the inspector doesn't use this option, so we could as well
                // just deprecate this in the future.
                if limit < self.stack_trace_for_uncaught_exceptions_frame_limit {
                    limit = self.stack_trace_for_uncaught_exceptions_frame_limit;
                }
            }
            call_site_infos_or_formatted_stack = Handle::<Union<Undefined, FixedArray>>::from_handle(
                capture_simple_stack_trace(self.p(), limit, mode, caller),
            );
        }
        let mut error_stack =
            DirectHandle::<Object, Handle<Object>>::from_handle_undefined_union(call_site_infos_or_formatted_stack);
        // Next is the inspector part: Depending on whether we got a "simple
        // stack trace" above and whether that's usable (meaning the API
        // didn't request to include cross-origin frames), we remember the
        // cap for the stack trace (either a positive limit indicating that
        // the Error.stackTraceLimit value was below what was requested via
        // the API, or a negative limit to indicate the opposite), or we
        // collect a "detailed stack trace" eagerly and stash that away.
        if self.capture_stack_trace_for_uncaught_exceptions {
            let stack_trace: DirectHandle<StackTraceInfo>;
            if is_undefined(call_site_infos_or_formatted_stack.deref_2().base)
                || (self.stack_trace_for_uncaught_exceptions_options
                    & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32
                    != 0
            {
                stack_trace = self.capture_detailed_stack_trace(
                    self.stack_trace_for_uncaught_exceptions_frame_limit,
                    self.stack_trace_for_uncaught_exceptions_options,
                );
            } else {
                let raw_data_for_call_site_infos =
                    cast::<FixedArray, Union<Undefined, FixedArray>, _, Handle_2<FixedArray>>(
                        call_site_infos_or_formatted_stack,
                    );
                rt::dcheck!(self.stack_trace_for_uncaught_exceptions_frame_limit >= 0);
                stack_trace = get_detailed_stack_trace_from_call_site_infos(
                    self.p(),
                    DirectHandle::from_handle(raw_data_for_call_site_infos),
                    self.stack_trace_for_uncaught_exceptions_frame_limit as u32,
                );
                rt::dcheck!(stack_trace_limit >= 0);
                // Compare in frames rather than raw slots to avoid overflowing for
                // large Error.stackTraceLimit values.
                let frame_count = *Ptr::to(&mut raw_data_for_call_site_infos.ulength()).value_move()
                    / CallSiteInfoFields::Count as u32;
                if (stack_trace_limit as u32) < frame_count {
                    call_site_infos_or_formatted_stack =
                        Handle::<Union<Undefined, FixedArray>>::from_handle(FixedArray::right_trim_or_empty_handle(
                            self.p(),
                            raw_data_for_call_site_infos,
                            (stack_trace_limit as u32).wrapping_mul(CallSiteInfoFields::Count as u32),
                        ));
                }
                // Notify the debugger.
                self.on_stack_trace_captured(stack_trace);
            }
            error_stack = DirectHandle::<Object, Handle<Object>>::from_direct_handle_error_stack_data(
                self.factory().new_error_stack_data(
                    DirectHandle::from_handle_undefined_union(call_site_infos_or_formatted_stack),
                    stack_trace,
                ),
            );
        }
        // DCHECK((isolate)->has_exception());
        return_on_exception!(Object::set_property_isolate(
            self.p(),
            DirectHandle::from_direct_handle_js_object(error_object),
            DirectHandle::from_handle_symbol(self.factory().error_stack_symbol()),
            error_stack,
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError)
        ));
        MaybeDirectHandle::from_direct_handle(error_object)
    }

    pub unsafe fn get_detailed_stack_trace(
        &self,
        maybe_error_object: DirectHandle<JSReceiver>,
    ) -> Handle_2<StackTraceInfo> {
        let lookup = ErrorUtils::get_error_stack_property(self.p(), maybe_error_object);
        if !is_error_stack_data(lookup.error_stack.deref_object()) {
            return Handle_2::new();
        }
        handle(cast::<ErrorStackData, Object, _, Handle_2<ErrorStackData>>(lookup.error_stack).stack_trace(), self.p())
    }

    pub unsafe fn get_simple_stack_trace(&self, maybe_error_object: DirectHandle<JSReceiver>) -> Handle_2<FixedArray> {
        let lookup = ErrorUtils::get_error_stack_property(self.p(), maybe_error_object);
        let mut raw_data: Handle_2<FixedArray> = if is_fixed_array(lookup.error_stack.deref_object()) {
            cast::<FixedArray, Object, _, Handle_2<FixedArray>>(lookup.error_stack)
        } else if is_error_stack_data(lookup.error_stack.deref_object()) {
            let error_stack_data = cast::<ErrorStackData, Object, _, Handle_2<ErrorStackData>>(lookup.error_stack);
            if !error_stack_data.has_raw_data_for_call_site_infos() {
                return self.factory().empty_fixed_array();
            }
            handle::<_, Handle_2<FixedArray>>(error_stack_data.raw_data_for_call_site_infos(), self.p())
        } else {
            return self.factory().empty_fixed_array();
        };
        raw_data = CallSiteInfo::expand_deferred_frames(self.p(), raw_data);
        let frame_count = (*Ptr::to(&mut raw_data.ulength()).value_move() / CallSiteInfoFields::Count as u32) as i32;
        let call_site_infos =
            self.factory().new_fixed_array(frame_count as u32, AllocationType::Young, AllocationHint::new());
        for i in 0..frame_count {
            let call_site_info =
                CallSiteInfo::construct_from_raw_data(self.p(), DirectHandle::from_handle(raw_data), i);
            call_site_infos.set_value(
                i as u32,
                TaggedObject::from_tagged_impl(call_site_info.deref().base.base),
                DEFAULT_MODE,
            );
        }
        call_site_infos
    }

    pub unsafe fn get_abstract_pc(&self, line: Ptr<i32>, column: Ptr<i32>) -> usize {
        rt::local!(it = JavaScriptStackFrameIterator::construct(self.p()));
        if it.done() {
            *line.m() = -1;
            *column.m() = -1;
            return NULL_ADDRESS;
        }
        let frame = it.frame();
        // DCHECK(!frame->is_builtin());
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(frame.function().shared(), self.p());
        SharedFunctionInfo::ensure_source_positions_available(self.p(), shared);
        let position = frame.dyn_position();
        let maybe_script = TaggedObject::from_tagged_impl(frame.function().shared().script().base);
        if is_script(maybe_script) {
            let script =
                <DirectHandle<Script>>::with_object(cast::<Script, Object, _, Tagged<Script>>(maybe_script), self.p());
            let mut info = ScriptPositionInfo::new();
            Script::get_position_info_script(script, position, info.p(), OffsetFlag::WithOffset);
            *line.m() = info.line.wrapping_add(1);
            *column.m() = info.column.wrapping_add(1);
        } else {
            *line.m() = position;
            *column.m() = -1;
        }
        if frame.is_unoptimized() {
            let iframe = frame.cast::<UnoptimizedJSFrame>();
            let bytecode_start = iframe.get_bytecode_array().get_first_bytecode_address();
            return bytecode_start.wrapping_add(iframe.get_bytecode_offset() as usize);
        }
        frame.pc()
    }

    pub unsafe fn get_abstract_pc_no_gc(
        &self,
        line: Ptr<i32>,
        column: Ptr<i32>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> usize {
        rt::local!(it = JavaScriptStackFrameIterator::construct(self.p()));
        if it.done() {
            *line.m() = -1;
            *column.m() = -1;
            return NULL_ADDRESS;
        }
        let frame = it.frame();
        // DCHECK(!frame->is_builtin());
        let position = frame.dyn_position();
        let maybe_script = TaggedObject::from_tagged_impl(frame.function().shared().script().base);
        let mut script = <Tagged<Script>>::new();
        if try_cast::<
            Script,
            Object,
            _,
            _,
            CastTraitsImpl<Script>,
            CastTraitsScript,
            (),
            _,
            CastTraitsScript,
            (),
            _,
            _,
            _,
            _,
        >(maybe_script, script.p())
        {
            let mut info = ScriptPositionInfo::new();
            script.get_position_info(position, info.p(), OffsetFlag::WithOffset);
            *line.m() = info.line.wrapping_add(1);
            *column.m() = info.column.wrapping_add(1);
        } else {
            *line.m() = position;
            *column.m() = -1;
        }
        if frame.is_unoptimized() {
            let iframe = frame.cast::<UnoptimizedJSFrame>();
            let bytecode_start = iframe.get_bytecode_array().get_first_bytecode_address();
            return bytecode_start.wrapping_add(iframe.get_bytecode_offset() as usize);
        }
        frame.pc()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameBuilder {
    pub isolate: Ptr<Isolate>,
    pub frames: Handle_2<FixedArray>,
    pub index: u32,
    pub limit: u32,
}

impl StackFrameBuilder {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, limit: i32) -> Self {
        let mut this = Self { isolate, frames: rt::room!(Handle_2<FixedArray>), index: 0, limit: 0 };
        this.frames = this.isolate.factory().empty_fixed_array();
        this.index = 0;
        this.limit = limit as u32;
        this
    }

    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        // Check if we have enough capacity left.
        if self.index >= self.limit {
            return false;
        }
        // Skip frames that aren't subject to debugging.
        if !summary.is_subject_to_debugging() {
            return true;
        }
        let frame = summary.create_stack_frame_info();
        self.m().frames = FixedArray::set_and_grow_handle(
            self.isolate,
            self.frames,
            {
                let v = self.index;
                self.m().index = v.wrapping_add(1);
                v
            },
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_stack_frame_info(frame),
        );
        true
    }

    #[inline]
    pub unsafe fn build(&self) -> Handle_2<FixedArray> {
        FixedArray::right_trim_or_empty_handle(self.isolate, self.frames, self.index)
    }
}

impl Isolate {
    pub unsafe fn capture_detailed_stack_trace(
        &self,
        limit: i32,
        options: StackTraceOptions,
    ) -> DirectHandle<StackTraceInfo> {
        let mut builder = StackFrameBuilder::new(self.p(), limit);
        visit_stack_stack_frame_builder(self.p(), builder.p(), options, AllowAllocation::new(true));
        let frames = builder.build();
        let stack_trace = self.factory().new_stack_trace_info(DirectHandle::from_handle(frames));
        self.on_stack_trace_captured(DirectHandle::from_handle(stack_trace));
        DirectHandle::from_handle(stack_trace)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptNameStackVisitor {
    pub isolate: Ptr<Isolate>,
    pub name_or_url: Handle_2<crate::src::objects::string::String>,
}

impl CurrentScriptNameStackVisitor {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate, name_or_url: Handle_2::new() } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !summary.is_subject_to_debugging() {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object.
        let script = cast::<Script, Object, _, Handle_2<Script>>(summary.script());
        let name_or_url_obj = Handle::<Object>::with_object_object(script.get_name_or_source_url(), self.isolate);
        if !is_string(name_or_url_obj.deref_object()) {
            return true;
        }
        let name_or_url =
            cast::<crate::src::objects::string::String, Object, _, Handle_2<crate::src::objects::string::String>>(
                name_or_url_obj,
            );
        if name_or_url.length() == 0 {
            return true;
        }
        self.m().name_or_url = name_or_url;
        false
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn current_script_name_or_source_url(self) -> DirectHandle<crate::src::objects::string::String> {
        DirectHandle::from_handle(self.name_or_url)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptIdStackVisitor {
    pub script_id: i32,
}

impl CurrentScriptIdStackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_id: Message::NO_SCRIPT_ID_INFO } }

    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !summary.is_subject_to_debugging() {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object. A
        // valid script object should have a valid id.
        let script = cast::<Script, Object, _, Handle_2<Script>>(summary.script());
        self.m().script_id = script.id();
        rt::dcheck!(0 < self.script_id);
        false
    }

    #[inline]
    pub unsafe fn current_script_id(self) -> i32 { self.script_id }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptIdsAndContextsStackVisitor {
    pub isolate: Ptr<Isolate>,
    pub frame_data: span<ScriptIdAndContext>,
    pub cur_frame: usize,
}

impl CurrentScriptIdsAndContextsStackVisitor {
    #[inline]
    // DCHECK_LT(0, frame_data.size());
    pub unsafe fn new(isolate: Ptr<Isolate>, frame_data: span<ScriptIdAndContext>) -> Self {
        Self { isolate, frame_data, cur_frame: 0 }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        if !summary.is_subject_to_debugging() {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object. A
        // valid script object should have a valid id.
        let script_handle = cast::<Script, Object, _, Handle_2<Script>>(summary.script());
        let script_id = self.get_root_script_id(script_handle.deref());
        let context = handle::<_, Handle_2<NativeContext>>(summary.native_context().native_context(), self.isolate);
        if context.base.is_null() || script_id <= 0 {
            return true;
        }
        self.frame_data.index(self.cur_frame).m().context =
            Utils::to_local::<NativeContext, _, Context>(context).as__2();
        self.frame_data.index(self.cur_frame).m().id = script_id;
        self.m().cur_frame = self.cur_frame.wrapping_add(1);
        self.cur_frame < self.frame_data.size()
    }

    #[inline]
    pub unsafe fn frame_count(&self) -> usize { self.cur_frame }

    #[inline]
    pub unsafe fn get_root_script_id(&self, script: Tagged<Script>) -> i32 {
        let mut cur = script;
        while cur.has_eval_from_shared() {
            let maybe_sfi = TaggedObject::from_tagged_impl(cur.eval_from_shared().base.base);
            if !is_shared_function_info(maybe_sfi) {
                break;
            }
            let maybe_script = TaggedObject::from_tagged_impl(
                cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(maybe_sfi).script().base,
            );
            if !is_script(maybe_script) {
                break;
            }
            let eval_from_script = cast::<Script, Object, _, Tagged<Script>>(maybe_script);
            if !eval_from_script.is_user_java_script() {
                break;
            }
            cur = eval_from_script;
        }
        cur.id()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptDataStackVisitor {
    pub isolate: Ptr<Isolate>,
    pub frame_data: span<StackTraceScriptData>,
    pub cur_frame: usize,
}

impl CurrentScriptDataStackVisitor {
    #[inline]
    // DCHECK_LT(0, frame_data.size());
    pub unsafe fn new(isolate: Ptr<Isolate>, frame_data: span<StackTraceScriptData>) -> Self {
        Self { isolate, frame_data, cur_frame: 0 }
    }

    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        if !summary.is_java_script() {
            return true;
        }
        if !summary.is_subject_to_debugging() {
            return true;
        }
        let script_handle = cast::<Script, Object, _, Handle_2<Script>>(summary.script());
        let script_id = self.get_root_script_id(script_handle.deref());
        let context = <DirectHandle<NativeContext>>::from_handle(handle::<_, Handle_2<NativeContext>>(
            summary.native_context().native_context(),
            self.isolate,
        ));
        if context.is_null() || script_id <= 0 {
            return true;
        }
        self.frame_data.index(self.cur_frame).m().function =
            Utils::to_local::<JSFunction, _, Function>(summary.as_java_script().function());
        self.frame_data.index(self.cur_frame).m().context = Utils::to_local_native_context(context).as__2();
        self.frame_data.index(self.cur_frame).m().id = script_id;
        self.m().cur_frame = self.cur_frame.wrapping_add(1);
        self.cur_frame < self.frame_data.size()
    }

    #[inline]
    pub unsafe fn frame_count(&self) -> usize { self.cur_frame }

    #[inline]
    pub unsafe fn get_root_script_id(&self, script: Tagged<Script>) -> i32 {
        let mut cur = script;
        while cur.has_eval_from_shared() {
            let maybe_sfi = TaggedObject::from_tagged_impl(cur.eval_from_shared().base.base);
            if !is_shared_function_info(maybe_sfi) {
                break;
            }
            let maybe_script = TaggedObject::from_tagged_impl(
                cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(maybe_sfi).script().base,
            );
            if !is_script(maybe_script) {
                break;
            }
            let eval_from_script = cast::<Script, Object, _, Tagged<Script>>(maybe_script);
            if !eval_from_script.is_user_java_script() {
                break;
            }
            cur = eval_from_script;
        }
        cur.id()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptStackVisitor {
    pub current_script: MaybeHandle<Script>,
}

impl CurrentScriptStackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { current_script: MaybeHandle::new() } }

    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !summary.is_subject_to_debugging() {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object.
        self.m().current_script =
            MaybeHandle::<Script>::from_handle(cast::<Script, Object, _, Handle_2<Script>>(summary.script()));
        false
    }

    #[inline]
    pub unsafe fn current_script(self) -> MaybeDirectHandle<Script> {
        MaybeDirectHandle::from_maybe_handle(self.current_script)
    }
}

impl Isolate {
    #[cfg(not(feature = "libv8.so"))]
    /// Walks the JS stack to find the first frame with a script name or
    /// source URL. The inspected frames are the same as for the detailed stack
    /// trace.
    pub unsafe fn current_script_name_or_source_url(&self) -> DirectHandle<crate::src::objects::string::String> {
        let mut visitor = CurrentScriptNameStackVisitor::new(self.p());
        visit_stack_current_script_name_stack_visitor(
            self.p(),
            visitor.p(),
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        visitor.current_script_name_or_source_url()
    }

    /// Walks the JS stack to find the first frame with a valid script id. The
    /// inspected frames are the same as for the detailed stack trace.
    pub unsafe fn current_script_id(&self) -> i32 {
        let mut visitor = CurrentScriptIdStackVisitor::new();
        visit_stack_current_script_id_stack_visitor(
            self.p(),
            visitor.p(),
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        visitor.current_script_id()
    }

    /// Walks the JS stack to find the first `frame_data.size()` frames and writes
    /// them into `frame_data` and returns the number of frames written.
    pub unsafe fn current_script_ids_and_contexts(&self, frame_data: span<ScriptIdAndContext>) -> usize {
        if frame_data.size() == 0 {
            return 0;
        }
        let mut visitor = CurrentScriptIdsAndContextsStackVisitor::new(self.p(), frame_data);
        visit_stack_current_script_ids_and_contexts_stack_visitor(
            self.p(),
            visitor.p(),
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        visitor.frame_count()
    }

    /// Walks the JS stack to find the first `frame_data.size()` frames and writes
    /// them into `frame_data` and returns the number of frames written.
    pub unsafe fn current_script_data(&self, frame_data: span<StackTraceScriptData>) -> usize {
        if frame_data.size() == 0 {
            return 0;
        }
        let mut visitor = CurrentScriptDataStackVisitor::new(self.p(), frame_data);
        // current_script_data should only expose frames from the same origin.
        visit_stack_current_script_data_stack_visitor(
            self.p(),
            visitor.p(),
            StackTrace::DETAILED,
            AllowAllocation::new(false),
        );
        visitor.frame_count()
    }

    pub unsafe fn current_referrer_script(&self) -> MaybeDirectHandle<Script> {
        let mut visitor = CurrentScriptStackVisitor::new();
        visit_stack_current_script_stack_visitor(
            self.p(),
            visitor.p(),
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        let mut script = <DirectHandle<Script>>::new();
        if !visitor.current_script().to_handle(script.p()) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Script, _, Handle_2<Script>>(
            script.get_eval_origin(),
            self.p(),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_stack_trace_limit(&self, isolate: Ptr<Self>, result: Ptr<i32>) -> bool {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            return false;
        }
        let error = <DirectHandle<JSObject>>::from_handle_js_function(isolate.error_function());
        let key = <DirectHandle<crate::src::objects::string::String>>::from_handle_internalized_string(
            isolate.factory().stack_trace_limit_string(),
        );
        let stack_trace_limit =
            DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_object(error),
                DirectHandle::from_direct_handle(key),
                AllowAllocation::new(true),
            ));
        if !is_number(stack_trace_limit.deref_object()) {
            return false;
        }
        // Ensure that limit is not negative.
        *result.m() =
            fast_d2_i_checked(Object::number_value(cast::<Number, Object, _, _>(stack_trace_limit.deref_object())))
                .max(0);
        if *result != V8_FLAGS.stack_trace_limit.to_value() {
            isolate.count_usage(UseCounterFeature::ErrorStackTraceLimit);
        }
        true
    }

    pub unsafe fn print_stack(&self, out: Ptr<IOFILE>, mode: PrintStackMode, allow_allocation: AllowAllocation) {
        if self.stack_trace_nesting_level == 0 {
            self.m().stack_trace_nesting_level = self.stack_trace_nesting_level.wrapping_add(1);
            StringStream::clear_mentioned_object_cache(self.p());
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            let mut accumulator = StringStream::new(allocator.p().cast(), ObjectPrintMode::PrintObjectVerbose);
            self.m().incomplete_message = accumulator.p();
            self.print_stack_string_stream(accumulator.p(), mode, allow_allocation);
            accumulator.output_to_file(out);
            self.initialize_logging_and_counters();
            accumulator.log(self.p());
            self.m().incomplete_message = Ptr::null();
            self.m().stack_trace_nesting_level = 0;
        } else if self.stack_trace_nesting_level == 1 {
            self.m().stack_trace_nesting_level = self.stack_trace_nesting_level.wrapping_add(1);
            OS::print_error(c"\n\nAttempt to print stack while printing stack (double fault)\n".p(), rt::va!());
            OS::print_error(c"If you are lucky you may find a partial stack dump on stdout.\n\n".p(), rt::va!());
            self.incomplete_message.output_to_file(out);
        }
    }
}

pub unsafe fn print_frames(
    isolate: Ptr<Isolate>,
    accumulator: Ptr<StringStream>,
    mode: StackFramePrintMode,
    allow_allocation: AllowAllocation,
) {
    rt::local!(it = StackFrameIterator::construct(isolate));
    let mut i: i32 = 0;
    while !it.done() {
        it.frame().dyn_print(accumulator, mode, i, allow_allocation);
        i = i.wrapping_add(1);
        it.advance();
    }
}

impl Isolate {
    pub unsafe fn print_stack_string_stream(
        &self,
        accumulator: Ptr<StringStream>,
        mode: PrintStackMode,
        allow_allocation: AllowAllocation,
    ) {
        let _scope = rt::scoped(HandleScope::new(self.p()));
        // DCHECK(accumulator->IsMentionedObjectCacheClear(this));
        // Avoid printing anything if there are no frames.
        if Self::c_entry_fp(self.thread_local_top_mut()) == NULL_ADDRESS
            && self.isolate_data_mut().fast_c_call_caller_fp() == NULL_ADDRESS
        {
            return;
        }
        (*accumulator).add(string_view::of(c"\n==== JS stack trace =========================================\n\n"));
        print_frames(self.p(), accumulator, StackFramePrintMode::OVERVIEW, allow_allocation);
        if matches!(mode, PrintStackMode::PrintStackVerbose) {
            (*accumulator).add(string_view::of(c"\n==== Details ================================================\n\n"));
            print_frames(self.p(), accumulator, StackFramePrintMode::DETAILS, allow_allocation);
            accumulator.print_mentioned_object_cache(self.p());
        }
        (*accumulator).add(string_view::of(c"=====================\n\n"));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackPrinter {
    pub out: stringstream,
    pub max_length: usize,
    pub prev_script_name: string,
}

impl MinimalStackPrinter {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.prev_script_name.destroy();
        self.out.destroy();
    }
}

pub static UNKNOWN_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"<none>".as_ptr()));

pub static REPEAT_MARKER: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"=".as_ptr()));

pub static END_MARKER: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"$".as_ptr()));

impl MinimalStackPrinter {
    #[inline]
    pub unsafe fn construct(&self, max_length: usize) {
        self.out.construct();
        self.m().max_length = max_length;
        self.m().prev_script_name = string::new();
    }

    #[inline]
    pub unsafe fn visit(&self, summary: Ptr<FrameSummary>) -> bool {
        if summary.is_java_script() {
            let js_summary = summary.as_java_script();
            let name = js_summary.function().shared().name();
            if name.length() == 0 {
                print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *UNKNOWN_NAME.p());
            } else {
                self.append(name);
            }
            let script = js_summary.script();
            self.print_script(script);
            let mut s = <Tagged<Script>>::new();
            if js_summary.are_source_positions_available()
                && try_cast::<
                    Script,
                    Object,
                    _,
                    _,
                    CastTraitsImpl<Script>,
                    CastTraitsScript,
                    (),
                    _,
                    CastTraitsScript,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(script.deref_object(), s.p())
            {
                let pos = js_summary.source_position();
                let line = s.get_line_number(pos).wrapping_add(1);
                let column = s.get_column_number(pos).wrapping_add(1);
                print_str(
                    print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c":".p())
                        .shl_i32(line),
                    c":".p(),
                )
                .shl_i32(column);
            }
            print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
        } else if summary.is_wasm() {
            let wasm_summary = summary.as_wasm();
            self.print_wasm_frame(
                wasm_summary.function_index() as i32,
                Handle::from_handle(wasm_summary.script()),
                wasm_summary.source_position(),
            );
        } else if summary.is_wasm_inlined() {
            let wasm_inlined_summary = summary.as_wasm_inlined();
            self.print_wasm_frame(
                wasm_inlined_summary.function_index() as i32,
                Handle::from_handle(wasm_inlined_summary.script()),
                wasm_inlined_summary.source_position(),
            );
        }
        // Stop iterating when we emitted too many characters.
        self.has_more_space()
    }

    #[inline]
    pub unsafe fn print_wasm_frame(&self, function_index: i32, script: Handle<Object>, source_position: i32) {
        print_str(
            print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"wasm[".p())
                .shl_i32(function_index),
            c"]".p(),
        );
        self.print_script(script);
        print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c":".p())
            .shl_i32(source_position);
        print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn print_script(&self, script: Handle<Object>) {
        if is_script(script.deref_object()) {
            let name_or_url = cast::<Script, Object, _, Handle_2<Script>>(script).get_name_or_source_url();
            if is_string(name_or_url) {
                rt::object!(
                    string,
                    current_name = cast::<
                        crate::src::objects::string::String,
                        Object,
                        _,
                        Tagged<crate::src::objects::string::String>,
                    >(name_or_url)
                    .to_std_string()
                );
                if eq(current_name, self.prev_script_name.p()) {
                    print_str(
                        print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" in ".p()),
                        *REPEAT_MARKER.p(),
                    );
                } else {
                    print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" in ".p());
                    print_string(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), current_name);
                    self.prev_script_name.assign_move(current_name);
                }
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn append(&self, value: Tagged<crate::src::objects::string::String>) {
        rt::temp!(t, string);
        print_string(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
            value.to_std_string(t.p());
            t.live()
        });
    }

    #[inline]
    pub unsafe fn build(&self, ret: Ptr<string>) {
        print_str(
            print_str(self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), *END_MARKER.p()),
            c"\n".p(),
        );
        self.out.str(ret);
    }

    #[inline]
    pub unsafe fn has_more_space(&self) -> bool {
        let current =
            self.out.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().tellp().to_i64()
                as usize;
        current < self.max_length
    }
}

impl rt::Destroy for MinimalStackPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut MinimalStackPrinter) { MinimalStackPrinter::destroy(&*this) }
}

impl Isolate {
    pub unsafe fn build_minimal_stack(&self, ret: Ptr<string>, max_length: usize) {
        rt::dcheck!(self.thread_id().eq(ThreadId::current()));
        let _scope = rt::scoped(HandleScope::new(self.p()));
        rt::object!(printer = MinimalStackPrinter::construct(max_length));
        visit_stack_minimal_stack_printer(self.p(), printer, STACK_TRACE_OPTIONS, AllowAllocation::new(false));
        printer.build(ret);
    }
}

pub const STACK_TRACE_OPTIONS: StackTraceOptions =
    StackTrace::DETAILED | StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS;

impl Isolate {
    /// Prints minimal stack trace without allocating on the V8 heap (native
    /// allocations are allowed). Used for printing the JS stack on OOM errors.
    pub unsafe fn print_minimal_stack(&self, out: Ptr<IOFILE>) {
        rt::object!(string, stack = self.build_minimal_stack(usize::MAX));
        fputs(stack.c_str().raw(), out.raw());
    }

    /// Reports the minimal stack trace as a crash key. Used for OOM errors.
    pub unsafe fn report_stack_as_crash_key(&self) {
        if !self.has_crash_key_string_callbacks() {
            return;
        }
        let maximum_stack_length_bytes: usize = 1024;
        rt::object!(string, stack = self.build_minimal_stack(maximum_stack_length_bytes));
        self.add_crash_key_string(c"v8-oom-stack".p(), CrashKeySize::Size1024, stack.to_basic_string_view());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_failed_access_check_callback(&self, callback: Option<unsafe fn(usize, u32, usize)>) {
        self.thread_local_top_mut().m().failed_access_check_callback = callback;
    }

    pub unsafe fn report_failed_access_check(&self, receiver: DirectHandle<JSObject>) -> MaybeDirectHandle<Object> {
        if self.thread_local_top_mut().failed_access_check_callback.is_none() {
            throw_new_error_5!(self.p(), new_type_error(MessageTemplate::NoAccess));
        }
        // DCHECK(is_access_check_needed(*receiver));
        rt::dcheck!(!self.context().base.is_null());
        // Get the data object from access check info.
        let _scope = rt::scoped(HandleScope::new(self.p()));
        let access_check_info = AccessCheckInfo::get(self.p(), receiver);
        if access_check_info.base.is_null() {
            throw_new_error_5!(self.p(), new_type_error(MessageTemplate::NoAccess));
        }
        let data = direct_handle_tagged::<Object, _, Handle<Object>>(access_check_info.data(), self.p());
        {
            // Leaving JavaScript.
            let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(self.p()));
            rt::known(self.thread_local_top_mut().failed_access_check_callback)(
                rt::same_bytes(Utils::to_local_js_object(receiver)),
                AccessType::ACCESS_HAS as u32,
                rt::same_bytes(Utils::to_local_object(data)),
            );
        }
        let isolate = self.p();
        if isolate.has_exception() {
            return MaybeDirectHandle::<Object>::new();
        }
        // Throw exception even the callback forgot to do so.
        throw_new_error_5!(self.p(), new_type_error(MessageTemplate::NoAccess));
    }

    /// Returns if the given context may access the given global object. If
    /// the result is false, the exception is guaranteed to be
    /// set.
    pub unsafe fn may_access(
        &self,
        accessing_context: DirectHandle<NativeContext>,
        receiver: DirectHandle<JSObject>,
    ) -> bool {
        // DCHECK(is_js_global_proxy(*receiver) || is_access_check_needed(*receiver));
        // Check for compatibility between the security tokens in the
        // current lexical context and the accessed object.

        // During bootstrapping, callback functions are not enabled yet.
        if self.bootstrapper().is_active() {
            return true;
        }
        if is_js_global_proxy_heap_object(receiver.deref().base) {
            let receiver_context =
                cast::<JSGlobalProxy, JSObject, _, Tagged<JSGlobalProxy>>(receiver.deref()).get_creation_context();
            if !receiver_context.to_bool() {
                return false;
            }
            if receiver_context.deref_mut_2().has_same_security_token_as(accessing_context.deref()) {
                return true;
            }
        }
        let _scope = rt::scoped(HandleScope::new(self.p()));
        let access_check_info = AccessCheckInfo::get(self.p(), receiver);
        if access_check_info.base.is_null() {
            return false;
        }
        let fun_obj = access_check_info.callback().base;
        let callback = to_c_data_api_access_check_callback_tag(self.p(), fun_obj);
        let data = direct_handle_tagged::<Object, _, Handle<Object>>(access_check_info.data(), self.p());
        // Leaving JavaScript.
        let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(self.p()));
        rt::known(callback)(
            rt::same_bytes(Utils::to_local_native_context(accessing_context)),
            rt::same_bytes(Utils::to_local_js_object(receiver)),
            rt::same_bytes(Utils::to_local_object(data)),
        )
    }

    /// Out of resource exception helpers.
    pub unsafe fn stack_overflow(&self) -> TaggedObject {
        rt::dcheck!(get_current_stack_position() >= self.stack_guard().real_climit().wrapping_sub((8 * KB) as usize));
        if V8_FLAGS.correctness_fuzzer_suppressions.to_value() {
            fatal_no_security_impact(c"Aborting on stack overflow".p(), rt::va!());
        }
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.p()));
        let _scope = rt::scoped(HandleScope::new(self.p()));
        let fun = <DirectHandle<JSFunction>>::from_handle(self.range_error_function());
        let msg =
            DirectHandle::<Object, Handle<Object>>::from_handle_string(self.factory().new_string_from_ascii_checked(
                MessageFormatter::template_string(MessageTemplate::StackOverflow),
                AllocationType::Young,
            ));
        let options = DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.factory().undefined_value());
        let no_caller = DirectHandle::<Object, Handle<Object>>::new();
        let mut exception = <DirectHandle<JSObject>>::new();
        let isolate = self.p();
        if !ErrorUtils::construct_with_mode(
            self.p(),
            fun,
            DirectHandle::from_direct_handle_js_function(fun),
            msg,
            options,
            FrameSkipMode::SKIP_NONE,
            no_caller,
            StackTraceCollection::Enabled,
        )
        .to_direct_handle_direct_handle_ptr(exception.p())
        {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        JSObject::add_property(
            self.p(),
            exception,
            DirectHandle::from_handle_symbol(self.factory().wasm_uncatchable_symbol()),
            DirectHandle::from_handle_true(self.factory().true_value()),
            NONE,
        );
        self.throw(TaggedObject::from_tagged_impl(exception.deref().base.base), Ptr::null(), true);
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(self.heap_mut()).exception().base.base.base)
    }

    pub unsafe fn throw_at(&self, exception: DirectHandle<JSObject>, location: Ptr<MessageLocation>) -> TaggedObject {
        let key_start_pos = <DirectHandle<Name>>::from_handle_symbol(self.factory().error_start_pos_symbol());
        Object::set_property_isolate(
            self.p(),
            DirectHandle::from_direct_handle_js_object(exception),
            key_start_pos,
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(location.start_pos()), self.p())),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .check();
        let key_end_pos = <DirectHandle<Name>>::from_handle_symbol(self.factory().error_end_pos_symbol());
        Object::set_property_isolate(
            self.p(),
            DirectHandle::from_direct_handle_js_object(exception),
            key_end_pos,
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(location.end_pos()), self.p())),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .check();
        let key_script = <DirectHandle<Name>>::from_handle_symbol(self.factory().error_script_symbol());
        Object::set_property_isolate(
            self.p(),
            DirectHandle::from_direct_handle_js_object(exception),
            key_script,
            DirectHandle::from_handle_script(location.script()),
            StoreOrigin::MaybeKeyed,
            just(ShouldThrow::ThrowOnError),
        )
        .check();
        self.throw(TaggedObject::from_tagged_impl(exception.deref().base.base), location, false)
    }

    pub unsafe fn terminate_execution(&self) -> TaggedObject {
        self.throw(
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.p()).termination_exception().base.base.base,
            ),
            Ptr::null(),
            false,
        )
    }

    pub unsafe fn cancel_terminate_execution(&self) {
        if !self.is_execution_terminating() {
            return;
        }
        self.clear_internal_exception();
        if !self.try_catch_handler().is_null() {
            self.try_catch_handler().reset_internal();
        }
    }

    pub unsafe fn check_termination_after_callback(&self) -> bool {
        if self.has_exception() {
            // DCHECK_IMPLIES(v8_flags.strict_termination_checks, is_execution_terminating());
            return true;
        }
        if self.debug().is_restart_frame_scheduled() {
            self.terminate_execution();
            return true;
        }
        false
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn request_interrupt(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let _access = rt::scoped(ExecutionAccess::new(self.p()));
        self.api_interrupts_queue.push_move::<32>(Ptr::to(&mut pair::<
            Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
            Ptr<rt::c_void>,
        >::with_u1(callback, data)));
        self.stack_guard().request_api_interrupt();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn invoke_api_interrupt_callbacks(&self) {
        let _scope = rt::scoped(ApiInterruptScope::new(self.p()));
        // Note: callback below should be called outside of execution access lock.
        loop {
            let entry =
                pair::<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, Ptr<rt::c_void>>::new_fn_2();
            {
                let _access = rt::scoped(ExecutionAccess::new(self.p()));
                if self.api_interrupts_queue.empty() {
                    return;
                }
                entry.assign(self.api_interrupts_queue.front::<32>());
                self.api_interrupts_queue.pop_2::<32>();
            }
            let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(self.p()));
            let _handle_scope = rt::scoped(HandleScope::new(self.p()));
            // API interrupt callbacks are forbidden from executing JavaScript on the
            // interrupted Isolate (see v8::Isolate::request_interrupt contract in
            // v8-isolate.h: "Registered |callback| must not reenter interrupted
            // Isolate.").

            rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.p()));
            rt::known(entry.first)(self.p().raw() as *mut v8_isolate::Isolate, entry.second.raw());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiInterruptScope {
    pub isolate: Ptr<Isolate>,
}

impl ApiInterruptScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate };
        rt::dcheck!(0 <= this.isolate.api_interrupt_depth);
        rt::dcheck!(this.isolate.api_interrupt_depth < i32::MAX);
        this.isolate.m().api_interrupt_depth = this.isolate.api_interrupt_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(0 < self.isolate.api_interrupt_depth);
        self.isolate.m().api_interrupt_depth = self.isolate.api_interrupt_depth.wrapping_sub(1);
    }
}

impl rt::Destroy for ApiInterruptScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ApiInterruptScope) { ApiInterruptScope::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Isolate {
    pub unsafe fn request_invalidate_no_profiling_protector(&self) {
        // This request might be triggered from arbitrary thread but protector
        // invalidation must happen on the main thread, so use Api interrupt
        // to achieve that.
        self.request_interrupt(
            Some(|isolate: *mut v8_isolate::Isolate, _: *mut rt::c_void| {
                let isolate = Ptr::new(isolate);
                let i_isolate = isolate.cast::<Self>();
                if Protectors::is_no_profiling_intact(i_isolate) {
                    Protectors::invalidate_no_profiling(i_isolate);
                }
            }),
            Ptr::null(),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn report_bootstrapping_exception(
    exception: DirectHandle<Object, Handle<Object>>,
    location: Ptr<MessageLocation>,
) {
    OS::print_error(c"Exception thrown during bootstrapping\n".p(), rt::va!());
    if location.is_null() || location.script().base.is_null() {
        return;
    }
    // We are bootstrapping and caught an error where the location is set
    // and we have a script for the location.
    // In this case we could have an extension (or an internal error
    // somewhere) and we print out the line number at which the error occurred
    // to the console for easier debugging.
    let line_number = location.script().get_line_number(location.start_pos()).wrapping_add(1);
    if is_string(exception.deref_object()) && is_string(location.script().name()) {
        OS::print_error(c"Extension or internal compilation error: %s in %s at line %d.\n".p(), rt::va!(rt::scoped(cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(exception.deref_object()).to_c_string(Ptr::null())).0.get(), rt::scoped(cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(location.script().name()).to_c_string(Ptr::null())).0.get(), line_number));
    } else if is_string(location.script().name()) {
        OS::print_error(c"Extension or internal compilation error in %s at line %d.\n".p(), rt::va!(rt::scoped(cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(location.script().name()).to_c_string(Ptr::null())).0.get(), line_number));
    } else if is_string(exception.deref_object()) {
        OS::print_error(c"Extension or internal compilation error: %s.\n".p(), rt::va!(rt::scoped(cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(exception.deref_object()).to_c_string(Ptr::null())).0.get()));
    } else {
        OS::print_error(c"Extension or internal compilation error.\n".p(), rt::va!());
    }
}

impl Isolate {
    pub unsafe fn create_message_or_abort(
        &self,
        exception: DirectHandle<Object, Handle<Object>>,
        location: Ptr<MessageLocation>,
    ) -> DirectHandle<JSMessageObject> {
        let message_obj = <DirectHandle<JSMessageObject>>::from_handle(self.create_message(exception, location));
        // If the abort-on-uncaught-exception flag is specified, and if the
        // embedder didn't specify a custom uncaught exception callback,
        // or if the custom callback determined that V8 should abort, then
        // abort.
        // Cache the flag on a static so that we can modify the value looked up below
        // in the presence of read-only flags.
        if ABORT_ON_UNCAUGHT_EXCEPTION_GUARD.begin() {
            *ABORT_ON_UNCAUGHT_EXCEPTION.p().m() = V8_FLAGS.abort_on_uncaught_exception.to_value();
            ABORT_ON_UNCAUGHT_EXCEPTION_GUARD.end();
        }
        if *ABORT_ON_UNCAUGHT_EXCEPTION.p() {
            let prediction = self.predict_exception_catcher();
            if matches!(prediction, CatchType::NOT_CAUGHT | CatchType::CAUGHT_BY_EXTERNAL)
                && (self.abort_on_uncaught_exception_callback.is_none()
                    || rt::known(self.abort_on_uncaught_exception_callback)(self.p().raw() as *mut v8_isolate::Isolate))
            {
                // Prevent endless recursion.
                *ABORT_ON_UNCAUGHT_EXCEPTION.p().m() = false;
                // This flag is intended for use by JavaScript developers, so
                // print a user-friendly stack trace (not an internal one).
                printf_io_file(
                    *stderr.p(),
                    c"%s\n\nFROM\n".p(),
                    rt::va!(
                        rt::scoped(MessageHandler::get_localized_message(
                            self.p(),
                            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(message_obj)
                        ))
                        .0
                        .get()
                    ),
                );
                rt::object!(stack_trace_stream = ostringstream::construct());
                self.print_current_stack_trace(stack_trace_stream.cast(), None);
                {
                    let a = *stderr.p();
                    rt::object!(string, t = stack_trace_stream.str());
                    printf_io_file(a, c"%s".p(), rt::va!(t.c_str()));
                }
                OS::abort();
            }
        }
        message_obj
    }
}

/// If the abort-on-uncaught-exception flag is specified, and if the
/// embedder didn't specify a custom uncaught exception callback,
/// or if the custom callback determined that V8 should abort, then
/// abort.
/// Cache the flag on a static so that we can modify the value looked up below
/// in the presence of read-only flags.
pub static ABORT_ON_UNCAUGHT_EXCEPTION: rt::Global<bool> = rt::Global::zeroed();

pub static ABORT_ON_UNCAUGHT_EXCEPTION_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Isolate {
    #[cfg(not(feature = "libv8.so"))]
    /// Exception throwing support. The caller should use the result of Throw() as
    /// its return value. Returns the Exception sentinel.
    pub unsafe fn throw(
        &self,
        raw_exception: TaggedObject,
        mut location: Ptr<MessageLocation>,
        is_stack_overflow: bool,
    ) -> TaggedObject {
        if self.has_exception() {
            // A termination exception may have been thrown while preparing
            // {raw_exception}, e.g. by the near heap limit callback
            // (crbug.com/409487530).
            // In this case ignore the current error and propagate the termination
            // exception instead. Any other kind of exception is unexpected.
            rt::dcheck!(is_termination_exception_object(self.exception()));
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_heap(self.heap_mut()).exception().base.base.base,
            );
        }
        // DCHECK_IMPLIES(is_hole(raw_exception), raw_exception == ReadOnlyRoots{this}.termination_exception());
        check!(self.is_on_central_stack(), c"IsOnCentralStack()");
        let _scope = rt::scoped(HandleScope::new(self.p()));
        let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(raw_exception, self.p());
        if V8_FLAGS.print_all_exceptions.to_value() {
            printf(c"=========================================================\n".p(), rt::va!());
            printf(c"Exception thrown:\n".p(), rt::va!());
            if !location.is_null() {
                let script = <DirectHandle<Script>>::from_handle(location.script());
                let name = DirectHandle::<Object, Handle<Object>>::with_object_object(
                    script.get_name_or_source_url(),
                    self.p(),
                );
                printf(c"at ".p(), rt::va!());
                if is_string(name.deref_object()) && cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(name.deref_object()).length() > 0 {
                    cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(name.deref_object()).print_on(*stdout.p());
                } else {
                    printf(c"<anonymous>".p(), rt::va!());
                }
                printf(c", line %d\n".p(), rt::va!(script.get_line_number(location.start_pos()).wrapping_add(1)));
            }
            print(exception.deref_object());
            printf(c"Stack Trace:\n".p(), rt::va!());
            self.print_stack(*stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
            printf(c"=========================================================\n".p(), rt::va!());
        }
        // Determine whether a message needs to be created for the given exception
        // depending on the following criteria:
        // 1) Uncatchable termination exceptions: No message is ever reported or
        //    propagated to v8::TryCatch, so skip message creation (and stack
        //    walking).
        // 2) External v8::TryCatch missing: Always create a message because any
        //    JavaScript handler for a finally-block might re-throw to top-level.
        // 3) External v8::TryCatch exists: Only create a message if the handler
        //    captures messages or is verbose (which reports despite the catch).
        // 4) ReThrow from v8::TryCatch: The message from a previous throw still
        //    exists and we preserve it instead of creating a new message.
        let requires_message = self.is_catchable_by_javascript(exception.deref_object())
            && (self.try_catch_handler().is_null()
                || self.try_catch_handler().is_verbose()
                || self.try_catch_handler().capture_message());
        let rethrowing_message = self.thread_local_top_mut().rethrowing_message != 0;
        self.thread_local_top_mut().m().rethrowing_message = false as u8;
        // Notify debugger of exception.
        if self.is_catchable_by_javascript(exception.deref_object()) {
            let message = DirectHandle::<Object, Handle<Object>>::with_object_object(self.pending_message(), self.p());
            let maybe_exception = self.debug().on_throw(exception, is_stack_overflow);
            if maybe_exception.base.has_value() {
                return *maybe_exception.deref_mut_2();
            }
            // Restore the message in case it was clobbered by debugger.
            self.set_pending_message(message.deref_object());
        }
        // Generate the message if required.
        if requires_message && !rethrowing_message {
            rt::local!(computed_location = MessageLocation::construct());
            // If no location was specified we try to use a computed one instead.
            if location.is_null() && self.compute_location(computed_location) {
                location = computed_location;
            }
            if self.bootstrapper().is_active() {
                // It's not safe to try to make message objects or collect stack traces
                // while the bootstrapper is active since the infrastructure may not have
                // been properly initialized.
                report_bootstrapping_exception(exception, location);
            } else {
                let message_obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_message_object(
                    self.create_message_or_abort(exception, location),
                );
                self.set_pending_message(message_obj.deref_object());
            }
        }
        // Set the exception being thrown.
        self.set_exception(exception.deref_object());
        self.propagate_exception_to_external_try_catch(self.top_exception_handler_type(exception.deref_object()));
        if V8_FLAGS.experimental_report_exceptions_from_callbacks.to_value()
            && self.exception_propagation_callback.is_some()
            && !rethrowing_message
            && !self.preprocessing_exception
        {
            // Don't preprocess exceptions that might happen inside
            // |exception_propagation_callback|.
            self.m().preprocessing_exception = true;
            self.notify_exception_propagation_callback();
            self.m().preprocessing_exception = false;
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(self.heap_mut()).exception().base.base.base)
    }

    /// Re-throw an exception.  This involves no error reporting since error
    /// reporting was handled when the exception was thrown originally.
    /// The first overload doesn't set the corresponding pending message, which
    /// has to be set separately or be guaranteed to not have changed.
    pub unsafe fn re_throw(&self, exception: TaggedObject) -> TaggedObject {
        rt::dcheck!(!self.has_exception());
        // Set the exception being re-thrown.
        self.set_exception(exception);
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(self.heap_mut()).exception().base.base.base)
    }

    pub unsafe fn re_throw_with_message(&self, exception: TaggedObject, message: TaggedObject) -> TaggedObject {
        rt::dcheck!(!self.has_exception());
        rt::dcheck!(!self.has_pending_message());
        self.set_pending_message(message);
        self.re_throw(exception)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Find the correct handler for the current exception. This also
    /// clears and returns the current exception.
    /// namespace internal
    pub unsafe fn unwind_and_find_handler(&self) -> TaggedObject {
        // TODO(v8:12676): Fix gcmole failures in this function.
        // The topmost_script_having_context value becomes outdated after frames
        // unwinding.
        self.clear_topmost_script_having_context();
        let exception = self.exception();
        let found_handler = move |iter: Ptr<StackFrameIterator>,
                                  context: Tagged<contexts::Context>,
                                  instruction_start: usize,
                                  handler_offset: isize,
                                  constant_pool_address: usize,
                                  handler_sp: usize,
                                  handler_fp: usize,
                                  num_frames_above_handler: i32|
              -> TaggedObject {
            // Store information to be consumed by the c_entry.
            self.thread_local_top_mut().m().pending_handler_context = context;
            self.thread_local_top_mut().m().pending_handler_entrypoint =
                instruction_start.wrapping_add(handler_offset as usize);
            self.thread_local_top_mut().m().pending_handler_constant_pool = constant_pool_address;
            self.thread_local_top_mut().m().pending_handler_fp = handler_fp;
            self.thread_local_top_mut().m().pending_handler_sp = handler_sp;
            self.thread_local_top_mut().m().num_frames_above_pending_handler = num_frames_above_handler as usize;
            // If the exception was caught in a different stack, process all
            // intermediate stack switches.
            // This cannot be done during unwinding because the stack switching state
            // must stay consistent with the thread local top (see crbug.com/406053619).
            let mut active_stack = self.isolate_data.active_stack();
            if !active_stack.is_null() {
                let mut parent: Ptr<StackMemory> = Ptr::null();
                let mut suspender = self.isolate_data_mut().active_suspender();
                while active_stack != iter.wasm_stack() {
                    parent = active_stack.jmpbuf().parent;
                    let _cmp = matches!(parent.jmpbuf().state, StackState::Inactive);
                    rt::check!(_cmp, v8_fatal, c"parent->jmpbuf()->state == wasm::JumpBuffer::Inactive");
                    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
                        printf(c"Switch from stack %d to %d (throw)\n".p(), rt::va!(active_stack.id(), parent.id()));
                    }
                    self.switch_stacks_retired(active_stack, parent, NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
                    if suspender.has_parent() && parent == suspender.parent().stack() {
                        // Exception escapes the current suspender, unwind to the parent.
                        // DCHECK_NULL(suspender->stack());
                        suspender = suspender.parent();
                        suspender.set_stack(Ptr::null());
                    }
                    self.retire_wasm_stack(active_stack);
                    active_stack = parent;
                }
                if !parent.is_null() {
                    // We switched at least once, update the active continuation.
                    self.isolate_data.set_active_stack(active_stack);
                    self.isolate_data_mut().set_active_suspender(suspender);
                }
            }
            // The unwinder is running on the central stack. If the target frame is in a
            // secondary stack, update the central stack flags and the stack limit.
            let stack_address: usize = if handler_sp != NULL_ADDRESS { handler_sp } else { handler_fp };
            if !self.is_on_central_stack_with_addr(stack_address) {
                self.thread_local_top_mut().m().is_on_central_stack_flag = false as u8;
                iter.wasm_stack().shrink_to(stack_address);
                let limit = iter.wasm_stack().jslimit().raw() as usize;
                self.stack_guard().set_stack_limit_for_stack_switching(limit);
                iter.wasm_stack().clear_stack_switch_info();
            }
            // Return and clear exception. The contract is that:
            // (1) the exception is stored in one place (no duplication), and
            // (2) within generated-code land, that one place is the return register.
            // If/when we unwind back into C++ (returning to the js_entry stub,
            // or to Execution::call_wasm), the returned exception will be sent
            // back to isolate->set_exception(...).
            self.clear_internal_exception();
            exception
        };
        // Special handling of termination exceptions, uncatchable by JavaScript and
        // Wasm code, we unwind the handlers until the top ENTRY handler is found.
        let catchable_by_js = self.is_catchable_by_javascript(exception);
        if !catchable_by_js && !self.context().base.is_null() {
            // Because the array join stack will not pop the elements when throwing the
            // uncatchable terminate exception, we need to clear the array join stack to
            // avoid leaving the stack in an invalid state.
            // See also CycleProtectedArrayJoin.
            self.raw_native_context()
                .set_array_join_stack(ReadOnlyRoots::from_isolate(self.p()).undefined_value().base.base);
        }
        // Compute handler and stack unwinding information by performing a full walk
        // over the stack and dispatching according to the frame type.
        let mut ignore_next_frame = false;
        rt::local!(iter = StackFrameIterator::construct_with_thread_local_top(self.p(), self.thread_local_top_mut()));
        loop {
            'next: {
                if ignore_next_frame {
                    ignore_next_frame = false;
                    // Since we are skipping the next frame, we must manually perform the
                    // unwinding cleanup for it here, as the 'continue' will bypass the
                    // cleanup at the end of the loop body.
                    if iter.frame().is_optimized_js() {
                        self.materialized_object_store.remove(iter.frame().fp());
                    }
                    break 'next;
                }
                let visited_frames = iter.frame().iteration_depth() as i32;
                if iter.frame().type_() == StackFrame::WASM_JSPI {
                    if catchable_by_js
                        && iter.frame().lookup_code().builtin_id() != builtin::JSToWasmStressSwitchStacksAsm
                    {
                        let code = self.builtins().code(builtin::WasmReturnPromiseOnSuspendAsm);
                        rt::local!(table = HandlerTable::construct(code));
                        let instruction_start = code.instruction_start_with_isolate(self.p(), iter.frame().pc());
                        let handler_offset = table.lookup_return(0);
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            instruction_start,
                            handler_offset as isize,
                            NULL_ADDRESS,
                            iter.frame().sp(),
                            iter.frame().fp(),
                            visited_frames,
                        );
                    } else {
                        // Just walk across the stack switch here. We only process it once we
                        // have reached the handler.
                        break 'next;
                    }
                }
                // Handler must exist.
                rt::dcheck!(!StackFrameIteratorBase::done(&*iter));
                let frame = iter.frame();
                // The debugger implements the "restart frame" feature by throwing a
                // terminate exception. Check and if we need to restart `frame`,
                // jump into the `RestartFrameTrampoline` builtin instead of
                // a catch handler.
                // Optimized frames take a detour via the deoptimizer before also jumping
                // to the `RestartFrameTrampoline` builtin.
                if self.debug().should_restart_frame(frame.id()) {
                    self.cancel_terminate_execution();
                    check!(!catchable_by_js, c"!catchable_by_js");
                    check!(frame.is_javascript(), c"frame->is_javascript()");
                    if frame.is_optimized_js() {
                        let code = frame.lookup_code();
                        // The debugger triggers lazy deopt for the "to-be-restarted" frame
                        // immediately when the CDP event arrives while paused.
                        check!(code.marked_for_deoptimization(), c"code->marked_for_deoptimization()");
                        self.set_deoptimizer_lazy_throw(true);
                        // Jump directly to the optimized frames return, to immediately fall
                        // into the deoptimizer.
                        let mut offset = frame.pc().wrapping_sub(code.instruction_start()) as i32;
                        // Compute the stack pointer from the frame pointer. This ensures that
                        // argument slots on the stack are dropped as returning would.
                        // Note: Needed by the deoptimizer to rematerialize frames.
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(code.stack_slots().wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            code.instruction_start(),
                            offset as isize,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    self.debug().clear_restart_frame();
                    let code = self.builtins().code_handle(builtin::RestartFrameTrampoline).deref();
                    return found_handler(
                        iter,
                        <Tagged<contexts::Context>>::new(),
                        code.instruction_start(),
                        0,
                        code.constant_pool(),
                        NULL_ADDRESS,
                        frame.fp(),
                        visited_frames,
                    );
                }
                match frame.type_() {
                    StackFrame::ENTRY | StackFrame::CONSTRUCT_ENTRY => {
                        // For js_entry frames we always have a handler.
                        let handler = frame.top_handler();
                        // Restore the next handler.
                        self.thread_local_top_mut().m().handler = handler.next_address();
                        // Gather information from the handler.
                        let code = frame.lookup_code();
                        rt::local!(table = HandlerTable::construct(code));
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            code.instruction_start_with_isolate(self.p(), frame.pc()),
                            table.lookup_return(0) as isize,
                            code.constant_pool(),
                            handler.address().wrapping_add(StackHandlerConstants::SIZE as usize),
                            0,
                            visited_frames,
                        );
                    }
                    StackFrame::C_WASM_ENTRY => {
                        let handler = frame.top_handler();
                        self.thread_local_top_mut().m().handler = handler.next_address();
                        let code = frame.lookup_code();
                        rt::local!(table = HandlerTable::construct(code));
                        let instruction_start = code.instruction_start();
                        let return_offset = frame.pc().wrapping_sub(instruction_start) as i32;
                        let handler_offset = table.lookup_return(return_offset);
                        rt::dcheck!(-1 != handler_offset);
                        // Compute the stack pointer from the frame pointer. This ensures that
                        // argument slots on the stack are dropped as returning would.
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(code.stack_slots().wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            instruction_start,
                            handler_offset as isize,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    StackFrame::WASM => 'switch: {
                        if !self.is_catchable_by_wasm(exception) {
                            break 'switch;
                        }
                        let wasm_frame = frame.cast::<WasmFrame>();
                        let wasm_code = get_wasm_code_manager().lookup_code_isolate(self.p(), frame.pc());
                        let mut offset = wasm_frame.lookup_exception_handler_in_table();
                        if offset < 0 {
                            break 'switch;
                        }
                        // Compute the stack pointer from the frame pointer. This ensures that
                        // argument slots on the stack are dropped as returning would.
                        // The stack slot count needs to be adjusted for Liftoff frames. It has
                        // two components: the fixed frame slots, and the maximum number of
                        // registers pushed on top of the frame in out-of-line code. We know
                        // that we are not currently in an OOL call, because OOL calls don't
                        // have exception handlers. So we subtract the OOL spill count from the
                        // total stack slot count to compute the actual frame size:
                        let stack_slots = wasm_code.stack_slots().wrapping_sub(wasm_code.ool_spills());
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            wasm_code.instruction_start(),
                            offset as isize,
                            wasm_code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    StackFrame::WASM_LIFTOFF_SETUP => {
                        // The WasmLiftoffFrameSetup builtin doesn't throw, and doesn't call
                        // out to user code that could throw.
                        unreachable!();
                    }
                    StackFrame::MAGLEV | StackFrame::TURBOFAN_JS => 'switch: {
                        // For optimized frames we perform a lookup in the handler table.
                        if !catchable_by_js {
                            break 'switch;
                        }
                        let opt_frame = frame.cast::<OptimizedJSFrame>();
                        let mut offset = opt_frame.lookup_exception_handler_in_table(Ptr::null(), Ptr::null());
                        if offset < 0 {
                            break 'switch;
                        }
                        // The code might be an optimized code or a turbofanned builtin.
                        let code = frame.lookup_code();
                        // Compute the stack pointer from the frame pointer. This ensures
                        // that argument slots on the stack are dropped as returning would.
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(code.stack_slots().wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
                        // TODO(bmeurer): Turbofanned BUILTIN frames appear as TURBOFAN_JS,
                        // but do not have a code kind of TURBOFAN_JS.
                        if code_kind_can_deoptimize(code.kind()) && code.marked_for_deoptimization() {
                            // If the target code is lazy deoptimized, we jump to the original
                            // return address, but we make a note that we are throwing, so
                            // that the deoptimizer can do the right thing.
                            offset = frame.pc().wrapping_sub(code.instruction_start()) as i32;
                            self.set_deoptimizer_lazy_throw(true);
                        }
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            code.instruction_start_with_isolate(self.p(), frame.pc()),
                            offset as isize,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    StackFrame::STUB => 'switch: {
                        // Some stubs are able to handle exceptions.
                        if !catchable_by_js {
                            break 'switch;
                        }
                        let stub_frame = frame.cast::<StubFrame>();
                        rt::dcheck!(get_wasm_code_manager().lookup_code_isolate(self.p(), frame.pc()).is_null());
                        // The code might be a dynamically generated stub or a turbofanned
                        // embedded builtin.
                        let code = stub_frame.lookup_code();
                        if !code.is_turbofanned() || !code.has_handler_table() {
                            break 'switch;
                        }
                        let mut offset = stub_frame.lookup_exception_handler_in_table();
                        if offset < 0 {
                            break 'switch;
                        }
                        // Compute the stack pointer from the frame pointer. This ensures
                        // that argument slots on the stack are dropped as returning would.
                        let return_sp = frame
                            .fp()
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                            .wrapping_sub(code.stack_slots().wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize);
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            code.instruction_start_with_isolate(self.p(), frame.pc()),
                            offset as isize,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    StackFrame::INTERPRETED | StackFrame::BASELINE => 'switch: {
                        // For interpreted frame we perform a range lookup in the handler table.
                        if !catchable_by_js {
                            break 'switch;
                        }
                        let js_frame = UnoptimizedJSFrame::cast_mut(frame);
                        let register_slots = UnoptimizedFrameConstants::register_stack_slot_count(
                            js_frame.get_bytecode_array().register_count(),
                        );
                        let mut context_reg: i32 = 0; // Will contain register index holding context.
                        let mut offset = js_frame.lookup_exception_handler_in_table(context_reg.p(), Ptr::null());
                        if offset < 0 {
                            break 'switch;
                        }
                        // Compute the stack pointer from the frame pointer. This ensures that
                        // argument slots on the stack are dropped as returning would.
                        // Note: This is only needed for interpreted frames that have been
                        //       materialized by the deoptimizer. If there is a handler frame
                        //       in between then {frame->sp()} would already be correct.
                        let return_sp = frame
                            .fp()
                            .wrapping_sub(UnoptimizedFrameConstants::FIXED_FRAME_SIZE_FROM_FP as usize)
                            .wrapping_sub(register_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                        // Patch the bytecode offset in the interpreted frame to reflect the
                        // position of the exception handler. The special builtin below will
                        // take care of continuing to dispatch at that position. Also restore
                        // the correct context for the handler from the interpreter register.
                        let context = cast::<contexts::Context, Object, _, Tagged<contexts::Context>>(
                            js_frame.read_interpreter_register(context_reg),
                        );
                        rt::dcheck!(is_context_heap_object(context.base));
                        if frame.is_baseline() {
                            let sp_frame = BaselineFrame::cast_mut(js_frame.cast());
                            let code = sp_frame.lookup_code();
                            let pc_offset = sp_frame.get_pc_for_bytecode_offset(offset);
                            // Patch the context register directly on the frame, so that we don't
                            // need to have a context read + write in the baseline code.
                            sp_frame.patch_context(context);
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                code.instruction_start(),
                                pc_offset,
                                code.constant_pool(),
                                return_sp,
                                sp_frame.fp(),
                                visited_frames,
                            );
                        } else {
                            InterpretedFrame::cast_mut(js_frame.cast()).patch_bytecode_offset(offset);
                            let code = self.builtins().code_handle(builtin::InterpreterEnterAtBytecode).deref();
                            // We subtract a frame from visited_frames because otherwise the
                            // shadow stack will drop the underlying interpreter entry trampoline
                            // in which the handler runs.
                            //
                            // An interpreted frame cannot be the first frame we look at
                            // because at a minimum, an exit frame into C++ has to separate
                            // it and the context in which this C++ code runs.
                            check_ge!(visited_frames, 1, c"visited_frames >= 1");
                            return found_handler(
                                iter,
                                context,
                                code.instruction_start(),
                                0,
                                code.constant_pool(),
                                return_sp,
                                frame.fp(),
                                visited_frames.wrapping_sub(1),
                            );
                        }
                    }
                    StackFrame::BUILTIN => {
                        // For builtin frames we are guaranteed not to find a handler.
                        if catchable_by_js {
                            check_eq!(
                                -1,
                                BuiltinFrame::cast(frame).lookup_exception_handler_in_table(Ptr::null(), Ptr::null()),
                                c"-1 == BuiltinFrame::cast(frame)->LookupExceptionHandlerInTable( nullptr, nullptr)"
                            );
                        }
                    }
                    StackFrame::INTERNAL => 'switch: {
                        if !catchable_by_js {
                            break 'switch;
                        }
                        let code = frame.gc_safe_lookup_code();
                        if code.builtin_id() == builtin::DeoptimizationEntry_LazyAfterFastCall {
                            // Deoptimization Entry builtin does the exception handling for the
                            // fast API if the fast API caller was marked for deoptimization.
                            // Therefore, even though `frame->fp()` says that we are coming from
                            // the Deoptimization Entry builtin, we have to do the stack unwinding
                            // as if we come from the fast call. The return address of the fast
                            // call is still stored in the isolate, so we can just load it from
                            // there.
                            let fast_call_pc = self.isolate_data_mut().fast_c_call_caller_pc();
                            let result = self.inner_pointer_to_code_cache().get_cache_entry(fast_call_pc).code;
                            check!(!result.arrow_mut().base.is_null(), c"!result->is_null()");
                            let caller_code = *result.value_mut();
                            let caller_offset = caller_code.get_offset_from_instruction_start(self.p(), fast_call_pc);
                            // Check if there is actually an exception handler registered at the
                            // return address of the fast call. If so, then we tell the
                            // deoptimizer of the exception and just return the Deoptimization
                            // Entry. Otherwise we iterate the stack further to find a handler.
                            rt::local!(
                                table = HandlerTable::construct(trusted_cast::<Code, GcSafeCode, _, _>(caller_code))
                            );
                            let handler_offset = table.lookup_return(caller_offset);
                            if handler_offset < 0 {
                                // No handler was registered for the fast call. The stack iteration
                                // would therefore continue with the next frame, which is the frame
                                // of the caller of the fast API call. We checked that frame already
                                // here, so there is no need to check it again. Additionally, the
                                // `pc` of the next frame is off by a call instruction, because for
                                // a normal deopt, the return address on the stack would point to
                                // the deopt exit of the call, but to reach the current code
                                // location, the deopt exit has already been called, to the address
                                // after the deopt exit is on the stack as the return address.
                                ignore_next_frame = true;
                                break 'switch;
                            }
                            // If the target code is lazy deoptimized, we jump to the original
                            // return address, but we make a note that we are throwing, so
                            // that the deoptimizer can do the right thing.
                            let mut offset = frame.pc().wrapping_sub(code.instruction_start()) as i32;
                            self.set_deoptimizer_lazy_throw(true);
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                code.instruction_start_with_isolate(self.p(), frame.pc()),
                                offset as isize,
                                code.constant_pool(),
                                frame.sp(),
                                frame.fp(),
                                visited_frames,
                            );
                        }
                    }
                    StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => 'switch: {
                        // Builtin continuation frames with catch can handle exceptions.
                        if !catchable_by_js {
                            break 'switch;
                        }
                        let js_frame = JavaScriptBuiltinContinuationWithCatchFrame::cast(frame);
                        js_frame.set_exception(exception);
                        // Reconstruct the stack pointer from the frame pointer.
                        let return_sp = js_frame.fp().wrapping_sub(js_frame.get_sp_to_fp_delta() as usize);
                        let code = js_frame.lookup_code();
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            code.instruction_start(),
                            0,
                            code.constant_pool(),
                            return_sp,
                            frame.fp(),
                            visited_frames,
                        );
                    }
                    _ => {
                        // All other types can not handle exception.
                    }
                }
                if frame.is_optimized_js() {
                    // Remove per-frame stored materialized objects.
                    self.materialized_object_store.remove(frame.fp());
                    // If there were any materialized objects, the code should be
                    // marked for deopt.
                    // DCHECK_IMPLIES(removed, frame->lookup_code()->marked_for_deoptimization());
                }
            }
            iter.advance();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameSummaryIterator {
    pub stack_iterator: StackFrameIterator,
    pub summaries: FrameSummaries,
    pub index: i32,
}

impl StackFrameSummaryIterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.summaries.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.stack_iterator.construct(isolate);
        self.m().summaries = rt::zeroed!(FrameSummaries);
        self.summaries.construct();
        self.m().index = 0;
        self.init_summaries();
    }

    #[inline]
    pub unsafe fn advance(&self) {
        if self.index == 0 {
            self.summaries.frames.clear_2();
            self.stack_iterator.advance();
            self.init_summaries();
        } else {
            self.m().index = self.index.wrapping_sub(1);
        }
    }

    #[inline]
    pub unsafe fn done(&self) -> bool { self.stack_iterator.done() }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<StackFrame> { self.stack_iterator.frame() }

    #[inline]
    // DCHECK(has_frame_summary());
    pub unsafe fn frame_summary(&self) -> Ptr<FrameSummary> { self.summaries.frames.index(self.index as usize) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.stack_iterator.isolate() }

    #[inline]
    pub unsafe fn init_summaries(&self) {
        while !self.done() && self.frame().is_javascript() {
            {
                rt::temp!(t, FrameSummaries);
                self.summaries.assign_move({
                    JavaScriptFrame::cast(self.frame()).dyn_summarize(t.p(), AllowAllocation::new(true));
                    t.live()
                });
            }
            if self.summaries.size() == 0 {
                // We may have encountered a Builtin::kWasmMethodWrapper. Skip it.
                self.stack_iterator.advance();
                continue;
            }
            rt::dcheck!(self.summaries.size() > 0);
            self.m().index = self.summaries.size().wrapping_sub(1);
            break;
        }
    }
}

impl rt::Destroy for StackFrameSummaryIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackFrameSummaryIterator) { StackFrameSummaryIterator::destroy(&*this) }
}

pub unsafe fn catch_prediction_for(builtin_id: Builtin) -> CatchPrediction {
    match builtin_id {
        builtin::AsyncFromSyncIteratorPrototypeNext => CatchPrediction::PROMISE,
        builtin::AsyncFromSyncIteratorPrototypeReturn => CatchPrediction::PROMISE,
        builtin::AsyncFromSyncIteratorPrototypeThrow => CatchPrediction::PROMISE,
        builtin::AsyncFunctionAwait => CatchPrediction::PROMISE,
        builtin::AsyncGeneratorResolve => CatchPrediction::PROMISE,
        builtin::AsyncGeneratorAwait => CatchPrediction::PROMISE,
        builtin::PromiseAll => CatchPrediction::PROMISE,
        builtin::PromiseAny => CatchPrediction::PROMISE,
        builtin::PromiseConstructor => CatchPrediction::PROMISE,
        builtin::PromiseConstructorLazyDeoptContinuation => CatchPrediction::PROMISE,
        builtin::PromiseFulfillReactionJob => CatchPrediction::PROMISE,
        builtin::PromiseRejectReactionJob => CatchPrediction::PROMISE,
        builtin::PromiseRace => CatchPrediction::PROMISE,
        builtin::PromiseTry => CatchPrediction::PROMISE,
        builtin::ResolvePromise => CatchPrediction::PROMISE,
        builtin::AsyncDisposeFromSyncDispose => CatchPrediction::PROMISE,
        _ => CatchPrediction::UNCAUGHT,
    }
}

pub unsafe fn predict_exception_from_bytecode(bytecode: Tagged<BytecodeArray>, code_offset: i32) -> CatchPrediction {
    rt::local!(table = HandlerTable::construct_from_bytecode_array(bytecode));
    let handler_index = table.lookup_handler_index_for_range(code_offset);
    if handler_index < 0 {
        return CatchPrediction::UNCAUGHT;
    }
    table.get_range_prediction(handler_index as u32)
}

pub unsafe fn predict_exception(summary: Ptr<FrameSummary>, isolate: Ptr<Isolate>) -> CatchPrediction {
    if !summary.is_java_script() {
        // This can happen when WASM is inlined by TurboFan. For now we ignore
        // frames that are not JavaScript.
        // TODO(https://crbug.com/349588762): We should also check Wasm code
        // for exception handling.
        return CatchPrediction::UNCAUGHT;
    }
    let code = <DirectHandle<AbstractCode>>::from_handle(summary.as_java_script().abstract_code());
    if matches!(code.kind(), CodeKind::BUILTIN) {
        return catch_prediction_for(code.get_code().builtin_id());
    }
    // Must have been constructed from a bytecode array.
    let _cmp = matches!(code.kind(), CodeKind::INTERPRETED_FUNCTION);
    rt::check!(_cmp, v8_fatal, c"CodeKind::INTERPRETED_FUNCTION == code->kind()");
    predict_exception_from_bytecode(code.get_bytecode_array(), summary.code_offset())
}

pub unsafe fn predict_exception_from_generator(
    generator: DirectHandle<JSGeneratorObject>,
    isolate: Ptr<Isolate>,
) -> CatchPrediction {
    predict_exception_from_bytecode(
        generator.function().shared().get_bytecode_array_isolate(isolate),
        get_generator_bytecode_offset(generator),
    )
}

pub unsafe fn to_catch_type(prediction: CatchPrediction) -> CatchType {
    match prediction {
        CatchPrediction::UNCAUGHT => CatchType::NOT_CAUGHT,
        CatchPrediction::CAUGHT => CatchType::CAUGHT_BY_JAVASCRIPT,
        CatchPrediction::PROMISE => CatchType::CAUGHT_BY_PROMISE,
        CatchPrediction::UNCAUGHT_ASYNC_AWAIT | CatchPrediction::ASYNC_AWAIT => CatchType::CAUGHT_BY_ASYNC_AWAIT,
    }
}

pub unsafe fn predict_exception_catch_at_frame(iterator: Ptr<StackFrameSummaryIterator>) -> CatchType {
    let frame = iterator.frame();
    match frame.type_() {
        StackFrame::ENTRY | StackFrame::CONSTRUCT_ENTRY => {
            let external_handler = iterator.isolate().thread_local_top_mut().try_catch_handler_address();
            let entry_handler = frame.top_handler().next_address();
            // The exception has been externally caught if and only if there is an
            // external handler which is on top of the top-most JS_ENTRY handler.
            if external_handler != NULL_ADDRESS
                && !iterator.isolate().try_catch_handler().is_verbose()
                && !Isolate::is_internal_try_catch(iterator.isolate().try_catch_handler())
            {
                if entry_handler == NULL_ADDRESS || entry_handler > external_handler {
                    return CatchType::CAUGHT_BY_EXTERNAL;
                }
            }
        }
        // For JavaScript frames we perform a lookup in the handler table.
        // DCHECK(iterator.has_frame_summary());
        StackFrame::INTERPRETED
        | StackFrame::BASELINE
        | StackFrame::TURBOFAN_JS
        | StackFrame::MAGLEV
        | StackFrame::BUILTIN => return to_catch_type(predict_exception(iterator.frame_summary(), iterator.isolate())),
        StackFrame::STUB => 'switch: {
            let code = frame.lookup_code();
            if !matches!(code.kind(), CodeKind::BUILTIN) || !code.has_handler_table() || !code.is_turbofanned() {
                break 'switch;
            }
            if code.builtin_id() == builtin::RunMicrotasks {
                // run_microtasks calls the handlers of promise reactions itself. What
                // they throw rejects the promise of the reaction, if it has one.
                let microtask = TaggedObject::from_tagged_impl(
                    iterator.isolate().factory().current_microtask().deref_heap_object().base,
                );
                if is_promise_reaction_job_task(microtask)
                    && !is_undefined(
                        cast::<PromiseReactionJobTask, Object, _, Tagged<PromiseReactionJobTask>>(microtask)
                            .promise_or_capability()
                            .base,
                    )
                {
                    return CatchType::CAUGHT_BY_PROMISE;
                }
            }
            return to_catch_type(catch_prediction_for(code.builtin_id()));
        }
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => {
            let code = frame.lookup_code();
            return to_catch_type(catch_prediction_for(code.builtin_id()));
        }
        _ => {
            // All other types can not handle exception.
        }
    }
    CatchType::NOT_CAUGHT
}

impl Isolate {
    pub unsafe fn predict_exception_catcher(&self) -> CatchType {
        if matches!(self.top_exception_handler_type(TaggedObject::new()), ExceptionHandlerType::ExternalTryCatch) {
            if !self.try_catch_handler().is_internal() {
                return CatchType::CAUGHT_BY_EXTERNAL;
            }
        }
        // Search for an exception handler by performing a full walk over the stack.
        {
            rt::object!(iter = StackFrameSummaryIterator::construct(self.p()));
            while !iter.done() {
                let prediction = predict_exception_catch_at_frame(iter);
                if !matches!(prediction, CatchType::NOT_CAUGHT) {
                    return prediction;
                }
                iter.advance();
            }
        }
        // Handler not found.
        CatchType::NOT_CAUGHT
    }

    pub unsafe fn throw_illegal_operation(&self) -> TaggedObject {
        if V8_FLAGS.stack_trace_on_illegal.to_value() {
            self.print_stack(*stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
        }
        self.throw(
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_heap(self.heap_mut()).illegal_access_string().base.base.base,
            ),
            Ptr::null(),
            false,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn print_current_stack_trace(
        &self,
        out: Ptr<ostream>,
        should_include_frame_callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        let mut frames = capture_simple_stack_trace(
            self.p(),
            FixedArray::MAX_LENGTH as i32,
            FrameSkipMode::SKIP_NONE,
            Handle::from_handle(self.factory().undefined_value()),
        );
        frames = CallSiteInfo::expand_deferred_frames(self.p(), frames);
        let frame_count = *Ptr::to(&mut frames.ulength()).value_move() / CallSiteInfoFields::Count as u32;
        for i in 0..frame_count {
            let frame = CallSiteInfo::construct_from_raw_data(self.p(), DirectHandle::from_handle(frames), i as i32);
            let mut include_frame = true;
            if should_include_frame_callback.is_some() {
                let raw_script_name = frame.get_script_name_or_source_url();
                let v8_isolate = self.p().cast::<v8_isolate::Isolate>();
                let script_name_local: Local<String> = if is_string(raw_script_name) {
                    let script_name =
                        <DirectHandle<crate::src::objects::string::String>>::from_handle(Handle_2::with_object(
                            cast::<
                                crate::src::objects::string::String,
                                Object,
                                _,
                                Tagged<crate::src::objects::string::String>,
                            >(raw_script_name),
                            self.p(),
                        ));
                    Utils::to_local_string(script_name)
                } else {
                    String::empty(v8_isolate)
                };
                include_frame =
                    rt::known(should_include_frame_callback)(v8_isolate.raw(), rt::same_bytes(script_name_local));
            }
            if include_frame {
                let mut serialized_frame = <DirectHandle<crate::src::objects::string::String>>::new();
                if serialize_call_site_info_should_throw(self.p(), frame, ShouldThrow::DontThrow)
                    .to_handle(serialized_frame.p())
                {
                    serialized_frame.print_on_ostream(out);
                } else {
                    print_str(out, c"<error>".p());
                }
            } else {
                print_str(out, c"<redacted>".p());
            }
            if i != frame_count - 1 {
                print_i8(out, b'\n' as i8);
            }
        }
    }

    /// Attempts to compute the current source location, storing the
    /// result in the target out parameter. The source location is attached to a
    /// Message object as the location which should be shown to the user. It's
    /// typically the top-most meaningful location on the stack.
    pub unsafe fn compute_location(&self, target: Ptr<MessageLocation>) -> bool {
        rt::local!(it = DebuggableStackFrameIterator::construct(self.p()));
        if it.done() {
            return false;
        }
        // Compute the location from the function and the relocation info of the
        // baseline code. For optimized code this will use the deoptimization
        // information to get canonical location information.

        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::object!(FrameSummary, summary = it.get_top_valid_frame());
        let mut shared = Handle_2::<SharedFunctionInfo>::new();
        let script = summary.script();
        if !is_script(script.deref_object())
            || is_undefined(cast::<Script, Object, _, Tagged<Script>>(script.deref_object()).source().base)
        {
            return false;
        }
        if summary.is_java_script() {
            shared = handle::<_, Handle_2<SharedFunctionInfo>>(summary.as_java_script().function().shared(), self.p());
        }
        if summary.are_source_positions_available() {
            let pos = summary.source_position();
            rt::local!(
                t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                    cast::<Script, Object, _, _>(script),
                    pos,
                    pos.wrapping_add(1),
                    shared
                )
            );
            *target.m() = *t;
        } else {
            rt::local!(
                t = MessageLocation::construct_with_script_and_shared(
                    cast::<Script, Object, _, _>(script),
                    shared,
                    summary.code_offset()
                )
            );
            *target.m() = *t;
        }
        true
    }

    pub unsafe fn compute_location_from_exception(
        &self,
        target: Ptr<MessageLocation>,
        exception: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        if !is_js_object(exception.deref_object()) {
            return false;
        }
        let start_pos_symbol = <DirectHandle<Name>>::from_handle_symbol(self.factory().error_start_pos_symbol());
        let start_pos = DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
            self.p(),
            DirectHandle::from_direct_handle_js_object(cast::<JSObject, Object, _, _>(exception)),
            start_pos_symbol,
            AllowAllocation::new(true),
        ));
        if !is_smi_object(start_pos.deref_object()) {
            return false;
        }
        let start_pos_value = cast::<Smi, Object, _, TaggedSmi>(start_pos.deref_object()).value();
        let end_pos_symbol = <DirectHandle<Name>>::from_handle_symbol(self.factory().error_end_pos_symbol());
        let end_pos = DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
            self.p(),
            DirectHandle::from_direct_handle_js_object(cast::<JSObject, Object, _, _>(exception)),
            end_pos_symbol,
            AllowAllocation::new(true),
        ));
        if !is_smi_object(end_pos.deref_object()) {
            return false;
        }
        let end_pos_value = cast::<Smi, Object, _, TaggedSmi>(end_pos.deref_object()).value();
        let script_symbol = <DirectHandle<Name>>::from_handle_symbol(self.factory().error_script_symbol());
        let script = DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
            self.p(),
            DirectHandle::from_direct_handle_js_object(cast::<JSObject, Object, _, _>(exception)),
            script_symbol,
            AllowAllocation::new(true),
        ));
        if !is_script(script.deref_object()) {
            return false;
        }
        let cast_script =
            Handle_2::with_object(cast::<Script, Object, _, Tagged<Script>>(script.deref_object()), self.p());
        {
            rt::local!(t = MessageLocation::construct_with_script(cast_script, start_pos_value, end_pos_value));
            *target.m() = *t;
        }
        true
    }

    pub unsafe fn compute_location_from_simple_stack_trace(
        &self,
        target: Ptr<MessageLocation>,
        exception: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        if !is_js_receiver(exception.deref_object()) {
            return false;
        }
        let call_site_infos =
            <DirectHandle<FixedArray>>::from_handle(
                self.get_simple_stack_trace(cast::<JSReceiver, Object, _, _>(exception)),
            );
        let call_site_infos_count = *Ptr::to(&mut call_site_infos.ulength()).value_move();
        for i in 0..call_site_infos_count {
            let call_site_info = <DirectHandle<CallSiteInfo>>::with_object(
                cast::<CallSiteInfo, Object, _, Tagged<CallSiteInfo>>(call_site_infos.get(i)),
                self.p(),
            );
            if CallSiteInfo::compute_location(call_site_info, target) {
                return true;
            }
        }
        false
    }

    pub unsafe fn compute_location_from_detailed_stack_trace(
        &self,
        target: Ptr<MessageLocation>,
        exception: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        if !is_js_receiver(exception.deref_object()) {
            return false;
        }
        let stack_trace =
            <DirectHandle<StackTraceInfo>>::from_handle(
                self.get_detailed_stack_trace(cast::<JSReceiver, Object, _, _>(exception)),
            );
        if stack_trace.is_null() || stack_trace.length() == 0 {
            return false;
        }
        let info = <DirectHandle<StackFrameInfo>>::with_object(stack_trace.get(0), self.p());
        let pos = StackFrameInfo::get_source_position(info);
        {
            rt::local!(
                t = MessageLocation::construct_with_script(handle(info.script(), self.p()), pos, pos.wrapping_add(1))
            );
            *target.m() = *t;
        }
        true
    }

    pub unsafe fn create_message(
        &self,
        exception: DirectHandle<Object, Handle<Object>>,
        mut location: Ptr<MessageLocation>,
    ) -> Handle_2<JSMessageObject> {
        let mut stack_trace = <DirectHandle<StackTraceInfo>>::new();
        if self.capture_stack_trace_for_uncaught_exceptions {
            if is_js_object(exception.deref_object()) {
                // First, check whether a stack trace is already present on this object.
                // It maybe an Error, or the embedder may have stored a stack trace using
                // Exception::capture_stack_trace().
                // If the lookup fails, we fall through and capture the stack trace
                // at this throw site.
                stack_trace = <DirectHandle<StackTraceInfo>>::from_handle(self.get_detailed_stack_trace(
                    DirectHandle::from_direct_handle_js_object(cast::<JSObject, Object, _, _>(exception)),
                ));
            }
            if stack_trace.is_null() {
                // Not an error object, we capture stack and location at throw site.
                stack_trace = self.capture_detailed_stack_trace(
                    self.stack_trace_for_uncaught_exceptions_frame_limit,
                    self.stack_trace_for_uncaught_exceptions_options,
                );
            }
        }
        rt::local!(computed_location = MessageLocation::construct());
        if location.is_null()
            && (self.compute_location_from_exception(computed_location, exception)
                || self.compute_location_from_simple_stack_trace(computed_location, exception)
                || self.compute_location(computed_location))
        {
            location = computed_location;
        }
        MessageHandler::make_message_object(
            self.p(),
            MessageTemplate::UncaughtException,
            location,
            exception,
            stack_trace,
        )
    }

    /// Similar to Isolate::create_message but DOESN'T inspect the JS stack and
    /// only looks at the "detailed stack trace" as the "simple stack trace" might
    /// have already been stringified.
    pub unsafe fn create_message_from_exception(
        &self,
        exception: DirectHandle<Object, Handle<Object>>,
    ) -> Handle_2<JSMessageObject> {
        let mut stack_trace = <DirectHandle<StackTraceInfo>>::new();
        if is_js_error(exception.deref_object()) {
            stack_trace = <DirectHandle<StackTraceInfo>>::from_handle(self.get_detailed_stack_trace(
                DirectHandle::from_direct_handle_js_object(cast::<JSObject, Object, _, _>(exception)),
            ));
        }
        let mut location: Ptr<MessageLocation> = Ptr::null();
        rt::local!(computed_location = MessageLocation::construct());
        if self.compute_location_from_exception(computed_location, exception)
            || self.compute_location_from_detailed_stack_trace(computed_location, exception)
        {
            location = computed_location;
        }
        MessageHandler::make_message_object(
            self.p(),
            MessageTemplate::PlaceholderOnly,
            location,
            exception,
            stack_trace,
        )
    }

    pub unsafe fn top_exception_handler_type(&self, exception: TaggedObject) -> ExceptionHandlerType {
        // DCHECK_NE(ReadOnlyRoots(heap()).the_hole_value(), exception);
        let js_handler = Self::handler(self.thread_local_top_mut());
        let external_handler = self.thread_local_top_mut().try_catch_handler_address();
        // A handler cannot be on top if it doesn't exist. For uncatchable exceptions,
        // the JavaScript handler cannot be on top.
        if js_handler == NULL_ADDRESS || !self.is_catchable_by_javascript(exception) {
            if external_handler == NULL_ADDRESS {
                return ExceptionHandlerType::None;
            }
            return ExceptionHandlerType::ExternalTryCatch;
        }
        if external_handler == NULL_ADDRESS {
            return ExceptionHandlerType::JavaScriptHandler;
        }
        // The exception has been externally caught if and only if there is an
        // external handler which is on top of the top-most JS_ENTRY handler.
        //
        // Note, that finally clauses would re-throw an exception unless it's aborted
        // by jumps in control flow (like return, break, etc.) and we'll have another
        // chance to set proper v8::TryCatch later.
        rt::dcheck!(NULL_ADDRESS != external_handler);
        rt::dcheck!(NULL_ADDRESS != js_handler);
        if external_handler < js_handler {
            return ExceptionHandlerType::ExternalTryCatch;
        }
        ExceptionHandlerType::JavaScriptHandler
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_code_pages(&self) -> Ptr<vector<MemoryRange, allocator<MemoryRange>>> {
        self.code_pages.load(MEMORY_ORDER_ACQUIRE)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_code_pages(&self, new_code_pages: Ptr<vector<MemoryRange, allocator<MemoryRange>>>) {
        self.code_pages.store(new_code_pages, MEMORY_ORDER_RELEASE);
    }

    pub unsafe fn report_pending_messages(&self, report: bool) {
        let exception_obj = self.exception();
        let top_handler = self.top_exception_handler_type(exception_obj);
        // Try to propagate the exception to an external v8::TryCatch handler. If
        // propagation was unsuccessful, then we will get another chance at reporting
        // the pending message if the exception is re-thrown.
        let has_been_propagated = self.propagate_exception_to_external_try_catch(top_handler);
        if !has_been_propagated {
            return;
        }
        if !report {
            return;
        }
        rt::dcheck!(AllowExceptions::is_allowed(self.p()));
        // The embedder might run script in response to an exception.
        // Clear the pending message object early to avoid endless recursion.
        let message_obj = self.pending_message();
        self.clear_pending_message();
        // For uncatchable exceptions we do nothing. If needed, the exception and the
        // message have already been propagated to v8::TryCatch.
        if !self.is_catchable_by_javascript(exception_obj) {
            return;
        }
        // Determine whether the message needs to be reported to all message handlers
        // depending on whether the topmost external v8::TryCatch is verbose. We know
        // there's no JavaScript handler on top; if there was, we would've returned
        // early.
        rt::dcheck!(!matches!(top_handler, ExceptionHandlerType::JavaScriptHandler));
        let should_report_exception: bool = if matches!(top_handler, ExceptionHandlerType::ExternalTryCatch) {
            self.try_catch_handler().is_verbose()
        } else {
            true
        };
        // Actually report the pending message to all message handlers.
        if !is_the_hole_object(message_obj) && should_report_exception {
            let _scope = rt::scoped(HandleScope::new(self.p()));
            let message = <DirectHandle<JSMessageObject>>::with_object(
                cast::<JSMessageObject, Object, _, Tagged<JSMessageObject>>(message_obj),
                self.p(),
            );
            let script = Handle_2::with_object(message.script(), self.p());
            // Clear the exception and restore it afterwards, otherwise
            // collect_source_positions will abort.
            {
                let _exception_scope = rt::scoped(ExceptionScope::new(self.p()));
                JSMessageObject::ensure_source_positions_available(self.p(), message);
            }
            let start_pos = message.get_start_position();
            let end_pos = message.get_end_position();
            rt::local!(location = MessageLocation::construct_with_script(script, start_pos, end_pos));
            MessageHandler::report_message(self.p(), location, message);
        }
    }
}

pub unsafe fn receiver_is_forwarding_handler(isolate: Ptr<Isolate>, handler: DirectHandle<JSReceiver>) -> bool {
    // Recurse to the forwarding Promise (e.g. return false) due to
    //  - await reaction forwarding to the throwaway Promise, which has
    //    a dependency edge to the outer Promise.
    //  - PromiseIdResolveHandler forwarding to the output of .then
    //  - Promise.all/Promise.race forwarding to a throwaway Promise, which
    //    has a dependency edge to the generated outer Promise.
    // Otherwise, this is a real reject handler for the Promise.
    let key = <DirectHandle<Symbol>>::from_handle(isolate.factory().promise_forwarding_handler_symbol());
    let forwarding_handler =
        DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
            isolate,
            handler,
            DirectHandle::from_direct_handle_symbol(key),
            AllowAllocation::new(true),
        ));
    !is_undefined_object(forwarding_handler.deref_object())
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn walk_promise_tree_internal(
    isolate: Ptr<Isolate>,
    promise: DirectHandle<JSPromise>,
    callback: Ptr<function<*const __policy_storage, *mut PromiseHandler>>,
) -> bool {
    if !matches!(promise.status(), PromiseState::Pending) {
        // If a rejection reaches an exception that isn't pending, it will be
        // treated as caught.
        return true;
    }
    let mut any_caught = false;
    let mut any_uncaught = false;
    let mut current = DirectHandle::<Object, Handle<Object>>::with_object_object(promise.reactions(), isolate);
    while !is_smi_object(current.deref_object()) {
        let reaction = cast::<PromiseReaction, Object, _, DirectHandle<PromiseReaction>>(current);
        let mut promise_or_capability =
            <DirectHandle<HeapObject>>::with_object_heap_object(reaction.promise_or_capability().base, isolate);
        if !is_undefined(promise_or_capability.deref_heap_object()) {
            if !is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                promise_or_capability =
                    <DirectHandle<HeapObject>>::from_direct_handle_js_receiver_union(direct_handle_tagged(
                        cast::<PromiseCapability, HeapObject, _, DirectHandle<PromiseCapability>>(
                            promise_or_capability,
                        )
                        .promise(),
                        isolate,
                    ));
            }
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                let next_promise = cast::<JSPromise, HeapObject, _, DirectHandle<JSPromise>>(promise_or_capability);
                let mut caught = false;
                let mut reject_handler = <DirectHandle<JSReceiver>>::new();
                if !is_undefined(reaction.reject_handler().base) {
                    reject_handler = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
                        cast::<JSReceiver, UnionJSProxyJSGeneratorObject, _, Tagged<JSReceiver>>(
                            reaction.reject_handler(),
                        ),
                        isolate,
                    );
                    if !receiver_is_forwarding_handler(isolate, reject_handler)
                        && !is_builtin_forwarding_reject_handler(isolate, reject_handler.deref().base)
                    {
                        caught = true;
                    }
                }
                // Pass each handler to the callback
                let mut async_function = <DirectHandle<JSGeneratorObject>>::new();
                if try_get_async_generator(isolate, reaction).to_handle_direct_handle(async_function.p()) {
                    caught = caught
                        || matches!(predict_exception_from_generator(async_function, isolate), CatchPrediction::CAUGHT);
                    // Look at the async function, not the individual handlers
                    callback.call_2(PromiseHandler { function_info: async_function.function().shared(), async_: true });
                } else {
                    // Not an async function, look at individual handlers
                    if !is_undefined(reaction.fulfill_handler().base) {
                        let mut fulfill_handler = <DirectHandle<JSReceiver>>::with_object(
                            cast::<JSReceiver, UnionJSProxyJSGeneratorObject, _, Tagged<JSReceiver>>(
                                reaction.fulfill_handler(),
                            ),
                            isolate,
                        );
                        if !receiver_is_forwarding_handler(isolate, fulfill_handler) {
                            if is_builtin_function(isolate, fulfill_handler.deref().base, builtin::PromiseThenFinally) {
                                // If this is the finally handler, get the wrapped callback
                                // from the context to use instead
                                let context = <DirectHandle<contexts::Context>>::with_object(
                                    cast::<JSFunction, UnionJSProxyJSGeneratorObject, _, Tagged<JSFunction>>(
                                        reaction.fulfill_handler(),
                                    )
                                    .context(),
                                    isolate,
                                );
                                let index = PromiseBuiltins::ON_FINALLY_SLOT as i32;
                                fulfill_handler = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
                                    cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(context.get_no_cell(index)),
                                    isolate,
                                );
                            }
                            if is_js_function_heap_object(fulfill_handler.deref().base) {
                                callback.call_2(PromiseHandler {
                                    function_info: cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(
                                        fulfill_handler,
                                    )
                                    .shared(),
                                    async_: true,
                                });
                            }
                        }
                    }
                    if caught {
                        // We've already checked that this isn't undefined or
                        // a forwarding handler
                        if is_js_function_heap_object(reject_handler.deref().base) {
                            callback.call_2(PromiseHandler {
                                function_info: cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(
                                    reject_handler,
                                )
                                .shared(),
                                async_: true,
                            });
                        }
                    }
                }
                caught = caught || walk_promise_tree_internal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        } else {
            let mut suspender = <DirectHandle<WasmSuspenderObject>>::new();
            if try_get_wasm_suspender(isolate, reaction.fulfill_handler().base).to_handle(suspender.p()) {
                // If in the future we support Wasm exceptions or ignore listing in
                // Wasm, we will need to iterate through these frames. For now, we
                // only care about the resulting promise.
                let next_promise = <DirectHandle<JSPromise>>::with_object(
                    cast::<JSPromise, Union<JSPromise, Undefined>, _, Tagged<JSPromise>>(suspender.promise()),
                    isolate,
                );
                let mut caught = walk_promise_tree_internal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        }
        current = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi_union_4(direct_handle_tagged(
            reaction.next(),
            isolate,
        ));
    }
    let mut caught = any_caught && !any_uncaught;
    if !caught {
        // If there is an outer promise, follow that to see if it is caught.
        let key = <DirectHandle<Symbol>>::from_handle(isolate.factory().promise_handled_by_symbol());
        let outer_promise_obj =
            DirectHandle::<Object, Handle<Object>>::from_handle(JSReceiver::get_data_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_promise(promise),
                DirectHandle::from_direct_handle_symbol(key),
                AllowAllocation::new(true),
            ));
        if is_js_promise(outer_promise_obj.deref_object()) {
            return walk_promise_tree_internal(isolate, cast::<JSPromise, Object, _, _>(outer_promise_obj), callback);
        }
    }
    caught
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromiseMethod {
    Then,
    Catch,
    Finally,
    Invalid,
}

#[cfg(not(feature = "libv8.so"))]
/// Requires the iterator to be on a get_named_property instruction
pub unsafe fn get_promise_method(isolate: Ptr<Isolate>, iterator: Ptr<BytecodeArrayIterator>) -> PromiseMethod {
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(iterator.get_constant_for_operand(1, isolate));
    if !is_string(object.deref_object()) {
        return PromiseMethod::Invalid;
    }
    let str_ = cast::<crate::src::objects::string::String, Object, _, DirectHandle<crate::src::objects::string::String>>(
        object,
    );
    if str_
        .arrow()
        .arrow()
        .arrow()
        .equals(Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).then_string()))
    {
        PromiseMethod::Then
    } else if str_.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"catch")) {
        PromiseMethod::Catch
    } else if str_.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(string_view::of(c"finally")) {
        PromiseMethod::Finally
    } else {
        PromiseMethod::Invalid
    }
}

pub unsafe fn touches_register(iterator: Ptr<BytecodeArrayIterator>, index: i32) -> bool {
    let bytecode = iterator.current_bytecode();
    let num_operands = Bytecodes::number_of_operands(bytecode);
    let operand_types = Bytecodes::get_operand_types(bytecode);
    let mut i: i32 = 0;
    while i < num_operands {
        if Bytecodes::is_register_operand_type(*operand_types.offset(i as isize)) {
            let base_index = iterator.get_register_operand(i).index();
            let num_registers: u32 = if Bytecodes::is_register_list_operand_type(*operand_types.offset(i as isize)) {
                i += 1;
                iterator.get_register_count_operand(i)
            } else {
                Bytecodes::get_number_of_registers_represented_by(*operand_types.offset(i as isize))
            };
            if base_index <= index && index < base_index.wrapping_add(checked_cast_i32_u32(num_registers)) {
                return true;
            }
        }
        i = i.wrapping_add(1);
    }
    if Bytecodes::writes_implicit_register(bytecode) {
        return iterator.get_star_target_register().index() == index;
    }
    false
}

pub unsafe fn calls_catch_method_isolate(
    isolate: Ptr<Isolate>,
    bytecode_array: Handle_2<BytecodeArray>,
    offset: i32,
) -> bool {
    rt::object!(iterator = BytecodeArrayIterator::construct(bytecode_array, offset));
    while !iterator.done() {
        // We should be on a call instruction of some kind. While we could check
        // this, it may be difficult to create an exhaustive list of instructions
        // that could call, such as property getters, but at a minimum this
        // instruction should write to the accumulator.
        if !Bytecodes::writes_accumulator(iterator.current_bytecode()) {
            return false;
        }
        iterator.advance();
        // While usually the next instruction is a Star, sometimes we store and
        // reload from context first.
        if iterator.done() {
            return false;
        }
        if matches!(iterator.current_bytecode(), Bytecode::StaCurrentContextSlot)
            || matches!(iterator.current_bytecode(), Bytecode::StaCurrentContextSlotNoCell)
        {
            // Step over patterns like:
            //     StaCurrentContextSlot[NoCell] [x]
            //     LdaImmutableCurrentContextSlot/LdaCurrentContext[NoCell] [x]
            let slot = iterator.get_context_slot_operand(0);
            iterator.advance();
            if !iterator.done()
                && (matches!(iterator.current_bytecode(), Bytecode::LdaImmutableCurrentContextSlot)
                    || matches!(iterator.current_bytecode(), Bytecode::LdaCurrentContextSlot)
                    || matches!(iterator.current_bytecode(), Bytecode::LdaCurrentContextSlotNoCell))
            {
                if iterator.get_context_slot_operand(0) != slot {
                    return false;
                }
                iterator.advance();
            }
        } else if matches!(iterator.current_bytecode(), Bytecode::StaContextSlot)
            || matches!(iterator.current_bytecode(), Bytecode::StaContextSlotNoCell)
        {
            // Step over patterns like:
            //     StaContextSlot[NoCell] r_x [y] [z]
            //     LdaContextSlot[NoCell] r_x [y] [z]
            let context = iterator.get_register_operand(0).index();
            let slot = iterator.get_context_slot_operand(1);
            let depth = iterator.get_unsigned_immediate_operand(2);
            iterator.advance();
            if !iterator.done()
                && (matches!(iterator.current_bytecode(), Bytecode::LdaImmutableContextSlot)
                    || matches!(iterator.current_bytecode(), Bytecode::LdaContextSlot)
                    || matches!(iterator.current_bytecode(), Bytecode::LdaContextSlotNoCell))
            {
                if iterator.get_register_operand(0).index() != context
                    || iterator.get_context_slot_operand(1) != slot
                    || iterator.get_unsigned_immediate_operand(2) != depth
                {
                    return false;
                }
                iterator.advance();
            }
        } else if matches!(iterator.current_bytecode(), Bytecode::StaLookupSlot) {
            // Step over patterns like:
            //     StaLookupSlot [x] [_]
            //     LdaLookupSlot [x]
            let slot = iterator.get_constant_pool_index_operand(0);
            iterator.advance();
            if !iterator.done()
                && (matches!(iterator.current_bytecode(), Bytecode::LdaLookupSlot)
                    || matches!(iterator.current_bytecode(), Bytecode::LdaLookupSlotInsideTypeof))
            {
                if iterator.get_constant_pool_index_operand(0) != slot {
                    return false;
                }
                iterator.advance();
            }
        }
        // Next instruction should be a Star (store accumulator to register)
        if iterator.done() || !Bytecodes::is_any_star(iterator.current_bytecode()) {
            return false;
        }
        // The register it stores to will be assumed to be our promise
        let promise_register = iterator.get_star_target_register().index();
        // TODO(crbug/40283993): Should we loop over non-matching instructions here
        // to allow code like
        // `const promise = foo(); console.log(...); promise.catch(...);`?

        iterator.advance();
        // We should be on a get_named_property instruction.
        if iterator.done()
            || !matches!(iterator.current_bytecode(), Bytecode::GetNamedProperty)
            || iterator.get_register_operand(0).index() != promise_register
        {
            return false;
        }
        let method = get_promise_method(isolate, iterator);
        if matches!(method, PromiseMethod::Invalid) {
            return false;
        }
        iterator.advance();
        // Next instruction should be a Star (save immediate to register)
        if iterator.done() || !Bytecodes::is_any_star(iterator.current_bytecode()) {
            return false;
        }
        // This register contains the method we will eventually invoke
        let method_register = iterator.get_star_target_register().index();
        if method_register == promise_register {
            return false;
        }
        // Now we step over multiple instructions creating the arguments for the
        // method.
        loop {
            iterator.advance();
            if iterator.done() {
                return false;
            }
            let bytecode = iterator.current_bytecode();
            if matches!(bytecode, Bytecode::CallProperty1 | Bytecode::CallProperty2) {
                // This is a call property call of the right size, but is it a call of
                // the method and on the promise?
                if iterator.get_register_operand(0).index() == method_register
                    && iterator.get_register_operand(1).index() == promise_register
                {
                    // This is our method call, but does it catch?
                    if matches!(method, PromiseMethod::Catch)
                        || (matches!(method, PromiseMethod::Then) && matches!(bytecode, Bytecode::CallProperty2))
                    {
                        return true;
                    }
                    // Break out of the inner loop, continuing the outer loop. We
                    // will use the same procedure to check for chained method calls.
                    break;
                }
            }
            // Check for some instructions that should make us give up scanning.
            if Bytecodes::is_jump(bytecode)
                || Bytecodes::is_switch(bytecode)
                || Bytecodes::returns(bytecode)
                || Bytecodes::unconditionally_throws(bytecode)
            {
                // Stop scanning at control flow instructions that aren't calls
                return false;
            }
            if touches_register(iterator, promise_register) || touches_register(iterator, method_register) {
                // Stop scanning at instruction that unexpectedly interacts with one of
                // the registers we care about.
                return false;
            }
        }
    }
    false
}

pub unsafe fn calls_catch_method(iterator: Ptr<StackFrameSummaryIterator>) -> bool {
    if !iterator.frame().is_javascript() {
        return false;
    }
    if iterator.frame_summary().is_java_script() {
        let js_summary = iterator.frame_summary().as_java_script();
        let mut bytecode_array = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<BytecodeArray, _, _, _, CastTraitsBytecodeArray, _>(
            js_summary.abstract_code().to_union_type(),
            bytecode_array.p(),
        ) {
            if calls_catch_method_isolate(
                iterator.isolate(),
                handle(bytecode_array, iterator.isolate()),
                js_summary.code_offset(),
            ) {
                return true;
            }
        }
    }
    false
}

impl Isolate {
    /// Walks the call stack and promise tree and calls a callback on every
    /// function an exception is likely to hit. Used in catch prediction.
    /// Returns true if the exception is expected to be caught.
    pub unsafe fn walk_call_stack_and_promise_tree(
        &self,
        mut rejected_promise: MaybeDirectHandle<JSPromise>,
        callback: Ptr<function<*const __policy_storage, *mut PromiseHandler>>,
    ) -> bool {
        let mut is_promise_rejection = false;
        let mut promise = <DirectHandle<JSPromise>>::new();
        if rejected_promise.to_handle(promise.p()) {
            is_promise_rejection = true;
            // If the promise has reactions, follow them and assume we are done. If
            // it has no reactions, assume promise is returned up the call stack and
            // trace accordingly. If the promise is not pending, it has no reactions
            // and is probably the result of a call to Promise.reject().
            if !matches!(promise.status(), PromiseState::Pending) {
                // Ignore this promise; set to null
                rejected_promise = MaybeDirectHandle::<JSPromise>::new();
            } else if is_smi_object(promise.reactions()) {
                // Also check that there is no outer promise
                let key = <DirectHandle<Symbol>>::from_handle(self.factory().promise_handled_by_symbol());
                if !is_js_promise(
                    JSReceiver::get_data_property_isolate(
                        self.p(),
                        DirectHandle::from_direct_handle_js_promise(promise),
                        DirectHandle::from_direct_handle_symbol(key),
                        AllowAllocation::new(true),
                    )
                    .deref_object(),
                ) {
                    // Ignore this promise; set to null
                    rejected_promise = MaybeDirectHandle::<JSPromise>::new();
                }
            }
        }
        if !is_promise_rejection
            && matches!(self.top_exception_handler_type(TaggedObject::new()), ExceptionHandlerType::ExternalTryCatch)
        {
            // caught by external
            return true;
        }
        // Search for an exception handler by performing a full walk over the stack.
        {
            rt::object!(iter = StackFrameSummaryIterator::construct(self.p()));
            while !iter.done() {
                let prediction = predict_exception_catch_at_frame(iter);
                let mut caught: bool;
                if rejected_promise.is_null() {
                    match prediction {
                        CatchType::NOT_CAUGHT => {
                            // Uncaught unless this is a promise rejection and the code will call
                            // .catch()
                            caught = is_promise_rejection && calls_catch_method(iter);
                        }
                        CatchType::CAUGHT_BY_ASYNC_AWAIT => {
                            // Uncaught unless this is a promise rejection and the code will call
                            // .catch()
                            caught = is_promise_rejection && calls_catch_method(iter);
                            // Exceptions turn into promise rejections here
                            is_promise_rejection = true;
                        }
                        CatchType::CAUGHT_BY_PROMISE => {
                            // Exceptions turn into promise rejections here
                            // TODO(leese): Perhaps we can handle the case where the reject method
                            // is called in the promise constructor and it is still on the stack
                            // by ignoring all try/catches on the stack until we get to the right
                            // CAUGHT_BY_PROMISE?
                            is_promise_rejection = true;
                            caught = false;
                        }
                        CatchType::CAUGHT_BY_EXTERNAL => {
                            caught = !is_promise_rejection;
                        }
                        CatchType::CAUGHT_BY_JAVASCRIPT => {
                            caught = true;
                            // Unless this is a promise rejection and the function is not async...
                            // DCHECK(iter.has_frame_summary());
                            let summary = iter.frame_summary();
                            if is_promise_rejection && summary.is_java_script() {
                                // If the catch happens in an async function, assume it will
                                // await this promise. Alternately, if the code will call .catch,
                                // assume it is on this promise.
                                caught =
                                    is_async_function(iter.frame_summary().as_java_script().function().shared().kind())
                                        || calls_catch_method(iter);
                            }
                        }
                    }
                } else {
                    // The frame that calls the reject handler will not catch that promise
                    // regardless of what else it does. We will trace where this rejection
                    // goes according to its reaction callbacks, but we first need to handle
                    // the topmost debuggable frame just to ensure there is a debuggable
                    // frame and to permit ignore listing there.
                    caught = false;
                }
                if iter.frame().is_javascript() {
                    let mut debuggable = false;
                    // DCHECK(iter.has_frame_summary());
                    let summary = iter.frame_summary();
                    if summary.is_java_script() {
                        let info = summary.as_java_script().function().shared();
                        if info.is_subject_to_debugging() {
                            callback.call_2(PromiseHandler { function_info: info, async_: false });
                            debuggable = true;
                        }
                    }
                    // Ignore the rest of the call stack if this is a rejection and the
                    // promise has handlers; we will trace where the rejection goes instead
                    // of where it came from.
                    if debuggable && !rejected_promise.is_null() {
                        break;
                    }
                }
                if caught {
                    return true;
                }
                iter.advance();
            }
        }
        if rejected_promise.is_null() {
            // Now follow promises if this is a promise reaction job.
            rejected_promise = try_get_current_task_promise(self.p());
        }
        if rejected_promise.to_handle(promise.p()) {
            return walk_promise_tree_internal(self.p(), promise, callback);
        }
        // Nothing caught.
        false
    }

    pub unsafe fn set_capture_stack_trace_for_uncaught_exceptions(
        &self,
        capture: bool,
        frame_limit: i32,
        options: StackTraceOptions,
    ) {
        self.m().capture_stack_trace_for_uncaught_exceptions = capture;
        self.m().stack_trace_for_uncaught_exceptions_frame_limit = frame_limit;
        self.m().stack_trace_for_uncaught_exceptions_options = options;
    }

    pub unsafe fn get_capture_stack_trace_for_uncaught_exceptions(&self) -> bool {
        self.capture_stack_trace_for_uncaught_exceptions
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_abort_on_uncaught_exception_callback(
        &self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate) -> bool>,
    ) {
        self.m().abort_on_uncaught_exception_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_conditional_features(&self, context: DirectHandle<NativeContext>) {
        let global =
            direct_handle_tagged::<JSGlobalObject, _, Handle_2<JSGlobalObject>>(context.global_object(), self.p());
        // If some fuzzer decided to make the global object non-extensible, then
        // we can't install any features (and would CHECK-fail if we tried).
        if !global.map().is_extensible() {
            return;
        }
        let sab_name = <DirectHandle<crate::src::objects::string::String>>::from_handle_internalized_string(
            self.factory().shared_array_buffer_string(),
        );
        if self.is_shared_array_buffer_constructor_enabled(context) {
            if !JSObject::has_real_named_property(
                self.p(),
                DirectHandle::from_direct_handle_js_global_object(global),
                DirectHandle::from_direct_handle(sab_name),
            )
            .from_maybe(Ptr::to(&mut true))
            {
                JSObject::add_property(
                    self.p(),
                    DirectHandle::from_direct_handle_js_global_object(global),
                    DirectHandle::from_handle_internalized_string(self.factory().shared_array_buffer_string()),
                    DirectHandle::from_handle_js_function(self.shared_array_buffer_fun()),
                    DONT_ENUM,
                );
            }
        }
    }

    pub unsafe fn is_shared_array_buffer_constructor_enabled(&self, context: DirectHandle<NativeContext>) -> bool {
        if !V8_FLAGS.enable_sharedarraybuffer_per_context.to_value() {
            return true;
        }
        if self.sharedarraybuffer_constructor_enabled_callback().is_some() {
            let api_context = Utils::to_local_native_context(context);
            return rt::known(self.sharedarraybuffer_constructor_enabled_callback())(rt::same_bytes(api_context));
        }
        false
    }

    pub unsafe fn is_wasm_custom_descriptors_enabled(&self, context: DirectHandle<NativeContext>) -> bool {
        if !V8_FLAGS.wasm_custom_descriptors_permitted.to_value() {
            return false;
        }
        let callback = self.wasm_custom_descriptors_enabled_callback();
        if callback.is_some() {
            let api_context = Utils::to_local_native_context(context);
            if rt::known(callback)(rt::same_bytes(api_context)) {
                return true;
            }
        }
        V8_FLAGS.wasm_custom_descriptors.to_value()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_incumbent_context_slow(&self) -> DirectHandle<NativeContext> {
        rt::local!(it = JavaScriptStackFrameIterator::construct(self.p()));
        // 1st candidate: most-recently-entered author function's context
        // if it's newer than the last Context::BackupIncumbentScope entry.
        //
        // NOTE: This code assumes that the stack grows downward. Compare against
        // fp() rather than sp(), because sp() is NULL_ADDRESS on reconstructed
        // Fast C API caller frames whereas fp() is valid and BackupIncumbentScope
        // always resides outside JS frames.
        let top_backup_incumbent: usize = if !self.top_backup_incumbent_scope().is_null() {
            self.top_backup_incumbent_scope().js_stack_comparable_address_private()
        } else {
            0
        };
        if !it.done() && (top_backup_incumbent == 0 || it.frame().fp() < top_backup_incumbent) {
            let context = cast::<contexts::Context, Object, _, Tagged<contexts::Context>>(it.frame().context());
            // If the topmost_script_having_context is set then it must be correct.
            return <DirectHandle<NativeContext>>::with_object(context.native_context(), self.p());
        }
        rt::dcheck!(self.topmost_script_having_context().base.is_null());
        // 2nd candidate: the last Context::Scope's incumbent context if any.
        if !self.top_backup_incumbent_scope().is_null() {
            let incumbent_context = self.top_backup_incumbent_scope().backup_incumbent_context;
            return Utils::open_direct_handle_context(incumbent_context.deref());
        }
        // Last candidate: the entered context or microtask context.
        // Given that there is no other author function is running, there must be
        // no cross-context function running, then the incumbent realm must match
        // the entry realm.
        let entered_context = self.p().cast::<v8_isolate::Isolate>().get_entered_or_microtask_context();
        Utils::open_direct_handle_context(entered_context.deref())
    }

    pub unsafe fn archive_thread(&self, to: Ptr<i8>) -> Ptr<i8> {
        mem_copy(to.cast(), self.thread_local_top_mut().cast(), size_of::<ThreadLocalTop>());
        to.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn restore_thread(&self, from: Ptr<i8>) -> Ptr<i8> {
        mem_copy(self.thread_local_top_mut().cast(), from.cast(), size_of::<ThreadLocalTop>());
        rt::dcheck!(self.context().base.is_null() || is_context_heap_object(self.context().base));
        from.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn release_shared_ptrs(&self) {
        let _lock = rt::scoped(MutexGuard::new(self.managed_ptr_destructors_mutex.p()));
        let delete_pointers = move |list: Ptr<Ptr<ManagedPtrDestructor>>| {
            while !(*list).is_null() {
                let mut l = *list;
                let mut n: Ptr<ManagedPtrDestructor> = Ptr::null();
                *list.m() = Ptr::null();
                while !l.is_null() {
                    l.base.p().cast::<ExternalMemoryAccounter>().decrease(self.p().cast(), l.estimated_size);
                    rt::known(l.destructor)(l.shared_ptr_ptr.raw());
                    n = l.next;
                    if !l.is_null() {
                        l.destroy();
                        Malloced::operator_delete(l.cast());
                    }
                    l = n;
                }
            }
        };
        delete_pointers(self.managed_ptr_destructors_head.p());
        if self.is_shared_space_isolate() {
            delete_pointers(self.shared_managed_ptr_destructors_head.p());
        }
    }

    pub unsafe fn is_builtin_table_handle_location(&self, handle_location: Ptr<usize>) -> bool {
        let location = FullObjectSlot::with_ptr_ptr(handle_location);
        let first_root = FullObjectSlot::with_ptr_ptr(self.builtin_table());
        let last_root = first_root.add(crate::builtin_definitions::COUNT as u32);
        if location.ge(last_root.base) {
            return false;
        }
        if location.lt(first_root.base) {
            return false;
        }
        true
    }

    /// Register a finalizer to be called at isolate teardown.
    pub unsafe fn register_managed_ptr_destructor(&self, destructor: Ptr<ManagedPtrDestructor>) {
        if *destructor.shared.to_ref() && !self.is_shared_space_isolate() {
            self.shared_space_isolate().register_managed_ptr_destructor(destructor);
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(self.managed_ptr_destructors_mutex.p()));
        rt::dcheck!(destructor.prev.is_null());
        rt::dcheck!(destructor.next.is_null());
        let list: Ptr<Ptr<ManagedPtrDestructor>> = if *destructor.shared.to_ref() {
            self.shared_managed_ptr_destructors_head.p()
        } else {
            self.managed_ptr_destructors_head.p()
        };
        if !(*list).is_null() {
            (*list).m().prev = destructor;
        }
        destructor.m().next = *list;
        *list.m() = destructor;
    }

    /// Removes a previously-registered shared object finalizer.
    pub unsafe fn unregister_managed_ptr_destructor(&self, destructor: Ptr<ManagedPtrDestructor>) {
        if *destructor.shared.to_ref() && !self.is_shared_space_isolate() {
            self.shared_space_isolate().unregister_managed_ptr_destructor(destructor);
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(self.managed_ptr_destructors_mutex.p()));
        if !destructor.prev.is_null() {
            destructor.prev.m().next = destructor.next;
        } else {
            let list: Ptr<Ptr<ManagedPtrDestructor>> = if *destructor.shared.to_ref() {
                self.shared_managed_ptr_destructors_head.p()
            } else {
                self.managed_ptr_destructors_head.p()
            };
            rt::dcheck!(destructor == *list);
            *list.m() = destructor.next;
        }
        if !destructor.next.is_null() {
            destructor.next.m().prev = destructor.prev;
        }
        destructor.m().prev = Ptr::null();
        destructor.m().next = Ptr::null();
    }

    pub unsafe fn iterate_registers_and_stack_of_simulator(visitor: Ptr<StackVisitor>) {
        let isolate = Self::try_get_current();
        if isolate.is_null() {}
    }

    pub unsafe fn is_on_central_stack_with_addr(&self, addr: usize) -> bool {
        let stack = SimulatorStack::get_central_stack_view(self.p());
        let stack_base = stack.end().raw() as usize;
        if addr > stack_base {
            return false;
        }
        let stack_top = stack.begin().raw() as usize;
        if stack_top < addr {
            return true;
        }
        // V8's stack limit is a conservative estimate.
        // Try to use the real stack limit now to avoid false negatives.
        // This is a slow operation on some configurations, so only use this as a
        // fallback.
        let real_stack_top = platform::Stack::get_reserved_stack_limit().to_usize();
        if real_stack_top != NULL_ADDRESS && real_stack_top < addr {
            return true;
        }
        false
    }

    pub unsafe fn is_on_central_stack(&self) -> bool {
        self.is_on_central_stack_with_addr(get_current_stack_position())
    }

    pub unsafe fn add_shared_wasm_memory(&self, memory_object: DirectHandle<WasmMemoryObject>) {
        let mut shared_wasm_memories =
            <DirectHandle<WeakArrayList>>::from_handle(self.factory().shared_wasm_memories());
        // Avoid adding the same memory object multiple times.
        if shared_wasm_memories.contains(TaggedUnion::from_tagged_weak(make_weak(memory_object.deref()))) {
            return;
        }
        shared_wasm_memories = WeakArrayList::append(
            self.p(),
            shared_wasm_memories,
            MaybeObjectDirectHandle::weak(DirectHandle::from_direct_handle_wasm_memory_object(memory_object)),
            AllocationType::Young,
        );
        self.heap_mut().set_shared_wasm_memories(shared_wasm_memories.deref());
    }

    /// Centralizes all the shared logic for switching stacks: saving the register
    /// state, updating the active stack, the stack pointer, the stack limit, the
    /// central stack info, ...
    pub unsafe fn switch_stacks_inactive(
        &self,
        from: Ptr<StackMemory>,
        to: Ptr<StackMemory>,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        sbxcheck_eq!(from.jmpbuf().state);
        // DCHECK_EQ(from, isolate_data()->active_stack());
        let is_resume = StackState::Suspended as i32 == StackState::Suspended as i32;
        from.jmpbuf().m().state = StackState::Inactive;
        from.jmpbuf().m().sp = sp;
        from.jmpbuf().m().fp = fp;
        from.jmpbuf().m().pc = pc;
        from.jmpbuf().m().stack_limit = Ptr::new(self.stack_guard().real_jslimit() as *mut rt::c_void);
        from.jmpbuf().m().is_on_central_stack = self.thread_local_top_mut().is_on_central_stack_flag != 0;
        from.set_contains_only_old_pointers(false);
        let _cmp = matches!(to.jmpbuf().state, StackState::Suspended);
        rt::check!(_cmp, v8_fatal, c"to->jmpbuf()->state == expected_target_state");
        to.jmpbuf().m().state = StackState::Active;
        self.isolate_data_mut().set_active_stack(to);
        // To resume multiple stacks at once, we have to update the parent of the
        // tail of the list:
        let mut tail = to;
        while !tail.jmpbuf().parent.is_null() {
            tail = tail.jmpbuf().parent;
        }
        tail.jmpbuf().m().parent = from;
        let limit = to.jmpbuf().stack_limit.raw() as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::set_stack_limit_for_stack_switching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        self.stack_guard().set_stack_limit_for_stack_switching(limit);
        // Update the central stack info.
        if to.jmpbuf().is_on_central_stack {
            // DCHECK(is_suspend || is_return);
            // DCHECK_EQ(expected_target_state, wasm::JumpBuffer::Inactive);
            self.thread_local_top_mut().m().is_on_central_stack_flag = true as u8;
            self.thread_local_top_mut().m().central_stack_sp = to.central_stack_sp();
            self.thread_local_top_mut().m().central_stack_limit = to.jmpbuf().stack_limit.raw() as usize;
        } else if self.thread_local_top_mut().is_on_central_stack_flag != 0 {
            self.thread_local_top_mut().m().is_on_central_stack_flag = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                from.set_central_stack_sp(self.thread_local_top_mut().central_stack_sp);
                self.thread_local_top_mut().m().central_stack_sp = from.jmpbuf().sp;
                self.thread_local_top_mut().m().central_stack_limit = from.jmpbuf().stack_limit.raw() as usize;
            }
        }
    }

    pub unsafe fn switch_stacks_retired(
        &self,
        from: Ptr<StackMemory>,
        to: Ptr<StackMemory>,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        sbxcheck_eq!(from.jmpbuf().state);
        // DCHECK_EQ(from, isolate_data()->active_stack());
        let is_resume = StackState::Inactive as i32 == StackState::Suspended as i32;
        from.jmpbuf().m().state = StackState::Retired;
        let _cmp = matches!(to.jmpbuf().state, StackState::Inactive);
        rt::check!(_cmp, v8_fatal, c"to->jmpbuf()->state == expected_target_state");
        to.jmpbuf().m().state = StackState::Active;
        self.isolate_data_mut().set_active_stack(to);
        // Return or suspend.
        let mut prev = from;
        let mut skipped = from.jmpbuf().parent;
        while skipped != to {
            // Should have been checked already.
            // DCHECK(!skipped->jmpbuf()->is_on_central_stack);
            prev = skipped;
            skipped = skipped.jmpbuf().parent;
        }
        // Clear the parent to mark the end of the suspended stack chain.
        prev.jmpbuf().m().parent = Ptr::null();
        let limit = to.jmpbuf().stack_limit.raw() as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::set_stack_limit_for_stack_switching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        self.stack_guard().set_stack_limit_for_stack_switching(limit);
        // Update the central stack info.
        if to.jmpbuf().is_on_central_stack {
            // DCHECK(is_suspend || is_return);
            // DCHECK_EQ(expected_target_state, wasm::JumpBuffer::Inactive);
            self.thread_local_top_mut().m().is_on_central_stack_flag = true as u8;
            self.thread_local_top_mut().m().central_stack_sp = to.central_stack_sp();
            self.thread_local_top_mut().m().central_stack_limit = to.jmpbuf().stack_limit.raw() as usize;
        } else if self.thread_local_top_mut().is_on_central_stack_flag != 0 {
            self.thread_local_top_mut().m().is_on_central_stack_flag = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                from.set_central_stack_sp(self.thread_local_top_mut().central_stack_sp);
                self.thread_local_top_mut().m().central_stack_sp = from.jmpbuf().sp;
                self.thread_local_top_mut().m().central_stack_limit = from.jmpbuf().stack_limit.raw() as usize;
            }
        }
    }

    pub unsafe fn switch_stacks_suspended(
        &self,
        from: Ptr<StackMemory>,
        to: Ptr<StackMemory>,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        sbxcheck_eq!(from.jmpbuf().state);
        // DCHECK_EQ(from, isolate_data()->active_stack());
        let is_resume = StackState::Inactive as i32 == StackState::Suspended as i32;
        from.jmpbuf().m().state = StackState::Suspended;
        from.jmpbuf().m().sp = sp;
        from.jmpbuf().m().fp = fp;
        from.jmpbuf().m().pc = pc;
        from.jmpbuf().m().stack_limit = Ptr::new(self.stack_guard().real_jslimit() as *mut rt::c_void);
        from.jmpbuf().m().is_on_central_stack = self.thread_local_top_mut().is_on_central_stack_flag != 0;
        from.set_contains_only_old_pointers(false);
        let _cmp = matches!(to.jmpbuf().state, StackState::Inactive);
        rt::check!(_cmp, v8_fatal, c"to->jmpbuf()->state == expected_target_state");
        to.jmpbuf().m().state = StackState::Active;
        self.isolate_data_mut().set_active_stack(to);
        // Return or suspend.
        let mut prev = from;
        let mut skipped = from.jmpbuf().parent;
        while skipped != to {
            // Should have been checked already.
            // DCHECK(!skipped->jmpbuf()->is_on_central_stack);
            prev = skipped;
            skipped = skipped.jmpbuf().parent;
        }
        // Clear the parent to mark the end of the suspended stack chain.
        prev.jmpbuf().m().parent = Ptr::null();
        let limit = to.jmpbuf().stack_limit.raw() as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::set_stack_limit_for_stack_switching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        self.stack_guard().set_stack_limit_for_stack_switching(limit);
        // Update the central stack info.
        if to.jmpbuf().is_on_central_stack {
            // DCHECK(is_suspend || is_return);
            // DCHECK_EQ(expected_target_state, wasm::JumpBuffer::Inactive);
            self.thread_local_top_mut().m().is_on_central_stack_flag = true as u8;
            self.thread_local_top_mut().m().central_stack_sp = to.central_stack_sp();
            self.thread_local_top_mut().m().central_stack_limit = to.jmpbuf().stack_limit.raw() as usize;
        } else if self.thread_local_top_mut().is_on_central_stack_flag != 0 {
            self.thread_local_top_mut().m().is_on_central_stack_flag = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                from.set_central_stack_sp(self.thread_local_top_mut().central_stack_sp);
                self.thread_local_top_mut().m().central_stack_sp = from.jmpbuf().sp;
                self.thread_local_top_mut().m().central_stack_limit = from.jmpbuf().stack_limit.raw() as usize;
            }
        }
    }

    /// Retires {stack}, to be called when returning or throwing from this
    /// stack.
    /// This updates the {StackMemory} state, removes it from the global
    /// {wasm_stacks} vector and clears the EPT entry of the {WasmStackObject}.
    /// This does not update the {ActiveContinuation} root or the stack limit.
    pub unsafe fn retire_wasm_stack(&self, stack: Ptr<StackMemory>) {
        // Clear the owning {WasmStackObject}'s external pointer to prevent a UAF.

        stack.clear_external_pointer_table_entry();
        let index = stack.index();
        // We can only return from a stack that was still in the global list.
        // DCHECK_LT(index, wasm_stacks().size());
        rt::scoped!(unique_ptr<StackMemory, default_delete<StackMemory>>, stack_ptr = unique_ptr::new_move(self.wasm_stacks().index_mut(index)));
        // DCHECK_EQ(stack_ptr.get(), stack);
        if index != self.wasm_stacks().size().wrapping_sub(1) {
            self.wasm_stacks().index_mut(index).assign_move::<(), (), ()>(self.wasm_stacks().back_mut());
            self.wasm_stacks().index_mut(index).set_index(index);
        }
        self.wasm_stacks().pop_back_2();
        (*self.stack_pool()).add(unique_ptr::new_move(stack_ptr.p()));
    }

    pub unsafe fn new_wasm_orphaned_global_handle(&self) -> Ptr<WasmOrphanedGlobalHandle> {
        WasmEngine::new_orphaned_global_handle(self.wasm_orphaned_handle.p())
    }
}

impl PerIsolateThreadData {
    pub unsafe fn destroy(&self) {}
}

impl ThreadDataTable {
    pub unsafe fn lookup(&self, thread_id: ThreadId) -> Ptr<PerIsolateThreadData> {
        let t = self.table.find_mut_2(thread_id.p());
        if unordered_map::eq(t, self.table.end_mut()) {
            return Ptr::null();
        }
        t.second
    }

    pub unsafe fn insert(&self, data: Ptr<PerIsolateThreadData>) {
        let inserted = self
            .table
            .insert_value_2(Ptr::to(&mut make_pair::<
                Ptr<ThreadId>,
                Ptr<Ptr<PerIsolateThreadData>>,
                _,
                _,
                ThreadId,
                Ptr<PerIsolateThreadData>,
            >(data.thread_id, data)))
            .second;
        check!(inserted, c"inserted");
    }

    pub unsafe fn remove(&self, data: Ptr<PerIsolateThreadData>) {
        self.table.erase_value(data.thread_id.p());
        if !data.is_null() {
            data.destroy();
            rt::operator_delete(data.cast::<rt::c_void>());
        }
    }

    pub unsafe fn remove_all_threads(&self) {
        let begin = self.table.begin_mut();
        let end = self.table.end_mut();
        while !unordered_map::eq(begin, end) {
            let x = begin.deref();
            if !x.second.is_null() {
                x.second.destroy();
                rt::operator_delete(x.second.cast::<rt::c_void>());
            }
            begin.inc();
        }
        self.table.clear_2();
    }
}

impl Isolate {
    /// Creates Isolate object. Must be used instead of constructing Isolate with
    /// new operator.
    pub unsafe fn make() -> Ptr<Self> { Self::make_with_group(IsolateGroup::acquire_default()) }

    pub unsafe fn make_with_group(group: Ptr<IsolateGroup>) -> Ptr<Self> { Self::allocate(group) }

    pub unsafe fn allocate(group: Ptr<IsolateGroup>) -> Ptr<Self> {
        // v8::V8::Initialize() must be called before creating any isolates.
        rt::dcheck!(!V8::get_current_platform().is_null());
        // Allocate Isolate itself on C++ heap, ensuring page alignment.
        let isolate_ptr = aligned_alloc(size_of::<Self>(), MINIMUM_OS_PAGE_SIZE as usize);
        // IsolateAllocator manages the virtual memory resources for the Isolate.
        let isolate = isolate_ptr.cast::<Self>();
        isolate.construct(group);
        isolate
    }

    /// A convenience helper that deinitializes and frees the isolate.
    pub unsafe fn delete(isolate: Ptr<Self>) {
        Self::deinitialize(isolate);
        Self::free(isolate);
    }

    /// Deinitialize Isolate object. Must be used instead of delete operator.
    /// Destroys the non-default isolates. Sets default isolate into
    /// "has_been_disposed" state rather then destroying, for legacy API reasons.
    /// Another free() call must be done after the isolate is deinitialized.
    /// This gives the embedder a chance to clean up before the address is released
    /// (which maybe reused in the next allocation).
    pub unsafe fn deinitialize(isolate: Ptr<Self>) {
        rt::dcheck!(!isolate.is_null());
        // v8::V8::Dispose() must only be called after deleting all isolates.
        rt::dcheck!(!V8::get_current_platform().is_null());
        // Temporarily set this isolate as current so that various parts of
        // the isolate can access it in their destructors without having a
        // direct pointer. We don't use Enter/Exit here to avoid
        // initializing the thread data.
        let saved_data = Self::current_per_isolate_thread_data();
        let saved_isolate = Self::try_get_current();
        Self::set_isolate_thread_locals(isolate, Ptr::null());
        isolate.set_thread_id(ThreadId::current());
        isolate.heap_mut().set_stack_start();
        isolate.deinit();
        let group = isolate.isolate_group();
        isolate.destroy();
        // Only release the group once all other Isolate members have been destroyed.
        group.release();
        // Restore the previous current isolate.
        Self::set_isolate_thread_locals(saved_isolate, saved_data);
    }

    /// Frees the address of the isolate. Must be called after deinitialize().
    pub unsafe fn free(isolate: Ptr<Self>) {
        rt::dcheck!(!isolate.is_null());
        // Free the memory allocated for the Isolate.
        aligned_free(isolate.cast());
    }

    pub unsafe fn set_up_from_read_only_artifacts(&self, artifacts: Ptr<ReadOnlyArtifacts>) {
        rt::dcheck!(!artifacts.is_null());
        let id = artifacts.initial_next_unique_sfi_id() as i32;
        self.initialize_next_unique_sfi_id(id as u32);
        rt::dcheck!(!artifacts.read_only_heap().is_null());
        rt::dcheck!(!!self.read_only_heap.is_null() || self.read_only_heap == artifacts.read_only_heap());
        self.m().read_only_heap = artifacts.read_only_heap();
        self.heap.set_up_from_read_only_heap(self.read_only_heap);
    }

    /// Page allocator that must be used for allocating V8 heap pages.
    pub unsafe fn page_allocator(&self) -> Ptr<PageAllocator> { self.isolate_group().page_allocator() }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, isolate_group: Ptr<IsolateGroup>) {
        self.isolate_data.construct(self.p(), isolate_group);
        self.m().is_shared_space_isolate = false;
        self.m().isolate_group = isolate_group;
        self.heap.construct();
        self.m().read_only_heap = Ptr::null();
        self.m().string_table = unique_ptr::<StringTable, default_delete<StringTable>>::new();
        self.m().string_forwarding_table =
            unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::new();
        self.m().id = ISOLATE_COUNTER.p().fetch_add(1, MEMORY_ORDER_RELAXED);
        self.m().entry_stack = AtomicPtr::<Ptr<EntryStackItem>>::from_value(Ptr::null());
        self.m().stack_trace_nesting_level = 0;
        self.m().was_locker_ever_used = AtomicBool::from_value(false);
        self.m().incomplete_message = Ptr::null();
        self.m().bootstrapper = Ptr::null();
        self.m().tiering_manager = Ptr::null();
        self.m().compilation_cache = Ptr::null();
        self.m().async_counters = <shared_ptr<Counters>>::new();
        self.break_access.construct();
        self.feedback_vector_access.construct();
        self.internalized_string_access.construct();
        self.full_transition_array_access.construct();
        self.shared_function_info_access.construct();
        self.map_updater_access.construct();
        self.boilerplate_migration_access.construct();
        self.m().v8_file_logger = Ptr::null();
        self.m().load_stub_cache = Ptr::null();
        self.m().store_stub_cache = Ptr::null();
        self.m().define_own_stub_cache = Ptr::null();
        self.m().has_stub_cache = Ptr::null();
        self.m().current_deoptimizer = Ptr::null();
        self.m().deoptimizer_lazy_throw = false;
        self.m().materialized_object_store = Ptr::null();
        self.m().capture_stack_trace_for_uncaught_exceptions = false;
        self.m().stack_trace_for_uncaught_exceptions_frame_limit = 0;
        self.m().stack_trace_for_uncaught_exceptions_options = StackTrace::OVERVIEW;
        self.m().descriptor_lookup_cache = Ptr::null();
        self.m().unicode_cache = Ptr::null();
        let p = rt::operator_new(size_of::<TracingAccountingAllocator>()).cast::<TracingAccountingAllocator>();
        p.construct(self.p());
        self.m().allocator = p.cast();
        self.m().inner_pointer_to_code_cache = Ptr::null();
        self.m().global_handles = Ptr::null();
        self.traced_handles.construct(self.p());
        self.m().eternal_handles = Ptr::null();
        self.m().thread_manager = Ptr::null();
        self.m().bigint_processor = Ptr::null();
        self.m().runtime_state = RuntimeState::new();
        self.m().builtins = Builtins::new(self.p());
        self.m().builtins_effects_analyzer = Ptr::null();
        self.m().setup_delegate = Ptr::null();
        self.m().num_active_deserializers = atomic::<i32, __atomic_base<i32>>::new();
        self.m().regexp_stack = Ptr::null();
        self.m().regexp_indices = vector::<i32, allocator<i32>>::new();
        self.m().active_dynamic_regexp_result_vectors = UnorderedSetI32Ptr::new();
        self.m().date_cache = Ptr::null();
        self.m().random_number_generator = Ptr::null();
        self.m().fuzzer_rng = Ptr::null();
        self.m().release_cpp_heap_callback = None;
        self.m().promise_hook = None;
        self.m().host_import_module_dynamically_callback = None;
        self.m().host_import_module_with_phase_dynamically_callback = None;
        self.m().code_coverage_mode = AtomicCoverageMode::from_value(CoverageMode::BestEffort);
        self.m().battery_saver_mode_enabled = AtomicBool::from_value(false);
        self.m().memory_saver_mode_enabled = AtomicBool::from_value(false);
        self.m().context_slot_not_assigned_is_unreliable = AtomicBool::from_value(false);
        self.m().host_initialize_import_meta_object_callback = None;
        self.m().host_create_shadow_realm_context_callback = None;
        self.m().default_locale = string::new();
        rt::construct_array(
            self.icu_object_cache.p().cast::<ICUObjectCacheEntry>(),
            rt::len(self.icu_object_cache.p()),
            |e_2| *e_2.m() = ICUObjectCacheEntry::new(),
        );
        self.m().serializer_enabled = false;
        self.m().has_fatal_error = false;
        self.m().initialized_from_snapshot = false;
        self.m().is_short_builtin_calls_enabled = false;
        self.m().priority = AtomicIsolatePriority::from_value(IsolatePriority::UserBlocking);
        self.m().owns_shareable_data = true;
        self.m().log_object_relocation = false;
        self.m().code_cage_base = 0;
        self.m().time_millis_at_init = 0.0;
        self.m().debug = Ptr::null();
        let p_2 = rt::operator_new(size_of::<Logger>()).cast::<Logger>();
        *p_2.m() = rt::zeroed!(Logger);
        p_2.construct();
        self.m().logger = p_2;
        self.m().ast_string_constants = Ptr::null();
        self.m().interpreter = Ptr::null();
        self.m().compiler_cache = Ptr::null();
        self.m().compiler_zone = Ptr::null();
        self.m().lazy_compile_dispatcher =
            unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::new();
        self.m().baseline_batch_compiler = Ptr::null();
        self.m().maglev_concurrent_dispatcher = Ptr::null();
        self.m().api_interrupts_queue = QueueFn::new();
        self.m().api_interrupt_depth = 0;
        self.m().string_stream_current_security_token = TaggedObject::new();
        self.m().default_microtask_queue =
            BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p(),
            }));
        self.m().microtask_queues = VectorMicrotaskQueue::new();
        self.m().detailed_source_positions_for_profiling = V8_FLAGS.detailed_line_info.to_value();
        self.m().preprocessing_exception = false;
        self.m().optimizing_compile_dispatcher = Ptr::null();
        let p_3 = rt::operator_new(size_of::<PersistentHandlesList>()).cast::<PersistentHandlesList>();
        p_3.construct();
        self.m().persistent_handles_list =
            unique_ptr::<PersistentHandlesList, default_delete<PersistentHandlesList>>::with_ptr(p_3);
        self.m().force_slow_path = false;
        self.m().enable_ro_allocation_for_snapshot = false;
        self.m().initialized = false;
        self.m().jitless = V8_FLAGS.jitless.to_value();
        self.m().next_optimization_id = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.m().next_unique_sfi_id = atomic::<u32, __atomic_base<u32>>::from_value(0);
        self.m().next_module_async_evaluation_ordinal = SourceTextModule::FIRST_ASYNC_EVALUATION_ORDINAL;
        self.m().before_call_entered_callbacks = vector::<
            Option<unsafe fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
        >::new();
        self.m().call_completed_callbacks = vector::<
            Option<unsafe fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
        >::new();
        self.m().use_counter_callback = None;
        self.m().turbo_statistics = <shared_ptr<CompilationStatistics>>::new();
        self.m().maglev_statistics = <shared_ptr<CompilationStatistics>>::new();
        self.m().metrics_recorder = <shared_ptr<Recorder>>::new();
        self.m().last_recorder_context_id = 0;
        self.m().recorder_context_id_map = UnorderedMapContext::new();
        self.m().last_long_task_stats_counter = 0;
        self.m().long_task_stats = LongTaskStats::new();
        self.m().startup_object_cache = vector::<TaggedObject, allocator<TaggedObject>>::new();
        self.m().shared_heap_object_cache = vector::<TaggedObject, allocator<TaggedObject>>::new();
        self.m().builtins_constants_table_builder = Ptr::null();
        self.m().embedded_blob_code = Ptr::null();
        self.m().embedded_blob_code_size = 0;
        self.m().embedded_blob_data = Ptr::null();
        self.m().embedded_blob_data_size = 0;
        self.m().array_buffer_allocator = Ptr::null();
        self.m().array_buffer_allocator_shared = <shared_ptr<ArrayBufferAllocator>>::new();
        self.m().array_buffer_max_size = 0;
        self.m().task_runner = <shared_ptr<TaskRunner>>::new();
        self.futex_wait_list_node.construct();
        let p_4 = rt::operator_new(size_of::<CancelableTaskManager>()).cast::<CancelableTaskManager>();
        p_4.construct();
        self.m().cancelable_task_manager = p_4;
        self.m().console_delegate =
            BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_103_VALUE.p(),
            }));
        self.m().async_event_delegate = Ptr::null();
        self.m().promise_hook_flags = 0;
        self.m().current_async_task_id = 0;
        self.m().main_thread_local_isolate = unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::new();
        self.m().abort_on_uncaught_exception_callback = None;
        self.m().allow_atomics_wait = true;
        self.managed_ptr_destructors_mutex.construct();
        self.m().managed_ptr_destructors_head = Ptr::null();
        self.m().shared_managed_ptr_destructors_head = Ptr::null();
        self.m().elements_deletion_counter = 0;
        self.m().tracing_cpu_profiler =
            unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::new();
        self.m().embedded_file_writer = Ptr::null();
        self.m().prepare_stack_trace_callback = None;
        self.thread_data_table_mutex.construct();
        self.m().thread_data_table = ThreadDataTable::new();
        self.m().shared_space_isolate = optional_2::<Ptr<Self>>::new();
        self.m().shared_external_pointer_space = Ptr::null();
        self.m().shared_trusted_pointer_space = Ptr::null();
        self.m().global_safepoint_prev_client_isolate = Ptr::null();
        self.m().global_safepoint_next_client_isolate = Ptr::null();
        self.m().code_pages = AtomicPtr::<Ptr<vector<MemoryRange, allocator<MemoryRange>>>>::from_value(Ptr::null());
        self.m().code_pages_buffer1 = vector::<MemoryRange, allocator<MemoryRange>>::new();
        self.m().code_pages_buffer2 = vector::<MemoryRange, allocator<MemoryRange>>::new();
        self.code_pages_mutex.construct();
        self.m().stack_size = V8_FLAGS.stack_size.to_value().wrapping_mul(KB) as usize;
        self.wasm_shared_canonical_types_mutex.construct();
        self.m().wasm_code_look_up_cache = Ptr::null();
        self.m().wasm_stacks = VectorStackMemory::new();
        self.m().wasm_orphaned_handle = Ptr::null();
        self.m().stack_pool = StackPool::new();
        self.m().allocate_crash_key_string_callback = function_4::<*const i8, i32, *mut rt::c_void>::new();
        self.m().set_crash_key_string_callback =
            function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::new();
        self.m().wasm_revec_verifier_for_test = Ptr::null();
        self.m().is_frozen = false;
        self.check_isolate_layout();
        // ThreadManager is initialized early to support locking an isolate
        // before it is entered.
        let p_5 = rt::operator_new(size_of::<ThreadManager>()).cast::<ThreadManager>();
        p_5.construct(self.p());
        self.m().thread_manager = p_5;
        self.handle_scope_data().initialize();
        self.m().exception_behavior = None;
        self.m().oom_behavior = None;
        self.m().oom_callback_data = Ptr::null();
        self.m().event_logger = None;
        self.m().modify_code_gen_callback = None;
        self.m().dynamic_script_callback = None;
        self.m().allow_wasm_code_gen_callback = None;
        self.m().wasm_module_callback = None;
        self.m().deprecated_wasm_module_callback = None;
        self.m().wasm_instance_callback = None;
        self.m().deprecated_wasm_instance_callback = None;
        self.m().sharedarraybuffer_constructor_enabled_callback = None;
        self.m().wasm_streaming_callback = None;
        self.m().wasm_async_resolve_promise_callback = Some(default_wasm_async_resolve_promise_callback_plain);
        self.m().wasm_load_source_map_callback = None;
        self.m().wasm_custom_descriptors_enabled_callback = None;
        self.m().is_js_api_wrapper_native_error_callback = None;
        self.m().array_buffer_detach_callback = None;
        self.m().relocatable_top = Ptr::null();
        self.m().string_stream_debug_object_cache = Ptr::null();
        self.m().string_stream_current_security_token = TaggedObject::new();
        self.m().api_external_references = Ptr::null();
        self.m().external_reference_map = Ptr::null();
        self.m().root_index_map = Ptr::null();
        self.m().code_tracer = Ptr::null();
        self.m().promise_reject_callback = None;
        self.m().exception_propagation_callback = None;
        self.m().snapshot_blob = Ptr::null();
        self.m().code_and_metadata_size = 0;
        self.m().bytecode_and_metadata_size = 0;
        self.m().external_script_source_size = 0;
        self.m().num_cpu_profilers = 0;
        self.m().formatting_stack_trace = false;
        self.m().disable_bytecode_flushing = false;
        self.m().last_console_context_id = 0;
        self.m().inspector = Ptr::null();
        self.m().node_observer = Ptr::null();
        self.m().javascript_execution_assert = true;
        self.m().javascript_execution_throws = true;
        self.m().javascript_execution_dump = true;
        self.m().javascript_execution_counter = 0;
        self.m().deoptimization_assert = true;
        self.m().compilation_assert = true;
        self.m().no_exception_assert = true;
        self.m().js_object_modification_assert = true;
        self.m().allow_side_effects_in_interrupt_handler = true;
        self.m().wasm_switch_to_the_central_stack_counter = 0;
        rt::memset_inline(
            self.jsregexp_static_offsets_vector.p().cast::<rt::c_void>(),
            0i32,
            size_of::<i32>() * Self::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE as usize,
        );
        rt::memset_inline(
            self.bad_char_shift_table.p().cast::<rt::c_void>(),
            0i32,
            size_of::<i32>() * Self::UC16_ALPHABET_SIZE as usize,
        );
        rt::memset_inline(
            self.good_suffix_shift_table.p().cast::<rt::c_void>(),
            0i32,
            size_of::<i32>() * (Self::BM_MAX_SHIFT + 1) as usize,
        );
        rt::memset_inline(
            self.suffix_table.p().cast::<rt::c_void>(),
            0i32,
            size_of::<i32>() * (Self::BM_MAX_SHIFT + 1) as usize,
        );
        self.initialize_logging_and_counters();
        let p_6 = rt::operator_new(size_of::<Debug>()).cast::<Debug>();
        p_6.construct(self.p());
        self.m().debug = p_6;
        self.initialize_default_embedded_blob();
        // If we are in production V8 and not in mksnapshot we have to pass the
        // landing pad builtin to the WebAssembly TrapHandler.
        // TODO(ahaas): Isolate creation is the earliest point in time when builtins
        // are available, so we cannot set the landing pad earlier at the moment.
        // However, if builtins ever get loaded during process initialization time,
        // then the initialization of the trap handler landing pad should also go
        // there.
        // TODO(ahaas): The code of the landing pad does not have to be a builtin,
        // we could also just move it to the trap handler, and implement it e.g. with
        // inline assembly. It's not clear if that's worth it.
        if Self::current_embedded_blob_code_size() != 0 && !FlagValues::WASM_JITLESS.to_value() {
            let landing_pad = Builtins::EmbeddedEntryOf(builtin::WasmTrapHandlerLandingPad);
            set_landing_pad(landing_pad);
        }
    }

    pub unsafe fn check_isolate_layout(&self) {
        const {
            assert!(offset_of!(SegmentedTableBase, base) as i32 == Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET)
        };
        const { assert!(size_of::<ExternalPointerTable>() as i32 == Internals::EXTERNAL_ENTITY_TABLE_SIZE) };
        const {
            assert!(offset_of!(SegmentedTableBase, base) as i32 == Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET)
        };
        const {
            assert!(offset_of!(SegmentedTableBase, base) as i32 == Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET)
        };
        const { assert!(size_of::<TrustedPointerTable>() as i32 == Internals::EXTERNAL_ENTITY_TABLE_SIZE) };
        const { assert!(size_of::<JSDispatchTable>() as i32 == Internals::EXTERNAL_ENTITY_TABLE_SIZE) };
        const { assert!(offset_of!(Self, isolate_data) == 0) };
        const { assert!(offset_of!(Self, isolate_data.stack_guard) as i32 == Internals::ISOLATE_STACK_GUARD_OFFSET) };
        const { assert!(offset_of!(Self, isolate_data.is_marking_flag) as i32 == Internals::VARIOUS_BOOLEAN_FLAGS_OFFSET) };
        const { assert!(offset_of!(Self, isolate_data.error_message_param) as i32 == Internals::ERROR_MESSAGE_PARAM_OFFSET) };
        const {
            assert!(
                offset_of!(Self, isolate_data.builtin_tier0_entry_table) as i32
                    == Internals::BUILTIN_TIER0_ENTRY_TABLE_OFFSET
            )
        };
        const { assert!(offset_of!(Self, isolate_data.builtin_tier0_table) as i32 == Internals::BUILTIN_TIER0_TABLE_OFFSET) };
        const { assert!(offset_of!(Self, isolate_data.new_allocation_info) as i32 == Internals::NEW_ALLOCATION_INFO_OFFSET) };
        const { assert!(offset_of!(Self, isolate_data.old_allocation_info) as i32 == Internals::OLD_ALLOCATION_INFO_OFFSET) };
        const { assert!(offset_of!(Self, isolate_data.cage_base) as i32 == Internals::ISOLATE_CAGE_BASE_OFFSET) };
        const {
            assert!(
                offset_of!(Self, isolate_data.long_task_stats_counter) as i32
                    == Internals::ISOLATE_LONG_TASK_STATS_COUNTER_OFFSET
            )
        };
        const { assert!(offset_of!(Self, isolate_data.stack_guard) as i32 == Internals::ISOLATE_STACK_GUARD_OFFSET) };
        const {
            assert!(
                offset_of!(Self, isolate_data.thread_local_top) as i32 == Internals::ISOLATE_THREAD_LOCAL_TOP_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.handle_scope_data) as i32 == Internals::ISOLATE_HANDLE_SCOPE_DATA_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.handle_scope_implementer) as i32
                    == Internals::ISOLATE_HANDLE_SCOPE_IMPLEMENTER_OFFSET
            )
        };
        const { assert!(offset_of!(Self, isolate_data.embedder_data) as i32 == Internals::ISOLATE_EMBEDDER_DATA_OFFSET) };
        const {
            assert!(
                offset_of!(Self, isolate_data.external_pointer_table) as i32
                    == Internals::ISOLATE_EXTERNAL_POINTER_TABLE_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.shared_external_pointer_table) as i32
                    == Internals::ISOLATE_SHARED_EXTERNAL_POINTER_TABLE_ADDRESS_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.trusted_cage_base) as i32 == Internals::ISOLATE_TRUSTED_CAGE_BASE_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.trusted_pointer_table) as i32
                    == Internals::ISOLATE_TRUSTED_POINTER_TABLE_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.shared_trusted_pointer_table) as i32
                    == Internals::ISOLATE_SHARED_TRUSTED_POINTER_TABLE_ADDRESS_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.js_dispatch_table) as i32 == Internals::ISOLATE_JS_DISPATCH_TABLE_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.api_callback_thunk_argument) as i32
                    == Internals::ISOLATE_API_CALLBACK_THUNK_ARGUMENT_OFFSET
            )
        };
        const {
            assert!(
                offset_of!(Self, isolate_data.continuation_preserved_embedder_data) as i32
                    == Internals::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET
            )
        };
        const { assert!(offset_of!(Self, isolate_data.roots_table) as i32 == Internals::ISOLATE_ROOTS_OFFSET) };
        check!(
            is_aligned(self.isolate_data.p().raw() as usize, ISOLATE_DATA_ALIGNMENT),
            c"IsAligned(reinterpret_cast<Address>(&isolate_data_), kIsolateDataAlignment)"
        );
        const { assert!(Internals::STACK_GUARD_SIZE as usize == size_of::<StackGuard>()) };
        const {
            assert!(
                Internals::BUILTIN_TIER0_TABLE_SIZE == crate::builtin_definitions::TIER0_COUNT * SYSTEM_POINTER_SIZE
            )
        };
        const {
            assert!(
                Internals::BUILTIN_TIER0_ENTRY_TABLE_SIZE
                    == crate::builtin_definitions::TIER0_COUNT * SYSTEM_POINTER_SIZE
            )
        };
        // Ensure that certain hot IsolateData fields fall into the same CPU cache
        // line.
        const { assert!(offset_of!(Self, isolate_data) == 0) };
        // Fields written on every CEntry/CallApiCallback/CallApiGetter call.
        // See MacroAssembler::EnterExitFrame/LeaveExitFrame.
        const {
            assert!(
                (offset_of!(IsolateData, thread_local_top.c_entry_fp) & 0xffffffffffffffc0)
                    == (offset_of!(IsolateData, thread_local_top.c_function) & 0xffffffffffffffc0)
            )
        };
        const {
            assert!(
                (offset_of!(IsolateData, thread_local_top.c_entry_fp) & 0xffffffffffffffc0)
                    == (offset_of!(IsolateData, thread_local_top.context) & 0xffffffffffffffc0)
            )
        };
        const {
            assert!(
                (offset_of!(IsolateData, thread_local_top.c_entry_fp) & 0xffffffffffffffc0)
                    == (offset_of!(IsolateData, thread_local_top.topmost_script_having_context) & 0xffffffffffffffc0)
            )
        };
        const {
            assert!(
                (offset_of!(IsolateData, thread_local_top.c_entry_fp) & 0xffffffffffffffc0)
                    == (offset_of!(IsolateData, thread_local_top.last_api_entry) & 0xffffffffffffffc0)
            )
        };
        // Fields written on every MacroAssembler::call_c_function call.
        // LinearAllocationArea objects must not cross cache line boundary.
        const {
            assert!(
                (offset_of!(IsolateData, new_allocation_info) & 0xffffffffffffffc0)
                    == ((offset_of!(IsolateData, new_allocation_info) + size_of::<LinearAllocationArea>() - 1)
                        & 0xffffffffffffffc0)
            )
        };
        const {
            assert!(
                (offset_of!(IsolateData, old_allocation_info) & 0xffffffffffffffc0)
                    == ((offset_of!(IsolateData, old_allocation_info) + size_of::<LinearAllocationArea>() - 1)
                        & 0xffffffffffffffc0)
            )
        };
    }

    pub unsafe fn clear_serializer_data(&self) {
        if !self.external_reference_map.is_null() {
            self.external_reference_map.destroy();
            rt::operator_delete(self.external_reference_map.cast::<rt::c_void>());
        }
        self.m().external_reference_map = Ptr::null();
    }

    /// When profiling status changes, call this function to update the single bool
    /// cache.
    pub unsafe fn update_log_object_relocation(&self) {
        self.m().log_object_relocation = FlagValues::VERIFY_PREDICTABLE.to_value()
            || self.is_logging_code_creation()
            || self.v8_file_logger().is_logging()
            || (!self.heap_mut().heap_profiler().is_null()
                && self.heap_mut().heap_profiler().is_tracking_object_moves())
            || self.heap_mut().has_heap_object_allocation_tracker();
    }

    /// Remove dead microtask queues from the list.
    pub unsafe fn compact_microtask_queues(&self) {
        self.microtask_queues.erase_wrap_iter_ptr___wrap_iter(
            __wrap_iter::from_ptr(remove_if_compact_microtask_queues_closure(
                self.microtask_queues.begin_mut(),
                self.microtask_queues.end_mut(),
                CompactMicrotaskQueuesClosure { _empty: 0 },
            )),
            __wrap_iter::from_ptr(self.microtask_queues.end_mut()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactMicrotaskQueuesClosure {
    pub _empty: u8,
}

impl CompactMicrotaskQueuesClosure {
    #[inline]
    pub unsafe fn call(&self, weak_ptr: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) -> bool {
        !weak_ptr.to_bool()
    }
}

impl Isolate {
    pub unsafe fn register_microtask_queue(&self, queue: Ptr<MicrotaskQueue>) {
        self.compact_microtask_queues();
        rt::object!(
            t = BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::construct_microtask_queue(
                queue,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_692_VALUE.p() })
            )
        );
        self.microtask_queues.push_back_move_6(t);
    }

    pub unsafe fn deinit(&self) {
        // All client isolates should already be detached when the shared heap isolate
        // tears down.
        if self.is_shared_space_isolate() {
            self.global_safepoint().assert_no_clients_on_tear_down();
        }
        let safepoint = self.global_safepoint();
        if !safepoint.is_null() && self.p() != safepoint.shared_space_isolate() {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(self.heap_mut()));
            self.main_thread_local_heap().execute_main_thread_while_parked(DeinitClosure { safepoint });
        }
        // We start with the heap tear down so that releasing managed objects does
        // not cause a GC.
        self.heap.start_tear_down();
        let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(self.heap_mut()));
        self.tracing_cpu_profiler.reset::<(), (), (), ()>(Ptr::null());
        if V8_FLAGS.stress_sampling_allocation_profiler.to_value() > 0 {
            self.heap_mut().heap_profiler().stop_sampling_heap_profiler();
        }
        self.metrics_recorder.notify_isolate_disposal();
        self.recorder_context_id_map.clear();
        FutexEmulation::isolate_deinit(self.p());
        self.debug().unload();
        get_wasm_engine().delete_compile_jobs_on_isolate(self.p());
        BackingStore::remove_shared_wasm_memory_objects(self.p());
        if self.concurrent_recompilation_enabled() {
            self.optimizing_compile_dispatcher.start_tear_down();
        }
        if V8_FLAGS.print_deopt_stress.to_value() {
            printf_io_file(
                *stdout.p(),
                c"=== Stress deopt counter: %lu\n".p(),
                rt::va!(self.isolate_data.stress_deopt_count),
            );
        }
        // We must stop the logger before we tear down other components.
        let sampler = self.v8_file_logger.sampler();
        if !sampler.is_null() && sampler.is_active() {
            sampler.stop();
        }
        self.v8_file_logger.stop_profiler_thread();
        self.free_thread_resources();
        // Stop concurrent tasks before destroying resources since they might still
        // use those.
        self.cancelable_task_manager().cancel_and_wait();
        // Delete any remaining regexp::ResultVector instances.
        let begin = self.active_dynamic_regexp_result_vectors.begin_mut();
        let end = self.active_dynamic_regexp_result_vectors.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let v = *begin.deref();
            if !v.is_null() {
                rt::operator_delete_array(v.cast::<rt::c_void>());
            }
            begin.inc();
        }
        self.active_dynamic_regexp_result_vectors.clear();
        // Cancel all compiler tasks.

        if !self.baseline_batch_compiler.is_null() {
            self.baseline_batch_compiler.destroy();
            rt::operator_delete(self.baseline_batch_compiler.cast::<rt::c_void>());
        }
        self.m().baseline_batch_compiler = Ptr::null();
        if !self.maglev_concurrent_dispatcher.is_null() {
            self.maglev_concurrent_dispatcher.destroy();
            rt::operator_delete(self.maglev_concurrent_dispatcher.cast::<rt::c_void>());
        }
        self.m().maglev_concurrent_dispatcher = Ptr::null();
        if self.lazy_compile_dispatcher.to_bool() {
            self.lazy_compile_dispatcher.abort_all();
            self.lazy_compile_dispatcher.reset::<(), (), (), ()>(Ptr::null());
        }
        if self.concurrent_recompilation_enabled() {
            self.optimizing_compile_dispatcher.finish_tear_down();
            if !self.optimizing_compile_dispatcher.is_null() {
                self.optimizing_compile_dispatcher.destroy();
                rt::operator_delete(self.optimizing_compile_dispatcher.cast::<rt::c_void>());
            }
            self.m().optimizing_compile_dispatcher = Ptr::null();
        }
        // At this point there are no more background threads left in this isolate.
        self.heap.safepoint().assert_main_thread_is_only_thread();
        // Tear down data that requires the shared heap before detaching.
        self.heap.tear_down_with_shared_heap();
        self.dump_and_reset_builtins_profile_data();
        // Detach from the isolate group and then unlock the mutex.
        let safepoint = self.global_safepoint();
        if !safepoint.is_null() && self.p() != safepoint.shared_space_isolate() {
            safepoint.remove_client(self.p());
            safepoint.clients_mutex.unlock();
        }
        self.shared_space_isolate.reset();
        // Since there are no other threads left, we can lock this mutex without any
        // ceremony. This signals to the tear down code that we are in a safepoint.
        let _safepoint = rt::scoped(RecursiveMutexGuard::new(self.heap.safepoint().local_heaps_mutex.p()));
        self.release_shared_ptrs();
        self.builtins.TearDown();
        self.bootstrapper.tear_down();
        if !self.tiering_manager.is_null() {
            if !self.tiering_manager.is_null() {
                rt::operator_delete(self.tiering_manager.cast::<rt::c_void>());
            }
            self.m().tiering_manager = Ptr::null();
        }
        // After all concurrent tasks are stopped, we know for sure that stats aren't
        // updated anymore.
        self.dump_and_reset_stats();
        // Contains zones that should be released to the page pool before the heap is
        // torn down.
        if !self.ast_string_constants.is_null() {
            self.ast_string_constants.destroy();
            rt::operator_delete(self.ast_string_constants.cast::<rt::c_void>());
        }
        self.m().ast_string_constants = Ptr::null();
        self.heap.tear_down();
        self.isolate_group().remove_isolate(self.p());
        if !self.inner_pointer_to_code_cache.is_null() {
            self.inner_pointer_to_code_cache.destroy();
            InnerPointerToCodeCache::operator_delete(self.inner_pointer_to_code_cache.cast());
        }
        self.m().inner_pointer_to_code_cache = Ptr::null();
        self.main_thread_local_isolate.reset::<(), (), (), ()>(Ptr::null());
        let logfile = self.v8_file_logger.tear_down_and_get_log_file();
        if !logfile.is_null() {
            fclose(logfile);
        }
        get_wasm_engine().remove_isolate(self.p());
        if !self.wasm_code_look_up_cache.is_null() {
            self.wasm_code_look_up_cache.destroy();
            WasmCodeLookupCache::operator_delete(self.wasm_code_look_up_cache.cast());
        }
        self.m().wasm_code_look_up_cache = Ptr::null();
        self.tear_down_embedded_blob();
        if !self.interpreter.is_null() {
            self.interpreter.delete();
        }
        self.m().interpreter = Ptr::null();
        if !self.logger.is_null() {
            self.logger.destroy();
            rt::operator_delete(self.logger.cast::<rt::c_void>());
        }
        self.m().logger = Ptr::null();
        if !self.root_index_map.is_null() {
            self.root_index_map.destroy();
            rt::operator_delete(self.root_index_map.cast::<rt::c_void>());
        }
        self.m().root_index_map = Ptr::null();
        if !self.compiler_zone.is_null() {
            self.compiler_zone.destroy();
            rt::operator_delete(self.compiler_zone.cast::<rt::c_void>());
        }
        self.m().compiler_zone = Ptr::null();
        self.m().compiler_cache = Ptr::null();
        self.set_code_pages(Ptr::null());
        self.clear_serializer_data();
        if self.owns_string_tables() {
            self.string_forwarding_table().tear_down();
            // DCHECK_NULL(string_table.get());
            // DCHECK_NULL(string_forwarding_table.get());
        }
        self.external_pointer_table().tear_down_space(self.heap_mut().young_external_pointer_space().cast());
        self.external_pointer_table().tear_down_space(self.heap_mut().old_external_pointer_space().cast());
        self.external_pointer_table()
            .detach_space_from_read_only_segments(self.heap_mut().read_only_external_pointer_space().cast());
        self.external_pointer_table().tear_down_space(self.heap_mut().read_only_external_pointer_space().cast());
        self.external_pointer_table().tear_down();
        if self.owns_shareable_data() {
            self.shared_external_pointer_table().tear_down_space(self.shared_external_pointer_space().cast());
            self.shared_external_pointer_table().tear_down();
            if !self.isolate_data.shared_external_pointer_table.is_null() {
                rt::operator_delete(self.isolate_data.shared_external_pointer_table.cast::<rt::c_void>());
            }
            self.m().isolate_data.shared_external_pointer_table = Ptr::null();
            if !self.shared_external_pointer_space.is_null() {
                self.shared_external_pointer_space.destroy();
                rt::operator_delete(self.shared_external_pointer_space.cast::<rt::c_void>());
            }
            self.m().shared_external_pointer_space = Ptr::null();
        }
        self.cpp_heap_pointer_table().tear_down_space(self.heap_mut().cpp_heap_pointer_space().cast());
        self.cpp_heap_pointer_table().tear_down();
        self.trusted_pointer_table().tear_down_space(self.heap_mut().trusted_pointer_space());
        self.trusted_pointer_table()
            .detach_space_from_read_only_segments(self.heap_mut().read_only_trusted_pointer_space());
        self.trusted_pointer_table().tear_down_space(self.heap_mut().read_only_trusted_pointer_space());
        self.trusted_pointer_table().tear_down();
        if self.owns_shareable_data() {
            self.shared_trusted_pointer_table().tear_down_space(self.shared_trusted_pointer_space());
            self.shared_trusted_pointer_table().tear_down();
            if !self.isolate_data.shared_trusted_pointer_table.is_null() {
                rt::operator_delete(self.isolate_data.shared_trusted_pointer_table.cast::<rt::c_void>());
            }
            self.m().isolate_data.shared_trusted_pointer_table = Ptr::null();
            if !self.shared_trusted_pointer_space.is_null() {
                self.shared_trusted_pointer_space.destroy();
                rt::operator_delete(self.shared_trusted_pointer_space.cast::<rt::c_void>());
            }
            self.m().shared_trusted_pointer_space = Ptr::null();
        }
        self.js_dispatch_table().tear_down_space(self.heap_mut().js_dispatch_table_space());
        self.js_dispatch_table()
            .detach_space_from_read_only_segments(self.heap_mut().read_only_js_dispatch_table_space());
        self.js_dispatch_table().tear_down_space(self.heap_mut().read_only_js_dispatch_table_space());
        self.js_dispatch_table().tear_down();
        let _lock_guard = rt::scoped(MutexGuard::new(self.thread_data_table_mutex.p()));
        self.thread_data_table.remove_all_threads();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeinitClosure {
    pub safepoint: Ptr<GlobalSafepoint>,
}

impl DeinitClosure {
    #[inline]
    pub unsafe fn call(&self) { self.safepoint.clients_mutex.lock(); }
}

impl Isolate {
    pub unsafe fn set_isolate_thread_locals(isolate: Ptr<Self>, data: Ptr<PerIsolateThreadData>) {
        Self::set_current(isolate);
        LocalHeap::set_current(if !isolate.is_null() && !isolate.main_thread_local_isolate().is_null() {
            isolate.main_thread_local_heap()
        } else {
            Ptr::null()
        });
        *G_CURRENT_PER_ISOLATE_THREAD_DATA.p().m() = data;
        if !isolate.is_null() && !isolate.main_thread_local_isolate().is_null() {
            WriteBarrier::set_for_thread(isolate.main_thread_local_heap().marking_barrier());
        } else {
            WriteBarrier::set_for_thread(Ptr::null());
        }
    }

    pub unsafe fn destroy(&self) {
        rt::dcheck!(self.current_deoptimizer.is_null());
        // The entry stack must be empty when we get here.
        // DCHECK(entry_stack == nullptr || entry_stack.load()->previous_item == nullptr);
        let p = self.entry_stack.to_value();
        if !p.is_null() {
            rt::operator_delete(p.cast::<rt::c_void>());
        }
        self.entry_stack.assign(Ptr::null());
        if !self.date_cache.is_null() {
            self.date_cache.delete();
        }
        self.m().date_cache = Ptr::null();
        Stack::delete(self.regexp_stack);
        self.m().regexp_stack = Ptr::null();
        if !self.descriptor_lookup_cache.is_null() {
            rt::operator_delete(self.descriptor_lookup_cache.cast::<rt::c_void>());
        }
        self.m().descriptor_lookup_cache = Ptr::null();
        let p_2 = self.isolate_data.allocation_site_cache();
        if !p_2.is_null() {
            rt::operator_delete(p_2.cast::<rt::c_void>());
        }
        self.isolate_data.set_allocation_site_cache(Ptr::null());
        if !self.load_stub_cache.is_null() {
            self.load_stub_cache.destroy();
            rt::operator_delete(self.load_stub_cache.cast::<rt::c_void>());
        }
        self.m().load_stub_cache = Ptr::null();
        if !self.store_stub_cache.is_null() {
            self.store_stub_cache.destroy();
            rt::operator_delete(self.store_stub_cache.cast::<rt::c_void>());
        }
        self.m().store_stub_cache = Ptr::null();
        if !self.define_own_stub_cache.is_null() {
            self.define_own_stub_cache.destroy();
            rt::operator_delete(self.define_own_stub_cache.cast::<rt::c_void>());
        }
        self.m().define_own_stub_cache = Ptr::null();
        if !self.has_stub_cache.is_null() {
            self.has_stub_cache.destroy();
            rt::operator_delete(self.has_stub_cache.cast::<rt::c_void>());
        }
        self.m().has_stub_cache = Ptr::null();
        if !self.materialized_object_store.is_null() {
            self.materialized_object_store.destroy();
            rt::operator_delete(self.materialized_object_store.cast::<rt::c_void>());
        }
        self.m().materialized_object_store = Ptr::null();
        if !self.v8_file_logger.is_null() {
            self.v8_file_logger.delete();
        }
        self.m().v8_file_logger = Ptr::null();
        let p_3 = self.code_tracer();
        if !p_3.is_null() {
            p_3.destroy();
            Malloced::operator_delete(p_3.cast());
        }
        self.set_code_tracer(Ptr::null());
        if !self.compilation_cache.is_null() {
            rt::operator_delete(self.compilation_cache.cast::<rt::c_void>());
        }
        self.m().compilation_cache = Ptr::null();
        if !self.bootstrapper.is_null() {
            rt::operator_delete(self.bootstrapper.cast::<rt::c_void>());
        }
        self.m().bootstrapper = Ptr::null();
        if !self.thread_manager.is_null() {
            self.thread_manager.destroy();
            rt::operator_delete(self.thread_manager.cast::<rt::c_void>());
        }
        self.m().thread_manager = Ptr::null();
        self.bigint_processor.dispose();
        if !self.global_handles.is_null() {
            self.global_handles.destroy();
            rt::operator_delete(self.global_handles.cast::<rt::c_void>());
        }
        self.m().global_handles = Ptr::null();
        if !self.eternal_handles.is_null() {
            self.eternal_handles.destroy();
            rt::operator_delete(self.eternal_handles.cast::<rt::c_void>());
        }
        self.m().eternal_handles = Ptr::null();
        WasmEngine::free_all_orphaned_global_handles(self.wasm_orphaned_handle);
        if !self.string_stream_debug_object_cache.is_null() {
            self.string_stream_debug_object_cache.destroy();
            rt::operator_delete(self.string_stream_debug_object_cache.cast::<rt::c_void>());
        }
        self.m().string_stream_debug_object_cache = Ptr::null();
        if !self.random_number_generator.is_null() {
            rt::operator_delete(self.random_number_generator.cast::<rt::c_void>());
        }
        self.m().random_number_generator = Ptr::null();
        if !self.fuzzer_rng.is_null() {
            rt::operator_delete(self.fuzzer_rng.cast::<rt::c_void>());
        }
        self.m().fuzzer_rng = Ptr::null();
        if !self.debug.is_null() {
            self.debug.destroy();
            rt::operator_delete(self.debug.cast::<rt::c_void>());
        }
        self.m().debug = Ptr::null();
        if !self.cancelable_task_manager.is_null() {
            self.cancelable_task_manager.destroy();
            rt::operator_delete(self.cancelable_task_manager.cast::<rt::c_void>());
        }
        self.m().cancelable_task_manager = Ptr::null();
        if !self.allocator.is_null() {
            self.allocator.delete();
        }
        self.m().allocator = Ptr::null();
        rt::dcheck!(self.builtins_effects_analyzer.is_null());
        // Assert that |default_microtask_queue| is the last MicrotaskQueue instance.
        self.compact_microtask_queues();
        self.default_microtask_queue.assign_ptrrtcvoid(Ptr::null());
        // isolate_group released in caller, to ensure that all member destructors
        // run before potentially unmapping the isolate's VirtualMemoryArea.
        self.set_crash_key_string_callback.destroy();
        self.allocate_crash_key_string_callback.destroy();
        self.stack_pool.destroy();
        self.wasm_stacks.destroy_2();
        self.wasm_shared_canonical_types_mutex.destroy();
        self.code_pages_mutex.destroy();
        self.code_pages_buffer2.destroy();
        self.code_pages_buffer1.destroy();
        self.thread_data_table.destroy();
        self.thread_data_table_mutex.destroy();
        self.tracing_cpu_profiler.destroy::<(), (), (), ()>();
        self.managed_ptr_destructors_mutex.destroy();
        self.main_thread_local_isolate.destroy::<(), (), (), ()>();
        self.console_delegate.destroy();
        self.futex_wait_list_node.destroy();
        self.task_runner.destroy();
        self.array_buffer_allocator_shared.destroy();
        self.shared_heap_object_cache.destroy();
        self.startup_object_cache.destroy();
        self.recorder_context_id_map.destroy();
        self.metrics_recorder.destroy();
        self.maglev_statistics.destroy();
        self.turbo_statistics.destroy();
        self.call_completed_callbacks.destroy();
        self.before_call_entered_callbacks.destroy();
        self.persistent_handles_list.destroy::<(), (), (), ()>();
        self.microtask_queues.destroy_2();
        self.default_microtask_queue.destroy();
        self.api_interrupts_queue.destroy_2::<32, 32>();
        self.lazy_compile_dispatcher.destroy::<(), (), (), ()>();
        rt::destroy_array(self.icu_object_cache.p().cast::<ICUObjectCacheEntry>(), rt::len(self.icu_object_cache.p()));
        self.default_locale.destroy();
        self.active_dynamic_regexp_result_vectors.destroy();
        self.regexp_indices.destroy();
        self.runtime_state.destroy();
        self.traced_handles.destroy();
        self.boilerplate_migration_access.destroy();
        self.map_updater_access.destroy();
        self.shared_function_info_access.destroy();
        self.full_transition_array_access.destroy();
        self.internalized_string_access.destroy();
        self.feedback_vector_access.destroy();
        self.break_access.destroy();
        self.async_counters.destroy();
        self.string_forwarding_table.destroy::<(), (), (), ()>();
        self.string_table.destroy::<(), (), (), ()>();
        self.heap.destroy();
        self.isolate_data.destroy();
    }

    pub unsafe fn initialize_thread_local(&self) {
        self.thread_local_top_mut().initialize(self.p());
        // This method might be called on a thread that's not bound to any Isolate
        // and thus pointer compression schemes might have cage base value unset.
        // So, allow heap access here to let the checks work.
        self.clear_exception();
        self.clear_pending_message();
    }

    pub unsafe fn set_termination_on_external_try_catch(&self) {
        // DCHECK_IMPLIES(v8_flags.strict_termination_checks, is_execution_terminating());
        if self.try_catch_handler().is_null() {
            return;
        }
        self.try_catch_handler().set_can_continue(false);
        self.try_catch_handler().m().exception =
            Ptr::new(ReadOnlyRoots::from_heap(self.heap_mut()).termination_exception().base.base.base.ptr()
                as *mut rt::c_void);
    }

    /// Propagate exception message to the v8::TryCatch.
    /// If there is no external try-catch or message was successfully propagated,
    /// then return true.
    pub unsafe fn propagate_exception_to_external_try_catch(&self, top_handler: ExceptionHandlerType) -> bool {
        let exception = self.exception();
        if matches!(top_handler, ExceptionHandlerType::JavaScriptHandler) {
            return false;
        }
        if matches!(top_handler, ExceptionHandlerType::None) {
            return true;
        }
        rt::dcheck!(matches!(top_handler, ExceptionHandlerType::ExternalTryCatch));
        if !self.is_catchable_by_javascript(exception) {
            self.set_termination_on_external_try_catch();
        } else {
            let handler = self.try_catch_handler();
            rt::dcheck!(
                crate::src::objects::heap_object::is_js_message_object(self.pending_message())
                    || is_the_hole_object(self.pending_message())
            );
            handler.set_can_continue(true);
            handler.m().exception = Ptr::new(exception.ptr() as *mut rt::c_void);
            // Propagate to the external try-catch only if we got an actual message.
            if !self.has_pending_message() {
                return true;
            }
            handler.m().message_obj = Ptr::new(self.pending_message().ptr() as *mut rt::c_void);
        }
        true
    }
}

#[inline]
pub unsafe fn get_target_function_template_info(
    info: Ptr<FunctionCallbackInfo<Value>>,
) -> Tagged<FunctionTemplateInfo> {
    let target = FunctionCallbackArguments::get_target(info);
    if is_function_template_info(target) {
        return cast::<FunctionTemplateInfo, Object, _, _>(target);
    }
    check!(
        is::<Object, _, CastTraitsImpl<JSFunction>, CastTraitsJSFunction, (), _, CastTraitsJSFunction, (), _, _, _, _>(
            target
        ),
        c"Is<JSFunction>(target)"
    );
    let shared_info = cast::<JSFunction, Object, _, Tagged<JSFunction>>(target).shared();
    shared_info.api_func_data()
}

impl Isolate {
    /// Checks if the exception happened in any of the Api callback and call
    /// the |exception_propagation_callback|.
    pub unsafe fn notify_exception_propagation_callback(&self) {
        rt::dcheck!(self.exception_propagation_callback.is_some());
        // Try to figure out whether the exception was thrown directly from an
        // Api callback and if it's the case then call the
        // |exception_propagation_callback| with relevant data.

        let ext_callback_scope = self.external_callback_scope();
        rt::local!(it = StackFrameIterator::construct(self.p()));
        if it.done() && ext_callback_scope.is_null() {
            // The exception was thrown directly by embedder code without crossing
            // "C++ -> JS" or "C++ -> Api callback" boundary.
            return;
        }
        let mut is_direct_api_throw = it.done();
        if !is_direct_api_throw && !ext_callback_scope.is_null() {
            let mut comparable_fp = it.frame().fp();
            if !self.is_on_central_stack_with_addr(comparable_fp) {
                // The topmost frame is on a Wasm secondary stack, whereas
                // |ext_callback_scope| is always on the central stack. Compare against
                // the central-stack SP saved when switching to the secondary stack.
                comparable_fp = self.thread_local_top_mut().central_stack_sp;
                rt::dcheck!(comparable_fp != NULL_ADDRESS);
                rt::dcheck!(self.is_on_central_stack_with_addr(comparable_fp));
            }
            is_direct_api_throw = ext_callback_scope.js_stack_comparable_address() < comparable_fp;
        }
        if is_direct_api_throw {
            // There were no crossings of "C++ -> JS" boundary at all or they happened
            // earlier than the last crossing of the  "C++ -> Api callback" boundary.
            // In this case all the data about Api callback is available in the
            // |ext_callback_scope| object.
            rt::dcheck!(!ext_callback_scope.is_null());
            let kind = ext_callback_scope.exception_context();
            match kind {
                ExceptionContext::Constructor | ExceptionContext::Operation => {
                    rt::dcheck!(!ext_callback_scope.callback_info().is_null());
                    let callback_info = ext_callback_scope.callback_info().cast::<FunctionCallbackInfo<Value>>();
                    let receiver = Utils::open_direct_handle_object(callback_info.this_().deref());
                    let function_template_info = <DirectHandle<FunctionTemplateInfo>>::with_object(
                        get_target_function_template_info(callback_info),
                        self.p(),
                    );
                    self.report_exception_function_callback(receiver, function_template_info, kind);
                    return;
                }
                ExceptionContext::AttributeGet
                | ExceptionContext::AttributeSet
                | ExceptionContext::IndexedQuery
                | ExceptionContext::IndexedGetter
                | ExceptionContext::IndexedDescriptor
                | ExceptionContext::IndexedSetter
                | ExceptionContext::IndexedDefiner
                | ExceptionContext::IndexedDeleter
                | ExceptionContext::NamedQuery
                | ExceptionContext::NamedGetter
                | ExceptionContext::NamedDescriptor
                | ExceptionContext::NamedSetter
                | ExceptionContext::NamedDefiner
                | ExceptionContext::NamedDeleter
                | ExceptionContext::NamedEnumerator => {
                    rt::dcheck!(!ext_callback_scope.callback_info().is_null());
                    let callback_info = ext_callback_scope.callback_info().cast::<PropertyCallbackInfo<Value>>();
                    let holder = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(
                        Utils::open_direct_handle_object(callback_info.holder().deref()),
                    );
                    rt::dcheck!(is_js_receiver(holder.deref_object()));
                    let name: DirectHandle<Name> = if PropertyCallbackArguments::is_named_with_info::<
                        _,
                        { PropertyCallbackInfo::<Value>::FRAME_TYPE_INDEX },
                    >(callback_info)
                    {
                        PropertyCallbackArguments::get_property_name(callback_info)
                    } else {
                        let index = PropertyCallbackArguments::get_property_index(callback_info);
                        // TODO(ishell): consider just querying the cache without updating it.
                        <DirectHandle<Name>>::from_handle_string(self.factory().size_to_string(index as usize, true))
                    };
                    // Currently we call only ApiGetters from JS code.
                    self.report_exception_property_callback(cast::<JSReceiver, Object, _, _>(holder), name, kind);
                    return;
                }
                // DCHECK_WITH_MSG(kind != v8::ExceptionContext::Unknown, "ExternalCallbackScope should not use "
                //     "v8::ExceptionContext::Unknown exception context");
                ExceptionContext::Unknown => return,
            }
        }
        // There were no crossings of "C++ -> Api callback" boundary or they
        // happened before crossing the "C++ -> JS" boundary.
        // In this case all the data about Api callback is available in the
        // topmost "JS -> Api callback" frame (ApiCallbackExitFrame or
        // ApiAccessorExitFrame).
        // DCHECK(!it.done());
        let frame_type = it.frame().type_();
        match frame_type {
            StackFrame::API_CALLBACK_EXIT | StackFrame::API_CONSTRUCT_EXIT => {
                let frame = ApiCallbackExitFrame::cast(it.frame());
                let receiver = <DirectHandle<JSReceiver>>::with_object(
                    cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(frame.receiver()),
                    self.p(),
                );
                let function_template_info = frame.get_function_template_info();
                let callback_kind: ExceptionContext = if frame_type == StackFrame::API_CONSTRUCT_EXIT {
                    ExceptionContext::Constructor
                } else {
                    ExceptionContext::Operation
                };
                self.report_exception_function_callback(receiver, function_template_info, callback_kind);
            }
            StackFrame::API_NAMED_ACCESSOR_EXIT => {
                let frame = ApiNamedAccessorExitFrame::cast(it.frame());
                let holder = DirectHandle::<Object, Handle<Object>>::with_object_object(frame.holder(), self.p());
                let name = <DirectHandle<Name>>::with_object(frame.property_name(), self.p());
                // DCHECK(is_js_receiver(*holder));
                // Currently we call only ApiGetters from JS code.
                self.report_exception_property_callback(
                    cast::<JSReceiver, Object, _, _>(holder),
                    name,
                    ExceptionContext::AttributeGet,
                );
            }
            StackFrame::API_INDEXED_ACCESSOR_EXIT => {
                // These frames are not created yet.
                unreachable!();
            }
            StackFrame::TURBOFAN_JS | StackFrame::WASM_TO_JS => {
                // This must be a fast Api call.
                check!(it.frame().in_fast_c_call(), c"it.frame()->InFastCCall()");
                // TODO(ishell): support fast Api calls.
            }
            StackFrame::EXIT | StackFrame::BUILTIN_EXIT => {
                // This is a regular runtime function or C++ builtin.
            }
            StackFrame::WASM | StackFrame::WASM_EXIT => {
                // No more info.
            }
            _ => {
                // Other types are not expected, so just hard-crash.
                check_ne!(frame_type, frame_type, c"frame_type != frame_type");
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_exception_function_callback(
        &self,
        receiver: DirectHandle<JSReceiver>,
        function: DirectHandle<FunctionTemplateInfo>,
        mut exception_context: ExceptionContext,
    ) {
        rt::dcheck!(matches!(exception_context, ExceptionContext::Constructor | ExceptionContext::Operation));
        rt::dcheck!(self.exception_propagation_callback.is_some());
        // Ignore exceptions that we can't extend.
        if !is_js_receiver(self.exception()) {
            return;
        }
        let exception = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(self.exception()),
            self.p(),
        );
        let maybe_message =
            DirectHandle::<Object, Handle<Object>>::with_object_object(self.pending_message(), self.p());
        let property_name = <DirectHandle<crate::src::objects::string::String>>::from_handle(
            if is_undefined(function.class_name().base) {
                Handle_2::<crate::src::objects::string::String>::from_handle(self.factory().empty_string())
            } else {
                Handle_2::with_object(
                    cast::<
                        crate::src::objects::string::String,
                        Union<crate::src::objects::string::String, Undefined>,
                        _,
                        Tagged<crate::src::objects::string::String>,
                    >(function.class_name()),
                    self.p(),
                )
            },
        );
        let interface_name = <DirectHandle<crate::src::objects::string::String>>::from_handle(
            if is_undefined(function.interface_name().base) {
                Handle_2::<crate::src::objects::string::String>::from_handle(self.factory().empty_string())
            } else {
                Handle_2::with_object(
                    cast::<
                        crate::src::objects::string::String,
                        Union<crate::src::objects::string::String, Undefined>,
                        _,
                        Tagged<crate::src::objects::string::String>,
                    >(function.interface_name()),
                    self.p(),
                )
            },
        );
        if !matches!(exception_context, ExceptionContext::Constructor) {
            exception_context = ExceptionContext::from_raw(function.exception_context());
        }
        {
            let v8_isolate = self.p().cast::<v8_isolate::Isolate>();
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            rt::known(self.exception_propagation_callback)(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::to_local_js_receiver(exception),
                Utils::to_local_string(interface_name),
                Utils::to_local_string(property_name),
                exception_context,
            ));
            try_catch.reset();
        }
        self.re_throw_with_message(
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            maybe_message.deref_object(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_exception_property_callback(
        &self,
        holder: DirectHandle<JSReceiver>,
        name: DirectHandle<Name>,
        exception_context: ExceptionContext,
    ) {
        rt::dcheck!(self.exception_propagation_callback.is_some());
        if !is_js_receiver(self.exception()) {
            return;
        }
        let exception = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, Object, _, Tagged<JSReceiver>>(self.exception()),
            self.p(),
        );
        let maybe_message =
            DirectHandle::<Object, Handle<Object>>::with_object_object(self.pending_message(), self.p());
        let mut property_name = <DirectHandle<crate::src::objects::string::String>>::new();
        IGNORE_STATIC.p().assign(Ptr::to(&mut Name::to_function_name(self.p(), name).to_handle(property_name.p())));
        let interface_name = JSReceiver::get_constructor_name(self.p(), holder);
        {
            let v8_isolate = self.p().cast::<v8_isolate::Isolate>();
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            rt::known(self.exception_propagation_callback)(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::to_local_js_receiver(exception),
                Utils::to_local_string(interface_name),
                Utils::to_local_string(property_name),
                exception_context,
            ));
            try_catch.reset();
        }
        self.re_throw_with_message(
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            maybe_message.deref_object(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_exception_propagation_callback(&self, callback: Option<unsafe fn(ExceptionPropagationMessage)>) {
        self.m().exception_propagation_callback = callback;
    }

    /// Returns false if already initialized.
    pub unsafe fn initialize_counters(&self) -> bool {
        if self.async_counters.to_bool() {
            return false;
        }
        self.async_counters.assign_move(Ptr::to(&mut rt::scoped(make_shared_counters(self.p())).0));
        true
    }

    /// Usually called by Init(), but can be called early e.g. to allow
    /// testing components that require logging but not the whole
    /// isolate.
    ///
    /// Safe to call more than once.
    pub unsafe fn initialize_logging_and_counters(&self) {
        if self.v8_file_logger.is_null() {
            let p = rt::operator_new(size_of::<V8FileLogger>()).cast::<V8FileLogger>();
            p.construct(self.p());
            self.m().v8_file_logger = p;
        }
        self.initialize_counters();
    }
}

pub unsafe fn finalize_builtin_code_objects(isolate: Ptr<Isolate>) {
    rt::dcheck!(!isolate.embedded_blob_code().is_null());
    rt::dcheck!(0 != isolate.embedded_blob_code_size());
    rt::dcheck!(!isolate.embedded_blob_data().is_null());
    rt::dcheck!(0 != isolate.embedded_blob_data_size());
    let d = EmbeddedData::from_blob_with_isolate(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
    let mut builtin = Builtins::kFirst;
    while builtin <= Builtins::kLast {
        let old_code = <DirectHandle<Code>>::from_handle(isolate.builtins().code_handle(builtin));
        // Note that `old_code.instruction_start` might point to `old_code`'s
        // InstructionStream which might be GCed once we replace the old code
        // with the new code.
        let instruction_start = d.instruction_start_of(builtin);
        let new_code = isolate.factory().new_code_object_for_embedded_builtin(old_code, instruction_start);
        // From this point onwards, the old builtin code object is unreachable and
        // will be collected by the next GC.
        isolate.builtins().set_code(builtin, new_code.deref());
        builtins::inc(builtin.p());
    }
}

impl Isolate {
    pub unsafe fn initialize_default_embedded_blob(&self) {
        let mut code = default_embedded_blob_code();
        let mut code_size = default_embedded_blob_code_size();
        let mut data = default_embedded_blob_data();
        let mut data_size = default_embedded_blob_data_size();
        if !sticky_embedded_blob_code().is_null() {
            let _guard = rt::scoped(MutexGuard::new(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p().pointer::<8>()));
            // Check again now that we hold the lock.
            if !sticky_embedded_blob_code().is_null() {
                code = sticky_embedded_blob_code();
                code_size = sticky_embedded_blob_code_size();
                data = sticky_embedded_blob_data();
                data_size = sticky_embedded_blob_data_size();
                *CURRENT_EMBEDDED_BLOB_REFS.p().m() = (*CURRENT_EMBEDDED_BLOB_REFS.p()).wrapping_add(1);
            }
        }
        if code_size == 0 {
            check_eq_4!(0, data_size, c"0 == data_size");
        } else {
            self.set_embedded_blob(code, code_size, data, data_size);
        }
    }

    pub unsafe fn create_and_set_embedded_blob(&self) {
        let _guard = rt::scoped(MutexGuard::new(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p().pointer::<8>()));
        self.prepare_builtin_source_position_map();
        // If a sticky blob has been set, we reuse it.
        if !sticky_embedded_blob_code().is_null() {
            check_eq!(
                self.embedded_blob_code(),
                sticky_embedded_blob_code(),
                c"embedded_blob_code() == StickyEmbeddedBlobCode()"
            );
            check_eq!(
                self.embedded_blob_data(),
                sticky_embedded_blob_data(),
                c"embedded_blob_data() == StickyEmbeddedBlobData()"
            );
            check_eq!(
                Self::current_embedded_blob_code(),
                sticky_embedded_blob_code(),
                c"CurrentEmbeddedBlobCode() == StickyEmbeddedBlobCode()"
            );
            check_eq!(
                Self::current_embedded_blob_data(),
                sticky_embedded_blob_data(),
                c"CurrentEmbeddedBlobData() == StickyEmbeddedBlobData()"
            );
        } else {
            // Create and set a new embedded blob.
            let mut code = Ptr::<u8>::null();
            let mut code_size: u32 = 0;
            let mut data = Ptr::<u8>::null();
            let mut data_size: u32 = 0;
            OffHeapInstructionStream::create_off_heap_off_heap_instruction_stream(
                self.p(),
                code.p(),
                code_size.p(),
                data.p(),
                data_size.p(),
            );
            check_eq!(0, *CURRENT_EMBEDDED_BLOB_REFS.p(), c"0 == current_embedded_blob_refs_");
            let const_code = code;
            let const_data = data;
            self.set_embedded_blob(const_code, code_size, const_data, data_size);
            *CURRENT_EMBEDDED_BLOB_REFS.p().m() = (*CURRENT_EMBEDDED_BLOB_REFS.p()).wrapping_add(1);
            set_sticky_embedded_blob(code, code_size, data, data_size);
        }
        self.maybe_remap_embedded_builtins_into_code_range();
        finalize_builtin_code_objects(self.p());
    }

    pub unsafe fn initialize_is_short_builtin_calls_enabled(&self) {
        if V8_FLAGS.short_builtin_calls.to_value() {
            // Check if the system has more than 4GB of physical memory by comparing the
            // old space size with respective threshold value.
            self.m().is_short_builtin_calls_enabled =
                self.heap.max_old_generation_size() >= SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD;
            // Additionally, enable if there is already a process-wide CodeRange that
            // has re-embedded builtins.
            let code_range = self.isolate_group().get_code_range();
            if !code_range.is_null() && !code_range.embedded_blob_code_copy().is_null() {
                self.m().is_short_builtin_calls_enabled = true;
            }
            // The short builtin calls could still be enabled if allocated code range
            // is close enough to embedded builtins so that the latter could be
            // reached using pc-relative (short) calls/jumps.
            self.m().is_short_builtin_calls_enabled |=
                Self::get_short_builtins_call_region().contains_address_region(*self.heap.code_region());
        }
    }

    pub unsafe fn maybe_remap_embedded_builtins_into_code_range(&self) {
        if !self.is_short_builtin_calls_enabled() || !self.requires_code_range() {
            return;
        }
        if Self::get_short_builtins_call_region().contains_address_region(*self.heap.code_region()) {
            // The embedded builtins are within the pc-relative reach from the code
            // range, so there's no need to remap embedded builtins.
            return;
        }
        check_not_null!(self.embedded_blob_code, c"(embedded_blob_code_) != nullptr");
        let _cmp = cmp_ne_impl_u32(self.embedded_blob_code_size, 0);
        rt::check!(_cmp, v8_fatal, c"embedded_blob_code_size_ != 0");
        rt::dcheck!(!self.heap.code_range.is_null());
        self.m().embedded_blob_code = self.heap.code_range.remap_embedded_builtins(
            self.p(),
            self.embedded_blob_code,
            self.embedded_blob_code_size as usize,
        );
        check_not_null!(self.embedded_blob_code, c"(embedded_blob_code_) != nullptr");
        // The un-embedded code blob is already a part of the registered code range
        // so it's not necessary to register it again.
    }

    pub unsafe fn tear_down_embedded_blob(&self) {
        // Nothing to do in case the blob is embedded into the binary or unset.
        if sticky_embedded_blob_code().is_null() {
            return;
        }
        if !self.is_short_builtin_calls_enabled() {
            check_eq!(
                self.embedded_blob_code(),
                sticky_embedded_blob_code(),
                c"embedded_blob_code() == StickyEmbeddedBlobCode()"
            );
            check_eq!(
                self.embedded_blob_data(),
                sticky_embedded_blob_data(),
                c"embedded_blob_data() == StickyEmbeddedBlobData()"
            );
        }
        check_eq!(
            Self::current_embedded_blob_code(),
            sticky_embedded_blob_code(),
            c"CurrentEmbeddedBlobCode() == StickyEmbeddedBlobCode()"
        );
        check_eq!(
            Self::current_embedded_blob_data(),
            sticky_embedded_blob_data(),
            c"CurrentEmbeddedBlobData() == StickyEmbeddedBlobData()"
        );
        let _guard = rt::scoped(MutexGuard::new(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p().pointer::<8>()));
        *CURRENT_EMBEDDED_BLOB_REFS.p().m() = (*CURRENT_EMBEDDED_BLOB_REFS.p()).wrapping_sub(1);
        if *CURRENT_EMBEDDED_BLOB_REFS.p() == 0 && *ENABLE_EMBEDDED_BLOB_REFCOUNTING.p() {
            // We own the embedded blob and are the last holder. Free it.
            OffHeapInstructionStream::free_off_heap_off_heap_instruction_stream(
                Self::current_embedded_blob_code(),
                self.embedded_blob_code_size(),
                Self::current_embedded_blob_data(),
                self.embedded_blob_data_size(),
            );
            self.clear_embedded_blob();
        }
    }

    pub unsafe fn init_without_snapshot(&self) -> bool { self.init(Ptr::null(), Ptr::null(), Ptr::null(), false) }

    // DCHECK_NOT_NULL(startup_snapshot_data);
    // DCHECK_NOT_NULL(read_only_snapshot_data);
    // DCHECK_NOT_NULL(shared_heap_snapshot_data);
    pub unsafe fn init_with_snapshot(
        &self,
        startup_snapshot_data: Ptr<SnapshotData>,
        read_only_snapshot_data: Ptr<SnapshotData>,
        shared_heap_snapshot_data: Ptr<SnapshotData>,
        can_rehash: bool,
    ) -> bool {
        self.init(startup_snapshot_data, read_only_snapshot_data, shared_heap_snapshot_data, can_rehash)
    }
}

pub unsafe fn to_hex_string(ret: Ptr<string>, address: usize) {
    rt::object!(stream_address = stringstream::construct());
    print_str(stream_address.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"0x".p())
        .shl_2(Some(hex_plain))
        .shl_usize(address)
        .shl_2(Some(dec_plain));
    stream_address.str(ret);
}

impl Isolate {
    pub unsafe fn add_crash_keys_for_isolate_and_heap_pointers(&self) {
        if !V8::has_crash_key_callbacks() {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(CRASH_KEY_MUTEX.p().pointer::<8>()));
        {
            if ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD.begin() {
                *ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY.p().m() =
                    V8::allocate_crash_key(c"v8_isolate_address".p(), CrashKeySize::Size32);
                ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD.end();
            }
            let a = *ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY.p();
            rt::object!(string, t = to_hex_string(self.p().raw() as usize));
            V8::set_crash_key(a, t.to_basic_string_view());
        }
        {
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY.p().m() =
                    V8::allocate_crash_key(c"v8_ro_space_firstpage_address".p(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD.end();
            }
            let a = *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY.p();
            rt::object!(string, t = to_hex_string(self.heap_mut().read_only_space().first_page_address()));
            V8::set_crash_key(a, t.to_basic_string_view());
        }
        {
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2.p().m() =
                    V8::allocate_crash_key(c"v8_old_space_firstpage_address".p(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2_GUARD.end();
            }
            let a = *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2.p();
            rt::object!(string, t = to_hex_string(self.heap_mut().old_space().first_page_address()));
            V8::set_crash_key(a, t.to_basic_string_view());
        }
        if self.heap_mut().code_range_base() != 0 {
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3.p().m() =
                    V8::allocate_crash_key(c"v8_code_range_base_address".p(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3_GUARD.end();
            }
            let a = *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3.p();
            rt::object!(string, t = to_hex_string(self.heap_mut().code_range_base()));
            V8::set_crash_key(a, t.to_basic_string_view());
        }
        if !self.heap_mut().code_space().first_page_mut().is_null() {
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4.p().m() =
                    V8::allocate_crash_key(c"v8_code_space_firstpage_address".p(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4_GUARD.end();
            }
            let a = *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4.p();
            rt::object!(string, t = to_hex_string(self.heap_mut().code_space().first_page_address()));
            V8::set_crash_key(a, t.to_basic_string_view());
        }
        if self.snapshot_available() {
            // TODO(cbruni): Implement strategy to infrequently collect this.
            let v8_snapshot_checksum_calculated: u32 = 0;
            {
                if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5_GUARD.begin() {
                    *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5.p().m() =
                        V8::allocate_crash_key(c"v8_snapshot_checksum_calculated".p(), CrashKeySize::Size32);
                    ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5_GUARD.end();
                }
                let a = *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5.p();
                rt::object!(string, t = to_hex_string(v8_snapshot_checksum_calculated as usize));
                V8::set_crash_key(a, t.to_basic_string_view());
            }
            let v8_snapshot_checksum_expected = Snapshot::get_expected_checksum(self.snapshot_blob());
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6.p().m() =
                    V8::allocate_crash_key(c"v8_snapshot_checksum_expected".p(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6_GUARD.end();
            }
            let a = *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6.p();
            rt::object!(string, t = to_hex_string(v8_snapshot_checksum_expected as usize));
            V8::set_crash_key(a, t.to_basic_string_view());
        }
    }
}

pub static CRASH_KEY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY: rt::Global<Ptr<rt::c_void>> = rt::Global::zeroed();

pub static ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY: rt::Global<Ptr<rt::c_void>> = rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2: rt::Global<Ptr<rt::c_void>> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3: rt::Global<Ptr<rt::c_void>> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4: rt::Global<Ptr<rt::c_void>> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5: rt::Global<Ptr<rt::c_void>> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6: rt::Global<Ptr<rt::c_void>> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Isolate {
    pub unsafe fn initialize_code_ranges(&self) {
        rt::dcheck!(self.get_code_pages().is_null());
        let embedded_range = MemoryRange {
            start: self.embedded_blob_code().cast(),
            length_in_bytes: self.embedded_blob_code_size() as usize,
        };
        self.code_pages_buffer1.push_back_copy(embedded_range);
        self.set_code_pages(self.code_pages_buffer1.p());
    }
}

pub static STACK_ACCESS_COUNT_MAP: rt::Global<Ptr<MapUsizePairString>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntPlatform {
    pub base: Platform,
    pub isolate: Ptr<Isolate>,
    pub allocator: Ptr<Allocator>,
}

rt::derives!(BigIntPlatform, base: Platform);

impl BigIntPlatform {
    #[inline]
    pub unsafe fn destroy(&self) { Platform::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this =
            Self { base: Platform::new(), isolate, allocator: IsolateGroup::current().get_in_sandbox_allocator() };
        this.vptr = Ptr::new(rt::table!(BIGINT_PLATFORM_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    // DCHECK_LT(count, std::numeric_limits<size_t>::max() / sizeof(digit_t));
    pub unsafe fn allocate(&self, count: usize) -> Ptr<usize> {
        self.allocator.allocate_uninitialized_or_crash(count.wrapping_mul(size_of::<usize>())).cast()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(&self, ptr: Ptr<usize>) { self.allocator.free(ptr.cast()); }

    #[inline]
    pub unsafe fn interrupt_requested(&self) -> bool {
        let interrupt_check = StackLimitCheck::new(self.isolate);
        interrupt_check.interrupt_requested(InterruptLevel::AnyEffect)
            && self.isolate.stack_guard().has_termination_request()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntPlatformVtable {
    pub destroy: unsafe fn(*mut BigIntPlatform),
    pub delete: unsafe fn(*mut BigIntPlatform),
    pub allocate: unsafe fn(*mut BigIntPlatform, usize) -> *mut usize,
    pub free: unsafe fn(*mut BigIntPlatform, *mut usize),
    pub interrupt_requested: unsafe fn(*mut BigIntPlatform) -> bool,
}

pub static BIGINT_PLATFORM_VTABLE: rt::Const<(rt::VTable<BigIntPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BigIntPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
        free: |p0, p1| unsafe { (*p0).free(Ptr::new(p1)) },
        interrupt_requested: |p0| unsafe { (*p0).interrupt_requested() },
    },
},));

impl Isolate {
    pub unsafe fn get_ptr_compr_code_cage_for_testing(&self) -> Ptr<VirtualMemoryCage> { self.heap.code_range().cast() }

    pub unsafe fn verify_static_roots(&self) {
        let roots = self.roots_table();
        let mut idx = RootIndex::FIRST_READ_ONLY_ROOT;
        while idx as u16 <= RootIndex::LAST_READ_ONLY_ROOT as u16 {
            check_with_msg!(
                V8HeapCompressionScheme::compress_object(*roots.index_mut(idx)) == crate::static_roots::AddressOf(idx),
                c"Read-only heap layout changed. The first lines of static_roots.rs say how to make it anew."
            );
            inc(idx.p());
        }
        check_with_msg!(!crate::static_roots::AreOutOfDate(), c"mksnapshot has written static_roots.rs. Put it in the place of the source file with that name, and build again.");
        // Check if instance types to map range mappings are still valid.
        //
        // Is##type(map) may be computed by checking if the map pointer lies in a
        // statically known range of addresses, whereas Is##type(instance_type) is the
        // definitive source of truth. If they disagree it means that a particular
        // entry in InstanceTypeChecker::UNIQUE_MAP_RANGE_OF_INSTANCE_TYPE_RANGE_LIST is out
        // of date. This can also happen if an instance type is starting to be used by
        // more maps.
        //
        // If this check fails either re-arrange allocations in the read-only heap
        // such that the static map range is restored (consult static-roots.h for a
        // sorted list of addresses) or remove the offending entry from the list.
        idx = RootIndex::FIRST_ROOT;
        while idx as u16 <= RootIndex::LAST_ROOT as u16 {
            'next: {
                // WasmNull is entirely inaccessible, we cannot loads its instance type.
                if matches!(idx, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = self.roots_table().slot(idx).load_with_cage_base(PtrComprCageBase::from_isolate(self.p()));
                if obj.ptr() == NULL_ADDRESS || !is_map(obj) {
                    break 'next;
                }
                let map = cast::<Map, Object, _, Tagged<Map>>(obj);
                let _cmp = is_symbol_map(map) == is_symbol(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsSymbol(map) == InstanceTypeChecker::IsSymbol(map->instance_type())"
                );
                let _cmp = is_bigint_base_map(map) == is_bigint_base(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBigIntBase(map) == InstanceTypeChecker::IsBigIntBase(map->instance_type())");
                let _cmp = is_heap_number_map_(map) == is_heap_number(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsHeapNumber(map) == InstanceTypeChecker::IsHeapNumber(map->instance_type())");
                let _cmp = is_oddball_map(map) == is_oddball(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsOddball(map) == InstanceTypeChecker::IsOddball(map->instance_type())"
                );
                let _cmp = is_promise_fulfill_reaction_job_task_map(map)
                    == is_promise_fulfill_reaction_job_task(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseFulfillReactionJobTask(map) == InstanceTypeChecker::IsPromiseFulfillReactionJobTask(map->instance_type())");
                let _cmp = is_promise_reject_reaction_job_task_map(map)
                    == is_promise_reject_reaction_job_task(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseRejectReactionJobTask(map) == InstanceTypeChecker::IsPromiseRejectReactionJobTask(map->instance_type())");
                let _cmp = is_async_resume_task_map(map) == instance_type::is_async_resume_task(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAsyncResumeTask(map) == InstanceTypeChecker::IsAsyncResumeTask(map->instance_type())");
                let _cmp = is_callable_task_map(map) == is_callable_task(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCallableTask(map) == InstanceTypeChecker::IsCallableTask(map->instance_type())");
                let _cmp = is_callback_task_map(map) == is_callback_task(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCallbackTask(map) == InstanceTypeChecker::IsCallbackTask(map->instance_type())");
                let _cmp = is_promise_resolve_thenable_job_task_map(map)
                    == instance_type::is_promise_resolve_thenable_job_task(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseResolveThenableJobTask(map) == InstanceTypeChecker::IsPromiseResolveThenableJobTask(map->instance_type())");
                let _cmp = is_load_handler_map(map) == is_load_handler(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsLoadHandler(map) == InstanceTypeChecker::IsLoadHandler(map->instance_type())");
                let _cmp = is_store_handler_map(map) == is_store_handler(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsStoreHandler(map) == InstanceTypeChecker::IsStoreHandler(map->instance_type())");
                let _cmp = is_access_check_info_map(map) == is_access_check_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAccessCheckInfo(map) == InstanceTypeChecker::IsAccessCheckInfo(map->instance_type())");
                let _cmp = is_accessor_pair_map(map) == is_accessor_pair(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAccessorPair(map) == InstanceTypeChecker::IsAccessorPair(map->instance_type())");
                let _cmp = is_aliased_arguments_entry_map(map) == is_aliased_arguments_entry(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAliasedArgumentsEntry(map) == InstanceTypeChecker::IsAliasedArgumentsEntry(map->instance_type())");
                let _cmp =
                    is_array_boilerplate_description_map(map) == is_array_boilerplate_description(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsArrayBoilerplateDescription(map) == InstanceTypeChecker::IsArrayBoilerplateDescription(map->instance_type())");
                let _cmp = is_async_generator_request_map(map) == is_async_generator_request(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAsyncGeneratorRequest(map) == InstanceTypeChecker::IsAsyncGeneratorRequest(map->instance_type())");
                let _cmp = is_break_point_map(map) == is_break_point(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBreakPoint(map) == InstanceTypeChecker::IsBreakPoint(map->instance_type())");
                let _cmp = is_break_point_info_map(map) == is_break_point_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBreakPointInfo(map) == InstanceTypeChecker::IsBreakPointInfo(map->instance_type())");
                let _cmp = is_bytecode_wrapper_map(map) == is_bytecode_wrapper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBytecodeWrapper(map) == InstanceTypeChecker::IsBytecodeWrapper(map->instance_type())");
                let _cmp = is_call_site_info_map(map) == is_call_site_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCallSiteInfo(map) == InstanceTypeChecker::IsCallSiteInfo(map->instance_type())");
                let _cmp = is_class_boilerplate_map(map) == is_class_boilerplate(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsClassBoilerplate(map) == InstanceTypeChecker::IsClassBoilerplate(map->instance_type())");
                let _cmp = is_class_positions_map(map) == is_class_positions(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsClassPositions(map) == InstanceTypeChecker::IsClassPositions(map->instance_type())");
                let _cmp = is_code_wrapper_map(map) == is_code_wrapper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCodeWrapper(map) == InstanceTypeChecker::IsCodeWrapper(map->instance_type())");
                let _cmp = is_debug_script_scope_info_map(map) == is_debug_script_scope_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDebugScriptScopeInfo(map) == InstanceTypeChecker::IsDebugScriptScopeInfo(map->instance_type())");
                let _cmp = is_enum_cache_map(map) == is_enum_cache(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsEnumCache(map) == InstanceTypeChecker::IsEnumCache(map->instance_type())"
                );
                let _cmp = is_error_stack_data_map(map) == instance_type::is_error_stack_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsErrorStackData(map) == InstanceTypeChecker::IsErrorStackData(map->instance_type())");
                let _cmp = is_feedback_cell_map(map) == is_feedback_cell(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFeedbackCell(map) == InstanceTypeChecker::IsFeedbackCell(map->instance_type())");
                let _cmp = is_for_in_enumerator_holder_map(map) == is_for_in_enumerator_holder(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsForInEnumeratorHolder(map) == InstanceTypeChecker::IsForInEnumeratorHolder(map->instance_type())");
                let _cmp =
                    is_function_template_rare_data_map(map) == is_function_template_rare_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFunctionTemplateRareData(map) == InstanceTypeChecker::IsFunctionTemplateRareData(map->instance_type())");
                let _cmp = is_module_request_map(map) == is_module_request(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsModuleRequest(map) == InstanceTypeChecker::IsModuleRequest(map->instance_type())");
                let _cmp = is_promise_capability_map(map) == is_promise_capability(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseCapability(map) == InstanceTypeChecker::IsPromiseCapability(map->instance_type())");
                let _cmp = is_promise_reaction_map(map) == instance_type::is_promise_reaction(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseReaction(map) == InstanceTypeChecker::IsPromiseReaction(map->instance_type())");
                let _cmp = is_property_descriptor_object_map(map) == is_property_descriptor_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPropertyDescriptorObject(map) == InstanceTypeChecker::IsPropertyDescriptorObject(map->instance_type())");
                let _cmp = is_prototype_info_map(map) == is_prototype_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPrototypeInfo(map) == InstanceTypeChecker::IsPrototypeInfo(map->instance_type())");
                let _cmp =
                    is_prototype_shared_closure_info_map(map) == is_prototype_shared_closure_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPrototypeSharedClosureInfo(map) == InstanceTypeChecker::IsPrototypeSharedClosureInfo(map->instance_type())");
                let _cmp = is_regexp_boilerplate_description_map(map)
                    == is_regexp_boilerplate_description(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegExpBoilerplateDescription(map) == InstanceTypeChecker::IsRegExpBoilerplateDescription(map->instance_type())");
                let _cmp = is_regexp_data_wrapper_map(map) == is_regexp_data_wrapper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegExpDataWrapper(map) == InstanceTypeChecker::IsRegExpDataWrapper(map->instance_type())");
                let _cmp = is_script_map(map) == instance_type::is_script(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsScript(map) == InstanceTypeChecker::IsScript(map->instance_type())"
                );
                let _cmp = is_script_or_module_map(map) == is_script_or_module(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsScriptOrModule(map) == InstanceTypeChecker::IsScriptOrModule(map->instance_type())");
                let _cmp =
                    is_source_text_module_info_entry_map(map) == is_source_text_module_info_entry(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSourceTextModuleInfoEntry(map) == InstanceTypeChecker::IsSourceTextModuleInfoEntry(map->instance_type())");
                let _cmp = is_stack_frame_info_map(map) == is_stack_frame_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsStackFrameInfo(map) == InstanceTypeChecker::IsStackFrameInfo(map->instance_type())");
                let _cmp = is_stack_trace_info_map(map) == is_stack_trace_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsStackTraceInfo(map) == InstanceTypeChecker::IsStackTraceInfo(map->instance_type())");
                let _cmp =
                    is_template_object_description_map(map) == is_template_object_description(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTemplateObjectDescription(map) == InstanceTypeChecker::IsTemplateObjectDescription(map->instance_type())");
                let _cmp = is_tuple2_map(map) == is_tuple2(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsTuple2(map) == InstanceTypeChecker::IsTuple2(map->instance_type())"
                );
                let _cmp = is_wasm_exception_tag_map(map) == is_wasm_exception_tag(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmExceptionTag(map) == InstanceTypeChecker::IsWasmExceptionTag(map->instance_type())");
                let _cmp = is_uncompiled_data_with_preparse_data_and_job_map(map)
                    == is_uncompiled_data_with_preparse_data_and_job(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledDataWithPreparseDataAndJob(map) == InstanceTypeChecker::IsUncompiledDataWithPreparseDataAndJob(map->instance_type())");
                let _cmp = is_uncompiled_data_without_preparse_data_with_job_map(map)
                    == is_uncompiled_data_without_preparse_data_with_job(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledDataWithoutPreparseDataWithJob(map) == InstanceTypeChecker::IsUncompiledDataWithoutPreparseDataWithJob(map->instance_type())");
                let _cmp = is_atom_regexp_data_map(map) == is_atom_regexp_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAtomRegExpData(map) == InstanceTypeChecker::IsAtomRegExpData(map->instance_type())");
                let _cmp = is_ir_regexp_data_map(map) == is_ir_regexp_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsIrRegExpData(map) == InstanceTypeChecker::IsIrRegExpData(map->instance_type())");
                let _cmp = is_wasm_capi_function_data_map(map) == is_wasm_capi_function_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmCapiFunctionData(map) == InstanceTypeChecker::IsWasmCapiFunctionData(map->instance_type())");
                let _cmp =
                    is_wasm_exported_function_data_map(map) == is_wasm_exported_function_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmExportedFunctionData(map) == InstanceTypeChecker::IsWasmExportedFunctionData(map->instance_type())");
                let _cmp = is_bytecode_array_map(map) == is_bytecode_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBytecodeArray(map) == InstanceTypeChecker::IsBytecodeArray(map->instance_type())");
                let _cmp = is_code_map(map) == is_code(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsCode(map) == InstanceTypeChecker::IsCode(map->instance_type())"
                );
                let _cmp = is_debug_info_map(map) == is_debug_info(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsDebugInfo(map) == InstanceTypeChecker::IsDebugInfo(map->instance_type())"
                );
                let _cmp = is_interpreter_data_map(map) == is_interpreter_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInterpreterData(map) == InstanceTypeChecker::IsInterpreterData(map->instance_type())");
                let _cmp = is_wasm_dispatch_table_map(map) == is_wasm_dispatch_table(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmDispatchTable(map) == InstanceTypeChecker::IsWasmDispatchTable(map->instance_type())");
                let _cmp = is_wasm_internal_function_map(map) == is_wasm_internal_function(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmInternalFunction(map) == InstanceTypeChecker::IsWasmInternalFunction(map->instance_type())");
                let _cmp = is_wasm_suspender_object_map(map) == is_wasm_suspender_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmSuspenderObject(map) == InstanceTypeChecker::IsWasmSuspenderObject(map->instance_type())");
                let _cmp = is_wasm_trusted_instance_data_map(map) == is_wasm_trusted_instance_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmTrustedInstanceData(map) == InstanceTypeChecker::IsWasmTrustedInstanceData(map->instance_type())");
                let _cmp = is_protected_fixed_array_map(map) == is_protected_fixed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsProtectedFixedArray(map) == InstanceTypeChecker::IsProtectedFixedArray(map->instance_type())");
                let _cmp = is_protected_weak_fixed_array_map(map) == is_protected_weak_fixed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsProtectedWeakFixedArray(map) == InstanceTypeChecker::IsProtectedWeakFixedArray(map->instance_type())");
                let _cmp = is_trusted_byte_array_map(map) == is_trusted_byte_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedByteArray(map) == InstanceTypeChecker::IsTrustedByteArray(map->instance_type())");
                let _cmp = is_trusted_fixed_array_map(map) == is_trusted_fixed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedFixedArray(map) == InstanceTypeChecker::IsTrustedFixedArray(map->instance_type())");
                let _cmp = is_trusted_weak_fixed_array_map(map) == is_trusted_weak_fixed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedWeakFixedArray(map) == InstanceTypeChecker::IsTrustedWeakFixedArray(map->instance_type())");
                let _cmp = is_instruction_stream_map(map) == is_instruction_stream(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInstructionStream(map) == InstanceTypeChecker::IsInstructionStream(map->instance_type())");
                let _cmp =
                    is_shared_function_info_wrapper_map(map) == is_shared_function_info_wrapper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSharedFunctionInfoWrapper(map) == InstanceTypeChecker::IsSharedFunctionInfoWrapper(map->instance_type())");
                let _cmp = is_trusted_foreign_map(map) == is_trusted_foreign(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedForeign(map) == InstanceTypeChecker::IsTrustedForeign(map->instance_type())");
                let _cmp = is_wasm_dispatch_table_for_imports_map(map)
                    == is_wasm_dispatch_table_for_imports(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmDispatchTableForImports(map) == InstanceTypeChecker::IsWasmDispatchTableForImports(map->instance_type())");
                let _cmp = is_wasm_import_data_map(map) == is_wasm_import_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmImportData(map) == InstanceTypeChecker::IsWasmImportData(map->instance_type())");
                let _cmp = is_wasm_custom_map_map_(map) == is_wasm_custom_map(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmCustomMap(map) == InstanceTypeChecker::IsWasmCustomMap(map->instance_type())");
                let _cmp = is_foreign_map(map) == is_foreign(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsForeign(map) == InstanceTypeChecker::IsForeign(map->instance_type())"
                );
                let _cmp = is_ephemeron_hash_table_map(map) == is_ephemeron_hash_table(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsEphemeronHashTable(map) == InstanceTypeChecker::IsEphemeronHashTable(map->instance_type())");
                let _cmp = is_global_dictionary_map(map) == is_global_dictionary(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsGlobalDictionary(map) == InstanceTypeChecker::IsGlobalDictionary(map->instance_type())");
                let _cmp = is_name_dictionary_map(map) == is_name_dictionary(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsNameDictionary(map) == InstanceTypeChecker::IsNameDictionary(map->instance_type())");
                let _cmp = is_name_to_index_hash_table_map(map) == is_name_to_index_hash_table(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsNameToIndexHashTable(map) == InstanceTypeChecker::IsNameToIndexHashTable(map->instance_type())");
                let _cmp = is_number_dictionary_map(map) == is_number_dictionary(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsNumberDictionary(map) == InstanceTypeChecker::IsNumberDictionary(map->instance_type())");
                let _cmp = is_registered_symbol_table_map(map) == is_registered_symbol_table(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegisteredSymbolTable(map) == InstanceTypeChecker::IsRegisteredSymbolTable(map->instance_type())");
                let _cmp = is_simple_name_dictionary_map(map) == is_simple_name_dictionary(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSimpleNameDictionary(map) == InstanceTypeChecker::IsSimpleNameDictionary(map->instance_type())");
                let _cmp = is_simple_number_dictionary_map(map) == is_simple_number_dictionary(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSimpleNumberDictionary(map) == InstanceTypeChecker::IsSimpleNumberDictionary(map->instance_type())");
                let _cmp = is_ordered_hash_map_map(map) == is_ordered_hash_map(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOrderedHashMap(map) == InstanceTypeChecker::IsOrderedHashMap(map->instance_type())");
                let _cmp = is_ordered_hash_set_map(map) == is_ordered_hash_set(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOrderedHashSet(map) == InstanceTypeChecker::IsOrderedHashSet(map->instance_type())");
                let _cmp = is_ordered_name_dictionary_map(map) == is_ordered_name_dictionary(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOrderedNameDictionary(map) == InstanceTypeChecker::IsOrderedNameDictionary(map->instance_type())");
                let _cmp = is_transition_array_map(map) == is_transition_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTransitionArray(map) == InstanceTypeChecker::IsTransitionArray(map->instance_type())");
                let _cmp = is_byte_array_map(map) == is_byte_array(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsByteArray(map) == InstanceTypeChecker::IsByteArray(map->instance_type())"
                );
                let _cmp =
                    is_closure_feedback_cell_array_map(map) == is_closure_feedback_cell_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsClosureFeedbackCellArray(map) == InstanceTypeChecker::IsClosureFeedbackCellArray(map->instance_type())");
                let _cmp = is_fixed_double_array_map(map) == is_fixed_double_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFixedDoubleArray(map) == InstanceTypeChecker::IsFixedDoubleArray(map->instance_type())");
                let _cmp = is_object_boilerplate_description_map(map)
                    == is_object_boilerplate_description(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsObjectBoilerplateDescription(map) == InstanceTypeChecker::IsObjectBoilerplateDescription(map->instance_type())");
                let _cmp = is_regexp_match_info_map(map) == is_regexp_match_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegExpMatchInfo(map) == InstanceTypeChecker::IsRegExpMatchInfo(map->instance_type())");
                let _cmp = is_sloppy_arguments_elements_map(map) == is_sloppy_arguments_elements(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSloppyArgumentsElements(map) == InstanceTypeChecker::IsSloppyArgumentsElements(map->instance_type())");
                let _cmp =
                    is_weak_homomorphic_fixed_array_map(map) == is_weak_homomorphic_fixed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWeakHomomorphicFixedArray(map) == InstanceTypeChecker::IsWeakHomomorphicFixedArray(map->instance_type())");
                let _cmp = is_await_context_map(map) == is_await_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAwaitContext(map) == InstanceTypeChecker::IsAwaitContext(map->instance_type())");
                let _cmp = is_block_context_map(map) == is_block_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBlockContext(map) == InstanceTypeChecker::IsBlockContext(map->instance_type())");
                let _cmp = is_catch_context_map(map) == is_catch_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCatchContext(map) == InstanceTypeChecker::IsCatchContext(map->instance_type())");
                let _cmp = is_debug_evaluate_context_map(map) == is_debug_evaluate_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDebugEvaluateContext(map) == InstanceTypeChecker::IsDebugEvaluateContext(map->instance_type())");
                let _cmp = is_eval_context_map(map) == is_eval_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsEvalContext(map) == InstanceTypeChecker::IsEvalContext(map->instance_type())");
                let _cmp = is_function_context_map(map) == is_function_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFunctionContext(map) == InstanceTypeChecker::IsFunctionContext(map->instance_type())");
                let _cmp = is_module_context_map(map) == is_module_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsModuleContext(map) == InstanceTypeChecker::IsModuleContext(map->instance_type())");
                let _cmp = is_native_context_map(map) == is_native_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsNativeContext(map) == InstanceTypeChecker::IsNativeContext(map->instance_type())");
                let _cmp = is_script_context_map(map) == is_script_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsScriptContext(map) == InstanceTypeChecker::IsScriptContext(map->instance_type())");
                let _cmp = is_with_context_map(map) == is_with_context(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWithContext(map) == InstanceTypeChecker::IsWithContext(map->instance_type())");
                let _cmp =
                    is_turboshaft_float64_range_type_map(map) == is_turboshaft_float64_range_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftFloat64RangeType(map) == InstanceTypeChecker::IsTurboshaftFloat64RangeType(map->instance_type())");
                let _cmp =
                    is_turboshaft_float64_set_type_map(map) == is_turboshaft_float64_set_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftFloat64SetType(map) == InstanceTypeChecker::IsTurboshaftFloat64SetType(map->instance_type())");
                let _cmp =
                    is_turboshaft_word32_range_type_map(map) == is_turboshaft_word32_range_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord32RangeType(map) == InstanceTypeChecker::IsTurboshaftWord32RangeType(map->instance_type())");
                let _cmp = is_turboshaft_word32_set_type_map(map) == is_turboshaft_word32_set_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord32SetType(map) == InstanceTypeChecker::IsTurboshaftWord32SetType(map->instance_type())");
                let _cmp =
                    is_turboshaft_word64_range_type_map(map) == is_turboshaft_word64_range_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord64RangeType(map) == InstanceTypeChecker::IsTurboshaftWord64RangeType(map->instance_type())");
                let _cmp = is_turboshaft_word64_set_type_map(map) == is_turboshaft_word64_set_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord64SetType(map) == InstanceTypeChecker::IsTurboshaftWord64SetType(map->instance_type())");
                let _cmp = is_turbofan_bitset_type_map(map) == is_turbofan_bitset_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanBitsetType(map) == InstanceTypeChecker::IsTurbofanBitsetType(map->instance_type())");
                let _cmp =
                    is_turbofan_heap_constant_type_map(map) == is_turbofan_heap_constant_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanHeapConstantType(map) == InstanceTypeChecker::IsTurbofanHeapConstantType(map->instance_type())");
                let _cmp = is_turbofan_other_number_constant_type_map(map)
                    == is_turbofan_other_number_constant_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanOtherNumberConstantType(map) == InstanceTypeChecker::IsTurbofanOtherNumberConstantType(map->instance_type())");
                let _cmp = is_turbofan_range_type_map(map) == is_turbofan_range_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanRangeType(map) == InstanceTypeChecker::IsTurbofanRangeType(map->instance_type())");
                let _cmp = is_turbofan_union_type_map(map) == is_turbofan_union_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanUnionType(map) == InstanceTypeChecker::IsTurbofanUnionType(map->instance_type())");
                let _cmp = is_small_ordered_hash_map_map(map) == is_small_ordered_hash_map(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSmallOrderedHashMap(map) == InstanceTypeChecker::IsSmallOrderedHashMap(map->instance_type())");
                let _cmp = is_small_ordered_hash_set_map(map) == is_small_ordered_hash_set(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSmallOrderedHashSet(map) == InstanceTypeChecker::IsSmallOrderedHashSet(map->instance_type())");
                let _cmp =
                    is_small_ordered_name_dictionary_map(map) == is_small_ordered_name_dictionary(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSmallOrderedNameDictionary(map) == InstanceTypeChecker::IsSmallOrderedNameDictionary(map->instance_type())");
                let _cmp =
                    is_function_template_info_map(map) == instance_type::is_function_template_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFunctionTemplateInfo(map) == InstanceTypeChecker::IsFunctionTemplateInfo(map->instance_type())");
                let _cmp = is_object_template_info_map(map) == is_object_template_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsObjectTemplateInfo(map) == InstanceTypeChecker::IsObjectTemplateInfo(map->instance_type())");
                let _cmp = is_dictionary_template_info_map(map) == is_dictionary_template_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDictionaryTemplateInfo(map) == InstanceTypeChecker::IsDictionaryTemplateInfo(map->instance_type())");
                let _cmp = is_source_text_module_map(map) == is_source_text_module(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSourceTextModule(map) == InstanceTypeChecker::IsSourceTextModule(map->instance_type())");
                let _cmp = is_synthetic_module_map(map) == is_synthetic_module(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSyntheticModule(map) == InstanceTypeChecker::IsSyntheticModule(map->instance_type())");
                let _cmp = is_accessor_info_map(map) == is_accessor_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAccessorInfo(map) == InstanceTypeChecker::IsAccessorInfo(map->instance_type())");
                let _cmp = is_allocation_site_map(map) == is_allocation_site(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAllocationSite(map) == InstanceTypeChecker::IsAllocationSite(map->instance_type())");
                let _cmp = is_array_list_map(map) == is_array_list(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsArrayList(map) == InstanceTypeChecker::IsArrayList(map->instance_type())"
                );
                let _cmp = is_cell_map(map) == is_cell(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsCell(map) == InstanceTypeChecker::IsCell(map->instance_type())"
                );
                let _cmp = is_context_cell_map(map) == is_context_cell(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsContextCell(map) == InstanceTypeChecker::IsContextCell(map->instance_type())");
                let _cmp = is_coverage_info_map(map) == is_coverage_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCoverageInfo(map) == InstanceTypeChecker::IsCoverageInfo(map->instance_type())");
                let _cmp = is_cpp_gc_managed_base_map(map) == is_cpp_gc_managed_base(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCppGCManagedBase(map) == InstanceTypeChecker::IsCppGCManagedBase(map->instance_type())");
                let _cmp = is_cpp_heap_external_object_map(map) == is_cpp_heap_external_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCppHeapExternalObject(map) == InstanceTypeChecker::IsCppHeapExternalObject(map->instance_type())");
                let _cmp = is_descriptor_array_map(map) == is_descriptor_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDescriptorArray(map) == InstanceTypeChecker::IsDescriptorArray(map->instance_type())");
                let _cmp = is_double_string_cache_map(map) == is_double_string_cache(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDoubleStringCache(map) == InstanceTypeChecker::IsDoubleStringCache(map->instance_type())");
                let _cmp = is_embedder_data_array_map(map) == is_embedder_data_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsEmbedderDataArray(map) == InstanceTypeChecker::IsEmbedderDataArray(map->instance_type())");
                let _cmp = is_feedback_metadata_map(map) == is_feedback_metadata(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFeedbackMetadata(map) == InstanceTypeChecker::IsFeedbackMetadata(map->instance_type())");
                let _cmp = is_feedback_vector_map(map) == is_feedback_vector(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFeedbackVector(map) == InstanceTypeChecker::IsFeedbackVector(map->instance_type())");
                let _cmp = is_filler_map(map) == is_filler(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsFiller(map) == InstanceTypeChecker::IsFiller(map->instance_type())"
                );
                let _cmp = is_free_space_map(map) == is_free_space(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsFreeSpace(map) == InstanceTypeChecker::IsFreeSpace(map->instance_type())"
                );
                let _cmp = is_hash_seed_wrapper_map(map) == is_hash_seed_wrapper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsHashSeedWrapper(map) == InstanceTypeChecker::IsHashSeedWrapper(map->instance_type())");
                let _cmp = is_hole_map(map) == is_hole(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsHole(map) == InstanceTypeChecker::IsHole(map->instance_type())"
                );
                let _cmp = is_interceptor_info_map(map) == is_interceptor_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInterceptorInfo(map) == InstanceTypeChecker::IsInterceptorInfo(map->instance_type())");
                let _cmp = is_mega_dom_handler_map(map) == is_mega_dom_handler(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsMegaDomHandler(map) == InstanceTypeChecker::IsMegaDomHandler(map->instance_type())");
                let _cmp = is_on_heap_basic_block_profiler_data_map(map)
                    == is_on_heap_basic_block_profiler_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOnHeapBasicBlockProfilerData(map) == InstanceTypeChecker::IsOnHeapBasicBlockProfilerData(map->instance_type())");
                let _cmp = is_preparse_data_map(map) == is_preparse_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPreparseData(map) == InstanceTypeChecker::IsPreparseData(map->instance_type())");
                let _cmp = is_property_array_map(map) == is_property_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPropertyArray(map) == InstanceTypeChecker::IsPropertyArray(map->instance_type())");
                let _cmp = is_property_cell_map(map) == is_property_cell(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPropertyCell(map) == InstanceTypeChecker::IsPropertyCell(map->instance_type())");
                let _cmp = is_scope_info_map(map) == is_scope_info(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsScopeInfo(map) == InstanceTypeChecker::IsScopeInfo(map->instance_type())"
                );
                let _cmp = is_script_context_table_map(map) == is_script_context_table(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsScriptContextTable(map) == InstanceTypeChecker::IsScriptContextTable(map->instance_type())");
                let _cmp =
                    is_shared_function_info_map(map) == instance_type::is_shared_function_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSharedFunctionInfo(map) == InstanceTypeChecker::IsSharedFunctionInfo(map->instance_type())");
                let _cmp = is_sort_state_map(map) == is_sort_state(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsSortState(map) == InstanceTypeChecker::IsSortState(map->instance_type())"
                );
                let _cmp = is_swiss_name_dictionary_map(map) == is_swiss_name_dictionary(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSwissNameDictionary(map) == InstanceTypeChecker::IsSwissNameDictionary(map->instance_type())");
                let _cmp = is_uninitialized_heap_number_map(map) == is_uninitialized_heap_number(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUninitializedHeapNumber(map) == InstanceTypeChecker::IsUninitializedHeapNumber(map->instance_type())");
                let _cmp = is_wasm_continuation_object_map(map) == is_wasm_continuation_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmContinuationObject(map) == InstanceTypeChecker::IsWasmContinuationObject(map->instance_type())");
                let _cmp = is_wasm_fast_api_call_data_map(map) == is_wasm_fast_api_call_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmFastApiCallData(map) == InstanceTypeChecker::IsWasmFastApiCallData(map->instance_type())");
                let _cmp = is_wasm_func_ref_map(map) == is_wasm_func_ref(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmFuncRef(map) == InstanceTypeChecker::IsWasmFuncRef(map->instance_type())");
                let _cmp = is_wasm_resume_data_map(map) == is_wasm_resume_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmResumeData(map) == InstanceTypeChecker::IsWasmResumeData(map->instance_type())");
                let _cmp = is_wasm_stack_object_map(map) == is_wasm_stack_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmStackObject(map) == InstanceTypeChecker::IsWasmStackObject(map->instance_type())");
                let _cmp = is_wasm_string_view_iter_map(map) == is_wasm_string_view_iter(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmStringViewIter(map) == InstanceTypeChecker::IsWasmStringViewIter(map->instance_type())");
                let _cmp = is_wasm_type_info_map(map) == is_wasm_type_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmTypeInfo(map) == InstanceTypeChecker::IsWasmTypeInfo(map->instance_type())");
                let _cmp = is_weak_array_list_map(map) == is_weak_array_list(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWeakArrayList(map) == InstanceTypeChecker::IsWeakArrayList(map->instance_type())");
                let _cmp = is_weak_cell_map(map) == is_weak_cell(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsWeakCell(map) == InstanceTypeChecker::IsWeakCell(map->instance_type())"
                );
                let _cmp = is_wasm_array_map(map) == is_wasm_array(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsWasmArray(map) == InstanceTypeChecker::IsWasmArray(map->instance_type())"
                );
                let _cmp = is_wasm_struct_map(map) == is_wasm_struct(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmStruct(map) == InstanceTypeChecker::IsWasmStruct(map->instance_type())");
                let _cmp = is_js_proxy_map_(map) == is_js_proxy(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSProxy(map) == InstanceTypeChecker::IsJSProxy(map->instance_type())"
                );
                let _cmp =
                    is_js_deferred_module_namespace_map(map) == is_js_deferred_module_namespace(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDeferredModuleNamespace(map) == InstanceTypeChecker::IsJSDeferredModuleNamespace(map->instance_type())");
                let _cmp = is_js_global_object_map_(map) == is_js_global_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSGlobalObject(map) == InstanceTypeChecker::IsJSGlobalObject(map->instance_type())");
                let _cmp = is_js_global_proxy_map_(map) == is_js_global_proxy(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSGlobalProxy(map) == InstanceTypeChecker::IsJSGlobalProxy(map->instance_type())");
                let _cmp = is_js_special_api_object_map(map) == is_js_special_api_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSpecialApiObject(map) == InstanceTypeChecker::IsJSSpecialApiObject(map->instance_type())");
                let _cmp = is_js_primitive_wrapper_map(map) == is_js_primitive_wrapper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSPrimitiveWrapper(map) == InstanceTypeChecker::IsJSPrimitiveWrapper(map->instance_type())");
                let _cmp = is_js_last_dummy_api_object_map(map) == is_js_last_dummy_api_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSLastDummyApiObject(map) == InstanceTypeChecker::IsJSLastDummyApiObject(map->instance_type())");
                let _cmp = is_js_data_view_map(map) == is_js_data_view(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDataView(map) == InstanceTypeChecker::IsJSDataView(map->instance_type())");
                let _cmp = is_js_rab_gsab_data_view_map(map) == is_js_rab_gsab_data_view(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRabGsabDataView(map) == InstanceTypeChecker::IsJSRabGsabDataView(map->instance_type())");
                let _cmp = is_js_detached_typed_array_map(map) == is_js_detached_typed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDetachedTypedArray(map) == InstanceTypeChecker::IsJSDetachedTypedArray(map->instance_type())");
                let _cmp = is_js_array_buffer_map(map) == is_js_array_buffer(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayBuffer(map) == InstanceTypeChecker::IsJSArrayBuffer(map->instance_type())");
                let _cmp =
                    is_js_function_without_prototype_map_(map) == is_js_function_without_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFunctionWithoutPrototype(map) == InstanceTypeChecker::IsJSFunctionWithoutPrototype(map->instance_type())");
                let _cmp = is_bigint64_typed_array_constructor_map(map)
                    == is_bigint64_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBigint64TypedArrayConstructor(map) == InstanceTypeChecker::IsBigint64TypedArrayConstructor(map->instance_type())");
                let _cmp = is_biguint64_typed_array_constructor_map(map)
                    == is_biguint64_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBiguint64TypedArrayConstructor(map) == InstanceTypeChecker::IsBiguint64TypedArrayConstructor(map->instance_type())");
                let _cmp = is_float16_typed_array_constructor_map(map)
                    == is_float16_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFloat16TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat16TypedArrayConstructor(map->instance_type())");
                let _cmp = is_float32_typed_array_constructor_map(map)
                    == is_float32_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFloat32TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat32TypedArrayConstructor(map->instance_type())");
                let _cmp = is_float64_typed_array_constructor_map(map)
                    == is_float64_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFloat64TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat64TypedArrayConstructor(map->instance_type())");
                let _cmp =
                    is_int16_typed_array_constructor_map(map) == is_int16_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInt16TypedArrayConstructor(map) == InstanceTypeChecker::IsInt16TypedArrayConstructor(map->instance_type())");
                let _cmp =
                    is_int32_typed_array_constructor_map(map) == is_int32_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInt32TypedArrayConstructor(map) == InstanceTypeChecker::IsInt32TypedArrayConstructor(map->instance_type())");
                let _cmp =
                    is_int8_typed_array_constructor_map(map) == is_int8_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInt8TypedArrayConstructor(map) == InstanceTypeChecker::IsInt8TypedArrayConstructor(map->instance_type())");
                let _cmp = is_uint16_typed_array_constructor_map(map)
                    == is_uint16_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUint16TypedArrayConstructor(map) == InstanceTypeChecker::IsUint16TypedArrayConstructor(map->instance_type())");
                let _cmp = is_uint32_typed_array_constructor_map(map)
                    == is_uint32_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUint32TypedArrayConstructor(map) == InstanceTypeChecker::IsUint32TypedArrayConstructor(map->instance_type())");
                let _cmp = is_uint8_clamped_typed_array_constructor_map(map)
                    == is_uint8_clamped_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUint8ClampedTypedArrayConstructor(map) == InstanceTypeChecker::IsUint8ClampedTypedArrayConstructor(map->instance_type())");
                let _cmp =
                    is_uint8_typed_array_constructor_map(map) == is_uint8_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUint8TypedArrayConstructor(map) == InstanceTypeChecker::IsUint8TypedArrayConstructor(map->instance_type())");
                let _cmp = is_js_array_constructor_map(map) == is_js_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayConstructor(map) == InstanceTypeChecker::IsJSArrayConstructor(map->instance_type())");
                let _cmp = is_js_promise_constructor_map(map) == is_js_promise_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSPromiseConstructor(map) == InstanceTypeChecker::IsJSPromiseConstructor(map->instance_type())");
                let _cmp = is_js_regexp_constructor_map(map) == is_js_regexp_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRegExpConstructor(map) == InstanceTypeChecker::IsJSRegExpConstructor(map->instance_type())");
                let _cmp = is_js_class_constructor_map(map) == is_js_class_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSClassConstructor(map) == InstanceTypeChecker::IsJSClassConstructor(map->instance_type())");
                let _cmp = is_js_bound_function_map(map) == is_js_bound_function(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSBoundFunction(map) == InstanceTypeChecker::IsJSBoundFunction(map->instance_type())");
                let _cmp = is_js_wrapped_function_map(map) == is_js_wrapped_function(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSWrappedFunction(map) == InstanceTypeChecker::IsJSWrappedFunction(map->instance_type())");
                let _cmp =
                    is_js_array_iterator_prototype_map(map) == is_js_array_iterator_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayIteratorPrototype(map) == InstanceTypeChecker::IsJSArrayIteratorPrototype(map->instance_type())");
                let _cmp = is_js_iterator_prototype_map(map) == is_js_iterator_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorPrototype(map) == InstanceTypeChecker::IsJSIteratorPrototype(map->instance_type())");
                let _cmp = is_js_map_iterator_prototype_map(map) == is_js_map_iterator_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapIteratorPrototype(map) == InstanceTypeChecker::IsJSMapIteratorPrototype(map->instance_type())");
                let _cmp = is_js_object_prototype_map(map) == is_js_object_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSObjectPrototype(map) == InstanceTypeChecker::IsJSObjectPrototype(map->instance_type())");
                let _cmp = is_js_promise_prototype_map(map) == is_js_promise_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSPromisePrototype(map) == InstanceTypeChecker::IsJSPromisePrototype(map->instance_type())");
                let _cmp = is_js_regexp_prototype_map(map) == is_js_regexp_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRegExpPrototype(map) == InstanceTypeChecker::IsJSRegExpPrototype(map->instance_type())");
                let _cmp = is_js_set_iterator_prototype_map(map) == is_js_set_iterator_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetIteratorPrototype(map) == InstanceTypeChecker::IsJSSetIteratorPrototype(map->instance_type())");
                let _cmp = is_js_set_prototype_map(map) == is_js_set_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetPrototype(map) == InstanceTypeChecker::IsJSSetPrototype(map->instance_type())");
                let _cmp =
                    is_js_string_iterator_prototype_map(map) == is_js_string_iterator_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSStringIteratorPrototype(map) == InstanceTypeChecker::IsJSStringIteratorPrototype(map->instance_type())");
                let _cmp = is_js_typed_array_prototype_map(map) == is_js_typed_array_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTypedArrayPrototype(map) == InstanceTypeChecker::IsJSTypedArrayPrototype(map->instance_type())");
                let _cmp = is_js_iterator_concat_helper_map(map) == is_js_iterator_concat_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorConcatHelper(map) == InstanceTypeChecker::IsJSIteratorConcatHelper(map->instance_type())");
                let _cmp = is_js_iterator_drop_helper_map(map) == is_js_iterator_drop_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorDropHelper(map) == InstanceTypeChecker::IsJSIteratorDropHelper(map->instance_type())");
                let _cmp = is_js_iterator_filter_helper_map(map) == is_js_iterator_filter_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorFilterHelper(map) == InstanceTypeChecker::IsJSIteratorFilterHelper(map->instance_type())");
                let _cmp =
                    is_js_iterator_flat_map_helper_map(map) == is_js_iterator_flat_map_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorFlatMapHelper(map) == InstanceTypeChecker::IsJSIteratorFlatMapHelper(map->instance_type())");
                let _cmp = is_js_iterator_map_helper_map(map) == is_js_iterator_map_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorMapHelper(map) == InstanceTypeChecker::IsJSIteratorMapHelper(map->instance_type())");
                let _cmp = is_js_iterator_take_helper_map(map) == is_js_iterator_take_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorTakeHelper(map) == InstanceTypeChecker::IsJSIteratorTakeHelper(map->instance_type())");
                let _cmp =
                    is_js_iterator_zip_keyed_helper_map(map) == is_js_iterator_zip_keyed_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorZipKeyedHelper(map) == InstanceTypeChecker::IsJSIteratorZipKeyedHelper(map->instance_type())");
                let _cmp = is_js_map_key_iterator_map(map) == is_js_map_key_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapKeyIterator(map) == InstanceTypeChecker::IsJSMapKeyIterator(map->instance_type())");
                let _cmp = is_js_map_key_value_iterator_map(map) == is_js_map_key_value_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapKeyValueIterator(map) == InstanceTypeChecker::IsJSMapKeyValueIterator(map->instance_type())");
                let _cmp = is_js_map_value_iterator_map(map) == is_js_map_value_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapValueIterator(map) == InstanceTypeChecker::IsJSMapValueIterator(map->instance_type())");
                let _cmp = is_js_set_key_value_iterator_map(map) == is_js_set_key_value_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetKeyValueIterator(map) == InstanceTypeChecker::IsJSSetKeyValueIterator(map->instance_type())");
                let _cmp = is_js_set_value_iterator_map(map) == is_js_set_value_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetValueIterator(map) == InstanceTypeChecker::IsJSSetValueIterator(map->instance_type())");
                let _cmp = is_js_async_disposable_stack_map(map) == is_js_async_disposable_stack(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAsyncDisposableStack(map) == InstanceTypeChecker::IsJSAsyncDisposableStack(map->instance_type())");
                let _cmp = is_js_sync_disposable_stack_map(map) == is_js_sync_disposable_stack(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSyncDisposableStack(map) == InstanceTypeChecker::IsJSSyncDisposableStack(map->instance_type())");
                let _cmp = is_js_async_function_object_map(map)
                    == instance_type::is_js_async_function_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAsyncFunctionObject(map) == InstanceTypeChecker::IsJSAsyncFunctionObject(map->instance_type())");
                let _cmp = is_js_async_generator_object_map(map) == is_js_async_generator_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAsyncGeneratorObject(map) == InstanceTypeChecker::IsJSAsyncGeneratorObject(map->instance_type())");
                let _cmp = is_js_map_map(map) == is_js_map(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSMap(map) == InstanceTypeChecker::IsJSMap(map->instance_type())"
                );
                let _cmp = is_js_set_map(map) == is_js_set(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSSet(map) == InstanceTypeChecker::IsJSSet(map->instance_type())"
                );
                let _cmp = is_js_promise_map(map) == instance_type::is_js_promise(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSPromise(map) == InstanceTypeChecker::IsJSPromise(map->instance_type())"
                );
                let _cmp = is_js_weak_map_map(map) == is_js_weak_map(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSWeakMap(map) == InstanceTypeChecker::IsJSWeakMap(map->instance_type())"
                );
                let _cmp = is_js_weak_set_map(map) == is_js_weak_set(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSWeakSet(map) == InstanceTypeChecker::IsJSWeakSet(map->instance_type())"
                );
                let _cmp = is_js_arguments_object_map_(map) == is_js_arguments_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArgumentsObject(map) == InstanceTypeChecker::IsJSArgumentsObject(map->instance_type())");
                let _cmp = is_js_array_map_(map) == is_js_array(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSArray(map) == InstanceTypeChecker::IsJSArray(map->instance_type())"
                );
                let _cmp = is_js_array_iterator_map(map) == is_js_array_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayIterator(map) == InstanceTypeChecker::IsJSArrayIterator(map->instance_type())");
                let _cmp =
                    is_js_async_from_sync_iterator_map(map) == is_js_async_from_sync_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAsyncFromSyncIterator(map) == InstanceTypeChecker::IsJSAsyncFromSyncIterator(map->instance_type())");
                let _cmp = is_js_collator_map(map) == is_js_collator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSCollator(map) == InstanceTypeChecker::IsJSCollator(map->instance_type())");
                let _cmp =
                    is_js_context_extension_object_map(map) == is_js_context_extension_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSContextExtensionObject(map) == InstanceTypeChecker::IsJSContextExtensionObject(map->instance_type())");
                let _cmp = is_js_date_map(map) == is_js_date(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSDate(map) == InstanceTypeChecker::IsJSDate(map->instance_type())"
                );
                let _cmp = is_js_date_time_format_map(map) == is_js_date_time_format(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDateTimeFormat(map) == InstanceTypeChecker::IsJSDateTimeFormat(map->instance_type())");
                let _cmp = is_js_display_names_map(map) == is_js_display_names(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDisplayNames(map) == InstanceTypeChecker::IsJSDisplayNames(map->instance_type())");
                let _cmp = is_js_duration_format_map(map) == is_js_duration_format(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDurationFormat(map) == InstanceTypeChecker::IsJSDurationFormat(map->instance_type())");
                let _cmp = is_js_error_map_(map) == instance_type::is_js_error(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSError(map) == InstanceTypeChecker::IsJSError(map->instance_type())"
                );
                let _cmp = is_js_external_object_map(map) == is_js_external_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSExternalObject(map) == InstanceTypeChecker::IsJSExternalObject(map->instance_type())");
                let _cmp = is_js_finalization_registry_map(map) == is_js_finalization_registry(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFinalizationRegistry(map) == InstanceTypeChecker::IsJSFinalizationRegistry(map->instance_type())");
                let _cmp = is_js_list_format_map(map) == is_js_list_format(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSListFormat(map) == InstanceTypeChecker::IsJSListFormat(map->instance_type())");
                let _cmp = is_js_locale_map(map) == is_js_locale(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSLocale(map) == InstanceTypeChecker::IsJSLocale(map->instance_type())"
                );
                let _cmp = is_js_message_object_map(map) == is_js_message_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMessageObject(map) == InstanceTypeChecker::IsJSMessageObject(map->instance_type())");
                let _cmp = is_js_number_format_map(map) == is_js_number_format(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSNumberFormat(map) == InstanceTypeChecker::IsJSNumberFormat(map->instance_type())");
                let _cmp = is_js_plural_rules_map(map) == is_js_plural_rules(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSPluralRules(map) == InstanceTypeChecker::IsJSPluralRules(map->instance_type())");
                let _cmp = is_js_raw_json_map(map) == is_js_raw_json(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSRawJson(map) == InstanceTypeChecker::IsJSRawJson(map->instance_type())"
                );
                let _cmp = is_js_regexp_map(map) == is_js_regexp(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSRegExp(map) == InstanceTypeChecker::IsJSRegExp(map->instance_type())"
                );
                let _cmp = is_js_regexp_string_iterator_map(map) == is_js_regexp_string_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRegExpStringIterator(map) == InstanceTypeChecker::IsJSRegExpStringIterator(map->instance_type())");
                let _cmp = is_js_relative_time_format_map(map) == is_js_relative_time_format(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRelativeTimeFormat(map) == InstanceTypeChecker::IsJSRelativeTimeFormat(map->instance_type())");
                let _cmp = is_js_segment_iterator_map(map) == is_js_segment_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSegmentIterator(map) == InstanceTypeChecker::IsJSSegmentIterator(map->instance_type())");
                let _cmp = is_js_segmenter_map(map) == is_js_segmenter(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSegmenter(map) == InstanceTypeChecker::IsJSSegmenter(map->instance_type())");
                let _cmp = is_js_segments_map(map) == is_js_segments(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSegments(map) == InstanceTypeChecker::IsJSSegments(map->instance_type())");
                let _cmp = is_js_shadow_realm_map(map) == is_js_shadow_realm(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSShadowRealm(map) == InstanceTypeChecker::IsJSShadowRealm(map->instance_type())");
                let _cmp = is_js_string_iterator_map(map) == is_js_string_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSStringIterator(map) == InstanceTypeChecker::IsJSStringIterator(map->instance_type())");
                let _cmp = is_js_temporal_duration_map(map) == is_js_temporal_duration(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalDuration(map) == InstanceTypeChecker::IsJSTemporalDuration(map->instance_type())");
                let _cmp = is_js_temporal_instant_map(map) == is_js_temporal_instant(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalInstant(map) == InstanceTypeChecker::IsJSTemporalInstant(map->instance_type())");
                let _cmp = is_js_temporal_plain_date_map(map) == is_js_temporal_plain_date(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainDate(map) == InstanceTypeChecker::IsJSTemporalPlainDate(map->instance_type())");
                let _cmp =
                    is_js_temporal_plain_date_time_map(map) == is_js_temporal_plain_date_time(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainDateTime(map) == InstanceTypeChecker::IsJSTemporalPlainDateTime(map->instance_type())");
                let _cmp =
                    is_js_temporal_plain_month_day_map(map) == is_js_temporal_plain_month_day(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainMonthDay(map) == InstanceTypeChecker::IsJSTemporalPlainMonthDay(map->instance_type())");
                let _cmp = is_js_temporal_plain_time_map(map) == is_js_temporal_plain_time(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainTime(map) == InstanceTypeChecker::IsJSTemporalPlainTime(map->instance_type())");
                let _cmp =
                    is_js_temporal_plain_year_month_map(map) == is_js_temporal_plain_year_month(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainYearMonth(map) == InstanceTypeChecker::IsJSTemporalPlainYearMonth(map->instance_type())");
                let _cmp =
                    is_js_temporal_zoned_date_time_map(map) == is_js_temporal_zoned_date_time(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalZonedDateTime(map) == InstanceTypeChecker::IsJSTemporalZonedDateTime(map->instance_type())");
                let _cmp = is_jsv8_break_iterator_map(map) == is_jsv8_break_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSV8BreakIterator(map) == InstanceTypeChecker::IsJSV8BreakIterator(map->instance_type())");
                let _cmp = is_js_valid_iterator_wrapper_map(map) == is_js_valid_iterator_wrapper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSValidIteratorWrapper(map) == InstanceTypeChecker::IsJSValidIteratorWrapper(map->instance_type())");
                let _cmp = is_js_weak_ref_map(map) == is_js_weak_ref(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSWeakRef(map) == InstanceTypeChecker::IsJSWeakRef(map->instance_type())"
                );
                let _cmp = is_wasm_custom_map_wrapper_map(map) == is_wasm_custom_map_wrapper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmCustomMapWrapper(map) == InstanceTypeChecker::IsWasmCustomMapWrapper(map->instance_type())");
                let _cmp = is_wasm_exception_package_map(map) == is_wasm_exception_package(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmExceptionPackage(map) == InstanceTypeChecker::IsWasmExceptionPackage(map->instance_type())");
                let _cmp = is_wasm_global_object_map(map) == is_wasm_global_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmGlobalObject(map) == InstanceTypeChecker::IsWasmGlobalObject(map->instance_type())");
                let _cmp = is_wasm_instance_object_map(map) == is_wasm_instance_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmInstanceObject(map) == InstanceTypeChecker::IsWasmInstanceObject(map->instance_type())");
                let _cmp = is_wasm_memory_object_map(map) == is_wasm_memory_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmMemoryObject(map) == InstanceTypeChecker::IsWasmMemoryObject(map->instance_type())");
                let _cmp = is_wasm_module_object_map(map) == is_wasm_module_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmModuleObject(map) == InstanceTypeChecker::IsWasmModuleObject(map->instance_type())");
                let _cmp = is_wasm_suspending_object_map(map) == is_wasm_suspending_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmSuspendingObject(map) == InstanceTypeChecker::IsWasmSuspendingObject(map->instance_type())");
                let _cmp = is_wasm_table_object_map(map) == is_wasm_table_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmTableObject(map) == InstanceTypeChecker::IsWasmTableObject(map->instance_type())");
                let _cmp = is_wasm_tag_object_map(map) == is_wasm_tag_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmTagObject(map) == InstanceTypeChecker::IsWasmTagObject(map->instance_type())");
                let _cmp = is_wasm_value_object_map(map) == is_wasm_value_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmValueObject(map) == InstanceTypeChecker::IsWasmValueObject(map->instance_type())");
                let _cmp = is_bigint_map(map) == is_bigint(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsBigInt(map) == InstanceTypeChecker::IsBigInt(map->instance_type())"
                );
                let _cmp = is_js_object_exact_map(map) == is_js_object_exact(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSObjectExact(map) == InstanceTypeChecker::IsJSObjectExact(map->instance_type())");
                let _cmp = is_fixed_array_exact_map(map) == is_fixed_array_exact(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFixedArrayExact(map) == InstanceTypeChecker::IsFixedArrayExact(map->instance_type())");
                let _cmp = is_string_map_(map) == instance_type::is_string(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsString(map) == InstanceTypeChecker::IsString(map->instance_type())"
                );
                let _cmp = is_name_map(map) == is_name(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsName(map) == InstanceTypeChecker::IsName(map->instance_type())"
                );
                let _cmp = is_primitive_heap_object_map(map) == is_primitive_heap_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPrimitiveHeapObject(map) == InstanceTypeChecker::IsPrimitiveHeapObject(map->instance_type())");
                let _cmp = is_promise_reaction_job_task_map(map)
                    == instance_type::is_promise_reaction_job_task(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseReactionJobTask(map) == InstanceTypeChecker::IsPromiseReactionJobTask(map->instance_type())");
                let _cmp = is_microtask_map(map) == is_microtask(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsMicrotask(map) == InstanceTypeChecker::IsMicrotask(map->instance_type())"
                );
                let _cmp = is_data_handler_map(map) == is_data_handler(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDataHandler(map) == InstanceTypeChecker::IsDataHandler(map->instance_type())");
                let _cmp = is_struct_map(map) == is_struct(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsStruct(map) == InstanceTypeChecker::IsStruct(map->instance_type())"
                );
                let _cmp = is_uncompiled_data_with_preparse_data_map(map)
                    == is_uncompiled_data_with_preparse_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledDataWithPreparseData(map) == InstanceTypeChecker::IsUncompiledDataWithPreparseData(map->instance_type())");
                let _cmp = is_uncompiled_data_without_preparse_data_map(map)
                    == is_uncompiled_data_without_preparse_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledDataWithoutPreparseData(map) == InstanceTypeChecker::IsUncompiledDataWithoutPreparseData(map->instance_type())");
                let _cmp = is_uncompiled_data_map(map) == is_uncompiled_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledData(map) == InstanceTypeChecker::IsUncompiledData(map->instance_type())");
                let _cmp = is_regexp_data_map(map) == is_regexp_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegExpData(map) == InstanceTypeChecker::IsRegExpData(map->instance_type())");
                let _cmp = is_wasm_function_data_map(map) == is_wasm_function_data(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmFunctionData(map) == InstanceTypeChecker::IsWasmFunctionData(map->instance_type())");
                let _cmp = is_exposed_trusted_object_map(map) == is_exposed_trusted_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsExposedTrustedObject(map) == InstanceTypeChecker::IsExposedTrustedObject(map->instance_type())");
                let _cmp = is_trusted_fixed_array_base_map(map) == is_trusted_fixed_array_base(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedFixedArrayBase(map) == InstanceTypeChecker::IsTrustedFixedArrayBase(map->instance_type())");
                let _cmp = is_trusted_object_map(map) == is_trusted_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedObject(map) == InstanceTypeChecker::IsTrustedObject(map->instance_type())");
                let _cmp = is_map_map(map) == instance_type::is_map(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsMap(map) == InstanceTypeChecker::IsMap(map->instance_type())"
                );
                let _cmp = is_hash_table_map(map) == is_hash_table(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsHashTable(map) == InstanceTypeChecker::IsHashTable(map->instance_type())"
                );
                let _cmp = is_fixed_array_map(map) == instance_type::is_fixed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFixedArray(map) == InstanceTypeChecker::IsFixedArray(map->instance_type())");
                let _cmp = is_weak_fixed_array_map(map) == is_weak_fixed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWeakFixedArray(map) == InstanceTypeChecker::IsWeakFixedArray(map->instance_type())");
                let _cmp = is_fixed_array_base_map(map) == is_fixed_array_base(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFixedArrayBase(map) == InstanceTypeChecker::IsFixedArrayBase(map->instance_type())");
                let _cmp = is_context_map_(map) == is_context(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsContext(map) == InstanceTypeChecker::IsContext(map->instance_type())"
                );
                let _cmp = is_turboshaft_float64_type_map(map) == is_turboshaft_float64_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftFloat64Type(map) == InstanceTypeChecker::IsTurboshaftFloat64Type(map->instance_type())");
                let _cmp = is_turboshaft_word32_type_map(map) == is_turboshaft_word32_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord32Type(map) == InstanceTypeChecker::IsTurboshaftWord32Type(map->instance_type())");
                let _cmp = is_turboshaft_word64_type_map(map) == is_turboshaft_word64_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord64Type(map) == InstanceTypeChecker::IsTurboshaftWord64Type(map->instance_type())");
                let _cmp = is_turboshaft_type_map(map) == is_turboshaft_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftType(map) == InstanceTypeChecker::IsTurboshaftType(map->instance_type())");
                let _cmp = is_turbofan_type_map(map) == is_turbofan_type(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanType(map) == InstanceTypeChecker::IsTurbofanType(map->instance_type())");
                let _cmp = is_small_ordered_hash_table_map(map) == is_small_ordered_hash_table(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSmallOrderedHashTable(map) == InstanceTypeChecker::IsSmallOrderedHashTable(map->instance_type())");
                let _cmp =
                    is_template_info_with_properties_map(map) == is_template_info_with_properties(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTemplateInfoWithProperties(map) == InstanceTypeChecker::IsTemplateInfoWithProperties(map->instance_type())");
                let _cmp = is_template_info_map(map) == is_template_info(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTemplateInfo(map) == InstanceTypeChecker::IsTemplateInfo(map->instance_type())");
                let _cmp = is_module_map(map) == is_module(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsModule(map) == InstanceTypeChecker::IsModule(map->instance_type())"
                );
                let _cmp = is_wasm_object_map_(map) == is_wasm_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmObject(map) == InstanceTypeChecker::IsWasmObject(map->instance_type())");
                let _cmp = is_js_module_namespace_map_(map) == is_js_module_namespace(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSModuleNamespace(map) == InstanceTypeChecker::IsJSModuleNamespace(map->instance_type())");
                let _cmp = is_js_special_object_map(map) == is_js_special_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSpecialObject(map) == InstanceTypeChecker::IsJSSpecialObject(map->instance_type())");
                let _cmp = is_js_custom_elements_object_map(map) == is_js_custom_elements_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSCustomElementsObject(map) == InstanceTypeChecker::IsJSCustomElementsObject(map->instance_type())");
                let _cmp = is_js_api_object_map(map) == is_js_api_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSApiObject(map) == InstanceTypeChecker::IsJSApiObject(map->instance_type())");
                let _cmp = is_js_data_view_or_rab_gsab_data_view_map(map)
                    == is_js_data_view_or_rab_gsab_data_view(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDataViewOrRabGsabDataView(map) == InstanceTypeChecker::IsJSDataViewOrRabGsabDataView(map->instance_type())");
                let _cmp = is_js_typed_array_map_(map) == is_js_typed_array(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTypedArray(map) == InstanceTypeChecker::IsJSTypedArray(map->instance_type())");
                let _cmp = is_js_array_buffer_view_map(map) == is_js_array_buffer_view(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayBufferView(map) == InstanceTypeChecker::IsJSArrayBufferView(map->instance_type())");
                let _cmp = is_jsapi_object_with_embedder_slots_map(map)
                    == is_jsapi_object_with_embedder_slots(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAPIObjectWithEmbedderSlots(map) == InstanceTypeChecker::IsJSAPIObjectWithEmbedderSlots(map->instance_type())");
                let _cmp = is_typed_array_constructor_map(map) == is_typed_array_constructor(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTypedArrayConstructor(map) == InstanceTypeChecker::IsTypedArrayConstructor(map->instance_type())");
                let _cmp = is_js_function_with_prototype_map(map) == is_js_function_with_prototype(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFunctionWithPrototype(map) == InstanceTypeChecker::IsJSFunctionWithPrototype(map->instance_type())");
                let _cmp = is_js_function_map(map) == is_js_function(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFunction(map) == InstanceTypeChecker::IsJSFunction(map->instance_type())");
                let _cmp = is_js_function_or_bound_function_or_wrapped_function_map(map)
                    == is_js_function_or_bound_function_or_wrapped_function(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFunctionOrBoundFunctionOrWrappedFunction(map) == InstanceTypeChecker::IsJSFunctionOrBoundFunctionOrWrappedFunction(map->instance_type())");
                let _cmp = is_js_internal_prototype_base_map(map) == is_js_internal_prototype_base(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSInternalPrototypeBase(map) == InstanceTypeChecker::IsJSInternalPrototypeBase(map->instance_type())");
                let _cmp = is_js_iterator_helper_simple_map(map) == is_js_iterator_helper_simple(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorHelperSimple(map) == InstanceTypeChecker::IsJSIteratorHelperSimple(map->instance_type())");
                let _cmp = is_js_iterator_zip_helper_map(map) == is_js_iterator_zip_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorZipHelper(map) == InstanceTypeChecker::IsJSIteratorZipHelper(map->instance_type())");
                let _cmp = is_js_iterator_helper_map(map) == is_js_iterator_helper(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorHelper(map) == InstanceTypeChecker::IsJSIteratorHelper(map->instance_type())");
                let _cmp = is_js_map_iterator_map(map) == is_js_map_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapIterator(map) == InstanceTypeChecker::IsJSMapIterator(map->instance_type())");
                let _cmp = is_js_set_iterator_map(map) == is_js_set_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetIterator(map) == InstanceTypeChecker::IsJSSetIterator(map->instance_type())");
                let _cmp = is_js_collection_iterator_map(map) == is_js_collection_iterator(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSCollectionIterator(map) == InstanceTypeChecker::IsJSCollectionIterator(map->instance_type())");
                let _cmp = is_js_disposable_stack_base_map(map) == is_js_disposable_stack_base(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDisposableStackBase(map) == InstanceTypeChecker::IsJSDisposableStackBase(map->instance_type())");
                let _cmp = is_js_generator_object_map(map) == is_js_generator_object(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSGeneratorObject(map) == InstanceTypeChecker::IsJSGeneratorObject(map->instance_type())");
                let _cmp = is_js_collection_map(map) == is_js_collection(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSCollection(map) == InstanceTypeChecker::IsJSCollection(map->instance_type())");
                let _cmp =
                    is_js_object_with_embedder_slots_map(map) == is_js_object_with_embedder_slots(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSObjectWithEmbedderSlots(map) == InstanceTypeChecker::IsJSObjectWithEmbedderSlots(map->instance_type())");
                let _cmp = is_js_weak_collection_map(map) == is_js_weak_collection(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSWeakCollection(map) == InstanceTypeChecker::IsJSWeakCollection(map->instance_type())");
                let _cmp = is_js_object_map_(map) == instance_type::is_js_object(map.instance_type());
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSObject(map) == InstanceTypeChecker::IsJSObject(map->instance_type())"
                );
                let _cmp = is_js_receiver_map_(map) == instance_type::is_js_receiver(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSReceiver(map) == InstanceTypeChecker::IsJSReceiver(map->instance_type())");
                let _cmp = is_callable_js_function_map(map) == is_callable_js_function(map.instance_type());
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCallableJSFunction(map) == InstanceTypeChecker::IsCallableJSFunction(map->instance_type())");
                // This limit is used in various places as a fast is_js_receiver check.
                check_implies!(is_primitive_heap_object(map.instance_type()), V8HeapCompressionScheme::compress_object(map.base.base.ptr()) < crate::static_roots::NonJsReceiverMapLimit, c"InstanceTypeChecker::IsPrimitiveHeapObject(map->instance_type()) implies V8HeapCompressionScheme::CompressObject(map.ptr()) < InstanceTypeChecker::kNonJsReceiverMapLimit");
                check_implies!(instance_type::is_js_receiver(map.instance_type()), V8HeapCompressionScheme::compress_object(map.base.base.ptr()) >= crate::static_roots::NonJsReceiverMapLimit, c"InstanceTypeChecker::IsJSReceiver(map->instance_type()) implies V8HeapCompressionScheme::CompressObject(map.ptr()) >= InstanceTypeChecker::kNonJsReceiverMapLimit");
                check!(
                    (crate::static_roots::NonJsReceiverMapLimit as usize)
                        < self.read_only_heap().read_only_space().capacity(),
                    c"InstanceTypeChecker::kNonJsReceiverMapLimit < read_only_heap()->read_only_space()->Capacity()"
                );
                if instance_type::is_string(map.instance_type()) {
                    check_eq!(
                        _cmp,
                        is_string_map_(map),
                        instance_type::is_string(map.instance_type()),
                        c"InstanceTypeChecker::IsString(map) == InstanceTypeChecker::IsString(map->instance_type())"
                    );
                    check_eq!(_cmp, is_seq_string_map(map), is_seq_string(map.instance_type()), c"InstanceTypeChecker::IsSeqString(map) == InstanceTypeChecker::IsSeqString(map->instance_type())");
                    check_eq!(_cmp, is_external_string_map(map), is_external_string(map.instance_type()), c"InstanceTypeChecker::IsExternalString(map) == InstanceTypeChecker::IsExternalString(map->instance_type())");
                    check_eq!(_cmp, is_uncached_external_string_map(map), is_uncached_external_string(map.instance_type()), c"InstanceTypeChecker::IsUncachedExternalString(map) == InstanceTypeChecker::IsUncachedExternalString(map->instance_type())");
                    check_eq!(_cmp, is_internalized_string_map(map), is_internalized_string(map.instance_type()), c"InstanceTypeChecker::IsInternalizedString(map) == InstanceTypeChecker::IsInternalizedString(map->instance_type())");
                    check_eq!(_cmp, is_cons_string_map(map), is_cons_string(map.instance_type()), c"InstanceTypeChecker::IsConsString(map) == InstanceTypeChecker::IsConsString(map->instance_type())");
                    check_eq!(_cmp, is_sliced_string_map(map), is_sliced_string(map.instance_type()), c"InstanceTypeChecker::IsSlicedString(map) == InstanceTypeChecker::IsSlicedString(map->instance_type())");
                    check_eq!(_cmp, is_thin_string_map(map), is_thin_string(map.instance_type()), c"InstanceTypeChecker::IsThinString(map) == InstanceTypeChecker::IsThinString(map->instance_type())");
                    check_eq!(_cmp, is_one_byte_string_map(map), is_one_byte_string(map.instance_type()), c"InstanceTypeChecker::IsOneByteString(map) == InstanceTypeChecker::IsOneByteString(map->instance_type())");
                    check_eq!(_cmp, is_two_byte_string_map(map), is_two_byte_string(map.instance_type()), c"InstanceTypeChecker::IsTwoByteString(map) == InstanceTypeChecker::IsTwoByteString(map->instance_type())");
                    check_eq!(_cmp, is_shared_string_map(map), is_shared_string(map.instance_type()), c"InstanceTypeChecker::IsSharedString(map) == InstanceTypeChecker::IsSharedString(map->instance_type())");
                }
            }
            inc(idx.p());
        }
        // Sanity check the API
        check_eq!(_cmp, Internals::get_root(self.p().cast(), RootIndex::NullValue as i32), ReadOnlyRoots::from_isolate(self.p()).null_value().base.base.base.ptr(), c"v8::internal::Internals::GetRoot(reinterpret_cast<v8::Isolate*>(this), static_cast<int>(RootIndex::kNullValue)) == ReadOnlyRoots(this).null_value().ptr()");
    }

    pub unsafe fn init(
        &self,
        startup_snapshot_data: Ptr<SnapshotData>,
        read_only_snapshot_data: Ptr<SnapshotData>,
        shared_heap_snapshot_data: Ptr<SnapshotData>,
        can_rehash: bool,
    ) -> bool {
        check_eq!(V8HeapCompressionScheme::base(), self.cage_base(), c"V8HeapCompressionScheme::base() == cage_base()");
        let create_heap_objects = shared_heap_snapshot_data.is_null();
        // We either have both or none.
        rt::dcheck!(create_heap_objects == startup_snapshot_data.is_null());
        rt::dcheck!(create_heap_objects == read_only_snapshot_data.is_null());
        let _enable_ro_allocation = rt::scoped(EnableRoAllocationForSnapshotScope::new(self.p()));
        let timer = ElapsedTimer::new();
        if create_heap_objects && V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        self.m().time_millis_at_init = self.heap.monotonically_increasing_time_in_ms();
        self.task_runner.assign_move(Ptr::to(
            &mut rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.p().cast())).0,
        ));
        self.isolate_group().add_isolate(self.p());
        let use_shared_space_isolate = self.isolate_group().shared_space_isolate();
        check_implies!(
            self.is_shared_space_isolate(),
            true,
            c"is_shared_space_isolate() implies V8_CAN_CREATE_SHARED_HEAP_BOOL"
        );
        self.m().force_slow_path = V8_FLAGS.force_slow_path.to_value();
        self.m().has_fatal_error = false;
        // The initialization process does not handle memory exhaustion.
        let _always_allocate = rt::scoped(AlwaysAllocateScope::new(self.heap_mut()));
        // We need to initialize code_pages before any on-heap code is allocated to
        // make sure we record all code allocations.
        self.initialize_code_ranges();
        let p = rt::operator_new(size_of::<CompilationCache>()).cast::<CompilationCache>();
        p.construct(self.p());
        self.m().compilation_cache = p;
        let p_2 = rt::operator_new(size_of::<DescriptorLookupCache>()).cast::<DescriptorLookupCache>();
        p_2.construct();
        self.m().descriptor_lookup_cache = p_2;
        self.isolate_data.set_allocation_site_cache({
            let p_3 = rt::operator_new(size_of::<AllocationSiteCache>()).cast::<AllocationSiteCache>();
            p_3.construct();
            p_3
        });
        let p_3 = rt::operator_new(size_of::<GlobalHandles>()).cast::<GlobalHandles>();
        p_3.construct(self.p());
        self.m().global_handles = p_3;
        self.m().eternal_handles =
            rt::new_at(rt::operator_new(size_of::<EternalHandles>()).cast::<EternalHandles>(), EternalHandles::new());
        let p_4 = rt::operator_new(size_of::<Bootstrapper>()).cast::<Bootstrapper>();
        p_4.construct(self.p());
        self.m().bootstrapper = p_4;
        let p_5 = rt::operator_new(size_of::<StubCache>()).cast::<StubCache>();
        p_5.construct(self.p());
        self.m().load_stub_cache = p_5;
        let p_6 = rt::operator_new(size_of::<StubCache>()).cast::<StubCache>();
        p_6.construct(self.p());
        self.m().store_stub_cache = p_6;
        let p_7 = rt::operator_new(size_of::<StubCache>()).cast::<StubCache>();
        p_7.construct(self.p());
        self.m().define_own_stub_cache = p_7;
        let p_8 = rt::operator_new(size_of::<StubCache>()).cast::<StubCache>();
        p_8.construct(self.p());
        self.m().has_stub_cache = p_8;
        self.m().materialized_object_store = rt::new_at(
            rt::operator_new(size_of::<MaterializedObjectStore>()).cast::<MaterializedObjectStore>(),
            MaterializedObjectStore::new(self.p()),
        );
        self.m().regexp_stack = Stack::make();
        self.isolate_data.set_regexp_static_result_offsets_vector(self.jsregexp_static_offsets_vector());
        let p_9 = rt::operator_new(size_of::<DateCache>()).cast::<DateCache>();
        p_9.construct();
        self.m().date_cache = p_9;
        let p_10 = rt::operator_new(size_of::<Interpreter>()).cast::<Interpreter>();
        p_10.construct(self.p());
        self.m().interpreter = p_10;
        self.m().bigint_processor = Processor::make(
            rt::new_at(
                rt::operator_new(size_of::<BigIntPlatform>()).cast::<BigIntPlatform>(),
                BigIntPlatform::new(self.p()),
            )
            .cast(),
        );
        if V8_FLAGS.lazy_compile_dispatcher.to_value() {
            self.lazy_compile_dispatcher.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_lazy_compile_dispatcher(
                    self.p(),
                    V8::get_current_platform(),
                    V8_FLAGS.stack_size.to_value() as usize,
                ))
                .0,
            ));
        }
        let p_11 = rt::operator_new(size_of::<BaselineBatchCompiler>()).cast::<BaselineBatchCompiler>();
        p_11.construct(self.p());
        self.m().baseline_batch_compiler = p_11;
        let p_12 = rt::operator_new(size_of::<MaglevConcurrentDispatcher>()).cast::<MaglevConcurrentDispatcher>();
        p_12.construct(self.p());
        self.m().maglev_concurrent_dispatcher = p_12;
        // Enable logging before setting up the heap
        self.v8_file_logger.set_up(self.p());
        self.metrics_recorder.assign_move(Ptr::to(&mut rt::scoped(make_shared_recorder()).0));
        {
            // Ensure that the thread has a valid stack guard.  The v8::Locker object
            // will ensure this too, but we don't have to use lockers if we are only
            // using one thread.
            rt::scoped!(ExecutionAccess, lock = ExecutionAccess::new(self.p()));
            self.stack_guard().init_thread(lock.p());
        }
        // Create LocalIsolate/LocalHeap for the main thread and set state to Running.
        self.main_thread_local_isolate.reset::<(), (), (), ()>({
            let p_13 = rt::operator_new(size_of::<LocalIsolate>()).cast::<LocalIsolate>();
            p_13.construct(
                self.p(),
                ThreadKind::Main,
                platform::Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!(),
                ),
            );
            p_13
        });
        {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(self.heap_mut()));
            self.main_thread_local_heap().unpark();
        }
        // Requires a LocalHeap to be set up to register a GC epilogue callback.
        let p_13 = InnerPointerToCodeCache::operator_new(size_of::<InnerPointerToCodeCache>())
            .cast::<InnerPointerToCodeCache>();
        p_13.construct(self.p());
        self.m().inner_pointer_to_code_cache = p_13;
        let p_14 = WasmCodeLookupCache::operator_new(size_of::<WasmCodeLookupCache>()).cast::<WasmCodeLookupCache>();
        p_14.construct();
        self.m().wasm_code_look_up_cache = p_14;
        // Lock clients_mutex in order to prevent shared GCs from other clients
        // during deserialization.
        rt::scoped!(OptionalRecursiveMutexGuard, clients_guard = OptionalRecursiveMutexGuard::new());
        let safepoint = self.global_safepoint();
        if !safepoint.is_null() && self.p() != safepoint.shared_space_isolate() {
            clients_guard.emplace_with_arg_2::<Ptr<RecursiveMutex>, Ptr<RecursiveMutex>>(Ptr::to(
                &mut safepoint.clients_mutex.p(),
            ));
            safepoint.append_client(self.p());
        }
        self.m().shared_space_isolate = optional_2::from_value_2(use_shared_space_isolate);
        self.m().isolate_data.is_shared_space_isolate_flag = self.is_shared_space_isolate() as u8;
        self.m().isolate_data.uses_shared_heap_flag = self.has_shared_space() as u8;
        self.m().isolate_data.stress_deopt_count = V8_FLAGS.deopt_every_n_times.to_value() as usize;
        self.m().isolate_data.has_lazy_closures = V8_FLAGS.proto_assign_seq_lazy_func_opt.to_value() as u8;
        if !use_shared_space_isolate.is_null()
            && !self.is_shared_space_isolate()
            && use_shared_space_isolate.heap_mut().incremental_marking().is_major_marking()
        {
            self.heap.set_is_shared_marking_flag(true);
        }
        // Set up the object heap.
        rt::dcheck!(!self.heap.has_been_set_up());
        self.heap.set_up(self.main_thread_local_heap());
        MicrotaskQueue::set_up_default_microtask_queue(self.p());
        self.initialize_is_short_builtin_calls_enabled();
        if !create_heap_objects {
            // Must be done before deserializing RO space, since RO space may contain
            // builtin Code objects which point into the (potentially remapped)
            // embedded blob.
            self.maybe_remap_embedded_builtins_into_code_range();
        }
        // Must be done before deserializing RO space since the deserialization
        // process refers to these data structures.
        self.isolate_data
            .external_reference_table()
            .init_isolate_independent(self.isolate_group().external_ref_table());
        self.external_pointer_table().initialize::<{
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK
        }, {
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS
        }, { ExternalPointerTableEntry::IS_WRITE_PROTECTED }>();
        self.external_pointer_table().attach_space_to_read_only_segments::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>(self.heap_mut().read_only_external_pointer_space().cast());
        self.cpp_heap_pointer_table().initialize::<{
            ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK
        }, {
            ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS
        }, { CppHeapPointerTableEntry::IS_WRITE_PROTECTED }>();
        self.trusted_pointer_table().initialize::<{
            ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::TAG_AND_MARK_BIT_MASK
        }, {
            ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::NUM_READ_ONLY_SEGMENTS
        }, { TrustedPointerTableEntry::IS_WRITE_PROTECTED }>();
        self.trusted_pointer_table().attach_space_to_read_only_segments::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::END_OF_READ_ONLY_INDEX }, { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT }>(self.heap_mut().read_only_trusted_pointer_space());
        {
            // LocalHeap initialization requires the TLS variable to be set already.
            // However, we can't move set_isolate_thread_locals here because the marking
            // barrier isn't setup yet.
            let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(self.p()));
            self.isolate_group().setup_read_only_heap(self.p(), read_only_snapshot_data, can_rehash);
            self.heap.set_up_spaces();
        }
        rt::dcheck!(self.p() == Self::Current());
        let current_data = Self::current_per_isolate_thread_data();
        // DCHECK_EQ(current_data->isolate(), this);
        Self::set_isolate_thread_locals(self.p(), current_data);
        if self.owns_string_tables() {
            self.string_table.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_string_table(self.p())).0));
            self.string_forwarding_table
                .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_string_forwarding_table(self.p())).0));
        } else {
            // Only refer to shared string table after attaching to the shared isolate.
            rt::dcheck!(self.has_shared_space());
            rt::dcheck!(!self.is_shared_space_isolate());
            rt::dcheck!(!self.string_table().is_null());
            rt::dcheck!(!self.string_forwarding_table().is_null());
        }
        let code_cage: Ptr<VirtualMemoryCage> = if !self.heap.code_range().is_null() {
            self.heap.code_range().cast()
        } else {
            check!(self.jitless, c"jitless_");
            // In jitless mode the code space pages will be allocated in the main
            // pointer compression cage.
            self.isolate_group.get_ptr_compr_cage()
        };
        self.m().code_cage_base = ExternalCodeCompressionScheme::prepare_cage_base_address(code_cage.base());
        check_eq!(
            ExternalCodeCompressionScheme::base(),
            self.code_cage_base,
            c"ExternalCodeCompressionScheme::base() == code_cage_base_"
        );
        // Ensure that ExternalCodeCompressionScheme is applicable to all objects
        // stored in the code cage.
        let base = code_cage.base().wrapping_add(HEAP_OBJECT_TAG as usize);
        let last = base.wrapping_add(code_cage.size()).wrapping_sub(TAGGED_SIZE as usize);
        let upper_bound = base.wrapping_add(PTR_COMPR_CAGE_RESERVATION_SIZE).wrapping_sub(TAGGED_SIZE as usize);
        check_eq!(
            base,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(base)),
            c"base == ComprScheme::DecompressTagged(ComprScheme::CompressAny(base))"
        );
        check_eq!(
            last,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(last)),
            c"last == ComprScheme::DecompressTagged(ComprScheme::CompressAny(last))"
        );
        check_eq!(
            upper_bound,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(upper_bound)),
            c"upper_bound == ComprScheme::DecompressTagged( ComprScheme::CompressAny(upper_bound))"
        );
        self.js_dispatch_table().initialize::<{ ExternalEntityTable::<JSDispatchEntry, 536870912>::TAG_AND_MARK_BIT_MASK }, { ExternalEntityTable::<JSDispatchEntry, 536870912>::NUM_READ_ONLY_SEGMENTS }, { JSDispatchEntry::IS_WRITE_PROTECTED }>();
        self.isolate_data.external_reference_table().init(self.p());
        if self.owns_shareable_data() {
            self.m().isolate_data.shared_external_pointer_table = rt::new_at(
                rt::operator_new(size_of::<ExternalPointerTable>()).cast::<ExternalPointerTable>(),
                ExternalPointerTable::new(),
            );
            let p_15 = rt::operator_new(size_of::<ExternalPointerTableSpace>()).cast::<ExternalPointerTableSpace>();
            *p_15.m() = rt::zeroed!(ExternalPointerTableSpace);
            p_15.construct();
            self.m().shared_external_pointer_space = p_15;
            self.shared_external_pointer_table().initialize::<{
                ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK
            }, {
                ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS
            }, { ExternalPointerTableEntry::IS_WRITE_PROTECTED }>();
        } else {
            rt::dcheck!(self.has_shared_space());
            self.m().isolate_data.shared_external_pointer_table =
                self.shared_space_isolate().isolate_data.shared_external_pointer_table;
            self.m().shared_external_pointer_space = self.shared_space_isolate().shared_external_pointer_space;
        }
        if self.owns_shareable_data() {
            self.m().isolate_data.shared_trusted_pointer_table = rt::new_at(
                rt::operator_new(size_of::<TrustedPointerTable>()).cast::<TrustedPointerTable>(),
                TrustedPointerTable::new(),
            );
            let p_15 = rt::operator_new(size_of::<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>())
                .cast::<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>();
            *p_15.m() = rt::zeroed!(ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>);
            p_15.construct();
            self.m().shared_trusted_pointer_space = p_15;
            self.shared_trusted_pointer_table().initialize::<{
                ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::TAG_AND_MARK_BIT_MASK
            }, {
                ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::NUM_READ_ONLY_SEGMENTS
            }, { TrustedPointerTableEntry::IS_WRITE_PROTECTED }>();
        } else {
            rt::dcheck!(self.has_shared_space());
            self.m().isolate_data.shared_trusted_pointer_table =
                self.shared_space_isolate().isolate_data.shared_trusted_pointer_table;
            self.m().shared_trusted_pointer_space = self.shared_space_isolate().shared_trusted_pointer_space;
        }
        let read_only_js_dispatch_table_space = self.heap_mut().read_only_js_dispatch_table_space();
        // To avoid marking trying to write to these read-only cells they are
        // allocated black. Target code objects in the read-only dispatch table are
        // read-only code objects.

        self.js_dispatch_table().attach_space_to_read_only_segments::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX }, { ExternalEntityTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>(read_only_js_dispatch_table_space);
        get_wasm_engine().add_isolate(self.p());
        // Initialize the central stack for JSPI/WasmFX:
        let mut stack = StackMemory::get_central_stack_view(self.p());
        stack.jmpbuf().m().state = StackState::Active;
        self.wasm_stacks().emplace_back_with_arg_3::<Ptr<Ptr<StackMemory>>, _>(stack.p());
        stack.set_index(0);
        self.isolate_data.set_active_stack(self.wasm_stacks().index_mut(0).get());
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_value() {
            printf(
                c"Set up central stack object (limit: %p, base: %p)\n".p(),
                rt::va!(stack.jslimit(), Ptr::new(stack.base() as *mut rt::c_void)),
            );
        }
        self.m().isolate_data.cpu_features = CpuFeatures::supported_features();
        if self.setup_delegate.is_null() {
            self.m().setup_delegate = rt::new_at(
                rt::operator_new(size_of::<SetupIsolateDelegate>()).cast::<SetupIsolateDelegate>(),
                SetupIsolateDelegate::new(),
            );
        }
        if !V8_FLAGS.inline_new.to_value() {
            self.heap.disable_inline_allocation();
        }
        if !self.setup_delegate.dyn_setup_heap(self.p(), create_heap_objects) {
            V8::fatal_process_out_of_memory(self.p(), c"heap object creation".p(), NO_OOM_DETAILS.p());
        }
        if create_heap_objects {
            // Terminate the startup and shared heap object caches so we can iterate.
            self.startup_object_cache.push_back_move(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.p()).undefined_value().base.base.base,
            ));
            self.shared_heap_object_cache.push_back_move(TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.p()).undefined_value().base.base.base,
            ));
        }
        self.initialize_thread_local();
        // Profiler has to be created after ThreadLocal is initialized
        // because it makes use of interrupts.
        self.tracing_cpu_profiler.reset::<(), (), (), ()>({
            let p_15 = rt::operator_new(size_of::<TracingCpuProfilerImpl>()).cast::<TracingCpuProfilerImpl>();
            p_15.construct(self.p());
            p_15
        });
        self.bootstrapper.initialize(create_heap_objects);
        if create_heap_objects {
            let p_15 =
                rt::operator_new(size_of::<BuiltinsConstantsTableBuilder>()).cast::<BuiltinsConstantsTableBuilder>();
            p_15.construct(self.p());
            self.m().builtins_constants_table_builder = p_15;
            if V8_FLAGS.concurrent_builtin_generation.to_value() {
                let p_16 =
                    rt::operator_new(size_of::<OptimizingCompileDispatcher>()).cast::<OptimizingCompileDispatcher>();
                p_16.construct(self.p(), self.isolate_group.optimizing_compile_task_executor());
                self.m().optimizing_compile_dispatcher = p_16;
                self.optimizing_compile_dispatcher.set_finalize(false);
            }
            self.setup_delegate.dyn_setup_builtins(self.p(), true);
            if V8_FLAGS.concurrent_builtin_generation.to_value() {
                if !self.optimizing_compile_dispatcher.is_null() {
                    self.optimizing_compile_dispatcher.destroy();
                    rt::operator_delete(self.optimizing_compile_dispatcher.cast::<rt::c_void>());
                }
                self.m().optimizing_compile_dispatcher = Ptr::null();
            }
            self.builtins_constants_table_builder.finalize();
            if !self.builtins_constants_table_builder.is_null() {
                self.builtins_constants_table_builder.destroy();
                rt::operator_delete(self.builtins_constants_table_builder.cast::<rt::c_void>());
            }
            self.m().builtins_constants_table_builder = Ptr::null();
            self.create_and_set_embedded_blob();
        } else {
            self.setup_delegate.dyn_setup_builtins(self.p(), false);
        }
        if (V8_FLAGS.trace_turbo.to_value()
            || V8_FLAGS.trace_turbo_graph.to_value()
            || V8_FLAGS.turbo_profiling.to_value()
            || V8_FLAGS.print_turbolev_frontend.to_value()
            || V8_FLAGS.print_turbolev_inline_functions.to_value())
            && !V8_FLAGS.concurrent_turbo_tracing.to_value()
        {
            printf(c"Concurrent recompilation has been disabled for tracing.\n".p(), rt::va!());
        } else if OptimizingCompileDispatcher::enabled() {
            let p_15 = rt::operator_new(size_of::<OptimizingCompileDispatcher>()).cast::<OptimizingCompileDispatcher>();
            p_15.construct(self.p(), self.isolate_group.optimizing_compile_task_executor());
            self.m().optimizing_compile_dispatcher = p_15;
        }
        // Initialize before deserialization since collections may occur,
        // clearing/updating ICs (and thus affecting tiering decisions).
        self.m().tiering_manager = rt::new_at(
            rt::operator_new(size_of::<TieringManager>()).cast::<TieringManager>(),
            TieringManager::new(self.p()),
        );
        if !create_heap_objects {
            // If we are deserializing, read the state into the now-empty heap.
            rt::object!(
                shared_heap_deserializer =
                    SharedHeapDeserializer::construct(self.p(), shared_heap_snapshot_data, can_rehash)
            );
            shared_heap_deserializer.deserialize_into_isolate();
            rt::object!(
                startup_deserializer = StartupDeserializer::construct(self.p(), startup_snapshot_data, can_rehash)
            );
            startup_deserializer.deserialize_into_isolate();
        }
        self.initialize_builtin_js_dispatch_table();
        self.interpreter.initialize();
        self.heap.notify_deserialization_complete();
        if !self.setup_delegate.is_null() {
            self.setup_delegate.delete();
        }
        self.m().setup_delegate = Ptr::null();
        Builtins::InitializeIsolateDataTables(self.p());
        // Extra steps in the logger after the heap has been set up.
        self.v8_file_logger.late_setup(self.p());
        if FlagValues::PRINT_BUILTIN_CODE.to_value() {
            self.builtins().PrintBuiltinCode();
        }
        if V8_FLAGS.print_builtin_size.to_value() {
            self.builtins().PrintBuiltinSize();
        }
        // Finish initialization of ThreadLocal after deserialization is done.
        self.clear_exception();
        self.clear_pending_message();
        // Quiet the heap NaN if needed on target platform.
        if V8_FLAGS.trace_turbo.to_value() {
            // Create an empty file.
            rt::object!(string, t = Self::get_turbo_cfg_file_name(self.p()));
            rt::object!(t_2 = ofstream::construct_with_c_str(t.c_str(), ios_base::TRUNC));
        }
        self.isolate_data
            .continuation_preserved_embedder_data
            .assign(self.factory().undefined_value().deref().base.base);
        {
            let _scope = rt::scoped(HandleScope::new(self.p()));
            let p_15 = rt::operator_new(size_of::<AstStringConstants>()).cast::<AstStringConstants>();
            p_15.construct(self.p(), HashSeed::from_isolate(self.p()));
            self.m().ast_string_constants = p_15;
        }
        self.m().initialized_from_snapshot = !create_heap_objects;
        if V8_FLAGS.stress_sampling_allocation_profiler.to_value() > 0 {
            let sample_interval = V8_FLAGS.stress_sampling_allocation_profiler.to_value() as usize;
            let stack_depth: i32 = 128;
            let sampling_flags = HeapProfiler::SAMPLING_FORCE_GC;
            self.heap_mut().heap_profiler().start_sampling_heap_profiler(
                sample_interval,
                stack_depth,
                sampling_flags,
                None,
            );
        }
        if create_heap_objects && V8_FLAGS.profile_deserialization.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            printf(c"[Initializing isolate from scratch took %0.3f ms]\n".p(), rt::va!(ms));
        }
        // A read-only heap deserialized from a snapshot was already protected when
        // it was set up. One created from scratch only has its holes now.
        if create_heap_objects {
            self.read_only_heap().decommit_guard_regions(self.p());
        }
        // Isolate initialization allocates long-lived objects directly in old space.
        rt::dcheck!(
            self.heap_mut().new_space().is_null() || self.heap_mut().new_space().cast::<BaseSpace>().size() == 0
        );
        rt::dcheck!(self.heap_mut().new_lo_space().is_null() || self.heap_mut().new_lo_space().size() == 0);
        // DCHECK_EQ(heap()->gc_count(), INITIAL_GC_EPOCH);
        // Crash keys are process-wide; only record pointer crash keys for the main
        // isolate so worker isolates do not overwrite them.
        if self.isolate_group().main_isolate() == self.p() {
            self.add_crash_keys_for_isolate_and_heap_pointers();
        }
        self.m().initialized = true;
        true
    }

    /// Initializes the current thread to run this Isolate.
    /// Not thread-safe. Multiple threads should not Enter/Exit the same isolate
    /// at the same time, this should be prevented using external locking.
    pub unsafe fn enter(&self) {
        let mut current_isolate: Ptr<Self> = Ptr::null();
        let current_data = Self::current_per_isolate_thread_data();
        // Set the stack start for the main thread that enters the isolate.
        self.heap_mut().set_stack_start();
        if !current_data.is_null() {
            current_isolate = current_data.isolate;
            rt::dcheck!(!current_isolate.is_null());
            if current_isolate == self.p() {
                rt::dcheck!(Self::Current() == self.p());
                let entry_stack = self.entry_stack.load(MEMORY_ORDER_SEQ_CST);
                rt::dcheck!(!entry_stack.is_null());
                rt::dcheck!(
                    entry_stack.previous_thread_data.is_null()
                        || entry_stack.previous_thread_data.thread_id().eq(ThreadId::current())
                );
                // Same thread re-enters the isolate, no need to re-init anything.
                entry_stack.m().entry_count = entry_stack.entry_count.wrapping_add(1);
                return;
            }
        }
        let data = self.find_or_allocate_per_thread_data_for_this_thread();
        rt::dcheck!(!data.is_null());
        rt::dcheck!(data.isolate == self.p());
        let item = rt::new_at(
            rt::operator_new(size_of::<EntryStackItem>()).cast::<EntryStackItem>(),
            EntryStackItem::new(current_data, current_isolate, self.entry_stack.to_value()),
        );
        self.entry_stack.assign(item);
        Self::set_isolate_thread_locals(self.p(), data);
        // In case it's the first time some thread enters the isolate.
        self.set_thread_id(data.thread_id());
    }

    /// Exits the current thread. The previously entered Isolate is restored
    /// for the thread.
    /// Not thread-safe. Multiple threads should not Enter/Exit the same isolate
    /// at the same time, this should be prevented using external locking.
    pub unsafe fn exit(&self) {
        let current_entry_stack = self.entry_stack.load(MEMORY_ORDER_SEQ_CST);
        rt::dcheck!(!current_entry_stack.is_null());
        rt::dcheck!(
            current_entry_stack.previous_thread_data.is_null()
                || current_entry_stack.previous_thread_data.thread_id().eq(ThreadId::current())
        );
        current_entry_stack.m().entry_count = current_entry_stack.entry_count.wrapping_sub(1);
        if current_entry_stack.entry_count > 0 {
            return;
        }
        rt::dcheck!(!Self::current_per_isolate_thread_data().is_null());
        rt::dcheck!(Self::current_per_isolate_thread_data().isolate == self.p());
        // Pop the stack.
        self.entry_stack.assign(current_entry_stack.previous_item);
        let previous_thread_data = current_entry_stack.previous_thread_data;
        let previous_isolate = current_entry_stack.previous_isolate;
        if !current_entry_stack.is_null() {
            rt::operator_delete(current_entry_stack.cast::<rt::c_void>());
        }
        // Reinit the current thread for the isolate it was running before this one.
        Self::set_isolate_thread_locals(previous_isolate, previous_thread_data);
    }

    pub unsafe fn set_optimizing_compile_dispatcher_for_testing(
        &self,
        dispatcher: Ptr<OptimizingCompileDispatcher>,
    ) -> Ptr<OptimizingCompileDispatcher> {
        exchange_2(self.optimizing_compile_dispatcher.p(), dispatcher)
    }

    pub unsafe fn new_persistent_handles(&self) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        make_unique_persistent_handles(self.p())
    }

    pub unsafe fn dump_and_reset_stats(&self) {
        if V8_FLAGS.trace_turbo_stack_accesses.to_value() {
            rt::object!(os = StdoutStream::construct());
            let mut total_loads: usize = 0;
            let mut total_stores: usize = 0;
            print_str(os.cast(), c"=== Stack access counters === ".p()).shl(Some(endl_plain));
            if (*STACK_ACCESS_COUNT_MAP.p()).is_null() {
                print_str(os.cast(), c"No stack accesses in optimized/wasm functions found.".p());
            } else {
                rt::dcheck!(!(*STACK_ACCESS_COUNT_MAP.p()).is_null());
                print_str(os.cast(), c"Number of optimized/wasm stack-access functions: ".p())
                    .shl_usize((*STACK_ACCESS_COUNT_MAP.p()).size())
                    .shl(Some(endl_plain));
                let it = (*STACK_ACCESS_COUNT_MAP.p()).cbegin::<TreeNodeUsizePairString>();
                while ne_tree_const_iterator(it, (*STACK_ACCESS_COUNT_MAP.p()).cend::<TreeNodeUsizePairString>()) {
                    {
                        rt::scoped!(string, function_name = string::new_copy(it.deref().first.p()));
                        let per_func_count = it.deref().second;
                        print_str(
                            print_str(
                                print_string(print_str(os.cast(), c"Name: ".p()), function_name.p()),
                                c", Loads: ".p(),
                            )
                            .shl_usize(per_func_count.first),
                            c", Stores: ".p(),
                        )
                        .shl_usize(per_func_count.second)
                        .shl(Some(endl_plain));
                        total_loads = total_loads.wrapping_add(per_func_count.first);
                        total_stores = total_stores.wrapping_add(per_func_count.second);
                    }
                    it.post_inc(0);
                }
                print_str(print_str(os.cast(), c"Total Loads: ".p()).shl_usize(total_loads), c", Total Stores: ".p())
                    .shl_usize(total_stores)
                    .shl(Some(endl_plain));
                *STACK_ACCESS_COUNT_MAP.p().m() = Ptr::null();
            }
        }
        if !eq_value_ptrrtcvoid(self.turbo_statistics, Ptr::null()) {
            // DCHECK(v8_flags.turbo_stats || v8_flags.turbo_stats_nvp);
            rt::object!(os = StdoutStream::construct());
            if V8_FLAGS.turbo_stats.to_value() {
                let ps = AsPrintableStatistics {
                    compiler: c"Turbofan".p(),
                    s: self.turbo_statistics.deref(),
                    machine_output: false,
                };
                print_as_printable_statistics(os.cast(), ps.p()).shl(Some(endl_plain));
            }
            if V8_FLAGS.turbo_stats_nvp.to_value() {
                let ps = AsPrintableStatistics {
                    compiler: c"Turbofan".p(),
                    s: self.turbo_statistics.deref(),
                    machine_output: true,
                };
                print_as_printable_statistics(os.cast(), ps.p()).shl(Some(endl_plain));
            }
            self.turbo_statistics.reset();
        }
        if !eq_value_ptrrtcvoid(self.maglev_statistics, Ptr::null()) {
            // DCHECK(v8_flags.maglev_stats || v8_flags.maglev_stats_nvp);
            rt::object!(os = StdoutStream::construct());
            if V8_FLAGS.maglev_stats.to_value() {
                let ps = AsPrintableStatistics {
                    compiler: c"Maglev".p(),
                    s: self.maglev_statistics.deref(),
                    machine_output: false,
                };
                print_as_printable_statistics(os.cast(), ps.p()).shl(Some(endl_plain));
            }
            if V8_FLAGS.maglev_stats_nvp.to_value() {
                let ps = AsPrintableStatistics {
                    compiler: c"Maglev".p(),
                    s: self.maglev_statistics.deref(),
                    machine_output: true,
                };
                print_as_printable_statistics(os.cast(), ps.p()).shl(Some(endl_plain));
            }
            self.maglev_statistics.reset();
        }
        // TODO(7424): There is no public API for the {WasmEngine} yet. So for now we
        // just dump and reset the engines statistics together with the Isolate.
        if V8_FLAGS.turbo_stats_wasm.to_value() {
            get_wasm_engine().dump_and_reset_turbo_statistics();
        }
        if V8_FLAGS.trace_number_string_cache.to_value() {
            self.print_number_string_cache_stats(c"DumpAndResetStats".p(), true);
        }
    }

    pub unsafe fn dump_and_reset_builtins_profile_data(&self) {
        if BasicBlockProfiler::get().has_data(self.p()) {
            if !V8_FLAGS.turbo_profiling_output.to_value().is_null() {
                let f = Ptr::new(fopen(V8_FLAGS.turbo_profiling_output.to_value().raw(), c"w".as_ptr()));
                if f.is_null() {
                    fatal!(c"Unable to open file \"%s\" for writing.\n".p(), V8_FLAGS.turbo_profiling_output.value());
                }
                rt::object!(pgo_stream = OFStream::construct(f));
                BasicBlockProfiler::get().log(self.p(), pgo_stream.cast());
            } else {
                rt::object!(out = StdoutStream::construct());
                BasicBlockProfiler::get().print(self.p(), out.cast());
            }
            BasicBlockProfiler::get().reset_counts(self.p());
        }
    }

    pub unsafe fn increase_concurrent_optimization_priority(
        &self,
        kind: CodeKind,
        function: Tagged<SharedFunctionInfo>,
    ) {
        rt::dcheck!(matches!(kind, CodeKind::TURBOFAN_JS));
        self.optimizing_compile_dispatcher().prioritize(function);
    }

    /// Flushes all pending concurrent optimization jobs from the optimizing
    /// compile dispatcher's queue.
    pub unsafe fn abort_concurrent_optimization(&self, behavior: BlockingBehavior) {
        if self.concurrent_recompilation_enabled() {
            self.optimizing_compile_dispatcher().flush(behavior);
        }
        if self.maglev_concurrent_dispatcher().is_enabled() {
            self.maglev_concurrent_dispatcher().flush(behavior);
        }
    }

    /// Waits until all concurrent optimization jobs of this Isolate have
    /// finished. Finished jobs request an interrupt for installing their code, so
    /// they are finalized the next time interrupts are handled.
    pub unsafe fn wait_for_concurrent_optimization_jobs(&self) {
        if self.concurrent_recompilation_enabled() {
            self.optimizing_compile_dispatcher().wait_until_compilation_jobs_done();
        }
        if self.maglev_concurrent_dispatcher().is_enabled() {
            self.maglev_concurrent_dispatcher().await_compile_jobs();
        }
    }

    pub unsafe fn get_turbo_statistics(&self) -> shared_ptr<CompilationStatistics> {
        if eq_value_ptrrtcvoid(self.turbo_statistics, Ptr::null()) {
            self.turbo_statistics.reset_with_ptr({
                let p = Malloced::operator_new(size_of::<CompilationStatistics>()).cast::<CompilationStatistics>();
                *p.m() = rt::zeroed!(CompilationStatistics);
                p.construct();
                p
            });
        }
        shared_ptr::new_copy(self.turbo_statistics)
    }

    pub unsafe fn get_maglev_statistics(&self) -> shared_ptr<CompilationStatistics> {
        if eq_value_ptrrtcvoid(self.maglev_statistics, Ptr::null()) {
            self.maglev_statistics.reset_with_ptr({
                let p = Malloced::operator_new(size_of::<CompilationStatistics>()).cast::<CompilationStatistics>();
                *p.m() = rt::zeroed!(CompilationStatistics);
                p.construct();
                p
            });
        }
        shared_ptr::new_copy(self.maglev_statistics)
    }

    pub unsafe fn get_code_tracer(&self) -> Ptr<CodeTracer> {
        if self.code_tracer().is_null() {
            self.set_code_tracer({
                let p = Malloced::operator_new(size_of::<CodeTracer>()).cast::<CodeTracer>();
                p.construct(self.id());
                p
            });
        }
        self.code_tracer()
    }

    pub unsafe fn use_optimizer(&self) -> bool {
        // TODO(v8:7700): Update this predicate for a world with multiple tiers.
        (V8_FLAGS.turbofan.to_value() || V8_FLAGS.maglev.to_value())
            && !self.serializer_enabled
            && CpuFeatures::supports_optimizer()
            && !self.is_precise_count_code_coverage()
    }

    pub unsafe fn needs_detailed_optimized_code_line_info(&self) -> bool {
        self.needs_source_positions() || self.detailed_source_positions_for_profiling()
    }

    pub unsafe fn is_logging_code_creation(&self) -> bool {
        self.v8_file_logger().is_listening_to_code_events()
            || self.is_profiling()
            || V8_FLAGS.log_function_events.to_value()
            || self.logger().is_listening_to_code_events()
    }

    pub unsafe fn allows_code_compaction(&self) -> bool {
        V8_FLAGS.compact_code_space.to_value() && self.logger().allows_code_compaction()
    }

    pub unsafe fn needs_source_positions(&self) -> bool {
        // Static conditions.
        // Dynamic conditions; changing any of these conditions triggers source
        // position collection for the entire heap
        // (collect_source_positions_for_all_bytecode_arrays).
        V8_FLAGS.trace_deopt.to_value()
            || V8_FLAGS.trace_turbo.to_value()
            || V8_FLAGS.trace_turbo_graph.to_value()
            || V8_FLAGS.turbo_profiling.to_value()
            || V8_FLAGS.print_maglev_code.to_value()
            || V8_FLAGS.perf_prof.to_value()
            || V8_FLAGS.log_maps.to_value()
            || V8_FLAGS.log_ic.to_value()
            || V8_FLAGS.log_function_events.to_value()
            || V8_FLAGS.heap_snapshot_on_oom.to_value()
            || self.is_profiling()
            || self.debug.is_active()
            || self.v8_file_logger.is_logging()
    }

    /// Collect feedback vectors with data for code coverage or type profile.
    /// Reset the list, when both code coverage and type profile are not
    /// needed anymore. This keeps many feedback vectors alive, but code
    /// coverage or type profile are used for debugging only and increase in
    /// memory usage is expected.
    pub unsafe fn set_feedback_vectors_for_profiling_tools(&self, value: TaggedObject) {
        // DCHECK(IsUndefined(value) || is_array_list(value));
        self.heap_mut().set_feedback_vectors_for_profiling_tools(value);
    }

    pub unsafe fn maybe_initialize_vector_list_from_heap(&self) {
        if !is_undefined_object(self.heap_mut().feedback_vectors_for_profiling_tools()) {
            // Already initialized, return early.
            // DCHECK(is_array_list(heap()->feedback_vectors_for_profiling_tools()));
            return;
        }
        // Collect existing feedback vectors.
        rt::scoped!(DirectHandleVector<FeedbackVector>, vectors = <DirectHandleVector<FeedbackVector>>::new(self.p()));
        {
            rt::object!(
                heap_iterator = HeapObjectIterator::construct(self.heap_mut(), HeapObjectsFiltering::NoFiltering)
            );
            let mut current_obj = heap_iterator.next();
            while !current_obj.is_null() {
                'next: {
                    if !is_feedback_vector_heap_object(current_obj) {
                        break 'next;
                    }
                    let vector = cast::<FeedbackVector, HeapObject, _, Tagged<FeedbackVector>>(current_obj);
                    let shared = vector.shared_function_info();
                    // No need to preserve the feedback vector for non-user-visible functions.
                    if !shared.is_subject_to_debugging() {
                        break 'next;
                    }
                    vectors.emplace_back(vector, self.p());
                }
                current_obj = heap_iterator.next();
            }
        }
        // Add collected feedback vectors to the root list lest we lose them to GC.
        let mut list = ArrayList::make_isolate(self.p(), vectors.size() as u32, AllocationType::Young);
        let begin = vectors.begin();
        let end = vectors.end();
        while !begin.eq(end.p()) {
            let vector = begin.deref();
            list = ArrayList::add_object(
                self.p(),
                list,
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_feedback_vector(*vector),
                AllocationType::Young,
            );
            begin.inc();
        }
        self.set_feedback_vectors_for_profiling_tools(TaggedObject::from_tagged_impl(list.deref().base.base));
    }

    pub unsafe fn set_date_cache(&self, date_cache: Ptr<DateCache>) {
        if date_cache != self.date_cache {
            if !self.date_cache.is_null() {
                self.date_cache.delete();
            }
        }
        self.m().date_cache = date_cache;
    }

    pub unsafe fn increase_date_cache_stamp_and_invalidate_protector(&self) {
        // There's no need to update stamp and invalidate the protector since there
        // were no JSDate instances created yet and thus such a configuration change
        // is not observable anyway.
        if self.isolate_data_mut().is_date_cache_used == 0 {
            return;
        }
        if self.isolate_data_mut().date_cache_stamp < Smi::MAX_VALUE {
            let p = self.isolate_data_mut().date_cache_stamp.p();
            *p.m() = (*p).wrapping_add(1);
        } else {
            self.isolate_data_mut().m().date_cache_stamp = 1;
        }
        if Protectors::is_no_date_time_configuration_change_intact(self.p()) {
            Protectors::invalidate_no_date_time_configuration_change(self.p());
        }
    }

    pub unsafe fn is_array_or_object_or_string_prototype(&self, object: Tagged<JSObject>) -> KnownPrototype {
        let metamap = object.map().map();
        let native_context = metamap.native_context();
        if native_context.initial_object_prototype().base.base.eq(object.base.base) {
            return KnownPrototype::Object;
        } else if native_context.initial_array_prototype().base.base.eq(object.base.base) {
            return KnownPrototype::Array;
        } else if native_context.initial_string_prototype().base.base.eq(object.base.base) {
            return KnownPrototype::String;
        }
        KnownPrototype::None
    }

    pub unsafe fn is_in_creation_context(&self, object: Tagged<JSObject>, index: u32) -> bool {
        let metamap = object.map().map();
        // Filter out native-context independent objects.
        if metamap.base.base.eq(ReadOnlyRoots::from_isolate(self.p()).meta_map().base.base.base) {
            return false;
        }
        let native_context = metamap.native_context();
        native_context.get_no_cell(index as i32).eq(object.base.base)
    }

    /// On intent to set an element in object, make sure that appropriate
    /// notifications occur if the set is on the elements of the array or
    /// object prototype. Also ensure that changes to prototype chain between
    /// Array and Object fire notifications.
    pub unsafe fn update_no_elements_protector_on_set_element(&self, object: DirectHandle<JSObject>) {
        if !object.map().is_prototype_map() {
            return;
        }
        if !Protectors::is_no_elements_intact(self.p()) {
            return;
        }
        let obj_type = self.is_array_or_object_or_string_prototype(object.deref());
        if matches!(obj_type, KnownPrototype::None) {
            return;
        }
        if matches!(obj_type, KnownPrototype::Object) {
            self.count_usage(UseCounterFeature::ObjectPrototypeHasElements);
        } else if matches!(obj_type, KnownPrototype::Array) {
            self.count_usage(UseCounterFeature::ArrayPrototypeHasElements);
        }
        Protectors::invalidate_no_elements(self.p());
    }

    pub unsafe fn update_protectors_on_set_prototype(
        &self,
        object: DirectHandle<JSObject>,
        new_prototype: DirectHandle<Object, Handle<Object>>,
    ) {
        self.update_no_elements_protector_on_set_prototype(object);
        self.update_typed_array_species_lookup_chain_protector_on_set_prototype(object);
        self.update_number_string_not_regexp_like_protector_on_set_prototype(object);
        self.update_string_wrapper_to_primitive_protector_on_set_prototype(object, new_prototype);
    }

    pub unsafe fn update_typed_array_species_lookup_chain_protector_on_set_prototype(
        &self,
        object: DirectHandle<JSObject>,
    ) {
        // Setting the __proto__ of TypedArray constructor could change TypedArray's
        // @@species. So we need to invalidate the @@species protector.
        if heap_object::is_typed_array_constructor(object.deref().base)
            && Protectors::is_typed_array_species_lookup_chain_intact(self.p())
        {
            Protectors::invalidate_typed_array_species_lookup_chain(self.p());
        }
    }

    pub unsafe fn update_number_string_not_regexp_like_protector_on_set_prototype(
        &self,
        object: DirectHandle<JSObject>,
    ) {
        if !Protectors::is_number_string_not_regexp_like_intact(self.p()) {
            return;
        }
        // We need to protect the prototype chain of `Number.prototype` and
        // `String.prototype`.
        // Since `Object.prototype.__proto__` is not writable, we can assume it
        // doesn't occur here. We detect `Number.prototype` and `String.prototype` by
        // checking for a prototype that is a JSPrimitiveWrapper. This is a safe
        // approximation. Using JSPrimitiveWrapper as prototype should be
        // sufficiently rare.
        // DCHECK(!is_js_object_prototype(*object));
        if object.map().is_prototype_map() && is_js_primitive_wrapper_heap_object(object.deref().base) {
            Protectors::invalidate_number_string_not_regexp_like(self.p());
        }
    }

    pub unsafe fn update_string_wrapper_to_primitive_protector_on_set_prototype(
        &self,
        object: DirectHandle<JSObject>,
        new_prototype: DirectHandle<Object, Handle<Object>>,
    ) {
        if !Protectors::is_string_wrapper_to_primitive_intact(self.p()) {
            return;
        }
        // We can have a custom @@toPrimitive on a string wrapper also if we subclass
        // String and the subclass (or one of its subclasses) defines its own
        // @@toPrimitive. Thus we invalidate the protector whenever we detect
        // subclassing String - it should be reasonably rare.
        if is_string_wrapper_heap_object(object.deref().base) || is_string_wrapper(new_prototype.deref_object()) {
            Protectors::invalidate_string_wrapper_to_primitive(self.p());
        }
    }
}

pub unsafe fn ensure_rng_exists(rng: Ptr<Ptr<RandomNumberGenerator>>, seed: i32) -> Ptr<RandomNumberGenerator> {
    if (*rng).is_null() {
        if seed != 0 {
            let p = rt::operator_new(size_of::<RandomNumberGenerator>()).cast::<RandomNumberGenerator>();
            p.construct_with_seed(seed as isize);
            *rng.m() = p;
        } else {
            let p = rt::operator_new(size_of::<RandomNumberGenerator>()).cast::<RandomNumberGenerator>();
            p.construct();
            *rng.m() = p;
        }
    }
    *rng
}

impl Isolate {
    pub unsafe fn random_number_generator(&self) -> Ptr<RandomNumberGenerator> {
        // TODO(bmeurer) Initialized lazily because it depends on flags; can
        // be fixed once the default isolate cleanup is done.
        ensure_rng_exists(self.random_number_generator.p(), V8_FLAGS.random_seed.to_value())
    }

    pub unsafe fn fuzzer_rng(&self) -> Ptr<RandomNumberGenerator> {
        if self.fuzzer_rng.is_null() {
            let mut seed = V8_FLAGS.fuzzer_random_seed.to_value() as isize;
            if seed == 0 {
                seed = self.random_number_generator().initial_seed();
            }
            let p = rt::operator_new(size_of::<RandomNumberGenerator>()).cast::<RandomNumberGenerator>();
            p.construct_with_seed(seed);
            self.m().fuzzer_rng = p;
        }
        self.fuzzer_rng
    }

    pub unsafe fn set_stack_size(&self, v: usize) {
        self.m().stack_size = v;
        // During early isolate initialization (inside v8::Isolate::Initialize),
        // set_stack_size is called before Isolate::Init allocates the first central
        // Wasm stack. When that happens, wasm_stacks() is empty. Skip the bounds
        // update since the central stack will query stack_size() upon creation.
        if !self.wasm_stacks().empty() {
            self.wasm_stacks().index_mut(0).update_central_stack_limit(self.p());
        }
    }

    /// Generates a random number that is non-zero when masked
    /// with the provided mask.
    pub unsafe fn generate_identity_hash(&self, mask: u32) -> i32 {
        let mut hash: i32 = 0;
        let mut attempts: i32 = 0;
        loop {
            hash = self.random_number_generator().next_int() & mask as i32;
            if !(hash == 0 && {
                let v = attempts;
                attempts = v.wrapping_add(1);
                v
            } < 30)
            {
                break;
            }
        }
        if hash != 0 { hash } else { 1 }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn symbol_for(
        &self,
        dictionary_index: RootIndex,
        name: Handle_2<crate::src::objects::string::String>,
        private_symbol: bool,
    ) -> DirectHandle<Symbol> {
        let key = <DirectHandle<crate::src::objects::string::String>>::from_handle(
            self.factory().internalize_string_string(name),
        );
        let mut dictionary = cast::<RegisteredSymbolTable, Object, _, Handle_2<RegisteredSymbolTable>>(
            self.root_handle(dictionary_index),
        );
        let entry = dictionary.find_entry::<Self, DirectHandle<crate::src::objects::string::String>, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE }, { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX }, { RegisteredSymbolTableShape::MATCH_NEEDS_HOLE_CHECK }, RegisteredSymbolTableShape, RegisteredSymbolTableShape>(self.p(), key);
        let symbol: DirectHandle<Symbol>;
        if entry.is_not_found() {
            symbol = <DirectHandle<Symbol>>::from_handle(if private_symbol {
                self.factory().new_private_symbol(AllocationType::Old)
            } else {
                self.factory().new_symbol(AllocationType::Old)
            });
            symbol.set_description(TaggedUnion::from_tagged(key.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            dictionary = RegisteredSymbolTable::add(self.p(), dictionary, key, symbol);
            match dictionary_index {
                RootIndex::PublicSymbolTable => {
                    symbol.set_is_in_public_symbol_table(true);
                    self.heap_mut().set_public_symbol_table(dictionary.deref());
                }
                RootIndex::ApiSymbolTable => {
                    self.heap_mut().set_api_symbol_table(dictionary.deref());
                }
                RootIndex::ApiPrivateSymbolTable => {
                    self.heap_mut().set_api_private_symbol_table(dictionary.deref());
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            symbol = <DirectHandle<Symbol>>::with_object(
                cast::<Symbol, Object, _, Tagged<Symbol>>(dictionary.value_at(entry)),
                self.p(),
            );
        }
        symbol
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_before_call_entered_callback(&self, callback: Option<unsafe fn(*mut v8_isolate::Isolate)>) {
        let pos = find_wrap_iter(
            self.before_call_entered_callbacks.begin_mut(),
            self.before_call_entered_callbacks.end_mut(),
            callback.p(),
        );
        if !eq_wrap_iter(pos, self.before_call_entered_callbacks.end_mut()) {
            return;
        }
        self.before_call_entered_callbacks.push_back_copy(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_before_call_entered_callback(&self, callback: Option<unsafe fn(*mut v8_isolate::Isolate)>) {
        let pos = find_wrap_iter(
            self.before_call_entered_callbacks.begin_mut(),
            self.before_call_entered_callbacks.end_mut(),
            callback.p(),
        );
        if eq_wrap_iter(pos, self.before_call_entered_callbacks.end_mut()) {
            return;
        }
        self.before_call_entered_callbacks.erase_ptr(__wrap_iter::from_ptr(pos));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_call_completed_callback(&self, callback: Option<unsafe fn(*mut v8_isolate::Isolate)>) {
        let pos = find_wrap_iter(
            self.call_completed_callbacks.begin_mut(),
            self.call_completed_callbacks.end_mut(),
            callback.p(),
        );
        if !eq_wrap_iter(pos, self.call_completed_callbacks.end_mut()) {
            return;
        }
        self.call_completed_callbacks.push_back_copy(callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_call_completed_callback(&self, callback: Option<unsafe fn(*mut v8_isolate::Isolate)>) {
        let pos = find_wrap_iter(
            self.call_completed_callbacks.begin_mut(),
            self.call_completed_callbacks.end_mut(),
            callback.p(),
        );
        if eq_wrap_iter(pos, self.call_completed_callbacks.end_mut()) {
            return;
        }
        self.call_completed_callbacks.erase_ptr(__wrap_iter::from_ptr(pos));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn fire_call_completed_callback_internal(&self, microtask_queue: Ptr<MicrotaskQueue>) {
        rt::dcheck!(self.thread_local_top_mut().call_depth_is_zero());
        let perform_checkpoint = !microtask_queue.is_null()
            && matches!(microtask_queue.microtasks_policy(), MicrotasksPolicy::Auto)
            && !self.is_execution_terminating();
        let isolate = self.p().cast::<v8_isolate::Isolate>();
        if perform_checkpoint {
            microtask_queue.perform_checkpoint(isolate);
        }
        if self.call_completed_callbacks.empty() {
            return;
        }
        // Fire callbacks.  Increase call depth to prevent recursive callbacks.
        rt::object!(suppress = SuppressMicrotaskExecutionScope::construct(isolate, Ptr::null()));
        rt::scoped!(
            vector<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>,
            callbacks = vector::new_copy(self.call_completed_callbacks.p())
        );
        for callback in rt::each(callbacks.begin_mut().__i, callbacks.end_mut().__i) {
            rt::known(*callback)(self.p().raw() as *mut v8_isolate::Isolate);
        }
    }

    pub unsafe fn wasm_init_jspi_feature(&self) {
        if FlagValues::WASM_JITLESS.to_value() {
            return;
        }
        if self.isolate_data.active_suspender().base.is_null() {
            // DCHECK_EQ(wasm_stacks().size(), 1);
            // Add a sentinel active suspender object to represent the
            // initial stack. This ensures that other suspenders created via
            // JSPI always have a parent to suspend to.
            let _scope = rt::scoped(HandleScope::new(self.p()));
            let suspender = self.factory().new_wasm_suspender_object();
            self.isolate_data.set_active_suspender(suspender.deref());
        }
    }

    pub unsafe fn update_promise_hook_protector(&self) {
        if Protectors::is_promise_hook_intact(self.p()) {
            let _scope = rt::scoped(HandleScope::new(self.p()));
            Protectors::invalidate_promise_hook(self.p());
        }
    }

    pub unsafe fn promise_hook_state_updated(&self) {
        self.m().promise_hook_flags = (self.promise_hook_flags & <BitField<bool, 0, 1>>::MASK_BOOL)
            | <BitField<bool, 1, 1>>::encode::<{ BIT_FIELD_SHIFT_1 }>(self.promise_hook.is_some())
            | <BitField<bool, 2, 1>>::encode::<{ BIT_FIELD_SHIFT_2 }>(!self.async_event_delegate.is_null())
            | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(self.debug().is_active());
        if self.promise_hook_flags != 0 {
            self.update_promise_hook_protector();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn new_rejected_promise(
    isolate: Ptr<Isolate>,
    api_context: Local<Context>,
    exception: DirectHandle<Object, Handle<Object>>,
) -> MaybeDirectHandle<JSPromise> {
    let mut resolver = Local::<PromiseResolver>::new();
    if !PromiseResolver::make(api_context).to_local(resolver.p()) {
        rt::dcheck!(isolate.has_exception());
        return MaybeDirectHandle::<JSPromise>::new();
    }
    if resolver.reject(api_context, Utils::to_local_object(exception)).is_empty() {
        return MaybeDirectHandle::<JSPromise>::new();
    }
    let promise = resolver.get_promise();
    MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_promise(promise.deref()))
}

impl Isolate {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_host_import_module_dynamically_callback(
        &self,
        maybe_referrer: MaybeDirectHandle<Script>,
        specifier: Handle<Object>,
        phase: ModuleImportPhase,
        maybe_import_options_argument: MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<JSPromise> {
        rt::dcheck!(!self.is_execution_terminating());
        let api_context = Utils::to_local::<NativeContext, _, Context>(self.native_context());
        match phase {
            ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                if self.host_import_module_dynamically_callback.is_none()
                    && self.host_import_module_with_phase_dynamically_callback.is_none()
                {
                    let exception = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(
                        self.factory().new_error_js_function_js_function(
                            DirectHandle::from_handle(self.error_function()),
                            MessageTemplate::Unsupported,
                        ),
                    );
                    return new_rejected_promise(self.p(), api_context, exception);
                }
            }
            ModuleImportPhase::Source => {
                if self.host_import_module_with_phase_dynamically_callback.is_none() {
                    let exception = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(
                        self.factory().new_error_js_function_js_function(
                            DirectHandle::from_handle(self.error_function()),
                            MessageTemplate::Unsupported,
                        ),
                    );
                    return new_rejected_promise(self.p(), api_context, exception);
                }
            }
        }
        let mut specifier_str = <DirectHandle<crate::src::objects::string::String>>::new();
        let maybe_specifier =
            MaybeDirectHandle::from_maybe_handle(Object::to_string_object_handle(self.p(), specifier));
        if !maybe_specifier.to_handle(specifier_str.p()) {
            if self.is_execution_terminating() {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(self.exception(), self.p());
            self.clear_exception();
            return new_rejected_promise(self.p(), api_context, exception);
        }
        rt::dcheck!(!self.has_exception());
        let mut promise = Local::<Promise>::new();
        let mut import_attributes_array = <DirectHandle<FixedArray>>::new();
        if !self
            .get_import_attributes_from_argument(maybe_import_options_argument)
            .to_handle(import_attributes_array.p())
        {
            if self.is_execution_terminating() {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object, Handle<Object>>::with_object_object(self.exception(), self.p());
            self.clear_exception();
            return new_rejected_promise(self.p(), api_context, exception);
        }
        let host_defined_options: DirectHandle<FixedArray>;
        let resource_name: DirectHandle<Object, Handle<Object>>;
        if maybe_referrer.is_null() {
            host_defined_options = <DirectHandle<FixedArray>>::from_handle(self.factory().empty_fixed_array());
            resource_name = DirectHandle::<Object, Handle<Object>>::from_handle_null(self.factory().null_value());
        } else {
            let referrer = maybe_referrer.to_handle_checked();
            host_defined_options =
                direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(referrer.host_defined_options(), self.p());
            resource_name = direct_handle_tagged::<Object, _, Handle<Object>>(referrer.name(), self.p());
        }
        match phase {
            ModuleImportPhase::Evaluation => {
                // TODO(42204365): Deprecate host_import_module_dynamically_callback once
                // host_import_module_with_phase_dynamically_callback is stable.
                if self.host_import_module_with_phase_dynamically_callback.is_some() {
                    if !rt::known(self.host_import_module_with_phase_dynamically_callback)(
                        rt::same_bytes(api_context),
                        rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                            DirectHandle::from_direct_handle_fixed_array(host_defined_options),
                        ))),
                        rt::same_bytes(Utils::to_local_object(resource_name)),
                        rt::same_bytes(Utils::to_local_string(specifier_str)),
                        phase as i32,
                        rt::same_bytes(to_api_handle::<v8_data::FixedArray>(
                            DirectHandle::from_direct_handle_fixed_array(import_attributes_array),
                        )),
                    )
                    .to_local(promise.p())
                    {
                        rt::dcheck!(self.has_exception());
                        return MaybeDirectHandle::<JSPromise>::new();
                    }
                } else if !rt::known(self.host_import_module_dynamically_callback)(
                    rt::same_bytes(api_context),
                    rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                        DirectHandle::from_direct_handle_fixed_array(host_defined_options),
                    ))),
                    rt::same_bytes(Utils::to_local_object(resource_name)),
                    rt::same_bytes(Utils::to_local_string(specifier_str)),
                    rt::same_bytes(to_api_handle::<v8_data::FixedArray>(DirectHandle::from_direct_handle_fixed_array(
                        import_attributes_array,
                    ))),
                )
                .to_local(promise.p())
                {
                    rt::dcheck!(self.has_exception());
                    return MaybeDirectHandle::<JSPromise>::new();
                }
            }
            ModuleImportPhase::Defer | ModuleImportPhase::Source => {
                check!(
                    V8_FLAGS.js_source_phase_imports.to_value() || V8_FLAGS.js_defer_import_eval.to_value(),
                    c"v8_flags.js_source_phase_imports || v8_flags.js_defer_import_eval"
                );
                rt::check!(
                    self.host_import_module_with_phase_dynamically_callback.is_some(),
                    v8_fatal,
                    c"(host_import_module_with_phase_dynamically_callback_) != nullptr"
                );
                if !rt::known(self.host_import_module_with_phase_dynamically_callback)(
                    rt::same_bytes(api_context),
                    rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                        DirectHandle::from_direct_handle_fixed_array(host_defined_options),
                    ))),
                    rt::same_bytes(Utils::to_local_object(resource_name)),
                    rt::same_bytes(Utils::to_local_string(specifier_str)),
                    phase as i32,
                    rt::same_bytes(to_api_handle::<v8_data::FixedArray>(DirectHandle::from_direct_handle_fixed_array(
                        import_attributes_array,
                    ))),
                )
                .to_local(promise.p())
                {
                    rt::dcheck!(self.has_exception());
                    return MaybeDirectHandle::<JSPromise>::new();
                }
            }
        }
        MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_promise(promise.deref()))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Helper function for run_host_import_module_dynamically_callback.
    /// Unpacks import attributes, if present, from the second argument to dynamic
    /// import() and returns them in a FixedArray, sorted by code point order of
    /// the keys, in the form [key1, value1, key2, value2, ...]. Returns an empty
    /// MaybeHandle if an error was thrown.  In this case, the host callback should
    /// not be called and instead the caller should use the exception to
    /// reject the import() call's Promise.
    pub unsafe fn get_import_attributes_from_argument(
        &self,
        maybe_import_options_argument: MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<FixedArray> {
        let mut import_attributes_array = <DirectHandle<FixedArray>>::from_handle(self.factory().empty_fixed_array());
        let mut import_options_argument = DirectHandle::<Object, Handle<Object>>::new();
        if !maybe_import_options_argument.to_handle_direct_handle_ptr(import_options_argument.p())
            || is_undefined_object(import_options_argument.deref_object())
        {
            return MaybeDirectHandle::from_direct_handle(import_attributes_array);
        }
        // The parser shouldn't have allowed the second argument to import() if
        // the flag wasn't enabled.
        // DCHECK(v8_flags.harmony_import_attributes);
        if !is_js_receiver(import_options_argument.deref_object()) {
            self.throw(
                TaggedObject::from_tagged_impl(
                    self.factory().new_type_error(MessageTemplate::NonObjectImportArgument).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        let import_options_argument_receiver =
            cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(import_options_argument);
        let mut import_attributes_object = DirectHandle::<Object, Handle<Object>>::new();
        if V8_FLAGS.harmony_import_attributes.to_value() {
            let with_key = <DirectHandle<Name>>::from_handle_internalized_string(self.factory().with_string());
            if !JSReceiver::get_property(self.p(), import_options_argument_receiver, with_key)
                .to_handle_direct_handle_direct_handle_ptr(import_attributes_object.p())
            {
                // This can happen if the property has a getter function that throws
                // an error.
                return MaybeDirectHandle::new();
            }
        }
        // If there is no 'with' option in the options bag, it's not an error. Just do
        // the import() as if no attributes were provided.
        if is_undefined_object(import_attributes_object.deref_object()) {
            return MaybeDirectHandle::from_direct_handle(import_attributes_array);
        }
        if !is_js_receiver(import_attributes_object.deref_object()) {
            self.throw(
                TaggedObject::from_tagged_impl(
                    self.factory().new_type_error(MessageTemplate::NonObjectAttributesOption).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        let import_attributes_object_receiver =
            cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(import_attributes_object);
        let mut attribute_keys = <DirectHandle<FixedArray>>::new();
        if !KeyAccumulator::get_keys_isolate(
            self.p(),
            import_attributes_object_receiver,
            KeyCollectionMode::OwnOnly,
            ENUMERABLE_STRINGS,
            GetKeysConversion::ConvertToString,
            false,
            false,
        )
        .to_handle_direct_handle(attribute_keys.p())
        {
            // This happens if the attributes object is a Proxy whose ownKeys() or
            // getOwnPropertyDescriptor() trap throws.
            return MaybeDirectHandle::new();
        }
        let mut has_non_string_attribute = false;
        // The attributes will be passed to the host in the form: [key1,
        // value1, key2, value2, ...].
        let attribute_entry_size_for_dynamic_import: u32 = 2;
        let attributes_keys_len = *Ptr::to(&mut attribute_keys.ulength()).value_move();
        import_attributes_array = <DirectHandle<FixedArray>>::from_handle(self.factory().new_fixed_array(
            attributes_keys_len.wrapping_mul(attribute_entry_size_for_dynamic_import),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..attributes_keys_len {
            let attribute_key = <DirectHandle<crate::src::objects::string::String>>::with_object(
                cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(
                    attribute_keys.get(i),
                ),
                self.p(),
            );
            let mut attribute_value = DirectHandle::<Object, Handle<Object>>::new();
            if !Object::get_property_or_element(
                self.p(),
                DirectHandle::from_direct_handle_js_receiver(import_attributes_object_receiver),
                DirectHandle::from_direct_handle(attribute_key),
            )
            .to_handle_direct_handle_direct_handle_ptr(attribute_value.p())
            {
                // This can happen if the property has a getter function that throws
                // an error.
                return MaybeDirectHandle::new();
            }
            if !is_string(attribute_value.deref_object()) {
                has_non_string_attribute = true;
            }
            import_attributes_array.set_value(
                i.wrapping_mul(attribute_entry_size_for_dynamic_import),
                TaggedObject::from_tagged_impl(attribute_key.deref().base.base),
                DEFAULT_MODE,
            );
            import_attributes_array.set_value(
                i.wrapping_mul(attribute_entry_size_for_dynamic_import).wrapping_add(1),
                attribute_value.deref_object(),
                DEFAULT_MODE,
            );
        }
        if has_non_string_attribute {
            self.throw(
                TaggedObject::from_tagged_impl(
                    self.factory().new_type_error(MessageTemplate::NonStringImportAttributeValue).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(import_attributes_array)
    }

    pub unsafe fn clear_kept_objects(&self) { self.heap_mut().clear_kept_objects(); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_import_module_dynamically_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize, usize, usize) -> MaybeLocal<Promise>>,
    ) {
        self.m().host_import_module_dynamically_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_import_module_with_phase_dynamically_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize, usize, i32, usize) -> MaybeLocal<Promise>>,
    ) {
        self.m().host_import_module_with_phase_dynamically_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_host_initialize_import_meta_object_callback(
        &self,
        module: DirectHandle<SourceTextModule>,
    ) -> MaybeHandle<JSObject> {
        check!(
            is_the_hole_tagged(module.import_meta(ACQUIRE_LOAD).base),
            c"IsTheHole(module->import_meta(kAcquireLoad))"
        );
        let import_meta = self.factory().new_js_object_with_null_proto();
        if self.host_initialize_import_meta_object_callback.is_some() {
            let api_context = Utils::to_local::<NativeContext, _, Context>(self.native_context());
            rt::known(self.host_initialize_import_meta_object_callback)(
                rt::same_bytes(api_context),
                rt::same_bytes(Utils::to_local_module(cast::<Module, SourceTextModule, _, _>(module))),
                rt::same_bytes(Local::cast_2(Utils::to_local::<JSObject, _, v8_object::Object>(import_meta))),
            );
            if self.has_exception() {
                return MaybeHandle::new();
            }
        }
        MaybeHandle::from_handle(import_meta)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_initialize_import_meta_object_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize)>,
    ) {
        self.m().host_initialize_import_meta_object_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_create_shadow_realm_context_callback(
        &self,
        callback: Option<unsafe fn(usize) -> MaybeLocal<Context>>,
    ) {
        self.m().host_create_shadow_realm_context_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_host_create_shadow_realm_context_callback(&self) -> MaybeDirectHandle<NativeContext> {
        if self.host_create_shadow_realm_context_callback.is_none() {
            let exception = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(
                self.factory().new_error_js_function_js_function(
                    DirectHandle::from_handle(self.error_function()),
                    MessageTemplate::Unsupported,
                ),
            );
            self.throw(exception.deref_object(), Ptr::null(), false);
            return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        let api_context = Utils::to_local::<NativeContext, _, Context>(self.native_context());
        let mut shadow_realm_context = Local::<Context>::new();
        if !rt::known(self.host_create_shadow_realm_context_callback)(rt::same_bytes(api_context))
            .to_local(shadow_realm_context.p())
        {
            rt::dcheck!(self.has_exception());
            return MaybeDirectHandle::<NativeContext>::new();
        }
        let shadow_realm_context_handle = <DirectHandle<contexts::Context>>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(shadow_realm_context.deref()),
        );
        // DCHECK(IsNativeContext(*shadow_realm_context_handle));
        shadow_realm_context_handle.set_scope_info(
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.p()).shadow_realm_scope_info()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(cast::<NativeContext, contexts::Context, _, DirectHandle<NativeContext>>(
            shadow_realm_context_handle,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_prepare_stack_trace_callback(
        &self,
        context: DirectHandle<NativeContext>,
        error: DirectHandle<JSObject>,
        sites: DirectHandle<JSArray>,
    ) -> MaybeDirectHandle<Object> {
        let api_context = Utils::to_local_native_context(context);
        let mut stack = Local::<Value>::new();
        if !rt::known(self.prepare_stack_trace_callback)(
            rt::same_bytes(api_context),
            rt::same_bytes(Local::<Value>::from_local_object(Utils::to_local_js_object(error))),
            rt::same_bytes(Utils::to_local_js_array(sites)),
        )
        .to_local(stack.p())
        {
            rt::dcheck!(self.has_exception());
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::from_direct_handle_2(Utils::open_direct_handle_data(stack.deref().cast()))
    }

    pub unsafe fn is_js_api_wrapper_native_error(&self, obj: DirectHandle<JSReceiver>) -> bool {
        self.is_js_api_wrapper_native_error_callback.is_some()
            && rt::known(self.is_js_api_wrapper_native_error_callback)(
                self.p().raw() as *mut v8_isolate::Isolate,
                rt::same_bytes(Utils::to_local_js_receiver(obj)),
            )
    }

    pub unsafe fn lookup_or_add_externally_compiled_filename(&self, filename: Ptr<i8>) -> i32 {
        if !self.embedded_file_writer.is_null() {
            return self.embedded_file_writer.lookup_or_add_externally_compiled_filename(filename);
        }
        0
    }

    pub unsafe fn get_externally_compiled_filename(&self, index: i32) -> Ptr<i8> {
        if !self.embedded_file_writer.is_null() {
            return self.embedded_file_writer.get_externally_compiled_filename(index);
        }
        Ptr::new(rt::EMPTY.as_ptr())
    }

    pub unsafe fn get_externally_compiled_filename_count(&self) -> i32 {
        if !self.embedded_file_writer.is_null() {
            return self.embedded_file_writer.get_externally_compiled_filename_count();
        }
        0
    }

    /// prepare_builtin_source_position_map is necessary in order to preserve the
    /// builtin source positions before the corresponding code objects are
    /// replaced with trampolines. Those source positions are used to
    /// annotate the builtin blob with debugging information.
    pub unsafe fn prepare_builtin_source_position_map(&self) {
        if !self.embedded_file_writer.is_null() {
            self.embedded_file_writer.prepare_builtin_source_position_map(self.builtins());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_prepare_stack_trace_callback(
        &self,
        callback: Option<unsafe fn(usize, usize, usize) -> MaybeLocal<Value>>,
    ) {
        self.m().prepare_stack_trace_callback = callback;
    }

    pub unsafe fn has_prepare_stack_trace_callback(&self) -> bool { self.prepare_stack_trace_callback.is_some() }

    #[cfg(not(feature = "libv8.so"))]
    /// Deprecated - to be deleted once embedders migrate to
    /// v8::V8::set_crash_key_callbacks.
    pub unsafe fn set_crash_key_string_callbacks(
        &self,
        allocate_callback: Ptr<function_4<*const i8, i32, *mut rt::c_void>>,
        set_callback: Ptr<function_5<*const __policy_storage, *mut rt::c_void, *mut string_view>>,
    ) {
        self.allocate_crash_key_string_callback.assign(allocate_callback);
        self.set_crash_key_string_callback.assign(set_callback);
    }

    pub unsafe fn has_crash_key_string_callbacks(&self) -> bool {
        if V8::has_crash_key_callbacks() {
            return true;
        }
        // DCHECK_EQ(static_cast<bool>(allocate_crash_key_string_callback),
        //     static_cast<bool>(set_crash_key_string_callback));
        self.allocate_crash_key_string_callback.to_bool()
    }

    pub unsafe fn allocate_crash_key_string(&self, key: Ptr<i8>, size: CrashKeySize) -> Ptr<rt::c_void> {
        if V8::has_crash_key_callbacks() {
            return V8::allocate_crash_key(key, size);
        }
        check!(self.has_crash_key_string_callbacks(), c"HasCrashKeyStringCallbacks()");
        self.allocate_crash_key_string_callback.call(key, size)
    }

    pub unsafe fn add_crash_key_string(&self, key: Ptr<i8>, size: CrashKeySize, value: string_view) -> Ptr<rt::c_void> {
        let crash_key = self.allocate_crash_key_string(key, size);
        self.set_crash_key_string(crash_key, value);
        crash_key
    }

    pub unsafe fn set_crash_key_string(&self, key: Ptr<rt::c_void>, value: string_view) {
        if key.is_null() {
            return;
        }
        if V8::has_crash_key_callbacks() {
            V8::set_crash_key(key, value);
            return;
        }
        if !self.set_crash_key_string_callback.to_bool() {
            return;
        }
        self.set_crash_key_string_callback.call_3(key, value);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_release_cpp_heap_callback(&self, callback: Option<unsafe fn(usize)>) {
        self.m().release_cpp_heap_callback = callback;
    }

    pub unsafe fn run_release_cpp_heap_callback(&self, mut cpp_heap: unique_ptr<CppHeap, default_delete<CppHeap>>) {
        let _cpp_heap = rt::guard(cpp_heap.p());
        if self.release_cpp_heap_callback.is_some() {
            // Invalidate the isolate alive token, as the CppHeap will continue to exist
            // after the isolate is destroyed.
            cpp_heap::CppHeap::from(cpp_heap.get()).invalidate_isolate_alive_token();
            rt::known(self.release_cpp_heap_callback)(rt::same_bytes(unique_ptr::new_move(cpp_heap.p())));
        }
    }

    pub unsafe fn cpp_heap_isolate_alive_token(&self) -> shared_ptr<bool> {
        cpp_heap::CppHeap::from(self.heap.cpp_heap()).isolate_alive_token()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_promise_hook(&self, hook: Option<unsafe fn(i32, usize, usize)>) {
        self.m().promise_hook = hook;
        self.promise_hook_state_updated();
    }

    pub unsafe fn run_all_promise_hooks(
        &self,
        type_: PromiseHookType,
        promise: DirectHandle<JSPromise>,
        parent: DirectHandle<Object, Handle<Object>>,
    ) {
        if self.has_isolate_promise_hooks() || self.has_async_event_delegate() {
            self.run_promise_hook(type_, promise, parent);
        }
    }

    pub unsafe fn run_promise_hook(
        &self,
        type_: PromiseHookType,
        promise: DirectHandle<JSPromise>,
        parent: DirectHandle<Object, Handle<Object>>,
    ) {
        if !self.has_isolate_promise_hooks() {
            return;
        }
        rt::dcheck!(self.promise_hook.is_some());
        rt::known(self.promise_hook)(
            type_ as i32,
            rt::same_bytes(Utils::to_local_js_promise(promise)),
            rt::same_bytes(Utils::to_local_object(parent)),
        );
    }

    /// Async function and promise instrumentation support.
    pub unsafe fn on_async_function_suspended(
        &self,
        promise: DirectHandle<JSPromise>,
        parent: DirectHandle<JSPromise>,
        skip_frame_count: i32,
    ) {
        // DCHECK(!promise->has_async_task_id());
        self.run_all_promise_hooks(PromiseHookType::Init, promise, DirectHandle::from_direct_handle_js_promise(parent));
        if self.has_async_event_delegate() {
            rt::dcheck!(!self.async_event_delegate.is_null());
            self.m().current_async_task_id = JSPromise::get_next_async_task_id(self.current_async_task_id);
            promise.set_async_task_id(self.current_async_task_id);
            self.async_event_delegate.async_event_occurred(
                DebugAsyncActionType::DebugAwait,
                promise.async_task_id() as i32,
                false,
                skip_frame_count,
            );
        }
    }

    pub unsafe fn on_promise_then(&self, promise: DirectHandle<JSPromise>) {
        if !self.has_async_event_delegate() {
            return;
        }
        let mut action_type = nothing::<DebugAsyncActionType>();
        rt::local!(frame_it = JavaScriptStackFrameIterator::construct(self.p()));
        while !frame_it.done() {
            {
                rt::scoped!(VectorSharedFunctionInfoHandle, infos = VectorSharedFunctionInfoHandle::new());
                frame_it.frame().get_functions_handle(infos.p());
                let range = reversed(infos.p());
                let begin = range.begin_2();
                let end = range.end_2();
                while ne_ptr___wrap_iter(begin, end) {
                    'next: {
                        let info = <DirectHandle<SharedFunctionInfo>>::from_handle(*begin.deref());
                        if info.has_builtin_id() {
                            // We should not report PromiseThen and PromiseCatch which is called
                            // indirectly, e.g. Promise.all calls Promise.then internally.
                            match info.builtin_id() {
                                builtin::PromisePrototypeCatch => {
                                    action_type = just(DebugAsyncActionType::DebugPromiseCatch);
                                    break 'next;
                                }
                                builtin::PromisePrototypeFinally => {
                                    action_type = just(DebugAsyncActionType::DebugPromiseFinally);
                                    break 'next;
                                }
                                builtin::PromisePrototypeThen => {
                                    action_type = just(DebugAsyncActionType::DebugPromiseThen);
                                    break 'next;
                                }
                                _ => return,
                            }
                        }
                        if info.is_user_java_script() && action_type.is_just() {
                            // DCHECK(!promise->has_async_task_id());
                            self.m().current_async_task_id =
                                JSPromise::get_next_async_task_id(self.current_async_task_id);
                            promise.set_async_task_id(self.current_async_task_id);
                            let dont_skip_frames: i32 = 0;
                            self.async_event_delegate.async_event_occurred(
                                action_type.from_just(),
                                promise.async_task_id() as i32,
                                self.debug().is_blackboxed(info),
                                dont_skip_frames,
                            );
                        }
                        return;
                    }
                    begin.inc();
                }
            }
            frame_it.advance();
        }
    }

    pub unsafe fn on_promise_before(&self, promise: DirectHandle<JSPromise>) {
        self.run_promise_hook(
            PromiseHookType::Before,
            promise,
            DirectHandle::from_handle_undefined(self.factory().undefined_value()),
        );
        if self.has_async_event_delegate() {
            if promise.has_async_task_id() {
                let dont_skip_frames: i32 = 0;
                self.async_event_delegate.async_event_occurred(
                    DebugAsyncActionType::DebugWillHandle,
                    promise.async_task_id() as i32,
                    false,
                    dont_skip_frames,
                );
            }
        }
    }

    pub unsafe fn on_promise_after(&self, promise: DirectHandle<JSPromise>) {
        self.run_promise_hook(
            PromiseHookType::After,
            promise,
            DirectHandle::from_handle_undefined(self.factory().undefined_value()),
        );
        if self.has_async_event_delegate() {
            if promise.has_async_task_id() {
                let dont_skip_frames: i32 = 0;
                self.async_event_delegate.async_event_occurred(
                    DebugAsyncActionType::DebugDidHandle,
                    promise.async_task_id() as i32,
                    false,
                    dont_skip_frames,
                );
            }
        }
    }

    pub unsafe fn on_stack_trace_captured(&self, stack_trace: DirectHandle<StackTraceInfo>) {
        if self.has_async_event_delegate() {
            let dont_skip_frames: i32 = 0;
            self.async_event_delegate.async_event_occurred(
                DebugAsyncActionType::DebugStackTraceCaptured,
                stack_trace.id(),
                false,
                dont_skip_frames,
            );
        }
    }

    pub unsafe fn on_termination_during_run_microtasks(&self) {
        rt::dcheck!(self.is_execution_terminating());
        // This performs cleanup for when run_microtasks (in
        // builtins-microtask-queue-gen.cc) is aborted via a termination exception.
        // This has to be kept in sync with the code in said file. Currently this
        // includes:
        //
        //  (1) Resetting the |current_microtask| slot on the Isolate to avoid leaking
        //      memory (and also to keep |current_microtask| not being undefined as an
        //      indicator that we're currently pumping the microtask queue).
        //  (2) Empty the promise stack to avoid leaking memory.
        //  (3) If the |current_microtask| is a promise reaction or resolve thenable
        //      job task, then signal the async event delegate and debugger that the
        //      microtask finished running.
        //

        // Reset the |current_microtask| global slot.
        let current_microtask = <DirectHandle<Microtask>>::with_object(
            cast::<Microtask, HeapObject, _, Tagged<Microtask>>(self.heap_mut().current_microtask()),
            self.p(),
        );
        self.heap_mut().set_current_microtask(ReadOnlyRoots::from_isolate(self.p()).undefined_value().base.base);
        if is_promise_reaction_job_task_heap_object(current_microtask.deref().base) {
            let promise_reaction_job_task =
                cast::<PromiseReactionJobTask, Microtask, _, DirectHandle<PromiseReactionJobTask>>(current_microtask);
            let mut promise_or_capability = <DirectHandle<HeapObject>>::with_object_heap_object(
                promise_reaction_job_task.promise_or_capability().base,
                self.p(),
            );
            if is_promise_capability_heap_object(promise_or_capability.deref_heap_object()) {
                promise_or_capability =
                    <DirectHandle<HeapObject>>::from_direct_handle_js_receiver_union(direct_handle_tagged(
                        cast::<PromiseCapability, HeapObject, _, DirectHandle<PromiseCapability>>(
                            promise_or_capability,
                        )
                        .promise(),
                        self.p(),
                    ));
            }
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                self.on_promise_after(cast::<JSPromise, HeapObject, _, _>(promise_or_capability));
            }
        } else if is_promise_resolve_thenable_job_task_heap_object(current_microtask.deref().base) {
            let promise_resolve_thenable_job_task =
                cast::<PromiseResolveThenableJobTask, Microtask, _, DirectHandle<PromiseResolveThenableJobTask>>(
                    current_microtask,
                );
            let promise_to_resolve = <DirectHandle<JSPromise>>::with_object(
                promise_resolve_thenable_job_task.promise_to_resolve(),
                self.p(),
            );
            self.on_promise_after(promise_to_resolve);
        }
        self.set_termination_on_external_try_catch();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_promise_reject_callback(&self, callback: Option<unsafe fn(PromiseRejectMessage)>) {
        self.m().promise_reject_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_promise_reject(
        &self,
        promise: DirectHandle<JSPromise>,
        value: DirectHandle<Object, Handle<Object>>,
        event: PromiseRejectEvent,
    ) {
        if self.promise_reject_callback.is_none() {
            return;
        }
        rt::known(self.promise_reject_callback)(PromiseRejectMessage::new(
            Utils::to_local_js_promise(promise),
            event,
            Utils::to_local_object(value),
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_use_counter_callback(&self, callback: Option<unsafe fn(*mut v8_isolate::Isolate, u32)>) {
        rt::dcheck!(self.use_counter_callback.is_none());
        self.m().use_counter_callback = callback;
    }

    pub unsafe fn count_usage(&self, feature: UseCounterFeature) {
        self.count_usage_vector(vector_of_initializer_list(initializer_list::of(&[feature])));
    }

    /// Count multiple usages at once; cheaper than calling the {count_usage}
    /// separately for each feature.
    pub unsafe fn count_usage_vector(&self, features: Vector<UseCounterFeature>) {
        // The counter callback
        // - may cause the embedder to call into V8, which is not generally possible
        //   during GC.
        // - requires a current native context, which may not always exist.
        // TODO(jgruber): Consider either removing the native context requirement in
        // blink, or passing it to the callback explicitly.
        if matches!(self.heap.gc_state(), HeapState::NOT_IN_GC) && !self.context().base.is_null() {
            rt::dcheck!(is_context_heap_object(self.context().base));
            // DCHECK(IsNativeContext(context()->native_context()));
            if self.use_counter_callback.is_some() {
                let _handle_scope = rt::scoped(HandleScope::new(self.p()));
                for feature in rt::values(features.begin(), features.end()) {
                    rt::known(self.use_counter_callback)(self.p().raw() as *mut v8_isolate::Isolate, feature as u32);
                }
            }
        } else {
            self.heap.increment_deferred_counts(features);
        }
    }

    pub unsafe fn get_next_script_id(&self) -> i32 { self.heap_mut().next_script_id() }

    pub unsafe fn get_turbo_cfg_file_name(ret: Ptr<string>, isolate: Ptr<Self>) {
        let filename = V8_FLAGS.trace_turbo_cfg_file.to_value();
        if !filename.is_null() {
            *ret.m() = string::with_value(filename, rt::zeroed!(allocator<i8>));
            return;
        }
        rt::object!(os = ostringstream::construct());
        print_str(print_str(os.cast(), c"turbo-".p()).shl_i32(OS::get_current_process_id()), c"-".p());
        if !isolate.is_null() {
            os.cast::<ostream>().shl_i32(isolate.id());
        } else {
            print_str(os.cast(), c"any".p());
        }
        print_str(os.cast(), c".cfg".p());
        os.str(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Heap::detached_contexts tracks detached contexts as pairs
    /// (the context, number of GC since the context was detached).
    pub unsafe fn add_detached_context(&self, context: DirectHandle<contexts::Context>) {
        let _scope = rt::scoped(HandleScope::new(self.p()));
        let mut detached_contexts = self.factory().detached_contexts();
        detached_contexts = WeakArrayList::add_to_end_with_value2(
            self.p(),
            detached_contexts,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object, Handle<Object>>::from_direct_handle_context(context)),
            Smi::zero(),
        );
        self.heap_mut().set_detached_contexts(detached_contexts.deref());
    }

    pub unsafe fn check_detached_contexts_after_gc(&self) {
        let _scope = rt::scoped(HandleScope::new(self.p()));
        let detached_contexts = <DirectHandle<WeakArrayList>>::from_handle(self.factory().detached_contexts());
        let length = *Ptr::to(&mut detached_contexts.length()).value_move();
        if length == 0 {
            return;
        }
        let mut new_length: u32 = 0;
        let mut i: u32 = 0;
        while i < length {
            let context = detached_contexts.get(i);
            rt::dcheck!(context.base.is_weak_or_cleared_weak());
            if !context.is_cleared_weak() {
                let mark_sweeps = detached_contexts.get(i + 1).to_smi().value();
                detached_contexts.set_maybe_object(new_length, context, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                detached_contexts.set(new_length.wrapping_add(1), Smi::from_int(mark_sweeps.wrapping_add(1)));
                new_length = new_length.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        detached_contexts.set_length(new_length);
        let mut last_context_index = new_length;
        while last_context_index < length {
            detached_contexts.set(last_context_index, Smi::zero());
            last_context_index += 1;
        }
        if V8_FLAGS.trace_detached_contexts.to_value() {
            printf(
                c"%d detached contexts are collected out of %d\n".p(),
                rt::va!(length.wrapping_sub(new_length), length),
            );
            let mut i: u32 = 0;
            while i < new_length {
                let context = detached_contexts.get(i);
                let mark_sweeps = detached_contexts.get(i + 1).to_smi().value();
                rt::dcheck!(context.base.is_weak_or_cleared_weak());
                if mark_sweeps > 3 {
                    printf(
                        c"detached context %p\n survived %d GCs (leak?)\n".p(),
                        rt::va!(Ptr::new(context.ptr() as *mut rt::c_void), mark_sweeps),
                    );
                }
                i = i.wrapping_add(2);
            }
        }
    }

    /// Detach the environment from its outer global object.
    pub unsafe fn detach_global(&self, env: DirectHandle<NativeContext>) {
        if env.is_detached() {
            // Respective global_proxy_for_api object must be "attached" to the
            // global object.
            // DCHECK(!env->global_object()->global_proxy_for_api()->is_detached_from(env->global_object()));
            return;
        }
        // Create a copy of JSGlobalProxy that will be used as holder for contextual
        // accesses to global properties in detached context that involve Api
        // callbacks (both accessor and interceptor).
        // This JSGlobalProxy keeps 1:1 relationship to JSGlobalObject but looses
        // the global object identity and looses connection to respective embedder
        // fields and Api wrappers.
        check_eq_5!(
            env.global_object().global_proxy_for_api(),
            env.global_object().global_proxy(),
            c"env->global_object()->global_proxy_for_api() == env->global_object()->global_proxy()"
        );
        let map = <DirectHandle<Map>>::with_object(env.global_object().global_proxy_for_api().map(), self.p());
        let global_proxy_for_api =
            <DirectHandle<JSGlobalProxy>>::from_handle(cast::<JSGlobalProxy, JSObject, _, Handle_2<JSGlobalProxy>>(
                self.factory().new_js_object_from_map(
                    map,
                    AllocationType::Old,
                    MaybeDirectHandle::new(),
                    NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
                ),
            ));
        env.global_object()
            .set_global_proxy_for_api(global_proxy_for_api.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // DCHECK(!global_proxy_for_api->is_detached_from(env->global_object()));
        let global_proxy = <DirectHandle<JSGlobalProxy>>::with_object(env.global_proxy(), self.p());
        JSGlobalProxy::migrate_to_contextless_map(
            self.p(),
            global_proxy,
            DirectHandle::from_handle_null(self.factory().null_value()),
            DirectHandleFunctionTemplateInfo::from_handle_null(self.factory().null_value()),
            c"DetachGlobal".p(),
        );
        if V8_FLAGS.track_detached_contexts.to_value() {
            self.add_detached_context(DirectHandle::from_direct_handle_native_context(env));
        }
        // DCHECK(global_proxy->is_detached());
        env.set_microtask_queue(IsolateForPointerCompression::new(self.p()), Ptr::null());
        // Invalidate the enqueue_microtask cache if it references this context.
        if self.current_microtask_native_context().eq(env.deref().base.base) {
            self.set_current_microtask_native_context(TaggedObject::from_tagged_impl(Smi::zero().base));
        }
        // Set security token back to default (unique) state making sure that only
        // accesses from the same native context are allowed.
        env.set_security_token(TaggedObject::from_tagged_impl(env.global_object().base.base));
        // Invalidate LoadGlobalIC/StoreGlobalIC handlers to enforce access checks
        // for the rewired global proxy from the detached context.
        JSObject::invalidate_prototype_validity_cell(env.global_object());
    }

    pub unsafe fn set_is_loading(&self, is_loading: bool) {
        if is_loading {
            self.heap_mut().notify_loading_started();
        } else {
            self.heap_mut().notify_loading_ended(LeaveHeapState::Notify);
        }
        if V8_FLAGS.trace_rail.to_value() {
            // TODO(crbug.com/373688984): Switch to a trace flag for loading state.
            print_isolate(
                self.p().cast(),
                c"RAIL mode: %s\n".p(),
                rt::va!(if is_loading { c"LOAD".p() } else { c"ANIMATION".p() }),
            );
        }
    }

    pub unsafe fn set_is_input_handling(&self, is_input_handling: bool) {
        if is_input_handling {
            self.heap_mut().notify_input_handling_started();
        } else {
            self.heap_mut().notify_input_handling_ended(LeaveHeapState::Notify);
        }
    }

    pub unsafe fn set_priority(&self, priority: IsolatePriority) {
        self.priority.assign(priority);
        self.heap_mut()
            .tracer()
            .update_current_event_priority(
                AtomicBaseFalse::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_value(&self.priority),
            );
        if matches!(
            AtomicBaseFalse::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_value(&self.priority),
            IsolatePriority::BestEffort
        ) {
            self.heap_mut().activate_memory_reducer_if_needed();
        }
    }
}

pub static PRINT_WITH_TIMESTAMP_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
impl Isolate {
    pub unsafe fn print_with_timestamp(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let _guard = rt::scoped(MutexGuard::new(PRINT_WITH_TIMESTAMP_MUTEX.p().pointer::<8>()));
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(arguments.p().cast::<rt::VaList>(), va_);
        vsnprintf(
            OUTPUT_BUFFER.p().raw() as *mut i8,
            BUFFER_SIZE,
            format.raw(),
            arguments.p().raw() as *mut __va_list_tag,
        );
        OS::print(
            c"[%d:%p:%d] %8.0f ms: %s".p(),
            rt::va!(
                OS::get_current_process_id(),
                self.p().cast::<rt::c_void>(),
                self.id(),
                self.time_millis_since_init(),
                OUTPUT_BUFFER.p().cast::<i8>()
            ),
        );
    }
}

pub const BUFFER_SIZE: usize = (16 * KB) as usize;

pub static OUTPUT_BUFFER: rt::Global<[i8; (16 * KB) as usize]> = rt::Global::zeroed();

impl Isolate {
    pub unsafe fn set_idle(&self, is_idle: bool) {
        let state = self.current_vm_state();
        if self.js_entry_sp() != NULL_ADDRESS {
            return;
        }
        rt::dcheck!(v8_unwinder::is_idle(state));
        if is_idle {
            self.set_current_vm_state(StateTag::IDLE);
        } else if matches!(state, StateTag::IDLE) {
            self.set_current_vm_state(StateTag::IDLE_EXTERNAL);
        }
    }

    /// Changing various modes can cause differences in generated bytecode which
    /// interferes with lazy source positions, so this should be called immediately
    /// before such a mode change to ensure that this cannot happen.
    pub unsafe fn collect_source_positions_for_all_bytecode_arrays(&self) {
        if !self.initialized {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(self.p()));
        rt::scoped!(VectorSharedFunctionInfoHandle, sfis = VectorSharedFunctionInfoHandle::new());
        {
            rt::object!(iterator = HeapObjectIterator::construct(self.heap_mut(), HeapObjectsFiltering::NoFiltering));
            let mut obj = iterator.next();
            while !obj.is_null() {
                'next: {
                    if !is_shared_function_info_heap_object(obj) {
                        break 'next;
                    }
                    let sfi = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(obj);
                    // If the script is a Smi, then the SharedFunctionInfo is in
                    // the process of being deserialized.
                    let script = sfi.raw_script(ACQUIRE_LOAD);
                    if is_smi_object(script) {
                        // DCHECK_EQ(script, Smi::uninitialized_deserialization_value());
                        break 'next;
                    }
                    if !sfi.can_collect_source_position(self.p()) {
                        break 'next;
                    }
                    sfis.push_back_move(Handle_2::with_object(sfi, self.p()));
                }
                obj = iterator.next();
            }
        }
        for sfi in rt::values(sfis.begin_mut().__i, sfis.end_mut().__i) {
            SharedFunctionInfo::ensure_source_positions_available(self.p(), DirectHandle::from_handle(sfi));
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_string_from_locales(
    ret: Ptr<string>,
    isolate: Ptr<Isolate>,
    locales: DirectHandle<Object, Handle<Object>>,
) {
    if is_undefined_object(locales.deref_object()) {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret.m() = {
        string::with_value(
            rt::scoped(
                cast::<crate::src::objects::string::String, Object, _, Tagged<crate::src::objects::string::String>>(
                    locales.deref_object(),
                )
                .to_c_string(Ptr::null()),
            )
            .0
            .get(),
            rt::zeroed!(allocator<i8>),
        )
    };
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn string_equals_locales(
    isolate: Ptr<Isolate>,
    str_: Ptr<string>,
    locales: DirectHandle<Object, Handle<Object>>,
) -> bool {
    if is_undefined_object(locales.deref_object()) {
        return str_.empty();
    }
    cast::<crate::src::objects::string::String, Object, _, DirectHandle<crate::src::objects::string::String>>(locales)
        .is_equal_to::<{ EqualityType::WholeString as i32 }, _>(vector_of_with_size(str_.c_str(), str_.length()))
}

impl Isolate {
    pub unsafe fn default_locale(&self) -> Ptr<string> {
        if self.default_locale.empty() {
            rt::local!(default_locale, Locale);
            construct_3(default_locale.raw());
            let _default_locale = rt::guard(default_locale);
            // Translate ICU's fallback locale to a well-known locale.
            if strcmp(get_name(default_locale.raw()), c"en_US_POSIX".as_ptr()) == 0
                || strcmp(get_name(default_locale.raw()), c"c".as_ptr()) == 0
            {
                self.set_default_locale(Ptr::to(
                    &mut rt::scoped(string::with_value(c"en-US".p(), rt::zeroed!(allocator<i8>))).0,
                ));
            } else {
                // Set the locale
                rt::temp!(t, Maybe<string>);
                rt::temp!(t_2, string);
                self.set_default_locale({
                    if default_locale.is_bogus() != 0 {
                        *t_2.p().m() = string::with_value(c"und".p(), rt::zeroed!(allocator<i8>));
                    } else {
                        Intl::to_language_tag(t.p(), default_locale);
                        t.live().from_just_move_string(t_2.p());
                    }
                    t_2.live()
                });
            }
            // DCHECK(!default_locale.empty());
        }
        self.default_locale.p()
    }

    pub unsafe fn set_default_locale(&self, locale: Ptr<string>) {
        // DCHECK_EQ(default_locale.length(), 0);
        self.default_locale.assign_str_str_2(locale);
        self.m().isolate_data.default_locale_may_require_special_case_mapping =
            Intl::locale_requires_special_case_mapping(self.default_locale.to_basic_string_view()) as u8;
    }

    pub unsafe fn reset_default_locale(&self) {
        self.default_locale.clear();
        self.m().isolate_data.default_locale_may_require_special_case_mapping = true as u8;
        self.clear_cached_icu_objects();
        // We inline fast paths assuming certain locales. Since this path is rarely
        // taken, we deoptimize everything to keep things simple.
        Deoptimizer::deoptimize_all(self.p());
    }

    /// Returns a shared_ptr, not a raw pointer, so that the object stays alive
    /// while the caller uses it, even if the cache entry is replaced.
    pub unsafe fn get_cached_icu_object(
        &self,
        cache_type: ICUObjectCacheType,
        locales: DirectHandle<Object, Handle<Object>>,
    ) -> shared_ptr<UMemory> {
        let entry = self.icu_object_cache.p().cast::<ICUObjectCacheEntry>().offset(cache_type as isize);
        if string_equals_locales(self.p(), entry.locales.p(), locales) {
            shared_ptr::new_copy(entry.obj)
        } else {
            <shared_ptr<UMemory>>::from_ptrrtcvoid(Ptr::null())
        }
    }

    pub unsafe fn set_icu_object_in_cache(
        &self,
        cache_type: ICUObjectCacheType,
        locales: DirectHandle<Object, Handle<Object>>,
        mut obj: shared_ptr<UMemory>,
    ) {
        let _obj = rt::guard(obj.p());
        rt::temp!(t, string);
        rt::temp!(t_2, ICUObjectCacheEntry);
        self.icu_object_cache.p().cast::<ICUObjectCacheEntry>().offset(cache_type as isize).assign_move({
            get_string_from_locales(t.p(), self.p(), locales);
            *t_2.p().m() = ICUObjectCacheEntry::with_locales(t.live(), shared_ptr::new_move(obj.p()));
            t_2.live()
        });
    }

    pub unsafe fn clear_cached_icu_object(&self, cache_type: ICUObjectCacheType) {
        self.icu_object_cache
            .p()
            .cast::<ICUObjectCacheEntry>()
            .offset(cache_type as isize)
            .assign_move(Ptr::to(&mut rt::scoped(ICUObjectCacheEntry::new()).0));
    }

    pub unsafe fn clear_cached_icu_objects(&self) {
        for i in 0..Self::ICU_OBJECT_CACHE_TYPE_COUNT {
            self.clear_cached_icu_object(ICUObjectCacheType::from_raw(i));
        }
    }
}

impl StackLimitCheck {
    pub unsafe fn handle_stack_overflow_and_termination_request(&self) -> bool {
        rt::dcheck!(self.interrupt_requested(InterruptLevel::AnyEffect));
        if self.has_overflowed() {
            self.isolate.stack_overflow();
            return true;
        }
        if self.isolate.stack_guard().has_termination_request() {
            self.isolate.terminate_execution();
            return true;
        }
        false
    }
}

/// Guard {sp - gap} against unsigned underflow when a 32-bit stack sits below
/// {gap} (e.g. a low-placed secondary Wasm stack).
pub unsafe fn stack_below_limit_with_gap(sp: usize, gap: usize, limit: usize) -> bool {
    sp < gap || sp.wrapping_sub(gap) < limit
}

impl StackLimitCheck {
    /// Use this to check for stack-overflow when entering runtime from JS code.
    pub unsafe fn js_has_overflowed(&self, gap: usize) -> bool {
        let stack_guard = self.isolate.stack_guard();
        stack_below_limit_with_gap(get_current_stack_position(), gap, stack_guard.real_climit())
    }

    /// Use this to check for stack-overflow when entering runtime from Wasm code.
    /// If it is called from the central stack, while a switch was performed,
    /// it checks logical stack limit of a secondary stack stored in the isolate,
    /// instead checking actual one.
    pub unsafe fn wasm_has_overflowed(&self, gap: usize) -> bool {
        let stack_guard = self.isolate.stack_guard();
        let active_stack = self.isolate.isolate_data_mut().active_stack();
        let fp = self.isolate.thread_local_top_mut().c_entry_fp;
        // This must be called from a runtime function, so we must be on the central
        // stack and the c_entry FP must be set.
        rt::dcheck!(self.isolate.is_on_central_stack());
        rt::dcheck!(fp != 0);
        let sp: usize;
        let limit: usize;
        if active_stack.contains(fp) {
            // If wasm was running on a secondary stack, we had to switch to the central
            // stack to perform this check, and the current SP is not relevant in this
            // case. Check whether the wasm SP overflowed the wasm stack limit instead.
            sp = fp.wrapping_add(ExitFrameConstants::CALLER_SP_DISPLACEMENT as usize);
            limit = active_stack.jslimit().raw() as usize;
        } else {
            sp = get_current_stack_position();
            limit = stack_guard.real_climit();
        }
        stack_below_limit_with_gap(sp, gap, limit)
    }

    /// Initial stack check for growable stacks. Called from a fast C call.
    pub unsafe fn wasm_growable_stack_has_overflowed(&self, gap: usize) -> bool {
        // Initial stack overflow check for growable stacks.
        // Called from a fast C call, check the current SP directly.
        let active_stack = self.isolate.isolate_data_mut().active_stack();
        let sp = get_current_stack_position();
        rt::dcheck!(active_stack.contains(sp));
        let limit = active_stack.jslimit().raw() as usize;
        stack_below_limit_with_gap(sp, gap, limit)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl SaveContext {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().context = Handle_2::<contexts::Context>::new();
        self.m().topmost_script_having_context = Handle_2::<contexts::Context>::new();
        if !isolate.context().base.is_null() {
            self.m().context = Handle_2::with_object(isolate.context(), isolate);
        }
        if !isolate.topmost_script_having_context().base.is_null() {
            self.m().topmost_script_having_context =
                Handle_2::with_object(isolate.topmost_script_having_context(), isolate);
        }
    }

    pub unsafe fn destroy(&self) {
        self.isolate.set_context(if self.context.base.is_null() {
            <Tagged<contexts::Context>>::new()
        } else {
            self.context.deref()
        });
        self.isolate.set_topmost_script_having_context(if self.topmost_script_having_context.base.is_null() {
            <Tagged<contexts::Context>>::new()
        } else {
            self.topmost_script_having_context.deref()
        });
    }
}

#[cfg(not(feature = "libv8.so"))]
impl SaveAndSwitchContext {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, new_context: Tagged<contexts::Context>) {
        SaveContext::construct(self, isolate);
        isolate.set_context(new_context);
    }
}

impl Isolate {
    pub unsafe fn add_code_memory_range(&self, mut range: MemoryRange) {
        let _guard = rt::scoped(MutexGuard::new(self.code_pages_mutex.p()));
        let old_code_pages = self.get_code_pages();
        rt::dcheck!(!old_code_pages.is_null());
        let new_code_pages: Ptr<vector<MemoryRange, allocator<MemoryRange>>> =
            if old_code_pages == self.code_pages_buffer1.p() {
                self.code_pages_buffer2.p()
            } else {
                self.code_pages_buffer1.p()
            };
        // Copy all existing data from the old vector to the new vector and insert the
        // new page.
        new_code_pages.clear();
        new_code_pages.reserve(old_code_pages.size().wrapping_add(1));
        merge(
            old_code_pages.begin_mut(),
            old_code_pages.end_mut(),
            range.p(),
            range.p().add(1),
            back_inserter(new_code_pages),
            |a: MemoryRange, b: MemoryRange| a.start < b.start,
        );
        // Atomically switch out the pointer
        self.set_code_pages(new_code_pages);
    }

    /// |chunk| is either a Page or an executable LargePage.
    pub unsafe fn add_code_memory_chunk(&self, chunk: Ptr<MutablePage>) {}

    pub unsafe fn add_code_range(&self, begin: usize, length_in_bytes: usize) {
        self.add_code_memory_range(MemoryRange { start: Ptr::new(begin as *mut rt::c_void), length_in_bytes });
    }

    pub unsafe fn requires_code_range(&self) -> bool { PLATFORM_REQUIRES_CODE_RANGE && !self.jitless }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_or_register_recorder_context_id(
        &self,
        context: DirectHandle<NativeContext>,
    ) -> RecorderContextId {
        if self.serializer_enabled {
            return RecorderContextId::empty();
        }
        let id = context.recorder_context_id();
        if is_null_or_undefined(id) {
            let _cmp = cmp_lt_impl(self.last_recorder_context_id, Smi::MAX_VALUE);
            rt::check!(_cmp, v8_fatal, c"last_recorder_context_id_ < i::Smi::kMaxValue");
            context.set_recorder_context_id(TaggedObject::from_tagged_impl(
                Smi::from_intptr({
                    self.m().last_recorder_context_id = self.last_recorder_context_id.wrapping_add(1);
                    self.last_recorder_context_id
                } as isize)
                .base,
            ));
            let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(self.p().cast()));
            let result = self.recorder_context_id_map.emplace_piecewise_construct_t(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(self.last_recorder_context_id.p())),
                Ptr::to(&mut forward_as_tuple_with_2_args_2::<Ptr<v8_isolate::Isolate>, _>(
                    Ptr::to(&mut self.p().cast()),
                    Ptr::to(&mut to_api_handle::<Context>(DirectHandle::from_direct_handle_native_context(context))),
                )),
            );
            result.first.second.set_weak_with_parameter_void(
                Ptr::new(self.last_recorder_context_id as *mut rt::c_void),
                Some(Self::remove_context_id_callback_plain),
                WeakCallbackType::Parameter,
            );
            RecorderContextId::with_id(self.last_recorder_context_id)
        } else {
            RecorderContextId::with_id(Smi::to_int(id) as usize)
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_context_from_recorder_context_id(&self, id: RecorderContextId) -> MaybeLocal<Context> {
        let result = self.recorder_context_id_map.find_mut_3(id.id.p());
        if unordered_map::eq(result, self.recorder_context_id_map.end_mut()) || result.second.is_empty() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(result.second.get(self.p().cast()))
    }

    pub unsafe fn update_long_task_stats(&self) {
        if self.last_long_task_stats_counter != self.isolate_data.long_task_stats_counter {
            self.m().last_long_task_stats_counter = self.isolate_data.long_task_stats_counter;
            self.m().long_task_stats = LongTaskStats {
                gc_full_atomic_wall_clock_duration_us: 0,
                gc_full_incremental_wall_clock_duration_us: 0,
                gc_young_wall_clock_duration_us: 0,
                v8_execute_us: 0,
            };
        }
    }

    pub unsafe fn get_current_long_task_stats(&self) -> Ptr<LongTaskStats> {
        self.update_long_task_stats();
        self.long_task_stats.p()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_context_id_callback(data: Ptr<WeakCallbackInfo<(), rt::c_void>>) {
        let isolate = data.get_isolate().cast::<Self>();
        let context_id = data.get_parameter().raw() as usize;
        isolate.recorder_context_id_map.erase_value_2(context_id.p());
    }

    pub unsafe fn main_thread_local_heap(&self) -> Ptr<LocalHeap> { self.main_thread_local_isolate().heap_mut() }

    /// |chunk| is either a Page or an executable LargePage.
    pub unsafe fn remove_code_memory_chunk(&self, chunk: Ptr<MutablePage>) {}

    pub unsafe fn load_from_stack_count_address(function_name: Ptr<i8>) -> usize {
        rt::dcheck!(!function_name.is_null());
        if (*STACK_ACCESS_COUNT_MAP.p()).is_null() {
            let p = rt::operator_new(size_of::<MapUsizePairString>()).cast::<MapUsizePairString>();
            p.construct();
            *STACK_ACCESS_COUNT_MAP.p().m() = p;
        }
        let map = *STACK_ACCESS_COUNT_MAP.p();
        rt::scoped!(string, name = string::with_value(function_name, rt::zeroed!(allocator<i8>)));
        // It is safe to return the address of std::map values.
        // Only iterators and references to the erased elements are invalidated.
        map.index_copy_string_2(name.p()).first.p().raw() as usize
    }

    pub unsafe fn store_to_stack_count_address(function_name: Ptr<i8>) -> usize {
        rt::dcheck!(!function_name.is_null());
        if (*STACK_ACCESS_COUNT_MAP.p()).is_null() {
            let p = rt::operator_new(size_of::<MapUsizePairString>()).cast::<MapUsizePairString>();
            p.construct();
            *STACK_ACCESS_COUNT_MAP.p().m() = p;
        }
        let map = *STACK_ACCESS_COUNT_MAP.p();
        rt::scoped!(string, name = string::with_value(function_name, rt::zeroed!(allocator<i8>)));
        // It is safe to return the address of std::map values.
        // Only iterators and references to the erased elements are invalidated.
        map.index_copy_string_2(name.p()).second.p().raw() as usize
    }

    /// Access to the global "locals block list cache". Caches outer-stack
    /// allocated variables per ScopeInfo for debug-evaluate.
    /// We also store a strong reference to the outer ScopeInfo to keep all
    /// blocklists along a scope chain alive.
    pub unsafe fn locals_block_list_cache_rehash(&self) {
        if heap_object::is_ephemeron_hash_table(self.heap_mut().locals_block_list_cache()) {
            let cache = cast::<EphemeronHashTable, HeapObject, _, Tagged<EphemeronHashTable>>(
                self.heap_mut().locals_block_list_cache(),
            );
            cache.rehash_ephemeron_hash_table();
        }
    }

    pub unsafe fn locals_block_list_cache_set(
        &self,
        scope_info: DirectHandle<ScopeInfo>,
        outer_scope_info: DirectHandle<ScopeInfo>,
        locals_blocklist: DirectHandle<StringSet>,
    ) {
        let mut cache: Handle_2<EphemeronHashTable> =
            if heap_object::is_ephemeron_hash_table(self.heap_mut().locals_block_list_cache()) {
                handle::<_, Handle_2<EphemeronHashTable>>(
                    cast::<EphemeronHashTable, HeapObject, _, Tagged<EphemeronHashTable>>(
                        self.heap_mut().locals_block_list_cache(),
                    ),
                    self.p(),
                )
            } else {
                check!(
                    is_undefined(self.heap_mut().locals_block_list_cache()),
                    c"IsUndefined(heap()->locals_block_list_cache())"
                );
                let initial_capacity: i32 = 8;
                HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
                    self.p(),
                    initial_capacity as u32,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                )
            };
        // DCHECK(is_ephemeron_hash_table(*cache));
        let value: DirectHandle<Object, Handle<Object>> = if !outer_scope_info.is_null() {
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_tuple2(self.factory().new_tuple2(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_scope_info(outer_scope_info),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_string_set(locals_blocklist),
                AllocationType::Young,
            ))
        } else {
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_string_set(locals_blocklist)
        };
        check!(!value.is_null(), c"!value.is_null()");
        cache = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put(
            self.p(),
            cache,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_scope_info(scope_info),
            value,
        );
        self.heap_mut().set_locals_block_list_cache(cache.deref().base);
    }

    /// Returns either `TheHole` or `StringSet`.
    pub unsafe fn locals_block_list_cache_get(
        &self,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> TaggedUnion<Union<TheHole, StringSet>> {
        if !heap_object::is_ephemeron_hash_table(self.heap_mut().locals_block_list_cache()) {
            return TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.p()).the_hole_value());
        }
        let maybe_value = cast::<EphemeronHashTable, HeapObject, _, Tagged<EphemeronHashTable>>(
            self.heap_mut().locals_block_list_cache(),
        )
        .lookup(DirectHandle::<Object, Handle<Object>>::from_direct_handle_scope_info(scope_info));
        if is_the_hole_object(maybe_value) {
            return TaggedUnion::from_tagged(cast::<TheHole, Object, _, Tagged<TheHole>>(maybe_value));
        }
        let mut tuple = <Tagged<Tuple2>>::new();
        if try_cast::<
            Tuple2,
            Object,
            _,
            _,
            CastTraitsImpl<Tuple2>,
            CastTraitsTuple2,
            (),
            _,
            CastTraitsTuple2,
            (),
            _,
            _,
            _,
            _,
        >(maybe_value, tuple.p())
        {
            return TaggedUnion::from_tagged(cast::<StringSet, Object, _, Tagged<StringSet>>(tuple.value2()));
        }
        check!(is_string_set(maybe_value), c"IsStringSet(maybe_value)");
        TaggedUnion::from_tagged(cast::<StringSet, Object, _, Tagged<StringSet>>(maybe_value))
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn default_wasm_async_resolve_promise_callback(
    isolate: Ptr<v8_isolate::Isolate>,
    context: Local<Context>,
    resolver: Local<PromiseResolver>,
    result: Local<Value>,
    success: WasmAsyncSuccess,
) {
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    let ret_: Maybe<bool> = if matches!(success, WasmAsyncSuccess::Success) {
        resolver.resolve(context, result)
    } else {
        resolver.reject(context, result)
    };
    // It's guaranteed that no exceptions will be thrown by these
    // operations, but execution might be terminating.
    check!(
        (if ret_.is_just() { ret_.from_just() } else { isolate.is_execution_terminating() }),
        c"ret.IsJust() ? ret.FromJust() : isolate->IsExecutionTerminating()"
    );
}

impl Isolate {
    pub unsafe fn initialize_builtin_js_dispatch_table(&self) {
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let jdt = self.js_dispatch_table();
        // For static dispatch handles we need:
        // 1. Builtins be shared across isolates.
        // 2. Predictable handles in the dispatch table's r/o segment.
        const { assert!(Builtins::kCodeObjectsAreInROSpace) };
        const { assert!(SegmentedTableBase::USE_CONTIGUOUS_MEMORY) };
        let mut last_handle = NULL_JS_DISPATCH_HANDLE;
        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(jdt.base.base.base.p()));
        let mut idx = JSBuiltinDispatchHandleRootIdx::FIRST;
        while (idx as i32) < JSBuiltinDispatchHandleRootIdx::Count as i32 {
            let builtin = JSBuiltinDispatchHandleRoot::to_builtin(idx);
            rt::dcheck!(Builtins::IsIsolateIndependent(builtin));
            let mut code = self.builtins.code(builtin);
            if code.is_disabled_builtin() {
                // Initialize preallocated entry for disabled builtin with Illegal
                // builtin's Code to ensure that the actual builtin's code can't be
                // called by reusing the dispatch table handle.
                code = self.builtins.code(builtin::Illegal);
            }
            // DCHECK_EQ(code->entrypoint_tag(), CodeEntrypointTag::JS_ENTRYPOINT_TAG);
            // Since we are sharing the dispatch handles we need all isolates to
            // share the builtin code objects.
            rt::dcheck!(!!self.serializer_enabled || HeapLayout::in_read_only_space(code.base));
            // TODO(olivf, 40931165): It might be more robust to get the static
            // parameter count of this builtin.
            let parameter_count = code.parameter_count() as i32;
            let handle = jdt.allocate_and_initialize_entry(
                self.heap_mut().read_only_js_dispatch_table_space(),
                parameter_count as u16,
                code,
            );
            // DCHECK_EQ(builtin_dispatch_handle(idx), handle);
            // Read only entries should be consecutive.
            // DCHECK_EQ(handle, JSDispatchTable::index_to_handle(JSDispatchTable::handle_to_index(last_handle) + 1));
            last_handle = handle;
            let _cmp =
                cmp_eq_impl_6(handle, JSDispatchTable::get_static_handle_for_read_only_segment_entry(idx as i32));
            rt::check!(_cmp, v8_fatal, c"handle == JSDispatchTable::GetStaticHandleForReadOnlySegmentEntry(idx)");
            idx = JSBuiltinDispatchHandleRootIdx::from_raw((idx as i32).wrapping_add(1) as u32);
        }
    }

    pub unsafe fn print_number_string_cache_stats(&self, comment: Ptr<i8>, final_summary: bool) {
        let write_barriers = self.counters().write_barriers().get() as u32;
        let number_string_cache_smi_probes = self.counters().number_string_cache_smi_probes().get() as u32;
        let number_string_cache_smi_misses = self.counters().number_string_cache_smi_misses().get() as u32;
        let number_string_cache_double_probes = self.counters().number_string_cache_double_probes().get() as u32;
        let number_string_cache_double_misses = self.counters().number_string_cache_double_misses().get() as u32;
        printf(c"=== NumberToString cache usage stats (%s):\n".p(), rt::va!(comment));
        if final_summary && write_barriers == 0 {
            // If write barriers count is zero, then it's most likely because
            // builtins are compiled without --native-code-counters.
            printf(
                c"=== WARNING: empty stats! Ensure gn args contain: `v8_enable_snapshot_native_code_counters = true`\n"
                    .p(),
                rt::va!(),
            );
        }
        let smi_miss_rate: f64 = if number_string_cache_smi_probes != 0 {
            number_string_cache_smi_misses as f64 / number_string_cache_smi_probes as f64
        } else {
            0.0
        };
        let double_miss_rate: f64 = if number_string_cache_double_probes != 0 {
            number_string_cache_double_misses as f64 / number_string_cache_double_probes as f64
        } else {
            0.0
        };
        //
        printf(
            c"=== SmiStringCache miss rate:    %.6f (%d / %d)\n".p(),
            rt::va!(smi_miss_rate, number_string_cache_smi_misses, number_string_cache_smi_probes),
        );
        //
        printf(
            c"=== DoubleStringCache miss rate: %.6f (%d / %d)\n".p(),
            rt::va!(double_miss_rate, number_string_cache_double_misses, number_string_cache_double_probes),
        );
        let smi_string_cache_capacity = self.factory().smi_string_cache().capacity();
        let smi_string_used_entries = self.factory().smi_string_cache().get_used_entries_count();
        let double_string_cache_capacity = self.factory().double_string_cache().capacity();
        let double_string_used_entries = self.factory().double_string_cache().get_used_entries_count();
        let smi_cache_utilization_rate = smi_string_used_entries as f64 / smi_string_cache_capacity as f64;
        let double_cache_utilization_rate = double_string_used_entries as f64 / double_string_cache_capacity as f64;
        //
        printf(
            c"=== SmiStringCache utilization:    %.6f (%d / %d)\n".p(),
            rt::va!(smi_cache_utilization_rate, smi_string_used_entries, smi_string_cache_capacity),
        );
        //
        printf(
            c"=== DoubleStringCache utilization: %.6f (%d / %d)\n".p(),
            rt::va!(double_cache_utilization_rate, double_string_used_entries, double_string_cache_capacity),
        );
        if final_summary {
            printf(c"=== --smi-string-cache-size=%d\n".p(), rt::va!(V8_FLAGS.smi_string_cache_size.value()));
            printf(c"=== --double-string-cache-size=%d\n".p(), rt::va!(V8_FLAGS.double_string_cache_size.value()));
        }
        printf(c"\n".p(), rt::va!());
    }

    pub unsafe fn mark_context_slot_not_assigned_is_unreliable(&self) {
        if self.is_context_slot_not_assigned_unreliable() {
            return;
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(
            &self.context_slot_not_assigned_is_unreliable,
            true,
            MEMORY_ORDER_RELAXED,
        );
        // Abort any in-flight concurrent compilations that may have relied on
        // NotAssigned and deoptimize existing optimized code.
        self.abort_concurrent_optimization(BlockingBehavior::Block);
        Deoptimizer::deoptimize_all(self.p());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/isolate.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
