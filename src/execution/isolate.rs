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
use crate::include::{v8_data, v8_isolate, v8_local_handle, v8_microtask_queue, v8_object, v8_profiler};
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{
    AccessType, CrashKeySize, ModifyCodeGenerationFromStringsResult, ModuleImportPhase, OOMDetails, WasmAsyncSuccess,
};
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
    WrappedIteratorFeedbackVector,
};
use crate::include::v8_isolate::{IsolatePriority, SuppressMicrotaskExecutionScope, UseCounterFeature};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, Maybe, NULL_MAYBE, NewWithZone, just};
use crate::include::v8_message::Message;
use crate::include::v8_metrics::{LongTaskStats, RecorderContextId};
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Allocator, PageAllocator, TaskRunner};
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
    AtomicBaseMemoryRange, AtomicBaseTrue, AtomicBool, AtomicCoverageMode, AtomicIsolatePriority, AtomicPtr,
    MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::lib::fstream::ofstream;
use crate::lib::functional::{__hash_impl, __policy_storage, function};
use crate::lib::hash_table::{
    HashNodePerIsolateThreadData, __hash_const_iterator, __hash_iterator, __hash_node, ne_hash_const_iterator,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::iterator::{__wrap_iter, back_inserter, ne, ne_wrap_iter, reverse_iterator};
use crate::lib::map::{MapUsizePairString, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, eq_x, make_unique_isolate, shared_ptr, unique_ptr};
use crate::lib::optional::{OptionalDestructBaseTrue, OptionalRecursiveMutexGuard, optional};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::queue::QueueFn;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_347_VALUE, SOURCE_LOCATION_IMPL_366_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::{eq, string};
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::tree::{TreeConstIteratorStringUsize, TreeNodeUsizePairString};
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type, forward_as_tuple_2, forward_as_tuple_9, tuple_1_2, tuple_2};
use crate::lib::type_traits::CallWithOpts;
use crate::lib::unordered_map::{UnorderedMapContext, UnorderedMapPerIsolateThreadData, __hash_map_iterator};
use crate::lib::unordered_set::UnorderedSetI32Ptr;
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, exchange_2, make_pair, pair};
use crate::lib::vector::{
    VectorHeapObjectHandle, VectorMicrotaskQueue, VectorSharedFunctionInfoHandle, VectorStackMemory, vector,
};
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::{JSDispatchHandleAliasTag, PerIsolateCompilerCache, UnicodeCache};
use crate::src::api::api::{Utils, to_api_handle, to_c_data_api_access_check_callback_tag};
use crate::src::api::api_arguments::{FunctionCallbackArguments, PropertyCallbackArguments};
use crate::src::ast::ast_value_factory;
use crate::src::ast::ast_value_factory::AstStringConstants;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BitField};
use crate::src::base::build_config::MINIMUM_OS_PAGE_SIZE;
use crate::src::base::flags::FlagsIsolateExecutionModeFlag;
use crate::src::base::hashing::{hash_combine_7, hash_combine_i32_2, hash_combine_usize_2};
use crate::src::base::iterator::reversed;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_ge, check_implies, check_ne_4, check_not_null, check_with_msg, cmp_eq_impl_10,
    cmp_eq_impl_9, cmp_eq_impl_bool, cmp_eq_impl_i32_2, cmp_eq_impl_tagged, cmp_eq_impl_usize, cmp_lt_impl_lhs, fatal,
    fatal_no_security_impact, unreachable, v8_fatal,
};
use crate::src::base::macros::{arraysize, is_aligned};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_u32;
use crate::src::base::platform::platform;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::memory::{aligned_alloc, aligned_free};
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::platform::platform::{OS, PreventNonDefaultParameters};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::platform::wrappers::fclose;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{AllowAllocation, JSDispatchHandle, SafeHeapObjectSize, SharedFlag};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::{ConstVector, vector_of_initializer_list, vector_of_with_size};
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::bigint::bigint::Processor;
use crate::src::builtins::builtins;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_effects_analyzer::BuiltinsEffectsAnalyzer;
use crate::src::builtins::builtins_promise::PromiseBuiltins;
use crate::src::builtins::constants_table_builder::BuiltinsConstantsTableBuilder;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::compiler::AsLocalIsolate;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::handler_table::{CatchPrediction, HandlerTable};
use crate::src::codegen::x64::constants_x64::MAX_PC_RELATIVE_CODE_RANGE_IN_MB;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, BlockingBehavior, GarbageCollectionReason, HeapObjectReferenceType,
    ISOLATE_DATA_ALIGNMENT, IsolateExecutionModeFlag, MinimumCapacity, NULL_JS_DISPATCH_HANDLE, NewJSObjectType,
    PLATFORM_REQUIRES_CODE_RANGE, PtrComprCageBase, RELAXED_LOAD, SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD,
    SYSTEM_POINTER_SIZE, ShouldThrow, StoreOrigin, TAGGED_SIZE, ThreadKind, is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, PtrComprCageAccessScope, V8HeapCompressionScheme};
use crate::src::compiler::node_observer::NodeObserver;
use crate::src::compiler::turboshaft::wasm_revec_phase::WasmRevecVerifier;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::flags::bitand_isolate_execution_mode_flag_2;
use crate::src::copies::base::logging::{
    cmp_eq_impl_code_kind, cmp_eq_impl_stack_state, cmp_ne_impl_stack_memory, cmp_ne_impl_u32,
};
use crate::src::copies::include::v8_maybe::nothing_debug_async_action_type;
use crate::src::copies::lib::algorithm::{merge, remove_if_compact_microtask_queues_closure};
use crate::src::copies::lib::memory::{make_shared_counters, make_shared_recorder, make_unique_lazy_compile_dispatcher};
use crate::src::copies::lib::ostream::endl;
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
    ApiAccessorExitFrame, ApiCallbackExitFrame, ApiNamedAccessorExitFrame, BaselineFrame, BuiltinFrame,
    BuiltinFrameSummary, CommonFrame, CommonFrameWithJSLinkage, DebuggableStackFrameIterator, FrameSummaries,
    FrameSummary, InnerPointerToCodeCache, InterpretedFrame, JavaScriptBuiltinContinuationFrame,
    JavaScriptBuiltinContinuationWithCatchFrame, JavaScriptFrame, JavaScriptFrameSummary, JavaScriptStackFrameIterator,
    OptimizedJSFrame, StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFramePrintMode, StackHandler,
    StackHandlerConstants, StubFrame, UnoptimizedJSFrame, WasmFrame, WasmFrameSummary, WasmInlinedFrameSummary,
};
use crate::src::execution::futex_emulation::{FutexEmulation, FutexWaitListNode};
use crate::src::execution::isolate_data::{IsolateData, JSBuiltinDispatchHandleRoot, JSBuiltinDispatchHandleRootIdx};
use crate::src::execution::local_isolate::{Call, LocalIsolate};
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
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesList};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::factory_base;
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, GetAndIncNextUniqueSfiId};
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{
    AlwaysAllocateScope, Heap, HeapObjectIterator, HeapObjectsFiltering, HeapState, IgnoreLocalGCRequests,
    LeaveHeapState,
};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::{ReadOnlyArtifacts, ReadOnlySpace};
use crate::src::heap::safepoint::{GlobalSafepoint, IsolateSafepoint};
use crate::src::heap::spaces::Space;
use crate::src::ic::stub_cache::StubCache;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::setup_isolate::SetupIsolateDelegate;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::interpreter::Interpreter;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::Logger;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::metrics::Recorder;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::numbers::conversions::{BigintProcessor, fast_d2_i_checked};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{heap_object, instance_type, visitors};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::allocation_site::{AllocationSite, AllocationSiteCache};
use crate::src::objects::api_callbacks::AccessCheckInfo;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::call_site_info::{
    CallSiteInfo, CallSiteInfoFields, CallSiteInfoFlag, serialize_call_site_info_should_throw,
};
use crate::src::objects::casting::{
    CastTraitsImpl, cast, is, trusted_cast, try_cast, try_cast_object_direct_handle, try_cast_tagged_union,
    try_cast_union_direct_handle,
};
use crate::src::objects::code::{Code, GcSafeCode};
use crate::src::objects::code_kind::{CodeKind, code_kind_can_deoptimize};
use crate::src::objects::contexts::{ContextField, NativeContext};
use crate::src::objects::debug_objects::{ErrorStackData, ExecutionMode, StackFrameInfo, StackTraceInfo};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{ArrayList, DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::is_async_function;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase, RegisteredSymbolTable,
    RegisteredSymbolTableShape,
};
use crate::src::objects::heap_object::{
    HeapObject, is_async_resume_task, is_error_stack_data, is_feedback_vector_heap_object, is_fixed_array,
    is_function_template_info, is_js_async_function_object, is_js_error, is_js_function_heap_object,
    is_js_generator_object_heap_object, is_js_global_proxy_heap_object, is_js_object,
    is_js_primitive_wrapper_heap_object, is_js_promise, is_js_promise_heap_object, is_js_receiver, is_map,
    is_native_context_heap_object, is_promise_capability_heap_object, is_promise_reaction,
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
use crate::src::objects::intl_objects::{DefaultLocale, Intl};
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
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{
    AsIsolate, CastTraitsBytecodeArray, CastTraitsCode, CastTraitsJSFunction, Object, Relocatable, WriteBarrierMode,
    is_constructor_heap_object, is_string_set, is_string_wrapper, is_string_wrapper_heap_object, print,
};
use crate::src::objects::oddball::{Null, Undefined};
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
use crate::src::objects::string::{EqualityType, InternalizedString};
use crate::src::objects::string_forwarding_table::StringForwardingTable;
use crate::src::objects::string_set::StringSet;
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, make_weak};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{
    JSAny, JSPrototype, MaybeObject, Number, Union, Union3, UnionJSFunction, UnionJSProxyJSGeneratorObject,
    UnionStringFixedArray, UnionStringHole,
};
use crate::src::objects::visitors::RootVisitor;
use crate::src::profiler::heap_profiler::HeapProfiler;
use crate::src::profiler::tracing_cpu_profiler::TracingCpuProfilerImpl;
use crate::src::regexp::regexp_stack::Stack;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, inc};
use crate::src::runtime::runtime::RuntimeState;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableEntry};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTableEntry, ExternalPointerTableSpace, ManagedResource,
};
use crate::src::sandbox::isolate::{ForSandbox, IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::{JSDispatchEntry, JSDispatchTable};
use crate::src::sandbox::segmented_table::{SegmentedTable, SegmentedTableBase, UnsealReadOnlySegmentScope};
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::snapshot::deserializer;
use crate::src::snapshot::deserializer::Root;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData, OffHeapInstructionStream};
use crate::src::snapshot::embedded::embedded_file_writer_interface::EmbeddedFileWriterInterface;
use crate::src::snapshot::shared_heap_deserializer::SharedHeapDeserializer;
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::startup_deserializer::StartupDeserializer;
use crate::src::strings::string_stream::{
    FixedStringAllocator, HeapStringAllocator, ObjectPrintMode, StringAllocator, StringStream,
};
use crate::src::tasks::cancelable_task::CancelableTaskManager;
use crate::src::trap_handler::handler_outside::set_landing_pad;
use crate::src::utils::address_map::{AddressToIndexHashMap, HeapObjectToIndexHashMap};
use crate::src::utils::allocation::{Malloced, VirtualMemoryCage};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::{OFStream, StdoutStream};
use crate::src::utils::utils::{get_current_stack_position, print_f, print_f_io_file, print_isolate};
use crate::src::wasm::stacks::{StackMemory, StackPool, StackState};
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeKind, WasmCodeLookupCache, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_engine::{WasmEngine, WasmOrphanedGlobalHandle, get_wasm_code_manager, get_wasm_engine};
use crate::src::wasm::wasm_objects::{WasmMemoryObject, WasmResumeData, WasmSuspenderObject};
use crate::src::zone::accounting_allocator::{AccountingAllocator, TracingAccountingAllocator};
use crate::src::zone::zone::Zone;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::Context;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Platform;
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
use crate::src::bigint::bigint;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts;
#[cfg(feature = "libv8.so")]
use crate::src::objects::contexts::Context;
#[cfg(feature = "libv8.so")]
use crate::src::objects::string::String;

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn default_wasm_async_resolve_promise_callback_plain(
    p0: *mut v8_isolate::Isolate,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) {
    default_wasm_async_resolve_promise_callback(
        p0,
        rt::same_bytes(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        WasmAsyncSuccess::from_raw(p4),
    )
}

macro_rules! return_failure_if_exception {
    ($isolate:expr) => {
        if crate::src::execution::isolate::Isolate::has_exception($isolate) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use return_failure_if_exception;

macro_rules! return_failure_if_exception_detector {
    ($isolate:expr) => {
        if crate::src::execution::isolate::Isolate::has_exception($isolate) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use return_failure_if_exception_detector;

macro_rules! return_exception_if_exception {
    ($isolate:expr) => {
        if crate::src::execution::isolate::Isolate::has_exception($isolate) {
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
    ($call:expr, $isolate:expr) => {
        let mut result = crate::src::handles::handles::DirectHandle::<crate::src::objects::objects::Object>::new();
        if !$call.to(&raw mut result) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        return result.deref_object();
    };
    ($result:ident, $call:expr, $isolate:expr) => {
        let mut $result = crate::src::handles::handles::DirectHandle::<crate::src::objects::objects::Object>::new();
        if !$call.to(&raw mut $result) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        return $result.deref_object();
    };
}
pub(crate) use return_result_or_failure;

macro_rules! return_result_or_failure_2 {
    ($call:expr, $isolate:expr) => {
        let mut result = crate::src::handles::handles::DirectHandle::<crate::src::objects::string::String>::new();
        if !$call.to(&raw mut result) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        return crate::src::objects::tagged::TaggedObject::from_tagged_impl(result.deref().base.base);
    };
}
pub(crate) use return_result_or_failure_2;

macro_rules! return_result_or_failure_3 {
    ($call:expr, $isolate:expr) => {
        let mut result = crate::src::handles::handles::DirectHandle::<crate::src::objects::js_objects::JSObject>::new();
        if !$call.to(&raw mut result) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        return crate::src::objects::tagged::TaggedObject::from_tagged_impl(result.deref().base.base);
    };
}
pub(crate) use return_result_or_failure_3;

macro_rules! return_result_or_failure_4 {
    ($call:expr, $isolate:expr) => {
        let mut result = crate::src::handles::handles::DirectHandle::<crate::src::objects::js_array::JSArray>::new();
        if !$call.to(&raw mut result) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
        return crate::src::objects::tagged::TaggedObject::from_tagged_impl(result.deref().base.base);
    };
}
pub(crate) use return_result_or_failure_4;

macro_rules! assign_return_failure_on_exception {
    ($dst:expr, $call:expr, $isolate:expr) => {
        if !$call.to($dst) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception;

macro_rules! assign_return_failure_on_exception_2 {
    ($dst:expr, $call:expr, $isolate:expr) => {
        if !$call.to_direct_handle($dst) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception_2;

macro_rules! assign_return_failure_on_exception_3 {
    ($dst:expr, $call:expr, $isolate:expr) => {
        if !$call.to_object($dst) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception_3;

macro_rules! assign_return_failure_on_exception_4 {
    ($dst:expr, $call:expr, $isolate:expr) => {
        if !crate::include::v8_maybe::Maybe::<f64>::to(&$call, $dst) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::roots::roots::ReadOnlyRoots::from_isolate($isolate).exception().base.base.base,
            );
        }
    };
}
pub(crate) use assign_return_failure_on_exception_4;

macro_rules! assign_return_on_exception {
    ($dst:expr, $call:expr) => {
        if !$call.to_direct_handle($dst) {
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception;

macro_rules! assign_return_on_exception_2 {
    ($dst:expr, $call:expr) => {
        if !$call.to_direct_handle($dst) {
            return crate::include::v8_maybe::Maybe::<bool>::from_null_maybe_type_bool(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception_2;

macro_rules! assign_return_on_exception_3 {
    ($dst:expr, $call:expr) => {
        if !$call.to($dst) {
            return crate::include::v8_maybe::Maybe::<bool>::from_null_maybe_type_bool(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception_3;

macro_rules! assign_return_on_exception_4 {
    ($dst:expr, $call:expr) => {
        if !$call.to($dst) {
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use assign_return_on_exception_4;

macro_rules! throw_new_error_return_failure {
    ($isolate:expr, $method_name:expr) => {
        return crate::src::execution::isolate::Isolate::throw($isolate, crate::src::objects::tagged::TaggedObject::from_tagged_impl(crate::src::heap::factory::Factory::new_type_error_with_args_string(crate::src::execution::isolate::Isolate::factory($isolate), crate::src::common::message_template::MessageTemplate::TypedArrayDetachedErrorOperation, crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::new_string_from_ascii_checked(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>, $method_name, crate::src::common::globals::AllocationType::Young)).deref().base.base), std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(), false);
    };
    ($isolate:expr) => {
        return crate::src::execution::isolate::Isolate::throw($isolate, crate::src::objects::tagged::TaggedObject::from_tagged_impl(crate::src::heap::factory::Factory::new_type_error_with_args_internalized_string(crate::src::execution::isolate::Isolate::factory($isolate), crate::src::common::message_template::MessageTemplate::ArgumentIsNonString, crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::input_string::<crate::src::execution::isolate::Isolate>(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>)).deref().base.base), std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(), false);
    };
}
pub(crate) use throw_new_error_return_failure;

macro_rules! throw_new_error_return_failure_2 {
    ($isolate:expr, $method_name:expr) => {
        return crate::src::execution::isolate::Isolate::throw($isolate, crate::src::objects::tagged::TaggedObject::from_tagged_impl(crate::src::heap::factory::Factory::new_range_error_with_args_string(crate::src::execution::isolate::Isolate::factory($isolate), crate::src::common::message_template::MessageTemplate::InvalidArrayBufferResizeLength, crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::new_string_from_ascii_checked(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>, $method_name, crate::src::common::globals::AllocationType::Young)).deref().base.base), std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(), false);
    };
    ($isolate:expr) => {
        return crate::src::execution::isolate::Isolate::throw($isolate, crate::src::objects::tagged::TaggedObject::from_tagged_impl(crate::src::heap::factory::Factory::new_type_error(crate::src::execution::isolate::Isolate::factory($isolate), crate::src::common::message_template::MessageTemplate::StrictPoisonPill).deref().base.base), std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(), false);
    };
}
pub(crate) use throw_new_error_return_failure_2;

macro_rules! throw_new_error_return_failure_3 {
    ($isolate:expr, $method_name:expr) => {
        return crate::src::execution::isolate::Isolate::throw($isolate, crate::src::objects::tagged::TaggedObject::from_tagged_impl(crate::src::heap::factory::Factory::new_reference_error_with_args_string(crate::src::execution::isolate::Isolate::factory($isolate), crate::src::common::message_template::MessageTemplate::DisposableStackIsDisposed, crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::new_string_from_ascii_checked(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>, $method_name, crate::src::common::globals::AllocationType::Young)).deref().base.base), std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(), false);
    };
}
pub(crate) use throw_new_error_return_failure_3;

macro_rules! throw_new_error_return_failure_4 {
    ($isolate:expr, $text:literal) => {
        return crate::src::execution::isolate::Isolate::throw($isolate, crate::src::objects::tagged::TaggedObject::from_tagged_impl(crate::src::heap::factory::Factory::new_type_error_with_2_args_internalized_string_string(crate::src::execution::isolate::Isolate::factory($isolate), crate::src::common::message_template::MessageTemplate::NotGeneric, crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::new_string_from_ascii_checked(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>, $text.as_ptr(), crate::src::common::globals::AllocationType::Young), crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::number_string::<crate::src::execution::isolate::Isolate>(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>)).deref().base.base), std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(), false);
    };
}
pub(crate) use throw_new_error_return_failure_4;

macro_rules! throw_new_error_return_value {
    ($value:expr, $isolate:expr, $found_string:expr, $method_str:expr, $property:expr) => {
        crate::src::execution::isolate::Isolate::throw(
            $isolate,
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory::Factory::new_range_error_with_3_args_string_direct_handle(
                    crate::src::execution::isolate::Isolate::factory($isolate),
                    crate::src::common::message_template::MessageTemplate::ValueOutOfRange,
                    $found_string,
                    $method_str,
                    $property,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        return $value;
    };
}
pub(crate) use throw_new_error_return_value;

macro_rules! throw_new_error {
    ($isolate:expr) => {
        crate::src::execution::isolate::Isolate::throw(
            $isolate,
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory::Factory::new_range_error(
                    crate::src::execution::isolate::Isolate::factory($isolate),
                    crate::src::common::message_template::MessageTemplate::IcuError,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $ret:expr) => {
        crate::src::execution::isolate::Isolate::throw(
            $isolate,
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory::Factory::new_range_error(
                    crate::src::execution::isolate::Isolate::factory($isolate),
                    crate::src::common::message_template::MessageTemplate::InvalidArgument,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        *$ret = crate::include::v8_maybe::Maybe::<
            crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString,
        >::from_null_maybe_type_unicode_string(crate::include::v8_maybe::NULL_MAYBE);
        return;
    };
    ($isolate:expr, $locale:expr, $ret:expr) => {
        crate::src::execution::isolate::Isolate::throw(
            $isolate,
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory::Factory::new_range_error_with_args_string(
                    crate::src::execution::isolate::Isolate::factory($isolate),
                    crate::src::common::message_template::MessageTemplate::InvalidLanguageTag,
                    crate::src::heap::factory::Factory::new_string_from_utf8(
                        crate::src::execution::isolate::Isolate::factory($isolate),
                        crate::lib::string::string::to_string_view(&raw const $locale),
                        crate::src::common::globals::AllocationType::Young,
                    )
                    .to_handle_checked(),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        *$ret = crate::include::v8_maybe::Maybe::<crate::lib::string::string>::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
        return;
    };
}
pub(crate) use throw_new_error;

macro_rules! throw_new_error_2 {
    ($isolate:expr) => {
        crate::src::execution::isolate::Isolate::throw(
            $isolate,
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory::Factory::new_type_error(
                    crate::src::execution::isolate::Isolate::factory($isolate),
                    crate::src::common::message_template::MessageTemplate::IcuError,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $ret:expr) => {
        crate::src::execution::isolate::Isolate::throw(
            $isolate,
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory::Factory::new_range_error_with_args_string(
                    crate::src::execution::isolate::Isolate::factory($isolate),
                    crate::src::common::message_template::MessageTemplate::Temporal,
                    crate::src::heap::factory::Factory::new_string_from_static_chars::<25>(
                        crate::src::execution::isolate::Isolate::factory($isolate),
                        crate::src::objects::js_temporal_objects::MONTH_CODE_OUT_OF_RANGE.p(),
                        crate::src::common::globals::AllocationType::Young,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        *$ret = crate::include::v8_maybe::Maybe::<crate::lib::string::string>::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
        return;
    };
}
pub(crate) use throw_new_error_2;

macro_rules! throw_new_error_3 {
    ($isolate:expr) => {
        let isolate = $isolate;
        crate::src::execution::isolate::Isolate::throw(
            isolate,
            crate::src::heap::factory::Factory::new_invalid_string_length_error(
                crate::src::execution::isolate::Isolate::factory(isolate),
            )
            .deref_object(),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $name:expr) => {
        crate::src::execution::isolate::Isolate::throw(
            $isolate,
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory::Factory::new_reference_error_with_args_string(
                    crate::src::execution::isolate::Isolate::factory($isolate),
                    crate::src::common::message_template::MessageTemplate::NotDefined,
                    $name,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
}
pub(crate) use throw_new_error_3;

macro_rules! throw_new_error_4 {
    ($isolate:expr) => {
        let isolate = $isolate;
        crate::src::execution::isolate::Isolate::throw(
            isolate,
            crate::src::heap::factory::Factory::new_invalid_string_length_error(
                crate::src::execution::isolate::Isolate::factory(isolate),
            )
            .deref_object(),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
            crate::include::v8_maybe::NULL_MAYBE,
        );
    };
    ($isolate:expr, $ret:expr) => {
        crate::src::execution::isolate::Isolate::throw(
            $isolate,
            crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory::Factory::new_type_error(
                    crate::src::execution::isolate::Isolate::factory($isolate),
                    crate::src::common::message_template::MessageTemplate::IcuError,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
            false,
        );
        *$ret = crate::include::v8_maybe::Maybe::<
            crate::lib::third_party::icu::source::i18n::unicode::formattednumber::FormattedNumber,
        >::from_null_maybe_type(crate::include::v8_maybe::NULL_MAYBE);
        return;
    };
}
pub(crate) use throw_new_error_4;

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
            return crate::src::handles::maybe_handles::MaybeHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use return_on_exception;

macro_rules! return_failure {
    ($isolate:expr, $should_throw:expr) => {
        if $should_throw == crate::src::common::globals::ShouldThrow::DontThrow {
            return crate::include::v8_maybe::just::<bool>(false);
        } else {
            crate::src::execution::isolate::Isolate::throw(
                $isolate,
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    crate::src::heap::factory::Factory::new_type_error(
                        crate::src::execution::isolate::Isolate::factory($isolate),
                        crate::src::common::message_template::MessageTemplate::WasmObjectsAreOpaque,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
                false,
            );
            return crate::src::copies::include::v8_maybe::nothing_bool();
        }
    };
    ($isolate:expr, $should_throw:expr, $it:expr, $property_name:expr) => {
        if matches!($should_throw, crate::src::common::globals::ShouldThrow::DontThrow) {
            return crate::include::v8_maybe::just::<bool>(false);
        } else {
            crate::src::execution::isolate::Isolate::throw(
                $isolate,
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    crate::src::heap::factory::Factory::new_type_error_with_args::<
                        crate::src::handles::handles::DirectHandle<crate::src::objects::name::Name>,
                        crate::src::objects::name::Name,
                    >(
                        crate::src::execution::isolate::Isolate::factory($isolate),
                        crate::src::common::message_template::MessageTemplate::RedefineDisallowed,
                        if !$it.is_null() {
                            crate::src::objects::lookup::LookupIterator::get_name($it)
                        } else {
                            $property_name
                        },
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
                false,
            );
            return crate::src::copies::include::v8_maybe::nothing_bool();
        }
    };
    ($isolate:expr, $should_throw:expr, $key:expr) => {
        if matches!($should_throw, crate::src::common::globals::ShouldThrow::DontThrow) {
            return crate::include::v8_maybe::just::<bool>(false);
        } else {
            crate::src::execution::isolate::Isolate::throw(
                $isolate,
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    crate::src::heap::factory::Factory::new_type_error_with_args_object(
                        crate::src::execution::isolate::Isolate::factory($isolate),
                        crate::src::common::message_template::MessageTemplate::RedefineDisallowed,
                        $key,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
                false,
            );
            return crate::src::copies::include::v8_maybe::nothing_bool();
        }
    };
}
pub(crate) use return_failure;

macro_rules! return_failure_2 {
    ($isolate:expr, $should_throw:expr, $it:expr) => {
        if matches!($should_throw, crate::src::common::globals::ShouldThrow::DontThrow) {
            return crate::include::v8_maybe::just::<bool>(false);
        } else {
            crate::src::execution::isolate::Isolate::throw(
                $isolate,
                crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                    crate::src::heap::factory::Factory::new_type_error_with_2_args::<
                        crate::src::handles::handles::DirectHandle<crate::src::objects::name::Name>,
                        crate::src::handles::handles::DirectHandle<crate::src::objects::union::JSAny>,
                        crate::src::objects::name::Name,
                        crate::src::objects::union::JSAny,
                    >(
                        crate::src::execution::isolate::Isolate::factory($isolate),
                        crate::src::common::message_template::MessageTemplate::StrictCannotSetProperty,
                        crate::src::objects::lookup::LookupIterator::get_name($it),
                        crate::src::objects::lookup::LookupIterator::get_receiver($it),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<crate::src::execution::messages::MessageLocation>(),
                false,
            );
            return crate::src::copies::include::v8_maybe::nothing_bool();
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
        if !crate::include::v8_maybe::Maybe::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone>::move_to_time_zone(&mut $call, $dst) {
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(crate::include::v8_maybe::NULL_MAYBE);
        }
    };
}
pub(crate) use move_return_on_exception;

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
    pub isolate_group: *mut IsolateGroup,
    pub heap: Heap,
    pub read_only_heap: *mut ReadOnlyHeap,
    /// These are guaranteed empty when !owns_string_tables().
    pub string_table: unique_ptr<StringTable, default_delete<StringTable>>,
    pub string_forwarding_table: unique_ptr<StringForwardingTable, default_delete<StringForwardingTable>>,
    pub id: i32,
    pub entry_stack: AtomicPtr<*mut EntryStackItem>,
    pub stack_trace_nesting_level: i32,
    pub was_locker_ever_used: AtomicBool,
    pub incomplete_message: *mut StringStream,
    pub bootstrapper: *mut Bootstrapper,
    pub tiering_manager: *mut TieringManager,
    pub compilation_cache: *mut CompilationCache,
    pub async_counters: shared_ptr<Counters>,
    pub break_access: RecursiveMutex,
    pub feedback_vector_access: Mutex,
    pub internalized_string_access: Mutex,
    pub full_transition_array_access: Mutex,
    pub shared_function_info_access: Mutex,
    pub map_updater_access: Mutex,
    pub boilerplate_migration_access: Mutex,
    pub v8_file_logger: *mut V8FileLogger,
    pub load_stub_cache: *mut StubCache,
    pub store_stub_cache: *mut StubCache,
    pub define_own_stub_cache: *mut StubCache,
    pub has_stub_cache: *mut StubCache,
    pub current_deoptimizer: *mut Deoptimizer,
    pub deoptimizer_lazy_throw: bool,
    pub materialized_object_store: *mut MaterializedObjectStore,
    pub capture_stack_trace_for_uncaught_exceptions: bool,
    pub stack_trace_for_uncaught_exceptions_frame_limit: i32,
    pub stack_trace_for_uncaught_exceptions_options: StackTraceOptions,
    pub descriptor_lookup_cache: *mut DescriptorLookupCache,
    pub unicode_cache: *mut UnicodeCache,
    pub allocator: *mut AccountingAllocator,
    pub inner_pointer_to_code_cache: *mut InnerPointerToCodeCache,
    pub global_handles: *mut GlobalHandles,
    pub traced_handles: TracedHandles,
    pub eternal_handles: *mut EternalHandles,
    pub thread_manager: *mut ThreadManager,
    pub bigint_processor: *mut Processor,
    pub runtime_state: RuntimeState,
    pub builtins: Builtins,
    pub builtins_effects_analyzer: *mut BuiltinsEffectsAnalyzer,
    pub setup_delegate: *mut SetupIsolateDelegate,
    pub num_active_deserializers: atomic<i32, AtomicBaseTrue<i32>>,
    pub regexp_stack: *mut Stack,
    pub regexp_indices: vector<i32, allocator<i32>>,
    /// Necessary in order to avoid memory leaks in the presence of
    /// TerminateExecution exceptions.
    pub active_dynamic_regexp_result_vectors: UnorderedSetI32Ptr,
    pub date_cache: *mut DateCache,
    pub random_number_generator: *mut RandomNumberGenerator,
    pub fuzzer_rng: *mut RandomNumberGenerator,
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
    pub debug: *mut Debug,
    pub logger: *mut Logger,
    pub ast_string_constants: *const AstStringConstants,
    pub interpreter: *mut Interpreter,
    pub compiler_cache: *mut PerIsolateCompilerCache,
    /// The following zone is for compiler-related objects that should live
    /// through all compilations (and thus all JSHeapBroker instances).
    pub compiler_zone: *mut Zone,
    pub lazy_compile_dispatcher: unique_ptr<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>,
    pub baseline_batch_compiler: *mut BaselineBatchCompiler,
    pub maglev_concurrent_dispatcher: *mut MaglevConcurrentDispatcher,
    pub api_interrupts_queue: QueueFn,
    pub api_interrupt_depth: i32,
    pub exception_behavior: Option<unsafe fn(*const i8, *const i8)>,
    pub oom_behavior: Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    pub oom_callback_data: *mut rt::c_void,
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
    pub relocatable_top: *mut Relocatable,
    pub string_stream_debug_object_cache: *mut VectorHeapObjectHandle,
    pub string_stream_current_security_token: TaggedObject,
    pub api_external_references: *const isize,
    pub external_reference_map: *mut AddressToIndexHashMap,
    pub root_index_map: *mut HeapObjectToIndexHashMap,
    pub code_tracer: *mut CodeTracer,
    pub promise_reject_callback: Option<unsafe fn(PromiseRejectMessage)>,
    pub exception_propagation_callback: Option<unsafe fn(ExceptionPropagationMessage)>,
    pub snapshot_blob: *const StartupData,
    pub code_and_metadata_size: i32,
    pub bytecode_and_metadata_size: i32,
    pub external_script_source_size: i32,
    pub num_cpu_profilers: usize,
    pub formatting_stack_trace: bool,
    pub disable_bytecode_flushing: bool,
    pub last_console_context_id: i32,
    pub inspector: *mut V8Inspector,
    pub node_observer: *mut NodeObserver,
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
    pub optimizing_compile_dispatcher: *mut OptimizingCompileDispatcher,
    pub persistent_handles_list: unique_ptr<PersistentHandlesList, default_delete<PersistentHandlesList>>,
    pub force_slow_path: bool,
    /// Certain objects may be allocated in RO space if suitable for the snapshot.
    pub enable_ro_allocation_for_snapshot: bool,
    pub initialized: bool,
    pub jitless: bool,
    pub next_optimization_id: atomic<i32, AtomicBaseTrue<i32>>,
    pub next_unique_sfi_id: atomic<u32, AtomicBaseTrue<u32>>,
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
    pub builtins_constants_table_builder: *mut BuiltinsConstantsTableBuilder,
    pub embedded_blob_code: *const u8,
    pub embedded_blob_code_size: u32,
    pub embedded_blob_data: *const u8,
    pub embedded_blob_data_size: u32,
    pub array_buffer_allocator: *mut ArrayBufferAllocator,
    pub array_buffer_allocator_shared: shared_ptr<ArrayBufferAllocator>,
    pub array_buffer_max_size: usize,
    pub task_runner: shared_ptr<TaskRunner>,
    pub futex_wait_list_node: FutexWaitListNode,
    pub cancelable_task_manager: *mut CancelableTaskManager,
    pub console_delegate: BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>,
    pub async_event_delegate: *mut AsyncEventDelegate,
    pub promise_hook_flags: u32,
    pub current_async_task_id: u32,
    pub main_thread_local_isolate: unique_ptr<LocalIsolate, default_delete<LocalIsolate>>,
    pub abort_on_uncaught_exception_callback: Option<unsafe fn(*mut v8_isolate::Isolate) -> bool>,
    pub allow_atomics_wait: bool,
    pub managed_ptr_destructors_mutex: Mutex,
    pub managed_ptr_destructors_head: *mut ManagedPtrDestructor,
    /// This is only maintained by the shared-space isolate, otherwise it is
    /// always null.
    pub shared_managed_ptr_destructors_head: *mut ManagedPtrDestructor,
    pub elements_deletion_counter: usize,
    pub tracing_cpu_profiler: unique_ptr<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>,
    pub embedded_file_writer: *mut EmbeddedFileWriterInterface,
    pub prepare_stack_trace_callback: Option<unsafe fn(usize, usize, usize) -> MaybeLocal<Value>>,
    /// TODO(kenton@cloudflare.com): This mutex can be removed if
    /// thread_data_table is always accessed under the isolate lock. I do not
    /// know if this is the case, so I'm preserving it for now.
    pub thread_data_table_mutex: Mutex,
    pub thread_data_table: ThreadDataTable,
    /// Stores the isolate containing the shared space.
    pub shared_space_isolate: optional<*mut Isolate>,
    /// Stores the external pointer table space for the shared external pointer
    /// table.
    pub shared_external_pointer_space: *mut ExternalPointerTableSpace,
    /// Stores the trusted pointer table space for the shared trusted pointer
    /// table.
    pub shared_trusted_pointer_space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
    /// Client isolates list managed by GlobalSafepoint.
    pub global_safepoint_prev_client_isolate: *mut Isolate,
    pub global_safepoint_next_client_isolate: *mut Isolate,
    /// A signal-safe vector of heap pages containing code. Used with the
    /// v8::Unwinder API.
    pub code_pages: AtomicPtr<*mut vector<MemoryRange, allocator<MemoryRange>>>,
    pub code_pages_buffer1: vector<MemoryRange, allocator<MemoryRange>>,
    pub code_pages_buffer2: vector<MemoryRange, allocator<MemoryRange>>,
    /// The mutex only guards adding pages, the retrieval is signal safe.
    pub code_pages_mutex: Mutex,
    /// Stack size set with ResourceConstraints or Isolate::set_stack_limit, in
    /// bytes. This is initialized with value of --stack-size.
    pub stack_size: usize,
    pub wasm_shared_canonical_types_mutex: Mutex,
    pub wasm_code_look_up_cache: *mut WasmCodeLookupCache,
    pub wasm_stacks: VectorStackMemory,
    pub wasm_orphaned_handle: *mut WasmOrphanedGlobalHandle,
    pub stack_pool: StackPool,
    pub allocate_crash_key_string_callback: function_4<*const i8, i32, *mut rt::c_void>,
    pub set_crash_key_string_callback: function_5<*const __policy_storage, *mut rt::c_void, *mut string_view>,
    pub wasm_revec_verifier_for_test: *mut WasmRevecVerifier,
    pub is_frozen: bool,
}

/// A thread has a PerIsolateThreadData instance for each isolate that it has
/// entered. That instance is allocated when the isolate is initially entered
/// and reused on subsequent entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerIsolateThreadData {
    pub isolate: *mut Isolate,
    pub thread_id: ThreadId,
    pub stack_limit: usize,
    pub thread_state: *mut ThreadState,
}

impl PerIsolateThreadData {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, thread_id: ThreadId) -> Self {
        Self { isolate, thread_id, stack_limit: 0, thread_state: std::ptr::null_mut::<ThreadState>() }
    }

    #[inline]
    pub unsafe fn thread_id(this: *const Self) -> ThreadId { (*this).thread_id }

    #[inline]
    pub unsafe fn set_stack_limit(this: *mut Self, v: usize) { (*this).stack_limit = v; }

    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit }

    #[inline]
    pub unsafe fn set_thread_state(this: *mut Self, v: *mut ThreadState) { (*this).thread_state = v; }

    #[inline]
    pub unsafe fn thread_state(this: *const Self) -> *mut ThreadState { (*this).thread_state }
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
    pub isolate: *mut Isolate,
    pub exception: Handle<Object>,
}

impl rt::Destroy for ExceptionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionScope) { ExceptionScope::destroy(this) }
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
    pub isolate: *mut Isolate,
    pub saved_depth: i32,
}

impl PauseApiInterruptScopeForTesting {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate, saved_depth: (*isolate).api_interrupt_depth };
        (*this.isolate).api_interrupt_depth = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).isolate).api_interrupt_depth = (*this).saved_depth; }
}

impl rt::Destroy for PauseApiInterruptScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseApiInterruptScopeForTesting) { PauseApiInterruptScopeForTesting::destroy(this) }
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
    pub isolate: *mut Isolate,
}

impl EnableRoAllocationForSnapshotScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate };
        check!(!(*this.isolate).enable_ro_allocation_for_snapshot, c"!isolate_->enable_ro_allocation_for_snapshot_");
        (*this.isolate).enable_ro_allocation_for_snapshot = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        check!((*(*this).isolate).enable_ro_allocation_for_snapshot, c"isolate_->enable_ro_allocation_for_snapshot_");
        (*(*this).isolate).enable_ro_allocation_for_snapshot = false;
    }
}

impl rt::Destroy for EnableRoAllocationForSnapshotScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnableRoAllocationForSnapshotScope) {
        EnableRoAllocationForSnapshotScope::destroy(this)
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
        __hash_impl::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(t.to_integer())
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
    pub previous_thread_data: *mut PerIsolateThreadData,
    pub previous_isolate: *mut Isolate,
    pub previous_item: *mut EntryStackItem,
}

impl EntryStackItem {
    #[inline]
    pub unsafe fn new(
        previous_thread_data: *mut PerIsolateThreadData,
        previous_isolate: *mut Isolate,
        previous_item: *mut Self,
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
    pub unsafe fn new() -> Self { Self { locales: string::new(), obj: <shared_ptr<UMemory>>::new() } }

    #[inline]
    pub unsafe fn with_locales(locales: *mut string, mut obj: shared_ptr<UMemory>) -> Self {
        let _obj = rt::guard(&raw mut obj);
        Self { locales: string::new_copy(locales), obj: <shared_ptr<UMemory>>::new_move(&raw mut obj) }
    }
}

impl rt::Destroy for ICUObjectCacheEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut ICUObjectCacheEntry) { ICUObjectCacheEntry::destroy(this) }
}

impl Isolate {
    /// Returns the isolate inside which the current thread is running or nullptr.
    #[inline(always)]
    pub unsafe fn try_get_current() -> *mut Self {
        // Returns the isolate inside which the current thread is running or nullptr.
        *G_CURRENT_ISOLATE.p()
    }

    /// Returns the isolate inside which the current thread is running.
    #[inline(always)]
    pub unsafe fn Current() -> *mut Self {
        let isolate = Self::try_get_current();
        isolate
    }

    /// True if at least one thread Enter'ed this isolate.
    #[inline]
    pub unsafe fn is_in_use(this: *mut Self) -> bool {
        !__atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::to_entry_stack_item_ptr(
            &raw const (*this).entry_stack.base,
        )
        .is_null()
    }

    /// Mutex for serializing access to break control structures.
    #[inline]
    pub unsafe fn break_access(this: *mut Self) -> *mut RecursiveMutex { &raw mut (*this).break_access }

    /// Shared mutex for allowing thread-safe concurrent reads of FeedbackVectors.
    #[inline]
    pub unsafe fn feedback_vector_access(this: *mut Self) -> *mut Mutex { &raw mut (*this).feedback_vector_access }

    /// Shared mutex for allowing thread-safe concurrent reads of
    /// InternalizedStrings.
    #[inline]
    pub unsafe fn internalized_string_access(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).internalized_string_access
    }

    /// Shared mutex for allowing thread-safe concurrent reads of TransitionArrays
    /// of kind FullTransitionArray.
    #[inline]
    pub unsafe fn full_transition_array_access(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).full_transition_array_access
    }

    /// Shared mutex for allowing thread-safe concurrent reads of
    /// SharedFunctionInfos.
    #[inline]
    pub unsafe fn shared_function_info_access(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).shared_function_info_access
    }

    /// Protects (most) map update operations, see also MapUpdater.
    #[inline]
    pub unsafe fn map_updater_access(this: *mut Self) -> *mut Mutex { &raw mut (*this).map_updater_access }

    /// Protects JSObject boilerplate migrations (i.e. calls to migrate_instance on
    /// boilerplate objects; elements kind transitions are *not* protected).
    /// Note this lock interacts with `map_updater_access` as follows
    ///
    /// - boilerplate migrations may trigger map updates.
    /// - if so, `boilerplate_migration_access` is locked before
    ///   `map_updater_access`.
    /// - backgrounds threads must use the same lock order to avoid deadlocks.
    #[inline]
    pub unsafe fn boilerplate_migration_access(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).boilerplate_migration_access
    }

    #[inline]
    pub unsafe fn wasm_shared_canonical_types_mutex(this: *mut Self) -> *mut Mutex {
        &raw mut (*this).wasm_shared_canonical_types_mutex
    }

    #[inline]
    pub unsafe fn read_only_artifacts(this: *const Self) -> *mut ReadOnlyArtifacts {
        let artifacts = IsolateGroup::read_only_artifacts(Self::isolate_group(this));
        artifacts
    }

    /// The isolate's string table.
    #[inline]
    pub unsafe fn string_table(this: *const Self) -> *mut StringTable {
        if Self::owns_string_tables(this) {
            (*this).string_table.get()
        } else {
            (*Self::shared_space_isolate(this)).string_table.get()
        }
    }

    #[inline]
    pub unsafe fn string_forwarding_table(this: *const Self) -> *mut StringForwardingTable {
        if Self::owns_string_tables(this) {
            (*this).string_forwarding_table.get()
        } else {
            (*Self::shared_space_isolate(this)).string_forwarding_table.get()
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Access to top context (where the current function object was created).
    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged<contexts::Context> { (*Self::thread_local_top(this)).context }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn context_address(this: *mut Self) -> *mut Tagged<contexts::Context> {
        &raw mut (*Self::thread_local_top_mut(this)).context
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The "topmost script-having execution context" from the Web IDL spec
    /// (i.e. the context of the topmost user JavaScript code, see
    /// https://html.spec.whatwg.org/multipage/webappapis.html#topmost-script-having-execution-context)
    /// if known or Context::NO_CONTEXT otherwise.
    #[inline]
    pub unsafe fn topmost_script_having_context(this: *const Self) -> Tagged<contexts::Context> {
        (*Self::thread_local_top(this)).topmost_script_having_context
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn topmost_script_having_context_address(this: *mut Self) -> *mut Tagged<contexts::Context> {
        &raw mut (*Self::thread_local_top_mut(this)).topmost_script_having_context
    }

    #[inline]
    pub unsafe fn set_last_entered_context(this: *mut Self, value: Tagged<NativeContext>) {
        (*Self::thread_local_top_mut(this)).last_entered_context = value;
    }

    /// Access to current thread id.
    #[inline]
    pub unsafe fn set_thread_id(this: *mut Self, id: ThreadId) {
        __atomic_base::<ThreadId, __cxx_atomic_base_impl<ThreadId>>::store(
            &raw mut (*Self::thread_local_top_mut(this)).thread_id.base,
            id,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn thread_id(this: *const Self) -> ThreadId {
        __atomic_base::<ThreadId, __cxx_atomic_base_impl<ThreadId>>::load(
            &raw const (*Self::thread_local_top(this)).thread_id.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn try_catch_handler(this: *mut Self) -> *mut TryCatch {
        (*Self::thread_local_top_mut(this)).try_catch_handler
    }

    /// Interface to exception.
    #[inline]
    pub unsafe fn exception_address(this: *mut Self) -> *mut TaggedObject {
        // Interface to exception.
        &raw mut (*Self::thread_local_top_mut(this)).exception
    }

    #[inline]
    pub unsafe fn pending_message_address(this: *mut Self) -> *mut TaggedObject {
        &raw mut (*Self::thread_local_top_mut(this)).pending_message
    }

    /// JS execution stack (see frames.h).
    #[inline]
    pub unsafe fn c_entry_fp(thread: *mut ThreadLocalTop) -> usize { (*thread).c_entry_fp }

    #[inline]
    pub unsafe fn handler(thread: *mut ThreadLocalTop) -> usize { (*thread).handler }

    #[inline]
    pub unsafe fn c_function(this: *mut Self) -> usize { (*Self::thread_local_top_mut(this)).c_function }

    #[inline]
    pub unsafe fn c_entry_fp_address(this: *mut Self) -> *mut usize {
        &raw mut (*Self::thread_local_top_mut(this)).c_entry_fp
    }

    /// Count the number of active deserializers. This is necessary for:
    /// - This is needed as the verifier currently doesn't support verifying
    ///   objects which are partially deserialized.
    /// - The snapshot generator being invoked on GC can trigger DCHECKs where the
    ///   graph is not yet consistent.
    ///
    /// TODO(leszeks): Make the verifier a bit more deserialization compatible.
    #[inline]
    pub unsafe fn register_deserializer_started(this: *mut Self) {
        AtomicBaseTrue::<i32>::inc(&raw mut (*this).num_active_deserializers.base);
    }

    #[inline]
    pub unsafe fn register_deserializer_finished(this: *mut Self) {
        check_ge!(
            AtomicBaseTrue::<i32>::dec(&raw mut (*this).num_active_deserializers.base),
            0,
            c"--num_active_deserializers_ >= 0"
        );
    }

    #[inline]
    pub unsafe fn has_active_deserializer(this: *const Self) -> bool {
        __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*this).num_active_deserializers.base.base,
            MEMORY_ORDER_ACQUIRE,
        ) > 0
    }

    /// Bottom JS entry.
    #[inline]
    pub unsafe fn js_entry_sp(this: *mut Self) -> usize { (*Self::thread_local_top_mut(this)).js_entry_sp }

    #[inline]
    pub unsafe fn js_entry_sp_address(this: *mut Self) -> *mut usize {
        &raw mut (*Self::thread_local_top_mut(this)).js_entry_sp
    }

    #[inline]
    pub unsafe fn archive_space_per_thread() -> i32 { size_of::<ThreadLocalTop>() as i32 }

    #[inline]
    pub unsafe fn free_thread_resources(this: *mut Self) { ThreadLocalTop::free(Self::thread_local_top_mut(this)); }

    #[inline]
    pub unsafe fn fatal_process_out_of_heap_memory(this: *mut Self, location: *const i8) {
        Heap::fatal_process_out_of_memory(Self::heap_mut(this), location)
    }

    #[inline]
    pub unsafe fn set_console_delegate(this: *mut Self, delegate: *mut ConsoleDelegate) {
        BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::assign_2(
            &raw mut (*this).console_delegate,
            delegate,
        );
    }

    #[inline]
    pub unsafe fn console_delegate(this: *mut Self) -> *mut ConsoleDelegate {
        BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::get(&raw const (*this).console_delegate)
    }

    #[inline]
    pub unsafe fn set_async_event_delegate(this: *mut Self, delegate: *mut AsyncEventDelegate) {
        (*this).async_event_delegate = delegate;
        Self::promise_hook_state_updated(this);
    }

    #[inline]
    pub unsafe fn microtask_queues(this: *const Self) -> *const VectorMicrotaskQueue {
        &raw const (*this).microtask_queues
    }

    #[inline]
    pub unsafe fn is_executing_api_interrupt(this: *const Self) -> bool { (*this).api_interrupt_depth > 0 }

    /// See StringSearchBase.
    pub const UC16_ALPHABET_SIZE: i32 = 256;

    /// See StringSearchBase.
    pub const BM_MAX_SHIFT: i32 = 250;

    #[inline]
    pub unsafe fn allow_side_effects_in_interrupt_handler(this: *const Self) -> bool {
        (*this).allow_side_effects_in_interrupt_handler
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allow_wasm_code_gen_callback(this: *const Self) -> Option<unsafe fn(usize, usize) -> bool> {
        (*this).allow_wasm_code_gen_callback
    }

    #[inline]
    pub unsafe fn api_external_references(this: *const Self) -> *const isize { (*this).api_external_references }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn array_buffer_detach_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, usize)> {
        (*this).array_buffer_detach_callback
    }

    #[inline]
    pub unsafe fn bytecode_and_metadata_size(this: *const Self) -> i32 { (*this).bytecode_and_metadata_size }

    #[inline]
    pub unsafe fn code_and_metadata_size(this: *const Self) -> i32 { (*this).code_and_metadata_size }

    #[inline]
    pub unsafe fn code_tracer(this: *const Self) -> *mut CodeTracer { (*this).code_tracer }

    #[inline]
    pub unsafe fn compilation_assert(this: *const Self) -> bool { (*this).compilation_assert }

    #[inline]
    pub unsafe fn deoptimization_assert(this: *const Self) -> bool { (*this).deoptimization_assert }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn deprecated_wasm_instance_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool> {
        (*this).deprecated_wasm_instance_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn deprecated_wasm_module_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool> {
        (*this).deprecated_wasm_module_callback
    }

    #[inline]
    pub unsafe fn disable_bytecode_flushing(this: *const Self) -> bool { (*this).disable_bytecode_flushing }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn dynamic_script_callback(this: *const Self) -> Option<unsafe fn(usize, i32)> {
        (*this).dynamic_script_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn event_logger(this: *const Self) -> Option<unsafe fn(*const i8, i32)> { (*this).event_logger }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn exception_behavior(this: *const Self) -> Option<unsafe fn(*const i8, *const i8)> {
        (*this).exception_behavior
    }

    #[inline]
    pub unsafe fn external_reference_map(this: *const Self) -> *mut AddressToIndexHashMap {
        (*this).external_reference_map
    }

    #[inline]
    pub unsafe fn external_script_source_size(this: *const Self) -> i32 { (*this).external_script_source_size }

    #[inline]
    pub unsafe fn formatting_stack_trace(this: *const Self) -> bool { (*this).formatting_stack_trace }

    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8Inspector { (*this).inspector }

    #[inline]
    pub unsafe fn javascript_execution_assert(this: *const Self) -> bool { (*this).javascript_execution_assert }

    #[inline]
    pub unsafe fn javascript_execution_dump(this: *const Self) -> bool { (*this).javascript_execution_dump }

    #[inline]
    pub unsafe fn javascript_execution_throws(this: *const Self) -> bool { (*this).javascript_execution_throws }

    #[inline]
    pub unsafe fn js_object_modification_assert(this: *const Self) -> bool { (*this).js_object_modification_assert }

    #[inline]
    pub unsafe fn last_console_context_id(this: *const Self) -> i32 { (*this).last_console_context_id }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn modify_code_gen_callback(
        this: *const Self,
    ) -> Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult> {
        (*this).modify_code_gen_callback
    }

    #[inline]
    pub unsafe fn no_exception_assert(this: *const Self) -> bool { (*this).no_exception_assert }

    #[inline]
    pub unsafe fn node_observer(this: *const Self) -> *mut NodeObserver { (*this).node_observer }

    #[inline]
    pub unsafe fn num_cpu_profilers(this: *const Self) -> usize { (*this).num_cpu_profilers }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn oom_behavior(this: *const Self) -> Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)> {
        (*this).oom_behavior
    }

    #[inline]
    pub unsafe fn oom_callback_data(this: *const Self) -> *mut rt::c_void { (*this).oom_callback_data }

    #[inline]
    pub unsafe fn relocatable_top(this: *const Self) -> *mut Relocatable { (*this).relocatable_top }

    #[inline]
    pub unsafe fn root_index_map(this: *const Self) -> *mut HeapObjectToIndexHashMap { (*this).root_index_map }

    #[inline]
    pub unsafe fn set_allow_side_effects_in_interrupt_handler(this: *mut Self, value: bool) {
        (*this).allow_side_effects_in_interrupt_handler = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_allow_wasm_code_gen_callback(this: *mut Self, value: Option<unsafe fn(usize, usize) -> bool>) {
        (*this).allow_wasm_code_gen_callback = value;
    }

    #[inline]
    pub unsafe fn set_api_external_references(this: *mut Self, value: *const isize) {
        (*this).api_external_references = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_array_buffer_detach_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, usize)>,
    ) {
        (*this).array_buffer_detach_callback = value;
    }

    #[inline]
    pub unsafe fn set_bytecode_and_metadata_size(this: *mut Self, value: i32) {
        (*this).bytecode_and_metadata_size = value;
    }

    #[inline]
    pub unsafe fn set_code_and_metadata_size(this: *mut Self, value: i32) { (*this).code_and_metadata_size = value; }

    #[inline]
    pub unsafe fn set_code_tracer(this: *mut Self, value: *mut CodeTracer) { (*this).code_tracer = value; }

    #[inline]
    pub unsafe fn set_compilation_assert(this: *mut Self, value: bool) { (*this).compilation_assert = value; }

    #[inline]
    pub unsafe fn set_deoptimization_assert(this: *mut Self, value: bool) { (*this).deoptimization_assert = value; }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_deprecated_wasm_instance_callback(
        this: *mut Self,
        value: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        (*this).deprecated_wasm_instance_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_deprecated_wasm_module_callback(
        this: *mut Self,
        value: Option<unsafe fn(*const FunctionCallbackInfo<Value>) -> bool>,
    ) {
        (*this).deprecated_wasm_module_callback = value;
    }

    #[inline]
    pub unsafe fn set_disable_bytecode_flushing(this: *mut Self, value: bool) {
        (*this).disable_bytecode_flushing = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_dynamic_script_callback(this: *mut Self, value: Option<unsafe fn(usize, i32)>) {
        (*this).dynamic_script_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_event_logger(this: *mut Self, value: Option<unsafe fn(*const i8, i32)>) {
        (*this).event_logger = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_exception_behavior(this: *mut Self, value: Option<unsafe fn(*const i8, *const i8)>) {
        (*this).exception_behavior = value;
    }

    #[inline]
    pub unsafe fn set_external_reference_map(this: *mut Self, value: *mut AddressToIndexHashMap) {
        (*this).external_reference_map = value;
    }

    #[inline]
    pub unsafe fn set_external_script_source_size(this: *mut Self, value: i32) {
        (*this).external_script_source_size = value;
    }

    #[inline]
    pub unsafe fn set_formatting_stack_trace(this: *mut Self, value: bool) { (*this).formatting_stack_trace = value; }

    #[inline]
    pub unsafe fn set_inspector(this: *mut Self, value: *mut V8Inspector) { (*this).inspector = value; }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_is_js_api_wrapper_native_error_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).is_js_api_wrapper_native_error_callback = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_assert(this: *mut Self, value: bool) {
        (*this).javascript_execution_assert = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_dump(this: *mut Self, value: bool) {
        (*this).javascript_execution_dump = value;
    }

    #[inline]
    pub unsafe fn set_javascript_execution_throws(this: *mut Self, value: bool) {
        (*this).javascript_execution_throws = value;
    }

    #[inline]
    pub unsafe fn set_js_object_modification_assert(this: *mut Self, value: bool) {
        (*this).js_object_modification_assert = value;
    }

    #[inline]
    pub unsafe fn set_last_console_context_id(this: *mut Self, value: i32) { (*this).last_console_context_id = value; }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_modify_code_gen_callback(
        this: *mut Self,
        value: Option<unsafe fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    ) {
        (*this).modify_code_gen_callback = value;
    }

    #[inline]
    pub unsafe fn set_no_exception_assert(this: *mut Self, value: bool) { (*this).no_exception_assert = value; }

    #[inline]
    pub unsafe fn set_node_observer(this: *mut Self, value: *mut NodeObserver) { (*this).node_observer = value; }

    #[inline]
    pub unsafe fn set_num_cpu_profilers(this: *mut Self, value: usize) { (*this).num_cpu_profilers = value; }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_oom_behavior(
        this: *mut Self,
        value: Option<unsafe fn(*const i8, *const OOMDetails, *mut rt::c_void)>,
    ) {
        (*this).oom_behavior = value;
    }

    #[inline]
    pub unsafe fn set_oom_callback_data(this: *mut Self, value: *mut rt::c_void) { (*this).oom_callback_data = value; }

    #[inline]
    pub unsafe fn set_relocatable_top(this: *mut Self, value: *mut Relocatable) { (*this).relocatable_top = value; }

    #[inline]
    pub unsafe fn set_root_index_map(this: *mut Self, value: *mut HeapObjectToIndexHashMap) {
        (*this).root_index_map = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_sharedarraybuffer_constructor_enabled_callback(
        this: *mut Self,
        value: Option<unsafe fn(usize) -> bool>,
    ) {
        (*this).sharedarraybuffer_constructor_enabled_callback = value;
    }

    #[inline]
    pub unsafe fn set_snapshot_blob(this: *mut Self, value: *const StartupData) { (*this).snapshot_blob = value; }

    #[inline]
    pub unsafe fn set_string_stream_current_security_token(this: *mut Self, value: TaggedObject) {
        (*this).string_stream_current_security_token = value;
    }

    #[inline]
    pub unsafe fn set_string_stream_debug_object_cache(this: *mut Self, value: *mut VectorHeapObjectHandle) {
        (*this).string_stream_debug_object_cache = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_async_resolve_promise_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)>,
    ) {
        (*this).wasm_async_resolve_promise_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_custom_descriptors_enabled_callback(
        this: *mut Self,
        value: Option<unsafe fn(usize) -> bool>,
    ) {
        (*this).wasm_custom_descriptors_enabled_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_instance_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).wasm_instance_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_load_source_map_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, *const i8) -> Local<String>>,
    ) {
        (*this).wasm_load_source_map_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_module_callback(
        this: *mut Self,
        value: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        (*this).wasm_module_callback = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_wasm_streaming_callback(
        this: *mut Self,
        value: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    ) {
        (*this).wasm_streaming_callback = value;
    }

    #[inline]
    pub unsafe fn set_wasm_switch_to_the_central_stack_counter(this: *mut Self, value: u32) {
        (*this).wasm_switch_to_the_central_stack_counter = value;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn sharedarraybuffer_constructor_enabled_callback(
        this: *const Self,
    ) -> Option<unsafe fn(usize) -> bool> {
        (*this).sharedarraybuffer_constructor_enabled_callback
    }

    #[inline]
    pub unsafe fn snapshot_blob(this: *const Self) -> *const StartupData { (*this).snapshot_blob }

    #[inline]
    pub unsafe fn string_stream_current_security_token(this: *const Self) -> TaggedObject {
        (*this).string_stream_current_security_token
    }

    #[inline]
    pub unsafe fn string_stream_debug_object_cache(this: *const Self) -> *mut VectorHeapObjectHandle {
        (*this).string_stream_debug_object_cache
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_async_resolve_promise_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, usize, usize, usize, i32)> {
        (*this).wasm_async_resolve_promise_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_custom_descriptors_enabled_callback(this: *const Self) -> Option<unsafe fn(usize) -> bool> {
        (*this).wasm_custom_descriptors_enabled_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_instance_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool> {
        (*this).wasm_instance_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_load_source_map_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, *const i8) -> Local<String>> {
        (*this).wasm_load_source_map_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_module_callback(
        this: *const Self,
    ) -> Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool> {
        (*this).wasm_module_callback
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_streaming_callback(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        (*this).wasm_streaming_callback
    }

    #[inline]
    pub unsafe fn wasm_switch_to_the_central_stack_counter(this: *const Self) -> u32 {
        (*this).wasm_switch_to_the_central_stack_counter
    }

    #[inline]
    pub unsafe fn set_detailed_source_positions_for_profiling(this: *mut Self, value: bool) {
        if value {
            Self::collect_source_positions_for_all_bytecode_arrays(this);
        }
        (*this).detailed_source_positions_for_profiling = value;
    }

    #[inline]
    pub unsafe fn detailed_source_positions_for_profiling(this: *const Self) -> bool {
        (*this).detailed_source_positions_for_profiling
    }

    #[inline]
    pub unsafe fn bad_char_shift_table(this: *mut Self) -> *mut i32 { &raw mut (*this).bad_char_shift_table[0] }

    #[inline]
    pub unsafe fn good_suffix_shift_table(this: *mut Self) -> *mut i32 { &raw mut (*this).good_suffix_shift_table[0] }

    #[inline]
    pub unsafe fn jsregexp_static_offsets_vector(this: *mut Self) -> *mut i32 {
        &raw mut (*this).jsregexp_static_offsets_vector[0]
    }

    #[inline]
    pub unsafe fn suffix_table(this: *mut Self) -> *mut i32 { &raw mut (*this).suffix_table[0] }

    #[inline]
    pub unsafe fn bootstrapper(this: *mut Self) -> *mut Bootstrapper { (*this).bootstrapper }

    /// Use for updating counters on a foreground thread.
    #[inline]
    pub unsafe fn counters(this: *mut Self) -> *mut Counters { (*Self::async_counters(this)).get() }

    /// Use for updating counters on a background thread.
    #[inline]
    pub unsafe fn async_counters(this: *mut Self) -> *const shared_ptr<Counters> {
        // Make sure initialize_counters() has been called.
        &raw const (*this).async_counters
    }

    #[inline]
    pub unsafe fn metrics_recorder(this: *mut Self) -> *const shared_ptr<Recorder> {
        &raw const (*this).metrics_recorder
    }

    #[inline]
    pub unsafe fn tiering_manager(this: *mut Self) -> *mut TieringManager { (*this).tiering_manager }

    #[inline]
    pub unsafe fn compilation_cache(this: *mut Self) -> *mut CompilationCache { (*this).compilation_cache }

    #[inline]
    pub unsafe fn v8_file_logger(this: *const Self) -> *mut V8FileLogger {
        // Call initialize_logging_and_counters() if logging is needed before
        // the isolate is fully initialized.
        (*this).v8_file_logger
    }

    #[inline]
    pub unsafe fn stack_guard(this: *mut Self) -> *mut StackGuard {
        IsolateData::stack_guard(Self::isolate_data_mut(this))
    }

    #[inline]
    pub unsafe fn heap_mut(this: *mut Self) -> *mut Heap { &raw mut (*this).heap }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *const Heap { &raw const (*this).heap }

    #[inline]
    pub unsafe fn read_only_heap(this: *const Self) -> *mut ReadOnlyHeap { (*this).read_only_heap }

    #[inline]
    pub unsafe fn from_heap(heap: *const Heap) -> *mut Self {
        (heap as usize).wrapping_sub(offset_of!(Self, heap)) as *mut Self
    }

    #[inline]
    pub unsafe fn from_handle_scope_implementer(handle_scope_implementer: *const HandleScopeImplementer) -> *mut Self {
        let hsi_addr = handle_scope_implementer as usize;
        let isolate_addr = hsi_addr
            .wrapping_sub(IsolateData::HANDLE_SCOPE_IMPLEMENTER_OFFSET as usize)
            .wrapping_sub(offset_of!(Self, isolate_data));
        isolate_addr as *mut Self
    }

    #[inline]
    pub unsafe fn isolate_data(this: *const Self) -> *const IsolateData { &raw const (*this).isolate_data }

    #[inline]
    pub unsafe fn isolate_data_mut(this: *mut Self) -> *mut IsolateData { &raw mut (*this).isolate_data }

    /// When pointer compression is on, this is the base address of the pointer
    /// compression cage, and the PTR_COMPR_CAGE_BASE_REGISTER is set to this
    /// value. When pointer compression is off, this is always NULL_ADDRESS.
    #[inline]
    pub unsafe fn cage_base(this: *const Self) -> usize { IsolateData::cage_base(Self::isolate_data(this)) }

    /// When pointer compression and external code space are on, this is the base
    /// address of the cage where the code space is allocated. Otherwise, it
    /// defaults to cage_base().
    #[inline]
    pub unsafe fn code_cage_base(this: *const Self) -> usize { (*this).code_cage_base }

    #[inline]
    pub unsafe fn trusted_cage_base(this: *const Self) -> usize { (*Self::isolate_data(this)).trusted_cage_base }

    #[inline]
    pub unsafe fn isolate_group(this: *const Self) -> *mut IsolateGroup { (*this).isolate_group }

    /// Generated code can embed this address to get access to the isolate-specific
    /// data (for example, roots, external references, builtins, etc.).
    /// The ROOT_REGISTER is set to this value.
    #[inline]
    pub unsafe fn isolate_root(this: *const Self) -> usize { IsolateData::isolate_root(Self::isolate_data(this)) }

    #[inline]
    pub unsafe fn roots_table(this: *mut Self) -> *mut RootsTable {
        IsolateData::roots_mut(Self::isolate_data_mut(this))
    }

    #[inline]
    pub unsafe fn roots_table_2(this: *const Self) -> *const RootsTable { IsolateData::roots(Self::isolate_data(this)) }

    /// A sub-region of the Isolate object that has "predictable" layout which
    /// depends only on the pointer size and therefore it's guaranteed that there
    /// will be no compatibility issues because of different compilers used for
    /// snapshot generator and actual V8 code.
    /// Thus, ROOT_REGISTER may be used to address any location that falls into
    /// this region.
    /// See IsolateData::AssertPredictableLayout() for details.
    #[inline]
    pub unsafe fn root_register_addressable_region(this: *const Self) -> AddressRegion {
        AddressRegion::with_address(&raw const (*this).isolate_data as usize, size_of::<IsolateData>())
    }

    #[inline]
    pub unsafe fn root(this: *const Self, index: RootIndex) -> TaggedObject {
        TaggedObject::with_o(*RootsTable::index(Self::roots_table_2(this), index))
    }

    #[inline]
    pub unsafe fn root_handle(this: *mut Self, index: RootIndex) -> Handle<Object> {
        Handle::<Object>::with_location(RootsTable::index_mut(Self::roots_table(this), index))
    }

    #[inline]
    pub unsafe fn external_reference_table(this: *mut Self) -> *mut ExternalReferenceTable {
        IsolateData::external_reference_table(Self::isolate_data_mut(this))
    }

    #[inline]
    pub unsafe fn external_reference_table_unsafe(this: *mut Self) -> *mut ExternalReferenceTable {
        // The table may only be partially initialized at this point.
        IsolateData::external_reference_table(Self::isolate_data_mut(this))
    }

    #[inline]
    pub unsafe fn builtin_entry_table(this: *mut Self) -> *mut usize {
        IsolateData::builtin_entry_table(&raw mut (*this).isolate_data)
    }

    #[inline(always)]
    pub unsafe fn builtin_dispatch_handle(this: *mut Self, idx: JSBuiltinDispatchHandleRootIdx) -> JSDispatchHandle {
        JSDispatchTable::get_static_handle_for_read_only_segment_entry(idx as i32)
    }

    #[inline(always)]
    pub unsafe fn builtin_dispatch_handle_builtin(this: *mut Self, builtin: Builtin) -> JSDispatchHandle {
        Self::builtin_dispatch_handle(this, JSBuiltinDispatchHandleRoot::to_idx(builtin))
    }

    #[inline]
    pub unsafe fn get_js_dispatch_table_space_for(
        this: *mut Self,
        owning_slot: usize,
    ) -> *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912> {
        Heap::js_dispatch_table_space(Self::heap_mut(this))
    }

    #[inline(always)]
    pub unsafe fn builtin_table(this: *mut Self) -> *mut usize {
        IsolateData::builtin_table(&raw mut (*this).isolate_data)
    }

    #[inline(always)]
    pub unsafe fn builtin_tier0_table(this: *mut Self) -> *mut usize {
        IsolateData::builtin_tier0_table(&raw mut (*this).isolate_data)
    }

    #[inline]
    pub unsafe fn load_stub_cache(this: *const Self) -> *mut StubCache { (*this).load_stub_cache }

    #[inline]
    pub unsafe fn store_stub_cache(this: *const Self) -> *mut StubCache { (*this).store_stub_cache }

    #[inline]
    pub unsafe fn define_own_stub_cache(this: *const Self) -> *mut StubCache { (*this).define_own_stub_cache }

    #[inline]
    pub unsafe fn has_stub_cache(this: *const Self) -> *mut StubCache { (*this).has_stub_cache }

    #[inline]
    pub unsafe fn get_and_clear_current_deoptimizer(this: *mut Self) -> *mut Deoptimizer {
        let result = (*this).current_deoptimizer;
        check_not_null!(result, c"(result) != nullptr");
        (*this).current_deoptimizer = std::ptr::null_mut::<Deoptimizer>();
        result
    }

    #[inline]
    pub unsafe fn set_current_deoptimizer(this: *mut Self, deoptimizer: *mut Deoptimizer) {
        (*this).current_deoptimizer = deoptimizer;
    }

    #[inline]
    pub unsafe fn deoptimizer_lazy_throw(this: *const Self) -> bool { (*this).deoptimizer_lazy_throw }

    #[inline]
    pub unsafe fn set_deoptimizer_lazy_throw(this: *mut Self, value: bool) { (*this).deoptimizer_lazy_throw = value; }

    #[inline]
    pub unsafe fn thread_local_top_mut(this: *mut Self) -> *mut ThreadLocalTop {
        &raw mut (*this).isolate_data.thread_local_top
    }

    #[inline]
    pub unsafe fn thread_local_top(this: *const Self) -> *const ThreadLocalTop {
        &raw const (*this).isolate_data.thread_local_top
    }

    #[inline]
    pub unsafe fn error_message_param(this: *mut Self) -> u8 { (*this).isolate_data.error_message_param }

    #[inline]
    pub unsafe fn materialized_object_store(this: *const Self) -> *mut MaterializedObjectStore {
        (*this).materialized_object_store
    }

    #[inline]
    pub unsafe fn descriptor_lookup_cache(this: *const Self) -> *mut DescriptorLookupCache {
        (*this).descriptor_lookup_cache
    }

    #[inline]
    pub unsafe fn allocation_site_cache(this: *const Self) -> *mut AllocationSiteCache {
        IsolateData::allocation_site_cache(&raw const (*this).isolate_data)
    }

    #[inline(always)]
    pub unsafe fn handle_scope_data(this: *mut Self) -> *mut HandleScopeData {
        &raw mut (*this).isolate_data.handle_scope_data
    }

    #[inline]
    pub unsafe fn handle_scope_implementer(this: *mut Self) -> *mut HandleScopeImplementer {
        IsolateData::handle_scope_implementer(&raw mut (*this).isolate_data)
    }

    #[inline]
    pub unsafe fn inner_pointer_to_code_cache(this: *mut Self) -> *mut InnerPointerToCodeCache {
        (*this).inner_pointer_to_code_cache
    }

    #[inline]
    pub unsafe fn wasm_code_look_up_cache(this: *mut Self) -> *mut WasmCodeLookupCache {
        (*this).wasm_code_look_up_cache
    }

    #[inline]
    pub unsafe fn stack_pool(this: *mut Self) -> *mut StackPool { &raw mut (*this).stack_pool }

    #[inline]
    pub unsafe fn global_handles(this: *const Self) -> *mut GlobalHandles { (*this).global_handles }

    #[inline]
    pub unsafe fn traced_handles(this: *mut Self) -> *mut TracedHandles { &raw mut (*this).traced_handles }

    #[inline]
    pub unsafe fn eternal_handles(this: *const Self) -> *mut EternalHandles { (*this).eternal_handles }

    #[inline]
    pub unsafe fn thread_manager(this: *const Self) -> *mut ThreadManager { (*this).thread_manager }

    #[inline]
    pub unsafe fn bigint_processor(this: *mut Self) -> *mut Processor { (*this).bigint_processor }

    #[inline]
    pub unsafe fn runtime_state(this: *mut Self) -> *mut RuntimeState { &raw mut (*this).runtime_state }

    #[inline]
    pub unsafe fn builtins(this: *mut Self) -> *mut Builtins { &raw mut (*this).builtins }

    #[inline]
    pub unsafe fn builtins_effects_analyzer(this: *mut Self) -> *mut BuiltinsEffectsAnalyzer {
        (*this).builtins_effects_analyzer
    }

    #[inline]
    pub unsafe fn set_builtins_effects_analyzer(
        this: *mut Self,
        builtins_effects_analyzer: *mut BuiltinsEffectsAnalyzer,
    ) {
        // One of builtins_effects_analyzer and builtins_effects_analyzer should be
        // nullptr, but not both.
        (*this).builtins_effects_analyzer = builtins_effects_analyzer;
    }

    #[inline]
    pub unsafe fn regexp_stack(this: *const Self) -> *mut Stack { (*this).regexp_stack }

    /// Either points to jsregexp_static_offsets_vector, or nullptr if the static
    /// vector is in use.
    #[inline]
    pub unsafe fn regexp_static_result_offsets_vector(this: *const Self) -> *mut i32 {
        IsolateData::regexp_static_result_offsets_vector(Self::isolate_data(this))
    }

    #[inline]
    pub unsafe fn set_regexp_static_result_offsets_vector(this: *mut Self, value: *mut i32) {
        IsolateData::set_regexp_static_result_offsets_vector(Self::isolate_data_mut(this), value);
    }

    #[inline]
    pub unsafe fn address_of_regexp_static_result_offsets_vector(this: *const Self) -> usize {
        IsolateData::regexp_static_result_offsets_vector_address(Self::isolate_data(this))
    }

    #[inline]
    pub unsafe fn active_dynamic_regexp_result_vectors(this: *mut Self) -> *mut UnorderedSetI32Ptr {
        &raw mut (*this).active_dynamic_regexp_result_vectors
    }

    /// This data structure is only used for an optimization in StringSplit.
    /// TODO(jgruber): Consider removing it.
    #[inline]
    pub unsafe fn regexp_indices(this: *mut Self) -> *mut vector<i32, allocator<i32>> {
        &raw mut (*this).regexp_indices
    }

    #[inline]
    pub unsafe fn debug(this: *const Self) -> *mut Debug { (*this).debug }

    #[inline]
    pub unsafe fn is_profiling(this: *const Self) -> bool {
        let mut t = rt::room!(FlagsIsolateExecutionModeFlag);
        bitand_isolate_execution_mode_flag_2(
            &raw mut t,
            &raw const (*this).isolate_data.execution_mode,
            IsolateExecutionModeFlag::IsProfiling,
        );
        FlagsIsolateExecutionModeFlag::to_u8(&raw mut t) != 0
    }

    #[inline]
    pub unsafe fn set_is_profiling(this: *mut Self, enabled: bool) {
        if enabled {
            Self::collect_source_positions_for_all_bytecode_arrays(this);
            Self::request_invalidate_no_profiling_protector(this);
        }
        FlagsIsolateExecutionModeFlag::set_isolate_execution_mode_flag(
            &raw mut (*this).isolate_data.execution_mode,
            IsolateExecutionModeFlag::IsProfiling,
            enabled,
        );
        Self::update_log_object_relocation(this);
    }

    /// Perform side effect checks on function calls and API callbacks.
    /// See Debug::start_side_effect_check_mode().
    #[inline]
    pub unsafe fn should_check_side_effects(this: *const Self) -> bool {
        let mut t = rt::room!(FlagsIsolateExecutionModeFlag);
        bitand_isolate_execution_mode_flag_2(
            &raw mut t,
            &raw const (*this).isolate_data.execution_mode,
            IsolateExecutionModeFlag::CheckSideEffects,
        );
        FlagsIsolateExecutionModeFlag::to_u8(&raw mut t) != 0
    }

    #[inline]
    pub unsafe fn debug_execution_mode(this: *const Self) -> ExecutionMode {
        if Self::should_check_side_effects(this) { ExecutionMode::SideEffects } else { ExecutionMode::Breakpoints }
    }

    #[inline]
    pub unsafe fn set_debug_execution_mode(this: *mut Self, debug_execution_mode: ExecutionMode) {
        let check_side_effects = matches!(debug_execution_mode, ExecutionMode::SideEffects);
        FlagsIsolateExecutionModeFlag::set_isolate_execution_mode_flag(
            &raw mut (*this).isolate_data.execution_mode,
            IsolateExecutionModeFlag::CheckSideEffects,
            check_side_effects,
        );
    }

    #[inline]
    pub unsafe fn logger(this: *const Self) -> *mut Logger { (*this).logger }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory {
        // Upcast to the privately inherited base-class using c-style casts to avoid
        // undefined behavior (as static_cast cannot cast across private bases).
        this as *mut Factory
    }

    pub const JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE: i32 = 128;

    #[inline]
    pub unsafe fn external_callback_scope(this: *const Self) -> *mut ExternalCallbackScope {
        (*Self::thread_local_top(this)).external_callback_scope
    }

    #[inline]
    pub unsafe fn set_external_callback_scope(this: *mut Self, v: *mut ExternalCallbackScope) {
        (*Self::thread_local_top_mut(this)).external_callback_scope = v;
    }

    #[inline]
    pub unsafe fn current_vm_state(this: *const Self) -> StateTag { (*Self::thread_local_top(this)).current_vm_state }

    #[inline]
    pub unsafe fn set_current_vm_state(this: *mut Self, v: StateTag) {
        (*Self::thread_local_top_mut(this)).current_vm_state = v;
    }

    #[inline]
    pub unsafe fn current_embedder_state(this: *const Self) -> *mut EmbedderState {
        (*Self::thread_local_top(this)).current_embedder_state
    }

    #[inline]
    pub unsafe fn set_current_embedder_state(this: *mut Self, v: *mut EmbedderState) {
        (*Self::thread_local_top_mut(this)).current_embedder_state = v;
    }

    #[inline]
    pub unsafe fn get_data(this: *const Self, slot: u32) -> *mut rt::c_void {
        *(&raw const (*this).isolate_data.embedder_data as *const *mut rt::c_void).offset(slot as isize)
    }

    #[inline]
    pub unsafe fn serializer_enabled(this: *const Self) -> bool { (*this).serializer_enabled }

    #[inline]
    pub unsafe fn enable_serializer(this: *mut Self) { (*this).serializer_enabled = true; }

    #[inline]
    pub unsafe fn snapshot_available(this: *const Self) -> bool {
        !(*this).snapshot_blob.is_null() && (*(*this).snapshot_blob).raw_size != 0
    }

    #[inline]
    pub unsafe fn is_dead(this: *const Self) -> bool { (*this).has_fatal_error }

    #[inline]
    pub unsafe fn signal_fatal_error(this: *mut Self) { (*this).has_fatal_error = true; }

    #[inline]
    pub unsafe fn initialized_from_snapshot(this: *mut Self) -> bool { (*this).initialized_from_snapshot }

    #[inline]
    pub unsafe fn is_best_effort_code_coverage(this: *const Self) -> bool {
        matches!(Self::code_coverage_mode(this), CoverageMode::BestEffort)
    }

    #[inline]
    pub unsafe fn requires_bytecode_for_code_coverage(this: *const Self) -> bool {
        !Self::is_best_effort_code_coverage(this)
    }

    #[inline]
    pub unsafe fn is_precise_count_code_coverage(this: *const Self) -> bool {
        matches!(Self::code_coverage_mode(this), CoverageMode::PreciseCount)
    }

    #[inline]
    pub unsafe fn is_precise_binary_code_coverage(this: *const Self) -> bool {
        matches!(Self::code_coverage_mode(this), CoverageMode::PreciseBinary)
    }

    #[inline]
    pub unsafe fn is_block_count_code_coverage(this: *const Self) -> bool {
        matches!(Self::code_coverage_mode(this), CoverageMode::BlockCount)
    }

    #[inline]
    pub unsafe fn is_block_binary_code_coverage(this: *const Self) -> bool {
        matches!(Self::code_coverage_mode(this), CoverageMode::BlockBinary)
    }

    #[inline]
    pub unsafe fn is_block_code_coverage(this: *const Self) -> bool {
        Self::is_block_count_code_coverage(this) || Self::is_block_binary_code_coverage(this)
    }

    #[inline]
    pub unsafe fn time_millis_since_init(this: *const Self) -> f64 {
        Heap::monotonically_increasing_time_in_ms(&raw const (*this).heap) - (*this).time_millis_at_init
    }

    #[inline]
    pub unsafe fn date_cache(this: *const Self) -> *mut DateCache { (*this).date_cache }

    /// Cache stamp used for invalidating caches in JSDate.
    /// We increment the stamp each time when the timezone information changes.
    /// JSDate objects perform stamp check and invalidate their caches if
    /// their saved stamp is not equal to the current stamp.
    /// See v8::Isolate::date_time_configuration_change_notification(..).
    #[inline]
    pub unsafe fn date_cache_stamp(this: *const Self) -> TaggedSmi {
        Smi::from_int((*Self::isolate_data(this)).date_cache_stamp)
    }

    /// Returns current date_cache_stamp value and records the fact that the
    /// date cache is used (i.e. there are JSDate instances created).
    #[inline]
    pub unsafe fn get_date_cache_stamp_and_record_usage(this: *mut Self) -> TaggedSmi {
        (*Self::isolate_data_mut(this)).is_date_cache_used = true as u8;
        Self::date_cache_stamp(this)
    }

    #[inline]
    pub unsafe fn default_locale_may_require_special_case_mapping(this: *const Self) -> bool {
        (*this).isolate_data.default_locale_may_require_special_case_mapping != 0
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
    pub unsafe fn update_no_elements_protector_on_set_length(this: *mut Self, object: DirectHandle<JSObject>) {
        Self::update_no_elements_protector_on_set_element(this, object);
    }

    #[inline]
    pub unsafe fn update_no_elements_protector_on_set_prototype(this: *mut Self, object: DirectHandle<JSObject>) {
        Self::update_no_elements_protector_on_set_element(this, object);
    }

    #[inline]
    pub unsafe fn update_no_elements_protector_on_normalize_elements(this: *mut Self, object: DirectHandle<JSObject>) {
        Self::update_no_elements_protector_on_set_element(this, object);
    }

    #[inline]
    pub unsafe fn persistent_handles_list(this: *const Self) -> *mut PersistentHandlesList {
        (*this).persistent_handles_list.get()
    }

    #[inline]
    pub unsafe fn baseline_batch_compiler(this: *const Self) -> *mut BaselineBatchCompiler {
        (*this).baseline_batch_compiler
    }

    #[inline]
    pub unsafe fn maglev_concurrent_dispatcher(this: *mut Self) -> *mut MaglevConcurrentDispatcher {
        (*this).maglev_concurrent_dispatcher
    }

    #[inline]
    pub unsafe fn concurrent_recompilation_enabled(this: *mut Self) -> bool {
        // Thread is only available with flag enabled.
        !(*this).optimizing_compile_dispatcher.is_null()
    }

    #[inline]
    pub unsafe fn optimizing_compile_dispatcher(this: *mut Self) -> *mut OptimizingCompileDispatcher {
        (*this).optimizing_compile_dispatcher
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id }

    #[inline]
    pub unsafe fn was_locker_ever_used(this: *const Self) -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).was_locker_ever_used.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_was_locker_ever_used(this: *mut Self) {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).was_locker_ever_used.base,
            true,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn set_force_slow_path(this: *mut Self, v: bool) { (*this).force_slow_path = v; }

    #[inline]
    pub unsafe fn force_slow_path(this: *const Self) -> bool { (*this).force_slow_path }

    #[inline]
    pub unsafe fn force_slow_path_address(this: *mut Self) -> *mut bool { &raw mut (*this).force_slow_path }

    #[inline]
    pub unsafe fn stack_size(this: *mut Self) -> usize { (*this).stack_size }

    #[inline]
    pub unsafe fn next_optimization_id(this: *mut Self) -> i32 {
        let mut id = __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*this).next_optimization_id.base.base,
            MEMORY_ORDER_SEQ_CST,
        );
        loop {
            let mut next_id = id.wrapping_add(1);
            if !Smi::is_valid::<i32>(next_id) {
                next_id = 0;
            }
            if __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::compare_exchange_strong(
                &raw mut (*this).next_optimization_id.base.base,
                &raw mut id,
                next_id,
                MEMORY_ORDER_SEQ_CST,
            ) {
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
    pub unsafe fn next_module_async_evaluation_ordinal(this: *mut Self) -> u32 {
        // For simplicity, V8 allows this ordinal to overflow. Overflow will result
        // in incorrect module loading behavior for module graphs with top-level
        // await.
        let v = (*this).next_module_async_evaluation_ordinal;
        (*this).next_module_async_evaluation_ordinal = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn fire_call_completed_callback(this: *mut Self, microtask_queue: *mut MicrotaskQueue) {
        if !ThreadLocalTop::call_depth_is_zero(Self::thread_local_top_mut(this)) {
            return;
        }
        Self::fire_call_completed_callback_internal(this, microtask_queue);
    }

    #[inline]
    pub unsafe fn next_unique_sfi_id(this: *const Self) -> u32 {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*this).next_unique_sfi_id.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn get_and_inc_next_unique_sfi_id(this: *mut Self) -> u32 {
        AtomicBaseTrue::<u32>::fetch_add(&raw mut (*this).next_unique_sfi_id.base, 1, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn initialize_next_unique_sfi_id(this: *mut Self, id: u32) {
        let mut expected: u32 = 0; // Called at most once per Isolate on startup.
        let successfully_exchanged = __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::compare_exchange_strong_with_f(
            &raw mut (*this).next_unique_sfi_id.base.base,
            &raw mut expected,
            id,
            MEMORY_ORDER_RELAXED,
            MEMORY_ORDER_RELAXED,
        );
        check!(successfully_exchanged, c"successfully_exchanged");
    }

    #[inline]
    pub unsafe fn promise_hook_flags_address(this: *mut Self) -> usize { &raw mut (*this).promise_hook_flags as usize }

    #[inline]
    pub unsafe fn promise_hook_flags_offset() -> i32 { offset_of!(Self, promise_hook_flags) as i32 }

    #[inline]
    pub unsafe fn promise_hook_address(this: *mut Self) -> usize { &raw mut (*this).promise_hook as usize }

    #[inline]
    pub unsafe fn async_event_delegate_address(this: *mut Self) -> usize {
        &raw mut (*this).async_event_delegate as usize
    }

    #[inline]
    pub unsafe fn increment_javascript_execution_counter(this: *mut Self) {
        (*this).javascript_execution_counter = (*this).javascript_execution_counter.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn startup_object_cache(this: *mut Self) -> *mut vector<TaggedObject, allocator<TaggedObject>> {
        &raw mut (*this).startup_object_cache
    }

    /// With a shared heap, this cache is shared among all isolates. Otherwise this
    /// object cache is per-Isolate like the startup object cache. TODO(372493838):
    /// This cache can only contain strings. Update name to reflect this.
    #[inline]
    pub unsafe fn shared_heap_object_cache(this: *mut Self) -> *mut vector<TaggedObject, allocator<TaggedObject>> {
        if Self::owns_string_tables(this) {
            &raw mut (*this).shared_heap_object_cache
        } else {
            &raw mut (*Self::shared_space_isolate(this)).shared_heap_object_cache
        }
    }

    #[inline]
    pub unsafe fn is_generating_embedded_builtins(this: *const Self) -> bool {
        !Self::builtins_constants_table_builder(this).is_null()
    }

    #[inline]
    pub unsafe fn builtins_constants_table_builder(this: *const Self) -> *mut BuiltinsConstantsTableBuilder {
        (*this).builtins_constants_table_builder
    }

    /// Returns true if short builtin calls optimization is enabled for the
    /// Isolate.
    #[inline]
    pub unsafe fn is_short_builtin_calls_enabled(this: *const Self) -> bool { (*this).is_short_builtin_calls_enabled }

    #[inline]
    pub unsafe fn set_array_buffer_allocator(this: *mut Self, allocator: *mut ArrayBufferAllocator) {
        (*this).array_buffer_allocator = allocator;
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(this: *const Self) -> *mut ArrayBufferAllocator {
        (*this).array_buffer_allocator
    }

    #[inline]
    pub unsafe fn set_array_buffer_allocator_shared(this: *mut Self, mut allocator: shared_ptr<ArrayBufferAllocator>) {
        let _allocator = rt::guard(&raw mut allocator);
        <shared_ptr<ArrayBufferAllocator>>::assign_move(
            &raw mut (*this).array_buffer_allocator_shared,
            &raw mut allocator,
        );
    }

    #[inline]
    pub unsafe fn array_buffer_allocator_shared(this: *const Self) -> shared_ptr<ArrayBufferAllocator> {
        <shared_ptr<ArrayBufferAllocator>>::new_copy((*this).array_buffer_allocator_shared)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn array_buffer_max_size_address(this: *mut Self) -> *mut usize {
        if (*this).array_buffer_max_size == 0 {
            (*this).array_buffer_max_size =
                ArrayBufferAllocator::dyn_max_allocation_size((*this).array_buffer_allocator);
        }
        &raw mut (*this).array_buffer_max_size
    }

    #[inline]
    pub unsafe fn futex_wait_list_node(this: *mut Self) -> *mut FutexWaitListNode {
        &raw mut (*this).futex_wait_list_node
    }

    #[inline]
    pub unsafe fn cancelable_task_manager(this: *mut Self) -> *mut CancelableTaskManager {
        (*this).cancelable_task_manager
    }

    #[inline]
    pub unsafe fn ast_string_constants(this: *const Self) -> *const AstStringConstants { (*this).ast_string_constants }

    #[inline]
    pub unsafe fn interpreter(this: *const Self) -> *mut Interpreter { (*this).interpreter }

    #[inline]
    pub unsafe fn allocator(this: *mut Self) -> *mut AccountingAllocator { (*this).allocator }

    #[inline]
    pub unsafe fn lazy_compile_dispatcher(this: *const Self) -> *mut LazyCompileDispatcher {
        (*this).lazy_compile_dispatcher.get()
    }

    #[inline]
    pub unsafe fn register_embedded_file_writer(this: *mut Self, writer: *mut EmbeddedFileWriterInterface) {
        (*this).embedded_file_writer = writer;
    }

    #[inline]
    pub unsafe fn interpreted_frames_native_stack(this: *const Self) -> bool {
        V8_FLAGS.interpreted_frames_native_stack.to_bool()
    }

    #[inline]
    pub unsafe fn set_code_coverage_mode(this: *mut Self, coverage_mode: CoverageMode) {
        __atomic_base::<CoverageMode, __cxx_atomic_base_impl<CoverageMode>>::store(
            &raw mut (*this).code_coverage_mode.base,
            coverage_mode,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn code_coverage_mode(this: *const Self) -> CoverageMode {
        __atomic_base::<CoverageMode, __cxx_atomic_base_impl<CoverageMode>>::load(
            &raw const (*this).code_coverage_mode.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn priority(this: *mut Self) -> IsolatePriority {
        __atomic_base::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_isolate_priority(
            &raw const (*this).priority.base,
        )
    }

    #[inline]
    pub unsafe fn is_backgrounded(this: *mut Self) -> bool {
        matches!(
            __atomic_base::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_isolate_priority(
                &raw const (*this).priority.base
            ),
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
    pub unsafe fn efficiency_mode_enabled(this: *mut Self) -> bool {
        if V8_FLAGS.efficiency_mode.value().base.base.base.base.base.has_value() {
            return *optional::<bool>::deref_move(&mut V8_FLAGS.efficiency_mode.value());
        }
        !matches!(
            __atomic_base::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_isolate_priority(
                &raw const (*this).priority.base
            ),
            IsolatePriority::UserBlocking
        )
    }

    /// In battery saver mode we optimize to reduce total cpu cycles spent. Battery
    /// saver mode is opt-in by the embedder. As with efficiency mode we must
    /// expect that the mode is toggled off again and we should be able to ramp up
    /// quickly after that.
    #[inline]
    pub unsafe fn battery_saver_mode_enabled(this: *mut Self) -> bool {
        if V8_FLAGS.battery_saver_mode.value().base.base.base.base.base.has_value() {
            return *optional::<bool>::deref_move(&mut V8_FLAGS.battery_saver_mode.value());
        }
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::to_bool(&raw const (*this).battery_saver_mode_enabled.base)
    }

    #[inline]
    pub unsafe fn memory_saver_mode_enabled(this: *mut Self) -> bool {
        if V8_FLAGS.optimize_for_size.to_bool() {
            return true;
        }
        if V8_FLAGS.memory_saver_mode.value().base.base.base.base.base.has_value() {
            return *optional::<bool>::deref_move(&mut V8_FLAGS.memory_saver_mode.value());
        }
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::to_bool(&raw const (*this).memory_saver_mode_enabled.base)
    }

    #[inline]
    pub unsafe fn set_allow_atomics_wait(this: *mut Self, set: bool) { (*this).allow_atomics_wait = set; }

    #[inline]
    pub unsafe fn allow_atomics_wait(this: *mut Self) -> bool { (*this).allow_atomics_wait }

    #[inline]
    pub unsafe fn elements_deletion_counter(this: *mut Self) -> usize { (*this).elements_deletion_counter }

    #[inline]
    pub unsafe fn set_elements_deletion_counter(this: *mut Self, value: usize) {
        (*this).elements_deletion_counter = value;
    }

    #[inline]
    pub unsafe fn top_backup_incumbent_scope(this: *const Self) -> *const BackupIncumbentScope {
        (*Self::thread_local_top(this)).top_backup_incumbent_scope
    }

    #[inline]
    pub unsafe fn set_top_backup_incumbent_scope(
        this: *mut Self,
        top_backup_incumbent_scope: *const BackupIncumbentScope,
    ) {
        (*Self::thread_local_top_mut(this)).top_backup_incumbent_scope = top_backup_incumbent_scope;
    }

    #[inline]
    pub unsafe fn main_thread_local_isolate(this: *mut Self) -> *mut LocalIsolate {
        (*this).main_thread_local_isolate.get()
    }

    #[inline]
    pub unsafe fn as_isolate(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn as_local_isolate(this: *mut Self) -> *mut LocalIsolate { Self::main_thread_local_isolate(this) }

    #[inline]
    pub unsafe fn get_main_thread_isolate_unsafe(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn external_pointer_table(this: *mut Self) -> *mut ExternalPointerTable {
        &raw mut (*this).isolate_data.external_pointer_table
    }

    #[inline]
    pub unsafe fn shared_external_pointer_table(this: *mut Self) -> *mut ExternalPointerTable {
        (*this).isolate_data.shared_external_pointer_table
    }

    #[inline]
    pub unsafe fn shared_external_pointer_space(this: *mut Self) -> *mut ExternalPointerTableSpace {
        (*this).shared_external_pointer_space
    }

    #[inline]
    pub unsafe fn shared_external_pointer_table_address_address(this: *mut Self) -> usize {
        &raw mut (*this).isolate_data.shared_external_pointer_table as usize
    }

    #[inline]
    pub unsafe fn cpp_heap_pointer_table(this: *mut Self) -> *mut CppHeapPointerTable {
        &raw mut (*this).isolate_data.cpp_heap_pointer_table
    }

    #[inline]
    pub unsafe fn trusted_pointer_table(this: *mut Self) -> *mut TrustedPointerTable {
        &raw mut (*this).isolate_data.trusted_pointer_table
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_table(this: *mut Self) -> *mut TrustedPointerTable {
        (*this).isolate_data.shared_trusted_pointer_table
    }

    #[inline]
    pub unsafe fn shared_trusted_pointer_space(
        this: *mut Self,
    ) -> *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864> {
        (*this).shared_trusted_pointer_space
    }

    #[inline]
    pub unsafe fn trusted_pointer_publishing_scope(this: *const Self) -> *mut TrustedPointerPublishingScope {
        (*this).isolate_data.trusted_pointer_publishing_scope
    }

    #[inline]
    pub unsafe fn set_trusted_pointer_publishing_scope(this: *mut Self, scope: *mut TrustedPointerPublishingScope) {
        (*this).isolate_data.trusted_pointer_publishing_scope = scope;
    }

    #[inline]
    pub unsafe fn js_dispatch_table(this: *mut Self) -> *mut JSDispatchTable {
        &raw mut (*this).isolate_data.js_dispatch_table
    }

    #[inline]
    pub unsafe fn continuation_preserved_embedder_data_address(this: *mut Self) -> usize {
        &raw mut (*this).isolate_data.continuation_preserved_embedder_data as usize
    }

    #[inline]
    pub unsafe fn current_microtask_native_context(this: *const Self) -> TaggedObject {
        (*this).isolate_data.current_microtask_native_context
    }

    #[inline]
    pub unsafe fn set_current_microtask_native_context(this: *mut Self, context: TaggedObject) {
        (*this).isolate_data.current_microtask_native_context = context;
    }

    #[inline]
    pub unsafe fn current_microtask_native_context_address(this: *mut Self) -> usize {
        &raw mut (*this).isolate_data.current_microtask_native_context as usize
    }

    /// Returns true when this isolate contains the shared spaces.
    #[inline]
    pub unsafe fn is_shared_space_isolate(this: *const Self) -> bool { (*this).is_shared_space_isolate }

    /// Returns the isolate that owns the shared spaces.
    #[inline]
    pub unsafe fn shared_space_isolate(this: *const Self) -> *mut Self {
        *optional::<*mut Self>::value(&raw const (*this).shared_space_isolate)
    }

    /// Returns true when this isolate supports allocation in shared spaces.
    #[inline]
    pub unsafe fn has_shared_space(this: *const Self) -> bool {
        !(*optional::<*mut Self>::value(&raw const (*this).shared_space_isolate)).is_null()
    }

    #[inline]
    pub unsafe fn global_safepoint(this: *const Self) -> *mut GlobalSafepoint {
        IsolateGroup::global_safepoint(Self::isolate_group(this))
    }

    #[inline]
    pub unsafe fn owns_shareable_data(this: *mut Self) -> bool { (*this).owns_shareable_data }

    #[inline]
    pub unsafe fn log_object_relocation(this: *const Self) -> bool { (*this).log_object_relocation }

    /// TODO(pthier): Unify with owns_shareable_data() once the flag
    /// --shared-string-table is removed.
    #[inline]
    pub unsafe fn owns_string_tables(this: *const Self) -> bool {
        !FlagValues::SHARED_STRING_TABLE.to_bool() || Self::is_shared_space_isolate(this)
    }

    #[inline]
    pub unsafe fn wasm_stacks(this: *mut Self) -> *mut VectorStackMemory { &raw mut (*this).wasm_stacks }

    #[inline]
    pub unsafe fn enable_ro_allocation_for_snapshot(this: *const Self) -> bool {
        (*this).enable_ro_allocation_for_snapshot
    }

    #[inline]
    pub unsafe fn set_battery_saver_mode_enabled(this: *mut Self, battery_saver_mode_enabled: bool) {
        AtomicBool::assign(&raw mut (*this).battery_saver_mode_enabled, battery_saver_mode_enabled);
    }

    #[inline]
    pub unsafe fn set_memory_saver_mode_enabled(this: *mut Self, memory_saver_mode_enabled: bool) {
        AtomicBool::assign(&raw mut (*this).memory_saver_mode_enabled, memory_saver_mode_enabled);
    }

    /// Returns true if the debugger has mutated a context slot marked as
    /// NotAssigned in ScopeInfo, making the NotAssigned flag unreliable for
    /// constant-folding optimizations in this isolate.
    #[inline]
    pub unsafe fn is_context_slot_not_assigned_unreliable(this: *const Self) -> bool {
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).context_slot_not_assigned_is_unreliable.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_wasm_revec_verifier_for_test(this: *mut Self, verifier: *mut WasmRevecVerifier) {
        (*this).wasm_revec_verifier_for_test = verifier;
    }

    #[inline]
    pub unsafe fn wasm_revec_verifier_for_test(this: *const Self) -> *mut WasmRevecVerifier {
        (*this).wasm_revec_verifier_for_test
    }

    #[inline]
    pub unsafe fn is_frozen(this: *const Self) -> bool { (*this).is_frozen }

    #[inline]
    pub unsafe fn freeze(this: *mut Self, is_frozen: bool) {
        (*this).is_frozen = is_frozen;
        if V8_FLAGS.freeze_forces_marking_finalization.to_bool() && Self::is_frozen(this) {
            // We will either finalize an ongoing GC, or simply do a GC to reclaim
            // any unreachable memory.
            Heap::finalize_incremental_marking_atomically_if_running(
                Self::heap_mut(this),
                GarbageCollectionReason::Frozen,
            );
        }
    }

    #[inline]
    pub unsafe fn task_runner(this: *const Self) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::new_copy((*this).task_runner)
    }

    /// See IsolateForSandbox.
    #[inline]
    pub unsafe fn for_sandbox(this: *mut Self) -> *mut Self { this }
}

impl ThreadDataTable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapPerIsolateThreadData::destroy(&raw mut (*this).table); }
}

impl Isolate {
    #[inline]
    pub unsafe fn has_isolate_promise_hooks(this: *const Self) -> bool {
        <BitField<bool, 1, 1>>::decode::<{ <BitField<bool, 1, 1>>::MASK_BOOL }>((*this).promise_hook_flags)
    }

    #[inline]
    pub unsafe fn has_async_event_delegate(this: *const Self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>((*this).promise_hook_flags)
    }
}

impl ICUObjectCacheEntry {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).locales, &raw mut (*other).locales);
        <shared_ptr<UMemory>>::assign_move(&raw mut (*this).obj, &raw mut (*other).obj);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<UMemory>>::destroy(&raw mut (*this).obj);
        string::destroy(&raw mut (*this).locales);
    }
}

rt::forward!(Isolate as factory_base::StringTable: string_table(this: *const Self) -> *mut StringTable = Self::string_table);
rt::forward!(Isolate as deserializer::V8FileLogger<V8FileLogger>: v8_file_logger(this: *const Self) -> *mut V8FileLogger = Self::v8_file_logger);
rt::forward!(Isolate as factory_base::Heap<Heap>: heap(this: *mut Self) -> *mut Heap = Self::heap_mut);
rt::forward!(Isolate as factory_base::RootsTable: roots_table(this: *mut Self) -> *mut RootsTable = Self::roots_table);
rt::forward!(Isolate as Root: root(this: *const Self, index: RootIndex) -> TaggedObject = Self::root);
rt::forward!(Isolate as BigintProcessor: bigint_processor(this: *mut Self) -> *mut Processor = Self::bigint_processor);
rt::forward!(Isolate as ast_value_factory::Factory<Factory>: factory(this: *mut Self) -> *mut Factory = Self::factory);
rt::forward!(Isolate as GetAndIncNextUniqueSfiId: get_and_inc_next_unique_sfi_id(this: *mut Self) -> u32 = Self::get_and_inc_next_unique_sfi_id);
rt::forward!(Isolate as AsIsolate: as_isolate(this: *mut Self) -> *mut Self = Self::as_isolate);
rt::forward!(Isolate as AsLocalIsolate: as_local_isolate(this: *mut Self) -> *mut LocalIsolate = Self::as_local_isolate);
rt::forward!(Isolate as ForSandbox: for_sandbox(this: *mut Self) -> *mut Self = Self::for_sandbox);

#[cfg(not(feature = "libv8.so"))]
/// SaveContext scopes save the current context on the Isolate on creation, and
/// restore it on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveContext {
    pub isolate: *mut Isolate,
    pub context: Handle<contexts::Context>,
    pub topmost_script_having_context: Handle<contexts::Context>,
}

impl rt::Destroy for SaveContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveContext) { SaveContext::destroy(this) }
}

/// Like SaveContext, but also switches the Context to a new one in the
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAndSwitchContext {
    pub base: SaveContext,
}

impl SaveAndSwitchContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SaveContext::destroy(this as *mut SaveContext); }
}

impl rt::Destroy for SaveAndSwitchContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAndSwitchContext) { SaveAndSwitchContext::destroy(this) }
}

/// A scope which sets the given isolate's context to null for its lifetime to
/// ensure that code does not make assumptions on a context being available.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullContextScope {
    pub base: SaveAndSwitchContext,
}

impl NullContextScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SaveAndSwitchContext::destroy(this as *mut SaveAndSwitchContext); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        SaveAndSwitchContext::construct(this as *mut SaveAndSwitchContext, isolate, <Tagged<contexts::Context>>::new());
    }
}

impl rt::Destroy for NullContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullContextScope) { NullContextScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionAccess {
    pub isolate: *mut Isolate,
}

impl ExecutionAccess {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate };
        Self::lock(isolate);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::unlock((*this).isolate); }

    #[inline]
    pub unsafe fn lock(isolate: *mut Isolate) { RecursiveMutex::lock(Isolate::break_access(isolate)); }

    #[inline]
    pub unsafe fn unlock(isolate: *mut Isolate) { RecursiveMutex::unlock(Isolate::break_access(isolate)); }
}

impl rt::Destroy for ExecutionAccess {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionAccess) { ExecutionAccess::destroy(this) }
}

/// Support for checking for stack-overflows.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackLimitCheck {
    pub isolate: *mut Isolate,
}

impl StackLimitCheck {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate } }

    /// Use this to check for stack-overflows in C++ code.
    #[inline]
    pub unsafe fn has_overflowed(self) -> bool {
        let stack_guard = Isolate::stack_guard(self.isolate);
        get_current_stack_position() < StackGuard::real_climit(stack_guard)
    }

    /// Use this to check for interrupt request in C++ code.
    #[inline(always)]
    pub unsafe fn interrupt_requested(this: *mut Self, level_: InterruptLevel) -> bool {
        let stack_guard = Isolate::stack_guard((*this).isolate);
        if matches!(level_, InterruptLevel::AnyEffect) {
            return get_current_stack_position() < StackGuard::climit(stack_guard);
        }
        StackGuard::check_interrupt(stack_guard, StackGuard::interrupt_level_mask(level_))
    }
}

// This macro may be used in context that disallows JS execution.
// That is why it checks only for a stack overflow and termination.
macro_rules! stack_check {
    ($isolate:expr, $result_value:expr) => {
        let mut stack_check = crate::src::execution::isolate::StackLimitCheck::new($isolate);
        if crate::src::execution::isolate::StackLimitCheck::interrupt_requested(
            &raw mut stack_check,
            crate::src::execution::stack_guard::InterruptLevel::AnyEffect,
        ) && crate::src::execution::isolate::StackLimitCheck::handle_stack_overflow_and_termination_request(
            &raw mut stack_check,
        ) {
            return $result_value;
        }
    };
}
pub(crate) use stack_check;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceFailureMessage {
    pub start_marker: usize,
    pub isolate: *mut Isolate,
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
        this: *mut Self,
        isolate: *mut Isolate,
        mode: StackTraceMode,
        ptrs: initializer_list<*mut rt::c_void>,
    ) {
        Self::construct_usize(this, isolate, mode, ptrs.begin() as *const usize, ptrs.size());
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
    pub previous_isolate: *mut Isolate,
}

impl rt::Destroy for SetCurrentIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetCurrentIsolateScope) { SetCurrentIsolateScope::destroy(this) }
}

impl Isolate {
    // Include the non-inl header before the rest of the headers.

    /// Returns the PerIsolateThreadData for the current thread (or nullptr if one
    /// is not currently set).
    #[inline(always)]
    pub unsafe fn current_per_isolate_thread_data() -> *mut PerIsolateThreadData {
        *G_CURRENT_PER_ISOLATE_THREAD_DATA.p()
    }

    #[inline]
    pub unsafe fn is_current(this: *const Self) -> bool { this == Self::try_get_current() as *const Self }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_context(this: *mut Self, context: Tagged<contexts::Context>) {
        (*Self::thread_local_top_mut(this)).context = context;
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the current native context.
    #[inline]
    pub unsafe fn native_context(this: *mut Self) -> Handle<NativeContext> {
        handle::<Tagged<NativeContext>, NativeContext>(
            contexts::Context::native_context(Self::context(this).arrow()),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn raw_native_context(this: *mut Self) -> Tagged<NativeContext> {
        contexts::Context::native_context(Self::context(this).arrow())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_topmost_script_having_context(this: *mut Self, context: Tagged<contexts::Context>) {
        (*Self::thread_local_top_mut(this)).topmost_script_having_context = context;
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn clear_topmost_script_having_context(this: *mut Self) {
        const { assert!(contexts::Context::NO_CONTEXT == 0) };
        (*Self::thread_local_top_mut(this)).topmost_script_having_context = <Tagged<contexts::Context>>::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_incumbent_context(this: *mut Self) -> DirectHandle<NativeContext> {
        let maybe_topmost_script_having_context = Self::topmost_script_having_context(this);
        if !maybe_topmost_script_having_context.base.is_null() {
            // The topmost script-having context value is guaranteed to be valid only
            // inside the Api callback however direct calls of Api callbacks from
            // builtins or optimized code do not change the current VM state, so we
            // allow JS VM state too.
            let incumbent_context = contexts::Context::native_context(maybe_topmost_script_having_context.arrow());
            return direct_handle_tagged::<Tagged<NativeContext>, NativeContext>(incumbent_context, this);
        }
        Self::get_incumbent_context_slow(this)
    }

    #[inline]
    pub unsafe fn set_pending_message(this: *mut Self, message_obj: TaggedObject) {
        (*Self::thread_local_top_mut(this)).pending_message = message_obj;
    }

    #[inline]
    pub unsafe fn pending_message(this: *mut Self) -> TaggedObject {
        (*Self::thread_local_top_mut(this)).pending_message
    }

    #[inline]
    pub unsafe fn clear_pending_message(this: *mut Self) {
        Self::set_pending_message(
            this,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(this).the_hole_value().base.base.base),
        );
    }

    #[inline]
    pub unsafe fn has_pending_message(this: *mut Self) -> bool { !is_the_hole_object(Self::pending_message(this)) }

    #[inline]
    pub unsafe fn exception(this: *mut Self) -> TaggedObject {
        check!(Self::has_exception(this), c"has_exception()");
        (*Self::thread_local_top_mut(this)).exception
    }

    #[inline]
    pub unsafe fn set_exception(this: *mut Self, exception_obj: TaggedObject) {
        (*Self::thread_local_top_mut(this)).exception = exception_obj;
    }

    /// Clear the exception only from V8, not from a possible external try-catch.
    #[inline]
    pub unsafe fn clear_internal_exception(this: *mut Self) {
        TaggedObject::assign(
            &raw mut (*Self::thread_local_top_mut(this)).exception,
            ReadOnlyRoots::from_isolate(this).the_hole_value().base.base.base,
        );
    }

    /// Clear thrown exception from V8 and a possible TryCatch.
    #[inline]
    pub unsafe fn clear_exception(this: *mut Self) {
        Self::clear_internal_exception(this);
        if !Self::try_catch_handler(this).is_null() {
            TryCatch::reset(Self::try_catch_handler(this));
        }
    }

    #[inline]
    pub unsafe fn has_exception(this: *mut Self) -> bool {
        let top = Self::thread_local_top_mut(this);
        !is_the_hole_object((*top).exception)
    }

    #[inline]
    pub unsafe fn is_execution_terminating(this: *mut Self) -> bool {
        (*Self::thread_local_top_mut(this)).exception.base.eq(ReadOnlyRoots::from_isolate(this)
            .termination_exception()
            .base
            .base
            .base)
    }

    #[inline]
    pub unsafe fn is_javascript_execution_allowed(this: *const Self) -> bool {
        Self::javascript_execution_assert(this)
            && Self::javascript_execution_throws(this)
            && Self::javascript_execution_dump(this)
    }

    #[inline]
    pub unsafe fn is_catchable_by_javascript(this: *mut Self, exception: TaggedObject) -> bool {
        exception.base.ne(ReadOnlyRoots::from_heap(Self::heap_mut(this)).termination_exception().base.base.base)
    }

    #[inline]
    pub unsafe fn is_catchable_by_wasm(this: *mut Self, exception: TaggedObject) -> bool {
        if !Self::is_catchable_by_javascript(this, exception) {
            return false;
        }
        if !is_js_object(exception) {
            return true;
        }
        !LookupIterator::has_internal_marker_property(
            this,
            cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(exception),
            DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::wasm_uncatchable_symbol::<Self>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn fire_before_call_entered_callback(this: *mut Self) {
        for callback in
            rt::each(
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::begin_mut(&raw mut (*this).before_call_entered_callbacks)
                .__i,
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::end_mut(&raw mut (*this).before_call_entered_callbacks)
                .__i,
            )
        {
            rt::known(*callback)(this as *mut v8_isolate::Isolate);
        }
    }

    #[inline]
    pub unsafe fn default_microtask_queue(this: *const Self) -> *mut MicrotaskQueue {
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::to_microtask_queue_ptr(
            &raw const (*this).default_microtask_queue,
        )
    }

    #[inline]
    pub unsafe fn set_default_microtask_queue(this: *mut Self, value: *mut MicrotaskQueue) {
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::assign_2(
            &raw mut (*this).default_microtask_queue,
            value,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the global object of the current context. It could be
    /// a builtin object, or a JS global object.
    #[inline]
    pub unsafe fn global_object(this: *mut Self) -> Handle<JSGlobalObject> {
        handle::<Tagged<JSGlobalObject>, JSGlobalObject>(
            contexts::Context::global_object(Self::context(this).arrow()),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns the global proxy object of the current context.
    #[inline]
    pub unsafe fn global_proxy(this: *mut Self) -> Handle<JSGlobalProxy> {
        handle::<Tagged<JSGlobalProxy>, JSGlobalProxy>(
            contexts::Context::global_proxy(Self::context(this).arrow()),
            this,
        )
    }
}

impl ExceptionScope {
    /// Scope currently can only be used for regular exceptions,
    /// not termination exception.
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate, exception: rt::room!(Handle<Object>) };
        this.exception = Handle::<Object>::with_object_object(Isolate::exception(this.isolate), this.isolate);
        Isolate::clear_internal_exception(this.isolate);
        this
    }
}

rt::forward!(ExceptionScope as NewWithZone<*mut Isolate, (), false, (), (), false>: new(isolate: *mut Isolate) -> Self = Self::new);

impl ExceptionScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Do not interrupt termination.
        if Isolate::is_execution_terminating((*this).isolate) {
            return;
        }
        Isolate::set_exception((*this).isolate, (*this).exception.deref_object());
    }
}

rt::forward!(ExceptionScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Isolate {
    /// Returns true if array is the initial array prototype of its own creation
    /// context.
    #[inline]
    pub unsafe fn is_initial_array_prototype(this: *mut Self, array: Tagged<JSArray>) -> bool {
        Self::is_in_creation_context(
            this,
            <Tagged<JSObject>>::from_tagged::<JSArray>(array),
            ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as u32,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn accessor_property_descriptor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::accessor_property_descriptor_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn aggregate_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::aggregate_error_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn array_buffer_fun(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::array_buffer_fun(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn array_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::array_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn async_function_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::async_function_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn async_function_with_name_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::async_function_with_name_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn bigint_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::bigint_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn block_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::block_context_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn boolean_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::boolean_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn bound_function_with_constructor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::bound_function_with_constructor_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn bound_function_without_constructor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::bound_function_without_constructor_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn callsite_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::callsite_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn catch_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::catch_context_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn class_function_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::class_function_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn context_extension_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::context_extension_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn data_property_descriptor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::data_property_descriptor_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn date_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::date_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn debug_evaluate_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::debug_evaluate_context_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn empty_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::empty_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::error_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn error_to_string(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::error_to_string(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn eval_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::eval_context_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn eval_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::eval_error_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn function_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::function_context_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn function_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::function_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn function_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::function_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn function_prototype_apply(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::function_prototype_apply(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn function_to_string(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::function_to_string(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn function_with_name_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::function_with_name_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn function_with_readonly_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::function_with_readonly_prototype_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn function_without_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::function_without_prototype_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn global_parse_float_fun(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::global_parse_float_fun(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn global_parse_int_fun(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::global_parse_int_fun(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn initial_array_prototype(this: *mut Self) -> Handle<JSObject> {
        Handle::<JSObject>::with_object(
            contexts::Context::initial_array_prototype(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn initial_object_prototype(this: *mut Self) -> Handle<JSObject> {
        Handle::<JSObject>::with_object(
            contexts::Context::initial_object_prototype(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn intl_date_time_format_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::intl_date_time_format_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn intl_number_format_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::intl_number_format_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn js_deferred_module_namespace_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::js_deferred_module_namespace_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn js_module_namespace_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::js_module_namespace_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn js_raw_json_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::js_raw_json_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn map_delete(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::map_delete(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn map_get(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::map_get(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn map_has(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::map_has(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn map_set(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::map_set(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn meta_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::meta_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn module_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::module_context_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn number_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::number_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn object_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::object_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn object_function_prototype(this: *mut Self) -> Handle<JSObject> {
        Handle::<JSObject>::with_object(
            contexts::Context::object_function_prototype(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn object_function_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::object_function_prototype_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn object_to_string(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::object_to_string(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn perform_promise_then(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::perform_promise_then(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn promise_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::promise_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn promise_resolve(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::promise_resolve(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn proxy_callable_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::proxy_callable_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn proxy_constructor_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::proxy_constructor_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn proxy_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::proxy_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn range_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::range_error_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reference_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::reference_error_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn regexp_exec_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::regexp_exec_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn regexp_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::regexp_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn regexp_last_match_info(this: *mut Self) -> Handle<RegExpMatchInfo> {
        Handle::<RegExpMatchInfo>::with_object(
            contexts::Context::regexp_last_match_info(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn regexp_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::regexp_prototype_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn regexp_result_indices_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::regexp_result_indices_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_add(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::set_add(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_delete(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::set_delete(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_has(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::set_has(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn shared_array_buffer_fun(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::shared_array_buffer_fun(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn sloppy_arguments_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::sloppy_arguments_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn slow_object_with_null_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::slow_object_with_null_prototype_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn slow_object_with_object_prototype_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::slow_object_with_object_prototype_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn strict_arguments_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::strict_arguments_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn string_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::string_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn syntax_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::syntax_error_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn type_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::type_error_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn typed_array_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::typed_array_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn typed_array_prototype(this: *mut Self) -> Handle<JSObject> {
        Handle::<JSObject>::with_object(
            contexts::Context::typed_array_prototype(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn uri_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::uri_error_function(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_compile_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::wasm_compile_error_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_debug_maps(this: *mut Self) -> Handle<FixedArray> {
        Handle::<FixedArray>::with_object(
            contexts::Context::wasm_debug_maps(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_exported_function_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::wasm_exported_function_map(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_link_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::wasm_link_error_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_module_constructor(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::wasm_module_constructor(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_runtime_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::wasm_runtime_error_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wasm_suspend_error_function(this: *mut Self) -> Handle<JSFunction> {
        Handle::<JSFunction>::with_object(
            contexts::Context::wasm_suspend_error_function(
                Self::raw_native_context(this).arrow() as *const contexts::Context
            ),
            this,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_context_map(this: *mut Self) -> Handle<Map> {
        Handle::<Map>::with_object(
            contexts::Context::with_context_map(Self::raw_native_context(this).arrow() as *const contexts::Context),
            this,
        )
    }
}

impl SetCurrentIsolateScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        _ = PtrComprCageAccessScope::new(isolate);
        let this = Self { previous_isolate: Isolate::try_get_current() };
        Isolate::set_current(isolate);
        this
    }
}

rt::forward!(SetCurrentIsolateScope as NewWithZone<*mut Isolate, (), false, (), (), false>: new(isolate: *mut Isolate) -> Self = Self::new);

impl SetCurrentIsolateScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Isolate::set_current((*this).previous_isolate); }
}

rt::forward!(SetCurrentIsolateScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub unsafe fn default_embedded_blob_code() -> *const u8 { v8_default_embedded_blob_code_.p() as *const u8 }

pub unsafe fn default_embedded_blob_code_size() -> u32 { *v8_default_embedded_blob_code_size_.p() }

pub unsafe fn default_embedded_blob_data() -> *const u8 { v8_default_embedded_blob_data_.p() as *const u8 }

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
pub static CURRENT_EMBEDDED_BLOB_CODE: rt::Global<AtomicPtr<*const u8>> = rt::Global::zeroed();

pub static CURRENT_EMBEDDED_BLOB_CODE_SIZE: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
pub static CURRENT_EMBEDDED_BLOB_DATA: rt::Global<AtomicPtr<*const u8>> = rt::Global::zeroed();

pub static CURRENT_EMBEDDED_BLOB_DATA_SIZE: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();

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

pub static STICKY_EMBEDDED_BLOB_CODE: rt::Global<*const u8> = rt::Global::new(std::ptr::null::<u8>());

pub static STICKY_EMBEDDED_BLOB_CODE_SIZE: rt::Global<u32> = rt::Global::new(0);

pub static STICKY_EMBEDDED_BLOB_DATA: rt::Global<*const u8> = rt::Global::new(std::ptr::null::<u8>());

pub static STICKY_EMBEDDED_BLOB_DATA_SIZE: rt::Global<u32> = rt::Global::new(0);

pub static ENABLE_EMBEDDED_BLOB_REFCOUNTING: rt::Global<bool> = rt::Global::new(true);

pub static CURRENT_EMBEDDED_BLOB_REFS: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn sticky_embedded_blob_code() -> *const u8 { *STICKY_EMBEDDED_BLOB_CODE.p() }

pub unsafe fn sticky_embedded_blob_code_size() -> u32 { *STICKY_EMBEDDED_BLOB_CODE_SIZE.p() }

pub unsafe fn sticky_embedded_blob_data() -> *const u8 { *STICKY_EMBEDDED_BLOB_DATA.p() }

pub unsafe fn sticky_embedded_blob_data_size() -> u32 { *STICKY_EMBEDDED_BLOB_DATA_SIZE.p() }

pub unsafe fn set_sticky_embedded_blob(code: *const u8, code_size: u32, data: *const u8, data_size: u32) {
    *STICKY_EMBEDDED_BLOB_CODE.p() = code;
    *STICKY_EMBEDDED_BLOB_CODE_SIZE.p() = code_size;
    *STICKY_EMBEDDED_BLOB_DATA.p() = data;
    *STICKY_EMBEDDED_BLOB_DATA_SIZE.p() = data_size;
}

pub unsafe fn disable_embedded_blob_refcounting() {
    let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p())));
    *ENABLE_EMBEDDED_BLOB_REFCOUNTING.p() = false;
}

pub unsafe fn free_current_embedded_blob() {
    check!(!*ENABLE_EMBEDDED_BLOB_REFCOUNTING.p(), c"!enable_embedded_blob_refcounting_");
    let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p())));
    if sticky_embedded_blob_code().is_null() {
        return;
    }
    let _cmp = cmp_eq_impl_9::<u8>(sticky_embedded_blob_code(), Isolate::current_embedded_blob_code());
    rt::check!(_cmp, v8_fatal, c"StickyEmbeddedBlobCode() == Isolate::CurrentEmbeddedBlobCode()");
    let _cmp = cmp_eq_impl_9::<u8>(sticky_embedded_blob_data(), Isolate::current_embedded_blob_data());
    rt::check!(_cmp, v8_fatal, c"StickyEmbeddedBlobData() == Isolate::CurrentEmbeddedBlobData()");
    OffHeapInstructionStream::free_off_heap_off_heap_instruction_stream(
        Isolate::current_embedded_blob_code() as *mut u8,
        Isolate::current_embedded_blob_code_size(),
        Isolate::current_embedded_blob_data() as *mut u8,
        Isolate::current_embedded_blob_data_size(),
    );
    __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::store(
        CURRENT_EMBEDDED_BLOB_CODE.p() as *mut __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
        std::ptr::null::<u8>(),
        MEMORY_ORDER_RELAXED,
    );
    __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
        &raw mut (*CURRENT_EMBEDDED_BLOB_CODE_SIZE.p()).base.base,
        0,
        MEMORY_ORDER_RELAXED,
    );
    __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::store(
        CURRENT_EMBEDDED_BLOB_DATA.p() as *mut __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
        std::ptr::null::<u8>(),
        MEMORY_ORDER_RELAXED,
    );
    __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
        &raw mut (*CURRENT_EMBEDDED_BLOB_DATA_SIZE.p()).base.base,
        0,
        MEMORY_ORDER_RELAXED,
    );
    *STICKY_EMBEDDED_BLOB_CODE.p() = std::ptr::null::<u8>();
    *STICKY_EMBEDDED_BLOB_CODE_SIZE.p() = 0;
    *STICKY_EMBEDDED_BLOB_DATA.p() = std::ptr::null::<u8>();
    *STICKY_EMBEDDED_BLOB_DATA_SIZE.p() = 0;
}

impl Isolate {
    pub unsafe fn current_embedded_blob_is_binary_embedded() -> bool {
        // In some situations, we must be able to rely on the embedded blob being
        // immortal immovable. This is the case if the blob is binary-embedded.
        // See blob lifecycle controls above for descriptions of when the current
        // embedded blob may change (e.g. in tests or mksnapshot). If the blob is
        // binary-embedded, it is immortal immovable.
        let code = __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::load(
            CURRENT_EMBEDDED_BLOB_CODE.p() as *const __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
            MEMORY_ORDER_RELAXED,
        );
        if code.is_null() {
            return false;
        }
        code == default_embedded_blob_code()
    }

    pub unsafe fn set_embedded_blob(this: *mut Self, code: *const u8, code_size: u32, data: *const u8, data_size: u32) {
        check_not_null!(code, c"(code) != nullptr");
        check_not_null!(data, c"(data) != nullptr");
        (*this).embedded_blob_code = code;
        (*this).embedded_blob_code_size = code_size;
        (*this).embedded_blob_data = data;
        (*this).embedded_blob_data_size = data_size;
        __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::store(
            CURRENT_EMBEDDED_BLOB_CODE.p() as *mut __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
            code,
            MEMORY_ORDER_RELAXED,
        );
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
            &raw mut (*CURRENT_EMBEDDED_BLOB_CODE_SIZE.p()).base.base,
            code_size,
            MEMORY_ORDER_RELAXED,
        );
        __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::store(
            CURRENT_EMBEDDED_BLOB_DATA.p() as *mut __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
            data,
            MEMORY_ORDER_RELAXED,
        );
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
            &raw mut (*CURRENT_EMBEDDED_BLOB_DATA_SIZE.p()).base.base,
            data_size,
            MEMORY_ORDER_RELAXED,
        );
    }

    pub unsafe fn clear_embedded_blob(this: *mut Self) {
        check!(*ENABLE_EMBEDDED_BLOB_REFCOUNTING.p(), c"enable_embedded_blob_refcounting_");
        let _cmp = cmp_eq_impl_9::<u8>((*this).embedded_blob_code, Self::current_embedded_blob_code());
        rt::check!(_cmp, v8_fatal, c"embedded_blob_code_ == CurrentEmbeddedBlobCode()");
        let _cmp = cmp_eq_impl_9::<u8>((*this).embedded_blob_code, sticky_embedded_blob_code());
        rt::check!(_cmp, v8_fatal, c"embedded_blob_code_ == StickyEmbeddedBlobCode()");
        let _cmp = cmp_eq_impl_9::<u8>((*this).embedded_blob_data, Self::current_embedded_blob_data());
        rt::check!(_cmp, v8_fatal, c"embedded_blob_data_ == CurrentEmbeddedBlobData()");
        let _cmp = cmp_eq_impl_9::<u8>((*this).embedded_blob_data, sticky_embedded_blob_data());
        rt::check!(_cmp, v8_fatal, c"embedded_blob_data_ == StickyEmbeddedBlobData()");
        (*this).embedded_blob_code = std::ptr::null::<u8>();
        (*this).embedded_blob_code_size = 0;
        (*this).embedded_blob_data = std::ptr::null::<u8>();
        (*this).embedded_blob_data_size = 0;
        __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::store(
            CURRENT_EMBEDDED_BLOB_CODE.p() as *mut __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
            std::ptr::null::<u8>(),
            MEMORY_ORDER_RELAXED,
        );
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
            &raw mut (*CURRENT_EMBEDDED_BLOB_CODE_SIZE.p()).base.base,
            0,
            MEMORY_ORDER_RELAXED,
        );
        __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::store(
            CURRENT_EMBEDDED_BLOB_DATA.p() as *mut __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
            std::ptr::null::<u8>(),
            MEMORY_ORDER_RELAXED,
        );
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::store(
            &raw mut (*CURRENT_EMBEDDED_BLOB_DATA_SIZE.p()).base.base,
            0,
            MEMORY_ORDER_RELAXED,
        );
        *STICKY_EMBEDDED_BLOB_CODE.p() = std::ptr::null::<u8>();
        *STICKY_EMBEDDED_BLOB_CODE_SIZE.p() = 0;
        *STICKY_EMBEDDED_BLOB_DATA.p() = std::ptr::null::<u8>();
        *STICKY_EMBEDDED_BLOB_DATA_SIZE.p() = 0;
    }

    /// These always return the same result as static methods above, but don't
    /// access the global atomic variable (and thus *might be* slightly faster).
    pub unsafe fn embedded_blob_code(this: *const Self) -> *const u8 { (*this).embedded_blob_code }

    pub unsafe fn embedded_blob_code_size(this: *const Self) -> u32 { (*this).embedded_blob_code_size }

    pub unsafe fn embedded_blob_data(this: *const Self) -> *const u8 { (*this).embedded_blob_data }

    pub unsafe fn embedded_blob_data_size(this: *const Self) -> u32 { (*this).embedded_blob_data_size }

    pub unsafe fn current_embedded_blob_code() -> *const u8 {
        __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::load(
            CURRENT_EMBEDDED_BLOB_CODE.p() as *const __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
            MEMORY_ORDER_RELAXED,
        )
    }

    pub unsafe fn current_embedded_blob_code_size() -> u32 {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*CURRENT_EMBEDDED_BLOB_CODE_SIZE.p()).base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    pub unsafe fn current_embedded_blob_data() -> *const u8 {
        __atomic_base::<*const u8, __cxx_atomic_base_impl<*const u8>>::load(
            CURRENT_EMBEDDED_BLOB_DATA.p() as *const __atomic_base<*const u8, __cxx_atomic_base_impl<*const u8>>,
            MEMORY_ORDER_RELAXED,
        )
    }

    pub unsafe fn current_embedded_blob_data_size() -> u32 {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*CURRENT_EMBEDDED_BLOB_DATA_SIZE.p()).base.base,
            MEMORY_ORDER_RELAXED,
        )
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
        let embedded_blob_code_start = Self::current_embedded_blob_code() as usize;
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
    pub unsafe fn hash_isolate_for_embedded_blob(this: *mut Self) -> usize {
        let mut hash = HASH_ISOLATE_FOR_EMBEDDED_BLOB_SEED;
        // Hash static entries of the roots table.
        hash = hash_combine_7::<usize, bool, usize>(hash, &true);
        hash = hash_combine_i32_2::<usize>(hash, &(RootIndex::READ_ONLY_ROOTS_COUNT as i32));
        // As many lines as before: heap snapshots print the number of one below.
        let mut i = RootIndex::FIRST_READ_ONLY_ROOT;
        while i as u16 <= RootIndex::LAST_READ_ONLY_ROOT as u16 {
            hash = hash_combine_7::<u32, usize, u32>(crate::static_roots::AddressOf(i), &raw const hash);
            inc(&raw mut i);
        }
        // Hash data sections of builtin code objects.
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = Builtins::code(Self::builtins(this), builtin);
            let code_ptr = code.base.address() as *mut u8;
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
            let mut flags = Code::flags(code.arrow(), RELAXED_LOAD);
            flags &= !<BitField<bool, 4, 1>>::MASK_BOOL;
            hash = hash_combine_7::<usize, u32, usize>(hash, &raw const flags);
            // Proceed past the flags field.
            for j in START_OFFSET..Code::UNALIGNED_SIZE as i32 {
                hash = hash_combine_usize_2(hash, *code_ptr.offset(j as isize) as usize);
            }
            builtins::inc(&raw mut builtin);
        }
        // The builtins constants table is also tightly tied to embedded builtins.
        hash = hash_combine_7::<usize, u32, usize>(
            hash,
            SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                Heap::builtins_constants_table(&raw mut (*this).heap).arrow() as *const FixedArrayBase,
            )),
        );
        hash
    }
}

pub const HASH_ISOLATE_FOR_EMBEDDED_BLOB_SEED: usize = 0;

/// Proceed past the flags field.
pub const START_OFFSET: i32 = Code::INSTRUCTION_SIZE_OFFSET as i32;

rt::thread_local! { pub static G_CURRENT_PER_ISOLATE_THREAD_DATA: *mut PerIsolateThreadData; }

rt::thread_local! { pub static G_CURRENT_ISOLATE: *mut Isolate; }

impl Isolate {
    pub unsafe fn set_current(isolate: *mut Self) { *G_CURRENT_ISOLATE.p() = isolate; }
}

/// A global counter for all generated Isolates, might overflow.
pub static ISOLATE_COUNTER: rt::Global<atomic<i32, AtomicBaseTrue<i32>>> = rt::Global::zeroed();

impl Isolate {
    /// Find the PerThread for this particular (isolate, thread) combination.
    /// If one does not yet exist, allocate a new one.
    pub unsafe fn find_or_allocate_per_thread_data_for_this_thread(this: *mut Self) -> *mut PerIsolateThreadData {
        let thread_id = ThreadId::current();
        let mut per_thread: *mut PerIsolateThreadData;
        {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex));
            per_thread = ThreadDataTable::lookup(&raw mut (*this).thread_data_table, thread_id);
            if per_thread.is_null() {
                if V8_FLAGS.adjust_os_scheduling_parameters.to_bool() {
                    OS::adjust_scheduling_params();
                }
                per_thread = rt::new_at(
                    rt::operator_new(size_of::<PerIsolateThreadData>()) as *mut PerIsolateThreadData,
                    PerIsolateThreadData::new(this, thread_id),
                );
                ThreadDataTable::insert(&raw mut (*this).thread_data_table, per_thread);
            }
        }
        per_thread
    }

    /// Discard the PerThread for this particular (isolate, thread) combination
    /// If one does not yet exist, no-op.
    pub unsafe fn discard_per_thread_data_for_this_thread(this: *mut Self) {
        let thread_id = ThreadId::try_get_current();
        if thread_id.is_valid() {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex));
            let per_thread = ThreadDataTable::lookup(&raw mut (*this).thread_data_table, thread_id);
            if !per_thread.is_null() {
                ThreadDataTable::remove(&raw mut (*this).thread_data_table, per_thread);
            }
        }
    }

    /// Find the PerThread for this particular (isolate, thread) combination
    /// If one does not yet exist, return null.
    pub unsafe fn find_per_thread_data_for_this_thread(this: *mut Self) -> *mut PerIsolateThreadData {
        let thread_id = ThreadId::current();
        Self::find_per_thread_data_for_thread(this, thread_id)
    }

    /// Find the PerThread for given (isolate, thread) combination
    /// If one does not yet exist, return null.
    pub unsafe fn find_per_thread_data_for_thread(this: *mut Self, thread_id: ThreadId) -> *mut PerIsolateThreadData {
        let per_thread: *mut PerIsolateThreadData = {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex));
            ThreadDataTable::lookup(&raw mut (*this).thread_data_table, thread_id)
        };
        per_thread
    }

    pub unsafe fn initialize_once_per_process() { Heap::initialize_once_per_process(); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn iterate_with_thread_storage(
        this: *mut Self,
        v: *mut RootVisitor,
        thread_storage: *mut i8,
    ) -> *mut i8 {
        let thread = thread_storage as *mut ThreadLocalTop;
        Self::iterate_with_thread(this, v, thread);
        // Normally, ThreadLocalTop::topmost_script_having_context is visited weakly
        // but in order to simplify handling of frozen threads we just clear it.
        // Otherwise, we'd need to traverse the thread_storage again just to find this
        // one field.
        (*thread).topmost_script_having_context = <Tagged<contexts::Context>>::new();
        thread_storage.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn iterate_thread(this: *mut Self, v: *mut ThreadVisitor, t: *mut i8) {
        let thread = t as *mut ThreadLocalTop;
        ThreadVisitor::visit_thread(v, this, thread);
    }

    pub unsafe fn iterate_with_thread(this: *mut Self, v: *mut RootVisitor, thread: *mut ThreadLocalTop) {
        // Visit the roots from the top for a given thread.
        RootVisitor::dyn_visit_root_pointer(
            v,
            visitors::Root::StackRoots,
            std::ptr::null::<i8>(),
            FullObjectSlot::with_object(
                &raw mut (*thread).exception as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
        );
        RootVisitor::dyn_visit_root_pointer(
            v,
            visitors::Root::StackRoots,
            std::ptr::null::<i8>(),
            FullObjectSlot::with_object(
                &raw mut (*thread).pending_message
                    as *mut TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
            ),
        );
        RootVisitor::dyn_visit_root_pointer(
            v,
            visitors::Root::StackRoots,
            std::ptr::null::<i8>(),
            FullObjectSlot::with_object(&raw mut (*thread).context.base.base),
        );
        RootVisitor::dyn_visit_root_pointer(
            v,
            visitors::Root::StackRoots,
            std::ptr::null::<i8>(),
            FullObjectSlot::with_object(&raw mut (*thread).last_entered_context.base.base),
        );
        let mut block = (*thread).try_catch_handler;
        while !block.is_null() {
            // TODO(3770): Make TryCatch::exception an Address (and message_obj too).
            RootVisitor::dyn_visit_root_pointer(
                v,
                visitors::Root::StackRoots,
                std::ptr::null::<i8>(),
                FullObjectSlot::with_ptr(&raw mut (*block).exception as usize),
            );
            RootVisitor::dyn_visit_root_pointer(
                v,
                visitors::Root::StackRoots,
                std::ptr::null::<i8>(),
                FullObjectSlot::with_ptr(&raw mut (*block).message_obj as usize),
            );
            block = (*block).next;
        }
        RootVisitor::dyn_visit_root_pointer(
            v,
            visitors::Root::StackRoots,
            std::ptr::null::<i8>(),
            FullObjectSlot::with_ptr(Self::continuation_preserved_embedder_data_address(this)),
        );
        RootVisitor::dyn_visit_root_pointer(
            v,
            visitors::Root::StackRoots,
            std::ptr::null::<i8>(),
            FullObjectSlot::with_object(&raw mut (*Self::isolate_data_mut(this)).active_suspender.base.base),
        );
        // Iterate over pointers on native execution stack.
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        // The vector contains at least the active Wasm/JS stack:
        for stack in rt::each(
            VectorStackMemory::begin_mut(&raw mut (*this).wasm_stacks).__i,
            VectorStackMemory::end_mut(&raw mut (*this).wasm_stacks).__i,
        ) {
            StackMemory::iterate((*stack).arrow(), v, this, thread);
        }
    }

    /// Administration
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        let current_t = Self::thread_local_top_mut(this);
        Self::iterate_with_thread(this, v, current_t);
    }

    pub unsafe fn register_try_catch_handler(this: *mut Self, that: *mut TryCatch) {
        (*Self::thread_local_top_mut(this)).try_catch_handler = that;
    }

    pub unsafe fn unregister_try_catch_handler(this: *mut Self, that: *mut TryCatch) {
        (*Self::thread_local_top_mut(this)).try_catch_handler = (*that).next;
    }

    pub unsafe fn mark_try_catch_internal(that: *mut TryCatch) { TryCatch::set_is_internal(that, true); }

    pub unsafe fn is_internal_try_catch(that: *mut TryCatch) -> bool { TryCatch::is_internal(that) }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn stack_trace_string(this: *mut Self) -> DirectHandle<crate::src::objects::string::String> {
        if (*this).stack_trace_nesting_level == 0 {
            (*this).stack_trace_nesting_level = (*this).stack_trace_nesting_level.wrapping_add(1);
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            StringStream::clear_mentioned_object_cache(this);
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
            (*this).incomplete_message = &raw mut accumulator;
            Self::print_stack_string_stream(
                this,
                &raw mut accumulator,
                PrintStackMode::PrintStackVerbose,
                AllowAllocation::new(true),
            );
            let stack_trace = StringStream::to_string(&raw mut accumulator, this);
            (*this).incomplete_message = std::ptr::null_mut::<StringStream>();
            (*this).stack_trace_nesting_level = 0;
            stack_trace
        } else if (*this).stack_trace_nesting_level == 1 {
            (*this).stack_trace_nesting_level = (*this).stack_trace_nesting_level.wrapping_add(1);
            OS::print_error(c"\n\nAttempt to print stack while printing stack (double fault)\n".as_ptr(), rt::va!());
            OS::print_error(c"If you are lucky you may find a partial stack dump on stdout.\n\n".as_ptr(), rt::va!());
            StringStream::output_to_std_out((*this).incomplete_message);
            DirectHandle::<crate::src::objects::string::String>::from_handle_internalized_string(
                FactoryBase::<Factory>::empty_string(Self::factory(this) as *mut FactoryBase<Factory>),
            )
        } else {
            OS::abort()
        }
    }

    /// Stores a stack trace in a stack-allocated temporary buffer which will
    /// end up in the minidump for debugging purposes.
    #[inline(never)]
    pub unsafe fn push_stack_trace_and_die(
        this: *mut Self,
        reason: *const i8,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) -> ! {
        if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            PUSH_STACK_TRACE_AND_DIE_RECURSIVE.p() as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            true,
            MEMORY_ORDER_SEQ_CST,
        ) {
            PushStackTraceAndDieClosure::call(&PushStackTraceAndDieClosure { _empty: 0 });
            rt::unreachable();
        }
        // Constructing the stack trace requires allocations and handles and is
        // therefore only supported on the main thread.
        check!(LocalHeap::is_main_thread(LocalHeap::current()), c"LocalHeap::Current()->is_main_thread()");
        rt::local!(
            message = StackTraceFailureMessage::construct(
                this,
                StackTraceMode::IncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        StackTraceFailureMessage::print(message);
        // Print an error message similar to hitting v8_fatal under
        // `v8::base::controlled_crashes_are_harmless()`, for fuzzers / Clusterfuzz but
        // also humans investigating externally reported crashes.
        OS::print_error(
            c"\n\n#\n# Safely terminating process due to hitting Isolate::PushStackTraceAndDie\n#\n".as_ptr(),
            rt::va!(),
        );
        // Give the embedder a chance to handle the fatal error.
        let callback = Self::exception_behavior(this);
        if callback.is_some() {
            rt::known(callback)(c"Isolate::PushStackTraceAndDie".as_ptr(), reason);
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
    pub unsafe fn call(this: *const Self) {
        rt::debug_break();
        rt::trap();
    }
}

impl Isolate {
    /// Similar to the above but without collecting the stack trace.
    #[inline(never)]
    pub unsafe fn push_params_and_die(
        this: *mut Self,
        reason: *const i8,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) -> ! {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                this,
                StackTraceMode::DontIncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        StackTraceFailureMessage::print(message);
        // Print an error message similar to hitting v8_fatal under
        // `v8::base::controlled_crashes_are_harmless()`, for fuzzers / Clusterfuzz but
        // also humans investigating externally reported crashes.
        OS::print_error(
            c"\n\n#\n# Safely terminating process due to hitting Isolate::PushParamsAndDie\n#\n".as_ptr(),
            rt::va!(),
        );
        // Give the embedder a chance to handle the fatal error.
        let callback = Self::exception_behavior(this);
        if callback.is_some() {
            rt::known(callback)(c"Isolate::PushParamsAndDie".as_ptr(), reason);
        }
        OS::abort()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Like push_stack_trace_and_die but uses dump_without_crashing to continue
    /// execution.
    #[inline(never)]
    pub unsafe fn push_stack_trace_and_continue(
        this: *mut Self,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                this,
                StackTraceMode::IncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        StackTraceFailureMessage::print(message);
        Platform::dyn_dump_without_crashing(V8::get_current_platform());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Like push_params_and_die but uses dump_without_crashing to continue
    /// execution.
    #[inline(never)]
    pub unsafe fn push_params_and_continue(
        this: *mut Self,
        ptr1: *mut rt::c_void,
        ptr2: *mut rt::c_void,
        ptr3: *mut rt::c_void,
        ptr4: *mut rt::c_void,
        ptr5: *mut rt::c_void,
        ptr6: *mut rt::c_void,
    ) {
        rt::local!(
            message = StackTraceFailureMessage::construct(
                this,
                StackTraceMode::DontIncludeStackTrace,
                initializer_list::of(&[ptr1, ptr2, ptr3, ptr4, ptr5, ptr6])
            )
        );
        StackTraceFailureMessage::print(message);
        Platform::dyn_dump_without_crashing(V8::get_current_platform());
    }
}

impl StackTraceFailureMessage {
    #[inline(never)]
    pub unsafe fn print(this: *mut Self) {
        // Print the details of this failure message object, including its own address
        // to force stack allocation.
        OS::print_error(c"Stacktrace:\n    ptr0=%p\n    ptr1=%p\n    ptr2=%p\n    ptr3=%p\n    ptr4=%p\n    ptr5=%p\n    failure_message_object=%p\n%s".as_ptr(), rt::va!(rt::load_volatile(&raw mut (*this).ptrs[0]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs[1]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs[2]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs[3]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs[4]) as *mut rt::c_void, rt::load_volatile(&raw mut (*this).ptrs[5]) as *mut rt::c_void, this, &raw mut (*this).js_stack_trace[0]));
    }

    pub unsafe fn construct_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        mode: StackTraceMode,
        ptrs: *const usize,
        ptrs_count: usize,
    ) {
        (*this).start_marker = Self::START_MARKER;
        (*this).isolate = isolate;
        (*this).ptrs = [0; 64];
        (*this).middle_marker = Self::MIDDLE_MARKER;
        (*this).code_objects = [0; 4];
        (*this).js_stack_trace = [0; Self::STACKTRACE_BUFFER_SIZE as usize];
        (*this).end_marker = Self::END_MARKER;
        let ptrs_size: usize = arraysize!((*this).ptrs).min(ptrs_count);
        copy::<*const usize, *mut usize, *const usize>(ptrs, ptrs.add(ptrs_size), &raw mut (*this).ptrs[0]);
        if matches!(mode, StackTraceMode::IncludeStackTrace) {
            // Write a stracktrace into the {js_stack_trace} buffer.
            let buffer_length: usize = arraysize!((*this).js_stack_trace);
            let mut fixed = FixedStringAllocator::new(&raw mut (*this).js_stack_trace[0], (buffer_length - 1) as u32);
            let mut accumulator =
                StringStream::new(&raw mut fixed as *mut StringAllocator, ObjectPrintMode::PrintObjectConcise);
            Isolate::print_stack_string_stream(
                (*this).isolate,
                &raw mut accumulator,
                PrintStackMode::PrintStackVerbose,
                AllowAllocation::new(false),
            );
            // Keeping a reference to the last code objects to increase likelihood that
            // they get included in the minidump.
            let code_objects_length: usize = arraysize!((*this).code_objects);
            let mut i: usize = 0;
            rt::local!(it = StackFrameIterator::construct((*this).isolate));
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) && i < code_objects_length {
                *(&raw mut (*this).code_objects as *mut usize).add({
                    let v = i;
                    i += 1;
                    v
                }) = StackFrame::unchecked_code(StackFrameIterator::frame(it)).base.ptr();
                StackFrameIterator::advance(it);
            }
        }
    }
}

pub unsafe fn is_builtin_function(isolate: *mut Isolate, object: TaggedHeapObject, builtin: Builtin) -> bool {
    if !is_js_function_heap_object(object) {
        return false;
    }
    let function = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(object);
    // Currently we have to use full pointer comparison here as builtin Code
    // objects are still inside the sandbox while runtime-generated Code objects
    // are in trusted space.
    JSFunction::code(function.arrow(), IsolateForSandbox::new::<Isolate>(isolate))
        .base
        .base
        .safe_equals(Builtins::code(Isolate::builtins(isolate), builtin).base.base)
}

/// Check if the function is one of the known async function or
/// async generator fulfill handlers.
pub unsafe fn is_builtin_async_fulfill_handler(isolate: *mut Isolate, object: TaggedHeapObject) -> bool {
    is_builtin_function(isolate, object, builtin::AsyncFunctionAwaitResolveClosure)
        || is_builtin_function(isolate, object, builtin::AsyncGeneratorAwaitResolveClosure)
        || is_builtin_function(isolate, object, builtin::AsyncGeneratorYieldWithAwaitResolveClosure)
}

/// Check if the function is one of the known async function or
/// async generator fulfill handlers.
pub unsafe fn is_builtin_async_reject_handler(isolate: *mut Isolate, object: TaggedHeapObject) -> bool {
    is_builtin_function(isolate, object, builtin::AsyncFunctionAwaitRejectClosure)
        || is_builtin_function(isolate, object, builtin::AsyncGeneratorAwaitRejectClosure)
}

/// Check if the function is one of the known builtin rejection handlers that
/// rethrows the exception instead of catching it.
pub unsafe fn is_builtin_forwarding_reject_handler(isolate: *mut Isolate, object: TaggedHeapObject) -> bool {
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

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn try_get_async_generator(
    isolate: *mut Isolate,
    reaction: DirectHandle<PromiseReaction>,
) -> MaybeHandle<JSGeneratorObject> {
    let fulfill_handler = PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base;
    if is_js_generator_object_heap_object(fulfill_handler) {
        return MaybeHandle::from_handle::<JSGeneratorObject>(handle::<Tagged<JSGeneratorObject>, JSGeneratorObject>(
            cast::<TaggedHeapObject, Tagged<JSGeneratorObject>, JSGeneratorObject, HeapObject>(fulfill_handler),
            isolate,
        ));
    }
    // Check if the {reaction} has one of the known async function or
    // async generator continuations as its fulfill handler.
    if is_builtin_async_fulfill_handler(isolate, fulfill_handler) {
        // Now peek into the handlers' AwaitContext to get to
        // the JSGeneratorObject for the async function.
        let context = JSFunction::context(
            cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(fulfill_handler).arrow(),
        );
        let generator_object = Handle::<JSGeneratorObject>::with_object(
            cast::<TaggedHeapObject, Tagged<JSGeneratorObject>, JSGeneratorObject, HeapObject>(
                contexts::Context::extension(context.arrow()),
            ),
            isolate,
        );
        return MaybeHandle::from_handle::<JSGeneratorObject>(generator_object);
    }
    MaybeHandle::new()
}

pub unsafe fn try_get_wasm_suspender(
    isolate: *mut Isolate,
    handler: TaggedHeapObject,
) -> MaybeDirectHandle<WasmSuspenderObject> {
    // Check if the {handler} is WasmResume.
    if is_builtin_function(isolate, handler, builtin::WasmResume) {
        // Now peek into the handlers' AwaitContext to get to
        // the JSGeneratorObject for the async function.
        let shared =
            JSFunction::shared(cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(handler).arrow());
        if SharedFunctionInfo::has_wasm_resume_data(shared.arrow()) {
            return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                Tagged<WasmSuspenderObject>,
                WasmSuspenderObject,
            >(
                trusted_cast::<
                    Tagged<WasmSuspenderObject>,
                    Tagged<WasmSuspenderObject>,
                    WasmSuspenderObject,
                    WasmSuspenderObject,
                >(WasmResumeData::trusted_suspender(
                    SharedFunctionInfo::wasm_resume_data(shared.arrow()).arrow(),
                    IsolateForSandbox::new::<Isolate>(isolate),
                )),
                isolate,
            ));
        }
    }
    MaybeDirectHandle::new()
}

pub unsafe fn get_generator_bytecode_offset(generator_object: DirectHandle<JSGeneratorObject>) -> i32 {
    // The stored bytecode offset is relative to a different base than what
    // is used in the source position table, hence the subtraction.
    Smi::to_int(JSGeneratorObject::input_or_debug_pos(generator_object.arrow().arrow().arrow()))
        .wrapping_sub(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteBuilder {
    pub isolate: *mut Isolate,
    pub mode: FrameSkipMode,
    pub index: u32,
    pub limit: u32,
    pub caller: Handle<Object>,
    pub skip_next_frame: bool,
    pub skipped_prev_frame: bool,
    pub encountered_strict_function: bool,
    pub elements: Handle<FixedArray>,
}

impl CallSiteBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        mode: FrameSkipMode,
        limit: u32,
        caller: Handle<Object>,
    ) {
        (*this).isolate = isolate;
        (*this).mode = mode;
        (*this).index = 0;
        (*this).limit = limit;
        (*this).caller = caller;
        (*this).skip_next_frame = !matches!(mode, FrameSkipMode::SKIP_NONE);
        (*this).skipped_prev_frame = false;
        (*this).encountered_strict_function = false;
        (*this).elements = Handle::<FixedArray>::new();
        // Modern web applications are usually built with multiple layers of
        // framework and library code, and stack depth tends to be more than
        // a dozen frames, so we over-allocate a bit here to avoid growing
        // the elements array in the common case.
        (*this).elements = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            (CallSiteInfoFields::Count as u32).wrapping_mul((*this).limit.min(64)),
            AllocationType::Young,
            AllocationHint::new(),
        );
    }

    #[inline]
    pub unsafe fn set_prev_frame_as_construct_call(this: *mut Self) {
        if (*this).skipped_prev_frame {
            return;
        }
        let base_index = (*this).index.wrapping_sub(1).wrapping_mul(CallSiteInfoFields::Count as u32) as i32;
        let flags = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            (*this).elements.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            base_index.wrapping_add(CallSiteInfoFields::Flags as i32) as u32,
        ));
        if (flags & CallSiteInfoFlag::IsWasm as i32) as u32 != 0 {
            return;
        }
        <TaggedArrayBase<FixedArray, Object>>::set(
            (*this).elements.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            base_index.wrapping_add(CallSiteInfoFields::Flags as i32) as u32,
            Smi::from_int(flags | CallSiteInfoFlag::IsConstructor as i32),
        );
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *const FrameSummary) -> bool {
        if Self::full(this) {
            return false;
        }
        if FrameSummary::is_wasm(summary) {
            Self::append_wasm_frame(this, FrameSummary::as_wasm(summary));
            return true;
        }
        if FrameSummary::is_wasm_inlined(summary) {
            Self::append_wasm_inlined_frame(this, FrameSummary::as_wasm_inlined(summary));
            return true;
        }
        if FrameSummary::is_builtin(summary) {
            Self::append_builtin_frame(this, FrameSummary::as_builtin(summary));
            return true;
        }
        Self::append_java_script_frame(this, FrameSummary::as_java_script(summary));
        true
    }

    #[inline]
    pub unsafe fn append_async_frame(this: *mut Self, generator_object: DirectHandle<JSGeneratorObject>) {
        let function = DirectHandle::<JSFunction>::with_object(
            JSGeneratorObject::function(generator_object.arrow().arrow().arrow()),
            (*this).isolate,
        );
        if !Self::is_visible_in_stack_trace(this, function) {
            (*this).skipped_prev_frame = true;
            return;
        }
        let mut flags = CallSiteInfoFlag::IsAsync as i32;
        if Self::is_strict_frame(this, function) {
            flags |= CallSiteInfoFlag::IsStrict as i32;
        }
        let receiver = DirectHandle::<JSAny>::with_object_tagged(
            JSGeneratorObject::receiver(generator_object.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let code = DirectHandle::<BytecodeArray>::with_object(
            SharedFunctionInfo::get_bytecode_array_isolate(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                (*this).isolate,
            ),
            (*this).isolate,
        );
        let offset = get_generator_bytecode_offset(generator_object);
        Self::append_frame(
            this,
            DirectHandle::<UnionStringHole>::from_direct_handle_js_any(receiver),
            DirectHandle::<Union<Smi, JSFunction>>::from_direct_handle_js_function(function),
            DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_direct_handle_bytecode_array(code),
            offset,
            flags,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn append_promise_combinator_frame(
        this: *mut Self,
        element_function: DirectHandle<JSFunction>,
        combinator: DirectHandle<JSFunction>,
    ) {
        if !Self::is_visible_in_stack_trace(this, combinator) {
            (*this).skipped_prev_frame = true;
            return;
        }
        let flags = CallSiteInfoFlag::IsAsync as i32 | CallSiteInfoFlag::IsSourcePositionComputed as i32;
        let receiver = DirectHandle::<JSFunction>::with_object(
            contexts::Context::promise_function(
                JSFunction::native_context(combinator.arrow().arrow().arrow()).arrow() as *const contexts::Context
            ),
            (*this).isolate,
        );
        let code = DirectHandle::<Code>::with_object(
            JSFunction::code(combinator.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>((*this).isolate)),
            (*this).isolate,
        );
        // TODO(mmarchini) save Promises list from the Promise combinator

        // We store the offset of the promise into the element function's
        // hash field for element callbacks.
        let promise_index = Smi::to_int(JSReceiver::get_identity_hash(
            cast::<DirectHandle<JSFunction>, DirectHandle<JSReceiver>, JSReceiver, JSFunction>(element_function)
                .arrow()
                .arrow()
                .arrow(),
        ))
        .wrapping_sub(1);
        Self::append_frame(
            this,
            DirectHandle::<UnionStringHole>::from_direct_handle_js_function(receiver),
            DirectHandle::<Union<Smi, JSFunction>>::from_direct_handle_js_function(combinator),
            DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_direct_handle_code(code),
            promise_index,
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_java_script_frame(this: *mut Self, summary: *const JavaScriptFrameSummary) {
        // Filter out internal frames that we do not want to show.
        if !Self::is_visible_in_stack_trace(
            this,
            DirectHandle::<JSFunction>::from_handle(JavaScriptFrameSummary::function(summary)),
        ) {
            (*this).skipped_prev_frame = true;
            return;
        }
        let mut flags: i32 = 0;
        let function = DirectHandle::<JSFunction>::from_handle(JavaScriptFrameSummary::function(summary));
        if Self::is_strict_frame(this, function) {
            flags |= CallSiteInfoFlag::IsStrict as i32;
        }
        if JavaScriptFrameSummary::is_constructor(summary) {
            flags |= CallSiteInfoFlag::IsConstructor as i32;
        }
        Self::append_frame(
            this,
            DirectHandle::<UnionStringHole>::from_handle(cast::<
                Handle<Object>,
                Handle<UnionStringHole>,
                UnionStringHole,
                Object,
            >(JavaScriptFrameSummary::receiver(summary))),
            DirectHandle::<Union<Smi, JSFunction>>::from_direct_handle_js_function(function),
            DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_handle_code_union(handle::<
                TaggedUnion<Union<Code, BytecodeArray>>,
                Union<Code, BytecodeArray>,
            >(
                AbstractCode::to_union_type(JavaScriptFrameSummary::abstract_code(summary).arrow().arrow()),
                (*this).isolate,
            )),
            JavaScriptFrameSummary::code_offset(summary),
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_wasm_frame(this: *mut Self, summary: *const WasmFrameSummary) {
        if !matches!(WasmCode::kind(WasmFrameSummary::code(summary)), WasmCodeKind::WasmFunction) {
            return;
        }
        let instance = WasmFrameSummary::wasm_instance(summary);
        let flags = CallSiteInfoFlag::IsWasm as i32;
        let code = DirectHandle::<Undefined>::from_handle(FactoryBase::<Factory>::undefined_value(Isolate::factory(
            (*this).isolate,
        )
            as *mut FactoryBase<Factory>));
        Self::append_frame(
            this,
            DirectHandle::<UnionStringHole>::from_direct_handle_wasm_instance_object(instance),
            DirectHandle::<Union<Smi, JSFunction>>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(WasmFrameSummary::function_index(summary) as i32),
                (*this).isolate,
            )),
            DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_direct_handle_undefined(code),
            WasmFrameSummary::code_offset(summary),
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_wasm_inlined_frame(this: *mut Self, summary: *const WasmInlinedFrameSummary) {
        let code = DirectHandle::<Undefined>::from_handle(FactoryBase::<Factory>::undefined_value(Isolate::factory(
            (*this).isolate,
        )
            as *mut FactoryBase<Factory>));
        let flags = CallSiteInfoFlag::IsWasm as i32;
        Self::append_frame(
            this,
            DirectHandle::<UnionStringHole>::from_direct_handle_wasm_instance_object(
                WasmInlinedFrameSummary::wasm_instance(summary),
            ),
            DirectHandle::<Union<Smi, JSFunction>>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(WasmInlinedFrameSummary::function_index(summary) as i32),
                (*this).isolate,
            )),
            DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_direct_handle_undefined(code),
            WasmInlinedFrameSummary::code_offset(summary),
            flags,
        );
    }

    #[inline]
    pub unsafe fn append_builtin_frame(this: *mut Self, summary: *const BuiltinFrameSummary) {
        let builtin = (*summary).builtin();
        let code =
            DirectHandle::<Code>::from_handle(Builtins::code_handle(Isolate::builtins((*this).isolate), builtin));
        let function = DirectHandle::<Smi>::with_object_smi(Smi::from_int(builtin), (*this).isolate);
        let flags = CallSiteInfoFlag::IsBuiltin as i32;
        Self::append_frame(
            this,
            DirectHandle::<UnionStringHole>::from_handle(cast::<
                Handle<Object>,
                Handle<UnionStringHole>,
                UnionStringHole,
                Object,
            >(BuiltinFrameSummary::receiver(summary))),
            DirectHandle::<Union<Smi, JSFunction>>::from_direct_handle_smi(function),
            DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_direct_handle_code(code),
            (*summary).code_offset(),
            flags,
        );
    }

    #[inline]
    pub unsafe fn full(this: *mut Self) -> bool { (*this).index >= (*this).limit }

    #[inline]
    pub unsafe fn build(this: *mut Self) -> Handle<FixedArray> {
        FixedArray::right_trim_or_empty_handle(
            (*this).isolate,
            (*this).elements,
            (CallSiteInfoFields::Count as u32).wrapping_mul((*this).index),
        )
    }

    /// Poison stack frames below the first strict mode frame.
    /// The stack trace API should not expose receivers and function
    /// objects on frames deeper than the top-most one with a strict mode
    /// function.
    #[inline]
    pub unsafe fn is_strict_frame(this: *mut Self, function: DirectHandle<JSFunction>) -> bool {
        if !(*this).encountered_strict_function {
            (*this).encountered_strict_function =
                is_strict(SharedFunctionInfo::language_mode(
                    JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
                )) || SharedFunctionInfo::is_api_function(JSFunction::shared(function.arrow().arrow().arrow()).arrow());
        }
        (*this).encountered_strict_function
    }

    /// Determines whether the given stack frame should be displayed in a stack
    /// trace.
    #[inline]
    pub unsafe fn is_visible_in_stack_trace(this: *mut Self, function: DirectHandle<JSFunction>) -> bool {
        Self::should_include_frame(this, function)
            && Self::is_not_hidden(this, function)
            && NativeContext::has_same_security_token_as(
                JSFunction::native_context(function.arrow().arrow().arrow()).arrow(),
                Isolate::raw_native_context((*this).isolate),
            )
    }

    /// This mechanism excludes a number of uninteresting frames from the stack
    /// trace. This can be be the first frame (which will be a builtin-exit frame
    /// for the error constructor builtin) or every frame until encountering a
    /// user-specified function.
    #[inline]
    pub unsafe fn should_include_frame(this: *mut Self, function: DirectHandle<JSFunction>) -> bool {
        match (*this).mode {
            FrameSkipMode::SKIP_NONE => true,
            FrameSkipMode::SKIP_FIRST => {
                if !(*this).skip_next_frame {
                    return true;
                }
                (*this).skip_next_frame = false;
                false
            }
            FrameSkipMode::SKIP_UNTIL_SEEN => {
                if (*this).skip_next_frame && function.deref().base.base.eq((*this).caller.deref_object().base) {
                    (*this).skip_next_frame = false;
                    return false;
                }
                !(*this).skip_next_frame
            }
        }
    }

    #[inline]
    pub unsafe fn is_not_hidden(this: *mut Self, function: DirectHandle<JSFunction>) -> bool {
        // TODO(szuend): Remove this check once the flag is enabled
        //               by default.
        if !V8_FLAGS.experimental_stack_trace_frames.to_bool()
            && SharedFunctionInfo::is_api_function(JSFunction::shared(function.arrow().arrow().arrow()).arrow())
        {
            return false;
        }
        // Functions defined not in user scripts are not visible unless directly
        // exposed, in which case the native flag is set.
        // The --builtins-in-stack-traces command line flag allows including
        // internal call sites in the stack trace for debugging purposes.
        if !V8_FLAGS.builtins_in_stack_traces.to_bool()
            && !SharedFunctionInfo::is_user_java_script(JSFunction::shared(function.arrow().arrow().arrow()).arrow())
        {
            return SharedFunctionInfo::native(JSFunction::shared(function.arrow().arrow().arrow()).arrow())
                || SharedFunctionInfo::is_api_function(JSFunction::shared(function.arrow().arrow().arrow()).arrow());
        }
        true
    }

    /// Store a deferred entry for a baseline frame.
    /// Stores the Code + raw PC offset; bytecode offset resolution
    /// happens lazily in expand_deferred_frames().
    #[inline]
    pub unsafe fn append_deferred_frame(this: *mut Self, frame: *mut JavaScriptFrame, deferred_flag: i32) -> bool {
        if Self::full(this) {
            return false;
        }
        let function = DirectHandle::<JSFunction>::with_object(JavaScriptFrame::function(frame), (*this).isolate);
        if !Self::is_visible_in_stack_trace(this, function) {
            (*this).skipped_prev_frame = true;
            return true;
        }
        let mut flags = deferred_flag;
        if Self::is_strict_frame(this, function) {
            flags |= CallSiteInfoFlag::IsStrict as i32;
        }
        if JavaScriptFrame::is_constructor(frame) {
            flags |= CallSiteInfoFlag::IsConstructor as i32;
        }
        let code = StackFrame::lookup_code(frame as *const StackFrame);
        let pc_offset =
            StackFrame::pc(frame as *const StackFrame).wrapping_sub(Code::instruction_start(code.arrow())) as i32;
        Self::append_frame(
            this,
            DirectHandle::<UnionStringHole>::from_handle(cast::<
                Handle<Object>,
                Handle<UnionStringHole>,
                UnionStringHole,
                Object,
            >(handle::<TaggedObject, Object>(
                CommonFrameWithJSLinkage::receiver(frame as *const CommonFrameWithJSLinkage),
                (*this).isolate,
            ))),
            DirectHandle::<Union<Smi, JSFunction>>::from_direct_handle_js_function(function),
            DirectHandle::<Union3<Code, BytecodeArray, Undefined>>::from_handle_code(handle::<Tagged<Code>, Code>(
                code,
                (*this).isolate,
            )),
            pc_offset,
            flags,
        );
        true
    }

    #[inline]
    pub unsafe fn append_frame(
        this: *mut Self,
        mut receiver_or_instance: DirectHandle<UnionStringHole>,
        function: DirectHandle<Union<Smi, JSFunction>>,
        code_obj: DirectHandle<Union3<Code, BytecodeArray, Undefined>>,
        offset: i32,
        flags: i32,
    ) {
        if is_tdz_hole_object(receiver_or_instance.deref_2().base) {
            // TODO(jgruber): Fix all cases in which frames give us a hole value
            // (e.g. the receiver in RegExp constructor frames).
            receiver_or_instance = DirectHandle::<UnionStringHole>::from_handle_undefined(
                FactoryBase::<Factory>::undefined_value(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>),
            );
        }
        let base_index = (*this).index.wrapping_mul(CallSiteInfoFields::Count as u32) as i32;
        // Set the last field first and grow the array if needed.
        const { assert!(CallSiteInfoFields::Flags as i32 == CallSiteInfoFields::Count as i32 - 1) };
        (*this).elements = FixedArray::set_and_grow_smi_handle(
            (*this).isolate,
            (*this).elements,
            base_index.wrapping_add(CallSiteInfoFields::Flags as i32) as u32,
            Smi::from_int(flags),
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            (*this).elements.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            base_index.wrapping_add(CallSiteInfoFields::Receiver as i32) as u32,
            receiver_or_instance.deref_2().base,
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            (*this).elements.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            base_index.wrapping_add(CallSiteInfoFields::Function as i32) as u32,
            function.deref_2().base,
            DEFAULT_MODE,
        );
        let mut code = DirectHandle::<Code>::new();
        if try_cast_union_direct_handle::<Union3<Code, BytecodeArray, Undefined>, Code, CastTraitsCode>(
            code_obj,
            &raw mut code,
        ) {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                (*this).elements.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                (base_index + CallSiteInfoFields::Code as i32) as u32,
                TaggedObject::from_tagged_impl(Code::wrapper(code.arrow().arrow().arrow()).base.base),
                DEFAULT_MODE,
            );
        } else {
            let mut bytecode = DirectHandle::<BytecodeArray>::new();
            if try_cast_union_direct_handle::<
                Union3<Code, BytecodeArray, Undefined>,
                BytecodeArray,
                CastTraitsBytecodeArray,
            >(code_obj, &raw mut bytecode)
            {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    (*this).elements.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    (base_index + CallSiteInfoFields::Code as i32) as u32,
                    TaggedObject::from_tagged_impl(BytecodeArray::wrapper(bytecode.arrow().arrow().arrow()).base.base),
                    DEFAULT_MODE,
                );
            } else {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    (*this).elements.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    (base_index + CallSiteInfoFields::Code as i32) as u32,
                    TaggedObject::from_tagged_impl(
                        FactoryBase::<Factory>::undefined_value(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    DEFAULT_MODE,
                );
            }
        }
        <TaggedArrayBase<FixedArray, Object>>::set(
            (*this).elements.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            base_index.wrapping_add(CallSiteInfoFields::Offset as i32) as u32,
            Smi::from_int(offset),
        );
        (*this).index = (*this).index.wrapping_add(1);
        (*this).skipped_prev_frame = false;
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn capture_async_stack_trace_js_promise(
    isolate: *mut Isolate,
    mut promise: DirectHandle<JSPromise>,
    builder: *mut CallSiteBuilder,
) {
    while !CallSiteBuilder::full(builder) {
        // Check that the {promise} is not settled.
        if !matches!(JSPromise::status(promise.arrow().arrow().arrow()), PromiseState::Pending) {
            return;
        }
        // Check that we have exactly one PromiseReaction on the {promise}.
        if !is_promise_reaction(JSPromise::reactions(promise.arrow().arrow().arrow())) {
            return;
        }
        let reaction = DirectHandle::<PromiseReaction>::with_object(
            cast::<TaggedObject, Tagged<PromiseReaction>, PromiseReaction, Object>(JSPromise::reactions(
                promise.arrow().arrow().arrow(),
            )),
            isolate,
        );
        if !is_smi_object(PromiseReaction::next(reaction.arrow().arrow().arrow()).base) {
            return;
        }
        let mut generator_object = Handle::<JSGeneratorObject>::new();
        if try_get_async_generator(isolate, reaction).to_handle(&raw mut generator_object) {
            check!(
                JSGeneratorObject::is_suspended(generator_object.arrow().arrow()),
                c"generator_object->is_suspended()"
            );
            // Append async frame corresponding to the {generator_object}.
            CallSiteBuilder::append_async_frame(
                builder,
                DirectHandle::<JSGeneratorObject>::from_handle(generator_object),
            );
            // Try to continue from here.
            if is_js_async_function_object(generator_object.deref().base) {
                let async_function_object = cast::<
                    Handle<JSGeneratorObject>,
                    Handle<JSAsyncFunctionObject>,
                    JSAsyncFunctionObject,
                    JSGeneratorObject,
                >(generator_object);
                promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                    JSAsyncFunctionObject::promise(async_function_object.arrow().arrow()),
                    isolate,
                );
            } else {
                let async_generator_object = cast::<
                    Handle<JSGeneratorObject>,
                    Handle<JSAsyncGeneratorObject>,
                    JSAsyncGeneratorObject,
                    JSGeneratorObject,
                >(generator_object);
                if is_undefined(JSAsyncGeneratorObject::queue(async_generator_object.arrow().arrow()).base) {
                    return;
                }
                let async_generator_request = DirectHandle::<AsyncGeneratorRequest>::with_object(
                    cast::<
                        TaggedUnion<Union<AsyncGeneratorRequest, Undefined>>,
                        Tagged<AsyncGeneratorRequest>,
                        AsyncGeneratorRequest,
                        Union<AsyncGeneratorRequest, Undefined>,
                    >(JSAsyncGeneratorObject::queue(async_generator_object.arrow().arrow())),
                    isolate,
                );
                promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                    cast::<Tagged<JSPromise>, Tagged<JSPromise>, JSPromise, JSPromise>(AsyncGeneratorRequest::promise(
                        async_generator_request.arrow().arrow().arrow(),
                    )),
                    isolate,
                );
            }
        } else if is_builtin_function(
            isolate,
            PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base,
            builtin::PromiseAllResolveElementClosure,
        ) {
            let function = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSProxyJSGeneratorObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSProxyJSGeneratorObject,
                >(PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow())),
                isolate,
            );
            let context = DirectHandle::<contexts::Context>::with_object(
                JSFunction::context(function.arrow().arrow().arrow()),
                isolate,
            );
            let combinator = DirectHandle::<JSFunction>::with_object(
                contexts::Context::promise_all(
                    contexts::Context::native_context(context.arrow().arrow().arrow()).arrow()
                        as *const contexts::Context,
                ),
                isolate,
            );
            CallSiteBuilder::append_promise_combinator_frame(builder, function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.all() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = DirectHandle::<PromiseCapability>::with_object(
                cast::<TaggedObject, Tagged<PromiseCapability>, PromiseCapability, Object>(
                    contexts::Context::get_no_cell(context.arrow().arrow().arrow(), index),
                ),
                isolate,
            );
            if !is_js_promise_heap_object(PromiseCapability::promise(capability.arrow().arrow().arrow()).base) {
                return;
            }
            promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                cast::<
                    TaggedUnion<Union<JSReceiver, Undefined>>,
                    Tagged<JSPromise>,
                    JSPromise,
                    Union<JSReceiver, Undefined>,
                >(PromiseCapability::promise(capability.arrow().arrow().arrow())),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base,
            builtin::PromiseAllSettledResolveElementClosure,
        ) {
            let function = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSProxyJSGeneratorObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSProxyJSGeneratorObject,
                >(PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow())),
                isolate,
            );
            let context = DirectHandle::<contexts::Context>::with_object(
                JSFunction::context(function.arrow().arrow().arrow()),
                isolate,
            );
            let combinator = DirectHandle::<JSFunction>::with_object(
                contexts::Context::promise_all_settled(
                    contexts::Context::native_context(context.arrow().arrow().arrow()).arrow()
                        as *const contexts::Context,
                ),
                isolate,
            );
            CallSiteBuilder::append_promise_combinator_frame(builder, function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.allSettled() resolve element context to
            // find the promise capability that's being resolved when all
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ALL_RESOLVE_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = DirectHandle::<PromiseCapability>::with_object(
                cast::<TaggedObject, Tagged<PromiseCapability>, PromiseCapability, Object>(
                    contexts::Context::get_no_cell(context.arrow().arrow().arrow(), index),
                ),
                isolate,
            );
            if !is_js_promise_heap_object(PromiseCapability::promise(capability.arrow().arrow().arrow()).base) {
                return;
            }
            promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                cast::<
                    TaggedUnion<Union<JSReceiver, Undefined>>,
                    Tagged<JSPromise>,
                    JSPromise,
                    Union<JSReceiver, Undefined>,
                >(PromiseCapability::promise(capability.arrow().arrow().arrow())),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            PromiseReaction::reject_handler(reaction.arrow().arrow().arrow()).base,
            builtin::PromiseAnyRejectElementClosure,
        ) {
            let function = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSProxyJSGeneratorObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSProxyJSGeneratorObject,
                >(PromiseReaction::reject_handler(reaction.arrow().arrow().arrow())),
                isolate,
            );
            let context = DirectHandle::<contexts::Context>::with_object(
                JSFunction::context(function.arrow().arrow().arrow()),
                isolate,
            );
            let combinator = DirectHandle::<JSFunction>::with_object(
                contexts::Context::promise_any(
                    contexts::Context::native_context(context.arrow().arrow().arrow()).arrow()
                        as *const contexts::Context,
                ),
                isolate,
            );
            CallSiteBuilder::append_promise_combinator_frame(builder, function, combinator);
            if is_native_context_heap_object(context.deref().base) {
                // NativeContext is used as a marker that the closure was already
                // called. We can't access the reject element context any more.
                return;
            }
            // Now peek into the Promise.any() reject element context to
            // find the promise capability that's being resolved when any of
            // the concurrent promises resolve.
            let index = PromiseBuiltins::PROMISE_ANY_REJECT_ELEMENT_CAPABILITY_SLOT as i32;
            let capability = DirectHandle::<PromiseCapability>::with_object(
                cast::<TaggedObject, Tagged<PromiseCapability>, PromiseCapability, Object>(
                    contexts::Context::get_no_cell(context.arrow().arrow().arrow(), index),
                ),
                isolate,
            );
            if !is_js_promise_heap_object(PromiseCapability::promise(capability.arrow().arrow().arrow()).base) {
                return;
            }
            promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                cast::<
                    TaggedUnion<Union<JSReceiver, Undefined>>,
                    Tagged<JSPromise>,
                    JSPromise,
                    Union<JSReceiver, Undefined>,
                >(PromiseCapability::promise(capability.arrow().arrow().arrow())),
                isolate,
            );
        } else if is_builtin_function(
            isolate,
            PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base,
            builtin::PromiseCapabilityDefaultResolve,
        ) {
            let function = DirectHandle::<JSFunction>::with_object(
                cast::<
                    TaggedUnion<UnionJSProxyJSGeneratorObject>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSProxyJSGeneratorObject,
                >(PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow())),
                isolate,
            );
            let context = DirectHandle::<contexts::Context>::with_object(
                JSFunction::context(function.arrow().arrow().arrow()),
                isolate,
            );
            let promise_or_undefined = contexts::Context::get_no_cell(
                context.arrow().arrow().arrow(),
                PromiseBuiltins::PROMISE_IF_NOT_RESOLVED_SLOT as i32,
            );
            if !try_cast_object_direct_handle::<JSPromise, (), (), (), ()>(
                direct_handle_tagged::<TaggedObject, Object>(promise_or_undefined, isolate),
                &raw mut promise,
            ) {
                return;
            }
        } else {
            let mut suspender = DirectHandle::<WasmSuspenderObject>::new();
            if try_get_wasm_suspender(isolate, PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base)
                .to_handle(&raw mut suspender)
            {
                let _cmp = cmp_ne_impl_stack_memory(
                    WasmSuspenderObject::stack(suspender.arrow().arrow().arrow()),
                    std::ptr::null_mut::<rt::c_void>(),
                );
                rt::check!(_cmp, v8_fatal, c"suspender->stack() != nullptr");
                let _cmp = cmp_eq_impl_stack_state(
                    (*StackMemory::jmpbuf(WasmSuspenderObject::stack(suspender.arrow().arrow().arrow()))).state,
                    StackState::Suspended,
                );
                rt::check!(_cmp, v8_fatal, c"suspender->stack()->jmpbuf()->state == wasm::JumpBuffer::Suspended");
                {
                    rt::local!(
                        it = StackFrameIterator::construct_with_stack(
                            isolate,
                            WasmSuspenderObject::stack(suspender.arrow().arrow().arrow())
                        )
                    );
                    while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                        let frame = StackFrameIterator::frame(it);
                        if StackFrame::is_wasm(frame) {
                            rt::local!(summaries, FrameSummaries);
                            CommonFrame::dyn_summarize(summaries, CommonFrame::cast(frame), AllowAllocation::new(true));
                            let _summaries = rt::guard(summaries);
                            let range = reversed::<
                                *mut SmallVector<FrameSummary, 3>,
                                reverse_iterator<*mut FrameSummary>,
                                SmallVector<FrameSummary, 3>,
                            >(&raw mut (*summaries).frames);
                            let mut begin = range.begin();
                            let end = range.end();
                            while ne::<FrameSummary>(begin, end) {
                                'next: {
                                    let summary = begin.deref();
                                    if !NativeContext::has_same_security_token_as(
                                        FrameSummary::native_context(summary).arrow().arrow().arrow(),
                                        Isolate::raw_native_context(isolate),
                                    ) {
                                        break 'next;
                                    }
                                    if !CallSiteBuilder::visit(builder, summary) {
                                        return;
                                    }
                                }
                                reverse_iterator::<*mut FrameSummary>::inc(&raw mut begin);
                            }
                        }
                        StackFrameIterator::advance(it);
                    }
                }
                let promise_obj = TaggedObject::from_tagged_impl(
                    WasmSuspenderObject::promise(suspender.arrow().arrow().arrow()).base.base,
                );
                if is_js_promise(promise_obj) {
                    promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                        cast::<TaggedObject, Tagged<JSPromise>, JSPromise, Object>(promise_obj),
                        isolate,
                    );
                } else {
                    return;
                }
            } else {
                // We have some generic promise chain here, so try to
                // continue with the chained promise on the reaction
                // (only works for native promise chains).
                let promise_or_capability = Handle::<HeapObject>::with_object_heap_object(
                    PromiseReaction::promise_or_capability(reaction.arrow().arrow().arrow()).base,
                    isolate,
                );
                if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                    promise = DirectHandle::<JSPromise>::from_handle(cast::<
                        Handle<HeapObject>,
                        Handle<JSPromise>,
                        JSPromise,
                        HeapObject,
                    >(promise_or_capability));
                } else if is_promise_capability_heap_object(promise_or_capability.deref_heap_object()) {
                    let capability = cast::<Handle<HeapObject>, Handle<PromiseCapability>, PromiseCapability, HeapObject>(
                        promise_or_capability,
                    );
                    if !is_js_promise_heap_object(PromiseCapability::promise(capability.arrow().arrow()).base) {
                        return;
                    }
                    promise = direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                        cast::<
                            TaggedUnion<Union<JSReceiver, Undefined>>,
                            Tagged<JSPromise>,
                            JSPromise,
                            Union<JSReceiver, Undefined>,
                        >(PromiseCapability::promise(capability.arrow().arrow())),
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

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn try_get_current_task_promise(isolate: *mut Isolate) -> MaybeDirectHandle<JSPromise> {
    let current_microtask =
        Handle::<Object>::from_handle::<HeapObject>(Factory::current_microtask(Isolate::factory(isolate)));
    if is_promise_reaction_job_task(current_microtask.deref_object()) {
        let promise_reaction_job_task =
            cast::<Handle<Object>, Handle<PromiseReactionJobTask>, PromiseReactionJobTask, Object>(current_microtask);
        // Check if the {reaction} has one of the known async function or
        // async generator continuations as its fulfill handler.
        let mut generator_object = <Tagged<JSGeneratorObject>>::new();
        if is_js_generator_object_heap_object(
            PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()).base,
        ) {
            generator_object =
                cast::<TaggedUnion<UnionJSFunction>, Tagged<JSGeneratorObject>, JSGeneratorObject, UnionJSFunction>(
                    PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()),
                );
        } else if is_builtin_async_fulfill_handler(
            isolate,
            PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()).base,
        ) || is_builtin_async_reject_handler(
            isolate,
            PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()).base,
        ) {
            // Now peek into the handlers' AwaitContext to get to
            // the JSGeneratorObject for the async function.
            let context = JSFunction::context(
                cast::<TaggedUnion<UnionJSFunction>, Tagged<JSFunction>, JSFunction, UnionJSFunction>(
                    PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()),
                )
                .arrow(),
            );
            generator_object = cast::<TaggedHeapObject, Tagged<JSGeneratorObject>, JSGeneratorObject, HeapObject>(
                contexts::Context::extension(context.arrow()),
            );
        }
        if !generator_object.base.is_null() {
            if JSGeneratorObject::is_executing(generator_object.arrow()) {
                if is_js_async_function_object(generator_object.base) {
                    let async_function_object = cast::<
                        Tagged<JSGeneratorObject>,
                        Tagged<JSAsyncFunctionObject>,
                        JSAsyncFunctionObject,
                        JSGeneratorObject,
                    >(generator_object);
                    let promise = DirectHandle::<JSPromise>::with_object(
                        JSAsyncFunctionObject::promise(async_function_object.arrow()),
                        isolate,
                    );
                    return MaybeDirectHandle::from_direct_handle(promise);
                } else {
                    let async_generator_object = cast::<
                        Tagged<JSGeneratorObject>,
                        Tagged<JSAsyncGeneratorObject>,
                        JSAsyncGeneratorObject,
                        JSGeneratorObject,
                    >(generator_object);
                    let queue = TaggedObject::from_tagged_impl(
                        JSAsyncGeneratorObject::queue(async_generator_object.arrow()).base.base,
                    );
                    if !is_undefined_object(queue) {
                        let async_generator_request =
                            cast::<TaggedObject, Tagged<AsyncGeneratorRequest>, AsyncGeneratorRequest, Object>(queue);
                        let promise = DirectHandle::<JSPromise>::with_object(
                            cast::<Tagged<JSPromise>, Tagged<JSPromise>, JSPromise, JSPromise>(
                                AsyncGeneratorRequest::promise(async_generator_request.arrow()),
                            ),
                            isolate,
                        );
                        return MaybeDirectHandle::from_direct_handle(promise);
                    }
                }
            }
        } else {
            let mut suspender = DirectHandle::<WasmSuspenderObject>::new();
            if try_get_wasm_suspender(
                isolate,
                PromiseReactionJobTask::handler(promise_reaction_job_task.arrow().arrow()).base,
            )
            .to_handle(&raw mut suspender)
            {
                // The {promise_reaction_job_task} belongs to a suspended Wasm stack
                return MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<JSPromise>, JSPromise>(
                    cast::<
                        TaggedUnion<Union<JSPromise, Undefined>>,
                        Tagged<JSPromise>,
                        JSPromise,
                        Union<JSPromise, Undefined>,
                    >(WasmSuspenderObject::promise(suspender.arrow().arrow().arrow())),
                    isolate,
                ));
            }
            // The {promise_reaction_job_task} doesn't belong to an await (or
            // yield inside an async generator) or a suspended Wasm stack,
            // but we might still be able to find an async frame if we follow
            // along the chain of promises on the {promise_reaction_job_task}.
            let promise_or_capability = DirectHandle::<HeapObject>::with_object_heap_object(
                PromiseReactionJobTask::promise_or_capability(promise_reaction_job_task.arrow().arrow()).base,
                isolate,
            );
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                let promise = cast::<DirectHandle<HeapObject>, DirectHandle<JSPromise>, JSPromise, HeapObject>(
                    promise_or_capability,
                );
                return MaybeDirectHandle::from_direct_handle(promise);
            }
        }
    } else if is_promise_resolve_thenable_job_task(current_microtask.deref_object()) {
        let promise_resolve_thenable_job_task =
            cast::<Handle<Object>, Handle<PromiseResolveThenableJobTask>, PromiseResolveThenableJobTask, Object>(
                current_microtask,
            );
        let promise = DirectHandle::<JSPromise>::with_object(
            PromiseResolveThenableJobTask::promise_to_resolve(promise_resolve_thenable_job_task.arrow().arrow()),
            isolate,
        );
        return MaybeDirectHandle::from_direct_handle(promise);
    } else if is_async_resume_task(current_microtask.deref_object()) {
        let async_resume_task =
            cast::<Handle<Object>, Handle<AsyncResumeTask>, AsyncResumeTask, Object>(current_microtask);
        let mut generator_object = AsyncResumeTask::generator(async_resume_task.arrow().arrow());
        if JSGeneratorObject::is_executing(generator_object.arrow()) {
            let kind = AsyncResumeTask::kind(async_resume_task.arrow().arrow());
            if kind == AsyncResumeTaskKind::AsyncFunctionAwait as i32 {
                let async_function_object = cast::<
                    Tagged<JSGeneratorObject>,
                    Tagged<JSAsyncFunctionObject>,
                    JSAsyncFunctionObject,
                    JSGeneratorObject,
                >(generator_object);
                let promise = DirectHandle::<JSPromise>::with_object(
                    JSAsyncFunctionObject::promise(async_function_object.arrow()),
                    isolate,
                );
                return MaybeDirectHandle::from_direct_handle(promise);
            } else {
                let async_generator_object = cast::<
                    Tagged<JSGeneratorObject>,
                    Tagged<JSAsyncGeneratorObject>,
                    JSAsyncGeneratorObject,
                    JSGeneratorObject,
                >(generator_object);
                let queue = TaggedObject::from_tagged_impl(
                    JSAsyncGeneratorObject::queue(async_generator_object.arrow()).base.base,
                );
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
                    cast::<TaggedObject, Tagged<AsyncGeneratorRequest>, AsyncGeneratorRequest, Object>(queue);
                let promise = DirectHandle::<JSPromise>::with_object(
                    cast::<Tagged<JSPromise>, Tagged<JSPromise>, JSPromise, JSPromise>(AsyncGeneratorRequest::promise(
                        async_generator_request.arrow(),
                    )),
                    isolate,
                );
                return MaybeDirectHandle::from_direct_handle(promise);
            }
        }
    }
    MaybeDirectHandle::new()
}

pub unsafe fn capture_async_stack_trace(isolate: *mut Isolate, builder: *mut CallSiteBuilder) {
    let mut promise = DirectHandle::<JSPromise>::new();
    if try_get_current_task_promise(isolate).to_handle(&raw mut promise) {
        capture_async_stack_trace_js_promise(isolate, promise, builder);
    }
}

/// Summarize a single frame and pass each logical frame to the visitor.
pub unsafe fn visit_stack<Visitor: Copy>(
    isolate: *mut Isolate,
    visitor: *mut Visitor,
    options: StackTraceOptions,
    allow_allocation: AllowAllocation,
) where
    Visitor: Visit,
{
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            let frame = StackFrameIterator::frame(it);
            match StackFrame::type_(frame) {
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
                    CommonFrame::dyn_summarize(summaries, CommonFrame::cast(frame), allow_allocation);
                    let _summaries = rt::guard(summaries);
                    let range = reversed::<
                        *mut SmallVector<FrameSummary, 3>,
                        reverse_iterator<*mut FrameSummary>,
                        SmallVector<FrameSummary, 3>,
                    >(&raw mut (*summaries).frames);
                    let mut begin = range.begin();
                    let end = range.end();
                    while ne::<FrameSummary>(begin, end) {
                        'next: {
                            let summary = begin.deref();
                            // Skip frames from other origins when asked to do so.
                            if (options & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32 == 0
                                && !NativeContext::has_same_security_token_as(
                                    FrameSummary::native_context(summary).arrow().arrow().arrow(),
                                    Isolate::raw_native_context(isolate),
                                )
                            {
                                break 'next;
                            }
                            if !<Visitor as Visit>::visit(visitor, summary) {
                                return;
                            }
                        }
                        reverse_iterator::<*mut FrameSummary>::inc(&raw mut begin);
                    }
                }
                _ => {}
            }
            StackFrameIterator::advance(it);
        }
    }
}

pub trait Visit: Sized {
    unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool;
}

/// Specialized stack walk for CallSiteBuilder, handling deferred baseline
/// frames and the construct-call flag on the previous frame.
pub unsafe fn visit_stack_for_call_site_builder(isolate: *mut Isolate, visitor: *mut CallSiteBuilder) {
    rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
    // Track whether the last physical frame produced any visited summarized
    // frames. Used to correctly attribute construct-call flags.
    let mut skipped_last_frame = true;
    {
        rt::local!(it = StackFrameIterator::construct(isolate));
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            let frame = StackFrameIterator::frame(it);
            match StackFrame::type_(frame) {
                StackFrame::BASELINE => {
                    // Baseline frames are captured as deferred entries so they can be
                    // expanded later without blocking the stack capture path.
                    if !CallSiteBuilder::append_deferred_frame(
                        visitor,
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
                    CommonFrame::dyn_summarize(summaries, CommonFrame::cast(frame), AllowAllocation::new(true));
                    let _summaries = rt::guard(summaries);
                    if (*summaries).top_frame_is_construct_call && !skipped_last_frame {
                        CallSiteBuilder::set_prev_frame_as_construct_call(visitor);
                    }
                    skipped_last_frame = true;
                    let range = reversed::<
                        *mut SmallVector<FrameSummary, 3>,
                        reverse_iterator<*mut FrameSummary>,
                        SmallVector<FrameSummary, 3>,
                    >(&raw mut (*summaries).frames);
                    let mut begin = range.begin();
                    let end = range.end();
                    while ne::<FrameSummary>(begin, end) {
                        'next: {
                            let summary = begin.deref();
                            // capture_simple_stack_trace uses kDetailed, which does not expose
                            // frames across security origins.
                            if !NativeContext::has_same_security_token_as(
                                FrameSummary::native_context(summary).arrow().arrow().arrow(),
                                Isolate::raw_native_context(isolate),
                            ) {
                                break 'next;
                            }
                            if !CallSiteBuilder::visit(visitor, summary) {
                                return;
                            }
                            skipped_last_frame = false;
                        }
                        reverse_iterator::<*mut FrameSummary>::inc(&raw mut begin);
                    }
                }
                _ => {}
            }
            StackFrameIterator::advance(it);
        }
    }
}

pub unsafe fn capture_simple_stack_trace(
    isolate: *mut Isolate,
    limit: i32,
    mode: FrameSkipMode,
    caller: Handle<Object>,
) -> Handle<FixedArray> {
    rt::object!(code_ref_scope = WasmCodeRefScope::construct());
    rt::local!(builder = CallSiteBuilder::construct(isolate, mode, limit as u32, caller));
    visit_stack_for_call_site_builder(isolate, builder);
    // If --async-stack-traces are enabled and the "current microtask" is a
    // PromiseReactionJobTask, we try to enrich the stack trace with async
    // frames.
    if V8_FLAGS.async_stack_traces.to_bool() {
        capture_async_stack_trace(isolate, builder);
    }
    let stack_trace = CallSiteBuilder::build(builder);
    stack_trace
}

pub unsafe fn get_detailed_stack_trace_from_call_site_infos(
    isolate: *mut Isolate,
    mut raw_data_for_call_site_infos: DirectHandle<FixedArray>,
    limit: u32,
) -> DirectHandle<StackTraceInfo> {
    let expanded = CallSiteInfo::expand_deferred_frames(
        isolate,
        handle::<Tagged<FixedArray>, FixedArray>(raw_data_for_call_site_infos.deref(), isolate),
    );
    raw_data_for_call_site_infos = DirectHandle::<FixedArray>::from_handle(expanded);
    let call_site_infos_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        raw_data_for_call_site_infos.arrow().arrow().arrow() as *const FixedArrayBase,
    )) / CallSiteInfoFields::Count as u32;
    let mut frames = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        limit.min(call_site_infos_len),
        AllocationType::Young,
        AllocationHint::new(),
    );
    let mut index: u32 = 0;
    let mut i: u32 = 0;
    'outer: while i < call_site_infos_len && index < limit {
        'next: {
            let call_site_info = CallSiteInfo::construct_from_raw_data(isolate, raw_data_for_call_site_infos, i as i32);
            if CallSiteInfo::is_async(call_site_info.arrow().arrow().arrow()) {
                break 'outer;
            }
            let mut script = DirectHandle::<Script>::new();
            if !CallSiteInfo::get_script_with_isolate(isolate, call_site_info).to_handle(&raw mut script)
                || !Script::is_subject_to_debugging(script.arrow().arrow().arrow())
            {
                break 'next;
            }
            let stack_frame_info = Factory::new_stack_frame_info(
                Isolate::factory(isolate),
                DirectHandle::<Union<SharedFunctionInfo, Script>>::from_direct_handle_script(script),
                CallSiteInfo::get_source_position(call_site_info),
                CallSiteInfo::get_function_debug_name(call_site_info),
                is_constructor_heap_object(call_site_info.deref().base),
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                frames.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index,
                TaggedObject::from_tagged_impl(stack_frame_info.deref().base.base),
                DEFAULT_MODE,
            );
            index += 1;
        }
        i += 1;
    }
    frames = FixedArray::right_trim_or_empty_handle(isolate, frames, index);
    DirectHandle::from_handle(Factory::new_stack_trace_info(
        Isolate::factory(isolate),
        DirectHandle::<FixedArray>::from_handle(frames),
    ))
}

impl Isolate {
    pub unsafe fn capture_and_set_error_stack(
        this: *mut Self,
        error_object: DirectHandle<JSObject>,
        mode: FrameSkipMode,
        caller: Handle<Object>,
    ) -> MaybeDirectHandle<JSObject> {
        let mut call_site_infos_or_formatted_stack = Handle::<Union<Undefined, FixedArray>>::from_handle::<Undefined>(
            FactoryBase::<Factory>::undefined_value(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        // Capture the "simple stack trace" for the error.stack property,
        // which can be disabled by setting Error.stackTraceLimit to a non
        // number value or simply deleting the property. If the inspector
        // is active, and requests more stack frames than the JavaScript
        // program itself, we collect up to the maximum.
        let mut stack_trace_limit: i32 = 0;
        if Self::get_stack_trace_limit(this, this, &raw mut stack_trace_limit) {
            let mut limit = stack_trace_limit;
            if (*this).capture_stack_trace_for_uncaught_exceptions
                && ((*this).stack_trace_for_uncaught_exceptions_options
                    & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32
                    == 0
            {
                // Collect up to the maximum of what the JavaScript program and
                // the inspector want. There's a special case here where the API
                // can ask the stack traces to also include cross-origin frames,
                // in which case we collect a separate trace below. Note that
                // the inspector doesn't use this option, so we could as well
                // just deprecate this in the future.
                if limit < (*this).stack_trace_for_uncaught_exceptions_frame_limit {
                    limit = (*this).stack_trace_for_uncaught_exceptions_frame_limit;
                }
            }
            call_site_infos_or_formatted_stack = Handle::<Union<Undefined, FixedArray>>::from_handle::<FixedArray>(
                capture_simple_stack_trace(this, limit, mode, caller),
            );
        }
        let mut error_stack = DirectHandle::<Object>::from_handle_undefined_union(call_site_infos_or_formatted_stack);
        // Next is the inspector part: Depending on whether we got a "simple
        // stack trace" above and whether that's usable (meaning the API
        // didn't request to include cross-origin frames), we remember the
        // cap for the stack trace (either a positive limit indicating that
        // the Error.stackTraceLimit value was below what was requested via
        // the API, or a negative limit to indicate the opposite), or we
        // collect a "detailed stack trace" eagerly and stash that away.
        if (*this).capture_stack_trace_for_uncaught_exceptions {
            let stack_trace: DirectHandle<StackTraceInfo>;
            if is_undefined(call_site_infos_or_formatted_stack.deref_3().base)
                || ((*this).stack_trace_for_uncaught_exceptions_options
                    & StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS) as i32
                    != 0
            {
                stack_trace = Self::capture_detailed_stack_trace(
                    this,
                    (*this).stack_trace_for_uncaught_exceptions_frame_limit,
                    (*this).stack_trace_for_uncaught_exceptions_options,
                );
            } else {
                let raw_data_for_call_site_infos = cast::<
                    Handle<Union<Undefined, FixedArray>>,
                    Handle<FixedArray>,
                    FixedArray,
                    Union<Undefined, FixedArray>,
                >(call_site_infos_or_formatted_stack);
                stack_trace = get_detailed_stack_trace_from_call_site_infos(
                    this,
                    DirectHandle::<FixedArray>::from_handle(raw_data_for_call_site_infos),
                    (*this).stack_trace_for_uncaught_exceptions_frame_limit as u32,
                );
                // Compare in frames rather than raw slots to avoid overflowing for
                // large Error.stackTraceLimit values.
                let frame_count = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    raw_data_for_call_site_infos.arrow().arrow() as *const FixedArrayBase,
                )) / CallSiteInfoFields::Count as u32;
                if (stack_trace_limit as u32) < frame_count {
                    call_site_infos_or_formatted_stack = Handle::<Union<Undefined, FixedArray>>::from_handle::<
                        FixedArray,
                    >(FixedArray::right_trim_or_empty_handle(
                        this,
                        raw_data_for_call_site_infos,
                        (stack_trace_limit as u32).wrapping_mul(CallSiteInfoFields::Count as u32),
                    ));
                }
                // Notify the debugger.
                Self::on_stack_trace_captured(this, stack_trace);
            }
            error_stack = DirectHandle::<Object>::from_direct_handle_error_stack_data(Factory::new_error_stack_data(
                Self::factory(this),
                DirectHandle::<UnionStringFixedArray>::from_handle_undefined_union(call_site_infos_or_formatted_stack),
                stack_trace,
            ));
        }
        if Object::set_property_isolate(
            this,
            DirectHandle::<JSAny>::from_direct_handle_js_object(error_object),
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_stack_symbol::<Self>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            error_stack,
            StoreOrigin::MaybeKeyed,
            just::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(error_object)
    }

    pub unsafe fn get_detailed_stack_trace(
        this: *mut Self,
        maybe_error_object: DirectHandle<JSReceiver>,
    ) -> Handle<StackTraceInfo> {
        let lookup = ErrorUtils::get_error_stack_property(this, maybe_error_object);
        if !is_error_stack_data(lookup.error_stack.deref_object()) {
            return Handle::new();
        }
        handle::<Tagged<StackTraceInfo>, StackTraceInfo>(
            ErrorStackData::stack_trace(
                cast::<Handle<Object>, Handle<ErrorStackData>, ErrorStackData, Object>(lookup.error_stack)
                    .arrow()
                    .arrow(),
            ),
            this,
        )
    }

    pub unsafe fn get_simple_stack_trace(
        this: *mut Self,
        maybe_error_object: DirectHandle<JSReceiver>,
    ) -> Handle<FixedArray> {
        let lookup = ErrorUtils::get_error_stack_property(this, maybe_error_object);
        let mut raw_data: Handle<FixedArray> = if is_fixed_array(lookup.error_stack.deref_object()) {
            cast::<Handle<Object>, Handle<FixedArray>, FixedArray, Object>(lookup.error_stack)
        } else if is_error_stack_data(lookup.error_stack.deref_object()) {
            let error_stack_data =
                cast::<Handle<Object>, Handle<ErrorStackData>, ErrorStackData, Object>(lookup.error_stack);
            if !ErrorStackData::has_raw_data_for_call_site_infos(error_stack_data.arrow().arrow()) {
                return FactoryBase::<Factory>::empty_fixed_array(Self::factory(this) as *mut FactoryBase<Factory>);
            }
            handle::<Tagged<FixedArray>, FixedArray>(
                ErrorStackData::raw_data_for_call_site_infos(error_stack_data.arrow().arrow()),
                this,
            )
        } else {
            return FactoryBase::<Factory>::empty_fixed_array(Self::factory(this) as *mut FactoryBase<Factory>);
        };
        raw_data = CallSiteInfo::expand_deferred_frames(this, raw_data);
        let frame_count = (*SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            raw_data.arrow().arrow() as *const FixedArrayBase
        )) / CallSiteInfoFields::Count as u32) as i32;
        let call_site_infos = FactoryBase::<Factory>::new_fixed_array(
            Self::factory(this) as *mut FactoryBase<Factory>,
            frame_count as u32,
            AllocationType::Young,
            AllocationHint::new(),
        );
        for i in 0..frame_count {
            let call_site_info =
                CallSiteInfo::construct_from_raw_data(this, DirectHandle::<FixedArray>::from_handle(raw_data), i);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                call_site_infos.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                TaggedObject::from_tagged_impl(call_site_info.deref().base.base),
                DEFAULT_MODE,
            );
        }
        call_site_infos
    }

    pub unsafe fn get_abstract_pc(this: *mut Self, line: *mut i32, column: *mut i32) -> usize {
        rt::local!(it = JavaScriptStackFrameIterator::construct(this));
        if JavaScriptStackFrameIterator::done(it) {
            *line = -1;
            *column = -1;
            return NULL_ADDRESS;
        }
        let frame = JavaScriptStackFrameIterator::frame(it);
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(JavaScriptFrame::function(frame).arrow()),
            this,
        );
        SharedFunctionInfo::ensure_source_positions_available(this, shared);
        let position = CommonFrame::dyn_position(frame as *const CommonFrame);
        let maybe_script = TaggedObject::from_tagged_impl(
            SharedFunctionInfo::script(JSFunction::shared(JavaScriptFrame::function(frame).arrow()).arrow()).base,
        );
        if is_script(maybe_script) {
            let script = DirectHandle::<Script>::with_object(
                cast::<TaggedObject, Tagged<Script>, Script, Object>(maybe_script),
                this,
            );
            let mut info = ScriptPositionInfo::new();
            Script::get_position_info_script(script, position, &raw mut info, OffsetFlag::WithOffset);
            *line = info.line.wrapping_add(1);
            *column = info.column.wrapping_add(1);
        } else {
            *line = position;
            *column = -1;
        }
        if JavaScriptFrame::is_unoptimized(frame) {
            let iframe = frame as *mut UnoptimizedJSFrame;
            let bytecode_start =
                BytecodeArray::get_first_bytecode_address(UnoptimizedJSFrame::get_bytecode_array(iframe).arrow());
            return bytecode_start.wrapping_add(UnoptimizedJSFrame::get_bytecode_offset(iframe) as usize);
        }
        StackFrame::pc(frame as *const StackFrame)
    }

    pub unsafe fn get_abstract_pc_no_gc(
        this: *mut Self,
        line: *mut i32,
        column: *mut i32,
        no_gc: *mut DisallowGarbageCollection,
    ) -> usize {
        rt::local!(it = JavaScriptStackFrameIterator::construct(this));
        if JavaScriptStackFrameIterator::done(it) {
            *line = -1;
            *column = -1;
            return NULL_ADDRESS;
        }
        let frame = JavaScriptStackFrameIterator::frame(it);
        let position = CommonFrame::dyn_position(frame as *const CommonFrame);
        let maybe_script = TaggedObject::from_tagged_impl(
            SharedFunctionInfo::script(JSFunction::shared(JavaScriptFrame::function(frame).arrow()).arrow()).base,
        );
        let mut script = <Tagged<Script>>::new();
        if try_cast::<TaggedObject, Tagged<Script>, Script, Object, (), (), (), (), (), (), false>(
            maybe_script,
            &raw mut script,
        ) {
            let mut info = ScriptPositionInfo::new();
            Script::get_position_info(script.arrow(), position, &raw mut info, OffsetFlag::WithOffset);
            *line = info.line.wrapping_add(1);
            *column = info.column.wrapping_add(1);
        } else {
            *line = position;
            *column = -1;
        }
        if JavaScriptFrame::is_unoptimized(frame) {
            let iframe = frame as *mut UnoptimizedJSFrame;
            let bytecode_start =
                BytecodeArray::get_first_bytecode_address(UnoptimizedJSFrame::get_bytecode_array(iframe).arrow());
            return bytecode_start.wrapping_add(UnoptimizedJSFrame::get_bytecode_offset(iframe) as usize);
        }
        StackFrame::pc(frame as *const StackFrame)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameBuilder {
    pub isolate: *mut Isolate,
    pub frames: Handle<FixedArray>,
    pub index: u32,
    pub limit: u32,
}

impl StackFrameBuilder {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, limit: i32) -> Self {
        let mut this = Self { isolate, frames: rt::room!(Handle<FixedArray>), index: 0, limit: 0 };
        this.frames =
            FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(this.isolate) as *mut FactoryBase<Factory>);
        this.index = 0;
        this.limit = limit as u32;
        this
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Check if we have enough capacity left.
        if (*this).index >= (*this).limit {
            return false;
        }
        // Skip frames that aren't subject to debugging.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        let frame = FrameSummary::create_stack_frame_info(summary);
        (*this).frames = FixedArray::set_and_grow_handle(
            (*this).isolate,
            (*this).frames,
            {
                let v = (*this).index;
                (*this).index = v.wrapping_add(1);
                v
            },
            DirectHandle::<Object>::from_direct_handle_stack_frame_info(frame),
        );
        true
    }

    #[inline]
    pub unsafe fn build(this: *mut Self) -> Handle<FixedArray> {
        FixedArray::right_trim_or_empty_handle((*this).isolate, (*this).frames, (*this).index)
    }
}

rt::forward!(StackFrameBuilder as Visit: visit(this: *mut Self, summary: *mut FrameSummary) -> bool = Self::visit);

impl Isolate {
    pub unsafe fn capture_detailed_stack_trace(
        this: *mut Self,
        limit: i32,
        options: StackTraceOptions,
    ) -> DirectHandle<StackTraceInfo> {
        let mut builder = StackFrameBuilder::new(this, limit);
        visit_stack::<StackFrameBuilder>(this, &raw mut builder, options, AllowAllocation::new(true));
        let frames = StackFrameBuilder::build(&raw mut builder);
        let stack_trace =
            Factory::new_stack_trace_info(Self::factory(this), DirectHandle::<FixedArray>::from_handle(frames));
        Self::on_stack_trace_captured(this, DirectHandle::<StackTraceInfo>::from_handle(stack_trace));
        DirectHandle::from_handle(stack_trace)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptNameStackVisitor {
    pub isolate: *mut Isolate,
    pub name_or_url: Handle<crate::src::objects::string::String>,
}

#[cfg(not(feature = "libv8.so"))]
impl CurrentScriptNameStackVisitor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        Self { isolate, name_or_url: Handle::<crate::src::objects::string::String>::new() }
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object.
        let script = cast::<Handle<Object>, Handle<Script>, Script, Object>(FrameSummary::script(summary));
        let name_or_url_obj = Handle::<Object>::with_object_object(
            Script::get_name_or_source_url(script.arrow().arrow()),
            (*this).isolate,
        );
        if !is_string(name_or_url_obj.deref_object()) {
            return true;
        }
        let name_or_url = cast::<
            Handle<Object>,
            Handle<crate::src::objects::string::String>,
            crate::src::objects::string::String,
            Object,
        >(name_or_url_obj);
        if crate::src::objects::string::String::length(name_or_url.arrow().arrow()) == 0 {
            return true;
        }
        (*this).name_or_url = name_or_url;
        false
    }

    #[inline]
    pub unsafe fn current_script_name_or_source_url(self) -> DirectHandle<crate::src::objects::string::String> {
        DirectHandle::<crate::src::objects::string::String>::from_handle(self.name_or_url)
    }
}

rt::forward!(CurrentScriptNameStackVisitor as Visit: visit(this: *mut Self, summary: *mut FrameSummary) -> bool = Self::visit);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptIdStackVisitor {
    pub script_id: i32,
}

impl CurrentScriptIdStackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { script_id: Message::NO_SCRIPT_ID_INFO } }

    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object. A
        // valid script object should have a valid id.
        let script = cast::<Handle<Object>, Handle<Script>, Script, Object>(FrameSummary::script(summary));
        (*this).script_id = Script::id(script.arrow().arrow());
        false
    }

    #[inline]
    pub unsafe fn current_script_id(self) -> i32 { self.script_id }
}

rt::forward!(CurrentScriptIdStackVisitor as Visit: visit(this: *mut Self, summary: *mut FrameSummary) -> bool = Self::visit);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptIdsAndContextsStackVisitor {
    pub isolate: *mut Isolate,
    pub frame_data: span<ScriptIdAndContext>,
    pub cur_frame: usize,
}

impl CurrentScriptIdsAndContextsStackVisitor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, frame_data: span<ScriptIdAndContext>) -> Self {
        Self { isolate, frame_data, cur_frame: 0 }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object. A
        // valid script object should have a valid id.
        let script_handle = cast::<Handle<Object>, Handle<Script>, Script, Object>(FrameSummary::script(summary));
        let script_id = Self::get_root_script_id(this, script_handle.deref());
        let context = handle::<Tagged<NativeContext>, NativeContext>(
            contexts::Context::native_context(
                FrameSummary::native_context(summary).arrow().arrow().arrow() as *const contexts::Context
            ),
            (*this).isolate,
        );
        if context.base.is_null() || script_id <= 0 {
            return true;
        }
        (*(*this).frame_data.index((*this).cur_frame)).context =
            Utils::to_local::<NativeContext, Context>(context).as__2();
        (*(*this).frame_data.index((*this).cur_frame)).id = script_id;
        (*this).cur_frame = (*this).cur_frame.wrapping_add(1);
        (*this).cur_frame < (*this).frame_data.size()
    }

    #[inline]
    pub unsafe fn frame_count(this: *const Self) -> usize { (*this).cur_frame }

    #[inline]
    pub unsafe fn get_root_script_id(this: *mut Self, script: Tagged<Script>) -> i32 {
        let mut cur = script;
        while Script::has_eval_from_shared(cur.arrow()) {
            let maybe_sfi = TaggedObject::from_tagged_impl(Script::eval_from_shared(cur.arrow()).base.base);
            if !is_shared_function_info(maybe_sfi) {
                break;
            }
            let maybe_script = TaggedObject::from_tagged_impl(
                SharedFunctionInfo::script(
                    cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(maybe_sfi).arrow(),
                )
                .base,
            );
            if !is_script(maybe_script) {
                break;
            }
            let eval_from_script = cast::<TaggedObject, Tagged<Script>, Script, Object>(maybe_script);
            if !Script::is_user_java_script(eval_from_script.arrow()) {
                break;
            }
            cur = eval_from_script;
        }
        Script::id(cur.arrow())
    }
}

rt::forward!(CurrentScriptIdsAndContextsStackVisitor as Visit: visit(this: *mut Self, summary: *mut FrameSummary) -> bool = Self::visit);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptDataStackVisitor {
    pub isolate: *mut Isolate,
    pub frame_data: span<StackTraceScriptData>,
    pub cur_frame: usize,
}

impl CurrentScriptDataStackVisitor {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, frame_data: span<StackTraceScriptData>) -> Self {
        Self { isolate, frame_data, cur_frame: 0 }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if !FrameSummary::is_java_script(summary) {
            return true;
        }
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        let script_handle = cast::<Handle<Object>, Handle<Script>, Script, Object>(FrameSummary::script(summary));
        let script_id = Self::get_root_script_id(this, script_handle.deref());
        let context = DirectHandle::<NativeContext>::from_handle(handle::<Tagged<NativeContext>, NativeContext>(
            contexts::Context::native_context(
                FrameSummary::native_context(summary).arrow().arrow().arrow() as *const contexts::Context
            ),
            (*this).isolate,
        ));
        if context.is_null() || script_id <= 0 {
            return true;
        }
        (*(*this).frame_data.index((*this).cur_frame)).function = Utils::to_local::<JSFunction, Function>(
            JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary)),
        );
        (*(*this).frame_data.index((*this).cur_frame)).context = Utils::to_local_native_context(context).as__2();
        (*(*this).frame_data.index((*this).cur_frame)).id = script_id;
        (*this).cur_frame = (*this).cur_frame.wrapping_add(1);
        (*this).cur_frame < (*this).frame_data.size()
    }

    #[inline]
    pub unsafe fn frame_count(this: *const Self) -> usize { (*this).cur_frame }

    #[inline]
    pub unsafe fn get_root_script_id(this: *mut Self, script: Tagged<Script>) -> i32 {
        let mut cur = script;
        while Script::has_eval_from_shared(cur.arrow()) {
            let maybe_sfi = TaggedObject::from_tagged_impl(Script::eval_from_shared(cur.arrow()).base.base);
            if !is_shared_function_info(maybe_sfi) {
                break;
            }
            let maybe_script = TaggedObject::from_tagged_impl(
                SharedFunctionInfo::script(
                    cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(maybe_sfi).arrow(),
                )
                .base,
            );
            if !is_script(maybe_script) {
                break;
            }
            let eval_from_script = cast::<TaggedObject, Tagged<Script>, Script, Object>(maybe_script);
            if !Script::is_user_java_script(eval_from_script.arrow()) {
                break;
            }
            cur = eval_from_script;
        }
        Script::id(cur.arrow())
    }
}

rt::forward!(CurrentScriptDataStackVisitor as Visit: visit(this: *mut Self, summary: *mut FrameSummary) -> bool = Self::visit);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentScriptStackVisitor {
    pub current_script: MaybeHandle<Script>,
}

impl CurrentScriptStackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { current_script: MaybeHandle::<Script>::new() } }

    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        // Skip frames that aren't subject to debugging. Keep this in sync with
        // StackFrameBuilder::Visit so both visitors visit the same frames.
        if !FrameSummary::is_subject_to_debugging(summary) {
            return true;
        }
        // Frames that are subject to debugging always have a valid script object.
        (*this).current_script =
            MaybeHandle::<Script>::from_handle::<Script>(cast::<Handle<Object>, Handle<Script>, Script, Object>(
                FrameSummary::script(summary),
            ));
        false
    }

    #[inline]
    pub unsafe fn current_script(self) -> MaybeDirectHandle<Script> {
        MaybeDirectHandle::<Script>::from_maybe_handle(self.current_script)
    }
}

rt::forward!(CurrentScriptStackVisitor as Visit: visit(this: *mut Self, summary: *mut FrameSummary) -> bool = Self::visit);

impl Isolate {
    #[cfg(not(feature = "libv8.so"))]
    /// Walks the JS stack to find the first frame with a script name or
    /// source URL. The inspected frames are the same as for the detailed stack
    /// trace.
    pub unsafe fn current_script_name_or_source_url(
        this: *mut Self,
    ) -> DirectHandle<crate::src::objects::string::String> {
        let mut visitor = CurrentScriptNameStackVisitor::new(this);
        visit_stack::<CurrentScriptNameStackVisitor>(
            this,
            &raw mut visitor,
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        visitor.current_script_name_or_source_url()
    }

    /// Walks the JS stack to find the first frame with a valid script id. The
    /// inspected frames are the same as for the detailed stack trace.
    pub unsafe fn current_script_id(this: *mut Self) -> i32 {
        let mut visitor = CurrentScriptIdStackVisitor::new();
        visit_stack::<CurrentScriptIdStackVisitor>(
            this,
            &raw mut visitor,
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        visitor.current_script_id()
    }

    /// Walks the JS stack to find the first `frame_data.size()` frames and writes
    /// them into `frame_data` and returns the number of frames written.
    pub unsafe fn current_script_ids_and_contexts(this: *mut Self, frame_data: span<ScriptIdAndContext>) -> usize {
        if frame_data.size() == 0 {
            return 0;
        }
        let mut visitor = CurrentScriptIdsAndContextsStackVisitor::new(this, frame_data);
        visit_stack::<CurrentScriptIdsAndContextsStackVisitor>(
            this,
            &raw mut visitor,
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        CurrentScriptIdsAndContextsStackVisitor::frame_count(&raw const visitor)
    }

    /// Walks the JS stack to find the first `frame_data.size()` frames and writes
    /// them into `frame_data` and returns the number of frames written.
    pub unsafe fn current_script_data(this: *mut Self, frame_data: span<StackTraceScriptData>) -> usize {
        if frame_data.size() == 0 {
            return 0;
        }
        let mut visitor = CurrentScriptDataStackVisitor::new(this, frame_data);
        // current_script_data should only expose frames from the same origin.
        visit_stack::<CurrentScriptDataStackVisitor>(
            this,
            &raw mut visitor,
            StackTrace::DETAILED,
            AllowAllocation::new(false),
        );
        CurrentScriptDataStackVisitor::frame_count(&raw const visitor)
    }

    pub unsafe fn current_referrer_script(this: *mut Self) -> MaybeDirectHandle<Script> {
        let mut visitor = CurrentScriptStackVisitor::new();
        visit_stack::<CurrentScriptStackVisitor>(
            this,
            &raw mut visitor,
            StackTrace::DETAILED,
            AllowAllocation::new(true),
        );
        let mut script = DirectHandle::<Script>::new();
        if !visitor.current_script().to_handle(&raw mut script) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Tagged<Script>, Script>(
            Script::get_eval_origin(script.arrow().arrow().arrow()),
            this,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_stack_trace_limit(this: *mut Self, isolate: *mut Self, result: *mut i32) -> bool {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_bool() {
            return false;
        }
        let error = DirectHandle::<JSObject>::from_handle_js_function(Self::error_function(isolate));
        let key = DirectHandle::<crate::src::objects::string::String>::from_handle_internalized_string(
            FactoryBase::<Factory>::stack_trace_limit_string::<Self>(
                Self::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        let stack_trace_limit = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(error),
            DirectHandle::<Name>::from_direct_handle(key),
            AllowAllocation::new(true),
        ));
        if !is_number(stack_trace_limit.deref_object()) {
            return false;
        }
        // Ensure that limit is not negative.
        *result = fast_d2_i_checked(Object::number_value(cast::<
            TaggedObject,
            TaggedUnion<Number, TaggedObject>,
            Number,
            Object,
        >(stack_trace_limit.deref_object())))
        .max(0);
        if *result != V8_FLAGS.stack_trace_limit.to_i32() {
            Self::count_usage(isolate, UseCounterFeature::ErrorStackTraceLimit);
        }
        true
    }

    pub unsafe fn print_stack(
        this: *mut Self,
        out: *mut IOFILE,
        mode: PrintStackMode,
        allow_allocation: AllowAllocation,
    ) {
        if (*this).stack_trace_nesting_level == 0 {
            (*this).stack_trace_nesting_level = (*this).stack_trace_nesting_level.wrapping_add(1);
            StringStream::clear_mentioned_object_cache(this);
            rt::scoped!(HeapStringAllocator, allocator = HeapStringAllocator::new());
            let mut accumulator =
                StringStream::new(&raw mut allocator as *mut StringAllocator, ObjectPrintMode::PrintObjectVerbose);
            (*this).incomplete_message = &raw mut accumulator;
            Self::print_stack_string_stream(this, &raw mut accumulator, mode, allow_allocation);
            StringStream::output_to_file(&raw mut accumulator, out);
            Self::initialize_logging_and_counters(this);
            StringStream::log(&raw mut accumulator, this);
            (*this).incomplete_message = std::ptr::null_mut::<StringStream>();
            (*this).stack_trace_nesting_level = 0;
        } else if (*this).stack_trace_nesting_level == 1 {
            (*this).stack_trace_nesting_level = (*this).stack_trace_nesting_level.wrapping_add(1);
            OS::print_error(c"\n\nAttempt to print stack while printing stack (double fault)\n".as_ptr(), rt::va!());
            OS::print_error(c"If you are lucky you may find a partial stack dump on stdout.\n\n".as_ptr(), rt::va!());
            StringStream::output_to_file((*this).incomplete_message, out);
        }
    }
}

pub unsafe fn print_frames(
    isolate: *mut Isolate,
    accumulator: *mut StringStream,
    mode: StackFramePrintMode,
    allow_allocation: AllowAllocation,
) {
    rt::local!(it = StackFrameIterator::construct(isolate));
    let mut i: i32 = 0;
    while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
        StackFrame::dyn_print(StackFrameIterator::frame(it), accumulator, mode, i, allow_allocation);
        i = i.wrapping_add(1);
        StackFrameIterator::advance(it);
    }
}

impl Isolate {
    pub unsafe fn print_stack_string_stream(
        this: *mut Self,
        accumulator: *mut StringStream,
        mode: PrintStackMode,
        allow_allocation: AllowAllocation,
    ) {
        let _scope = rt::scoped(HandleScope::new(this));
        // Avoid printing anything if there are no frames.
        if Self::c_entry_fp(Self::thread_local_top_mut(this)) == NULL_ADDRESS
            && IsolateData::fast_c_call_caller_fp(Self::isolate_data_mut(this)) == NULL_ADDRESS
        {
            return;
        }
        StringStream::add(
            accumulator,
            string_view::of(c"\n==== JS stack trace =========================================\n\n"),
        );
        print_frames(this, accumulator, StackFramePrintMode::OVERVIEW, allow_allocation);
        if matches!(mode, PrintStackMode::PrintStackVerbose) {
            StringStream::add(
                accumulator,
                string_view::of(c"\n==== Details ================================================\n\n"),
            );
            print_frames(this, accumulator, StackFramePrintMode::DETAILS, allow_allocation);
            StringStream::print_mentioned_object_cache(accumulator, this);
        }
        StringStream::add(accumulator, string_view::of(c"=====================\n\n"));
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
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).prev_script_name);
        stringstream::destroy(&raw mut (*this).out);
    }
}

pub static UNKNOWN_NAME: rt::Const<*const i8> = rt::Const::new(c"<none>".as_ptr());

pub static REPEAT_MARKER: rt::Const<*const i8> = rt::Const::new(c"=".as_ptr());

pub static END_MARKER: rt::Const<*const i8> = rt::Const::new(c"$".as_ptr());

impl MinimalStackPrinter {
    #[inline]
    pub unsafe fn construct(this: *mut Self, max_length: usize) {
        stringstream::construct(&raw mut (*this).out);
        (*this).max_length = max_length;
        (*this).prev_script_name = string::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit(this: *mut Self, summary: *mut FrameSummary) -> bool {
        if FrameSummary::is_java_script(summary) {
            let js_summary = FrameSummary::as_java_script(summary);
            let name = SharedFunctionInfo::name(
                JSFunction::shared(JavaScriptFrameSummary::function(js_summary).arrow().arrow()).arrow(),
            );
            if crate::src::objects::string::String::length(name.arrow()) == 0 {
                print_str(
                    (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    *UNKNOWN_NAME.p(),
                );
            } else {
                Self::append(this, name);
            }
            let script = JavaScriptFrameSummary::script(js_summary);
            Self::print_script(this, script);
            let mut s = <Tagged<Script>>::new();
            if JavaScriptFrameSummary::are_source_positions_available(js_summary)
                && try_cast::<TaggedObject, Tagged<Script>, Script, Object, (), (), (), (), (), (), false>(
                    script.deref_object(),
                    &raw mut s,
                )
            {
                let pos = JavaScriptFrameSummary::source_position(js_summary);
                let line = Script::get_line_number(s.arrow(), pos).wrapping_add(1);
                let column = Script::get_column_number(s.arrow(), pos).wrapping_add(1);
                ostream::shl_i32(
                    print_str(
                        ostream::shl_i32(
                            print_str(
                                (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16))
                                    as *mut ostream,
                                c":".as_ptr(),
                            ),
                            line,
                        ),
                        c":".as_ptr(),
                    ),
                    column,
                );
            }
            print_str(
                (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n".as_ptr(),
            );
        } else if FrameSummary::is_wasm(summary) {
            let wasm_summary = FrameSummary::as_wasm(summary);
            Self::print_wasm_frame(
                this,
                WasmFrameSummary::function_index(wasm_summary) as i32,
                Handle::<Object>::from_handle::<Script>(WasmFrameSummary::script(wasm_summary)),
                WasmFrameSummary::source_position(wasm_summary),
            );
        } else if FrameSummary::is_wasm_inlined(summary) {
            let wasm_inlined_summary = FrameSummary::as_wasm_inlined(summary);
            Self::print_wasm_frame(
                this,
                WasmInlinedFrameSummary::function_index(wasm_inlined_summary) as i32,
                Handle::<Object>::from_handle::<Script>(WasmInlinedFrameSummary::script(wasm_inlined_summary)),
                WasmInlinedFrameSummary::source_position(wasm_inlined_summary),
            );
        }
        // Stop iterating when we emitted too many characters.
        Self::has_more_space(this)
    }

    #[inline]
    pub unsafe fn print_wasm_frame(this: *mut Self, function_index: i32, script: Handle<Object>, source_position: i32) {
        print_str(
            ostream::shl_i32(
                print_str(
                    (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"wasm[".as_ptr(),
                ),
                function_index,
            ),
            c"]".as_ptr(),
        );
        Self::print_script(this, script);
        ostream::shl_i32(
            print_str(
                (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c":".as_ptr(),
            ),
            source_position,
        );
        print_str(
            (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"\n".as_ptr(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn print_script(this: *mut Self, script: Handle<Object>) {
        if is_script(script.deref_object()) {
            let name_or_url = Script::get_name_or_source_url(
                cast::<Handle<Object>, Handle<Script>, Script, Object>(script).arrow().arrow(),
            );
            if is_string(name_or_url) {
                rt::object!(
                    string,
                    current_name = crate::src::objects::string::String::to_std_string(
                        cast::<
                            TaggedObject,
                            Tagged<crate::src::objects::string::String>,
                            crate::src::objects::string::String,
                            Object,
                        >(name_or_url)
                        .arrow()
                    )
                );
                if eq(current_name, &raw const (*this).prev_script_name) {
                    print_str(
                        print_str(
                            (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" in ".as_ptr(),
                        ),
                        *REPEAT_MARKER.p(),
                    );
                } else {
                    print_str(
                        (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c" in ".as_ptr(),
                    );
                    print_string(
                        (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        current_name,
                    );
                    string::assign_move(&raw mut (*this).prev_script_name, current_name);
                }
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn append(this: *mut Self, value: Tagged<crate::src::objects::string::String>) {
        {
            rt::temp!(t, string);
            print_string((&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                crate::src::objects::string::String::to_std_string(t.p(), value.arrow());
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn build(ret: *mut string, this: *mut Self) {
        print_str(
            print_str(
                (&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *END_MARKER.p(),
            ),
            c"\n".as_ptr(),
        );
        stringstream::str(ret, &raw const (*this).out);
    }

    #[inline]
    pub unsafe fn has_more_space(this: *mut Self) -> bool {
        let current =
            ostream::tellp((&raw mut (*this).out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream)
                .to_i64() as usize;
        current < (*this).max_length
    }
}

impl rt::Destroy for MinimalStackPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut MinimalStackPrinter) { MinimalStackPrinter::destroy(this) }
}

rt::forward!(MinimalStackPrinter as Visit: visit(this: *mut Self, summary: *mut FrameSummary) -> bool = Self::visit);

impl Isolate {
    pub unsafe fn build_minimal_stack(ret: *mut string, this: *mut Self, max_length: usize) {
        let _scope = rt::scoped(HandleScope::new(this));
        rt::object!(printer = MinimalStackPrinter::construct(max_length));
        visit_stack::<MinimalStackPrinter>(this, printer, STACK_TRACE_OPTIONS, AllowAllocation::new(false));
        MinimalStackPrinter::build(ret, printer);
    }
}

pub const STACK_TRACE_OPTIONS: StackTraceOptions =
    StackTrace::DETAILED | StackTrace::EXPOSE_FRAMES_ACROSS_SECURITY_ORIGINS;

impl Isolate {
    /// Prints minimal stack trace without allocating on the V8 heap (native
    /// allocations are allowed). Used for printing the JS stack on OOM errors.
    pub unsafe fn print_minimal_stack(this: *mut Self, out: *mut IOFILE) {
        rt::object!(string, stack = Self::build_minimal_stack(this, usize::MAX));
        fputs(string::c_str(stack), out);
    }

    /// Reports the minimal stack trace as a crash key. Used for OOM errors.
    pub unsafe fn report_stack_as_crash_key(this: *mut Self) {
        if !Self::has_crash_key_string_callbacks(this) {
            return;
        }
        let maximum_stack_length_bytes: usize = 1024;
        rt::object!(string, stack = Self::build_minimal_stack(this, maximum_stack_length_bytes));
        Self::add_crash_key_string(
            this,
            c"v8-oom-stack".as_ptr(),
            CrashKeySize::Size1024,
            string::to_string_view(stack),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_failed_access_check_callback(this: *mut Self, callback: Option<unsafe fn(usize, u32, usize)>) {
        (*Self::thread_local_top_mut(this)).failed_access_check_callback = callback;
    }

    pub unsafe fn report_failed_access_check(
        this: *mut Self,
        receiver: DirectHandle<JSObject>,
    ) -> MaybeDirectHandle<Object> {
        if (*Self::thread_local_top_mut(this)).failed_access_check_callback.is_none() {
            let isolate = this;
            Self::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(isolate), MessageTemplate::NoAccess).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Get the data object from access check info.
        let _scope = rt::scoped(HandleScope::new(this));
        let access_check_info = AccessCheckInfo::get(this, receiver);
        if access_check_info.base.is_null() {
            let isolate = this;
            Self::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(isolate), MessageTemplate::NoAccess).deref().base.base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let data = direct_handle_tagged::<TaggedObject, Object>(AccessCheckInfo::data(access_check_info.arrow()), this);
        {
            // Leaving JavaScript.
            let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(this));
            rt::known((*Self::thread_local_top_mut(this)).failed_access_check_callback)(
                rt::same_bytes(Utils::to_local_js_object(receiver)),
                AccessType::ACCESS_HAS as u32,
                rt::same_bytes(Utils::to_local_object(data)),
            );
        }
        let isolate = this;
        if Self::has_exception(isolate) {
            return MaybeDirectHandle::<Object>::new();
        }
        // Throw exception even the callback forgot to do so.
        let isolate_2 = this;
        Self::throw(
            isolate_2,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Self::factory(isolate_2), MessageTemplate::NoAccess).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }

    /// Returns if the given context may access the given global object. If
    /// the result is false, the exception is guaranteed to be
    /// set.
    pub unsafe fn may_access(
        this: *mut Self,
        accessing_context: DirectHandle<NativeContext>,
        receiver: DirectHandle<JSObject>,
    ) -> bool {
        // Check for compatibility between the security tokens in the
        // current lexical context and the accessed object.

        // During bootstrapping, callback functions are not enabled yet.
        if Bootstrapper::is_active(Self::bootstrapper(this)) {
            return true;
        }
        if is_js_global_proxy_heap_object(receiver.deref().base) {
            let mut receiver_context = JSReceiver::get_creation_context(
                cast::<Tagged<JSObject>, Tagged<JSGlobalProxy>, JSGlobalProxy, JSObject>(receiver.deref()).arrow()
                    as *const JSReceiver,
            );
            if !receiver_context.to_bool() {
                return false;
            }
            if NativeContext::has_same_security_token_as(
                (*optional::<Tagged<NativeContext>>::deref_mut(&raw mut receiver_context)).arrow(),
                accessing_context.deref(),
            ) {
                return true;
            }
        }
        let _scope = rt::scoped(HandleScope::new(this));
        let access_check_info = AccessCheckInfo::get(this, receiver);
        if access_check_info.base.is_null() {
            return false;
        }
        let fun_obj = AccessCheckInfo::callback(access_check_info.arrow()).base;
        let callback = to_c_data_api_access_check_callback_tag(this, fun_obj);
        let data = direct_handle_tagged::<TaggedObject, Object>(AccessCheckInfo::data(access_check_info.arrow()), this);
        {
            // Leaving JavaScript.
            let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(this));
            rt::known(callback)(
                rt::same_bytes(Utils::to_local_native_context(accessing_context)),
                rt::same_bytes(Utils::to_local_js_object(receiver)),
                rt::same_bytes(Utils::to_local_object(data)),
            )
        }
    }

    /// Out of resource exception helpers.
    pub unsafe fn stack_overflow(this: *mut Self) -> TaggedObject {
        if V8_FLAGS.correctness_fuzzer_suppressions.to_bool() {
            fatal_no_security_impact(c"Aborting on stack overflow".as_ptr(), rt::va!());
        }
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(this));
        let _scope = rt::scoped(HandleScope::new(this));
        let fun = DirectHandle::<JSFunction>::from_handle(Self::range_error_function(this));
        let msg = DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Self::factory(this) as *mut FactoryBase<Factory>,
            MessageFormatter::template_string(MessageTemplate::StackOverflow),
            AllocationType::Young,
        ));
        let options = DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Self::factory(this) as *mut FactoryBase<Factory>,
        ));
        let no_caller = DirectHandle::<Object>::new();
        let mut exception = DirectHandle::<JSObject>::new();
        let isolate = this;
        if !ErrorUtils::construct_with_mode(
            this,
            fun,
            DirectHandle::<Object>::from_direct_handle_js_function(fun),
            msg,
            options,
            FrameSkipMode::SKIP_NONE,
            no_caller,
            StackTraceCollection::Enabled,
        )
        .to_direct_handle(&raw mut exception)
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        JSObject::add_property(
            this,
            exception,
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::wasm_uncatchable_symbol::<Self>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<Object>::from_handle_true(FactoryBase::<Factory>::true_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
            NONE,
        );
        Self::throw(
            this,
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            std::ptr::null_mut::<MessageLocation>(),
            true,
        );
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(Self::heap_mut(this)).exception().base.base.base)
    }

    pub unsafe fn throw_at(
        this: *mut Self,
        exception: DirectHandle<JSObject>,
        location: *mut MessageLocation,
    ) -> TaggedObject {
        let key_start_pos =
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_start_pos_symbol::<Self>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        Object::set_property_isolate(
            this,
            DirectHandle::<JSAny>::from_direct_handle_js_object(exception),
            key_start_pos,
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(MessageLocation::start_pos(location)),
                this,
            )),
            StoreOrigin::MaybeKeyed,
            just::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .check();
        let key_end_pos = DirectHandle::<Name>::from_handle_symbol(
            FactoryBase::<Factory>::error_end_pos_symbol::<Self>(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        Object::set_property_isolate(
            this,
            DirectHandle::<JSAny>::from_direct_handle_js_object(exception),
            key_end_pos,
            DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                Smi::from_int(MessageLocation::end_pos(location)),
                this,
            )),
            StoreOrigin::MaybeKeyed,
            just::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .check();
        let key_script = DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_script_symbol::<Self>(
            Self::factory(this) as *mut FactoryBase<Factory>,
        ));
        Object::set_property_isolate(
            this,
            DirectHandle::<JSAny>::from_direct_handle_js_object(exception),
            key_script,
            DirectHandle::<Object>::from_handle_script(MessageLocation::script(location)),
            StoreOrigin::MaybeKeyed,
            just::<ShouldThrow>(ShouldThrow::ThrowOnError),
        )
        .check();
        Self::throw(this, TaggedObject::from_tagged_impl(exception.deref().base.base), location, false)
    }

    pub unsafe fn terminate_execution(this: *mut Self) -> TaggedObject {
        Self::throw(
            this,
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(this).termination_exception().base.base.base),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }

    pub unsafe fn cancel_terminate_execution(this: *mut Self) {
        if !Self::is_execution_terminating(this) {
            return;
        }
        Self::clear_internal_exception(this);
        if !Self::try_catch_handler(this).is_null() {
            TryCatch::reset_internal(Self::try_catch_handler(this));
        }
    }

    pub unsafe fn check_termination_after_callback(this: *mut Self) -> bool {
        if Self::has_exception(this) {
            return true;
        }
        if Debug::is_restart_frame_scheduled(Self::debug(this)) {
            Self::terminate_execution(this);
            return true;
        }
        false
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn request_interrupt(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let _access = rt::scoped(ExecutionAccess::new(this));
        QueueFn::push_move::<32>(
            &raw mut (*this).api_interrupts_queue,
            &mut pair::<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>::with_u1(
                callback, data,
            ),
        );
        StackGuard::request_api_interrupt(Self::stack_guard(this));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn invoke_api_interrupt_callbacks(this: *mut Self) {
        let _scope = rt::scoped(ApiInterruptScope::new(this));
        // Note: callback below should be called outside of execution access lock.
        loop {
            let mut entry =
                pair::<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>::new_fn_2();
            {
                let _access = rt::scoped(ExecutionAccess::new(this));
                if QueueFn::empty(&raw const (*this).api_interrupts_queue) {
                    return;
                }
                pair::<Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)>, *mut rt::c_void>::assign(
                    &raw mut entry,
                    QueueFn::front::<32>(&raw mut (*this).api_interrupts_queue),
                );
                QueueFn::pop_2::<32>(&raw mut (*this).api_interrupts_queue);
            }
            let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(this));
            let _handle_scope = rt::scoped(HandleScope::new(this));
            // API interrupt callbacks are forbidden from executing JavaScript on the
            // interrupted Isolate (see v8::Isolate::request_interrupt contract in
            // v8-isolate.h: "Registered |callback| must not reenter interrupted
            // Isolate.").

            rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(this));
            rt::known(entry.first)(this as *mut v8_isolate::Isolate, entry.second);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiInterruptScope {
    pub isolate: *mut Isolate,
}

impl ApiInterruptScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate };
        (*this.isolate).api_interrupt_depth = (*this.isolate).api_interrupt_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).isolate).api_interrupt_depth = (*(*this).isolate).api_interrupt_depth.wrapping_sub(1);
    }
}

impl rt::Destroy for ApiInterruptScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ApiInterruptScope) { ApiInterruptScope::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl Isolate {
    pub unsafe fn request_invalidate_no_profiling_protector(this: *mut Self) {
        // This request might be triggered from arbitrary thread but protector
        // invalidation must happen on the main thread, so use Api interrupt
        // to achieve that.
        Self::request_interrupt(
            this,
            Some(|isolate: *mut v8_isolate::Isolate, _: *mut rt::c_void| {
                let i_isolate = isolate as *mut Self;
                if Protectors::is_no_profiling_intact(i_isolate) {
                    Protectors::invalidate_no_profiling(i_isolate);
                }
            }),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn report_bootstrapping_exception(exception: DirectHandle<Object>, location: *mut MessageLocation) {
    OS::print_error(c"Exception thrown during bootstrapping\n".as_ptr(), rt::va!());
    if location.is_null() || MessageLocation::script(location).base.is_null() {
        return;
    }
    // We are bootstrapping and caught an error where the location is set
    // and we have a script for the location.
    // In this case we could have an extension (or an internal error
    // somewhere) and we print out the line number at which the error occurred
    // to the console for easier debugging.
    let line_number = Script::get_line_number(
        MessageLocation::script(location).arrow().arrow(),
        MessageLocation::start_pos(location),
    )
    .wrapping_add(1);
    if is_string(exception.deref_object()) && is_string(Script::name(MessageLocation::script(location).arrow().arrow()))
    {
        OS::print_error(
            c"Extension or internal compilation error: %s in %s at line %d.\n".as_ptr(),
            rt::va!(
                rt::scoped(crate::src::objects::string::String::to_c_string(
                    cast::<
                        TaggedObject,
                        Tagged<crate::src::objects::string::String>,
                        crate::src::objects::string::String,
                        Object,
                    >(exception.deref_object())
                    .arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                rt::scoped(crate::src::objects::string::String::to_c_string(
                    cast::<
                        TaggedObject,
                        Tagged<crate::src::objects::string::String>,
                        crate::src::objects::string::String,
                        Object,
                    >(Script::name(MessageLocation::script(location).arrow().arrow()))
                    .arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                line_number
            ),
        );
    } else if is_string(Script::name(MessageLocation::script(location).arrow().arrow())) {
        OS::print_error(
            c"Extension or internal compilation error in %s at line %d.\n".as_ptr(),
            rt::va!(
                rt::scoped(crate::src::objects::string::String::to_c_string(
                    cast::<
                        TaggedObject,
                        Tagged<crate::src::objects::string::String>,
                        crate::src::objects::string::String,
                        Object,
                    >(Script::name(MessageLocation::script(location).arrow().arrow()))
                    .arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get(),
                line_number
            ),
        );
    } else if is_string(exception.deref_object()) {
        OS::print_error(
            c"Extension or internal compilation error: %s.\n".as_ptr(),
            rt::va!(
                rt::scoped(crate::src::objects::string::String::to_c_string(
                    cast::<
                        TaggedObject,
                        Tagged<crate::src::objects::string::String>,
                        crate::src::objects::string::String,
                        Object,
                    >(exception.deref_object())
                    .arrow(),
                    std::ptr::null_mut::<usize>()
                ))
                .0
                .get()
            ),
        );
    } else {
        OS::print_error(c"Extension or internal compilation error.\n".as_ptr(), rt::va!());
    }
}

impl Isolate {
    pub unsafe fn create_message_or_abort(
        this: *mut Self,
        exception: DirectHandle<Object>,
        location: *mut MessageLocation,
    ) -> DirectHandle<JSMessageObject> {
        let message_obj = DirectHandle::<JSMessageObject>::from_handle(Self::create_message(this, exception, location));
        // If the abort-on-uncaught-exception flag is specified, and if the
        // embedder didn't specify a custom uncaught exception callback,
        // or if the custom callback determined that V8 should abort, then
        // abort.
        // Cache the flag on a static so that we can modify the value looked up below
        // in the presence of read-only flags.
        if ABORT_ON_UNCAUGHT_EXCEPTION_GUARD.begin() {
            *ABORT_ON_UNCAUGHT_EXCEPTION.p() = V8_FLAGS.abort_on_uncaught_exception.to_bool();
            ABORT_ON_UNCAUGHT_EXCEPTION_GUARD.end();
        }
        if *ABORT_ON_UNCAUGHT_EXCEPTION.p() {
            let prediction = Self::predict_exception_catcher(this);
            if matches!(prediction, CatchType::NOT_CAUGHT | CatchType::CAUGHT_BY_EXTERNAL)
                && ((*this).abort_on_uncaught_exception_callback.is_none()
                    || rt::known((*this).abort_on_uncaught_exception_callback)(this as *mut v8_isolate::Isolate))
            {
                // Prevent endless recursion.
                *ABORT_ON_UNCAUGHT_EXCEPTION.p() = false;
                // This flag is intended for use by JavaScript developers, so
                // print a user-friendly stack trace (not an internal one).
                print_f_io_file(
                    *stderr.p(),
                    c"%s\n\nFROM\n".as_ptr(),
                    rt::va!(
                        rt::scoped(MessageHandler::get_localized_message(
                            this,
                            DirectHandle::<Object>::from_direct_handle_js_message_object(message_obj)
                        ))
                        .0
                        .get()
                    ),
                );
                rt::object!(stack_trace_stream = ostringstream::construct());
                Self::print_current_stack_trace(this, stack_trace_stream as *mut ostream, None);
                {
                    rt::temp!(t, string);
                    print_f_io_file(
                        *stderr.p(),
                        c"%s".as_ptr(),
                        rt::va!(string::c_str({
                            ostringstream::str(t.p(), stack_trace_stream);
                            t.live()
                        })),
                    );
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
        this: *mut Self,
        raw_exception: TaggedObject,
        mut location: *mut MessageLocation,
        is_stack_overflow: bool,
    ) -> TaggedObject {
        if Self::has_exception(this) {
            // A termination exception may have been thrown while preparing
            // {raw_exception}, e.g. by the near heap limit callback
            // (crbug.com/409487530).
            // In this case ignore the current error and propagate the termination
            // exception instead. Any other kind of exception is unexpected.
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_heap(Self::heap_mut(this)).exception().base.base.base,
            );
        }
        check!(Self::is_on_central_stack(this), c"IsOnCentralStack()");
        let _scope = rt::scoped(HandleScope::new(this));
        let exception = DirectHandle::<Object>::with_object_object(raw_exception, this);
        if V8_FLAGS.print_all_exceptions.to_bool() {
            print_f(c"=========================================================\n".as_ptr(), rt::va!());
            print_f(c"Exception thrown:\n".as_ptr(), rt::va!());
            if !location.is_null() {
                let script = DirectHandle::<Script>::from_handle(MessageLocation::script(location));
                let name = DirectHandle::<Object>::with_object_object(
                    Script::get_name_or_source_url(script.arrow().arrow().arrow()),
                    this,
                );
                print_f(c"at ".as_ptr(), rt::va!());
                if is_string(name.deref_object())
                    && crate::src::objects::string::String::length(
                        cast::<
                            TaggedObject,
                            Tagged<crate::src::objects::string::String>,
                            crate::src::objects::string::String,
                            Object,
                        >(name.deref_object())
                        .arrow(),
                    ) > 0
                {
                    crate::src::objects::string::String::print_on(
                        cast::<
                            TaggedObject,
                            Tagged<crate::src::objects::string::String>,
                            crate::src::objects::string::String,
                            Object,
                        >(name.deref_object())
                        .arrow(),
                        *stdout.p(),
                    );
                } else {
                    print_f(c"<anonymous>".as_ptr(), rt::va!());
                }
                print_f(
                    c", line %d\n".as_ptr(),
                    rt::va!(
                        Script::get_line_number(script.arrow().arrow().arrow(), MessageLocation::start_pos(location))
                            .wrapping_add(1)
                    ),
                );
            }
            print(exception.deref_object());
            print_f(c"Stack Trace:\n".as_ptr(), rt::va!());
            Self::print_stack(this, *stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
            print_f(c"=========================================================\n".as_ptr(), rt::va!());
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
        let requires_message = Self::is_catchable_by_javascript(this, exception.deref_object())
            && (Self::try_catch_handler(this).is_null()
                || TryCatch::is_verbose(Self::try_catch_handler(this))
                || TryCatch::capture_message(Self::try_catch_handler(this)));
        let rethrowing_message = (*Self::thread_local_top_mut(this)).rethrowing_message != 0;
        (*Self::thread_local_top_mut(this)).rethrowing_message = false as u8;
        // Notify debugger of exception.
        if Self::is_catchable_by_javascript(this, exception.deref_object()) {
            let message = DirectHandle::<Object>::with_object_object(Self::pending_message(this), this);
            let mut maybe_exception = Debug::on_throw(Self::debug(this), exception, is_stack_overflow);
            if maybe_exception.base.base.base.base.base.has_value() {
                return *optional::<TaggedObject>::deref_mut(&raw mut maybe_exception);
            }
            // Restore the message in case it was clobbered by debugger.
            Self::set_pending_message(this, message.deref_object());
        }
        // Generate the message if required.
        if requires_message && !rethrowing_message {
            rt::local!(computed_location = MessageLocation::construct());
            // If no location was specified we try to use a computed one instead.
            if location.is_null() && Self::compute_location(this, computed_location) {
                location = computed_location;
            }
            if Bootstrapper::is_active(Self::bootstrapper(this)) {
                // It's not safe to try to make message objects or collect stack traces
                // while the bootstrapper is active since the infrastructure may not have
                // been properly initialized.
                report_bootstrapping_exception(exception, location);
            } else {
                let message_obj = DirectHandle::<Object>::from_direct_handle_js_message_object(
                    Self::create_message_or_abort(this, exception, location),
                );
                Self::set_pending_message(this, message_obj.deref_object());
            }
        }
        // Set the exception being thrown.
        Self::set_exception(this, exception.deref_object());
        Self::propagate_exception_to_external_try_catch(
            this,
            Self::top_exception_handler_type(this, exception.deref_object()),
        );
        if V8_FLAGS.experimental_report_exceptions_from_callbacks.to_bool()
            && (*this).exception_propagation_callback.is_some()
            && !rethrowing_message
            && !(*this).preprocessing_exception
        {
            // Don't preprocess exceptions that might happen inside
            // |exception_propagation_callback|.
            (*this).preprocessing_exception = true;
            Self::notify_exception_propagation_callback(this);
            (*this).preprocessing_exception = false;
        }
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(Self::heap_mut(this)).exception().base.base.base)
    }

    /// Re-throw an exception.  This involves no error reporting since error
    /// reporting was handled when the exception was thrown originally.
    /// The first overload doesn't set the corresponding pending message, which
    /// has to be set separately or be guaranteed to not have changed.
    pub unsafe fn re_throw(this: *mut Self, exception: TaggedObject) -> TaggedObject {
        // Set the exception being re-thrown.
        Self::set_exception(this, exception);
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(Self::heap_mut(this)).exception().base.base.base)
    }

    pub unsafe fn re_throw_with_message(
        this: *mut Self,
        exception: TaggedObject,
        message: TaggedObject,
    ) -> TaggedObject {
        Self::set_pending_message(this, message);
        Self::re_throw(this, exception)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Find the correct handler for the current exception. This also
    /// clears and returns the current exception.
    /// namespace internal
    pub unsafe fn unwind_and_find_handler(this: *mut Self) -> TaggedObject {
        // TODO(v8:12676): Fix gcmole failures in this function.
        // The topmost_script_having_context value becomes outdated after frames
        // unwinding.
        Self::clear_topmost_script_having_context(this);
        let exception = Self::exception(this);
        let found_handler = move |iter: *mut StackFrameIterator,
                                  context: Tagged<contexts::Context>,
                                  instruction_start: usize,
                                  handler_offset: isize,
                                  constant_pool_address: usize,
                                  handler_sp: usize,
                                  handler_fp: usize,
                                  num_frames_above_handler: i32|
              -> TaggedObject {
            // Store information to be consumed by the c_entry.
            (*Self::thread_local_top_mut(this)).pending_handler_context = context;
            (*Self::thread_local_top_mut(this)).pending_handler_entrypoint =
                instruction_start.wrapping_add(handler_offset as usize);
            (*Self::thread_local_top_mut(this)).pending_handler_constant_pool = constant_pool_address;
            (*Self::thread_local_top_mut(this)).pending_handler_fp = handler_fp;
            (*Self::thread_local_top_mut(this)).pending_handler_sp = handler_sp;
            (*Self::thread_local_top_mut(this)).num_frames_above_pending_handler = num_frames_above_handler as usize;
            // If the exception was caught in a different stack, process all
            // intermediate stack switches.
            // This cannot be done during unwinding because the stack switching state
            // must stay consistent with the thread local top (see crbug.com/406053619).
            let mut active_stack = IsolateData::active_stack(&raw mut (*this).isolate_data);
            if !active_stack.is_null() {
                let mut parent: *mut StackMemory = std::ptr::null_mut::<StackMemory>();
                let mut suspender = IsolateData::active_suspender(Self::isolate_data_mut(this));
                while active_stack != StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase) {
                    parent = (*StackMemory::jmpbuf(active_stack)).parent;
                    let _cmp = cmp_eq_impl_stack_state((*StackMemory::jmpbuf(parent)).state, StackState::Inactive);
                    rt::check!(_cmp, v8_fatal, c"parent->jmpbuf()->state == wasm::JumpBuffer::Inactive");
                    if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
                        print_f(
                            c"Switch from stack %d to %d (throw)\n".as_ptr(),
                            rt::va!(StackMemory::id(active_stack), StackMemory::id(parent)),
                        );
                    }
                    Self::switch_stacks_retired(this, active_stack, parent, NULL_ADDRESS, NULL_ADDRESS, NULL_ADDRESS);
                    if WasmSuspenderObject::has_parent(suspender.arrow())
                        && parent == WasmSuspenderObject::stack(WasmSuspenderObject::parent(suspender.arrow()).arrow())
                    {
                        // Exception escapes the current suspender, unwind to the parent.
                        suspender = WasmSuspenderObject::parent(suspender.arrow());
                        WasmSuspenderObject::set_stack(suspender.arrow(), std::ptr::null_mut::<StackMemory>());
                    }
                    Self::retire_wasm_stack(this, active_stack);
                    active_stack = parent;
                }
                if !parent.is_null() {
                    // We switched at least once, update the active continuation.
                    IsolateData::set_active_stack(&raw mut (*this).isolate_data, active_stack);
                    IsolateData::set_active_suspender(Self::isolate_data_mut(this), suspender);
                }
            }
            // The unwinder is running on the central stack. If the target frame is in a
            // secondary stack, update the central stack flags and the stack limit.
            let stack_address: usize = if handler_sp != NULL_ADDRESS { handler_sp } else { handler_fp };
            if !Self::is_on_central_stack_with_addr(this, stack_address) {
                (*Self::thread_local_top_mut(this)).is_on_central_stack_flag = false as u8;
                StackMemory::shrink_to(
                    StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase),
                    stack_address,
                );
                let limit =
                    StackMemory::jslimit(StackFrameIteratorBase::wasm_stack(iter as *const StackFrameIteratorBase))
                        as usize;
                StackGuard::set_stack_limit_for_stack_switching(Self::stack_guard(this), limit);
                StackMemory::clear_stack_switch_info(StackFrameIteratorBase::wasm_stack(
                    iter as *const StackFrameIteratorBase,
                ));
            }
            // Return and clear exception. The contract is that:
            // (1) the exception is stored in one place (no duplication), and
            // (2) within generated-code land, that one place is the return register.
            // If/when we unwind back into C++ (returning to the js_entry stub,
            // or to Execution::call_wasm), the returned exception will be sent
            // back to isolate->set_exception(...).
            Self::clear_internal_exception(this);
            exception
        };
        // Special handling of termination exceptions, uncatchable by JavaScript and
        // Wasm code, we unwind the handlers until the top ENTRY handler is found.
        let catchable_by_js = Self::is_catchable_by_javascript(this, exception);
        if !catchable_by_js && !Self::context(this).base.is_null() {
            // Because the array join stack will not pop the elements when throwing the
            // uncatchable terminate exception, we need to clear the array join stack to
            // avoid leaving the stack in an invalid state.
            // See also CycleProtectedArrayJoin.
            contexts::Context::set_array_join_stack(
                Self::raw_native_context(this).arrow() as *mut contexts::Context,
                ReadOnlyRoots::from_isolate(this).undefined_value().base.base,
            );
        }
        // Compute handler and stack unwinding information by performing a full walk
        // over the stack and dispatching according to the frame type.
        let mut ignore_next_frame = false;
        {
            rt::local!(iter = StackFrameIterator::construct_with_t(this, Self::thread_local_top_mut(this)));
            loop {
                'next: {
                    if ignore_next_frame {
                        ignore_next_frame = false;
                        // Since we are skipping the next frame, we must manually perform the
                        // unwinding cleanup for it here, as the 'continue' will bypass the
                        // cleanup at the end of the loop body.
                        if StackFrame::is_optimized_js(StackFrameIterator::frame(iter)) {
                            MaterializedObjectStore::remove(
                                (*this).materialized_object_store,
                                StackFrame::fp(StackFrameIterator::frame(iter)),
                            );
                        }
                        break 'next;
                    }
                    let visited_frames = StackFrame::iteration_depth(StackFrameIterator::frame(iter)) as i32;
                    if StackFrame::type_(StackFrameIterator::frame(iter)) == StackFrame::WASM_JSPI {
                        if catchable_by_js
                            && Code::builtin_id(StackFrame::lookup_code(StackFrameIterator::frame(iter)).arrow())
                                != builtin::JSToWasmStressSwitchStacksAsm
                        {
                            let code = Builtins::code(Self::builtins(this), builtin::WasmReturnPromiseOnSuspendAsm);
                            rt::local!(table = HandlerTable::construct(code));
                            let instruction_start = Code::instruction_start_with_isolate(
                                code.arrow(),
                                this,
                                StackFrame::pc(StackFrameIterator::frame(iter)),
                            );
                            let handler_offset = HandlerTable::lookup_return(table, 0);
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                instruction_start,
                                handler_offset as isize,
                                NULL_ADDRESS,
                                StackFrame::sp(StackFrameIterator::frame(iter)),
                                StackFrame::fp(StackFrameIterator::frame(iter)),
                                visited_frames,
                            );
                        } else {
                            // Just walk across the stack switch here. We only process it once we
                            // have reached the handler.
                            break 'next;
                        }
                    }
                    // Handler must exist.
                    let frame = StackFrameIterator::frame(iter);
                    // The debugger implements the "restart frame" feature by throwing a
                    // terminate exception. Check and if we need to restart `frame`,
                    // jump into the `RestartFrameTrampoline` builtin instead of
                    // a catch handler.
                    // Optimized frames take a detour via the deoptimizer before also jumping
                    // to the `RestartFrameTrampoline` builtin.
                    if Debug::should_restart_frame(Self::debug(this), StackFrame::id(frame)) {
                        Self::cancel_terminate_execution(this);
                        check!(!catchable_by_js, c"!catchable_by_js");
                        check!(StackFrame::is_javascript(frame), c"frame->is_javascript()");
                        if StackFrame::is_optimized_js(frame) {
                            let code = StackFrame::lookup_code(frame);
                            // The debugger triggers lazy deopt for the "to-be-restarted" frame
                            // immediately when the CDP event arrives while paused.
                            check!(Code::marked_for_deoptimization(code.arrow()), c"code->marked_for_deoptimization()");
                            Self::set_deoptimizer_lazy_throw(this, true);
                            // Jump directly to the optimized frames return, to immediately fall
                            // into the deoptimizer.
                            let mut offset =
                                StackFrame::pc(frame).wrapping_sub(Code::instruction_start(code.arrow())) as i32;
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            // Note: Needed by the deoptimizer to rematerialize frames.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.arrow()).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize
                                );
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                Code::instruction_start(code.arrow()),
                                offset as isize,
                                Code::constant_pool(code.arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        Debug::clear_restart_frame(Self::debug(this));
                        let code = Builtins::code_handle(Self::builtins(this), builtin::RestartFrameTrampoline).deref();
                        return found_handler(
                            iter,
                            <Tagged<contexts::Context>>::new(),
                            Code::instruction_start(code.arrow()),
                            0,
                            Code::constant_pool(code.arrow()),
                            NULL_ADDRESS,
                            StackFrame::fp(frame),
                            visited_frames,
                        );
                    }
                    match StackFrame::type_(frame) {
                        StackFrame::ENTRY | StackFrame::CONSTRUCT_ENTRY => {
                            // For js_entry frames we always have a handler.
                            let handler = StackFrame::top_handler(frame);
                            // Restore the next handler.
                            (*Self::thread_local_top_mut(this)).handler = StackHandler::next_address(handler);
                            // Gather information from the handler.
                            let code = StackFrame::lookup_code(frame);
                            rt::local!(table = HandlerTable::construct(code));
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                Code::instruction_start_with_isolate(code.arrow(), this, StackFrame::pc(frame)),
                                HandlerTable::lookup_return(table, 0) as isize,
                                Code::constant_pool(code.arrow()),
                                StackHandler::address(handler).wrapping_add(StackHandlerConstants::SIZE as usize),
                                0,
                                visited_frames,
                            );
                        }
                        StackFrame::C_WASM_ENTRY => {
                            let handler = StackFrame::top_handler(frame);
                            (*Self::thread_local_top_mut(this)).handler = StackHandler::next_address(handler);
                            let code = StackFrame::lookup_code(frame);
                            rt::local!(table = HandlerTable::construct(code));
                            let instruction_start = Code::instruction_start(code.arrow());
                            let return_offset = StackFrame::pc(frame).wrapping_sub(instruction_start) as i32;
                            let handler_offset = HandlerTable::lookup_return(table, return_offset);
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.arrow()).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize
                                );
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                instruction_start,
                                handler_offset as isize,
                                Code::constant_pool(code.arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        StackFrame::WASM => 'switch: {
                            if !Self::is_catchable_by_wasm(this, exception) {
                                break 'switch;
                            }
                            let wasm_frame = frame as *mut WasmFrame;
                            let wasm_code = WasmCodeManager::lookup_code_isolate(
                                get_wasm_code_manager(),
                                this,
                                StackFrame::pc(frame),
                            );
                            let mut offset = WasmFrame::lookup_exception_handler_in_table(wasm_frame);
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
                            let stack_slots =
                                WasmCode::stack_slots(wasm_code).wrapping_sub(WasmCode::ool_spills(wasm_code));
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(stack_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                WasmCode::instruction_start(wasm_code),
                                offset as isize,
                                WasmCode::constant_pool(wasm_code),
                                return_sp,
                                StackFrame::fp(frame),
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
                            let opt_frame = frame as *mut OptimizedJSFrame;
                            let mut offset = OptimizedJSFrame::lookup_exception_handler_in_table(
                                opt_frame,
                                std::ptr::null_mut::<i32>(),
                                std::ptr::null_mut::<CatchPrediction>(),
                            );
                            if offset < 0 {
                                break 'switch;
                            }
                            // The code might be an optimized code or a turbofanned builtin.
                            let code = StackFrame::lookup_code(frame);
                            // Compute the stack pointer from the frame pointer. This ensures
                            // that argument slots on the stack are dropped as returning would.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.arrow()).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize
                                );
                            // TODO(bmeurer): Turbofanned BUILTIN frames appear as TURBOFAN_JS,
                            // but do not have a code kind of TURBOFAN_JS.
                            if code_kind_can_deoptimize(Code::kind(code.arrow()))
                                && Code::marked_for_deoptimization(code.arrow())
                            {
                                // If the target code is lazy deoptimized, we jump to the original
                                // return address, but we make a note that we are throwing, so
                                // that the deoptimizer can do the right thing.
                                offset =
                                    StackFrame::pc(frame).wrapping_sub(Code::instruction_start(code.arrow())) as i32;
                                Self::set_deoptimizer_lazy_throw(this, true);
                            }
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                Code::instruction_start_with_isolate(code.arrow(), this, StackFrame::pc(frame)),
                                offset as isize,
                                Code::constant_pool(code.arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        StackFrame::STUB => 'switch: {
                            // Some stubs are able to handle exceptions.
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let stub_frame = frame as *mut StubFrame;
                            // The code might be a dynamically generated stub or a turbofanned
                            // embedded builtin.
                            let code = StackFrame::lookup_code(stub_frame as *const StackFrame);
                            if !Code::is_turbofanned(code.arrow()) || !Code::has_handler_table(code.arrow()) {
                                break 'switch;
                            }
                            let mut offset = StubFrame::lookup_exception_handler_in_table(stub_frame);
                            if offset < 0 {
                                break 'switch;
                            }
                            // Compute the stack pointer from the frame pointer. This ensures
                            // that argument slots on the stack are dropped as returning would.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP as usize)
                                .wrapping_sub(
                                    Code::stack_slots(code.arrow()).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as usize
                                );
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                Code::instruction_start_with_isolate(code.arrow(), this, StackFrame::pc(frame)),
                                offset as isize,
                                Code::constant_pool(code.arrow()),
                                return_sp,
                                StackFrame::fp(frame),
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
                                BytecodeArray::register_count(UnoptimizedJSFrame::get_bytecode_array(js_frame).arrow()),
                            );
                            let mut context_reg: i32 = 0; // Will contain register index holding context.
                            let mut offset = UnoptimizedJSFrame::lookup_exception_handler_in_table(
                                js_frame,
                                &raw mut context_reg,
                                std::ptr::null_mut::<CatchPrediction>(),
                            );
                            if offset < 0 {
                                break 'switch;
                            }
                            // Compute the stack pointer from the frame pointer. This ensures that
                            // argument slots on the stack are dropped as returning would.
                            // Note: This is only needed for interpreted frames that have been
                            //       materialized by the deoptimizer. If there is a handler frame
                            //       in between then {frame->sp()} would already be correct.
                            let return_sp = StackFrame::fp(frame)
                                .wrapping_sub(UnoptimizedFrameConstants::FIXED_FRAME_SIZE_FROM_FP as usize)
                                .wrapping_sub(register_slots.wrapping_mul(SYSTEM_POINTER_SIZE) as usize);
                            // Patch the bytecode offset in the interpreted frame to reflect the
                            // position of the exception handler. The special builtin below will
                            // take care of continuing to dispatch at that position. Also restore
                            // the correct context for the handler from the interpreter register.
                            let context = cast::<TaggedObject, Tagged<contexts::Context>, contexts::Context, Object>(
                                UnoptimizedJSFrame::read_interpreter_register(js_frame, context_reg),
                            );
                            if StackFrame::is_baseline(frame) {
                                let sp_frame = BaselineFrame::cast_mut(js_frame as *mut StackFrame);
                                let code = StackFrame::lookup_code(sp_frame as *const StackFrame);
                                let pc_offset = BaselineFrame::get_pc_for_bytecode_offset(sp_frame, offset);
                                // Patch the context register directly on the frame, so that we don't
                                // need to have a context read + write in the baseline code.
                                BaselineFrame::patch_context(sp_frame, context);
                                return found_handler(
                                    iter,
                                    <Tagged<contexts::Context>>::new(),
                                    Code::instruction_start(code.arrow()),
                                    pc_offset,
                                    Code::constant_pool(code.arrow()),
                                    return_sp,
                                    StackFrame::fp(sp_frame as *const StackFrame),
                                    visited_frames,
                                );
                            } else {
                                InterpretedFrame::patch_bytecode_offset(
                                    InterpretedFrame::cast_mut(js_frame as *mut StackFrame),
                                    offset,
                                );
                                let code =
                                    Builtins::code_handle(Self::builtins(this), builtin::InterpreterEnterAtBytecode)
                                        .deref();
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
                                    Code::instruction_start(code.arrow()),
                                    0,
                                    Code::constant_pool(code.arrow()),
                                    return_sp,
                                    StackFrame::fp(frame),
                                    visited_frames.wrapping_sub(1),
                                );
                            }
                        }
                        StackFrame::BUILTIN => {
                            // For builtin frames we are guaranteed not to find a handler.
                            if catchable_by_js {
                                check_eq!(-1, CommonFrameWithJSLinkage::lookup_exception_handler_in_table(BuiltinFrame::cast(frame) as *mut CommonFrameWithJSLinkage, std::ptr::null_mut::<i32>(), std::ptr::null_mut::<CatchPrediction>()), c"-1 == BuiltinFrame::cast(frame)->LookupExceptionHandlerInTable( nullptr, nullptr)");
                            }
                        }
                        StackFrame::INTERNAL => 'switch: {
                            if !catchable_by_js {
                                break 'switch;
                            }
                            let code = StackFrame::gc_safe_lookup_code(frame);
                            if GcSafeCode::builtin_id(code.arrow()) == builtin::DeoptimizationEntry_LazyAfterFastCall {
                                // Deoptimization Entry builtin does the exception handling for the
                                // fast API if the fast API caller was marked for deoptimization.
                                // Therefore, even though `frame->fp()` says that we are coming from
                                // the Deoptimization Entry builtin, we have to do the stack unwinding
                                // as if we come from the fast call. The return address of the fast
                                // call is still stored in the isolate, so we can just load it from
                                // there.
                                let fast_call_pc = IsolateData::fast_c_call_caller_pc(Self::isolate_data_mut(this));
                                let mut result = (*InnerPointerToCodeCache::get_cache_entry(
                                    Self::inner_pointer_to_code_cache(this),
                                    fast_call_pc,
                                ))
                                .code;
                                check!(
                                    !(*optional::<Tagged<GcSafeCode>>::arrow_mut_2(&raw mut result)).base.is_null(),
                                    c"!result->is_null()"
                                );
                                let caller_code = *optional::<Tagged<GcSafeCode>>::value_mut(&raw mut result);
                                let caller_offset = GcSafeCode::get_offset_from_instruction_start(
                                    caller_code.arrow(),
                                    this,
                                    fast_call_pc,
                                );
                                // Check if there is actually an exception handler registered at the
                                // return address of the fast call. If so, then we tell the
                                // deoptimizer of the exception and just return the Deoptimization
                                // Entry. Otherwise we iterate the stack further to find a handler.
                                rt::local!(
                                    table = HandlerTable::construct(trusted_cast::<
                                        Tagged<GcSafeCode>,
                                        Tagged<Code>,
                                        Code,
                                        GcSafeCode,
                                    >(caller_code))
                                );
                                let handler_offset = HandlerTable::lookup_return(table, caller_offset);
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
                                let mut offset = StackFrame::pc(frame)
                                    .wrapping_sub(GcSafeCode::instruction_start(code.arrow()))
                                    as i32;
                                Self::set_deoptimizer_lazy_throw(this, true);
                                return found_handler(
                                    iter,
                                    <Tagged<contexts::Context>>::new(),
                                    GcSafeCode::instruction_start_with_isolate(
                                        code.arrow(),
                                        this,
                                        StackFrame::pc(frame),
                                    ),
                                    offset as isize,
                                    GcSafeCode::constant_pool(code.arrow()),
                                    StackFrame::sp(frame),
                                    StackFrame::fp(frame),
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
                            JavaScriptBuiltinContinuationWithCatchFrame::set_exception(js_frame, exception);
                            // Reconstruct the stack pointer from the frame pointer.
                            let return_sp = StackFrame::fp(js_frame as *const StackFrame).wrapping_sub(
                                JavaScriptBuiltinContinuationFrame::get_sp_to_fp_delta(
                                    js_frame as *const JavaScriptBuiltinContinuationFrame,
                                ) as usize,
                            );
                            let code = StackFrame::lookup_code(js_frame as *const StackFrame);
                            return found_handler(
                                iter,
                                <Tagged<contexts::Context>>::new(),
                                Code::instruction_start(code.arrow()),
                                0,
                                Code::constant_pool(code.arrow()),
                                return_sp,
                                StackFrame::fp(frame),
                                visited_frames,
                            );
                        }
                        _ => {
                            // All other types can not handle exception.
                        }
                    }
                    if StackFrame::is_optimized_js(frame) {
                        // Remove per-frame stored materialized objects.
                        MaterializedObjectStore::remove((*this).materialized_object_store, StackFrame::fp(frame));
                        // If there were any materialized objects, the code should be
                        // marked for deopt.
                    }
                }
                StackFrameIterator::advance(iter);
            }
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
    pub unsafe fn destroy(this: *mut Self) { FrameSummaries::destroy(&raw mut (*this).summaries); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        StackFrameIterator::construct(&raw mut (*this).stack_iterator, isolate);
        (*this).summaries = rt::zeroed!(FrameSummaries);
        FrameSummaries::construct(&raw mut (*this).summaries);
        (*this).index = 0;
        Self::init_summaries(this);
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        if (*this).index == 0 {
            <SmallVector<FrameSummary, 3>>::clear_2(&raw mut (*this).summaries.frames);
            StackFrameIterator::advance(&raw mut (*this).stack_iterator);
            Self::init_summaries(this);
        } else {
            (*this).index = (*this).index.wrapping_sub(1);
        }
    }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool {
        StackFrameIteratorBase::done(&raw const (*this).stack_iterator.base)
    }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut StackFrame {
        StackFrameIterator::frame(&raw const (*this).stack_iterator)
    }

    #[inline]
    pub unsafe fn frame_summary(this: *const Self) -> *const FrameSummary {
        <SmallVector<FrameSummary, 3>>::index(&raw const (*this).summaries.frames, (*this).index as usize)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        StackFrameIteratorBase::isolate(&raw const (*this).stack_iterator.base)
    }

    #[inline]
    pub unsafe fn init_summaries(this: *mut Self) {
        while !Self::done(this) && StackFrame::is_javascript(Self::frame(this)) {
            {
                rt::temp!(t, FrameSummaries);
                CommonFrameWithJSLinkage::dyn_summarize(
                    t.p(),
                    JavaScriptFrame::cast(Self::frame(this)) as *const CommonFrameWithJSLinkage,
                    AllowAllocation::new(true),
                );
                FrameSummaries::assign_move(&raw mut (*this).summaries, t.live());
            }
            if FrameSummaries::size(&raw const (*this).summaries) == 0 {
                // We may have encountered a Builtin::kWasmMethodWrapper. Skip it.
                StackFrameIterator::advance(&raw mut (*this).stack_iterator);
                continue;
            }
            (*this).index = FrameSummaries::size(&raw const (*this).summaries).wrapping_sub(1);
            break;
        }
    }
}

impl rt::Destroy for StackFrameSummaryIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackFrameSummaryIterator) { StackFrameSummaryIterator::destroy(this) }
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
    let handler_index = HandlerTable::lookup_handler_index_for_range(table, code_offset);
    if handler_index < 0 {
        return CatchPrediction::UNCAUGHT;
    }
    HandlerTable::get_range_prediction(table, handler_index as u32)
}

pub unsafe fn predict_exception(summary: *const FrameSummary, isolate: *mut Isolate) -> CatchPrediction {
    if !FrameSummary::is_java_script(summary) {
        // This can happen when WASM is inlined by TurboFan. For now we ignore
        // frames that are not JavaScript.
        // TODO(https://crbug.com/349588762): We should also check Wasm code
        // for exception handling.
        return CatchPrediction::UNCAUGHT;
    }
    let code = DirectHandle::<AbstractCode>::from_handle(JavaScriptFrameSummary::abstract_code(
        FrameSummary::as_java_script(summary),
    ));
    if matches!(AbstractCode::kind(code.arrow().arrow().arrow()), CodeKind::BUILTIN) {
        return catch_prediction_for(Code::builtin_id(AbstractCode::get_code(code.arrow().arrow().arrow()).arrow()));
    }
    // Must have been constructed from a bytecode array.
    let _cmp = cmp_eq_impl_code_kind(CodeKind::INTERPRETED_FUNCTION, AbstractCode::kind(code.arrow().arrow().arrow()));
    rt::check!(_cmp, v8_fatal, c"CodeKind::INTERPRETED_FUNCTION == code->kind()");
    predict_exception_from_bytecode(
        AbstractCode::get_bytecode_array(code.arrow().arrow().arrow()),
        FrameSummary::code_offset(summary),
    )
}

pub unsafe fn predict_exception_from_generator(
    generator: DirectHandle<JSGeneratorObject>,
    isolate: *mut Isolate,
) -> CatchPrediction {
    predict_exception_from_bytecode(
        SharedFunctionInfo::get_bytecode_array_isolate(
            JSFunction::shared(JSGeneratorObject::function(generator.arrow().arrow().arrow()).arrow()).arrow(),
            isolate,
        ),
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

pub unsafe fn predict_exception_catch_at_frame(iterator: *const StackFrameSummaryIterator) -> CatchType {
    let frame = StackFrameSummaryIterator::frame(iterator) as *const StackFrame;
    match StackFrame::type_(frame) {
        StackFrame::ENTRY | StackFrame::CONSTRUCT_ENTRY => {
            let external_handler = ThreadLocalTop::try_catch_handler_address(Isolate::thread_local_top_mut(
                StackFrameSummaryIterator::isolate(iterator),
            ));
            let entry_handler = StackHandler::next_address(StackFrame::top_handler(frame));
            // The exception has been externally caught if and only if there is an
            // external handler which is on top of the top-most JS_ENTRY handler.
            if external_handler != NULL_ADDRESS
                && !TryCatch::is_verbose(Isolate::try_catch_handler(StackFrameSummaryIterator::isolate(iterator)))
                && !Isolate::is_internal_try_catch(Isolate::try_catch_handler(StackFrameSummaryIterator::isolate(
                    iterator,
                )))
            {
                if entry_handler == NULL_ADDRESS || entry_handler > external_handler {
                    return CatchType::CAUGHT_BY_EXTERNAL;
                }
            }
        }
        // For JavaScript frames we perform a lookup in the handler table.
        StackFrame::INTERPRETED
        | StackFrame::BASELINE
        | StackFrame::TURBOFAN_JS
        | StackFrame::MAGLEV
        | StackFrame::BUILTIN => {
            return to_catch_type(predict_exception(
                StackFrameSummaryIterator::frame_summary(iterator),
                StackFrameSummaryIterator::isolate(iterator),
            ));
        }
        StackFrame::STUB => 'switch: {
            let code = StackFrame::lookup_code(frame);
            if !matches!(Code::kind(code.arrow()), CodeKind::BUILTIN)
                || !Code::has_handler_table(code.arrow())
                || !Code::is_turbofanned(code.arrow())
            {
                break 'switch;
            }
            return to_catch_type(catch_prediction_for(Code::builtin_id(code.arrow())));
        }
        StackFrame::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH => {
            let code = StackFrame::lookup_code(frame);
            return to_catch_type(catch_prediction_for(Code::builtin_id(code.arrow())));
        }
        _ => {
            // All other types can not handle exception.
        }
    }
    CatchType::NOT_CAUGHT
}

impl Isolate {
    pub unsafe fn predict_exception_catcher(this: *mut Self) -> CatchType {
        if matches!(Self::top_exception_handler_type(this, TaggedObject::new()), ExceptionHandlerType::ExternalTryCatch)
        {
            if !TryCatch::is_internal(Self::try_catch_handler(this)) {
                return CatchType::CAUGHT_BY_EXTERNAL;
            }
        }
        // Search for an exception handler by performing a full walk over the stack.
        {
            rt::object!(iter = StackFrameSummaryIterator::construct(this));
            while !StackFrameSummaryIterator::done(iter) {
                let prediction = predict_exception_catch_at_frame(iter);
                if !matches!(prediction, CatchType::NOT_CAUGHT) {
                    return prediction;
                }
                StackFrameSummaryIterator::advance(iter);
            }
        }
        // Handler not found.
        CatchType::NOT_CAUGHT
    }

    pub unsafe fn throw_illegal_operation(this: *mut Self) -> TaggedObject {
        if V8_FLAGS.stack_trace_on_illegal.to_bool() {
            Self::print_stack(this, *stdout.p(), PrintStackMode::PrintStackVerbose, AllowAllocation::new(true));
        }
        Self::throw(
            this,
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_heap(Self::heap_mut(this)).illegal_access_string().base.base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn print_current_stack_trace(
        this: *mut Self,
        out: *mut ostream,
        should_include_frame_callback: Option<unsafe fn(*mut v8_isolate::Isolate, usize) -> bool>,
    ) {
        let mut frames = capture_simple_stack_trace(
            this,
            FixedArray::MAX_LENGTH as i32,
            FrameSkipMode::SKIP_NONE,
            Handle::<Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
        );
        frames = CallSiteInfo::expand_deferred_frames(this, frames);
        let frame_count = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            frames.arrow().arrow() as *const FixedArrayBase
        )) / CallSiteInfoFields::Count as u32;
        for i in 0..frame_count {
            let frame =
                CallSiteInfo::construct_from_raw_data(this, DirectHandle::<FixedArray>::from_handle(frames), i as i32);
            let mut include_frame = true;
            if should_include_frame_callback.is_some() {
                let raw_script_name = CallSiteInfo::get_script_name_or_source_url(frame.arrow().arrow().arrow());
                let v8_isolate = this as *mut v8_isolate::Isolate;
                let script_name_local: Local<String> = if is_string(raw_script_name) {
                    let script_name = DirectHandle::<crate::src::objects::string::String>::from_handle(Handle::<
                        crate::src::objects::string::String,
                    >::with_object(
                        cast::<
                            TaggedObject,
                            Tagged<crate::src::objects::string::String>,
                            crate::src::objects::string::String,
                            Object,
                        >(raw_script_name),
                        this,
                    ));
                    Utils::to_local_string(script_name)
                } else {
                    String::empty(v8_isolate)
                };
                include_frame = rt::known(should_include_frame_callback)(v8_isolate, rt::same_bytes(script_name_local));
            }
            if include_frame {
                let mut serialized_frame = DirectHandle::<crate::src::objects::string::String>::new();
                if serialize_call_site_info_should_throw(this, frame, ShouldThrow::DontThrow)
                    .to_handle(&raw mut serialized_frame)
                {
                    crate::src::objects::string::String::print_on_ostream(
                        serialized_frame.arrow().arrow().arrow(),
                        out,
                    );
                } else {
                    print_str(out, c"<error>".as_ptr());
                }
            } else {
                print_str(out, c"<redacted>".as_ptr());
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
    pub unsafe fn compute_location(this: *mut Self, target: *mut MessageLocation) -> bool {
        rt::local!(it = DebuggableStackFrameIterator::construct(this));
        if DebuggableStackFrameIterator::done(it) {
            return false;
        }
        // Compute the location from the function and the relocation info of the
        // baseline code. For optimized code this will use the deoptimization
        // information to get canonical location information.

        rt::object!(code_ref_scope = WasmCodeRefScope::construct());
        rt::object!(FrameSummary, summary = DebuggableStackFrameIterator::get_top_valid_frame(it));
        let mut shared = Handle::<SharedFunctionInfo>::new();
        let script = FrameSummary::script(summary);
        if !is_script(script.deref_object())
            || is_undefined(
                Script::source(cast::<TaggedObject, Tagged<Script>, Script, Object>(script.deref_object()).arrow())
                    .base,
            )
        {
            return false;
        }
        if FrameSummary::is_java_script(summary) {
            shared = handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                JSFunction::shared(
                    JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary)).arrow().arrow(),
                ),
                this,
            );
        }
        if FrameSummary::are_source_positions_available(summary) {
            let pos = FrameSummary::source_position(summary);
            {
                rt::local!(
                    t = MessageLocation::construct_with_script_and_shared_and_start_pos(
                        cast::<Handle<Object>, Handle<Script>, Script, Object>(script),
                        pos,
                        pos.wrapping_add(1),
                        shared
                    )
                );
                *target = *t;
            }
        } else {
            {
                rt::local!(
                    t = MessageLocation::construct_with_script_and_shared(
                        cast::<Handle<Object>, Handle<Script>, Script, Object>(script),
                        shared,
                        FrameSummary::code_offset(summary)
                    )
                );
                *target = *t;
            }
        }
        true
    }

    pub unsafe fn compute_location_from_exception(
        this: *mut Self,
        target: *mut MessageLocation,
        exception: DirectHandle<Object>,
    ) -> bool {
        if !is_js_object(exception.deref_object()) {
            return false;
        }
        let start_pos_symbol = DirectHandle::<Name>::from_handle_symbol(
            FactoryBase::<Factory>::error_start_pos_symbol::<Self>(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        let start_pos = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
            this,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(cast::<
                DirectHandle<Object>,
                DirectHandle<JSObject>,
                JSObject,
                Object,
            >(exception)),
            start_pos_symbol,
            AllowAllocation::new(true),
        ));
        if !is_smi_object(start_pos.deref_object()) {
            return false;
        }
        let start_pos_value = cast::<TaggedObject, TaggedSmi, Smi, Object>(start_pos.deref_object()).value();
        let end_pos_symbol =
            DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::error_end_pos_symbol::<Self>(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        let end_pos = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
            this,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(cast::<
                DirectHandle<Object>,
                DirectHandle<JSObject>,
                JSObject,
                Object,
            >(exception)),
            end_pos_symbol,
            AllowAllocation::new(true),
        ));
        if !is_smi_object(end_pos.deref_object()) {
            return false;
        }
        let end_pos_value = cast::<TaggedObject, TaggedSmi, Smi, Object>(end_pos.deref_object()).value();
        let script_symbol = DirectHandle::<Name>::from_handle_symbol(
            FactoryBase::<Factory>::error_script_symbol::<Self>(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        let script = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
            this,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(cast::<
                DirectHandle<Object>,
                DirectHandle<JSObject>,
                JSObject,
                Object,
            >(exception)),
            script_symbol,
            AllowAllocation::new(true),
        ));
        if !is_script(script.deref_object()) {
            return false;
        }
        let cast_script = Handle::<Script>::with_object(
            cast::<TaggedObject, Tagged<Script>, Script, Object>(script.deref_object()),
            this,
        );
        {
            rt::local!(t = MessageLocation::construct_with_script(cast_script, start_pos_value, end_pos_value));
            *target = *t;
        }
        true
    }

    pub unsafe fn compute_location_from_simple_stack_trace(
        this: *mut Self,
        target: *mut MessageLocation,
        exception: DirectHandle<Object>,
    ) -> bool {
        if !is_js_receiver(exception.deref_object()) {
            return false;
        }
        let call_site_infos = DirectHandle::<FixedArray>::from_handle(Self::get_simple_stack_trace(
            this,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(exception),
        ));
        let call_site_infos_count = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            call_site_infos.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..call_site_infos_count {
            let call_site_info = DirectHandle::<CallSiteInfo>::with_object(
                cast::<TaggedObject, Tagged<CallSiteInfo>, CallSiteInfo, Object>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        call_site_infos.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                ),
                this,
            );
            if CallSiteInfo::compute_location(call_site_info, target) {
                return true;
            }
        }
        false
    }

    pub unsafe fn compute_location_from_detailed_stack_trace(
        this: *mut Self,
        target: *mut MessageLocation,
        exception: DirectHandle<Object>,
    ) -> bool {
        if !is_js_receiver(exception.deref_object()) {
            return false;
        }
        let stack_trace = DirectHandle::<StackTraceInfo>::from_handle(Self::get_detailed_stack_trace(
            this,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(exception),
        ));
        if stack_trace.is_null() || StackTraceInfo::length(stack_trace.arrow().arrow().arrow()) == 0 {
            return false;
        }
        let info = DirectHandle::<StackFrameInfo>::with_object(
            StackTraceInfo::get(stack_trace.arrow().arrow().arrow(), 0),
            this,
        );
        let pos = StackFrameInfo::get_source_position(info);
        {
            rt::local!(
                t = MessageLocation::construct_with_script(
                    handle::<Tagged<Script>, Script>(StackFrameInfo::script(info.arrow().arrow().arrow()), this),
                    pos,
                    pos.wrapping_add(1)
                )
            );
            *target = *t;
        }
        true
    }

    pub unsafe fn create_message(
        this: *mut Self,
        exception: DirectHandle<Object>,
        mut location: *mut MessageLocation,
    ) -> Handle<JSMessageObject> {
        let mut stack_trace = DirectHandle::<StackTraceInfo>::new();
        if (*this).capture_stack_trace_for_uncaught_exceptions {
            if is_js_object(exception.deref_object()) {
                // First, check whether a stack trace is already present on this object.
                // It maybe an Error, or the embedder may have stored a stack trace using
                // Exception::capture_stack_trace().
                // If the lookup fails, we fall through and capture the stack trace
                // at this throw site.
                stack_trace = DirectHandle::<StackTraceInfo>::from_handle(Self::get_detailed_stack_trace(
                    this,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(cast::<
                        DirectHandle<Object>,
                        DirectHandle<JSObject>,
                        JSObject,
                        Object,
                    >(exception)),
                ));
            }
            if stack_trace.is_null() {
                // Not an error object, we capture stack and location at throw site.
                stack_trace = Self::capture_detailed_stack_trace(
                    this,
                    (*this).stack_trace_for_uncaught_exceptions_frame_limit,
                    (*this).stack_trace_for_uncaught_exceptions_options,
                );
            }
        }
        rt::local!(computed_location = MessageLocation::construct());
        if location.is_null()
            && (Self::compute_location_from_exception(this, computed_location, exception)
                || Self::compute_location_from_simple_stack_trace(this, computed_location, exception)
                || Self::compute_location(this, computed_location))
        {
            location = computed_location;
        }
        MessageHandler::make_message_object(this, MessageTemplate::UncaughtException, location, exception, stack_trace)
    }

    /// Similar to Isolate::create_message but DOESN'T inspect the JS stack and
    /// only looks at the "detailed stack trace" as the "simple stack trace" might
    /// have already been stringified.
    pub unsafe fn create_message_from_exception(
        this: *mut Self,
        exception: DirectHandle<Object>,
    ) -> Handle<JSMessageObject> {
        let mut stack_trace = DirectHandle::<StackTraceInfo>::new();
        if is_js_error(exception.deref_object()) {
            stack_trace = DirectHandle::<StackTraceInfo>::from_handle(Self::get_detailed_stack_trace(
                this,
                DirectHandle::<JSReceiver>::from_direct_handle_js_object(cast::<
                    DirectHandle<Object>,
                    DirectHandle<JSObject>,
                    JSObject,
                    Object,
                >(exception)),
            ));
        }
        let mut location: *mut MessageLocation = std::ptr::null_mut::<MessageLocation>();
        rt::local!(computed_location = MessageLocation::construct());
        if Self::compute_location_from_exception(this, computed_location, exception)
            || Self::compute_location_from_detailed_stack_trace(this, computed_location, exception)
        {
            location = computed_location;
        }
        MessageHandler::make_message_object(this, MessageTemplate::PlaceholderOnly, location, exception, stack_trace)
    }

    pub unsafe fn top_exception_handler_type(this: *mut Self, exception: TaggedObject) -> ExceptionHandlerType {
        let js_handler = Self::handler(Self::thread_local_top_mut(this));
        let external_handler = ThreadLocalTop::try_catch_handler_address(Self::thread_local_top_mut(this));
        // A handler cannot be on top if it doesn't exist. For uncatchable exceptions,
        // the JavaScript handler cannot be on top.
        if js_handler == NULL_ADDRESS || !Self::is_catchable_by_javascript(this, exception) {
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
        if external_handler < js_handler {
            return ExceptionHandlerType::ExternalTryCatch;
        }
        ExceptionHandlerType::JavaScriptHandler
    }

    pub unsafe fn get_code_pages(this: *const Self) -> *mut vector<MemoryRange, allocator<MemoryRange>> {
        AtomicBaseMemoryRange::load(&raw const (*this).code_pages.base, MEMORY_ORDER_ACQUIRE)
    }

    pub unsafe fn set_code_pages(this: *mut Self, new_code_pages: *mut vector<MemoryRange, allocator<MemoryRange>>) {
        AtomicBaseMemoryRange::store(&raw mut (*this).code_pages.base, new_code_pages, MEMORY_ORDER_RELEASE);
    }

    pub unsafe fn report_pending_messages(this: *mut Self, report: bool) {
        let exception_obj = Self::exception(this);
        let top_handler = Self::top_exception_handler_type(this, exception_obj);
        // Try to propagate the exception to an external v8::TryCatch handler. If
        // propagation was unsuccessful, then we will get another chance at reporting
        // the pending message if the exception is re-thrown.
        let has_been_propagated = Self::propagate_exception_to_external_try_catch(this, top_handler);
        if !has_been_propagated {
            return;
        }
        if !report {
            return;
        }
        // The embedder might run script in response to an exception.
        // Clear the pending message object early to avoid endless recursion.
        let message_obj = Self::pending_message(this);
        Self::clear_pending_message(this);
        // For uncatchable exceptions we do nothing. If needed, the exception and the
        // message have already been propagated to v8::TryCatch.
        if !Self::is_catchable_by_javascript(this, exception_obj) {
            return;
        }
        // Determine whether the message needs to be reported to all message handlers
        // depending on whether the topmost external v8::TryCatch is verbose. We know
        // there's no JavaScript handler on top; if there was, we would've returned
        // early.
        let should_report_exception: bool = if matches!(top_handler, ExceptionHandlerType::ExternalTryCatch) {
            TryCatch::is_verbose(Self::try_catch_handler(this))
        } else {
            true
        };
        // Actually report the pending message to all message handlers.
        if !is_the_hole_object(message_obj) && should_report_exception {
            let _scope = rt::scoped(HandleScope::new(this));
            let message = DirectHandle::<JSMessageObject>::with_object(
                cast::<TaggedObject, Tagged<JSMessageObject>, JSMessageObject, Object>(message_obj),
                this,
            );
            let script = Handle::<Script>::with_object(JSMessageObject::script(message.arrow().arrow().arrow()), this);
            // Clear the exception and restore it afterwards, otherwise
            // collect_source_positions will abort.
            {
                let _exception_scope = rt::scoped(ExceptionScope::new(this));
                JSMessageObject::ensure_source_positions_available(this, message);
            }
            let start_pos = JSMessageObject::get_start_position(message.arrow().arrow().arrow());
            let end_pos = JSMessageObject::get_end_position(message.arrow().arrow().arrow());
            rt::local!(location = MessageLocation::construct_with_script(script, start_pos, end_pos));
            MessageHandler::report_message(this, location, message);
        }
    }
}

pub unsafe fn receiver_is_forwarding_handler(isolate: *mut Isolate, handler: DirectHandle<JSReceiver>) -> bool {
    // Recurse to the forwarding Promise (e.g. return false) due to
    //  - await reaction forwarding to the throwaway Promise, which has
    //    a dependency edge to the outer Promise.
    //  - PromiseIdResolveHandler forwarding to the output of .then
    //  - Promise.all/Promise.race forwarding to a throwaway Promise, which
    //    has a dependency edge to the generated outer Promise.
    // Otherwise, this is a real reject handler for the Promise.
    let key =
        DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::promise_forwarding_handler_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    let forwarding_handler = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
        isolate,
        handler,
        DirectHandle::<Name>::from_direct_handle_symbol(key),
        AllowAllocation::new(true),
    ));
    !is_undefined_object(forwarding_handler.deref_object())
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn walk_promise_tree_internal(
    isolate: *mut Isolate,
    promise: DirectHandle<JSPromise>,
    callback: *const function<*const __policy_storage, *mut PromiseHandler>,
) -> bool {
    if !matches!(JSPromise::status(promise.arrow().arrow().arrow()), PromiseState::Pending) {
        // If a rejection reaches an exception that isn't pending, it will be
        // treated as caught.
        return true;
    }
    let mut any_caught = false;
    let mut any_uncaught = false;
    let mut current =
        DirectHandle::<Object>::with_object_object(JSPromise::reactions(promise.arrow().arrow().arrow()), isolate);
    while !is_smi_object(current.deref_object()) {
        let reaction = cast::<DirectHandle<Object>, DirectHandle<PromiseReaction>, PromiseReaction, Object>(current);
        let mut promise_or_capability = DirectHandle::<HeapObject>::with_object_heap_object(
            PromiseReaction::promise_or_capability(reaction.arrow().arrow().arrow()).base,
            isolate,
        );
        if !is_undefined(promise_or_capability.deref_heap_object()) {
            if !is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                promise_or_capability =
                    DirectHandle::<HeapObject>::from_direct_handle_js_receiver_union(direct_handle_tagged::<
                        TaggedUnion<Union<JSReceiver, Undefined>>,
                        Union<JSReceiver, Undefined>,
                    >(
                        PromiseCapability::promise(
                            cast::<
                                DirectHandle<HeapObject>,
                                DirectHandle<PromiseCapability>,
                                PromiseCapability,
                                HeapObject,
                            >(promise_or_capability)
                            .arrow()
                            .arrow()
                            .arrow(),
                        ),
                        isolate,
                    ));
            }
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                let next_promise = cast::<DirectHandle<HeapObject>, DirectHandle<JSPromise>, JSPromise, HeapObject>(
                    promise_or_capability,
                );
                let mut caught = false;
                let mut reject_handler = DirectHandle::<JSReceiver>::new();
                if !is_undefined(PromiseReaction::reject_handler(reaction.arrow().arrow().arrow()).base) {
                    reject_handler = direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(
                        cast::<
                            TaggedUnion<UnionJSProxyJSGeneratorObject>,
                            Tagged<JSReceiver>,
                            JSReceiver,
                            UnionJSProxyJSGeneratorObject,
                        >(PromiseReaction::reject_handler(reaction.arrow().arrow().arrow())),
                        isolate,
                    );
                    if !receiver_is_forwarding_handler(isolate, reject_handler)
                        && !is_builtin_forwarding_reject_handler(isolate, reject_handler.deref().base)
                    {
                        caught = true;
                    }
                }
                // Pass each handler to the callback
                let mut async_function = DirectHandle::<JSGeneratorObject>::new();
                if try_get_async_generator(isolate, reaction).to_handle_direct_handle(&raw mut async_function) {
                    caught = caught
                        || matches!(predict_exception_from_generator(async_function, isolate), CatchPrediction::CAUGHT);
                    // Look at the async function, not the individual handlers
                    function::<*const __policy_storage, *mut PromiseHandler>::call(
                        callback,
                        PromiseHandler {
                            function_info: JSFunction::shared(
                                JSGeneratorObject::function(async_function.arrow().arrow().arrow()).arrow(),
                            ),
                            async_: true,
                        },
                    );
                } else {
                    // Not an async function, look at individual handlers
                    if !is_undefined(PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base) {
                        let mut fulfill_handler = DirectHandle::<JSReceiver>::with_object(
                            cast::<
                                TaggedUnion<UnionJSProxyJSGeneratorObject>,
                                Tagged<JSReceiver>,
                                JSReceiver,
                                UnionJSProxyJSGeneratorObject,
                            >(PromiseReaction::fulfill_handler(
                                reaction.arrow().arrow().arrow(),
                            )),
                            isolate,
                        );
                        if !receiver_is_forwarding_handler(isolate, fulfill_handler) {
                            if is_builtin_function(isolate, fulfill_handler.deref().base, builtin::PromiseThenFinally) {
                                // If this is the finally handler, get the wrapped callback
                                // from the context to use instead
                                let context = DirectHandle::<contexts::Context>::with_object(
                                    JSFunction::context(
                                        cast::<
                                            TaggedUnion<UnionJSProxyJSGeneratorObject>,
                                            Tagged<JSFunction>,
                                            JSFunction,
                                            UnionJSProxyJSGeneratorObject,
                                        >(PromiseReaction::fulfill_handler(
                                            reaction.arrow().arrow().arrow(),
                                        ))
                                        .arrow(),
                                    ),
                                    isolate,
                                );
                                let index = PromiseBuiltins::ON_FINALLY_SLOT as i32;
                                fulfill_handler = direct_handle_tagged::<Tagged<JSReceiver>, JSReceiver>(
                                    cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(
                                        contexts::Context::get_no_cell(context.arrow().arrow().arrow(), index),
                                    ),
                                    isolate,
                                );
                            }
                            if is_js_function_heap_object(fulfill_handler.deref().base) {
                                function::<*const __policy_storage, *mut PromiseHandler>::call(
                                    callback,
                                    PromiseHandler {
                                        function_info: JSFunction::shared(
                                            cast::<
                                                DirectHandle<JSReceiver>,
                                                DirectHandle<JSFunction>,
                                                JSFunction,
                                                JSReceiver,
                                            >(fulfill_handler)
                                            .arrow()
                                            .arrow()
                                            .arrow(),
                                        ),
                                        async_: true,
                                    },
                                );
                            }
                        }
                    }
                    if caught {
                        // We've already checked that this isn't undefined or
                        // a forwarding handler
                        if is_js_function_heap_object(reject_handler.deref().base) {
                            function::<*const __policy_storage, *mut PromiseHandler>::call(
                                callback,
                                PromiseHandler {
                                    function_info: JSFunction::shared(
                                        cast::<
                                            DirectHandle<JSReceiver>,
                                            DirectHandle<JSFunction>,
                                            JSFunction,
                                            JSReceiver,
                                        >(reject_handler)
                                        .arrow()
                                        .arrow()
                                        .arrow(),
                                    ),
                                    async_: true,
                                },
                            );
                        }
                    }
                }
                caught = caught || walk_promise_tree_internal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        } else {
            let mut suspender = DirectHandle::<WasmSuspenderObject>::new();
            if try_get_wasm_suspender(isolate, PromiseReaction::fulfill_handler(reaction.arrow().arrow().arrow()).base)
                .to_handle(&raw mut suspender)
            {
                // If in the future we support Wasm exceptions or ignore listing in
                // Wasm, we will need to iterate through these frames. For now, we
                // only care about the resulting promise.
                let next_promise = DirectHandle::<JSPromise>::with_object(
                    cast::<
                        TaggedUnion<Union<JSPromise, Undefined>>,
                        Tagged<JSPromise>,
                        JSPromise,
                        Union<JSPromise, Undefined>,
                    >(WasmSuspenderObject::promise(suspender.arrow().arrow().arrow())),
                    isolate,
                );
                let mut caught = walk_promise_tree_internal(isolate, next_promise, callback);
                any_caught = any_caught || caught;
                any_uncaught = any_uncaught || !caught;
            }
        }
        current = DirectHandle::<Object>::from_direct_handle_smi_union_4(direct_handle_tagged::<
            TaggedUnion<Union<Smi, PromiseReaction>, TaggedObject>,
            Union<Smi, PromiseReaction>,
        >(
            PromiseReaction::next(reaction.arrow().arrow().arrow()),
            isolate,
        ));
    }
    let mut caught = any_caught && !any_uncaught;
    if !caught {
        // If there is an outer promise, follow that to see if it is caught.
        let key = DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::promise_handled_by_symbol::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let outer_promise_obj = DirectHandle::<Object>::from_handle(JSReceiver::get_data_property_isolate(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_promise(promise),
            DirectHandle::<Name>::from_direct_handle_symbol(key),
            AllowAllocation::new(true),
        ));
        if is_js_promise(outer_promise_obj.deref_object()) {
            return walk_promise_tree_internal(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSPromise>, JSPromise, Object>(outer_promise_obj),
                callback,
            );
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
pub unsafe fn get_promise_method(isolate: *mut Isolate, iterator: *const BytecodeArrayIterator) -> PromiseMethod {
    let object =
        DirectHandle::<Object>::from_handle(BytecodeArrayIterator::get_constant_for_operand(iterator, 1, isolate));
    if !is_string(object.deref_object()) {
        return PromiseMethod::Invalid;
    }
    let str_ = cast::<
        DirectHandle<Object>,
        DirectHandle<crate::src::objects::string::String>,
        crate::src::objects::string::String,
        Object,
    >(object);
    if crate::src::objects::string::String::equals(
        str_.arrow().arrow().arrow(),
        <Tagged<crate::src::objects::string::String>>::from_tagged_internalized_string(
            ReadOnlyRoots::from_isolate(isolate).then_string(),
        ),
    ) {
        PromiseMethod::Then
    } else if crate::src::objects::string::String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        str_.arrow().arrow().arrow(),
        string_view::of(c"catch"),
    ) {
        PromiseMethod::Catch
    } else if crate::src::objects::string::String::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(
        str_.arrow().arrow().arrow(),
        string_view::of(c"finally"),
    ) {
        PromiseMethod::Finally
    } else {
        PromiseMethod::Invalid
    }
}

pub unsafe fn touches_register(iterator: *const BytecodeArrayIterator, index: i32) -> bool {
    let bytecode = BytecodeArrayIterator::current_bytecode(iterator);
    let num_operands = Bytecodes::number_of_operands(bytecode);
    let operand_types = Bytecodes::get_operand_types(bytecode);
    let mut i: i32 = 0;
    while i < num_operands {
        if Bytecodes::is_register_operand_type(*operand_types.offset(i as isize)) {
            let base_index = BytecodeArrayIterator::get_register_operand(iterator, i).index();
            let num_registers: u32 = if Bytecodes::is_register_list_operand_type(*operand_types.offset(i as isize)) {
                i += 1;
                BytecodeArrayIterator::get_register_count_operand(iterator, i)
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
        return BytecodeArrayIterator::get_star_target_register(iterator).index() == index;
    }
    false
}

pub unsafe fn calls_catch_method_isolate(
    isolate: *mut Isolate,
    bytecode_array: Handle<BytecodeArray>,
    offset: i32,
) -> bool {
    rt::object!(iterator = BytecodeArrayIterator::construct(bytecode_array, offset));
    while !BytecodeArrayIterator::done(iterator) {
        // We should be on a call instruction of some kind. While we could check
        // this, it may be difficult to create an exhaustive list of instructions
        // that could call, such as property getters, but at a minimum this
        // instruction should write to the accumulator.
        if !Bytecodes::writes_accumulator(BytecodeArrayIterator::current_bytecode(iterator)) {
            return false;
        }
        BytecodeArrayIterator::advance(iterator);
        // While usually the next instruction is a Star, sometimes we store and
        // reload from context first.
        if BytecodeArrayIterator::done(iterator) {
            return false;
        }
        if matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::StaCurrentContextSlot)
            || matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::StaCurrentContextSlotNoCell)
        {
            // Step over patterns like:
            //     StaCurrentContextSlot[NoCell] [x]
            //     LdaImmutableCurrentContextSlot/LdaCurrentContext[NoCell] [x]
            let slot = BytecodeArrayIterator::get_context_slot_operand(iterator, 0);
            BytecodeArrayIterator::advance(iterator);
            if !BytecodeArrayIterator::done(iterator)
                && (matches!(
                    BytecodeArrayIterator::current_bytecode(iterator),
                    Bytecode::LdaImmutableCurrentContextSlot
                ) || matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::LdaCurrentContextSlot)
                    || matches!(
                        BytecodeArrayIterator::current_bytecode(iterator),
                        Bytecode::LdaCurrentContextSlotNoCell
                    ))
            {
                if BytecodeArrayIterator::get_context_slot_operand(iterator, 0) != slot {
                    return false;
                }
                BytecodeArrayIterator::advance(iterator);
            }
        } else if matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::StaContextSlot)
            || matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::StaContextSlotNoCell)
        {
            // Step over patterns like:
            //     StaContextSlot[NoCell] r_x [y] [z]
            //     LdaContextSlot[NoCell] r_x [y] [z]
            let context = BytecodeArrayIterator::get_register_operand(iterator, 0).index();
            let slot = BytecodeArrayIterator::get_context_slot_operand(iterator, 1);
            let depth = BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 2);
            BytecodeArrayIterator::advance(iterator);
            if !BytecodeArrayIterator::done(iterator)
                && (matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::LdaImmutableContextSlot)
                    || matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::LdaContextSlot)
                    || matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::LdaContextSlotNoCell))
            {
                if BytecodeArrayIterator::get_register_operand(iterator, 0).index() != context
                    || BytecodeArrayIterator::get_context_slot_operand(iterator, 1) != slot
                    || BytecodeArrayIterator::get_unsigned_immediate_operand(iterator, 2) != depth
                {
                    return false;
                }
                BytecodeArrayIterator::advance(iterator);
            }
        } else if matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::StaLookupSlot) {
            // Step over patterns like:
            //     StaLookupSlot [x] [_]
            //     LdaLookupSlot [x]
            let slot = BytecodeArrayIterator::get_constant_pool_index_operand(iterator, 0);
            BytecodeArrayIterator::advance(iterator);
            if !BytecodeArrayIterator::done(iterator)
                && (matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::LdaLookupSlot)
                    || matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::LdaLookupSlotInsideTypeof))
            {
                if BytecodeArrayIterator::get_constant_pool_index_operand(iterator, 0) != slot {
                    return false;
                }
                BytecodeArrayIterator::advance(iterator);
            }
        }
        // Next instruction should be a Star (store accumulator to register)
        if BytecodeArrayIterator::done(iterator)
            || !Bytecodes::is_any_star(BytecodeArrayIterator::current_bytecode(iterator))
        {
            return false;
        }
        // The register it stores to will be assumed to be our promise
        let promise_register = BytecodeArrayIterator::get_star_target_register(iterator).index();
        // TODO(crbug/40283993): Should we loop over non-matching instructions here
        // to allow code like
        // `const promise = foo(); console.log(...); promise.catch(...);`?

        BytecodeArrayIterator::advance(iterator);
        // We should be on a get_named_property instruction.
        if BytecodeArrayIterator::done(iterator)
            || !matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::GetNamedProperty)
            || BytecodeArrayIterator::get_register_operand(iterator, 0).index() != promise_register
        {
            return false;
        }
        let method = get_promise_method(isolate, iterator);
        if matches!(method, PromiseMethod::Invalid) {
            return false;
        }
        BytecodeArrayIterator::advance(iterator);
        // Next instruction should be a Star (save immediate to register)
        if BytecodeArrayIterator::done(iterator)
            || !Bytecodes::is_any_star(BytecodeArrayIterator::current_bytecode(iterator))
        {
            return false;
        }
        // This register contains the method we will eventually invoke
        let method_register = BytecodeArrayIterator::get_star_target_register(iterator).index();
        if method_register == promise_register {
            return false;
        }
        // Now we step over multiple instructions creating the arguments for the
        // method.
        loop {
            BytecodeArrayIterator::advance(iterator);
            if BytecodeArrayIterator::done(iterator) {
                return false;
            }
            let bytecode = BytecodeArrayIterator::current_bytecode(iterator);
            if matches!(bytecode, Bytecode::CallProperty1 | Bytecode::CallProperty2) {
                // This is a call property call of the right size, but is it a call of
                // the method and on the promise?
                if BytecodeArrayIterator::get_register_operand(iterator, 0).index() == method_register
                    && BytecodeArrayIterator::get_register_operand(iterator, 1).index() == promise_register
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

pub unsafe fn calls_catch_method(iterator: *const StackFrameSummaryIterator) -> bool {
    if !StackFrame::is_javascript(StackFrameSummaryIterator::frame(iterator)) {
        return false;
    }
    if FrameSummary::is_java_script(StackFrameSummaryIterator::frame_summary(iterator)) {
        let js_summary = FrameSummary::as_java_script(StackFrameSummaryIterator::frame_summary(iterator));
        let mut bytecode_array = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<
            Union<Code, BytecodeArray>,
            TaggedHeapObject,
            Tagged<BytecodeArray>,
            BytecodeArray,
            CastTraitsBytecodeArray,
            (),
        >(
            AbstractCode::to_union_type(JavaScriptFrameSummary::abstract_code(js_summary).arrow().arrow()),
            &raw mut bytecode_array,
        ) {
            if calls_catch_method_isolate(
                StackFrameSummaryIterator::isolate(iterator),
                handle::<Tagged<BytecodeArray>, BytecodeArray>(
                    bytecode_array,
                    StackFrameSummaryIterator::isolate(iterator),
                ),
                JavaScriptFrameSummary::code_offset(js_summary),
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
        this: *mut Self,
        mut rejected_promise: MaybeDirectHandle<JSPromise>,
        callback: *const function<*const __policy_storage, *mut PromiseHandler>,
    ) -> bool {
        let mut is_promise_rejection = false;
        let mut promise = DirectHandle::<JSPromise>::new();
        if rejected_promise.to_handle(&raw mut promise) {
            is_promise_rejection = true;
            // If the promise has reactions, follow them and assume we are done. If
            // it has no reactions, assume promise is returned up the call stack and
            // trace accordingly. If the promise is not pending, it has no reactions
            // and is probably the result of a call to Promise.reject().
            if !matches!(JSPromise::status(promise.arrow().arrow().arrow()), PromiseState::Pending) {
                // Ignore this promise; set to null
                rejected_promise = MaybeDirectHandle::<JSPromise>::new();
            } else if is_smi_object(JSPromise::reactions(promise.arrow().arrow().arrow())) {
                // Also check that there is no outer promise
                let key =
                    DirectHandle::<Symbol>::from_handle(FactoryBase::<Factory>::promise_handled_by_symbol::<Self>(
                        Self::factory(this) as *mut FactoryBase<Factory>,
                    ));
                if !is_js_promise(
                    JSReceiver::get_data_property_isolate(
                        this,
                        DirectHandle::<JSReceiver>::from_direct_handle_js_promise(promise),
                        DirectHandle::<Name>::from_direct_handle_symbol(key),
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
            && matches!(
                Self::top_exception_handler_type(this, TaggedObject::new()),
                ExceptionHandlerType::ExternalTryCatch
            )
        {
            // caught by external
            return true;
        }
        // Search for an exception handler by performing a full walk over the stack.
        {
            rt::object!(iter = StackFrameSummaryIterator::construct(this));
            while !StackFrameSummaryIterator::done(iter) {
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
                            let summary = StackFrameSummaryIterator::frame_summary(iter);
                            if is_promise_rejection && FrameSummary::is_java_script(summary) {
                                // If the catch happens in an async function, assume it will
                                // await this promise. Alternately, if the code will call .catch,
                                // assume it is on this promise.
                                caught = is_async_function(SharedFunctionInfo::kind(
                                    JSFunction::shared(
                                        JavaScriptFrameSummary::function(FrameSummary::as_java_script(
                                            StackFrameSummaryIterator::frame_summary(iter),
                                        ))
                                        .arrow()
                                        .arrow(),
                                    )
                                    .arrow(),
                                )) || calls_catch_method(iter);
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
                if StackFrame::is_javascript(StackFrameSummaryIterator::frame(iter)) {
                    let mut debuggable = false;
                    let summary = StackFrameSummaryIterator::frame_summary(iter);
                    if FrameSummary::is_java_script(summary) {
                        let info = JSFunction::shared(
                            JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary)).arrow().arrow(),
                        );
                        if SharedFunctionInfo::is_subject_to_debugging(info.arrow()) {
                            function::<*const __policy_storage, *mut PromiseHandler>::call(
                                callback,
                                PromiseHandler { function_info: info, async_: false },
                            );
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
                StackFrameSummaryIterator::advance(iter);
            }
        }
        if rejected_promise.is_null() {
            // Now follow promises if this is a promise reaction job.
            rejected_promise = try_get_current_task_promise(this);
        }
        if rejected_promise.to_handle(&raw mut promise) {
            return walk_promise_tree_internal(this, promise, callback);
        }
        // Nothing caught.
        false
    }

    pub unsafe fn set_capture_stack_trace_for_uncaught_exceptions(
        this: *mut Self,
        capture: bool,
        frame_limit: i32,
        options: StackTraceOptions,
    ) {
        (*this).capture_stack_trace_for_uncaught_exceptions = capture;
        (*this).stack_trace_for_uncaught_exceptions_frame_limit = frame_limit;
        (*this).stack_trace_for_uncaught_exceptions_options = options;
    }

    pub unsafe fn get_capture_stack_trace_for_uncaught_exceptions(this: *const Self) -> bool {
        (*this).capture_stack_trace_for_uncaught_exceptions
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_abort_on_uncaught_exception_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate) -> bool>,
    ) {
        (*this).abort_on_uncaught_exception_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_conditional_features(this: *mut Self, context: DirectHandle<NativeContext>) {
        let global = direct_handle_tagged::<Tagged<JSGlobalObject>, JSGlobalObject>(
            NativeContext::global_object(context.arrow().arrow().arrow()),
            this,
        );
        // If some fuzzer decided to make the global object non-extensible, then
        // we can't install any features (and would CHECK-fail if we tried).
        if !Map::is_extensible(HeapObject::map(global.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            return;
        }
        let sab_name = DirectHandle::<crate::src::objects::string::String>::from_handle_internalized_string(
            FactoryBase::<Factory>::shared_array_buffer_string::<Self>(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        if Self::is_shared_array_buffer_constructor_enabled(this, context) {
            if !JSObject::has_real_named_property(
                this,
                DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
                DirectHandle::<Name>::from_direct_handle(sab_name),
            )
            .from_maybe(&true)
            {
                JSObject::add_property(
                    this,
                    DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
                    DirectHandle::<Name>::from_handle_internalized_string(
                        FactoryBase::<Factory>::shared_array_buffer_string::<Self>(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                    DirectHandle::<Object>::from_handle_js_function(Self::shared_array_buffer_fun(this)),
                    DONT_ENUM,
                );
            }
        }
    }

    pub unsafe fn is_shared_array_buffer_constructor_enabled(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
    ) -> bool {
        if !V8_FLAGS.enable_sharedarraybuffer_per_context.to_bool() {
            return true;
        }
        if Self::sharedarraybuffer_constructor_enabled_callback(this).is_some() {
            let api_context = Utils::to_local_native_context(context);
            return rt::known(Self::sharedarraybuffer_constructor_enabled_callback(this))(rt::same_bytes(api_context));
        }
        false
    }

    pub unsafe fn is_wasm_custom_descriptors_enabled(this: *mut Self, context: DirectHandle<NativeContext>) -> bool {
        if !V8_FLAGS.wasm_custom_descriptors_permitted.to_bool() {
            return false;
        }
        let callback = Self::wasm_custom_descriptors_enabled_callback(this);
        if callback.is_some() {
            let api_context = Utils::to_local_native_context(context);
            if rt::known(callback)(rt::same_bytes(api_context)) {
                return true;
            }
        }
        V8_FLAGS.wasm_custom_descriptors.to_bool()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_incumbent_context_slow(this: *mut Self) -> DirectHandle<NativeContext> {
        rt::local!(it = JavaScriptStackFrameIterator::construct(this));
        // 1st candidate: most-recently-entered author function's context
        // if it's newer than the last Context::BackupIncumbentScope entry.
        //
        // NOTE: This code assumes that the stack grows downward. Compare against
        // fp() rather than sp(), because sp() is NULL_ADDRESS on reconstructed
        // Fast C API caller frames whereas fp() is valid and BackupIncumbentScope
        // always resides outside JS frames.
        let top_backup_incumbent: usize = if !Self::top_backup_incumbent_scope(this).is_null() {
            BackupIncumbentScope::js_stack_comparable_address_private(Self::top_backup_incumbent_scope(this))
        } else {
            0
        };
        if !JavaScriptStackFrameIterator::done(it)
            && (top_backup_incumbent == 0
                || StackFrame::fp(JavaScriptStackFrameIterator::frame(it) as *const StackFrame) < top_backup_incumbent)
        {
            let context = cast::<TaggedObject, Tagged<contexts::Context>, contexts::Context, Object>(
                JavaScriptFrame::context(JavaScriptStackFrameIterator::frame(it)),
            );
            // If the topmost_script_having_context is set then it must be correct.
            return DirectHandle::with_object(contexts::Context::native_context(context.arrow()), this);
        }
        // 2nd candidate: the last Context::Scope's incumbent context if any.
        if !Self::top_backup_incumbent_scope(this).is_null() {
            let incumbent_context = (*Self::top_backup_incumbent_scope(this)).backup_incumbent_context;
            return Utils::open_direct_handle_context(Local::<Context>::deref(&raw const incumbent_context));
        }
        // Last candidate: the entered context or microtask context.
        // Given that there is no other author function is running, there must be
        // no cross-context function running, then the incumbent realm must match
        // the entry realm.
        let entered_context = v8_isolate::Isolate::get_entered_or_microtask_context(this as *mut v8_isolate::Isolate);
        Utils::open_direct_handle_context(Local::<Context>::deref(&raw const entered_context))
    }

    pub unsafe fn archive_thread(this: *mut Self, to: *mut i8) -> *mut i8 {
        mem_copy(
            to as *mut rt::c_void,
            Self::thread_local_top_mut(this) as *const rt::c_void,
            size_of::<ThreadLocalTop>(),
        );
        to.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn restore_thread(this: *mut Self, from: *mut i8) -> *mut i8 {
        mem_copy(
            Self::thread_local_top_mut(this) as *mut rt::c_void,
            from as *const rt::c_void,
            size_of::<ThreadLocalTop>(),
        );
        from.add(size_of::<ThreadLocalTop>())
    }

    pub unsafe fn release_shared_ptrs(this: *mut Self) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).managed_ptr_destructors_mutex));
        let delete_pointers = move |list: *mut *mut ManagedPtrDestructor| {
            while !(*list).is_null() {
                let mut l = *list;
                let mut n: *mut ManagedPtrDestructor = std::ptr::null_mut::<ManagedPtrDestructor>();
                *list = std::ptr::null_mut::<ManagedPtrDestructor>();
                while !l.is_null() {
                    ExternalMemoryAccounter::decrease(
                        &raw mut (*l).base as *mut ExternalMemoryAccounter,
                        this as *mut v8_isolate::Isolate,
                        (*l).estimated_size,
                    );
                    rt::known((*l).destructor)((*l).shared_ptr_ptr);
                    n = (*l).next;
                    if !l.is_null() {
                        ManagedPtrDestructor::destroy(l);
                        Malloced::operator_delete(l as *mut rt::c_void);
                    }
                    l = n;
                }
            }
        };
        delete_pointers(&raw mut (*this).managed_ptr_destructors_head);
        if Self::is_shared_space_isolate(this) {
            delete_pointers(&raw mut (*this).shared_managed_ptr_destructors_head);
        }
    }

    pub unsafe fn is_builtin_table_handle_location(this: *mut Self, handle_location: *mut usize) -> bool {
        let location = FullObjectSlot::with_ptr_ptr(handle_location);
        let first_root = FullObjectSlot::with_ptr_ptr(Self::builtin_table(this));
        let last_root = first_root.base.add(crate::builtin_definitions::COUNT as u32);
        if location.base.ge(last_root.base) {
            return false;
        }
        if location.base.lt(first_root.base) {
            return false;
        }
        true
    }

    /// Register a finalizer to be called at isolate teardown.
    pub unsafe fn register_managed_ptr_destructor(this: *mut Self, destructor: *mut ManagedPtrDestructor) {
        if *SharedFlag::to_bool(&raw const (*destructor).shared) && !Self::is_shared_space_isolate(this) {
            Self::register_managed_ptr_destructor(Self::shared_space_isolate(this), destructor);
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).managed_ptr_destructors_mutex));
        let list: *mut *mut ManagedPtrDestructor = if *SharedFlag::to_bool(&raw const (*destructor).shared) {
            &raw mut (*this).shared_managed_ptr_destructors_head
        } else {
            &raw mut (*this).managed_ptr_destructors_head
        };
        if !(*list).is_null() {
            (**list).prev = destructor;
        }
        (*destructor).next = *list;
        *list = destructor;
    }

    /// Removes a previously-registered shared object finalizer.
    pub unsafe fn unregister_managed_ptr_destructor(this: *mut Self, destructor: *mut ManagedPtrDestructor) {
        if *SharedFlag::to_bool(&raw const (*destructor).shared) && !Self::is_shared_space_isolate(this) {
            Self::unregister_managed_ptr_destructor(Self::shared_space_isolate(this), destructor);
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).managed_ptr_destructors_mutex));
        if !(*destructor).prev.is_null() {
            (*(*destructor).prev).next = (*destructor).next;
        } else {
            let list: *mut *mut ManagedPtrDestructor = if *SharedFlag::to_bool(&raw const (*destructor).shared) {
                &raw mut (*this).shared_managed_ptr_destructors_head
            } else {
                &raw mut (*this).managed_ptr_destructors_head
            };
            *list = (*destructor).next;
        }
        if !(*destructor).next.is_null() {
            (*(*destructor).next).prev = (*destructor).prev;
        }
        (*destructor).prev = std::ptr::null_mut::<ManagedPtrDestructor>();
        (*destructor).next = std::ptr::null_mut::<ManagedPtrDestructor>();
    }

    pub unsafe fn iterate_registers_and_stack_of_simulator(visitor: *mut StackVisitor) {
        let isolate = Self::try_get_current();
        if isolate.is_null() {}
    }

    pub unsafe fn is_on_central_stack_with_addr(this: *mut Self, addr: usize) -> bool {
        let stack = SimulatorStack::get_central_stack_view(this);
        let stack_base = stack.end() as usize;
        if addr > stack_base {
            return false;
        }
        let stack_top = stack.begin() as usize;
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

    pub unsafe fn is_on_central_stack(this: *mut Self) -> bool {
        Self::is_on_central_stack_with_addr(this, get_current_stack_position())
    }

    pub unsafe fn add_shared_wasm_memory(this: *mut Self, memory_object: DirectHandle<WasmMemoryObject>) {
        let mut shared_wasm_memories =
            DirectHandle::<WeakArrayList>::from_handle(Factory::shared_wasm_memories(Self::factory(this)));
        // Avoid adding the same memory object multiple times.
        if WeakArrayList::contains(
            shared_wasm_memories.arrow().arrow().arrow(),
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                WasmMemoryObject,
            >(make_weak::<WasmMemoryObject>(memory_object.deref())),
        ) {
            return;
        }
        shared_wasm_memories = WeakArrayList::append(
            this,
            shared_wasm_memories,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_wasm_memory_object(memory_object)),
            AllocationType::Young,
        );
        Heap::set_shared_wasm_memories(Self::heap_mut(this), shared_wasm_memories.deref());
    }

    /// Centralizes all the shared logic for switching stacks: saving the register
    /// state, updating the active stack, the stack pointer, the stack limit, the
    /// central stack info, ...
    pub unsafe fn switch_stacks_inactive(
        this: *mut Self,
        from: *mut StackMemory,
        to: *mut StackMemory,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        let _cmp = cmp_eq_impl_stack_state((*StackMemory::jmpbuf(from)).state, StackState::Active);
        rt::check!(_cmp, v8_fatal, c"from->jmpbuf()->state == wasm::JumpBuffer::Active");
        let is_resume = StackState::Suspended as i32 == StackState::Suspended as i32;
        (*StackMemory::jmpbuf(from)).state = StackState::Inactive;
        (*StackMemory::jmpbuf(from)).sp = sp;
        (*StackMemory::jmpbuf(from)).fp = fp;
        (*StackMemory::jmpbuf(from)).pc = pc;
        (*StackMemory::jmpbuf(from)).stack_limit = StackGuard::real_jslimit(Self::stack_guard(this)) as *mut rt::c_void;
        (*StackMemory::jmpbuf(from)).is_on_central_stack =
            (*Self::thread_local_top_mut(this)).is_on_central_stack_flag != 0;
        StackMemory::set_contains_only_old_pointers(from, false);
        let _cmp = cmp_eq_impl_stack_state((*StackMemory::jmpbuf(to)).state, StackState::Suspended);
        rt::check!(_cmp, v8_fatal, c"to->jmpbuf()->state == expected_target_state");
        (*StackMemory::jmpbuf(to)).state = StackState::Active;
        IsolateData::set_active_stack(Self::isolate_data_mut(this), to);
        // To resume multiple stacks at once, we have to update the parent of the
        // tail of the list:
        let mut tail = to;
        while !(*StackMemory::jmpbuf(tail)).parent.is_null() {
            tail = (*StackMemory::jmpbuf(tail)).parent;
        }
        (*StackMemory::jmpbuf(tail)).parent = from;
        let limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::set_stack_limit_for_stack_switching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        StackGuard::set_stack_limit_for_stack_switching(Self::stack_guard(this), limit);
        // Update the central stack info.
        if (*StackMemory::jmpbuf(to)).is_on_central_stack {
            (*Self::thread_local_top_mut(this)).is_on_central_stack_flag = true as u8;
            (*Self::thread_local_top_mut(this)).central_stack_sp = StackMemory::central_stack_sp(to);
            (*Self::thread_local_top_mut(this)).central_stack_limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        } else if (*Self::thread_local_top_mut(this)).is_on_central_stack_flag != 0 {
            (*Self::thread_local_top_mut(this)).is_on_central_stack_flag = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                StackMemory::set_central_stack_sp(from, (*Self::thread_local_top_mut(this)).central_stack_sp);
                (*Self::thread_local_top_mut(this)).central_stack_sp = (*StackMemory::jmpbuf(from)).sp;
                (*Self::thread_local_top_mut(this)).central_stack_limit =
                    (*StackMemory::jmpbuf(from)).stack_limit as usize;
            }
        }
    }

    pub unsafe fn switch_stacks_retired(
        this: *mut Self,
        from: *mut StackMemory,
        to: *mut StackMemory,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        let _cmp = cmp_eq_impl_stack_state((*StackMemory::jmpbuf(from)).state, StackState::Active);
        rt::check!(_cmp, v8_fatal, c"from->jmpbuf()->state == wasm::JumpBuffer::Active");
        let is_resume = StackState::Inactive as i32 == StackState::Suspended as i32;
        (*StackMemory::jmpbuf(from)).state = StackState::Retired;
        let _cmp = cmp_eq_impl_stack_state((*StackMemory::jmpbuf(to)).state, StackState::Inactive);
        rt::check!(_cmp, v8_fatal, c"to->jmpbuf()->state == expected_target_state");
        (*StackMemory::jmpbuf(to)).state = StackState::Active;
        IsolateData::set_active_stack(Self::isolate_data_mut(this), to);
        // Return or suspend.
        let mut prev = from;
        let mut skipped = (*StackMemory::jmpbuf(from)).parent;
        while skipped != to {
            // Should have been checked already.
            prev = skipped;
            skipped = (*StackMemory::jmpbuf(skipped)).parent;
        }
        // Clear the parent to mark the end of the suspended stack chain.
        (*StackMemory::jmpbuf(prev)).parent = std::ptr::null_mut::<StackMemory>();
        let limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::set_stack_limit_for_stack_switching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        StackGuard::set_stack_limit_for_stack_switching(Self::stack_guard(this), limit);
        // Update the central stack info.
        if (*StackMemory::jmpbuf(to)).is_on_central_stack {
            (*Self::thread_local_top_mut(this)).is_on_central_stack_flag = true as u8;
            (*Self::thread_local_top_mut(this)).central_stack_sp = StackMemory::central_stack_sp(to);
            (*Self::thread_local_top_mut(this)).central_stack_limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        } else if (*Self::thread_local_top_mut(this)).is_on_central_stack_flag != 0 {
            (*Self::thread_local_top_mut(this)).is_on_central_stack_flag = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                StackMemory::set_central_stack_sp(from, (*Self::thread_local_top_mut(this)).central_stack_sp);
                (*Self::thread_local_top_mut(this)).central_stack_sp = (*StackMemory::jmpbuf(from)).sp;
                (*Self::thread_local_top_mut(this)).central_stack_limit =
                    (*StackMemory::jmpbuf(from)).stack_limit as usize;
            }
        }
    }

    pub unsafe fn switch_stacks_suspended(
        this: *mut Self,
        from: *mut StackMemory,
        to: *mut StackMemory,
        sp: usize,
        fp: usize,
        pc: usize,
    ) {
        let _cmp = cmp_eq_impl_stack_state((*StackMemory::jmpbuf(from)).state, StackState::Active);
        rt::check!(_cmp, v8_fatal, c"from->jmpbuf()->state == wasm::JumpBuffer::Active");
        let is_resume = StackState::Inactive as i32 == StackState::Suspended as i32;
        (*StackMemory::jmpbuf(from)).state = StackState::Suspended;
        (*StackMemory::jmpbuf(from)).sp = sp;
        (*StackMemory::jmpbuf(from)).fp = fp;
        (*StackMemory::jmpbuf(from)).pc = pc;
        (*StackMemory::jmpbuf(from)).stack_limit = StackGuard::real_jslimit(Self::stack_guard(this)) as *mut rt::c_void;
        (*StackMemory::jmpbuf(from)).is_on_central_stack =
            (*Self::thread_local_top_mut(this)).is_on_central_stack_flag != 0;
        StackMemory::set_contains_only_old_pointers(from, false);
        let _cmp = cmp_eq_impl_stack_state((*StackMemory::jmpbuf(to)).state, StackState::Inactive);
        rt::check!(_cmp, v8_fatal, c"to->jmpbuf()->state == expected_target_state");
        (*StackMemory::jmpbuf(to)).state = StackState::Active;
        IsolateData::set_active_stack(Self::isolate_data_mut(this), to);
        // Return or suspend.
        let mut prev = from;
        let mut skipped = (*StackMemory::jmpbuf(from)).parent;
        while skipped != to {
            // Should have been checked already.
            prev = skipped;
            skipped = (*StackMemory::jmpbuf(skipped)).parent;
        }
        // Clear the parent to mark the end of the suspended stack chain.
        (*StackMemory::jmpbuf(prev)).parent = std::ptr::null_mut::<StackMemory>();
        let limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        // Synchronize the stack limit with the active continuation for
        // stack-switching. This can be done before or after changing the stack
        // pointer itself, as long as we update both before the next stack check.
        // {StackGuard::set_stack_limit_for_stack_switching} doesn't update the value of
        // the jslimit if it contains a sentinel value, and it is also thread-safe. So
        // if an interrupt is requested before, during or after this call, it will be
        // preserved and handled at the next stack check.
        StackGuard::set_stack_limit_for_stack_switching(Self::stack_guard(this), limit);
        // Update the central stack info.
        if (*StackMemory::jmpbuf(to)).is_on_central_stack {
            (*Self::thread_local_top_mut(this)).is_on_central_stack_flag = true as u8;
            (*Self::thread_local_top_mut(this)).central_stack_sp = StackMemory::central_stack_sp(to);
            (*Self::thread_local_top_mut(this)).central_stack_limit = (*StackMemory::jmpbuf(to)).stack_limit as usize;
        } else if (*Self::thread_local_top_mut(this)).is_on_central_stack_flag != 0 {
            (*Self::thread_local_top_mut(this)).is_on_central_stack_flag = false as u8;
            if is_resume {
                // Record the current central stack SP, we will switch back to it for
                // non-wasm calls. Save the previous value to restore it when we return to
                // this stack.
                StackMemory::set_central_stack_sp(from, (*Self::thread_local_top_mut(this)).central_stack_sp);
                (*Self::thread_local_top_mut(this)).central_stack_sp = (*StackMemory::jmpbuf(from)).sp;
                (*Self::thread_local_top_mut(this)).central_stack_limit =
                    (*StackMemory::jmpbuf(from)).stack_limit as usize;
            }
        }
    }

    /// Retires {stack}, to be called when returning or throwing from this
    /// stack.
    /// This updates the {StackMemory} state, removes it from the global
    /// {wasm_stacks} vector and clears the EPT entry of the {WasmStackObject}.
    /// This does not update the {ActiveContinuation} root or the stack limit.
    pub unsafe fn retire_wasm_stack(this: *mut Self, stack: *mut StackMemory) {
        // Clear the owning {WasmStackObject}'s external pointer to prevent a UAF.

        ManagedResource::clear_external_pointer_table_entry(stack as *mut ManagedResource);
        let index = StackMemory::index(stack);
        // We can only return from a stack that was still in the global list.
        rt::scoped!(unique_ptr<StackMemory, default_delete<StackMemory>>, stack_ptr = unique_ptr::<StackMemory, default_delete<StackMemory>>::new_move(VectorStackMemory::index_mut(Self::wasm_stacks(this), index)));
        if index != VectorStackMemory::size(Self::wasm_stacks(this)).wrapping_sub(1) {
            unique_ptr::<StackMemory, default_delete<StackMemory>>::assign_move_unique_ptr_4::<Malloced>(
                VectorStackMemory::index_mut(Self::wasm_stacks(this), index),
                VectorStackMemory::back_mut(Self::wasm_stacks(this)),
            );
            StackMemory::set_index((*VectorStackMemory::index_mut(Self::wasm_stacks(this), index)).arrow(), index);
        }
        VectorStackMemory::pop_back_stack_memory(Self::wasm_stacks(this));
        StackPool::add(
            Self::stack_pool(this),
            unique_ptr::<StackMemory, default_delete<StackMemory>>::new_move(&raw mut stack_ptr),
        );
    }

    pub unsafe fn new_wasm_orphaned_global_handle(this: *mut Self) -> *mut WasmOrphanedGlobalHandle {
        WasmEngine::new_orphaned_global_handle(&raw mut (*this).wasm_orphaned_handle)
    }
}

impl PerIsolateThreadData {
    pub unsafe fn destroy(this: *mut Self) {}
}

impl ThreadDataTable {
    pub unsafe fn lookup(this: *mut Self, thread_id: ThreadId) -> *mut PerIsolateThreadData {
        let t = UnorderedMapPerIsolateThreadData::find_mut(&raw mut (*this).table, &raw const thread_id);
        if unordered_map::eq::<ThreadId, *mut PerIsolateThreadData>(
            t,
            UnorderedMapPerIsolateThreadData::end_mut(&raw mut (*this).table),
        ) {
            return std::ptr::null_mut::<PerIsolateThreadData>();
        }
        (*t.arrow()).second
    }

    pub unsafe fn insert(this: *mut Self, data: *mut PerIsolateThreadData) {
        let inserted = UnorderedMapPerIsolateThreadData::insert_x::<pair<ThreadId, *mut PerIsolateThreadData>>(
            &raw mut (*this).table,
            &mut make_pair::<ThreadId, *mut PerIsolateThreadData>((*data).thread_id, data),
        )
        .second;
        check!(inserted, c"inserted");
    }

    pub unsafe fn remove(this: *mut Self, data: *mut PerIsolateThreadData) {
        UnorderedMapPerIsolateThreadData::erase_k(&raw mut (*this).table, &raw const (*data).thread_id);
        if !data.is_null() {
            PerIsolateThreadData::destroy(data);
            rt::operator_delete(data as *mut rt::c_void);
        }
    }

    pub unsafe fn remove_all_threads(this: *mut Self) {
        let mut begin = UnorderedMapPerIsolateThreadData::begin_mut(&raw mut (*this).table);
        let end = UnorderedMapPerIsolateThreadData::end_mut(&raw mut (*this).table);
        while !unordered_map::eq::<ThreadId, *mut PerIsolateThreadData>(begin, end) {
            let x = begin.deref();
            if !(*x).second.is_null() {
                PerIsolateThreadData::destroy((*x).second);
                rt::operator_delete((*x).second as *mut rt::c_void);
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodePerIsolateThreadData>>::inc(&raw mut begin);
        }
        UnorderedMapPerIsolateThreadData::clear_2(&raw mut (*this).table);
    }
}

impl Isolate {
    /// Creates Isolate object. Must be used instead of constructing Isolate with
    /// new operator.
    pub unsafe fn make() -> *mut Self { Self::make_with_group(IsolateGroup::acquire_default()) }

    pub unsafe fn make_with_group(group: *mut IsolateGroup) -> *mut Self { Self::allocate(group) }

    pub unsafe fn allocate(group: *mut IsolateGroup) -> *mut Self {
        // v8::V8::Initialize() must be called before creating any isolates.
        // Allocate Isolate itself on C++ heap, ensuring page alignment.
        let isolate_ptr = aligned_alloc(size_of::<Self>(), MINIMUM_OS_PAGE_SIZE as usize);
        // IsolateAllocator manages the virtual memory resources for the Isolate.
        let isolate = isolate_ptr as *mut Self;
        Self::construct(isolate, group);
        isolate
    }

    /// A convenience helper that deinitializes and frees the isolate.
    pub unsafe fn delete(isolate: *mut Self) {
        Self::deinitialize(isolate);
        Self::free(isolate);
    }

    /// Deinitialize Isolate object. Must be used instead of delete operator.
    /// Destroys the non-default isolates. Sets default isolate into
    /// "has_been_disposed" state rather then destroying, for legacy API reasons.
    /// Another Free() call must be done after the isolate is deinitialized.
    /// This gives the embedder a chance to clean up before the address is released
    /// (which maybe reused in the next allocation).
    pub unsafe fn deinitialize(isolate: *mut Self) {
        // v8::V8::Dispose() must only be called after deleting all isolates.
        // Temporarily set this isolate as current so that various parts of
        // the isolate can access it in their destructors without having a
        // direct pointer. We don't use Enter/Exit here to avoid
        // initializing the thread data.
        let saved_data = Self::current_per_isolate_thread_data();
        let saved_isolate = Self::try_get_current();
        Self::set_isolate_thread_locals(isolate, std::ptr::null_mut::<PerIsolateThreadData>());
        Self::set_thread_id(isolate, ThreadId::current());
        Heap::set_stack_start(Self::heap_mut(isolate));
        Self::deinit(isolate);
        let group = Self::isolate_group(isolate);
        Self::destroy(isolate);
        // Only release the group once all other Isolate members have been destroyed.
        IsolateGroup::release(group);
        // Restore the previous current isolate.
        Self::set_isolate_thread_locals(saved_isolate, saved_data);
    }

    /// Frees the address of the isolate. Must be called after deinitialize().
    pub unsafe fn free(isolate: *mut Self) {
        // Free the memory allocated for the Isolate.
        aligned_free(isolate as *mut rt::c_void);
    }

    pub unsafe fn set_up_from_read_only_artifacts(this: *mut Self, artifacts: *mut ReadOnlyArtifacts) {
        let id = ReadOnlyArtifacts::initial_next_unique_sfi_id(artifacts) as i32;
        Self::initialize_next_unique_sfi_id(this, id as u32);
        (*this).read_only_heap = ReadOnlyArtifacts::read_only_heap(artifacts);
        Heap::set_up_from_read_only_heap(&raw mut (*this).heap, (*this).read_only_heap);
    }

    /// Page allocator that must be used for allocating V8 heap pages.
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator {
        IsolateGroup::page_allocator(Self::isolate_group(this))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(this: *mut Self, isolate_group: *mut IsolateGroup) {
        IsolateData::construct(&raw mut (*this).isolate_data, this, isolate_group);
        (*this).is_shared_space_isolate = false;
        (*this).isolate_group = isolate_group;
        Heap::construct(&raw mut (*this).heap);
        (*this).read_only_heap = std::ptr::null_mut::<ReadOnlyHeap>();
        (*this).string_table = unique_ptr::<StringTable, default_delete<StringTable>>::new();
        (*this).string_forwarding_table =
            unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::new();
        (*this).id =
            AtomicBaseTrue::<i32>::fetch_add(ISOLATE_COUNTER.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_RELAXED);
        (*this).entry_stack = AtomicPtr::<*mut EntryStackItem>::from_d(std::ptr::null_mut::<EntryStackItem>());
        (*this).stack_trace_nesting_level = 0;
        (*this).was_locker_ever_used = AtomicBool::from_d(false);
        (*this).incomplete_message = std::ptr::null_mut::<StringStream>();
        (*this).bootstrapper = std::ptr::null_mut::<Bootstrapper>();
        (*this).tiering_manager = std::ptr::null_mut::<TieringManager>();
        (*this).compilation_cache = std::ptr::null_mut::<CompilationCache>();
        (*this).async_counters = <shared_ptr<Counters>>::new();
        RecursiveMutex::construct(&raw mut (*this).break_access);
        Mutex::construct(&raw mut (*this).feedback_vector_access);
        Mutex::construct(&raw mut (*this).internalized_string_access);
        Mutex::construct(&raw mut (*this).full_transition_array_access);
        Mutex::construct(&raw mut (*this).shared_function_info_access);
        Mutex::construct(&raw mut (*this).map_updater_access);
        Mutex::construct(&raw mut (*this).boilerplate_migration_access);
        (*this).v8_file_logger = std::ptr::null_mut::<V8FileLogger>();
        (*this).load_stub_cache = std::ptr::null_mut::<StubCache>();
        (*this).store_stub_cache = std::ptr::null_mut::<StubCache>();
        (*this).define_own_stub_cache = std::ptr::null_mut::<StubCache>();
        (*this).has_stub_cache = std::ptr::null_mut::<StubCache>();
        (*this).current_deoptimizer = std::ptr::null_mut::<Deoptimizer>();
        (*this).deoptimizer_lazy_throw = false;
        (*this).materialized_object_store = std::ptr::null_mut::<MaterializedObjectStore>();
        (*this).capture_stack_trace_for_uncaught_exceptions = false;
        (*this).stack_trace_for_uncaught_exceptions_frame_limit = 0;
        (*this).stack_trace_for_uncaught_exceptions_options = StackTrace::OVERVIEW;
        (*this).descriptor_lookup_cache = std::ptr::null_mut::<DescriptorLookupCache>();
        (*this).unicode_cache = std::ptr::null_mut::<UnicodeCache>();
        let p = rt::operator_new(size_of::<TracingAccountingAllocator>()) as *mut TracingAccountingAllocator;
        TracingAccountingAllocator::construct(p, this);
        (*this).allocator = p as *mut AccountingAllocator;
        (*this).inner_pointer_to_code_cache = std::ptr::null_mut::<InnerPointerToCodeCache>();
        (*this).global_handles = std::ptr::null_mut::<GlobalHandles>();
        TracedHandles::construct(&raw mut (*this).traced_handles, this);
        (*this).eternal_handles = std::ptr::null_mut::<EternalHandles>();
        (*this).thread_manager = std::ptr::null_mut::<ThreadManager>();
        (*this).bigint_processor = std::ptr::null_mut::<Processor>();
        (*this).runtime_state = RuntimeState::new();
        (*this).builtins = Builtins::new(this);
        (*this).builtins_effects_analyzer = std::ptr::null_mut::<BuiltinsEffectsAnalyzer>();
        (*this).setup_delegate = std::ptr::null_mut::<SetupIsolateDelegate>();
        (*this).num_active_deserializers = atomic::<i32, AtomicBaseTrue<i32>>::new();
        (*this).regexp_stack = std::ptr::null_mut::<Stack>();
        (*this).regexp_indices = vector::<i32, allocator<i32>>::new();
        (*this).active_dynamic_regexp_result_vectors = UnorderedSetI32Ptr::new();
        (*this).date_cache = std::ptr::null_mut::<DateCache>();
        (*this).random_number_generator = std::ptr::null_mut::<RandomNumberGenerator>();
        (*this).fuzzer_rng = std::ptr::null_mut::<RandomNumberGenerator>();
        (*this).release_cpp_heap_callback = None;
        (*this).promise_hook = None;
        (*this).host_import_module_dynamically_callback = None;
        (*this).host_import_module_with_phase_dynamically_callback = None;
        (*this).code_coverage_mode = AtomicCoverageMode::from_d(CoverageMode::BestEffort);
        (*this).battery_saver_mode_enabled = AtomicBool::from_d(false);
        (*this).memory_saver_mode_enabled = AtomicBool::from_d(false);
        (*this).context_slot_not_assigned_is_unreliable = AtomicBool::from_d(false);
        (*this).host_initialize_import_meta_object_callback = None;
        (*this).host_create_shadow_realm_context_callback = None;
        (*this).default_locale = string::new();
        rt::construct_array(
            &raw mut (*this).icu_object_cache as *mut ICUObjectCacheEntry,
            rt::len(&raw const (*this).icu_object_cache),
            |e_2| *e_2 = ICUObjectCacheEntry::new(),
        );
        (*this).serializer_enabled = false;
        (*this).has_fatal_error = false;
        (*this).initialized_from_snapshot = false;
        (*this).is_short_builtin_calls_enabled = false;
        (*this).priority = AtomicIsolatePriority::from_d(IsolatePriority::UserBlocking);
        (*this).owns_shareable_data = true;
        (*this).log_object_relocation = false;
        (*this).code_cage_base = 0;
        (*this).time_millis_at_init = 0.0;
        (*this).debug = std::ptr::null_mut::<Debug>();
        let p_2 = rt::operator_new(size_of::<Logger>()) as *mut Logger;
        *p_2 = rt::zeroed!(Logger);
        Logger::construct(p_2);
        (*this).logger = p_2;
        (*this).ast_string_constants = std::ptr::null::<AstStringConstants>();
        (*this).interpreter = std::ptr::null_mut::<Interpreter>();
        (*this).compiler_cache = std::ptr::null_mut::<PerIsolateCompilerCache>();
        (*this).compiler_zone = std::ptr::null_mut::<Zone>();
        (*this).lazy_compile_dispatcher =
            unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::new();
        (*this).baseline_batch_compiler = std::ptr::null_mut::<BaselineBatchCompiler>();
        (*this).maglev_concurrent_dispatcher = std::ptr::null_mut::<MaglevConcurrentDispatcher>();
        (*this).api_interrupts_queue = QueueFn::new();
        (*this).api_interrupt_depth = 0;
        (*this).string_stream_current_security_token = TaggedObject::new();
        (*this).default_microtask_queue =
            BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_366_VALUE.p(),
            }));
        (*this).microtask_queues = VectorMicrotaskQueue::new();
        (*this).detailed_source_positions_for_profiling = V8_FLAGS.detailed_line_info.to_bool();
        (*this).preprocessing_exception = false;
        (*this).optimizing_compile_dispatcher = std::ptr::null_mut::<OptimizingCompileDispatcher>();
        let p_3 = rt::operator_new(size_of::<PersistentHandlesList>()) as *mut PersistentHandlesList;
        PersistentHandlesList::construct(p_3);
        (*this).persistent_handles_list =
            unique_ptr::<PersistentHandlesList, default_delete<PersistentHandlesList>>::with_p(p_3);
        (*this).force_slow_path = false;
        (*this).enable_ro_allocation_for_snapshot = false;
        (*this).initialized = false;
        (*this).jitless = V8_FLAGS.jitless.to_bool();
        (*this).next_optimization_id = atomic::<i32, AtomicBaseTrue<i32>>::from_d(0);
        (*this).next_unique_sfi_id = atomic::<u32, AtomicBaseTrue<u32>>::from_d(0);
        (*this).next_module_async_evaluation_ordinal = SourceTextModule::FIRST_ASYNC_EVALUATION_ORDINAL;
        (*this).before_call_entered_callbacks = vector::<
            Option<unsafe fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
        >::new();
        (*this).call_completed_callbacks = vector::<
            Option<unsafe fn(*mut v8_isolate::Isolate)>,
            allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
        >::new();
        (*this).use_counter_callback = None;
        (*this).turbo_statistics = <shared_ptr<CompilationStatistics>>::new();
        (*this).maglev_statistics = <shared_ptr<CompilationStatistics>>::new();
        (*this).metrics_recorder = <shared_ptr<Recorder>>::new();
        (*this).last_recorder_context_id = 0;
        (*this).recorder_context_id_map = UnorderedMapContext::new();
        (*this).last_long_task_stats_counter = 0;
        (*this).long_task_stats = LongTaskStats::new();
        (*this).startup_object_cache = vector::<TaggedObject, allocator<TaggedObject>>::new();
        (*this).shared_heap_object_cache = vector::<TaggedObject, allocator<TaggedObject>>::new();
        (*this).builtins_constants_table_builder = std::ptr::null_mut::<BuiltinsConstantsTableBuilder>();
        (*this).embedded_blob_code = std::ptr::null::<u8>();
        (*this).embedded_blob_code_size = 0;
        (*this).embedded_blob_data = std::ptr::null::<u8>();
        (*this).embedded_blob_data_size = 0;
        (*this).array_buffer_allocator = std::ptr::null_mut::<ArrayBufferAllocator>();
        (*this).array_buffer_allocator_shared = <shared_ptr<ArrayBufferAllocator>>::new();
        (*this).array_buffer_max_size = 0;
        (*this).task_runner = <shared_ptr<TaskRunner>>::new();
        FutexWaitListNode::construct(&raw mut (*this).futex_wait_list_node);
        let p_4 = rt::operator_new(size_of::<CancelableTaskManager>()) as *mut CancelableTaskManager;
        CancelableTaskManager::construct(p_4);
        (*this).cancelable_task_manager = p_4;
        (*this).console_delegate =
            BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::new(SourceLocation::current(source_location {
                __ptr: SOURCE_LOCATION_IMPL_366_VALUE.p(),
            }));
        (*this).async_event_delegate = std::ptr::null_mut::<AsyncEventDelegate>();
        (*this).promise_hook_flags = 0;
        (*this).current_async_task_id = 0;
        (*this).main_thread_local_isolate = unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::new();
        (*this).abort_on_uncaught_exception_callback = None;
        (*this).allow_atomics_wait = true;
        Mutex::construct(&raw mut (*this).managed_ptr_destructors_mutex);
        (*this).managed_ptr_destructors_head = std::ptr::null_mut::<ManagedPtrDestructor>();
        (*this).shared_managed_ptr_destructors_head = std::ptr::null_mut::<ManagedPtrDestructor>();
        (*this).elements_deletion_counter = 0;
        (*this).tracing_cpu_profiler =
            unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::new();
        (*this).embedded_file_writer = std::ptr::null_mut::<EmbeddedFileWriterInterface>();
        (*this).prepare_stack_trace_callback = None;
        Mutex::construct(&raw mut (*this).thread_data_table_mutex);
        (*this).thread_data_table = ThreadDataTable::new();
        (*this).shared_space_isolate = optional::<*mut Self>::new_2();
        (*this).shared_external_pointer_space = std::ptr::null_mut::<ExternalPointerTableSpace>();
        (*this).shared_trusted_pointer_space =
            std::ptr::null_mut::<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>();
        (*this).global_safepoint_prev_client_isolate = std::ptr::null_mut::<Self>();
        (*this).global_safepoint_next_client_isolate = std::ptr::null_mut::<Self>();
        (*this).code_pages =
            AtomicPtr::<*mut vector<MemoryRange, allocator<MemoryRange>>>::from_d(std::ptr::null_mut::<
                vector<MemoryRange, allocator<MemoryRange>>,
            >());
        (*this).code_pages_buffer1 = vector::<MemoryRange, allocator<MemoryRange>>::new();
        (*this).code_pages_buffer2 = vector::<MemoryRange, allocator<MemoryRange>>::new();
        Mutex::construct(&raw mut (*this).code_pages_mutex);
        (*this).stack_size = V8_FLAGS.stack_size.to_i32().wrapping_mul(KB) as usize;
        Mutex::construct(&raw mut (*this).wasm_shared_canonical_types_mutex);
        (*this).wasm_code_look_up_cache = std::ptr::null_mut::<WasmCodeLookupCache>();
        (*this).wasm_stacks = VectorStackMemory::new();
        (*this).wasm_orphaned_handle = std::ptr::null_mut::<WasmOrphanedGlobalHandle>();
        (*this).stack_pool = StackPool::new();
        (*this).allocate_crash_key_string_callback = function_4::<*const i8, i32, *mut rt::c_void>::new();
        (*this).set_crash_key_string_callback =
            function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::new();
        (*this).wasm_revec_verifier_for_test = std::ptr::null_mut::<WasmRevecVerifier>();
        (*this).is_frozen = false;
        Self::check_isolate_layout(this);
        // ThreadManager is initialized early to support locking an isolate
        // before it is entered.
        let p_5 = rt::operator_new(size_of::<ThreadManager>()) as *mut ThreadManager;
        ThreadManager::construct(p_5, this);
        (*this).thread_manager = p_5;
        HandleScopeData::initialize(Self::handle_scope_data(this));
        (*this).exception_behavior = None;
        (*this).oom_behavior = None;
        (*this).oom_callback_data = std::ptr::null_mut::<rt::c_void>();
        (*this).event_logger = None;
        (*this).modify_code_gen_callback = None;
        (*this).dynamic_script_callback = None;
        (*this).allow_wasm_code_gen_callback = None;
        (*this).wasm_module_callback = None;
        (*this).deprecated_wasm_module_callback = None;
        (*this).wasm_instance_callback = None;
        (*this).deprecated_wasm_instance_callback = None;
        (*this).sharedarraybuffer_constructor_enabled_callback = None;
        (*this).wasm_streaming_callback = None;
        (*this).wasm_async_resolve_promise_callback = Some(default_wasm_async_resolve_promise_callback_plain);
        (*this).wasm_load_source_map_callback = None;
        (*this).wasm_custom_descriptors_enabled_callback = None;
        (*this).is_js_api_wrapper_native_error_callback = None;
        (*this).array_buffer_detach_callback = None;
        (*this).relocatable_top = std::ptr::null_mut::<Relocatable>();
        (*this).string_stream_debug_object_cache = std::ptr::null_mut::<VectorHeapObjectHandle>();
        (*this).string_stream_current_security_token = TaggedObject::new();
        (*this).api_external_references = std::ptr::null::<isize>();
        (*this).external_reference_map = std::ptr::null_mut::<AddressToIndexHashMap>();
        (*this).root_index_map = std::ptr::null_mut::<HeapObjectToIndexHashMap>();
        (*this).code_tracer = std::ptr::null_mut::<CodeTracer>();
        (*this).promise_reject_callback = None;
        (*this).exception_propagation_callback = None;
        (*this).snapshot_blob = std::ptr::null::<StartupData>();
        (*this).code_and_metadata_size = 0;
        (*this).bytecode_and_metadata_size = 0;
        (*this).external_script_source_size = 0;
        (*this).num_cpu_profilers = 0;
        (*this).formatting_stack_trace = false;
        (*this).disable_bytecode_flushing = false;
        (*this).last_console_context_id = 0;
        (*this).inspector = std::ptr::null_mut::<V8Inspector>();
        (*this).node_observer = std::ptr::null_mut::<NodeObserver>();
        (*this).javascript_execution_assert = true;
        (*this).javascript_execution_throws = true;
        (*this).javascript_execution_dump = true;
        (*this).javascript_execution_counter = 0;
        (*this).deoptimization_assert = true;
        (*this).compilation_assert = true;
        (*this).no_exception_assert = true;
        (*this).js_object_modification_assert = true;
        (*this).allow_side_effects_in_interrupt_handler = true;
        (*this).wasm_switch_to_the_central_stack_counter = 0;
        rt::memset_inline(
            &raw mut (*this).jsregexp_static_offsets_vector as *mut rt::c_void,
            0i32,
            size_of::<i32>() * Self::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE as usize,
        );
        rt::memset_inline(
            &raw mut (*this).bad_char_shift_table as *mut rt::c_void,
            0i32,
            size_of::<i32>() * Self::UC16_ALPHABET_SIZE as usize,
        );
        rt::memset_inline(
            &raw mut (*this).good_suffix_shift_table as *mut rt::c_void,
            0i32,
            size_of::<i32>() * (Self::BM_MAX_SHIFT + 1) as usize,
        );
        rt::memset_inline(
            &raw mut (*this).suffix_table as *mut rt::c_void,
            0i32,
            size_of::<i32>() * (Self::BM_MAX_SHIFT + 1) as usize,
        );
        Self::initialize_logging_and_counters(this);
        let p_6 = rt::operator_new(size_of::<Debug>()) as *mut Debug;
        Debug::construct(p_6, this);
        (*this).debug = p_6;
        Self::initialize_default_embedded_blob(this);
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
        if Self::current_embedded_blob_code_size() != 0 && !FlagValues::WASM_JITLESS.to_bool() {
            let landing_pad = Builtins::EmbeddedEntryOf(builtin::WasmTrapHandlerLandingPad);
            set_landing_pad(landing_pad);
        }
    }

    pub unsafe fn check_isolate_layout(this: *mut Self) {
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
            is_aligned(&raw mut (*this).isolate_data as usize, ISOLATE_DATA_ALIGNMENT),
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

    pub unsafe fn clear_serializer_data(this: *mut Self) {
        if !(*this).external_reference_map.is_null() {
            AddressToIndexHashMap::destroy((*this).external_reference_map);
            rt::operator_delete((*this).external_reference_map as *mut rt::c_void);
        }
        (*this).external_reference_map = std::ptr::null_mut::<AddressToIndexHashMap>();
    }

    /// When profiling status changes, call this function to update the single bool
    /// cache.
    pub unsafe fn update_log_object_relocation(this: *mut Self) {
        (*this).log_object_relocation = FlagValues::VERIFY_PREDICTABLE.to_bool()
            || Self::is_logging_code_creation(this)
            || V8FileLogger::is_logging(Self::v8_file_logger(this))
            || (!Heap::heap_profiler(Self::heap_mut(this)).is_null()
                && HeapProfiler::is_tracking_object_moves(Heap::heap_profiler(Self::heap_mut(this))))
            || Heap::has_heap_object_allocation_tracker(Self::heap_mut(this));
    }

    /// Remove dead microtask queues from the list.
    pub unsafe fn compact_microtask_queues(this: *mut Self) {
        VectorMicrotaskQueue::erase_wrap_iter_ptr___wrap_iter(
            &raw mut (*this).microtask_queues,
            __wrap_iter::<*const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>::from_ptr(
                remove_if_compact_microtask_queues_closure(
                    VectorMicrotaskQueue::begin_mut(&raw mut (*this).microtask_queues),
                    VectorMicrotaskQueue::end_mut(&raw mut (*this).microtask_queues),
                    CompactMicrotaskQueuesClosure { _empty: 0 },
                ),
            ),
            __wrap_iter::<*const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>::from_ptr(
                VectorMicrotaskQueue::end_mut(&raw mut (*this).microtask_queues),
            ),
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
    pub unsafe fn call(
        this: *const Self,
        weak_ptr: *const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    ) -> bool {
        !BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::to_bool(weak_ptr)
    }
}

rt::forward!(CompactMicrotaskQueuesClosure as CallWithOpts<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>, bool, 0, (), ()>: call(this: *const Self, weak_ptr: *const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>) -> bool = Self::call);

impl Isolate {
    pub unsafe fn register_microtask_queue(this: *mut Self, queue: *mut MicrotaskQueue) {
        Self::compact_microtask_queues(this);
        {
            rt::temp!(t, BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>);
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::construct_microtask_queue(
                t.p(),
                queue,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_347_VALUE.p() }),
            );
            VectorMicrotaskQueue::push_back_basic_persistent(&raw mut (*this).microtask_queues, t.live());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn deinit(this: *mut Self) {
        // All client isolates should already be detached when the shared heap isolate
        // tears down.
        if Self::is_shared_space_isolate(this) {
            GlobalSafepoint::assert_no_clients_on_tear_down(Self::global_safepoint(this));
        }
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Self::heap_mut(this)));
            LocalHeap::execute_main_thread_while_parked::<DeinitClosure>(
                Self::main_thread_local_heap(this),
                DeinitClosure { safepoint },
            );
        }
        // We start with the heap tear down so that releasing managed objects does
        // not cause a GC.
        Heap::start_tear_down(&raw mut (*this).heap);
        let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Self::heap_mut(this)));
        unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).tracing_cpu_profiler,
            std::ptr::null_mut::<TracingCpuProfilerImpl>(),
        );
        if V8_FLAGS.stress_sampling_allocation_profiler.to_i32() > 0 {
            HeapProfiler::stop_sampling_heap_profiler(Heap::heap_profiler(Self::heap_mut(this)));
        }
        Recorder::notify_isolate_disposal((*this).metrics_recorder.arrow());
        UnorderedMapContext::clear(&raw mut (*this).recorder_context_id_map);
        FutexEmulation::isolate_deinit(this);
        Debug::unload(Self::debug(this));
        WasmEngine::delete_compile_jobs_on_isolate(get_wasm_engine(), this);
        BackingStore::remove_shared_wasm_memory_objects(this);
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::start_tear_down((*this).optimizing_compile_dispatcher);
        }
        if V8_FLAGS.print_deopt_stress.to_bool() {
            print_f_io_file(
                *stdout.p(),
                c"=== Stress deopt counter: %lu\n".as_ptr(),
                rt::va!((*this).isolate_data.stress_deopt_count),
            );
        }
        // We must stop the logger before we tear down other components.
        let sampler = V8FileLogger::sampler((*this).v8_file_logger);
        if !sampler.is_null() && Sampler::is_active(sampler) {
            Sampler::stop(sampler);
        }
        V8FileLogger::stop_profiler_thread((*this).v8_file_logger);
        Self::free_thread_resources(this);
        // Stop concurrent tasks before destroying resources since they might still
        // use those.
        CancelableTaskManager::cancel_and_wait(Self::cancelable_task_manager(this));
        // Delete any remaining regexp::ResultVector instances.
        let mut begin = UnorderedSetI32Ptr::begin_mut(&raw mut (*this).active_dynamic_regexp_result_vectors);
        let end = UnorderedSetI32Ptr::end_mut(&raw mut (*this).active_dynamic_regexp_result_vectors);
        while ne_hash_const_iterator::<*mut i32, *mut i32>(begin, end) {
            let v = *begin.deref();
            if !v.is_null() {
                rt::operator_delete_array(v as *mut rt::c_void);
            }
            __hash_const_iterator::<*mut __hash_node<*mut i32, *mut i32>>::inc(&raw mut begin);
        }
        UnorderedSetI32Ptr::clear_2(&raw mut (*this).active_dynamic_regexp_result_vectors);
        // Cancel all compiler tasks.

        if !(*this).baseline_batch_compiler.is_null() {
            BaselineBatchCompiler::destroy((*this).baseline_batch_compiler);
            rt::operator_delete((*this).baseline_batch_compiler as *mut rt::c_void);
        }
        (*this).baseline_batch_compiler = std::ptr::null_mut::<BaselineBatchCompiler>();
        if !(*this).maglev_concurrent_dispatcher.is_null() {
            MaglevConcurrentDispatcher::destroy((*this).maglev_concurrent_dispatcher);
            rt::operator_delete((*this).maglev_concurrent_dispatcher as *mut rt::c_void);
        }
        (*this).maglev_concurrent_dispatcher = std::ptr::null_mut::<MaglevConcurrentDispatcher>();
        if (*this).lazy_compile_dispatcher.to_bool() {
            LazyCompileDispatcher::abort_all((*this).lazy_compile_dispatcher.arrow());
            unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::reset::<()>(
                &raw mut (*this).lazy_compile_dispatcher,
                std::ptr::null_mut::<LazyCompileDispatcher>(),
            );
        }
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::finish_tear_down((*this).optimizing_compile_dispatcher);
            if !(*this).optimizing_compile_dispatcher.is_null() {
                OptimizingCompileDispatcher::destroy((*this).optimizing_compile_dispatcher);
                rt::operator_delete((*this).optimizing_compile_dispatcher as *mut rt::c_void);
            }
            (*this).optimizing_compile_dispatcher = std::ptr::null_mut::<OptimizingCompileDispatcher>();
        }
        // At this point there are no more background threads left in this isolate.
        IsolateSafepoint::assert_main_thread_is_only_thread(Heap::safepoint(&raw mut (*this).heap));
        // Tear down data that requires the shared heap before detaching.
        Heap::tear_down_with_shared_heap(&raw mut (*this).heap);
        Self::dump_and_reset_builtins_profile_data(this);
        // Detach from the isolate group and then unlock the mutex.
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            GlobalSafepoint::remove_client(safepoint, this);
            RecursiveMutex::unlock(&raw mut (*safepoint).clients_mutex);
        }
        OptionalDestructBaseTrue::<*mut Self>::reset(
            &raw mut (*this).shared_space_isolate.base.base.base.base.base.base,
        );
        // Since there are no other threads left, we can lock this mutex without any
        // ceremony. This signals to the tear down code that we are in a safepoint.
        let _safepoint =
            rt::scoped(RecursiveMutexGuard::new(&raw mut (*Heap::safepoint(&raw mut (*this).heap)).local_heaps_mutex));
        Self::release_shared_ptrs(this);
        Builtins::TearDown(&raw mut (*this).builtins);
        Bootstrapper::tear_down((*this).bootstrapper);
        if !(*this).tiering_manager.is_null() {
            if !(*this).tiering_manager.is_null() {
                rt::operator_delete((*this).tiering_manager as *mut rt::c_void);
            }
            (*this).tiering_manager = std::ptr::null_mut::<TieringManager>();
        }
        // After all concurrent tasks are stopped, we know for sure that stats aren't
        // updated anymore.
        Self::dump_and_reset_stats(this);
        // Contains zones that should be released to the page pool before the heap is
        // torn down.
        if !((*this).ast_string_constants as *mut AstStringConstants).is_null() {
            AstStringConstants::destroy((*this).ast_string_constants as *mut AstStringConstants);
            rt::operator_delete((*this).ast_string_constants as *mut rt::c_void);
        }
        (*this).ast_string_constants = std::ptr::null::<AstStringConstants>();
        Heap::tear_down(&raw mut (*this).heap);
        IsolateGroup::remove_isolate(Self::isolate_group(this), this);
        if !(*this).inner_pointer_to_code_cache.is_null() {
            InnerPointerToCodeCache::destroy((*this).inner_pointer_to_code_cache);
            rt::operator_delete((*this).inner_pointer_to_code_cache as *mut rt::c_void);
        }
        (*this).inner_pointer_to_code_cache = std::ptr::null_mut::<InnerPointerToCodeCache>();
        unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::reset::<()>(
            &raw mut (*this).main_thread_local_isolate,
            std::ptr::null_mut::<LocalIsolate>(),
        );
        let logfile = V8FileLogger::tear_down_and_get_log_file((*this).v8_file_logger);
        if !logfile.is_null() {
            fclose(logfile);
        }
        WasmEngine::remove_isolate(get_wasm_engine(), this);
        if !(*this).wasm_code_look_up_cache.is_null() {
            WasmCodeLookupCache::destroy((*this).wasm_code_look_up_cache);
            rt::operator_delete((*this).wasm_code_look_up_cache as *mut rt::c_void);
        }
        (*this).wasm_code_look_up_cache = std::ptr::null_mut::<WasmCodeLookupCache>();
        Self::tear_down_embedded_blob(this);
        if !(*this).interpreter.is_null() {
            Interpreter::delete((*this).interpreter);
        }
        (*this).interpreter = std::ptr::null_mut::<Interpreter>();
        if !(*this).logger.is_null() {
            Logger::destroy((*this).logger);
            rt::operator_delete((*this).logger as *mut rt::c_void);
        }
        (*this).logger = std::ptr::null_mut::<Logger>();
        if !(*this).root_index_map.is_null() {
            HeapObjectToIndexHashMap::destroy((*this).root_index_map);
            rt::operator_delete((*this).root_index_map as *mut rt::c_void);
        }
        (*this).root_index_map = std::ptr::null_mut::<HeapObjectToIndexHashMap>();
        if !(*this).compiler_zone.is_null() {
            Zone::destroy((*this).compiler_zone);
            rt::operator_delete((*this).compiler_zone as *mut rt::c_void);
        }
        (*this).compiler_zone = std::ptr::null_mut::<Zone>();
        (*this).compiler_cache = std::ptr::null_mut::<PerIsolateCompilerCache>();
        Self::set_code_pages(this, std::ptr::null_mut::<vector<MemoryRange, allocator<MemoryRange>>>());
        Self::clear_serializer_data(this);
        if Self::owns_string_tables(this) {
            StringForwardingTable::tear_down(Self::string_forwarding_table(this));
        }
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down_space(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::young_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down_space(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::old_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::detach_space_from_read_only_segments(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down_space(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down(
            &raw mut (*Self::external_pointer_table(this)).base.base,
        );
        if Self::owns_shareable_data(this) {
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down_space(
                &raw mut (*Self::shared_external_pointer_table(this)).base.base,
                Self::shared_external_pointer_space(this)
                    as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
            );
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::tear_down(
                &raw mut (*Self::shared_external_pointer_table(this)).base.base,
            );
            if !(*this).isolate_data.shared_external_pointer_table.is_null() {
                rt::operator_delete((*this).isolate_data.shared_external_pointer_table as *mut rt::c_void);
            }
            (*this).isolate_data.shared_external_pointer_table = std::ptr::null_mut::<ExternalPointerTable>();
            if !(*this).shared_external_pointer_space.is_null() {
                ExternalPointerTableSpace::destroy((*this).shared_external_pointer_space);
                rt::operator_delete((*this).shared_external_pointer_space as *mut rt::c_void);
            }
            (*this).shared_external_pointer_space = std::ptr::null_mut::<ExternalPointerTableSpace>();
        }
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::tear_down_space(
            &raw mut (*Self::cpp_heap_pointer_table(this)).base.base,
            Heap::cpp_heap_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::tear_down(
            &raw mut (*Self::cpp_heap_pointer_table(this)).base.base,
        );
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down_space(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            Heap::trusted_pointer_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::detach_space_from_read_only_segments(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            Heap::read_only_trusted_pointer_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down_space(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            Heap::read_only_trusted_pointer_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>
        );
        if Self::owns_shareable_data(this) {
            ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down_space(
                Self::shared_trusted_pointer_table(this)
                    as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
                Self::shared_trusted_pointer_space(this),
            );
            ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::tear_down(Self::shared_trusted_pointer_table(
                this,
            )
                as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>);
            if !(*this).isolate_data.shared_trusted_pointer_table.is_null() {
                rt::operator_delete((*this).isolate_data.shared_trusted_pointer_table as *mut rt::c_void);
            }
            (*this).isolate_data.shared_trusted_pointer_table = std::ptr::null_mut::<TrustedPointerTable>();
            if !(*this).shared_trusted_pointer_space.is_null() {
                ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::destroy(
                    (*this).shared_trusted_pointer_space,
                );
                rt::operator_delete((*this).shared_trusted_pointer_space as *mut rt::c_void);
            }
            (*this).shared_trusted_pointer_space =
                std::ptr::null_mut::<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>();
        }
        ExternalEntityTable::<JSDispatchEntry, 536870912>::tear_down_space(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            Heap::js_dispatch_table_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<JSDispatchEntry, 536870912>::detach_space_from_read_only_segments(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            Heap::read_only_js_dispatch_table_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<JSDispatchEntry, 536870912>::tear_down_space(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            Heap::read_only_js_dispatch_table_space(Self::heap_mut(this)),
        );
        ExternalEntityTable::<JSDispatchEntry, 536870912>::tear_down(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>
        );
        {
            let _lock_guard = rt::scoped(MutexGuard::new(&raw mut (*this).thread_data_table_mutex));
            ThreadDataTable::remove_all_threads(&raw mut (*this).thread_data_table);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeinitClosure {
    pub safepoint: *mut GlobalSafepoint,
}

impl DeinitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { RecursiveMutex::lock(&raw mut (*(*this).safepoint).clients_mutex); }
}

rt::forward!(DeinitClosure as Call: call(this: *const Self) = Self::call);

impl Isolate {
    pub unsafe fn set_isolate_thread_locals(isolate: *mut Self, data: *mut PerIsolateThreadData) {
        Self::set_current(isolate);
        LocalHeap::set_current(if !isolate.is_null() && !Self::main_thread_local_isolate(isolate).is_null() {
            Self::main_thread_local_heap(isolate)
        } else {
            std::ptr::null_mut::<LocalHeap>()
        });
        *G_CURRENT_PER_ISOLATE_THREAD_DATA.p() = data;
        if !isolate.is_null() && !Self::main_thread_local_isolate(isolate).is_null() {
            WriteBarrier::set_for_thread(LocalHeap::marking_barrier(Self::main_thread_local_heap(isolate)));
        } else {
            WriteBarrier::set_for_thread(std::ptr::null_mut::<MarkingBarrier>());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        // The entry stack must be empty when we get here.
        let p =
            __atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::to_entry_stack_item_ptr(
                &raw const (*this).entry_stack.base,
            );
        if !p.is_null() {
            rt::operator_delete(p as *mut rt::c_void);
        }
        AtomicPtr::<*mut EntryStackItem>::assign(&raw mut (*this).entry_stack, std::ptr::null_mut::<EntryStackItem>());
        if !(*this).date_cache.is_null() {
            DateCache::delete((*this).date_cache);
        }
        (*this).date_cache = std::ptr::null_mut::<DateCache>();
        Stack::delete((*this).regexp_stack);
        (*this).regexp_stack = std::ptr::null_mut::<Stack>();
        if !(*this).descriptor_lookup_cache.is_null() {
            rt::operator_delete((*this).descriptor_lookup_cache as *mut rt::c_void);
        }
        (*this).descriptor_lookup_cache = std::ptr::null_mut::<DescriptorLookupCache>();
        let p_2 = IsolateData::allocation_site_cache(&raw const (*this).isolate_data);
        if !p_2.is_null() {
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        IsolateData::set_allocation_site_cache(
            &raw mut (*this).isolate_data,
            std::ptr::null_mut::<AllocationSiteCache>(),
        );
        if !(*this).load_stub_cache.is_null() {
            rt::operator_delete((*this).load_stub_cache as *mut rt::c_void);
        }
        (*this).load_stub_cache = std::ptr::null_mut::<StubCache>();
        if !(*this).store_stub_cache.is_null() {
            rt::operator_delete((*this).store_stub_cache as *mut rt::c_void);
        }
        (*this).store_stub_cache = std::ptr::null_mut::<StubCache>();
        if !(*this).define_own_stub_cache.is_null() {
            rt::operator_delete((*this).define_own_stub_cache as *mut rt::c_void);
        }
        (*this).define_own_stub_cache = std::ptr::null_mut::<StubCache>();
        if !(*this).has_stub_cache.is_null() {
            rt::operator_delete((*this).has_stub_cache as *mut rt::c_void);
        }
        (*this).has_stub_cache = std::ptr::null_mut::<StubCache>();
        if !(*this).materialized_object_store.is_null() {
            MaterializedObjectStore::destroy((*this).materialized_object_store);
            rt::operator_delete((*this).materialized_object_store as *mut rt::c_void);
        }
        (*this).materialized_object_store = std::ptr::null_mut::<MaterializedObjectStore>();
        if !(*this).v8_file_logger.is_null() {
            V8FileLogger::delete((*this).v8_file_logger);
        }
        (*this).v8_file_logger = std::ptr::null_mut::<V8FileLogger>();
        let p_3 = Self::code_tracer(this);
        if !p_3.is_null() {
            CodeTracer::destroy(p_3);
            Malloced::operator_delete(p_3 as *mut rt::c_void);
        }
        Self::set_code_tracer(this, std::ptr::null_mut::<CodeTracer>());
        if !(*this).compilation_cache.is_null() {
            rt::operator_delete((*this).compilation_cache as *mut rt::c_void);
        }
        (*this).compilation_cache = std::ptr::null_mut::<CompilationCache>();
        if !(*this).bootstrapper.is_null() {
            rt::operator_delete((*this).bootstrapper as *mut rt::c_void);
        }
        (*this).bootstrapper = std::ptr::null_mut::<Bootstrapper>();
        if !(*this).thread_manager.is_null() {
            ThreadManager::destroy((*this).thread_manager);
            rt::operator_delete((*this).thread_manager as *mut rt::c_void);
        }
        (*this).thread_manager = std::ptr::null_mut::<ThreadManager>();
        Processor::dispose((*this).bigint_processor);
        if !(*this).global_handles.is_null() {
            GlobalHandles::destroy((*this).global_handles);
            rt::operator_delete((*this).global_handles as *mut rt::c_void);
        }
        (*this).global_handles = std::ptr::null_mut::<GlobalHandles>();
        if !(*this).eternal_handles.is_null() {
            EternalHandles::destroy((*this).eternal_handles);
            rt::operator_delete((*this).eternal_handles as *mut rt::c_void);
        }
        (*this).eternal_handles = std::ptr::null_mut::<EternalHandles>();
        WasmEngine::free_all_orphaned_global_handles((*this).wasm_orphaned_handle);
        if !(*this).string_stream_debug_object_cache.is_null() {
            VectorHeapObjectHandle::destroy((*this).string_stream_debug_object_cache);
            rt::operator_delete((*this).string_stream_debug_object_cache as *mut rt::c_void);
        }
        (*this).string_stream_debug_object_cache = std::ptr::null_mut::<VectorHeapObjectHandle>();
        if !(*this).random_number_generator.is_null() {
            rt::operator_delete((*this).random_number_generator as *mut rt::c_void);
        }
        (*this).random_number_generator = std::ptr::null_mut::<RandomNumberGenerator>();
        if !(*this).fuzzer_rng.is_null() {
            rt::operator_delete((*this).fuzzer_rng as *mut rt::c_void);
        }
        (*this).fuzzer_rng = std::ptr::null_mut::<RandomNumberGenerator>();
        if !(*this).debug.is_null() {
            Debug::destroy((*this).debug);
            rt::operator_delete((*this).debug as *mut rt::c_void);
        }
        (*this).debug = std::ptr::null_mut::<Debug>();
        if !(*this).cancelable_task_manager.is_null() {
            CancelableTaskManager::destroy((*this).cancelable_task_manager);
            rt::operator_delete((*this).cancelable_task_manager as *mut rt::c_void);
        }
        (*this).cancelable_task_manager = std::ptr::null_mut::<CancelableTaskManager>();
        if !(*this).allocator.is_null() {
            AccountingAllocator::delete((*this).allocator);
        }
        (*this).allocator = std::ptr::null_mut::<AccountingAllocator>();
        // Assert that |default_microtask_queue| is the last MicrotaskQueue instance.
        Self::compact_microtask_queues(this);
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::assign_mutrtcvoid(
            &raw mut (*this).default_microtask_queue,
            std::ptr::null_mut::<rt::c_void>(),
        );
        // isolate_group released in caller, to ensure that all member destructors
        // run before potentially unmapping the isolate's VirtualMemoryArea.
        function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::destroy(
            &raw mut (*this).set_crash_key_string_callback,
        );
        function_4::<*const i8, i32, *mut rt::c_void>::destroy(&raw mut (*this).allocate_crash_key_string_callback);
        StackPool::destroy(&raw mut (*this).stack_pool);
        VectorStackMemory::destroy_7(&raw mut (*this).wasm_stacks);
        Mutex::destroy(&raw mut (*this).wasm_shared_canonical_types_mutex);
        Mutex::destroy(&raw mut (*this).code_pages_mutex);
        vector::<MemoryRange, allocator<MemoryRange>>::destroy(&raw mut (*this).code_pages_buffer2);
        vector::<MemoryRange, allocator<MemoryRange>>::destroy(&raw mut (*this).code_pages_buffer1);
        ThreadDataTable::destroy(&raw mut (*this).thread_data_table);
        Mutex::destroy(&raw mut (*this).thread_data_table_mutex);
        unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).tracing_cpu_profiler,
        );
        Mutex::destroy(&raw mut (*this).managed_ptr_destructors_mutex);
        unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::destroy_2::<()>(
            &raw mut (*this).main_thread_local_isolate,
        );
        BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::destroy(&raw mut (*this).console_delegate);
        FutexWaitListNode::destroy(&raw mut (*this).futex_wait_list_node);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).task_runner);
        <shared_ptr<ArrayBufferAllocator>>::destroy(&raw mut (*this).array_buffer_allocator_shared);
        vector::<TaggedObject, allocator<TaggedObject>>::destroy(&raw mut (*this).shared_heap_object_cache);
        vector::<TaggedObject, allocator<TaggedObject>>::destroy(&raw mut (*this).startup_object_cache);
        UnorderedMapContext::destroy_2(&raw mut (*this).recorder_context_id_map);
        <shared_ptr<Recorder>>::destroy(&raw mut (*this).metrics_recorder);
        <shared_ptr<CompilationStatistics>>::destroy(&raw mut (*this).maglev_statistics);
        <shared_ptr<CompilationStatistics>>::destroy(&raw mut (*this).turbo_statistics);
        vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::destroy(&raw mut (*this).call_completed_callbacks);
        vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::destroy(&raw mut (*this).before_call_entered_callbacks);
        unique_ptr::<PersistentHandlesList, default_delete<PersistentHandlesList>>::destroy_2::<()>(
            &raw mut (*this).persistent_handles_list,
        );
        VectorMicrotaskQueue::destroy_2(&raw mut (*this).microtask_queues);
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::destroy(&raw mut (*this).default_microtask_queue);
        QueueFn::destroy_2::<32, 32>(&raw mut (*this).api_interrupts_queue);
        unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::destroy_2::<()>(
            &raw mut (*this).lazy_compile_dispatcher,
        );
        rt::destroy_array(
            &raw mut (*this).icu_object_cache as *mut ICUObjectCacheEntry,
            rt::len(&raw const (*this).icu_object_cache),
        );
        string::destroy(&raw mut (*this).default_locale);
        UnorderedSetI32Ptr::destroy(&raw mut (*this).active_dynamic_regexp_result_vectors);
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).regexp_indices);
        RuntimeState::destroy(&raw mut (*this).runtime_state);
        TracedHandles::destroy(&raw mut (*this).traced_handles);
        Mutex::destroy(&raw mut (*this).boilerplate_migration_access);
        Mutex::destroy(&raw mut (*this).map_updater_access);
        Mutex::destroy(&raw mut (*this).shared_function_info_access);
        Mutex::destroy(&raw mut (*this).full_transition_array_access);
        Mutex::destroy(&raw mut (*this).internalized_string_access);
        Mutex::destroy(&raw mut (*this).feedback_vector_access);
        RecursiveMutex::destroy(&raw mut (*this).break_access);
        <shared_ptr<Counters>>::destroy(&raw mut (*this).async_counters);
        unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::destroy_2::<()>(
            &raw mut (*this).string_forwarding_table,
        );
        unique_ptr::<StringTable, default_delete<StringTable>>::destroy_2::<()>(&raw mut (*this).string_table);
        Heap::destroy(&raw mut (*this).heap);
        IsolateData::destroy(&raw mut (*this).isolate_data);
    }

    pub unsafe fn initialize_thread_local(this: *mut Self) {
        ThreadLocalTop::initialize(Self::thread_local_top_mut(this), this);
        // This method might be called on a thread that's not bound to any Isolate
        // and thus pointer compression schemes might have cage base value unset.
        // So, allow heap access here to let the checks work.
        Self::clear_exception(this);
        Self::clear_pending_message(this);
    }

    pub unsafe fn set_termination_on_external_try_catch(this: *mut Self) {
        if Self::try_catch_handler(this).is_null() {
            return;
        }
        TryCatch::set_can_continue(Self::try_catch_handler(this), false);
        (*Self::try_catch_handler(this)).exception =
            ReadOnlyRoots::from_heap(Self::heap_mut(this)).termination_exception().base.base.base.ptr()
                as *mut rt::c_void;
    }

    /// Propagate exception message to the v8::TryCatch.
    /// If there is no external try-catch or message was successfully propagated,
    /// then return true.
    pub unsafe fn propagate_exception_to_external_try_catch(
        this: *mut Self,
        top_handler: ExceptionHandlerType,
    ) -> bool {
        let exception = Self::exception(this);
        if matches!(top_handler, ExceptionHandlerType::JavaScriptHandler) {
            return false;
        }
        if matches!(top_handler, ExceptionHandlerType::None) {
            return true;
        }
        if !Self::is_catchable_by_javascript(this, exception) {
            Self::set_termination_on_external_try_catch(this);
        } else {
            let handler = Self::try_catch_handler(this);
            TryCatch::set_can_continue(handler, true);
            (*handler).exception = exception.base.ptr() as *mut rt::c_void;
            // Propagate to the external try-catch only if we got an actual message.
            if !Self::has_pending_message(this) {
                return true;
            }
            (*handler).message_obj = Self::pending_message(this).base.ptr() as *mut rt::c_void;
        }
        true
    }
}

#[inline]
pub unsafe fn get_target_function_template_info(
    info: *const FunctionCallbackInfo<Value>,
) -> Tagged<FunctionTemplateInfo> {
    let target = FunctionCallbackArguments::get_target(info);
    if is_function_template_info(target) {
        return cast::<TaggedObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, Object>(target);
    }
    check!(
        is::<
            TaggedObject,
            CastTraitsImpl<JSFunction>,
            Object,
            CastTraitsJSFunction,
            (),
            false,
            (),
            CastTraitsJSFunction,
            (),
            false,
            (),
            (),
            (),
            (),
        >(target),
        c"Is<JSFunction>(target)"
    );
    let shared_info = JSFunction::shared(cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(target).arrow());
    SharedFunctionInfo::api_func_data(shared_info.arrow())
}

impl Isolate {
    /// Checks if the exception happened in any of the Api callback and call
    /// the |exception_propagation_callback|.
    pub unsafe fn notify_exception_propagation_callback(this: *mut Self) {
        // Try to figure out whether the exception was thrown directly from an
        // Api callback and if it's the case then call the
        // |exception_propagation_callback| with relevant data.

        let ext_callback_scope = Self::external_callback_scope(this);
        rt::local!(it = StackFrameIterator::construct(this));
        if StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) && ext_callback_scope.is_null() {
            // The exception was thrown directly by embedder code without crossing
            // "C++ -> JS" or "C++ -> Api callback" boundary.
            return;
        }
        let mut is_direct_api_throw = StackFrameIteratorBase::done(it as *const StackFrameIteratorBase);
        if !is_direct_api_throw && !ext_callback_scope.is_null() {
            let mut comparable_fp = StackFrame::fp(StackFrameIterator::frame(it));
            if !Self::is_on_central_stack_with_addr(this, comparable_fp) {
                // The topmost frame is on a Wasm secondary stack, whereas
                // |ext_callback_scope| is always on the central stack. Compare against
                // the central-stack SP saved when switching to the secondary stack.
                comparable_fp = (*Self::thread_local_top_mut(this)).central_stack_sp;
            }
            is_direct_api_throw =
                ExternalCallbackScope::js_stack_comparable_address(ext_callback_scope) < comparable_fp;
        }
        if is_direct_api_throw {
            // There were no crossings of "C++ -> JS" boundary at all or they happened
            // earlier than the last crossing of the  "C++ -> Api callback" boundary.
            // In this case all the data about Api callback is available in the
            // |ext_callback_scope| object.
            let kind = ExternalCallbackScope::exception_context(ext_callback_scope);
            match kind {
                ExceptionContext::Constructor | ExceptionContext::Operation => {
                    let callback_info =
                        ExternalCallbackScope::callback_info(ext_callback_scope) as *const FunctionCallbackInfo<Value>;
                    let receiver =
                        Utils::open_direct_handle_object(Local::<v8_object::Object>::deref(&FunctionCallbackInfo::<
                            Value,
                        >::this_(
                            callback_info
                        )));
                    let function_template_info = DirectHandle::<FunctionTemplateInfo>::with_object(
                        get_target_function_template_info(callback_info),
                        this,
                    );
                    Self::report_exception_function_callback(this, receiver, function_template_info, kind);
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
                    let callback_info =
                        ExternalCallbackScope::callback_info(ext_callback_scope) as *const PropertyCallbackInfo<Value>;
                    let holder =
                        DirectHandle::<Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(
                            Local::<v8_object::Object>::deref(&PropertyCallbackInfo::<Value>::holder(callback_info)),
                        ));
                    let name: DirectHandle<Name> = if PropertyCallbackArguments::is_named_with_info::<
                        Value,
                        { PropertyCallbackInfo::<Value>::FRAME_TYPE_INDEX },
                    >(callback_info)
                    {
                        PropertyCallbackArguments::get_property_name::<Value>(callback_info)
                    } else {
                        let index = PropertyCallbackArguments::get_property_index(callback_info);
                        // TODO(ishell): consider just querying the cache without updating it.
                        DirectHandle::<Name>::from_handle_string(Factory::size_to_string(
                            Self::factory(this),
                            index as usize,
                            true,
                        ))
                    };
                    // Currently we call only ApiGetters from JS code.
                    Self::report_exception_property_callback(
                        this,
                        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(holder),
                        name,
                        kind,
                    );
                    return;
                }
                ExceptionContext::Unknown => return,
            }
        }
        // There were no crossings of "C++ -> Api callback" boundary or they
        // happened before crossing the "C++ -> JS" boundary.
        // In this case all the data about Api callback is available in the
        // topmost "JS -> Api callback" frame (ApiCallbackExitFrame or
        // ApiAccessorExitFrame).
        let frame_type = StackFrame::type_(StackFrameIterator::frame(it));
        match frame_type {
            StackFrame::API_CALLBACK_EXIT | StackFrame::API_CONSTRUCT_EXIT => {
                let frame = ApiCallbackExitFrame::cast(StackFrameIterator::frame(it));
                let receiver = DirectHandle::<JSReceiver>::with_object(
                    cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(ApiCallbackExitFrame::receiver(frame)),
                    this,
                );
                let function_template_info = ApiCallbackExitFrame::get_function_template_info(frame);
                let callback_kind: ExceptionContext = if frame_type == StackFrame::API_CONSTRUCT_EXIT {
                    ExceptionContext::Constructor
                } else {
                    ExceptionContext::Operation
                };
                Self::report_exception_function_callback(this, receiver, function_template_info, callback_kind);
            }
            StackFrame::API_NAMED_ACCESSOR_EXIT => {
                let frame = ApiNamedAccessorExitFrame::cast(StackFrameIterator::frame(it));
                let holder = DirectHandle::<Object>::with_object_object(
                    ApiAccessorExitFrame::holder(frame as *const ApiAccessorExitFrame),
                    this,
                );
                let name = DirectHandle::<Name>::with_object(ApiNamedAccessorExitFrame::property_name(frame), this);
                // Currently we call only ApiGetters from JS code.
                Self::report_exception_property_callback(
                    this,
                    cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(holder),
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
                check!(StackFrame::in_fast_c_call(StackFrameIterator::frame(it)), c"it.frame()->InFastCCall()");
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
                check_ne_4!(frame_type, frame_type, c"frame_type != frame_type");
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_exception_function_callback(
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        function: DirectHandle<FunctionTemplateInfo>,
        mut exception_context: ExceptionContext,
    ) {
        // Ignore exceptions that we can't extend.
        if !is_js_receiver(Self::exception(this)) {
            return;
        }
        let exception = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(Self::exception(this)),
            this,
        );
        let maybe_message = DirectHandle::<Object>::with_object_object(Self::pending_message(this), this);
        let property_name = DirectHandle::<crate::src::objects::string::String>::from_handle(
            if is_undefined(FunctionTemplateInfo::class_name(function.arrow().arrow().arrow()).base) {
                Handle::<crate::src::objects::string::String>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::empty_string(Self::factory(this) as *mut FactoryBase<Factory>),
                )
            } else {
                Handle::<crate::src::objects::string::String>::with_object(
                    cast::<
                        TaggedUnion<Union<crate::src::objects::string::String, Undefined>>,
                        Tagged<crate::src::objects::string::String>,
                        crate::src::objects::string::String,
                        Union<crate::src::objects::string::String, Undefined>,
                    >(FunctionTemplateInfo::class_name(function.arrow().arrow().arrow())),
                    this,
                )
            },
        );
        let interface_name = DirectHandle::<crate::src::objects::string::String>::from_handle(
            if is_undefined(FunctionTemplateInfo::interface_name(function.arrow().arrow().arrow()).base) {
                Handle::<crate::src::objects::string::String>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::empty_string(Self::factory(this) as *mut FactoryBase<Factory>),
                )
            } else {
                Handle::<crate::src::objects::string::String>::with_object(
                    cast::<
                        TaggedUnion<Union<crate::src::objects::string::String, Undefined>>,
                        Tagged<crate::src::objects::string::String>,
                        crate::src::objects::string::String,
                        Union<crate::src::objects::string::String, Undefined>,
                    >(FunctionTemplateInfo::interface_name(function.arrow().arrow().arrow())),
                    this,
                )
            },
        );
        if !matches!(exception_context, ExceptionContext::Constructor) {
            exception_context =
                ExceptionContext::from_raw(FunctionTemplateInfo::exception_context(function.arrow().arrow().arrow()));
        }
        {
            let v8_isolate = this as *mut v8_isolate::Isolate;
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            rt::known((*this).exception_propagation_callback)(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::to_local_js_receiver(exception),
                Utils::to_local_string(interface_name),
                Utils::to_local_string(property_name),
                exception_context,
            ));
            TryCatch::reset(try_catch);
        }
        Self::re_throw_with_message(
            this,
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            maybe_message.deref_object(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn report_exception_property_callback(
        this: *mut Self,
        holder: DirectHandle<JSReceiver>,
        name: DirectHandle<Name>,
        exception_context: ExceptionContext,
    ) {
        if !is_js_receiver(Self::exception(this)) {
            return;
        }
        let exception = DirectHandle::<JSReceiver>::with_object(
            cast::<TaggedObject, Tagged<JSReceiver>, JSReceiver, Object>(Self::exception(this)),
            this,
        );
        let maybe_message = DirectHandle::<Object>::with_object_object(Self::pending_message(this), this);
        let mut property_name = DirectHandle::<crate::src::objects::string::String>::new();
        __ignore_type::assign::<bool>(
            IGNORE_STATIC.p(),
            &Name::to_function_name(this, name).to_handle(&raw mut property_name),
        );
        let interface_name = JSReceiver::get_constructor_name(this, holder);
        {
            let v8_isolate = this as *mut v8_isolate::Isolate;
            // Ignore any exceptions thrown inside the callback and rethrow the
            // original exception/message.
            rt::object!(try_catch = TryCatch::construct(v8_isolate));
            rt::known((*this).exception_propagation_callback)(ExceptionPropagationMessage::new(
                v8_isolate,
                Utils::to_local_js_receiver(exception),
                Utils::to_local_string(interface_name),
                Utils::to_local_string(property_name),
                exception_context,
            ));
            TryCatch::reset(try_catch);
        }
        Self::re_throw_with_message(
            this,
            TaggedObject::from_tagged_impl(exception.deref().base.base),
            maybe_message.deref_object(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_exception_propagation_callback(
        this: *mut Self,
        callback: Option<unsafe fn(ExceptionPropagationMessage)>,
    ) {
        (*this).exception_propagation_callback = callback;
    }

    /// Returns false if already initialized.
    pub unsafe fn initialize_counters(this: *mut Self) -> bool {
        if (*this).async_counters.to_bool() {
            return false;
        }
        <shared_ptr<Counters>>::assign_move(
            &raw mut (*this).async_counters,
            &mut rt::scoped(make_shared_counters(this)).0,
        );
        true
    }

    /// Usually called by Init(), but can be called early e.g. to allow
    /// testing components that require logging but not the whole
    /// isolate.
    ///
    /// Safe to call more than once.
    pub unsafe fn initialize_logging_and_counters(this: *mut Self) {
        if (*this).v8_file_logger.is_null() {
            let p = rt::operator_new(size_of::<V8FileLogger>()) as *mut V8FileLogger;
            V8FileLogger::construct(p, this);
            (*this).v8_file_logger = p;
        }
        Self::initialize_counters(this);
    }
}

pub unsafe fn finalize_builtin_code_objects(isolate: *mut Isolate) {
    let d = EmbeddedData::from_blob_with_isolate(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
    let mut builtin = Builtins::kFirst;
    while builtin <= Builtins::kLast {
        let old_code = DirectHandle::<Code>::from_handle(Builtins::code_handle(Isolate::builtins(isolate), builtin));
        // Note that `old_code.instruction_start` might point to `old_code`'s
        // InstructionStream which might be GCed once we replace the old code
        // with the new code.
        let instruction_start = EmbeddedData::instruction_start_of(&raw const d, builtin);
        let new_code =
            Factory::new_code_object_for_embedded_builtin(Isolate::factory(isolate), old_code, instruction_start);
        // From this point onwards, the old builtin code object is unreachable and
        // will be collected by the next GC.
        Builtins::set_code(Isolate::builtins(isolate), builtin, new_code.deref());
        builtins::inc(&raw mut builtin);
    }
}

impl Isolate {
    pub unsafe fn initialize_default_embedded_blob(this: *mut Self) {
        let mut code = default_embedded_blob_code();
        let mut code_size = default_embedded_blob_code_size();
        let mut data = default_embedded_blob_data();
        let mut data_size = default_embedded_blob_data_size();
        if !sticky_embedded_blob_code().is_null() {
            let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p())));
            // Check again now that we hold the lock.
            if !sticky_embedded_blob_code().is_null() {
                code = sticky_embedded_blob_code();
                code_size = sticky_embedded_blob_code_size();
                data = sticky_embedded_blob_data();
                data_size = sticky_embedded_blob_data_size();
                *CURRENT_EMBEDDED_BLOB_REFS.p() = (*CURRENT_EMBEDDED_BLOB_REFS.p()).wrapping_add(1);
            }
        }
        if code_size == 0 {
            let _cmp = cmp_eq_impl_i32_2(0, data_size);
            rt::check!(_cmp, v8_fatal, c"0 == data_size");
        } else {
            Self::set_embedded_blob(this, code, code_size, data, data_size);
        }
    }

    pub unsafe fn create_and_set_embedded_blob(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p())));
        Self::prepare_builtin_source_position_map(this);
        // If a sticky blob has been set, we reuse it.
        if !sticky_embedded_blob_code().is_null() {
            let _cmp = cmp_eq_impl_9::<u8>(Self::embedded_blob_code(this), sticky_embedded_blob_code());
            rt::check!(_cmp, v8_fatal, c"embedded_blob_code() == StickyEmbeddedBlobCode()");
            let _cmp = cmp_eq_impl_9::<u8>(Self::embedded_blob_data(this), sticky_embedded_blob_data());
            rt::check!(_cmp, v8_fatal, c"embedded_blob_data() == StickyEmbeddedBlobData()");
            let _cmp = cmp_eq_impl_9::<u8>(Self::current_embedded_blob_code(), sticky_embedded_blob_code());
            rt::check!(_cmp, v8_fatal, c"CurrentEmbeddedBlobCode() == StickyEmbeddedBlobCode()");
            let _cmp = cmp_eq_impl_9::<u8>(Self::current_embedded_blob_data(), sticky_embedded_blob_data());
            rt::check!(_cmp, v8_fatal, c"CurrentEmbeddedBlobData() == StickyEmbeddedBlobData()");
        } else {
            // Create and set a new embedded blob.
            let mut code = std::ptr::null_mut::<u8>();
            let mut code_size: u32 = 0;
            let mut data = std::ptr::null_mut::<u8>();
            let mut data_size: u32 = 0;
            OffHeapInstructionStream::create_off_heap_off_heap_instruction_stream(
                this,
                &raw mut code,
                &raw mut code_size,
                &raw mut data,
                &raw mut data_size,
            );
            check_eq!(0, *CURRENT_EMBEDDED_BLOB_REFS.p(), c"0 == current_embedded_blob_refs_");
            let const_code = code as *const u8;
            let const_data = data as *const u8;
            Self::set_embedded_blob(this, const_code, code_size, const_data, data_size);
            *CURRENT_EMBEDDED_BLOB_REFS.p() = (*CURRENT_EMBEDDED_BLOB_REFS.p()).wrapping_add(1);
            set_sticky_embedded_blob(code, code_size, data, data_size);
        }
        Self::maybe_remap_embedded_builtins_into_code_range(this);
        finalize_builtin_code_objects(this);
    }

    pub unsafe fn initialize_is_short_builtin_calls_enabled(this: *mut Self) {
        if V8_FLAGS.short_builtin_calls.to_bool() {
            // Check if the system has more than 4GB of physical memory by comparing the
            // old space size with respective threshold value.
            (*this).is_short_builtin_calls_enabled =
                Heap::max_old_generation_size(&raw mut (*this).heap) >= SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD;
            // Additionally, enable if there is already a process-wide CodeRange that
            // has re-embedded builtins.
            let code_range = IsolateGroup::get_code_range(Self::isolate_group(this));
            if !code_range.is_null() && !CodeRange::embedded_blob_code_copy(code_range).is_null() {
                (*this).is_short_builtin_calls_enabled = true;
            }
            // The short builtin calls could still be enabled if allocated code range
            // is close enough to embedded builtins so that the latter could be
            // reached using pc-relative (short) calls/jumps.
            (*this).is_short_builtin_calls_enabled |= Self::get_short_builtins_call_region()
                .contains_address_region(*Heap::code_region(&raw mut (*this).heap));
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn maybe_remap_embedded_builtins_into_code_range(this: *mut Self) {
        if !Self::is_short_builtin_calls_enabled(this) || !Self::requires_code_range(this) {
            return;
        }
        if Self::get_short_builtins_call_region().contains_address_region(*Heap::code_region(&raw mut (*this).heap)) {
            // The embedded builtins are within the pc-relative reach from the code
            // range, so there's no need to remap embedded builtins.
            return;
        }
        check_not_null!((*this).embedded_blob_code, c"(embedded_blob_code_) != nullptr");
        let _cmp = cmp_ne_impl_u32((*this).embedded_blob_code_size, 0);
        rt::check!(_cmp, v8_fatal, c"embedded_blob_code_size_ != 0");
        (*this).embedded_blob_code = CodeRange::remap_embedded_builtins(
            (*this).heap.code_range,
            this,
            (*this).embedded_blob_code,
            (*this).embedded_blob_code_size as usize,
        );
        check_not_null!((*this).embedded_blob_code, c"(embedded_blob_code_) != nullptr");
        // The un-embedded code blob is already a part of the registered code range
        // so it's not necessary to register it again.
    }

    pub unsafe fn tear_down_embedded_blob(this: *mut Self) {
        // Nothing to do in case the blob is embedded into the binary or unset.
        if sticky_embedded_blob_code().is_null() {
            return;
        }
        if !Self::is_short_builtin_calls_enabled(this) {
            let _cmp = cmp_eq_impl_9::<u8>(Self::embedded_blob_code(this), sticky_embedded_blob_code());
            rt::check!(_cmp, v8_fatal, c"embedded_blob_code() == StickyEmbeddedBlobCode()");
            let _cmp = cmp_eq_impl_9::<u8>(Self::embedded_blob_data(this), sticky_embedded_blob_data());
            rt::check!(_cmp, v8_fatal, c"embedded_blob_data() == StickyEmbeddedBlobData()");
        }
        let _cmp = cmp_eq_impl_9::<u8>(Self::current_embedded_blob_code(), sticky_embedded_blob_code());
        rt::check!(_cmp, v8_fatal, c"CurrentEmbeddedBlobCode() == StickyEmbeddedBlobCode()");
        let _cmp = cmp_eq_impl_9::<u8>(Self::current_embedded_blob_data(), sticky_embedded_blob_data());
        rt::check!(_cmp, v8_fatal, c"CurrentEmbeddedBlobData() == StickyEmbeddedBlobData()");
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(CURRENT_EMBEDDED_BLOB_REFCOUNT_MUTEX.p())));
        *CURRENT_EMBEDDED_BLOB_REFS.p() = (*CURRENT_EMBEDDED_BLOB_REFS.p()).wrapping_sub(1);
        if *CURRENT_EMBEDDED_BLOB_REFS.p() == 0 && *ENABLE_EMBEDDED_BLOB_REFCOUNTING.p() {
            // We own the embedded blob and are the last holder. Free it.
            OffHeapInstructionStream::free_off_heap_off_heap_instruction_stream(
                Self::current_embedded_blob_code() as *mut u8,
                Self::embedded_blob_code_size(this),
                Self::current_embedded_blob_data() as *mut u8,
                Self::embedded_blob_data_size(this),
            );
            Self::clear_embedded_blob(this);
        }
    }

    pub unsafe fn init_without_snapshot(this: *mut Self) -> bool {
        Self::init(
            this,
            std::ptr::null_mut::<SnapshotData>(),
            std::ptr::null_mut::<SnapshotData>(),
            std::ptr::null_mut::<SnapshotData>(),
            false,
        )
    }

    pub unsafe fn init_with_snapshot(
        this: *mut Self,
        startup_snapshot_data: *mut SnapshotData,
        read_only_snapshot_data: *mut SnapshotData,
        shared_heap_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) -> bool {
        Self::init(this, startup_snapshot_data, read_only_snapshot_data, shared_heap_snapshot_data, can_rehash)
    }
}

pub unsafe fn to_hex_string(ret: *mut string, address: usize) {
    rt::object!(stream_address = stringstream::construct());
    ostream::shl_2(
        ostream::shl_usize(
            ostream::shl_2(
                print_str(
                    (stream_address as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"0x".as_ptr(),
                ),
                Some(hex),
            ),
            address,
        ),
        Some(dec),
    );
    stringstream::str(ret, stream_address);
}

impl Isolate {
    pub unsafe fn add_crash_keys_for_isolate_and_heap_pointers(this: *mut Self) {
        if !V8::has_crash_key_callbacks() {
            return;
        }
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(CRASH_KEY_MUTEX.p())));
        if ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD.begin() {
            *ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY.p() =
                V8::allocate_crash_key(c"v8_isolate_address".as_ptr(), CrashKeySize::Size32);
            ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD.end();
        }
        {
            rt::temp!(t, string);
            V8::set_crash_key(
                *ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY.p(),
                string::to_string_view({
                    to_hex_string(t.p(), this as usize);
                    t.live()
                }),
            );
        }
        if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD.begin() {
            *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY.p() =
                V8::allocate_crash_key(c"v8_ro_space_firstpage_address".as_ptr(), CrashKeySize::Size32);
            ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD.end();
        }
        {
            rt::temp!(t, string);
            V8::set_crash_key(
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY.p(),
                string::to_string_view({
                    to_hex_string(
                        t.p(),
                        ReadOnlySpace::first_page_address(Heap::read_only_space(Self::heap_mut(this))),
                    );
                    t.live()
                }),
            );
        }
        if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2_GUARD.begin() {
            *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2.p() =
                V8::allocate_crash_key(c"v8_old_space_firstpage_address".as_ptr(), CrashKeySize::Size32);
            ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2_GUARD.end();
        }
        {
            rt::temp!(t, string);
            V8::set_crash_key(
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2.p(),
                string::to_string_view({
                    to_hex_string(
                        t.p(),
                        Space::first_page_address(Heap::old_space(Self::heap_mut(this)) as *const Space),
                    );
                    t.live()
                }),
            );
        }
        if Heap::code_range_base(Self::heap_mut(this)) != 0 {
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3.p() =
                    V8::allocate_crash_key(c"v8_code_range_base_address".as_ptr(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3_GUARD.end();
            }
            {
                rt::temp!(t, string);
                V8::set_crash_key(
                    *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3.p(),
                    string::to_string_view({
                        to_hex_string(t.p(), Heap::code_range_base(Self::heap_mut(this)));
                        t.live()
                    }),
                );
            }
        }
        if !PagedSpaceBase::first_page_mut(Heap::code_space(Self::heap_mut(this)) as *mut PagedSpaceBase).is_null() {
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4.p() =
                    V8::allocate_crash_key(c"v8_code_space_firstpage_address".as_ptr(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4_GUARD.end();
            }
            {
                rt::temp!(t, string);
                V8::set_crash_key(
                    *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4.p(),
                    string::to_string_view({
                        to_hex_string(
                            t.p(),
                            Space::first_page_address(Heap::code_space(Self::heap_mut(this)) as *const Space),
                        );
                        t.live()
                    }),
                );
            }
        }
        if Self::snapshot_available(this) {
            // TODO(cbruni): Implement strategy to infrequently collect this.
            let v8_snapshot_checksum_calculated: u32 = 0;
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5.p() =
                    V8::allocate_crash_key(c"v8_snapshot_checksum_calculated".as_ptr(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5_GUARD.end();
            }
            {
                rt::temp!(t, string);
                V8::set_crash_key(
                    *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5.p(),
                    string::to_string_view({
                        to_hex_string(t.p(), v8_snapshot_checksum_calculated as usize);
                        t.live()
                    }),
                );
            }
            let v8_snapshot_checksum_expected = Snapshot::get_expected_checksum(Self::snapshot_blob(this));
            if ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6_GUARD.begin() {
                *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6.p() =
                    V8::allocate_crash_key(c"v8_snapshot_checksum_expected".as_ptr(), CrashKeySize::Size32);
                ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6_GUARD.end();
            }
            {
                rt::temp!(t, string);
                V8::set_crash_key(
                    *ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6.p(),
                    string::to_string_view({
                        to_hex_string(t.p(), v8_snapshot_checksum_expected as usize);
                        t.live()
                    }),
                );
            }
        }
    }
}

pub static CRASH_KEY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2: rt::Global<*mut rt::c_void> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_2_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3: rt::Global<*mut rt::c_void> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_3_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4: rt::Global<*mut rt::c_void> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_4_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5: rt::Global<*mut rt::c_void> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_5_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6: rt::Global<*mut rt::c_void> =
    rt::Global::zeroed();

pub static ISOLATE_ADD_CRASH_KEYS_FOR_ISOLATE_AND_HEAP_POINTERS_KEY_6_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Isolate {
    pub unsafe fn initialize_code_ranges(this: *mut Self) {
        let embedded_range = MemoryRange {
            start: Self::embedded_blob_code(this) as *const rt::c_void,
            length_in_bytes: Self::embedded_blob_code_size(this) as usize,
        };
        vector::<MemoryRange, allocator<MemoryRange>>::push_back_copy(
            &raw mut (*this).code_pages_buffer1,
            embedded_range,
        );
        Self::set_code_pages(this, &raw mut (*this).code_pages_buffer1);
    }
}

pub static STACK_ACCESS_COUNT_MAP: rt::Global<*mut MapUsizePairString> =
    rt::Global::new(std::ptr::null_mut::<MapUsizePairString>());

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntPlatform {
    pub base: bigint::Platform,
    pub isolate: *mut Isolate,
    pub allocator: *mut Allocator,
}

impl BigIntPlatform {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { bigint::Platform::destroy(this as *mut bigint::Platform); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            base: bigint::Platform::new(),
            isolate,
            allocator: IsolateGroup::get_in_sandbox_allocator(IsolateGroup::current()),
        };
        this.base.vptr = rt::table!(BIGINT_PLATFORM_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate(this: *mut Self, count: usize) -> *mut usize {
        Allocator::allocate_uninitialized_or_crash((*this).allocator, count.wrapping_mul(size_of::<usize>()))
            as *mut usize
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(this: *mut Self, ptr: *mut usize) { Allocator::free((*this).allocator, ptr as *mut rt::c_void); }

    #[inline]
    pub unsafe fn interrupt_requested(this: *mut Self) -> bool {
        let mut interrupt_check = StackLimitCheck::new((*this).isolate);
        StackLimitCheck::interrupt_requested(&raw mut interrupt_check, InterruptLevel::AnyEffect)
            && StackGuard::has_termination_request(Isolate::stack_guard((*this).isolate))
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
    type_info: std::ptr::null(),
    slots: BigIntPlatformVtable {
        destroy: BigIntPlatform::destroy,
        delete: |p0| unsafe {
            BigIntPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: BigIntPlatform::allocate,
        free: BigIntPlatform::free,
        interrupt_requested: BigIntPlatform::interrupt_requested,
    },
},));

impl Isolate {
    pub unsafe fn get_ptr_compr_code_cage_for_testing(this: *mut Self) -> *mut VirtualMemoryCage {
        Heap::code_range(&raw mut (*this).heap) as *mut VirtualMemoryCage
    }

    pub unsafe fn verify_static_roots(this: *mut Self) {
        let roots = Self::roots_table(this);
        let mut idx = RootIndex::FIRST_READ_ONLY_ROOT;
        while idx as u16 <= RootIndex::LAST_READ_ONLY_ROOT as u16 {
            check_with_msg!(
                V8HeapCompressionScheme::compress_object(*RootsTable::index_mut(roots, idx))
                    == crate::static_roots::AddressOf(idx),
                c"Read-only heap layout changed. The first lines of static_roots.rs say how to make it anew."
            );
            inc(&raw mut idx);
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
                let obj = RootsTable::slot(Self::roots_table(this), idx)
                    .load_with_cage_base(PtrComprCageBase::from_isolate(this));
                if obj.base.ptr() == NULL_ADDRESS || !is_map(obj) {
                    break 'next;
                }
                let map = cast::<TaggedObject, Tagged<Map>, Map, Object>(obj);
                let _cmp = cmp_eq_impl_bool(is_symbol_map(map), is_symbol(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsSymbol(map) == InstanceTypeChecker::IsSymbol(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_bigint_base_map(map), is_bigint_base(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBigIntBase(map) == InstanceTypeChecker::IsBigIntBase(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_heap_number_map_(map), is_heap_number(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsHeapNumber(map) == InstanceTypeChecker::IsHeapNumber(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_oddball_map(map), is_oddball(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsOddball(map) == InstanceTypeChecker::IsOddball(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_promise_fulfill_reaction_job_task_map(map),
                    is_promise_fulfill_reaction_job_task(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseFulfillReactionJobTask(map) == InstanceTypeChecker::IsPromiseFulfillReactionJobTask(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_promise_reject_reaction_job_task_map(map),
                    is_promise_reject_reaction_job_task(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseRejectReactionJobTask(map) == InstanceTypeChecker::IsPromiseRejectReactionJobTask(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_async_resume_task_map(map),
                    instance_type::is_async_resume_task(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAsyncResumeTask(map) == InstanceTypeChecker::IsAsyncResumeTask(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_callable_task_map(map), is_callable_task(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCallableTask(map) == InstanceTypeChecker::IsCallableTask(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_callback_task_map(map), is_callback_task(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCallbackTask(map) == InstanceTypeChecker::IsCallbackTask(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_promise_resolve_thenable_job_task_map(map),
                    instance_type::is_promise_resolve_thenable_job_task(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseResolveThenableJobTask(map) == InstanceTypeChecker::IsPromiseResolveThenableJobTask(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_load_handler_map(map), is_load_handler(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsLoadHandler(map) == InstanceTypeChecker::IsLoadHandler(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_store_handler_map(map), is_store_handler(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsStoreHandler(map) == InstanceTypeChecker::IsStoreHandler(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_access_check_info_map(map),
                    is_access_check_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAccessCheckInfo(map) == InstanceTypeChecker::IsAccessCheckInfo(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_accessor_pair_map(map), is_accessor_pair(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAccessorPair(map) == InstanceTypeChecker::IsAccessorPair(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_aliased_arguments_entry_map(map),
                    is_aliased_arguments_entry(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAliasedArgumentsEntry(map) == InstanceTypeChecker::IsAliasedArgumentsEntry(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_array_boilerplate_description_map(map),
                    is_array_boilerplate_description(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsArrayBoilerplateDescription(map) == InstanceTypeChecker::IsArrayBoilerplateDescription(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_async_generator_request_map(map),
                    is_async_generator_request(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAsyncGeneratorRequest(map) == InstanceTypeChecker::IsAsyncGeneratorRequest(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_break_point_map(map), is_break_point(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBreakPoint(map) == InstanceTypeChecker::IsBreakPoint(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_break_point_info_map(map),
                    is_break_point_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBreakPointInfo(map) == InstanceTypeChecker::IsBreakPointInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_bytecode_wrapper_map(map),
                    is_bytecode_wrapper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBytecodeWrapper(map) == InstanceTypeChecker::IsBytecodeWrapper(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_call_site_info_map(map), is_call_site_info(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCallSiteInfo(map) == InstanceTypeChecker::IsCallSiteInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_class_boilerplate_map(map),
                    is_class_boilerplate(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsClassBoilerplate(map) == InstanceTypeChecker::IsClassBoilerplate(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_class_positions_map(map), is_class_positions(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsClassPositions(map) == InstanceTypeChecker::IsClassPositions(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_code_wrapper_map(map), is_code_wrapper(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCodeWrapper(map) == InstanceTypeChecker::IsCodeWrapper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_debug_script_scope_info_map(map),
                    is_debug_script_scope_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDebugScriptScopeInfo(map) == InstanceTypeChecker::IsDebugScriptScopeInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_enum_cache_map(map), is_enum_cache(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsEnumCache(map) == InstanceTypeChecker::IsEnumCache(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_error_stack_data_map(map),
                    instance_type::is_error_stack_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsErrorStackData(map) == InstanceTypeChecker::IsErrorStackData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_feedback_cell_map(map), is_feedback_cell(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFeedbackCell(map) == InstanceTypeChecker::IsFeedbackCell(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_for_in_enumerator_holder_map(map),
                    is_for_in_enumerator_holder(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsForInEnumeratorHolder(map) == InstanceTypeChecker::IsForInEnumeratorHolder(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_function_template_rare_data_map(map),
                    is_function_template_rare_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFunctionTemplateRareData(map) == InstanceTypeChecker::IsFunctionTemplateRareData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_module_request_map(map), is_module_request(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsModuleRequest(map) == InstanceTypeChecker::IsModuleRequest(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_promise_capability_map(map),
                    is_promise_capability(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseCapability(map) == InstanceTypeChecker::IsPromiseCapability(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_promise_reaction_map(map),
                    instance_type::is_promise_reaction(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseReaction(map) == InstanceTypeChecker::IsPromiseReaction(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_property_descriptor_object_map(map),
                    is_property_descriptor_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPropertyDescriptorObject(map) == InstanceTypeChecker::IsPropertyDescriptorObject(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_prototype_info_map(map), is_prototype_info(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPrototypeInfo(map) == InstanceTypeChecker::IsPrototypeInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_prototype_shared_closure_info_map(map),
                    is_prototype_shared_closure_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPrototypeSharedClosureInfo(map) == InstanceTypeChecker::IsPrototypeSharedClosureInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_regexp_boilerplate_description_map(map),
                    is_regexp_boilerplate_description(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegExpBoilerplateDescription(map) == InstanceTypeChecker::IsRegExpBoilerplateDescription(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_regexp_data_wrapper_map(map),
                    is_regexp_data_wrapper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegExpDataWrapper(map) == InstanceTypeChecker::IsRegExpDataWrapper(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_script_map(map), instance_type::is_script(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsScript(map) == InstanceTypeChecker::IsScript(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_script_or_module_map(map),
                    is_script_or_module(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsScriptOrModule(map) == InstanceTypeChecker::IsScriptOrModule(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_source_text_module_info_entry_map(map),
                    is_source_text_module_info_entry(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSourceTextModuleInfoEntry(map) == InstanceTypeChecker::IsSourceTextModuleInfoEntry(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_stack_frame_info_map(map),
                    is_stack_frame_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsStackFrameInfo(map) == InstanceTypeChecker::IsStackFrameInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_stack_trace_info_map(map),
                    is_stack_trace_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsStackTraceInfo(map) == InstanceTypeChecker::IsStackTraceInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_template_object_description_map(map),
                    is_template_object_description(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTemplateObjectDescription(map) == InstanceTypeChecker::IsTemplateObjectDescription(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_tuple2_map(map), is_tuple2(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsTuple2(map) == InstanceTypeChecker::IsTuple2(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_exception_tag_map(map),
                    is_wasm_exception_tag(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmExceptionTag(map) == InstanceTypeChecker::IsWasmExceptionTag(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_uncompiled_data_with_preparse_data_and_job_map(map),
                    is_uncompiled_data_with_preparse_data_and_job(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledDataWithPreparseDataAndJob(map) == InstanceTypeChecker::IsUncompiledDataWithPreparseDataAndJob(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_uncompiled_data_without_preparse_data_with_job_map(map),
                    is_uncompiled_data_without_preparse_data_with_job(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledDataWithoutPreparseDataWithJob(map) == InstanceTypeChecker::IsUncompiledDataWithoutPreparseDataWithJob(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_atom_regexp_data_map(map),
                    is_atom_regexp_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAtomRegExpData(map) == InstanceTypeChecker::IsAtomRegExpData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_ir_regexp_data_map(map), is_ir_regexp_data(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsIrRegExpData(map) == InstanceTypeChecker::IsIrRegExpData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_capi_function_data_map(map),
                    is_wasm_capi_function_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmCapiFunctionData(map) == InstanceTypeChecker::IsWasmCapiFunctionData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_exported_function_data_map(map),
                    is_wasm_exported_function_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmExportedFunctionData(map) == InstanceTypeChecker::IsWasmExportedFunctionData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_bytecode_array_map(map), is_bytecode_array(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBytecodeArray(map) == InstanceTypeChecker::IsBytecodeArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_code_map(map), is_code(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsCode(map) == InstanceTypeChecker::IsCode(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_debug_info_map(map), is_debug_info(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsDebugInfo(map) == InstanceTypeChecker::IsDebugInfo(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_interpreter_data_map(map),
                    is_interpreter_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInterpreterData(map) == InstanceTypeChecker::IsInterpreterData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_dispatch_table_map(map),
                    is_wasm_dispatch_table(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmDispatchTable(map) == InstanceTypeChecker::IsWasmDispatchTable(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_internal_function_map(map),
                    is_wasm_internal_function(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmInternalFunction(map) == InstanceTypeChecker::IsWasmInternalFunction(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_suspender_object_map(map),
                    is_wasm_suspender_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmSuspenderObject(map) == InstanceTypeChecker::IsWasmSuspenderObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_trusted_instance_data_map(map),
                    is_wasm_trusted_instance_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmTrustedInstanceData(map) == InstanceTypeChecker::IsWasmTrustedInstanceData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_protected_fixed_array_map(map),
                    is_protected_fixed_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsProtectedFixedArray(map) == InstanceTypeChecker::IsProtectedFixedArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_protected_weak_fixed_array_map(map),
                    is_protected_weak_fixed_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsProtectedWeakFixedArray(map) == InstanceTypeChecker::IsProtectedWeakFixedArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_trusted_byte_array_map(map),
                    is_trusted_byte_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedByteArray(map) == InstanceTypeChecker::IsTrustedByteArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_trusted_fixed_array_map(map),
                    is_trusted_fixed_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedFixedArray(map) == InstanceTypeChecker::IsTrustedFixedArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_trusted_weak_fixed_array_map(map),
                    is_trusted_weak_fixed_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedWeakFixedArray(map) == InstanceTypeChecker::IsTrustedWeakFixedArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_instruction_stream_map(map),
                    is_instruction_stream(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInstructionStream(map) == InstanceTypeChecker::IsInstructionStream(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_shared_function_info_wrapper_map(map),
                    is_shared_function_info_wrapper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSharedFunctionInfoWrapper(map) == InstanceTypeChecker::IsSharedFunctionInfoWrapper(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_trusted_foreign_map(map), is_trusted_foreign(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedForeign(map) == InstanceTypeChecker::IsTrustedForeign(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_dispatch_table_for_imports_map(map),
                    is_wasm_dispatch_table_for_imports(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmDispatchTableForImports(map) == InstanceTypeChecker::IsWasmDispatchTableForImports(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_import_data_map(map),
                    is_wasm_import_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmImportData(map) == InstanceTypeChecker::IsWasmImportData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_wasm_custom_map_map_(map), is_wasm_custom_map(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmCustomMap(map) == InstanceTypeChecker::IsWasmCustomMap(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_foreign_map(map), is_foreign(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsForeign(map) == InstanceTypeChecker::IsForeign(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_ephemeron_hash_table_map(map),
                    is_ephemeron_hash_table(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsEphemeronHashTable(map) == InstanceTypeChecker::IsEphemeronHashTable(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_global_dictionary_map(map),
                    is_global_dictionary(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsGlobalDictionary(map) == InstanceTypeChecker::IsGlobalDictionary(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_name_dictionary_map(map), is_name_dictionary(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsNameDictionary(map) == InstanceTypeChecker::IsNameDictionary(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_name_to_index_hash_table_map(map),
                    is_name_to_index_hash_table(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsNameToIndexHashTable(map) == InstanceTypeChecker::IsNameToIndexHashTable(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_number_dictionary_map(map),
                    is_number_dictionary(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsNumberDictionary(map) == InstanceTypeChecker::IsNumberDictionary(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_registered_symbol_table_map(map),
                    is_registered_symbol_table(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegisteredSymbolTable(map) == InstanceTypeChecker::IsRegisteredSymbolTable(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_simple_name_dictionary_map(map),
                    is_simple_name_dictionary(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSimpleNameDictionary(map) == InstanceTypeChecker::IsSimpleNameDictionary(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_simple_number_dictionary_map(map),
                    is_simple_number_dictionary(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSimpleNumberDictionary(map) == InstanceTypeChecker::IsSimpleNumberDictionary(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_ordered_hash_map_map(map),
                    is_ordered_hash_map(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOrderedHashMap(map) == InstanceTypeChecker::IsOrderedHashMap(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_ordered_hash_set_map(map),
                    is_ordered_hash_set(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOrderedHashSet(map) == InstanceTypeChecker::IsOrderedHashSet(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_ordered_name_dictionary_map(map),
                    is_ordered_name_dictionary(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOrderedNameDictionary(map) == InstanceTypeChecker::IsOrderedNameDictionary(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_transition_array_map(map),
                    is_transition_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTransitionArray(map) == InstanceTypeChecker::IsTransitionArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_byte_array_map(map), is_byte_array(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsByteArray(map) == InstanceTypeChecker::IsByteArray(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_closure_feedback_cell_array_map(map),
                    is_closure_feedback_cell_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsClosureFeedbackCellArray(map) == InstanceTypeChecker::IsClosureFeedbackCellArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_fixed_double_array_map(map),
                    is_fixed_double_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFixedDoubleArray(map) == InstanceTypeChecker::IsFixedDoubleArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_object_boilerplate_description_map(map),
                    is_object_boilerplate_description(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsObjectBoilerplateDescription(map) == InstanceTypeChecker::IsObjectBoilerplateDescription(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_regexp_match_info_map(map),
                    is_regexp_match_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegExpMatchInfo(map) == InstanceTypeChecker::IsRegExpMatchInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_sloppy_arguments_elements_map(map),
                    is_sloppy_arguments_elements(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSloppyArgumentsElements(map) == InstanceTypeChecker::IsSloppyArgumentsElements(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_weak_homomorphic_fixed_array_map(map),
                    is_weak_homomorphic_fixed_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWeakHomomorphicFixedArray(map) == InstanceTypeChecker::IsWeakHomomorphicFixedArray(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_await_context_map(map), is_await_context(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAwaitContext(map) == InstanceTypeChecker::IsAwaitContext(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_block_context_map(map), is_block_context(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBlockContext(map) == InstanceTypeChecker::IsBlockContext(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_catch_context_map(map), is_catch_context(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCatchContext(map) == InstanceTypeChecker::IsCatchContext(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_debug_evaluate_context_map(map),
                    is_debug_evaluate_context(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDebugEvaluateContext(map) == InstanceTypeChecker::IsDebugEvaluateContext(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_eval_context_map(map), is_eval_context(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsEvalContext(map) == InstanceTypeChecker::IsEvalContext(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_function_context_map(map),
                    is_function_context(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFunctionContext(map) == InstanceTypeChecker::IsFunctionContext(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_module_context_map(map), is_module_context(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsModuleContext(map) == InstanceTypeChecker::IsModuleContext(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_native_context_map(map), is_native_context(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsNativeContext(map) == InstanceTypeChecker::IsNativeContext(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_script_context_map(map), is_script_context(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsScriptContext(map) == InstanceTypeChecker::IsScriptContext(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_with_context_map(map), is_with_context(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWithContext(map) == InstanceTypeChecker::IsWithContext(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_float64_range_type_map(map),
                    is_turboshaft_float64_range_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftFloat64RangeType(map) == InstanceTypeChecker::IsTurboshaftFloat64RangeType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_float64_set_type_map(map),
                    is_turboshaft_float64_set_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftFloat64SetType(map) == InstanceTypeChecker::IsTurboshaftFloat64SetType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_word32_range_type_map(map),
                    is_turboshaft_word32_range_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord32RangeType(map) == InstanceTypeChecker::IsTurboshaftWord32RangeType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_word32_set_type_map(map),
                    is_turboshaft_word32_set_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord32SetType(map) == InstanceTypeChecker::IsTurboshaftWord32SetType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_word64_range_type_map(map),
                    is_turboshaft_word64_range_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord64RangeType(map) == InstanceTypeChecker::IsTurboshaftWord64RangeType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_word64_set_type_map(map),
                    is_turboshaft_word64_set_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord64SetType(map) == InstanceTypeChecker::IsTurboshaftWord64SetType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turbofan_bitset_type_map(map),
                    is_turbofan_bitset_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanBitsetType(map) == InstanceTypeChecker::IsTurbofanBitsetType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turbofan_heap_constant_type_map(map),
                    is_turbofan_heap_constant_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanHeapConstantType(map) == InstanceTypeChecker::IsTurbofanHeapConstantType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turbofan_other_number_constant_type_map(map),
                    is_turbofan_other_number_constant_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanOtherNumberConstantType(map) == InstanceTypeChecker::IsTurbofanOtherNumberConstantType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turbofan_range_type_map(map),
                    is_turbofan_range_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanRangeType(map) == InstanceTypeChecker::IsTurbofanRangeType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turbofan_union_type_map(map),
                    is_turbofan_union_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanUnionType(map) == InstanceTypeChecker::IsTurbofanUnionType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_small_ordered_hash_map_map(map),
                    is_small_ordered_hash_map(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSmallOrderedHashMap(map) == InstanceTypeChecker::IsSmallOrderedHashMap(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_small_ordered_hash_set_map(map),
                    is_small_ordered_hash_set(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSmallOrderedHashSet(map) == InstanceTypeChecker::IsSmallOrderedHashSet(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_small_ordered_name_dictionary_map(map),
                    is_small_ordered_name_dictionary(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSmallOrderedNameDictionary(map) == InstanceTypeChecker::IsSmallOrderedNameDictionary(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_function_template_info_map(map),
                    instance_type::is_function_template_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFunctionTemplateInfo(map) == InstanceTypeChecker::IsFunctionTemplateInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_object_template_info_map(map),
                    is_object_template_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsObjectTemplateInfo(map) == InstanceTypeChecker::IsObjectTemplateInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_dictionary_template_info_map(map),
                    is_dictionary_template_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDictionaryTemplateInfo(map) == InstanceTypeChecker::IsDictionaryTemplateInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_source_text_module_map(map),
                    is_source_text_module(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSourceTextModule(map) == InstanceTypeChecker::IsSourceTextModule(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_synthetic_module_map(map),
                    is_synthetic_module(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSyntheticModule(map) == InstanceTypeChecker::IsSyntheticModule(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_accessor_info_map(map), is_accessor_info(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAccessorInfo(map) == InstanceTypeChecker::IsAccessorInfo(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_allocation_site_map(map), is_allocation_site(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsAllocationSite(map) == InstanceTypeChecker::IsAllocationSite(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_array_list_map(map), is_array_list(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsArrayList(map) == InstanceTypeChecker::IsArrayList(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_cell_map(map), is_cell(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsCell(map) == InstanceTypeChecker::IsCell(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_context_cell_map(map), is_context_cell(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsContextCell(map) == InstanceTypeChecker::IsContextCell(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_coverage_info_map(map), is_coverage_info(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCoverageInfo(map) == InstanceTypeChecker::IsCoverageInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_cpp_gc_managed_base_map(map),
                    is_cpp_gc_managed_base(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCppGCManagedBase(map) == InstanceTypeChecker::IsCppGCManagedBase(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_cpp_heap_external_object_map(map),
                    is_cpp_heap_external_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCppHeapExternalObject(map) == InstanceTypeChecker::IsCppHeapExternalObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_descriptor_array_map(map),
                    is_descriptor_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDescriptorArray(map) == InstanceTypeChecker::IsDescriptorArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_double_string_cache_map(map),
                    is_double_string_cache(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDoubleStringCache(map) == InstanceTypeChecker::IsDoubleStringCache(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_embedder_data_array_map(map),
                    is_embedder_data_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsEmbedderDataArray(map) == InstanceTypeChecker::IsEmbedderDataArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_feedback_metadata_map(map),
                    is_feedback_metadata(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFeedbackMetadata(map) == InstanceTypeChecker::IsFeedbackMetadata(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_feedback_vector_map(map), is_feedback_vector(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFeedbackVector(map) == InstanceTypeChecker::IsFeedbackVector(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_filler_map(map), is_filler(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsFiller(map) == InstanceTypeChecker::IsFiller(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_free_space_map(map), is_free_space(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsFreeSpace(map) == InstanceTypeChecker::IsFreeSpace(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_hash_seed_wrapper_map(map),
                    is_hash_seed_wrapper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsHashSeedWrapper(map) == InstanceTypeChecker::IsHashSeedWrapper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_hole_map(map), is_hole(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsHole(map) == InstanceTypeChecker::IsHole(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_interceptor_info_map(map),
                    is_interceptor_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInterceptorInfo(map) == InstanceTypeChecker::IsInterceptorInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_mega_dom_handler_map(map),
                    is_mega_dom_handler(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsMegaDomHandler(map) == InstanceTypeChecker::IsMegaDomHandler(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_on_heap_basic_block_profiler_data_map(map),
                    is_on_heap_basic_block_profiler_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOnHeapBasicBlockProfilerData(map) == InstanceTypeChecker::IsOnHeapBasicBlockProfilerData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_preparse_data_map(map), is_preparse_data(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPreparseData(map) == InstanceTypeChecker::IsPreparseData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_property_array_map(map), is_property_array(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPropertyArray(map) == InstanceTypeChecker::IsPropertyArray(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_property_cell_map(map), is_property_cell(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPropertyCell(map) == InstanceTypeChecker::IsPropertyCell(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_scope_info_map(map), is_scope_info(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsScopeInfo(map) == InstanceTypeChecker::IsScopeInfo(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_script_context_table_map(map),
                    is_script_context_table(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsScriptContextTable(map) == InstanceTypeChecker::IsScriptContextTable(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_shared_function_info_map(map),
                    instance_type::is_shared_function_info(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSharedFunctionInfo(map) == InstanceTypeChecker::IsSharedFunctionInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_sort_state_map(map), is_sort_state(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsSortState(map) == InstanceTypeChecker::IsSortState(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_swiss_name_dictionary_map(map),
                    is_swiss_name_dictionary(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSwissNameDictionary(map) == InstanceTypeChecker::IsSwissNameDictionary(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_uninitialized_heap_number_map(map),
                    is_uninitialized_heap_number(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUninitializedHeapNumber(map) == InstanceTypeChecker::IsUninitializedHeapNumber(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_continuation_object_map(map),
                    is_wasm_continuation_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmContinuationObject(map) == InstanceTypeChecker::IsWasmContinuationObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_fast_api_call_data_map(map),
                    is_wasm_fast_api_call_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmFastApiCallData(map) == InstanceTypeChecker::IsWasmFastApiCallData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_wasm_func_ref_map(map), is_wasm_func_ref(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmFuncRef(map) == InstanceTypeChecker::IsWasmFuncRef(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_resume_data_map(map),
                    is_wasm_resume_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmResumeData(map) == InstanceTypeChecker::IsWasmResumeData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_stack_object_map(map),
                    is_wasm_stack_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmStackObject(map) == InstanceTypeChecker::IsWasmStackObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_string_view_iter_map(map),
                    is_wasm_string_view_iter(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmStringViewIter(map) == InstanceTypeChecker::IsWasmStringViewIter(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_wasm_type_info_map(map), is_wasm_type_info(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmTypeInfo(map) == InstanceTypeChecker::IsWasmTypeInfo(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_weak_array_list_map(map), is_weak_array_list(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWeakArrayList(map) == InstanceTypeChecker::IsWeakArrayList(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_weak_cell_map(map), is_weak_cell(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsWeakCell(map) == InstanceTypeChecker::IsWeakCell(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_wasm_array_map(map), is_wasm_array(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsWasmArray(map) == InstanceTypeChecker::IsWasmArray(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_wasm_struct_map(map), is_wasm_struct(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmStruct(map) == InstanceTypeChecker::IsWasmStruct(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_proxy_map_(map), is_js_proxy(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSProxy(map) == InstanceTypeChecker::IsJSProxy(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_deferred_module_namespace_map(map),
                    is_js_deferred_module_namespace(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDeferredModuleNamespace(map) == InstanceTypeChecker::IsJSDeferredModuleNamespace(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_global_object_map_(map),
                    is_js_global_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSGlobalObject(map) == InstanceTypeChecker::IsJSGlobalObject(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_global_proxy_map_(map), is_js_global_proxy(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSGlobalProxy(map) == InstanceTypeChecker::IsJSGlobalProxy(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_special_api_object_map(map),
                    is_js_special_api_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSpecialApiObject(map) == InstanceTypeChecker::IsJSSpecialApiObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_primitive_wrapper_map(map),
                    is_js_primitive_wrapper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSPrimitiveWrapper(map) == InstanceTypeChecker::IsJSPrimitiveWrapper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_last_dummy_api_object_map(map),
                    is_js_last_dummy_api_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSLastDummyApiObject(map) == InstanceTypeChecker::IsJSLastDummyApiObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_data_view_map(map), is_js_data_view(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDataView(map) == InstanceTypeChecker::IsJSDataView(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_rab_gsab_data_view_map(map),
                    is_js_rab_gsab_data_view(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRabGsabDataView(map) == InstanceTypeChecker::IsJSRabGsabDataView(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_detached_typed_array_map(map),
                    is_js_detached_typed_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDetachedTypedArray(map) == InstanceTypeChecker::IsJSDetachedTypedArray(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_array_buffer_map(map), is_js_array_buffer(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayBuffer(map) == InstanceTypeChecker::IsJSArrayBuffer(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_function_without_prototype_map_(map),
                    is_js_function_without_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFunctionWithoutPrototype(map) == InstanceTypeChecker::IsJSFunctionWithoutPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_bigint64_typed_array_constructor_map(map),
                    is_bigint64_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBigint64TypedArrayConstructor(map) == InstanceTypeChecker::IsBigint64TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_biguint64_typed_array_constructor_map(map),
                    is_biguint64_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsBiguint64TypedArrayConstructor(map) == InstanceTypeChecker::IsBiguint64TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_float16_typed_array_constructor_map(map),
                    is_float16_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFloat16TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat16TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_float32_typed_array_constructor_map(map),
                    is_float32_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFloat32TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat32TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_float64_typed_array_constructor_map(map),
                    is_float64_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFloat64TypedArrayConstructor(map) == InstanceTypeChecker::IsFloat64TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_int16_typed_array_constructor_map(map),
                    is_int16_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInt16TypedArrayConstructor(map) == InstanceTypeChecker::IsInt16TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_int32_typed_array_constructor_map(map),
                    is_int32_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInt32TypedArrayConstructor(map) == InstanceTypeChecker::IsInt32TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_int8_typed_array_constructor_map(map),
                    is_int8_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInt8TypedArrayConstructor(map) == InstanceTypeChecker::IsInt8TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_uint16_typed_array_constructor_map(map),
                    is_uint16_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUint16TypedArrayConstructor(map) == InstanceTypeChecker::IsUint16TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_uint32_typed_array_constructor_map(map),
                    is_uint32_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUint32TypedArrayConstructor(map) == InstanceTypeChecker::IsUint32TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_uint8_clamped_typed_array_constructor_map(map),
                    is_uint8_clamped_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUint8ClampedTypedArrayConstructor(map) == InstanceTypeChecker::IsUint8ClampedTypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_uint8_typed_array_constructor_map(map),
                    is_uint8_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUint8TypedArrayConstructor(map) == InstanceTypeChecker::IsUint8TypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_array_constructor_map(map),
                    is_js_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayConstructor(map) == InstanceTypeChecker::IsJSArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_promise_constructor_map(map),
                    is_js_promise_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSPromiseConstructor(map) == InstanceTypeChecker::IsJSPromiseConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_regexp_constructor_map(map),
                    is_js_regexp_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRegExpConstructor(map) == InstanceTypeChecker::IsJSRegExpConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_class_constructor_map(map),
                    is_js_class_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSClassConstructor(map) == InstanceTypeChecker::IsJSClassConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_bound_function_map(map),
                    is_js_bound_function(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSBoundFunction(map) == InstanceTypeChecker::IsJSBoundFunction(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_wrapped_function_map(map),
                    is_js_wrapped_function(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSWrappedFunction(map) == InstanceTypeChecker::IsJSWrappedFunction(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_array_iterator_prototype_map(map),
                    is_js_array_iterator_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayIteratorPrototype(map) == InstanceTypeChecker::IsJSArrayIteratorPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_prototype_map(map),
                    is_js_iterator_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorPrototype(map) == InstanceTypeChecker::IsJSIteratorPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_map_iterator_prototype_map(map),
                    is_js_map_iterator_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapIteratorPrototype(map) == InstanceTypeChecker::IsJSMapIteratorPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_object_prototype_map(map),
                    is_js_object_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSObjectPrototype(map) == InstanceTypeChecker::IsJSObjectPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_promise_prototype_map(map),
                    is_js_promise_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSPromisePrototype(map) == InstanceTypeChecker::IsJSPromisePrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_regexp_prototype_map(map),
                    is_js_regexp_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRegExpPrototype(map) == InstanceTypeChecker::IsJSRegExpPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_set_iterator_prototype_map(map),
                    is_js_set_iterator_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetIteratorPrototype(map) == InstanceTypeChecker::IsJSSetIteratorPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_set_prototype_map(map),
                    is_js_set_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetPrototype(map) == InstanceTypeChecker::IsJSSetPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_string_iterator_prototype_map(map),
                    is_js_string_iterator_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSStringIteratorPrototype(map) == InstanceTypeChecker::IsJSStringIteratorPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_typed_array_prototype_map(map),
                    is_js_typed_array_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTypedArrayPrototype(map) == InstanceTypeChecker::IsJSTypedArrayPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_concat_helper_map(map),
                    is_js_iterator_concat_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorConcatHelper(map) == InstanceTypeChecker::IsJSIteratorConcatHelper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_drop_helper_map(map),
                    is_js_iterator_drop_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorDropHelper(map) == InstanceTypeChecker::IsJSIteratorDropHelper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_filter_helper_map(map),
                    is_js_iterator_filter_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorFilterHelper(map) == InstanceTypeChecker::IsJSIteratorFilterHelper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_flat_map_helper_map(map),
                    is_js_iterator_flat_map_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorFlatMapHelper(map) == InstanceTypeChecker::IsJSIteratorFlatMapHelper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_map_helper_map(map),
                    is_js_iterator_map_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorMapHelper(map) == InstanceTypeChecker::IsJSIteratorMapHelper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_take_helper_map(map),
                    is_js_iterator_take_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorTakeHelper(map) == InstanceTypeChecker::IsJSIteratorTakeHelper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_zip_keyed_helper_map(map),
                    is_js_iterator_zip_keyed_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorZipKeyedHelper(map) == InstanceTypeChecker::IsJSIteratorZipKeyedHelper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_map_key_iterator_map(map),
                    is_js_map_key_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapKeyIterator(map) == InstanceTypeChecker::IsJSMapKeyIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_map_key_value_iterator_map(map),
                    is_js_map_key_value_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapKeyValueIterator(map) == InstanceTypeChecker::IsJSMapKeyValueIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_map_value_iterator_map(map),
                    is_js_map_value_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapValueIterator(map) == InstanceTypeChecker::IsJSMapValueIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_set_key_value_iterator_map(map),
                    is_js_set_key_value_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetKeyValueIterator(map) == InstanceTypeChecker::IsJSSetKeyValueIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_set_value_iterator_map(map),
                    is_js_set_value_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetValueIterator(map) == InstanceTypeChecker::IsJSSetValueIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_async_disposable_stack_map(map),
                    is_js_async_disposable_stack(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAsyncDisposableStack(map) == InstanceTypeChecker::IsJSAsyncDisposableStack(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_sync_disposable_stack_map(map),
                    is_js_sync_disposable_stack(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSyncDisposableStack(map) == InstanceTypeChecker::IsJSSyncDisposableStack(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_async_function_object_map(map),
                    instance_type::is_js_async_function_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAsyncFunctionObject(map) == InstanceTypeChecker::IsJSAsyncFunctionObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_async_generator_object_map(map),
                    is_js_async_generator_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAsyncGeneratorObject(map) == InstanceTypeChecker::IsJSAsyncGeneratorObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_map_map(map), is_js_map(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSMap(map) == InstanceTypeChecker::IsJSMap(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_js_set_map(map), is_js_set(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSSet(map) == InstanceTypeChecker::IsJSSet(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_promise_map(map),
                    instance_type::is_js_promise(Map::instance_type(map.arrow())),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSPromise(map) == InstanceTypeChecker::IsJSPromise(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_js_weak_map_map(map), is_js_weak_map(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSWeakMap(map) == InstanceTypeChecker::IsJSWeakMap(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_js_weak_set_map(map), is_js_weak_set(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSWeakSet(map) == InstanceTypeChecker::IsJSWeakSet(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_arguments_object_map_(map),
                    is_js_arguments_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArgumentsObject(map) == InstanceTypeChecker::IsJSArgumentsObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_array_map_(map), is_js_array(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSArray(map) == InstanceTypeChecker::IsJSArray(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_array_iterator_map(map),
                    is_js_array_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayIterator(map) == InstanceTypeChecker::IsJSArrayIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_async_from_sync_iterator_map(map),
                    is_js_async_from_sync_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAsyncFromSyncIterator(map) == InstanceTypeChecker::IsJSAsyncFromSyncIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_collator_map(map), is_js_collator(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSCollator(map) == InstanceTypeChecker::IsJSCollator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_context_extension_object_map(map),
                    is_js_context_extension_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSContextExtensionObject(map) == InstanceTypeChecker::IsJSContextExtensionObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_date_map(map), is_js_date(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSDate(map) == InstanceTypeChecker::IsJSDate(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_date_time_format_map(map),
                    is_js_date_time_format(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDateTimeFormat(map) == InstanceTypeChecker::IsJSDateTimeFormat(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_display_names_map(map),
                    is_js_display_names(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDisplayNames(map) == InstanceTypeChecker::IsJSDisplayNames(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_duration_format_map(map),
                    is_js_duration_format(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDurationFormat(map) == InstanceTypeChecker::IsJSDurationFormat(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_error_map_(map),
                    instance_type::is_js_error(Map::instance_type(map.arrow())),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSError(map) == InstanceTypeChecker::IsJSError(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_external_object_map(map),
                    is_js_external_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSExternalObject(map) == InstanceTypeChecker::IsJSExternalObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_finalization_registry_map(map),
                    is_js_finalization_registry(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFinalizationRegistry(map) == InstanceTypeChecker::IsJSFinalizationRegistry(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_list_format_map(map), is_js_list_format(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSListFormat(map) == InstanceTypeChecker::IsJSListFormat(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_locale_map(map), is_js_locale(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSLocale(map) == InstanceTypeChecker::IsJSLocale(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_message_object_map(map),
                    is_js_message_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMessageObject(map) == InstanceTypeChecker::IsJSMessageObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_number_format_map(map),
                    is_js_number_format(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSNumberFormat(map) == InstanceTypeChecker::IsJSNumberFormat(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_plural_rules_map(map), is_js_plural_rules(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSPluralRules(map) == InstanceTypeChecker::IsJSPluralRules(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_raw_json_map(map), is_js_raw_json(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSRawJson(map) == InstanceTypeChecker::IsJSRawJson(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_js_regexp_map(map), is_js_regexp(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSRegExp(map) == InstanceTypeChecker::IsJSRegExp(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_regexp_string_iterator_map(map),
                    is_js_regexp_string_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRegExpStringIterator(map) == InstanceTypeChecker::IsJSRegExpStringIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_relative_time_format_map(map),
                    is_js_relative_time_format(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSRelativeTimeFormat(map) == InstanceTypeChecker::IsJSRelativeTimeFormat(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_segment_iterator_map(map),
                    is_js_segment_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSegmentIterator(map) == InstanceTypeChecker::IsJSSegmentIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_segmenter_map(map), is_js_segmenter(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSegmenter(map) == InstanceTypeChecker::IsJSSegmenter(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_segments_map(map), is_js_segments(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSegments(map) == InstanceTypeChecker::IsJSSegments(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_shadow_realm_map(map), is_js_shadow_realm(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSShadowRealm(map) == InstanceTypeChecker::IsJSShadowRealm(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_string_iterator_map(map),
                    is_js_string_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSStringIterator(map) == InstanceTypeChecker::IsJSStringIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_temporal_duration_map(map),
                    is_js_temporal_duration(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalDuration(map) == InstanceTypeChecker::IsJSTemporalDuration(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_temporal_instant_map(map),
                    is_js_temporal_instant(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalInstant(map) == InstanceTypeChecker::IsJSTemporalInstant(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_temporal_plain_date_map(map),
                    is_js_temporal_plain_date(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainDate(map) == InstanceTypeChecker::IsJSTemporalPlainDate(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_temporal_plain_date_time_map(map),
                    is_js_temporal_plain_date_time(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainDateTime(map) == InstanceTypeChecker::IsJSTemporalPlainDateTime(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_temporal_plain_month_day_map(map),
                    is_js_temporal_plain_month_day(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainMonthDay(map) == InstanceTypeChecker::IsJSTemporalPlainMonthDay(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_temporal_plain_time_map(map),
                    is_js_temporal_plain_time(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainTime(map) == InstanceTypeChecker::IsJSTemporalPlainTime(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_temporal_plain_year_month_map(map),
                    is_js_temporal_plain_year_month(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalPlainYearMonth(map) == InstanceTypeChecker::IsJSTemporalPlainYearMonth(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_temporal_zoned_date_time_map(map),
                    is_js_temporal_zoned_date_time(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTemporalZonedDateTime(map) == InstanceTypeChecker::IsJSTemporalZonedDateTime(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_jsv8_break_iterator_map(map),
                    is_jsv8_break_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSV8BreakIterator(map) == InstanceTypeChecker::IsJSV8BreakIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_valid_iterator_wrapper_map(map),
                    is_js_valid_iterator_wrapper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSValidIteratorWrapper(map) == InstanceTypeChecker::IsJSValidIteratorWrapper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_weak_ref_map(map), is_js_weak_ref(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSWeakRef(map) == InstanceTypeChecker::IsJSWeakRef(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_custom_map_wrapper_map(map),
                    is_wasm_custom_map_wrapper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmCustomMapWrapper(map) == InstanceTypeChecker::IsWasmCustomMapWrapper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_exception_package_map(map),
                    is_wasm_exception_package(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmExceptionPackage(map) == InstanceTypeChecker::IsWasmExceptionPackage(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_global_object_map(map),
                    is_wasm_global_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmGlobalObject(map) == InstanceTypeChecker::IsWasmGlobalObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_instance_object_map(map),
                    is_wasm_instance_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmInstanceObject(map) == InstanceTypeChecker::IsWasmInstanceObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_memory_object_map(map),
                    is_wasm_memory_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmMemoryObject(map) == InstanceTypeChecker::IsWasmMemoryObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_module_object_map(map),
                    is_wasm_module_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmModuleObject(map) == InstanceTypeChecker::IsWasmModuleObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_suspending_object_map(map),
                    is_wasm_suspending_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmSuspendingObject(map) == InstanceTypeChecker::IsWasmSuspendingObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_table_object_map(map),
                    is_wasm_table_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmTableObject(map) == InstanceTypeChecker::IsWasmTableObject(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_wasm_tag_object_map(map), is_wasm_tag_object(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmTagObject(map) == InstanceTypeChecker::IsWasmTagObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_value_object_map(map),
                    is_wasm_value_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmValueObject(map) == InstanceTypeChecker::IsWasmValueObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_bigint_map(map), is_bigint(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsBigInt(map) == InstanceTypeChecker::IsBigInt(map->instance_type())"
                );
                let _cmp =
                    cmp_eq_impl_bool(is_js_object_exact_map(map), is_js_object_exact(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSObjectExact(map) == InstanceTypeChecker::IsJSObjectExact(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_fixed_array_exact_map(map),
                    is_fixed_array_exact(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFixedArrayExact(map) == InstanceTypeChecker::IsFixedArrayExact(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_string_map_(map), instance_type::is_string(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsString(map) == InstanceTypeChecker::IsString(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_name_map(map), is_name(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsName(map) == InstanceTypeChecker::IsName(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_primitive_heap_object_map(map),
                    is_primitive_heap_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPrimitiveHeapObject(map) == InstanceTypeChecker::IsPrimitiveHeapObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_promise_reaction_job_task_map(map),
                    instance_type::is_promise_reaction_job_task(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsPromiseReactionJobTask(map) == InstanceTypeChecker::IsPromiseReactionJobTask(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_microtask_map(map), is_microtask(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsMicrotask(map) == InstanceTypeChecker::IsMicrotask(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_data_handler_map(map), is_data_handler(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsDataHandler(map) == InstanceTypeChecker::IsDataHandler(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_struct_map(map), is_struct(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsStruct(map) == InstanceTypeChecker::IsStruct(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_uncompiled_data_with_preparse_data_map(map),
                    is_uncompiled_data_with_preparse_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledDataWithPreparseData(map) == InstanceTypeChecker::IsUncompiledDataWithPreparseData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_uncompiled_data_without_preparse_data_map(map),
                    is_uncompiled_data_without_preparse_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledDataWithoutPreparseData(map) == InstanceTypeChecker::IsUncompiledDataWithoutPreparseData(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_uncompiled_data_map(map), is_uncompiled_data(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncompiledData(map) == InstanceTypeChecker::IsUncompiledData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_regexp_data_map(map), is_regexp_data(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsRegExpData(map) == InstanceTypeChecker::IsRegExpData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_wasm_function_data_map(map),
                    is_wasm_function_data(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmFunctionData(map) == InstanceTypeChecker::IsWasmFunctionData(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_exposed_trusted_object_map(map),
                    is_exposed_trusted_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsExposedTrustedObject(map) == InstanceTypeChecker::IsExposedTrustedObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_trusted_fixed_array_base_map(map),
                    is_trusted_fixed_array_base(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedFixedArrayBase(map) == InstanceTypeChecker::IsTrustedFixedArrayBase(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_trusted_object_map(map), is_trusted_object(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTrustedObject(map) == InstanceTypeChecker::IsTrustedObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_map_map(map), instance_type::is_map(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsMap(map) == InstanceTypeChecker::IsMap(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_hash_table_map(map), is_hash_table(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsHashTable(map) == InstanceTypeChecker::IsHashTable(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_fixed_array_map(map),
                    instance_type::is_fixed_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFixedArray(map) == InstanceTypeChecker::IsFixedArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_weak_fixed_array_map(map),
                    is_weak_fixed_array(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWeakFixedArray(map) == InstanceTypeChecker::IsWeakFixedArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_fixed_array_base_map(map),
                    is_fixed_array_base(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsFixedArrayBase(map) == InstanceTypeChecker::IsFixedArrayBase(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_context_map_(map), is_context(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsContext(map) == InstanceTypeChecker::IsContext(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_float64_type_map(map),
                    is_turboshaft_float64_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftFloat64Type(map) == InstanceTypeChecker::IsTurboshaftFloat64Type(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_word32_type_map(map),
                    is_turboshaft_word32_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord32Type(map) == InstanceTypeChecker::IsTurboshaftWord32Type(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_turboshaft_word64_type_map(map),
                    is_turboshaft_word64_type(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftWord64Type(map) == InstanceTypeChecker::IsTurboshaftWord64Type(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_turboshaft_type_map(map), is_turboshaft_type(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurboshaftType(map) == InstanceTypeChecker::IsTurboshaftType(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_turbofan_type_map(map), is_turbofan_type(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTurbofanType(map) == InstanceTypeChecker::IsTurbofanType(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_small_ordered_hash_table_map(map),
                    is_small_ordered_hash_table(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSmallOrderedHashTable(map) == InstanceTypeChecker::IsSmallOrderedHashTable(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_template_info_with_properties_map(map),
                    is_template_info_with_properties(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTemplateInfoWithProperties(map) == InstanceTypeChecker::IsTemplateInfoWithProperties(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_template_info_map(map), is_template_info(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTemplateInfo(map) == InstanceTypeChecker::IsTemplateInfo(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_module_map(map), is_module(Map::instance_type(map.arrow())));
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsModule(map) == InstanceTypeChecker::IsModule(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(is_wasm_object_map_(map), is_wasm_object(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsWasmObject(map) == InstanceTypeChecker::IsWasmObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_module_namespace_map_(map),
                    is_js_module_namespace(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSModuleNamespace(map) == InstanceTypeChecker::IsJSModuleNamespace(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_special_object_map(map),
                    is_js_special_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSpecialObject(map) == InstanceTypeChecker::IsJSSpecialObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_custom_elements_object_map(map),
                    is_js_custom_elements_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSCustomElementsObject(map) == InstanceTypeChecker::IsJSCustomElementsObject(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_api_object_map(map), is_js_api_object(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSApiObject(map) == InstanceTypeChecker::IsJSApiObject(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_data_view_or_rab_gsab_data_view_map(map),
                    is_js_data_view_or_rab_gsab_data_view(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDataViewOrRabGsabDataView(map) == InstanceTypeChecker::IsJSDataViewOrRabGsabDataView(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_typed_array_map_(map), is_js_typed_array(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSTypedArray(map) == InstanceTypeChecker::IsJSTypedArray(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_array_buffer_view_map(map),
                    is_js_array_buffer_view(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSArrayBufferView(map) == InstanceTypeChecker::IsJSArrayBufferView(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_jsapi_object_with_embedder_slots_map(map),
                    is_jsapi_object_with_embedder_slots(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSAPIObjectWithEmbedderSlots(map) == InstanceTypeChecker::IsJSAPIObjectWithEmbedderSlots(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_typed_array_constructor_map(map),
                    is_typed_array_constructor(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTypedArrayConstructor(map) == InstanceTypeChecker::IsTypedArrayConstructor(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_function_with_prototype_map(map),
                    is_js_function_with_prototype(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFunctionWithPrototype(map) == InstanceTypeChecker::IsJSFunctionWithPrototype(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(is_js_function_map(map), is_js_function(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFunction(map) == InstanceTypeChecker::IsJSFunction(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_function_or_bound_function_or_wrapped_function_map(map),
                    is_js_function_or_bound_function_or_wrapped_function(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSFunctionOrBoundFunctionOrWrappedFunction(map) == InstanceTypeChecker::IsJSFunctionOrBoundFunctionOrWrappedFunction(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_internal_prototype_base_map(map),
                    is_js_internal_prototype_base(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSInternalPrototypeBase(map) == InstanceTypeChecker::IsJSInternalPrototypeBase(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_helper_simple_map(map),
                    is_js_iterator_helper_simple(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorHelperSimple(map) == InstanceTypeChecker::IsJSIteratorHelperSimple(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_zip_helper_map(map),
                    is_js_iterator_zip_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorZipHelper(map) == InstanceTypeChecker::IsJSIteratorZipHelper(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_iterator_helper_map(map),
                    is_js_iterator_helper(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSIteratorHelper(map) == InstanceTypeChecker::IsJSIteratorHelper(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_map_iterator_map(map), is_js_map_iterator(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSMapIterator(map) == InstanceTypeChecker::IsJSMapIterator(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_set_iterator_map(map), is_js_set_iterator(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSSetIterator(map) == InstanceTypeChecker::IsJSSetIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_collection_iterator_map(map),
                    is_js_collection_iterator(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSCollectionIterator(map) == InstanceTypeChecker::IsJSCollectionIterator(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_disposable_stack_base_map(map),
                    is_js_disposable_stack_base(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSDisposableStackBase(map) == InstanceTypeChecker::IsJSDisposableStackBase(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_generator_object_map(map),
                    is_js_generator_object(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSGeneratorObject(map) == InstanceTypeChecker::IsJSGeneratorObject(map->instance_type())");
                let _cmp =
                    cmp_eq_impl_bool(is_js_collection_map(map), is_js_collection(Map::instance_type(map.arrow())));
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSCollection(map) == InstanceTypeChecker::IsJSCollection(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_object_with_embedder_slots_map(map),
                    is_js_object_with_embedder_slots(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSObjectWithEmbedderSlots(map) == InstanceTypeChecker::IsJSObjectWithEmbedderSlots(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_weak_collection_map(map),
                    is_js_weak_collection(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSWeakCollection(map) == InstanceTypeChecker::IsJSWeakCollection(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_js_object_map_(map),
                    instance_type::is_js_object(Map::instance_type(map.arrow())),
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"InstanceTypeChecker::IsJSObject(map) == InstanceTypeChecker::IsJSObject(map->instance_type())"
                );
                let _cmp = cmp_eq_impl_bool(
                    is_js_receiver_map_(map),
                    instance_type::is_js_receiver(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsJSReceiver(map) == InstanceTypeChecker::IsJSReceiver(map->instance_type())");
                let _cmp = cmp_eq_impl_bool(
                    is_callable_js_function_map(map),
                    is_callable_js_function(Map::instance_type(map.arrow())),
                );
                rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsCallableJSFunction(map) == InstanceTypeChecker::IsCallableJSFunction(map->instance_type())");
                // This limit is used in various places as a fast is_js_receiver check.
                check_implies!(is_primitive_heap_object(Map::instance_type(map.arrow())), V8HeapCompressionScheme::compress_object(map.base.base.ptr()) < crate::static_roots::NonJsReceiverMapLimit, c"InstanceTypeChecker::IsPrimitiveHeapObject(map->instance_type()) implies V8HeapCompressionScheme::CompressObject(map.ptr()) < InstanceTypeChecker::kNonJsReceiverMapLimit");
                check_implies!(instance_type::is_js_receiver(Map::instance_type(map.arrow())), V8HeapCompressionScheme::compress_object(map.base.base.ptr()) >= crate::static_roots::NonJsReceiverMapLimit, c"InstanceTypeChecker::IsJSReceiver(map->instance_type()) implies V8HeapCompressionScheme::CompressObject(map.ptr()) >= InstanceTypeChecker::kNonJsReceiverMapLimit");
                check!(
                    (crate::static_roots::NonJsReceiverMapLimit as usize)
                        < ReadOnlySpace::capacity(ReadOnlyHeap::read_only_space(Self::read_only_heap(this))),
                    c"InstanceTypeChecker::kNonJsReceiverMapLimit < read_only_heap()->read_only_space()->Capacity()"
                );
                if instance_type::is_string(Map::instance_type(map.arrow())) {
                    let _cmp = cmp_eq_impl_bool(
                        is_string_map_(map),
                        instance_type::is_string(Map::instance_type(map.arrow())),
                    );
                    rt::check!(
                        _cmp,
                        v8_fatal,
                        c"InstanceTypeChecker::IsString(map) == InstanceTypeChecker::IsString(map->instance_type())"
                    );
                    let _cmp = cmp_eq_impl_bool(is_seq_string_map(map), is_seq_string(Map::instance_type(map.arrow())));
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSeqString(map) == InstanceTypeChecker::IsSeqString(map->instance_type())");
                    let _cmp = cmp_eq_impl_bool(
                        is_external_string_map(map),
                        is_external_string(Map::instance_type(map.arrow())),
                    );
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsExternalString(map) == InstanceTypeChecker::IsExternalString(map->instance_type())");
                    let _cmp = cmp_eq_impl_bool(
                        is_uncached_external_string_map(map),
                        is_uncached_external_string(Map::instance_type(map.arrow())),
                    );
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsUncachedExternalString(map) == InstanceTypeChecker::IsUncachedExternalString(map->instance_type())");
                    let _cmp = cmp_eq_impl_bool(
                        is_internalized_string_map(map),
                        is_internalized_string(Map::instance_type(map.arrow())),
                    );
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsInternalizedString(map) == InstanceTypeChecker::IsInternalizedString(map->instance_type())");
                    let _cmp =
                        cmp_eq_impl_bool(is_cons_string_map(map), is_cons_string(Map::instance_type(map.arrow())));
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsConsString(map) == InstanceTypeChecker::IsConsString(map->instance_type())");
                    let _cmp =
                        cmp_eq_impl_bool(is_sliced_string_map(map), is_sliced_string(Map::instance_type(map.arrow())));
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSlicedString(map) == InstanceTypeChecker::IsSlicedString(map->instance_type())");
                    let _cmp =
                        cmp_eq_impl_bool(is_thin_string_map(map), is_thin_string(Map::instance_type(map.arrow())));
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsThinString(map) == InstanceTypeChecker::IsThinString(map->instance_type())");
                    let _cmp = cmp_eq_impl_bool(
                        is_one_byte_string_map(map),
                        is_one_byte_string(Map::instance_type(map.arrow())),
                    );
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsOneByteString(map) == InstanceTypeChecker::IsOneByteString(map->instance_type())");
                    let _cmp = cmp_eq_impl_bool(
                        is_two_byte_string_map(map),
                        is_two_byte_string(Map::instance_type(map.arrow())),
                    );
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsTwoByteString(map) == InstanceTypeChecker::IsTwoByteString(map->instance_type())");
                    let _cmp =
                        cmp_eq_impl_bool(is_shared_string_map(map), is_shared_string(Map::instance_type(map.arrow())));
                    rt::check!(_cmp, v8_fatal, c"InstanceTypeChecker::IsSharedString(map) == InstanceTypeChecker::IsSharedString(map->instance_type())");
                }
            }
            inc(&raw mut idx);
        }
        // Sanity check the API
        let _cmp = cmp_eq_impl_usize(
            Internals::get_root(this as *mut v8_isolate::Isolate, RootIndex::NullValue as i32),
            ReadOnlyRoots::from_isolate(this).null_value().base.base.base.ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"v8::internal::Internals::GetRoot(reinterpret_cast<v8::Isolate*>(this), static_cast<int>(RootIndex::kNullValue)) == ReadOnlyRoots(this).null_value().ptr()");
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn init(
        this: *mut Self,
        startup_snapshot_data: *mut SnapshotData,
        read_only_snapshot_data: *mut SnapshotData,
        shared_heap_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) -> bool {
        check_eq_3!(
            V8HeapCompressionScheme::base(),
            Self::cage_base(this),
            c"V8HeapCompressionScheme::base() == cage_base()"
        );
        let create_heap_objects = shared_heap_snapshot_data.is_null();
        // We either have both or none.
        let _enable_ro_allocation = rt::scoped(EnableRoAllocationForSnapshotScope::new(this));
        let mut timer = ElapsedTimer::new();
        if create_heap_objects && V8_FLAGS.profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        (*this).time_millis_at_init = Heap::monotonically_increasing_time_in_ms(&raw const (*this).heap);
        <shared_ptr<TaskRunner>>::assign_move(
            &raw mut (*this).task_runner,
            &mut rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                this as *mut v8_isolate::Isolate,
            ))
            .0,
        );
        IsolateGroup::add_isolate(Self::isolate_group(this), this);
        let use_shared_space_isolate = IsolateGroup::shared_space_isolate(Self::isolate_group(this));
        check_implies!(
            Self::is_shared_space_isolate(this),
            true,
            c"is_shared_space_isolate() implies V8_CAN_CREATE_SHARED_HEAP_BOOL"
        );
        (*this).force_slow_path = V8_FLAGS.force_slow_path.to_bool();
        (*this).has_fatal_error = false;
        // The initialization process does not handle memory exhaustion.
        let _always_allocate = rt::scoped(AlwaysAllocateScope::new(Self::heap_mut(this)));
        // We need to initialize code_pages before any on-heap code is allocated to
        // make sure we record all code allocations.
        Self::initialize_code_ranges(this);
        let p = rt::operator_new(size_of::<CompilationCache>()) as *mut CompilationCache;
        CompilationCache::construct(p, this);
        (*this).compilation_cache = p;
        let p_2 = rt::operator_new(size_of::<DescriptorLookupCache>()) as *mut DescriptorLookupCache;
        DescriptorLookupCache::construct(p_2);
        (*this).descriptor_lookup_cache = p_2;
        let p_3 = rt::operator_new(size_of::<AllocationSiteCache>()) as *mut AllocationSiteCache;
        AllocationSiteCache::construct(p_3);
        IsolateData::set_allocation_site_cache(&raw mut (*this).isolate_data, p_3);
        let p_4 = rt::operator_new(size_of::<GlobalHandles>()) as *mut GlobalHandles;
        GlobalHandles::construct(p_4, this);
        (*this).global_handles = p_4;
        (*this).eternal_handles =
            rt::new_at(rt::operator_new(size_of::<EternalHandles>()) as *mut EternalHandles, EternalHandles::new());
        let p_5 = rt::operator_new(size_of::<Bootstrapper>()) as *mut Bootstrapper;
        Bootstrapper::construct(p_5, this);
        (*this).bootstrapper = p_5;
        let p_6 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::construct(p_6, this);
        (*this).load_stub_cache = p_6;
        let p_7 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::construct(p_7, this);
        (*this).store_stub_cache = p_7;
        let p_8 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::construct(p_8, this);
        (*this).define_own_stub_cache = p_8;
        let p_9 = rt::operator_new(size_of::<StubCache>()) as *mut StubCache;
        StubCache::construct(p_9, this);
        (*this).has_stub_cache = p_9;
        (*this).materialized_object_store = rt::new_at(
            rt::operator_new(size_of::<MaterializedObjectStore>()) as *mut MaterializedObjectStore,
            MaterializedObjectStore::new(this),
        );
        (*this).regexp_stack = Stack::make();
        IsolateData::set_regexp_static_result_offsets_vector(
            &raw mut (*this).isolate_data,
            Self::jsregexp_static_offsets_vector(this),
        );
        let p_10 = rt::operator_new(size_of::<DateCache>()) as *mut DateCache;
        DateCache::construct(p_10);
        (*this).date_cache = p_10;
        let p_11 = rt::operator_new(size_of::<Interpreter>()) as *mut Interpreter;
        Interpreter::construct(p_11, this);
        (*this).interpreter = p_11;
        (*this).bigint_processor = Processor::make(rt::new_at(
            rt::operator_new(size_of::<BigIntPlatform>()) as *mut BigIntPlatform,
            BigIntPlatform::new(this),
        ) as *mut bigint::Platform);
        if V8_FLAGS.lazy_compile_dispatcher.to_bool() {
            unique_ptr::<LazyCompileDispatcher, default_delete<LazyCompileDispatcher>>::assign_move_unique_ptr(
                &raw mut (*this).lazy_compile_dispatcher,
                &mut rt::scoped(make_unique_lazy_compile_dispatcher(
                    this,
                    V8::get_current_platform(),
                    V8_FLAGS.stack_size.to_i32() as usize,
                ))
                .0,
            );
        }
        let p_12 = rt::operator_new(size_of::<BaselineBatchCompiler>()) as *mut BaselineBatchCompiler;
        BaselineBatchCompiler::construct(p_12, this);
        (*this).baseline_batch_compiler = p_12;
        let p_13 = rt::operator_new(size_of::<MaglevConcurrentDispatcher>()) as *mut MaglevConcurrentDispatcher;
        MaglevConcurrentDispatcher::construct(p_13, this);
        (*this).maglev_concurrent_dispatcher = p_13;
        // Enable logging before setting up the heap
        V8FileLogger::set_up((*this).v8_file_logger, this);
        <shared_ptr<Recorder>>::assign_move(
            &raw mut (*this).metrics_recorder,
            &mut rt::scoped(make_shared_recorder()).0,
        );
        {
            // Ensure that the thread has a valid stack guard.  The v8::Locker object
            // will ensure this too, but we don't have to use lockers if we are only
            // using one thread.
            rt::scoped!(ExecutionAccess, lock = ExecutionAccess::new(this));
            StackGuard::init_thread(Self::stack_guard(this), &raw const lock);
        }
        // Create LocalIsolate/LocalHeap for the main thread and set state to Running.
        let p_14 = rt::operator_new(size_of::<LocalIsolate>()) as *mut LocalIsolate;
        LocalIsolate::construct(
            p_14,
            this,
            ThreadKind::Main,
            platform::Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address()),
        );
        unique_ptr::<LocalIsolate, default_delete<LocalIsolate>>::reset::<()>(
            &raw mut (*this).main_thread_local_isolate,
            p_14,
        );
        {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Self::heap_mut(this)));
            LocalHeap::unpark(Self::main_thread_local_heap(this));
        }
        // Requires a LocalHeap to be set up to register a GC epilogue callback.
        let p_15 = rt::operator_new(size_of::<InnerPointerToCodeCache>()) as *mut InnerPointerToCodeCache;
        InnerPointerToCodeCache::construct(p_15, this);
        (*this).inner_pointer_to_code_cache = p_15;
        let p_16 = rt::operator_new(size_of::<WasmCodeLookupCache>()) as *mut WasmCodeLookupCache;
        WasmCodeLookupCache::construct(p_16);
        (*this).wasm_code_look_up_cache = p_16;
        // Lock clients_mutex in order to prevent shared GCs from other clients
        // during deserialization.
        rt::scoped!(OptionalRecursiveMutexGuard, clients_guard = OptionalRecursiveMutexGuard::new());
        let safepoint = Self::global_safepoint(this);
        if !safepoint.is_null() && this != GlobalSafepoint::shared_space_isolate(safepoint) {
            OptionalRecursiveMutexGuard::emplace::<RecursiveMutex>(
                &raw mut clients_guard,
                &mut &raw mut (*safepoint).clients_mutex,
            );
            GlobalSafepoint::append_client(safepoint, this);
        }
        (*this).shared_space_isolate = optional::<*mut Self>::from_v_2(use_shared_space_isolate);
        (*this).isolate_data.is_shared_space_isolate_flag = Self::is_shared_space_isolate(this) as u8;
        (*this).isolate_data.uses_shared_heap_flag = Self::has_shared_space(this) as u8;
        (*this).isolate_data.stress_deopt_count = V8_FLAGS.deopt_every_n_times.to_i32() as usize;
        (*this).isolate_data.has_lazy_closures = V8_FLAGS.proto_assign_seq_lazy_func_opt.to_bool() as u8;
        if !use_shared_space_isolate.is_null()
            && !Self::is_shared_space_isolate(this)
            && IncrementalMarking::is_major_marking(Heap::incremental_marking(Self::heap_mut(use_shared_space_isolate)))
        {
            Heap::set_is_shared_marking_flag(&raw mut (*this).heap, true);
        }
        // Set up the object heap.
        Heap::set_up(&raw mut (*this).heap, Self::main_thread_local_heap(this));
        MicrotaskQueue::set_up_default_microtask_queue(this);
        Self::initialize_is_short_builtin_calls_enabled(this);
        if !create_heap_objects {
            // Must be done before deserializing RO space, since RO space may contain
            // builtin Code objects which point into the (potentially remapped)
            // embedded blob.
            Self::maybe_remap_embedded_builtins_into_code_range(this);
        }
        // Must be done before deserializing RO space since the deserialization
        // process refers to these data structures.
        ExternalReferenceTable::init_isolate_independent(
            IsolateData::external_reference_table(&raw mut (*this).isolate_data),
            IsolateGroup::external_ref_table(Self::isolate_group(this)),
        );
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::initialize::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS },
            { ExternalPointerTableEntry::IS_WRITE_PROTECTED },
        >(&raw mut (*Self::external_pointer_table(this)).base.base);
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::attach_space_to_read_only_segments::<
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX },
        >(
            &raw mut (*Self::external_pointer_table(this)).base.base,
            Heap::read_only_external_pointer_space(Self::heap_mut(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
        );
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::initialize::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS },
            { CppHeapPointerTableEntry::IS_WRITE_PROTECTED },
        >(&raw mut (*Self::cpp_heap_pointer_table(this)).base.base);
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::initialize::<
            { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::TAG_AND_MARK_BIT_MASK },
            { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::NUM_READ_ONLY_SEGMENTS },
            { TrustedPointerTableEntry::IS_WRITE_PROTECTED },
        >(Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>);
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::attach_space_to_read_only_segments::<
            { SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::END_OF_READ_ONLY_INDEX },
        >(
            Self::trusted_pointer_table(this) as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            Heap::read_only_trusted_pointer_space(Self::heap_mut(this)),
        );
        {
            // LocalHeap initialization requires the TLS variable to be set already.
            // However, we can't move set_isolate_thread_locals here because the marking
            // barrier isn't setup yet.
            let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(this));
            IsolateGroup::setup_read_only_heap(Self::isolate_group(this), this, read_only_snapshot_data, can_rehash);
            Heap::set_up_spaces(&raw mut (*this).heap);
        }
        let current_data = Self::current_per_isolate_thread_data();
        Self::set_isolate_thread_locals(this, current_data);
        if Self::owns_string_tables(this) {
            unique_ptr::<StringTable, default_delete<StringTable>>::assign_move_unique_ptr(
                &raw mut (*this).string_table,
                &mut rt::scoped(make_unique_isolate::<Self, StringTable>(this)).0,
            );
            unique_ptr::<StringForwardingTable, default_delete<StringForwardingTable>>::assign_move_unique_ptr(
                &raw mut (*this).string_forwarding_table,
                &mut rt::scoped(make_unique_isolate::<Self, StringForwardingTable>(this)).0,
            );
        } else {
            // Only refer to shared string table after attaching to the shared isolate.
        }
        let code_cage: *mut VirtualMemoryCage = if !Heap::code_range(&raw mut (*this).heap).is_null() {
            Heap::code_range(&raw mut (*this).heap) as *mut VirtualMemoryCage
        } else {
            check!((*this).jitless, c"jitless_");
            // In jitless mode the code space pages will be allocated in the main
            // pointer compression cage.
            IsolateGroup::get_ptr_compr_cage((*this).isolate_group)
        };
        (*this).code_cage_base =
            ExternalCodeCompressionScheme::prepare_cage_base_address(VirtualMemoryCage::base(code_cage));
        check_eq_3!(
            ExternalCodeCompressionScheme::base(),
            (*this).code_cage_base,
            c"ExternalCodeCompressionScheme::base() == code_cage_base_"
        );
        // Ensure that ExternalCodeCompressionScheme is applicable to all objects
        // stored in the code cage.
        let base = VirtualMemoryCage::base(code_cage).wrapping_add(HEAP_OBJECT_TAG as usize);
        let last = base.wrapping_add(VirtualMemoryCage::size(code_cage)).wrapping_sub(TAGGED_SIZE as usize);
        let upper_bound = base.wrapping_add(PTR_COMPR_CAGE_RESERVATION_SIZE).wrapping_sub(TAGGED_SIZE as usize);
        check_eq_3!(
            base,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(base)),
            c"base == ComprScheme::DecompressTagged(ComprScheme::CompressAny(base))"
        );
        check_eq_3!(
            last,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(last)),
            c"last == ComprScheme::DecompressTagged(ComprScheme::CompressAny(last))"
        );
        check_eq_3!(
            upper_bound,
            ExternalCodeCompressionScheme::decompress_tagged(ExternalCodeCompressionScheme::compress_any(upper_bound)),
            c"upper_bound == ComprScheme::DecompressTagged( ComprScheme::CompressAny(upper_bound))"
        );
        ExternalEntityTable::<JSDispatchEntry, 536870912>::initialize::<
            { ExternalEntityTable::<JSDispatchEntry, 536870912>::TAG_AND_MARK_BIT_MASK },
            { ExternalEntityTable::<JSDispatchEntry, 536870912>::NUM_READ_ONLY_SEGMENTS },
            { JSDispatchEntry::IS_WRITE_PROTECTED },
        >(Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>);
        ExternalReferenceTable::init(IsolateData::external_reference_table(&raw mut (*this).isolate_data), this);
        if Self::owns_shareable_data(this) {
            (*this).isolate_data.shared_external_pointer_table = rt::new_at(
                rt::operator_new(size_of::<ExternalPointerTable>()) as *mut ExternalPointerTable,
                ExternalPointerTable::new(),
            );
            let p_17 = rt::operator_new(size_of::<ExternalPointerTableSpace>()) as *mut ExternalPointerTableSpace;
            *p_17 = rt::zeroed!(ExternalPointerTableSpace);
            ExternalPointerTableSpace::construct(p_17);
            (*this).shared_external_pointer_space = p_17;
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::initialize::<
                { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::TAG_AND_MARK_BIT_MASK },
                { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::NUM_READ_ONLY_SEGMENTS },
                { ExternalPointerTableEntry::IS_WRITE_PROTECTED },
            >(&raw mut (*Self::shared_external_pointer_table(this)).base.base);
        } else {
            (*this).isolate_data.shared_external_pointer_table =
                (*Self::shared_space_isolate(this)).isolate_data.shared_external_pointer_table;
            (*this).shared_external_pointer_space = (*Self::shared_space_isolate(this)).shared_external_pointer_space;
        }
        if Self::owns_shareable_data(this) {
            (*this).isolate_data.shared_trusted_pointer_table = rt::new_at(
                rt::operator_new(size_of::<TrustedPointerTable>()) as *mut TrustedPointerTable,
                TrustedPointerTable::new(),
            );
            let p_17 = rt::operator_new(size_of::<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>())
                as *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>;
            *p_17 = rt::zeroed!(ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>);
            ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::construct(p_17);
            (*this).shared_trusted_pointer_space = p_17;
            ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::initialize::<
                { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::TAG_AND_MARK_BIT_MASK },
                { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::NUM_READ_ONLY_SEGMENTS },
                { TrustedPointerTableEntry::IS_WRITE_PROTECTED },
            >(Self::shared_trusted_pointer_table(this)
                as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>);
        } else {
            (*this).isolate_data.shared_trusted_pointer_table =
                (*Self::shared_space_isolate(this)).isolate_data.shared_trusted_pointer_table;
            (*this).shared_trusted_pointer_space = (*Self::shared_space_isolate(this)).shared_trusted_pointer_space;
        }
        let read_only_js_dispatch_table_space = Heap::read_only_js_dispatch_table_space(Self::heap_mut(this));
        // To avoid marking trying to write to these read-only cells they are
        // allocated black. Target code objects in the read-only dispatch table are
        // read-only code objects.

        ExternalEntityTable::<JSDispatchEntry, 536870912>::attach_space_to_read_only_segments::<
            { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX },
        >(
            Self::js_dispatch_table(this) as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            read_only_js_dispatch_table_space,
        );
        WasmEngine::add_isolate(get_wasm_engine(), this);
        // Initialize the central stack for JSPI/WasmFX:
        let mut stack = StackMemory::get_central_stack_view(this);
        (*StackMemory::jmpbuf(stack)).state = StackState::Active;
        VectorStackMemory::emplace_back_14::<StackMemory, default_delete<StackMemory>, (), ()>(
            Self::wasm_stacks(this),
            &raw mut stack,
        );
        StackMemory::set_index(stack, 0);
        IsolateData::set_active_stack(
            &raw mut (*this).isolate_data,
            (*VectorStackMemory::index_mut(Self::wasm_stacks(this), 0)).get(),
        );
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
            print_f(
                c"Set up central stack object (limit: %p, base: %p)\n".as_ptr(),
                rt::va!(StackMemory::jslimit(stack), StackMemory::base(stack) as *mut rt::c_void),
            );
        }
        (*this).isolate_data.cpu_features = CpuFeatures::supported_features();
        if (*this).setup_delegate.is_null() {
            (*this).setup_delegate = rt::new_at(
                rt::operator_new(size_of::<SetupIsolateDelegate>()) as *mut SetupIsolateDelegate,
                SetupIsolateDelegate::new(),
            );
        }
        if !V8_FLAGS.inline_new.to_bool() {
            Heap::disable_inline_allocation(&raw mut (*this).heap);
        }
        if !SetupIsolateDelegate::dyn_setup_heap((*this).setup_delegate, this, create_heap_objects) {
            V8::fatal_process_out_of_memory(this, c"heap object creation".as_ptr(), NO_OOM_DETAILS.p());
        }
        if create_heap_objects {
            // Terminate the startup and shared heap object caches so we can iterate.
            vector::<TaggedObject, allocator<TaggedObject>>::push_back_move(
                &raw mut (*this).startup_object_cache,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(this).undefined_value().base.base.base),
            );
            vector::<TaggedObject, allocator<TaggedObject>>::push_back_move(
                &raw mut (*this).shared_heap_object_cache,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(this).undefined_value().base.base.base),
            );
        }
        Self::initialize_thread_local(this);
        // Profiler has to be created after ThreadLocal is initialized
        // because it makes use of interrupts.
        let p_17 = rt::operator_new(size_of::<TracingCpuProfilerImpl>()) as *mut TracingCpuProfilerImpl;
        TracingCpuProfilerImpl::construct(p_17, this);
        unique_ptr::<TracingCpuProfilerImpl, default_delete<TracingCpuProfilerImpl>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).tracing_cpu_profiler,
            p_17,
        );
        Bootstrapper::initialize((*this).bootstrapper, create_heap_objects);
        if create_heap_objects {
            let p_18 =
                rt::operator_new(size_of::<BuiltinsConstantsTableBuilder>()) as *mut BuiltinsConstantsTableBuilder;
            BuiltinsConstantsTableBuilder::construct(p_18, this);
            (*this).builtins_constants_table_builder = p_18;
            if V8_FLAGS.concurrent_builtin_generation.to_bool() {
                let p_19 =
                    rt::operator_new(size_of::<OptimizingCompileDispatcher>()) as *mut OptimizingCompileDispatcher;
                OptimizingCompileDispatcher::construct(
                    p_19,
                    this,
                    IsolateGroup::optimizing_compile_task_executor((*this).isolate_group),
                );
                (*this).optimizing_compile_dispatcher = p_19;
                OptimizingCompileDispatcher::set_finalize((*this).optimizing_compile_dispatcher, false);
            }
            SetupIsolateDelegate::dyn_setup_builtins((*this).setup_delegate, this, true);
            if V8_FLAGS.concurrent_builtin_generation.to_bool() {
                if !(*this).optimizing_compile_dispatcher.is_null() {
                    OptimizingCompileDispatcher::destroy((*this).optimizing_compile_dispatcher);
                    rt::operator_delete((*this).optimizing_compile_dispatcher as *mut rt::c_void);
                }
                (*this).optimizing_compile_dispatcher = std::ptr::null_mut::<OptimizingCompileDispatcher>();
            }
            BuiltinsConstantsTableBuilder::finalize((*this).builtins_constants_table_builder);
            if !(*this).builtins_constants_table_builder.is_null() {
                BuiltinsConstantsTableBuilder::destroy((*this).builtins_constants_table_builder);
                rt::operator_delete((*this).builtins_constants_table_builder as *mut rt::c_void);
            }
            (*this).builtins_constants_table_builder = std::ptr::null_mut::<BuiltinsConstantsTableBuilder>();
            Self::create_and_set_embedded_blob(this);
        } else {
            SetupIsolateDelegate::dyn_setup_builtins((*this).setup_delegate, this, false);
        }
        if (V8_FLAGS.trace_turbo.to_bool()
            || V8_FLAGS.trace_turbo_graph.to_bool()
            || V8_FLAGS.turbo_profiling.to_bool()
            || V8_FLAGS.print_turbolev_frontend.to_bool()
            || V8_FLAGS.print_turbolev_inline_functions.to_bool())
            && !V8_FLAGS.concurrent_turbo_tracing.to_bool()
        {
            print_f(c"Concurrent recompilation has been disabled for tracing.\n".as_ptr(), rt::va!());
        } else if OptimizingCompileDispatcher::enabled() {
            let p_18 = rt::operator_new(size_of::<OptimizingCompileDispatcher>()) as *mut OptimizingCompileDispatcher;
            OptimizingCompileDispatcher::construct(
                p_18,
                this,
                IsolateGroup::optimizing_compile_task_executor((*this).isolate_group),
            );
            (*this).optimizing_compile_dispatcher = p_18;
        }
        // Initialize before deserialization since collections may occur,
        // clearing/updating ICs (and thus affecting tiering decisions).
        (*this).tiering_manager =
            rt::new_at(rt::operator_new(size_of::<TieringManager>()) as *mut TieringManager, TieringManager::new(this));
        if !create_heap_objects {
            // If we are deserializing, read the state into the now-empty heap.
            rt::object!(
                shared_heap_deserializer =
                    SharedHeapDeserializer::construct(this, shared_heap_snapshot_data, can_rehash)
            );
            SharedHeapDeserializer::deserialize_into_isolate(shared_heap_deserializer);
            rt::object!(startup_deserializer = StartupDeserializer::construct(this, startup_snapshot_data, can_rehash));
            StartupDeserializer::deserialize_into_isolate(startup_deserializer);
        }
        Self::initialize_builtin_js_dispatch_table(this);
        Interpreter::initialize((*this).interpreter);
        Heap::notify_deserialization_complete(&raw mut (*this).heap);
        if !(*this).setup_delegate.is_null() {
            SetupIsolateDelegate::delete((*this).setup_delegate);
        }
        (*this).setup_delegate = std::ptr::null_mut::<SetupIsolateDelegate>();
        Builtins::InitializeIsolateDataTables(this);
        // Extra steps in the logger after the heap has been set up.
        V8FileLogger::late_setup((*this).v8_file_logger, this);
        if FlagValues::PRINT_BUILTIN_CODE.to_bool() {
            Builtins::PrintBuiltinCode(Self::builtins(this));
        }
        if V8_FLAGS.print_builtin_size.to_bool() {
            Builtins::PrintBuiltinSize(Self::builtins(this));
        }
        // Finish initialization of ThreadLocal after deserialization is done.
        Self::clear_exception(this);
        Self::clear_pending_message(this);
        // Quiet the heap NaN if needed on target platform.
        if V8_FLAGS.trace_turbo.to_bool() {
            // Create an empty file.
            {
                rt::temp!(t, string);
                rt::temp!(t_2, ofstream);
                ofstream::construct_with_s(
                    t_2.p(),
                    string::c_str({
                        Self::get_turbo_cfg_file_name(t.p(), this);
                        t.live()
                    }),
                    ios_base::TRUNC,
                );
                t_2.live();
            }
        }
        TaggedObject::assign(
            &raw mut (*this).isolate_data.continuation_preserved_embedder_data,
            FactoryBase::<Factory>::undefined_value(Self::factory(this) as *mut FactoryBase<Factory>).deref().base.base,
        );
        {
            let _scope = rt::scoped(HandleScope::new(this));
            let p_18 = rt::operator_new(size_of::<AstStringConstants>()) as *mut AstStringConstants;
            AstStringConstants::construct(p_18, this, HashSeed::from_isolate(this));
            (*this).ast_string_constants = p_18;
        }
        (*this).initialized_from_snapshot = !create_heap_objects;
        if V8_FLAGS.stress_sampling_allocation_profiler.to_i32() > 0 {
            let sample_interval = V8_FLAGS.stress_sampling_allocation_profiler.to_i32() as usize;
            let stack_depth: i32 = 128;
            let sampling_flags = v8_profiler::HeapProfiler::SAMPLING_FORCE_GC;
            HeapProfiler::start_sampling_heap_profiler(
                Heap::heap_profiler(Self::heap_mut(this)),
                sample_interval,
                stack_depth,
                sampling_flags,
                None,
            );
        }
        if create_heap_objects && V8_FLAGS.profile_deserialization.to_bool() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(c"[Initializing isolate from scratch took %0.3f ms]\n".as_ptr(), rt::va!(ms));
        }
        // A read-only heap deserialized from a snapshot was already protected when
        // it was set up. One created from scratch only has its holes now.
        if create_heap_objects {
            ReadOnlyHeap::decommit_guard_regions(Self::read_only_heap(this), this);
        }
        // Isolate initialization allocates long-lived objects directly in old space.
        // Crash keys are process-wide; only record pointer crash keys for the main
        // isolate so worker isolates do not overwrite them.
        if IsolateGroup::main_isolate(Self::isolate_group(this)) == this {
            Self::add_crash_keys_for_isolate_and_heap_pointers(this);
        }
        (*this).initialized = true;
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Initializes the current thread to run this Isolate.
    /// Not thread-safe. Multiple threads should not Enter/Exit the same isolate
    /// at the same time, this should be prevented using external locking.
    pub unsafe fn enter(this: *mut Self) {
        let mut current_isolate: *mut Self = std::ptr::null_mut::<Self>();
        let current_data = Self::current_per_isolate_thread_data();
        // Set the stack start for the main thread that enters the isolate.
        Heap::set_stack_start(Self::heap_mut(this));
        if !current_data.is_null() {
            current_isolate = (*current_data).isolate;
            if current_isolate == this {
                let entry_stack =
                    __atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::load(
                        &raw const (*this).entry_stack.base,
                        MEMORY_ORDER_SEQ_CST,
                    );
                // Same thread re-enters the isolate, no need to re-init anything.
                (*entry_stack).entry_count = (*entry_stack).entry_count.wrapping_add(1);
                return;
            }
        }
        let data = Self::find_or_allocate_per_thread_data_for_this_thread(this);
        let item = rt::new_at(rt::operator_new(size_of::<EntryStackItem>()) as *mut EntryStackItem, EntryStackItem::new(current_data, current_isolate, __atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::to_entry_stack_item_ptr(&raw const (*this).entry_stack.base)));
        AtomicPtr::<*mut EntryStackItem>::assign(&raw mut (*this).entry_stack, item);
        Self::set_isolate_thread_locals(this, data);
        // In case it's the first time some thread enters the isolate.
        Self::set_thread_id(this, PerIsolateThreadData::thread_id(data));
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Exits the current thread. The previously entered Isolate is restored
    /// for the thread.
    /// Not thread-safe. Multiple threads should not Enter/Exit the same isolate
    /// at the same time, this should be prevented using external locking.
    pub unsafe fn exit(this: *mut Self) {
        let current_entry_stack =
            __atomic_base::<*mut EntryStackItem, __cxx_atomic_base_impl<*mut EntryStackItem>>::load(
                &raw const (*this).entry_stack.base,
                MEMORY_ORDER_SEQ_CST,
            );
        (*current_entry_stack).entry_count = (*current_entry_stack).entry_count.wrapping_sub(1);
        if (*current_entry_stack).entry_count > 0 {
            return;
        }
        // Pop the stack.
        AtomicPtr::<*mut EntryStackItem>::assign(&raw mut (*this).entry_stack, (*current_entry_stack).previous_item);
        let previous_thread_data = (*current_entry_stack).previous_thread_data;
        let previous_isolate = (*current_entry_stack).previous_isolate;
        if !current_entry_stack.is_null() {
            rt::operator_delete(current_entry_stack as *mut rt::c_void);
        }
        // Reinit the current thread for the isolate it was running before this one.
        Self::set_isolate_thread_locals(previous_isolate, previous_thread_data);
    }

    pub unsafe fn set_optimizing_compile_dispatcher_for_testing(
        this: *mut Self,
        dispatcher: *mut OptimizingCompileDispatcher,
    ) -> *mut OptimizingCompileDispatcher {
        exchange_2::<*mut OptimizingCompileDispatcher>(&raw mut (*this).optimizing_compile_dispatcher, dispatcher)
    }

    pub unsafe fn new_persistent_handles(
        this: *mut Self,
    ) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        make_unique_isolate::<Self, PersistentHandles>(this)
    }

    pub unsafe fn dump_and_reset_stats(this: *mut Self) {
        if V8_FLAGS.trace_turbo_stack_accesses.to_bool() {
            rt::object!(os = StdoutStream::construct());
            let mut total_loads: usize = 0;
            let mut total_stores: usize = 0;
            ostream::shl(print_str(os as *mut ostream, c"=== Stack access counters === ".as_ptr()), Some(endl));
            if (*STACK_ACCESS_COUNT_MAP.p()).is_null() {
                print_str(os as *mut ostream, c"No stack accesses in optimized/wasm functions found.".as_ptr());
            } else {
                ostream::shl(
                    ostream::shl_usize(
                        print_str(os as *mut ostream, c"Number of optimized/wasm stack-access functions: ".as_ptr()),
                        MapUsizePairString::size(*STACK_ACCESS_COUNT_MAP.p()),
                    ),
                    Some(endl),
                );
                let mut it = MapUsizePairString::cbegin(*STACK_ACCESS_COUNT_MAP.p());
                while ne_tree_const_iterator::<string, pair<usize, usize>, TreeNodeUsizePairString>(
                    it,
                    MapUsizePairString::cend::<TreeNodeUsizePairString>(*STACK_ACCESS_COUNT_MAP.p()),
                ) {
                    {
                        rt::scoped!(
                            string,
                            function_name = string::new_copy(
                                &raw const (*__map_const_iterator::<TreeConstIteratorStringUsize>::deref(
                                    &raw const it
                                ))
                                .first
                            )
                        );
                        let per_func_count =
                            (*__map_const_iterator::<TreeConstIteratorStringUsize>::deref(&raw const it)).second;
                        ostream::shl(
                            ostream::shl_usize(
                                print_str(
                                    ostream::shl_usize(
                                        print_str(
                                            print_string(
                                                print_str(os as *mut ostream, c"Name: ".as_ptr()),
                                                &raw const function_name,
                                            ),
                                            c", Loads: ".as_ptr(),
                                        ),
                                        per_func_count.first,
                                    ),
                                    c", Stores: ".as_ptr(),
                                ),
                                per_func_count.second,
                            ),
                            Some(endl),
                        );
                        total_loads = total_loads.wrapping_add(per_func_count.first);
                        total_stores = total_stores.wrapping_add(per_func_count.second);
                    }
                    __map_const_iterator::<TreeConstIteratorStringUsize>::post_inc(&raw mut it, 0);
                }
                ostream::shl(
                    ostream::shl_usize(
                        print_str(
                            ostream::shl_usize(print_str(os as *mut ostream, c"Total Loads: ".as_ptr()), total_loads),
                            c", Total Stores: ".as_ptr(),
                        ),
                        total_stores,
                    ),
                    Some(endl),
                );
                *STACK_ACCESS_COUNT_MAP.p() = std::ptr::null_mut::<MapUsizePairString>();
            }
        }
        if !eq_x::<CompilationStatistics>((*this).turbo_statistics, std::ptr::null_mut::<rt::c_void>()) {
            rt::object!(os = StdoutStream::construct());
            if V8_FLAGS.turbo_stats.to_bool() {
                let ps = AsPrintableStatistics {
                    compiler: c"Turbofan".as_ptr(),
                    s: (*this).turbo_statistics.deref(),
                    machine_output: false,
                };
                ostream::shl(print_as_printable_statistics(os as *mut ostream, &raw const ps), Some(endl));
            }
            if V8_FLAGS.turbo_stats_nvp.to_bool() {
                let ps = AsPrintableStatistics {
                    compiler: c"Turbofan".as_ptr(),
                    s: (*this).turbo_statistics.deref(),
                    machine_output: true,
                };
                ostream::shl(print_as_printable_statistics(os as *mut ostream, &raw const ps), Some(endl));
            }
            <shared_ptr<CompilationStatistics>>::reset(&raw mut (*this).turbo_statistics);
        }
        if !eq_x::<CompilationStatistics>((*this).maglev_statistics, std::ptr::null_mut::<rt::c_void>()) {
            rt::object!(os = StdoutStream::construct());
            if V8_FLAGS.maglev_stats.to_bool() {
                let ps = AsPrintableStatistics {
                    compiler: c"Maglev".as_ptr(),
                    s: (*this).maglev_statistics.deref(),
                    machine_output: false,
                };
                ostream::shl(print_as_printable_statistics(os as *mut ostream, &raw const ps), Some(endl));
            }
            if V8_FLAGS.maglev_stats_nvp.to_bool() {
                let ps = AsPrintableStatistics {
                    compiler: c"Maglev".as_ptr(),
                    s: (*this).maglev_statistics.deref(),
                    machine_output: true,
                };
                ostream::shl(print_as_printable_statistics(os as *mut ostream, &raw const ps), Some(endl));
            }
            <shared_ptr<CompilationStatistics>>::reset(&raw mut (*this).maglev_statistics);
        }
        // TODO(7424): There is no public API for the {WasmEngine} yet. So for now we
        // just dump and reset the engines statistics together with the Isolate.
        if V8_FLAGS.turbo_stats_wasm.to_bool() {
            WasmEngine::dump_and_reset_turbo_statistics(get_wasm_engine());
        }
        if V8_FLAGS.trace_number_string_cache.to_bool() {
            Self::print_number_string_cache_stats(this, c"DumpAndResetStats".as_ptr(), true);
        }
    }

    pub unsafe fn dump_and_reset_builtins_profile_data(this: *mut Self) {
        if BasicBlockProfiler::has_data(BasicBlockProfiler::get(), this) {
            if !V8_FLAGS.turbo_profiling_output.to_str().is_null() {
                let f = fopen(V8_FLAGS.turbo_profiling_output.to_str(), c"w".as_ptr());
                if f.is_null() {
                    fatal!(
                        c"Unable to open file \"%s\" for writing.\n".as_ptr(),
                        V8_FLAGS.turbo_profiling_output.value()
                    );
                }
                rt::object!(pgo_stream = OFStream::construct(f));
                BasicBlockProfiler::log(BasicBlockProfiler::get(), this, pgo_stream as *mut ostream);
            } else {
                rt::object!(out = StdoutStream::construct());
                BasicBlockProfiler::print(BasicBlockProfiler::get(), this, out as *mut ostream);
            }
            BasicBlockProfiler::reset_counts(BasicBlockProfiler::get(), this);
        }
    }

    pub unsafe fn increase_concurrent_optimization_priority(
        this: *mut Self,
        kind: CodeKind,
        function: Tagged<SharedFunctionInfo>,
    ) {
        OptimizingCompileDispatcher::prioritize(Self::optimizing_compile_dispatcher(this), function);
    }

    /// Flushes all pending concurrent optimization jobs from the optimizing
    /// compile dispatcher's queue.
    pub unsafe fn abort_concurrent_optimization(this: *mut Self, behavior: BlockingBehavior) {
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::flush(Self::optimizing_compile_dispatcher(this), behavior);
        }
        if MaglevConcurrentDispatcher::is_enabled(Self::maglev_concurrent_dispatcher(this)) {
            MaglevConcurrentDispatcher::flush(Self::maglev_concurrent_dispatcher(this), behavior);
        }
    }

    /// Waits until all concurrent optimization jobs of this Isolate have
    /// finished. Finished jobs request an interrupt for installing their code, so
    /// they are finalized the next time interrupts are handled.
    pub unsafe fn wait_for_concurrent_optimization_jobs(this: *mut Self) {
        if Self::concurrent_recompilation_enabled(this) {
            OptimizingCompileDispatcher::wait_until_compilation_jobs_done(Self::optimizing_compile_dispatcher(this));
        }
        if MaglevConcurrentDispatcher::is_enabled(Self::maglev_concurrent_dispatcher(this)) {
            MaglevConcurrentDispatcher::await_compile_jobs(Self::maglev_concurrent_dispatcher(this));
        }
    }

    pub unsafe fn get_turbo_statistics(this: *mut Self) -> shared_ptr<CompilationStatistics> {
        if eq_x::<CompilationStatistics>((*this).turbo_statistics, std::ptr::null_mut::<rt::c_void>()) {
            let p = Malloced::operator_new(size_of::<CompilationStatistics>()) as *mut CompilationStatistics;
            *p = rt::zeroed!(CompilationStatistics);
            CompilationStatistics::construct(p);
            <shared_ptr<CompilationStatistics>>::reset_with_p(&raw mut (*this).turbo_statistics, p);
        }
        <shared_ptr<CompilationStatistics>>::new_copy((*this).turbo_statistics)
    }

    pub unsafe fn get_maglev_statistics(this: *mut Self) -> shared_ptr<CompilationStatistics> {
        if eq_x::<CompilationStatistics>((*this).maglev_statistics, std::ptr::null_mut::<rt::c_void>()) {
            let p = Malloced::operator_new(size_of::<CompilationStatistics>()) as *mut CompilationStatistics;
            *p = rt::zeroed!(CompilationStatistics);
            CompilationStatistics::construct(p);
            <shared_ptr<CompilationStatistics>>::reset_with_p(&raw mut (*this).maglev_statistics, p);
        }
        <shared_ptr<CompilationStatistics>>::new_copy((*this).maglev_statistics)
    }

    pub unsafe fn get_code_tracer(this: *mut Self) -> *mut CodeTracer {
        if Self::code_tracer(this).is_null() {
            let p = Malloced::operator_new(size_of::<CodeTracer>()) as *mut CodeTracer;
            CodeTracer::construct(p, Self::id(this));
            Self::set_code_tracer(this, p);
        }
        Self::code_tracer(this)
    }

    pub unsafe fn use_optimizer(this: *mut Self) -> bool {
        // TODO(v8:7700): Update this predicate for a world with multiple tiers.
        (V8_FLAGS.turbofan.to_bool() || V8_FLAGS.maglev.to_bool())
            && !(*this).serializer_enabled
            && CpuFeatures::supports_optimizer()
            && !Self::is_precise_count_code_coverage(this)
    }

    pub unsafe fn needs_detailed_optimized_code_line_info(this: *const Self) -> bool {
        Self::needs_source_positions(this) || Self::detailed_source_positions_for_profiling(this)
    }

    pub unsafe fn is_logging_code_creation(this: *const Self) -> bool {
        V8FileLogger::is_listening_to_code_events(Self::v8_file_logger(this))
            || Self::is_profiling(this)
            || V8_FLAGS.log_function_events.to_bool()
            || Logger::is_listening_to_code_events(Self::logger(this))
    }

    pub unsafe fn allows_code_compaction(this: *const Self) -> bool {
        V8_FLAGS.compact_code_space.to_bool() && Logger::allows_code_compaction(Self::logger(this))
    }

    pub unsafe fn needs_source_positions(this: *const Self) -> bool {
        // Static conditions.
        // Dynamic conditions; changing any of these conditions triggers source
        // position collection for the entire heap
        // (collect_source_positions_for_all_bytecode_arrays).
        V8_FLAGS.trace_deopt.to_bool()
            || V8_FLAGS.trace_turbo.to_bool()
            || V8_FLAGS.trace_turbo_graph.to_bool()
            || V8_FLAGS.turbo_profiling.to_bool()
            || V8_FLAGS.print_maglev_code.to_bool()
            || V8_FLAGS.perf_prof.to_bool()
            || V8_FLAGS.log_maps.to_bool()
            || V8_FLAGS.log_ic.to_bool()
            || V8_FLAGS.log_function_events.to_bool()
            || V8_FLAGS.heap_snapshot_on_oom.to_bool()
            || Self::is_profiling(this)
            || Debug::is_active((*this).debug)
            || V8FileLogger::is_logging((*this).v8_file_logger)
    }

    /// Collect feedback vectors with data for code coverage or type profile.
    /// Reset the list, when both code coverage and type profile are not
    /// needed anymore. This keeps many feedback vectors alive, but code
    /// coverage or type profile are used for debugging only and increase in
    /// memory usage is expected.
    pub unsafe fn set_feedback_vectors_for_profiling_tools(this: *mut Self, value: TaggedObject) {
        Heap::set_feedback_vectors_for_profiling_tools(Self::heap_mut(this), value);
    }

    pub unsafe fn maybe_initialize_vector_list_from_heap(this: *mut Self) {
        if !is_undefined_object(Heap::feedback_vectors_for_profiling_tools(Self::heap_mut(this))) {
            // Already initialized, return early.
            return;
        }
        // Collect existing feedback vectors.
        rt::scoped!(DirectHandleVector<FeedbackVector>, vectors = DirectHandleVector::<FeedbackVector>::new(this));
        {
            rt::object!(
                heap_iterator = HeapObjectIterator::construct(Self::heap_mut(this), HeapObjectsFiltering::NoFiltering)
            );
            let mut current_obj = HeapObjectIterator::next(heap_iterator);
            while !current_obj.is_null() {
                'next: {
                    if !is_feedback_vector_heap_object(current_obj) {
                        break 'next;
                    }
                    let vector =
                        cast::<TaggedHeapObject, Tagged<FeedbackVector>, FeedbackVector, HeapObject>(current_obj);
                    let shared = FeedbackVector::shared_function_info(vector.arrow());
                    // No need to preserve the feedback vector for non-user-visible functions.
                    if !SharedFunctionInfo::is_subject_to_debugging(shared.arrow()) {
                        break 'next;
                    }
                    DirectHandleVector::<FeedbackVector>::emplace_back::<Tagged<FeedbackVector>>(
                        &raw mut vectors,
                        vector,
                        this,
                    );
                }
                current_obj = HeapObjectIterator::next(heap_iterator);
            }
        }
        // Add collected feedback vectors to the root list lest we lose them to GC.
        let mut list = ArrayList::make_isolate(
            this,
            DirectHandleVector::<FeedbackVector>::size(&raw const vectors) as u32,
            AllocationType::Young,
        );
        let mut begin = DirectHandleVector::<FeedbackVector>::begin(&raw mut vectors);
        let end = DirectHandleVector::<FeedbackVector>::end(&raw mut vectors);
        while !WrappedIteratorFeedbackVector::eq(&raw const begin, &raw const end) {
            let vector = begin.deref() as *const DirectHandle<FeedbackVector>;
            list = ArrayList::add_object(
                this,
                list,
                DirectHandle::<Object>::from_direct_handle_feedback_vector(*vector),
                AllocationType::Young,
            );
            WrappedIteratorFeedbackVector::inc(&raw mut begin);
        }
        Self::set_feedback_vectors_for_profiling_tools(this, TaggedObject::from_tagged_impl(list.deref().base.base));
    }

    pub unsafe fn set_date_cache(this: *mut Self, date_cache: *mut DateCache) {
        if date_cache != (*this).date_cache {
            if !(*this).date_cache.is_null() {
                DateCache::delete((*this).date_cache);
            }
        }
        (*this).date_cache = date_cache;
    }

    pub unsafe fn increase_date_cache_stamp_and_invalidate_protector(this: *mut Self) {
        // There's no need to update stamp and invalidate the protector since there
        // were no JSDate instances created yet and thus such a configuration change
        // is not observable anyway.
        if (*Self::isolate_data_mut(this)).is_date_cache_used == 0 {
            return;
        }
        if (*Self::isolate_data_mut(this)).date_cache_stamp < Smi::MAX_VALUE {
            let p = &raw mut (*Self::isolate_data_mut(this)).date_cache_stamp;
            *p = (*p).wrapping_add(1);
        } else {
            (*Self::isolate_data_mut(this)).date_cache_stamp = 1;
        }
        if Protectors::is_no_date_time_configuration_change_intact(this) {
            Protectors::invalidate_no_date_time_configuration_change(this);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn is_array_or_object_or_string_prototype(this: *mut Self, object: Tagged<JSObject>) -> KnownPrototype {
        let metamap =
            HeapObject::map(HeapObject::map(object.arrow() as *const HeapObject).arrow() as *const HeapObject);
        let native_context = Map::native_context(metamap.arrow());
        if contexts::Context::initial_object_prototype(native_context.arrow() as *const contexts::Context)
            .base
            .base
            .eq(object.base.base)
        {
            return KnownPrototype::Object;
        } else if contexts::Context::initial_array_prototype(native_context.arrow() as *const contexts::Context)
            .base
            .base
            .eq(object.base.base)
        {
            return KnownPrototype::Array;
        } else if contexts::Context::initial_string_prototype(native_context.arrow() as *const contexts::Context)
            .base
            .base
            .eq(object.base.base)
        {
            return KnownPrototype::String;
        }
        KnownPrototype::None
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn is_in_creation_context(this: *mut Self, object: Tagged<JSObject>, index: u32) -> bool {
        let metamap =
            HeapObject::map(HeapObject::map(object.arrow() as *const HeapObject).arrow() as *const HeapObject);
        // Filter out native-context independent objects.
        if metamap.base.base.eq(ReadOnlyRoots::from_isolate(this).meta_map().base.base.base) {
            return false;
        }
        let native_context = Map::native_context(metamap.arrow());
        contexts::Context::get_no_cell(native_context.arrow() as *mut contexts::Context, index as i32)
            .base
            .eq(object.base.base)
    }

    /// On intent to set an element in object, make sure that appropriate
    /// notifications occur if the set is on the elements of the array or
    /// object prototype. Also ensure that changes to prototype chain between
    /// Array and Object fire notifications.
    pub unsafe fn update_no_elements_protector_on_set_element(this: *mut Self, object: DirectHandle<JSObject>) {
        if !Map::is_prototype_map(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()) {
            return;
        }
        if !Protectors::is_no_elements_intact(this) {
            return;
        }
        let obj_type = Self::is_array_or_object_or_string_prototype(this, object.deref());
        if matches!(obj_type, KnownPrototype::None) {
            return;
        }
        if matches!(obj_type, KnownPrototype::Object) {
            Self::count_usage(this, UseCounterFeature::ObjectPrototypeHasElements);
        } else if matches!(obj_type, KnownPrototype::Array) {
            Self::count_usage(this, UseCounterFeature::ArrayPrototypeHasElements);
        }
        Protectors::invalidate_no_elements(this);
    }

    pub unsafe fn update_protectors_on_set_prototype(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        new_prototype: DirectHandle<Object>,
    ) {
        Self::update_no_elements_protector_on_set_prototype(this, object);
        Self::update_typed_array_species_lookup_chain_protector_on_set_prototype(this, object);
        Self::update_number_string_not_regexp_like_protector_on_set_prototype(this, object);
        Self::update_string_wrapper_to_primitive_protector_on_set_prototype(this, object, new_prototype);
    }

    pub unsafe fn update_typed_array_species_lookup_chain_protector_on_set_prototype(
        this: *mut Self,
        object: DirectHandle<JSObject>,
    ) {
        // Setting the __proto__ of TypedArray constructor could change TypedArray's
        // @@species. So we need to invalidate the @@species protector.
        if heap_object::is_typed_array_constructor(object.deref().base)
            && Protectors::is_typed_array_species_lookup_chain_intact(this)
        {
            Protectors::invalidate_typed_array_species_lookup_chain(this);
        }
    }

    pub unsafe fn update_number_string_not_regexp_like_protector_on_set_prototype(
        this: *mut Self,
        object: DirectHandle<JSObject>,
    ) {
        if !Protectors::is_number_string_not_regexp_like_intact(this) {
            return;
        }
        // We need to protect the prototype chain of `Number.prototype` and
        // `String.prototype`.
        // Since `Object.prototype.__proto__` is not writable, we can assume it
        // doesn't occur here. We detect `Number.prototype` and `String.prototype` by
        // checking for a prototype that is a JSPrimitiveWrapper. This is a safe
        // approximation. Using JSPrimitiveWrapper as prototype should be
        // sufficiently rare.
        if Map::is_prototype_map(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow())
            && is_js_primitive_wrapper_heap_object(object.deref().base)
        {
            Protectors::invalidate_number_string_not_regexp_like(this);
        }
    }

    pub unsafe fn update_string_wrapper_to_primitive_protector_on_set_prototype(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        new_prototype: DirectHandle<Object>,
    ) {
        if !Protectors::is_string_wrapper_to_primitive_intact(this) {
            return;
        }
        // We can have a custom @@toPrimitive on a string wrapper also if we subclass
        // String and the subclass (or one of its subclasses) defines its own
        // @@toPrimitive. Thus we invalidate the protector whenever we detect
        // subclassing String - it should be reasonably rare.
        if is_string_wrapper_heap_object(object.deref().base) || is_string_wrapper(new_prototype.deref_object()) {
            Protectors::invalidate_string_wrapper_to_primitive(this);
        }
    }
}

pub unsafe fn ensure_rng_exists(rng: *mut *mut RandomNumberGenerator, seed: i32) -> *mut RandomNumberGenerator {
    if (*rng).is_null() {
        if seed != 0 {
            let p = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
            RandomNumberGenerator::construct_with_seed(p, seed as isize);
            *rng = p;
        } else {
            let p = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
            RandomNumberGenerator::construct(p);
            *rng = p;
        }
    }
    *rng
}

impl Isolate {
    pub unsafe fn random_number_generator(this: *mut Self) -> *mut RandomNumberGenerator {
        // TODO(bmeurer) Initialized lazily because it depends on flags; can
        // be fixed once the default isolate cleanup is done.
        ensure_rng_exists(&raw mut (*this).random_number_generator, V8_FLAGS.random_seed.to_i32())
    }

    pub unsafe fn fuzzer_rng(this: *mut Self) -> *mut RandomNumberGenerator {
        if (*this).fuzzer_rng.is_null() {
            let mut seed = V8_FLAGS.fuzzer_random_seed.to_i32() as isize;
            if seed == 0 {
                seed = RandomNumberGenerator::initial_seed(Self::random_number_generator(this));
            }
            let p = rt::operator_new(size_of::<RandomNumberGenerator>()) as *mut RandomNumberGenerator;
            RandomNumberGenerator::construct_with_seed(p, seed);
            (*this).fuzzer_rng = p;
        }
        (*this).fuzzer_rng
    }

    pub unsafe fn set_stack_size(this: *mut Self, v: usize) {
        (*this).stack_size = v;
        // During early isolate initialization (inside v8::Isolate::Initialize),
        // set_stack_size is called before Isolate::Init allocates the first central
        // Wasm stack. When that happens, wasm_stacks() is empty. Skip the bounds
        // update since the central stack will query stack_size() upon creation.
        if !VectorStackMemory::empty(Self::wasm_stacks(this)) {
            StackMemory::update_central_stack_limit(
                (*VectorStackMemory::index_mut(Self::wasm_stacks(this), 0)).arrow(),
                this,
            );
        }
    }

    /// Generates a random number that is non-zero when masked
    /// with the provided mask.
    pub unsafe fn generate_identity_hash(this: *mut Self, mask: u32) -> i32 {
        let mut hash: i32 = 0;
        let mut attempts: i32 = 0;
        loop {
            hash = RandomNumberGenerator::next_int(Self::random_number_generator(this)) & mask as i32;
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
        this: *mut Self,
        dictionary_index: RootIndex,
        name: Handle<crate::src::objects::string::String>,
        private_symbol: bool,
    ) -> DirectHandle<Symbol> {
        let key = DirectHandle::<crate::src::objects::string::String>::from_handle(Factory::internalize_string_string(
            Self::factory(this),
            name,
        ));
        let mut dictionary = cast::<Handle<Object>, Handle<RegisteredSymbolTable>, RegisteredSymbolTable, Object>(
            Self::root_handle(this, dictionary_index),
        );
        let entry = HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::find_entry::<
            DirectHandle<crate::src::objects::string::String>,
            { RegisteredSymbolTableShape::MATCH_NEEDS_HOLE_CHECK },
            RegisteredSymbolTableShape,
            RegisteredSymbolTableShape,
        >(
            dictionary.arrow().arrow() as *mut HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape>,
            this,
            key,
        );
        let symbol: DirectHandle<Symbol>;
        if entry.is_not_found() {
            symbol = DirectHandle::<Symbol>::from_handle(if private_symbol {
                Factory::new_private_symbol(Self::factory(this), AllocationType::Old)
            } else {
                Factory::new_symbol(Self::factory(this), AllocationType::Old)
            });
            Symbol::set_description(
                symbol.arrow().arrow().arrow(),
                <TaggedUnion<Union<crate::src::objects::string::String, Undefined>>>::from_tagged::<
                    crate::src::objects::string::String,
                >(key.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            dictionary = RegisteredSymbolTable::add(this, dictionary, key, symbol);
            match dictionary_index {
                RootIndex::PublicSymbolTable => {
                    Symbol::set_is_in_public_symbol_table(symbol.arrow().arrow().arrow(), true);
                    Heap::set_public_symbol_table(Self::heap_mut(this), dictionary.deref());
                }
                RootIndex::ApiSymbolTable => {
                    Heap::set_api_symbol_table(Self::heap_mut(this), dictionary.deref());
                }
                RootIndex::ApiPrivateSymbolTable => {
                    Heap::set_api_private_symbol_table(Self::heap_mut(this), dictionary.deref());
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            symbol = DirectHandle::<Symbol>::with_object(
                cast::<TaggedObject, Tagged<Symbol>, Symbol, Object>(RegisteredSymbolTable::value_at(
                    dictionary.arrow().arrow(),
                    entry,
                )),
                this,
            );
        }
        symbol
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_before_call_entered_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos =
            find_wrap_iter::<
                *mut Option<unsafe fn(*mut v8_isolate::Isolate)>,
                Option<unsafe fn(*mut v8_isolate::Isolate)>,
            >(
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::begin_mut(&raw mut (*this).before_call_entered_callbacks),
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::end_mut(&raw mut (*this).before_call_entered_callbacks),
                &raw const callback,
            );
        if !eq_wrap_iter::<Option<unsafe fn(*mut v8_isolate::Isolate)>>(pos, vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::end_mut(&raw mut (*this).before_call_entered_callbacks)) {
            return;
        }
        vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::push_back_copy(&raw mut (*this).before_call_entered_callbacks, callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_before_call_entered_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos =
            find_wrap_iter::<
                *mut Option<unsafe fn(*mut v8_isolate::Isolate)>,
                Option<unsafe fn(*mut v8_isolate::Isolate)>,
            >(
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::begin_mut(&raw mut (*this).before_call_entered_callbacks),
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::end_mut(&raw mut (*this).before_call_entered_callbacks),
                &raw const callback,
            );
        if eq_wrap_iter::<Option<unsafe fn(*mut v8_isolate::Isolate)>>(pos, vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::end_mut(&raw mut (*this).before_call_entered_callbacks)) {
            return;
        }
        vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::erase_ptr(&raw mut (*this).before_call_entered_callbacks, __wrap_iter::<*const Option<unsafe fn(*mut v8_isolate::Isolate)>>::from_ptr(pos));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_call_completed_callback(this: *mut Self, callback: Option<unsafe fn(*mut v8_isolate::Isolate)>) {
        let pos =
            find_wrap_iter::<
                *mut Option<unsafe fn(*mut v8_isolate::Isolate)>,
                Option<unsafe fn(*mut v8_isolate::Isolate)>,
            >(
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::begin_mut(&raw mut (*this).call_completed_callbacks),
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::end_mut(&raw mut (*this).call_completed_callbacks),
                &raw const callback,
            );
        if !eq_wrap_iter::<Option<unsafe fn(*mut v8_isolate::Isolate)>>(pos, vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::end_mut(&raw mut (*this).call_completed_callbacks)) {
            return;
        }
        vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::push_back_copy(&raw mut (*this).call_completed_callbacks, callback);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_call_completed_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate)>,
    ) {
        let pos =
            find_wrap_iter::<
                *mut Option<unsafe fn(*mut v8_isolate::Isolate)>,
                Option<unsafe fn(*mut v8_isolate::Isolate)>,
            >(
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::begin_mut(&raw mut (*this).call_completed_callbacks),
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::end_mut(&raw mut (*this).call_completed_callbacks),
                &raw const callback,
            );
        if eq_wrap_iter::<Option<unsafe fn(*mut v8_isolate::Isolate)>>(pos, vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::end_mut(&raw mut (*this).call_completed_callbacks)) {
            return;
        }
        vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::erase_ptr(&raw mut (*this).call_completed_callbacks, __wrap_iter::<*const Option<unsafe fn(*mut v8_isolate::Isolate)>>::from_ptr(pos));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn fire_call_completed_callback_internal(this: *mut Self, microtask_queue: *mut MicrotaskQueue) {
        let perform_checkpoint = !microtask_queue.is_null()
            && matches!(MicrotaskQueue::microtasks_policy(microtask_queue), MicrotasksPolicy::Auto)
            && !Self::is_execution_terminating(this);
        let isolate = this as *mut v8_isolate::Isolate;
        if perform_checkpoint {
            MicrotaskQueue::perform_checkpoint(microtask_queue, isolate);
        }
        if vector::<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>::empty(&raw const (*this).call_completed_callbacks) {
            return;
        }
        // Fire callbacks.  Increase call depth to prevent recursive callbacks.
        rt::object!(
            suppress = SuppressMicrotaskExecutionScope::construct(
                isolate,
                std::ptr::null_mut::<v8_microtask_queue::MicrotaskQueue>()
            )
        );
        rt::scoped!(
            vector<Option<unsafe fn(*mut v8_isolate::Isolate)>, allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>>,
            callbacks = vector::<
                Option<unsafe fn(*mut v8_isolate::Isolate)>,
                allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
            >::new_copy(&raw const (*this).call_completed_callbacks)
        );
        for callback in
            rt::each(
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::begin_mut(&raw mut callbacks)
                .__i,
                vector::<
                    Option<unsafe fn(*mut v8_isolate::Isolate)>,
                    allocator<Option<unsafe fn(*mut v8_isolate::Isolate)>>,
                >::end_mut(&raw mut callbacks)
                .__i,
            )
        {
            rt::known(*callback)(this as *mut v8_isolate::Isolate);
        }
    }

    pub unsafe fn wasm_init_jspi_feature(this: *mut Self) {
        if FlagValues::WASM_JITLESS.to_bool() {
            return;
        }
        if IsolateData::active_suspender(&raw mut (*this).isolate_data).base.is_null() {
            // Add a sentinel active suspender object to represent the
            // initial stack. This ensures that other suspenders created via
            // JSPI always have a parent to suspend to.
            let _scope = rt::scoped(HandleScope::new(this));
            let suspender = Factory::new_wasm_suspender_object(Self::factory(this));
            IsolateData::set_active_suspender(&raw mut (*this).isolate_data, suspender.deref());
        }
    }

    pub unsafe fn update_promise_hook_protector(this: *mut Self) {
        if Protectors::is_promise_hook_intact(this) {
            let _scope = rt::scoped(HandleScope::new(this));
            Protectors::invalidate_promise_hook(this);
        }
    }

    pub unsafe fn promise_hook_state_updated(this: *mut Self) {
        (*this).promise_hook_flags = ((*this).promise_hook_flags & <BitField<bool, 0, 1>>::MASK_BOOL)
            | <BitField<bool, 1, 1>>::encode::<{ BIT_FIELD_SHIFT_1 }>((*this).promise_hook.is_some())
            | <BitField<bool, 2, 1>>::encode::<{ BIT_FIELD_SHIFT_2 }>(!(*this).async_event_delegate.is_null())
            | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(Debug::is_active(Self::debug(this)));
        if (*this).promise_hook_flags != 0 {
            Self::update_promise_hook_protector(this);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn new_rejected_promise(
    isolate: *mut Isolate,
    api_context: Local<Context>,
    exception: DirectHandle<Object>,
) -> MaybeDirectHandle<JSPromise> {
    let mut resolver = Local::<PromiseResolver>::new();
    if !MaybeLocal::<PromiseResolver>::to_local(&PromiseResolver::make(api_context), &raw mut resolver) {
        return MaybeDirectHandle::<JSPromise>::new();
    }
    if PromiseResolver::reject(
        Local::<PromiseResolver>::arrow(&raw const resolver),
        api_context,
        Utils::to_local_object(exception),
    )
    .is_empty()
    {
        return MaybeDirectHandle::<JSPromise>::new();
    }
    let promise = PromiseResolver::get_promise(Local::<PromiseResolver>::arrow(&raw const resolver));
    MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_promise(Local::<Promise>::deref(
        &raw const promise,
    )))
}

impl Isolate {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_host_import_module_dynamically_callback(
        this: *mut Self,
        maybe_referrer: MaybeDirectHandle<Script>,
        specifier: Handle<Object>,
        phase: ModuleImportPhase,
        maybe_import_options_argument: MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<JSPromise> {
        let api_context = Utils::to_local::<NativeContext, Context>(Self::native_context(this));
        match phase {
            ModuleImportPhase::Defer | ModuleImportPhase::Evaluation => {
                if (*this).host_import_module_dynamically_callback.is_none()
                    && (*this).host_import_module_with_phase_dynamically_callback.is_none()
                {
                    let exception = DirectHandle::<Object>::from_direct_handle_js_object(
                        Factory::new_error_js_function_js_function(
                            Self::factory(this),
                            DirectHandle::<JSFunction>::from_handle(Self::error_function(this)),
                            MessageTemplate::Unsupported,
                        ),
                    );
                    return new_rejected_promise(this, api_context, exception);
                }
            }
            ModuleImportPhase::Source => {
                if (*this).host_import_module_with_phase_dynamically_callback.is_none() {
                    let exception = DirectHandle::<Object>::from_direct_handle_js_object(
                        Factory::new_error_js_function_js_function(
                            Self::factory(this),
                            DirectHandle::<JSFunction>::from_handle(Self::error_function(this)),
                            MessageTemplate::Unsupported,
                        ),
                    );
                    return new_rejected_promise(this, api_context, exception);
                }
            }
        }
        let mut specifier_str = DirectHandle::<crate::src::objects::string::String>::new();
        let maybe_specifier = MaybeDirectHandle::<crate::src::objects::string::String>::from_maybe_handle(
            Object::to_string_object_handle(this, specifier),
        );
        if !maybe_specifier.to_handle(&raw mut specifier_str) {
            if Self::is_execution_terminating(this) {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object>::with_object_object(Self::exception(this), this);
            Self::clear_exception(this);
            return new_rejected_promise(this, api_context, exception);
        }
        let mut promise = Local::<Promise>::new();
        let mut import_attributes_array = DirectHandle::<FixedArray>::new();
        if !Self::get_import_attributes_from_argument(this, maybe_import_options_argument)
            .to_handle(&raw mut import_attributes_array)
        {
            if Self::is_execution_terminating(this) {
                return MaybeDirectHandle::new();
            }
            let exception = DirectHandle::<Object>::with_object_object(Self::exception(this), this);
            Self::clear_exception(this);
            return new_rejected_promise(this, api_context, exception);
        }
        let host_defined_options: DirectHandle<FixedArray>;
        let resource_name: DirectHandle<Object>;
        if maybe_referrer.is_null() {
            host_defined_options = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
            resource_name = DirectHandle::<Object>::from_handle_null(FactoryBase::<Factory>::null_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            ));
        } else {
            let referrer = maybe_referrer.to_handle_checked();
            host_defined_options = direct_handle_tagged::<Tagged<FixedArray>, FixedArray>(
                Script::host_defined_options(referrer.arrow().arrow().arrow()),
                this,
            );
            resource_name =
                direct_handle_tagged::<TaggedObject, Object>(Script::name(referrer.arrow().arrow().arrow()), this);
        }
        match phase {
            ModuleImportPhase::Evaluation => {
                // TODO(42204365): Deprecate host_import_module_dynamically_callback once
                // host_import_module_with_phase_dynamically_callback is stable.
                if (*this).host_import_module_with_phase_dynamically_callback.is_some() {
                    if !MaybeLocal::<Promise>::to_local(
                        &rt::known((*this).host_import_module_with_phase_dynamically_callback)(
                            rt::same_bytes(api_context),
                            rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                                DirectHandle::<Object>::from_direct_handle_fixed_array(host_defined_options),
                            ))),
                            rt::same_bytes(Utils::to_local_object(resource_name)),
                            rt::same_bytes(Utils::to_local_string(specifier_str)),
                            phase as i32,
                            rt::same_bytes(to_api_handle::<v8_data::FixedArray>(
                                DirectHandle::<Object>::from_direct_handle_fixed_array(import_attributes_array),
                            )),
                        ),
                        &raw mut promise,
                    ) {
                        return MaybeDirectHandle::<JSPromise>::new();
                    }
                } else if !MaybeLocal::<Promise>::to_local(
                    &rt::known((*this).host_import_module_dynamically_callback)(
                        rt::same_bytes(api_context),
                        rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                            DirectHandle::<Object>::from_direct_handle_fixed_array(host_defined_options),
                        ))),
                        rt::same_bytes(Utils::to_local_object(resource_name)),
                        rt::same_bytes(Utils::to_local_string(specifier_str)),
                        rt::same_bytes(to_api_handle::<v8_data::FixedArray>(
                            DirectHandle::<Object>::from_direct_handle_fixed_array(import_attributes_array),
                        )),
                    ),
                    &raw mut promise,
                ) {
                    return MaybeDirectHandle::<JSPromise>::new();
                }
            }
            ModuleImportPhase::Defer | ModuleImportPhase::Source => {
                check!(
                    V8_FLAGS.js_source_phase_imports.to_bool() || V8_FLAGS.js_defer_import_eval.to_bool(),
                    c"v8_flags.js_source_phase_imports || v8_flags.js_defer_import_eval"
                );
                rt::check!(
                    (*this).host_import_module_with_phase_dynamically_callback.is_some(),
                    v8_fatal,
                    c"(host_import_module_with_phase_dynamically_callback_) != nullptr"
                );
                if !MaybeLocal::<Promise>::to_local(
                    &rt::known((*this).host_import_module_with_phase_dynamically_callback)(
                        rt::same_bytes(api_context),
                        rt::same_bytes(Local::<Data>::from_local_value(Utils::to_local_object(
                            DirectHandle::<Object>::from_direct_handle_fixed_array(host_defined_options),
                        ))),
                        rt::same_bytes(Utils::to_local_object(resource_name)),
                        rt::same_bytes(Utils::to_local_string(specifier_str)),
                        phase as i32,
                        rt::same_bytes(to_api_handle::<v8_data::FixedArray>(
                            DirectHandle::<Object>::from_direct_handle_fixed_array(import_attributes_array),
                        )),
                    ),
                    &raw mut promise,
                ) {
                    return MaybeDirectHandle::<JSPromise>::new();
                }
            }
        }
        MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_promise(Local::<Promise>::deref(
            &raw const promise,
        )))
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
        this: *mut Self,
        maybe_import_options_argument: MaybeDirectHandle<Object>,
    ) -> MaybeDirectHandle<FixedArray> {
        let mut import_attributes_array = DirectHandle::<FixedArray>::from_handle(
            FactoryBase::<Factory>::empty_fixed_array(Self::factory(this) as *mut FactoryBase<Factory>),
        );
        let mut import_options_argument = DirectHandle::<Object>::new();
        if !maybe_import_options_argument.to_handle(&raw mut import_options_argument)
            || is_undefined_object(import_options_argument.deref_object())
        {
            return MaybeDirectHandle::from_direct_handle(import_attributes_array);
        }
        // The parser shouldn't have allowed the second argument to import() if
        // the flag wasn't enabled.
        if !is_js_receiver(import_options_argument.deref_object()) {
            Self::throw(
                this,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(this), MessageTemplate::NonObjectImportArgument)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        let import_options_argument_receiver =
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(import_options_argument);
        let mut import_attributes_object = DirectHandle::<Object>::new();
        if V8_FLAGS.harmony_import_attributes.to_bool() {
            let with_key = DirectHandle::<Name>::from_handle_internalized_string(
                FactoryBase::<Factory>::with_string::<Self>(Self::factory(this) as *mut FactoryBase<Factory>),
            );
            if !JSReceiver::get_property(this, import_options_argument_receiver, with_key)
                .to_handle_direct_handle(&raw mut import_attributes_object)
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
            Self::throw(
                this,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(this), MessageTemplate::NonObjectAttributesOption)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        let import_attributes_object_receiver =
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(import_attributes_object);
        let mut attribute_keys = DirectHandle::<FixedArray>::new();
        if !KeyAccumulator::get_keys_isolate(
            this,
            import_attributes_object_receiver,
            KeyCollectionMode::OwnOnly,
            ENUMERABLE_STRINGS,
            GetKeysConversion::ConvertToString,
            false,
            false,
        )
        .to_handle_direct_handle(&raw mut attribute_keys)
        {
            // This happens if the attributes object is a Proxy whose ownKeys() or
            // getOwnPropertyDescriptor() trap throws.
            return MaybeDirectHandle::new();
        }
        let mut has_non_string_attribute = false;
        // The attributes will be passed to the host in the form: [key1,
        // value1, key2, value2, ...].
        let attribute_entry_size_for_dynamic_import: u32 = 2;
        let attributes_keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            attribute_keys.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        import_attributes_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Self::factory(this) as *mut FactoryBase<Factory>,
            attributes_keys_len.wrapping_mul(attribute_entry_size_for_dynamic_import),
            AllocationType::Young,
            AllocationHint::new(),
        ));
        for i in 0..attributes_keys_len {
            let attribute_key = DirectHandle::<crate::src::objects::string::String>::with_object(
                cast::<
                    TaggedObject,
                    Tagged<crate::src::objects::string::String>,
                    crate::src::objects::string::String,
                    Object,
                >(<TaggedArrayBase<FixedArray, Object>>::get(
                    attribute_keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                this,
            );
            let mut attribute_value = DirectHandle::<Object>::new();
            if !Object::get_property_or_element(
                this,
                DirectHandle::<JSAny>::from_direct_handle_js_receiver(import_attributes_object_receiver),
                DirectHandle::<Name>::from_direct_handle(attribute_key),
            )
            .to_handle_direct_handle(&raw mut attribute_value)
            {
                // This can happen if the property has a getter function that throws
                // an error.
                return MaybeDirectHandle::new();
            }
            if !is_string(attribute_value.deref_object()) {
                has_non_string_attribute = true;
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                import_attributes_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_mul(attribute_entry_size_for_dynamic_import),
                TaggedObject::from_tagged_impl(attribute_key.deref().base.base),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                import_attributes_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i.wrapping_mul(attribute_entry_size_for_dynamic_import).wrapping_add(1),
                attribute_value.deref_object(),
                DEFAULT_MODE,
            );
        }
        if has_non_string_attribute {
            Self::throw(
                this,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(Self::factory(this), MessageTemplate::NonStringImportAttributeValue)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(import_attributes_array)
    }

    pub unsafe fn clear_kept_objects(this: *mut Self) { Heap::clear_kept_objects(Self::heap_mut(this)); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_import_module_dynamically_callback(
        this: *mut Self,
        callback: Option<unsafe fn(usize, usize, usize, usize, usize) -> MaybeLocal<Promise>>,
    ) {
        (*this).host_import_module_dynamically_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_import_module_with_phase_dynamically_callback(
        this: *mut Self,
        callback: Option<unsafe fn(usize, usize, usize, usize, i32, usize) -> MaybeLocal<Promise>>,
    ) {
        (*this).host_import_module_with_phase_dynamically_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_host_initialize_import_meta_object_callback(
        this: *mut Self,
        module: DirectHandle<SourceTextModule>,
    ) -> MaybeHandle<JSObject> {
        check!(
            is_the_hole_tagged(SourceTextModule::import_meta(module.arrow().arrow().arrow(), ACQUIRE_LOAD).base),
            c"IsTheHole(module->import_meta(kAcquireLoad))"
        );
        let import_meta = Factory::new_js_object_with_null_proto(Self::factory(this));
        if (*this).host_initialize_import_meta_object_callback.is_some() {
            let api_context = Utils::to_local::<NativeContext, Context>(Self::native_context(this));
            rt::known((*this).host_initialize_import_meta_object_callback)(
                rt::same_bytes(api_context),
                rt::same_bytes(Utils::to_local_module(cast::<
                    DirectHandle<SourceTextModule>,
                    DirectHandle<Module>,
                    Module,
                    SourceTextModule,
                >(module))),
                rt::same_bytes(Local::<v8_object::Object>::cast_2(Utils::to_local::<JSObject, v8_object::Object>(
                    import_meta,
                ))),
            );
            if Self::has_exception(this) {
                return MaybeHandle::new();
            }
        }
        MaybeHandle::from_handle::<JSObject>(import_meta)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_initialize_import_meta_object_callback(
        this: *mut Self,
        callback: Option<unsafe fn(usize, usize, usize)>,
    ) {
        (*this).host_initialize_import_meta_object_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_host_create_shadow_realm_context_callback(
        this: *mut Self,
        callback: Option<unsafe fn(usize) -> MaybeLocal<Context>>,
    ) {
        (*this).host_create_shadow_realm_context_callback = callback;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_host_create_shadow_realm_context_callback(this: *mut Self) -> MaybeDirectHandle<NativeContext> {
        if (*this).host_create_shadow_realm_context_callback.is_none() {
            let exception =
                DirectHandle::<Object>::from_direct_handle_js_object(Factory::new_error_js_function_js_function(
                    Self::factory(this),
                    DirectHandle::<JSFunction>::from_handle(Self::error_function(this)),
                    MessageTemplate::Unsupported,
                ));
            Self::throw(this, exception.deref_object(), std::ptr::null_mut::<MessageLocation>(), false);
            return MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
        }
        let api_context = Utils::to_local::<NativeContext, Context>(Self::native_context(this));
        let mut shadow_realm_context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(
            &rt::known((*this).host_create_shadow_realm_context_callback)(rt::same_bytes(api_context)),
            &raw mut shadow_realm_context,
        ) {
            return MaybeDirectHandle::<NativeContext>::new();
        }
        let shadow_realm_context_handle = DirectHandle::<contexts::Context>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(Local::<Context>::deref(&raw const shadow_realm_context)),
        );
        contexts::Context::set_scope_info(
            shadow_realm_context_handle.arrow().arrow().arrow(),
            <Tagged<ScopeInfo>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(this).shadow_realm_scope_info()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::from_direct_handle(cast::<
            DirectHandle<contexts::Context>,
            DirectHandle<NativeContext>,
            NativeContext,
            contexts::Context,
        >(shadow_realm_context_handle))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_prepare_stack_trace_callback(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        error: DirectHandle<JSObject>,
        sites: DirectHandle<JSArray>,
    ) -> MaybeDirectHandle<Object> {
        let api_context = Utils::to_local_native_context(context);
        let mut stack = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &rt::known((*this).prepare_stack_trace_callback)(
                rt::same_bytes(api_context),
                rt::same_bytes(Local::<Value>::from_local_object(Utils::to_local_js_object(error))),
                rt::same_bytes(Utils::to_local_js_array(sites)),
            ),
            &raw mut stack,
        ) {
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_data(
            Local::<Value>::deref(&raw const stack) as *const Data
        ))
    }

    pub unsafe fn is_js_api_wrapper_native_error(this: *mut Self, obj: DirectHandle<JSReceiver>) -> bool {
        (*this).is_js_api_wrapper_native_error_callback.is_some()
            && rt::known((*this).is_js_api_wrapper_native_error_callback)(
                this as *mut v8_isolate::Isolate,
                rt::same_bytes(Utils::to_local_js_receiver(obj)),
            )
    }

    pub unsafe fn lookup_or_add_externally_compiled_filename(this: *mut Self, filename: *const i8) -> i32 {
        if !(*this).embedded_file_writer.is_null() {
            return EmbeddedFileWriterInterface::lookup_or_add_externally_compiled_filename(
                (*this).embedded_file_writer,
                filename,
            );
        }
        0
    }

    pub unsafe fn get_externally_compiled_filename(this: *const Self, index: i32) -> *const i8 {
        if !(*this).embedded_file_writer.is_null() {
            return EmbeddedFileWriterInterface::get_externally_compiled_filename((*this).embedded_file_writer, index);
        }
        rt::EMPTY.as_ptr()
    }

    pub unsafe fn get_externally_compiled_filename_count(this: *const Self) -> i32 {
        if !(*this).embedded_file_writer.is_null() {
            return EmbeddedFileWriterInterface::get_externally_compiled_filename_count((*this).embedded_file_writer);
        }
        0
    }

    /// prepare_builtin_source_position_map is necessary in order to preserve the
    /// builtin source positions before the corresponding code objects are
    /// replaced with trampolines. Those source positions are used to
    /// annotate the builtin blob with debugging information.
    pub unsafe fn prepare_builtin_source_position_map(this: *mut Self) {
        if !(*this).embedded_file_writer.is_null() {
            EmbeddedFileWriterInterface::prepare_builtin_source_position_map(
                (*this).embedded_file_writer,
                Self::builtins(this),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_prepare_stack_trace_callback(
        this: *mut Self,
        callback: Option<unsafe fn(usize, usize, usize) -> MaybeLocal<Value>>,
    ) {
        (*this).prepare_stack_trace_callback = callback;
    }

    pub unsafe fn has_prepare_stack_trace_callback(this: *const Self) -> bool {
        (*this).prepare_stack_trace_callback.is_some()
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Deprecated - to be deleted once embedders migrate to
    /// v8::V8::set_crash_key_callbacks.
    pub unsafe fn set_crash_key_string_callbacks(
        this: *mut Self,
        allocate_callback: *mut function_4<*const i8, i32, *mut rt::c_void>,
        set_callback: *mut function_5<*const __policy_storage, *mut rt::c_void, *mut string_view>,
    ) {
        function_4::<*const i8, i32, *mut rt::c_void>::assign(
            &raw mut (*this).allocate_crash_key_string_callback,
            allocate_callback,
        );
        function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::assign(
            &raw mut (*this).set_crash_key_string_callback,
            set_callback,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn has_crash_key_string_callbacks(this: *mut Self) -> bool {
        if V8::has_crash_key_callbacks() {
            return true;
        }
        function_4::<*const i8, i32, *mut rt::c_void>::to_bool(&raw const (*this).allocate_crash_key_string_callback)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_crash_key_string(this: *mut Self, key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        if V8::has_crash_key_callbacks() {
            return V8::allocate_crash_key(key, size);
        }
        check!(Self::has_crash_key_string_callbacks(this), c"HasCrashKeyStringCallbacks()");
        function_4::<*const i8, i32, *mut rt::c_void>::call(
            &raw const (*this).allocate_crash_key_string_callback,
            key,
            size,
        )
    }

    pub unsafe fn add_crash_key_string(
        this: *mut Self,
        key: *const i8,
        size: CrashKeySize,
        value: string_view,
    ) -> *mut rt::c_void {
        let crash_key = Self::allocate_crash_key_string(this, key, size);
        Self::set_crash_key_string(this, crash_key, value);
        crash_key
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_crash_key_string(this: *mut Self, key: *mut rt::c_void, value: string_view) {
        if key.is_null() {
            return;
        }
        if V8::has_crash_key_callbacks() {
            V8::set_crash_key(key, value);
            return;
        }
        if !function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::to_bool(
            &raw const (*this).set_crash_key_string_callback,
        ) {
            return;
        }
        function_5::<*const __policy_storage, *mut rt::c_void, *mut string_view>::call_4(
            &raw const (*this).set_crash_key_string_callback,
            key,
            value,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_release_cpp_heap_callback(this: *mut Self, callback: Option<unsafe fn(usize)>) {
        (*this).release_cpp_heap_callback = callback;
    }

    pub unsafe fn run_release_cpp_heap_callback(
        this: *mut Self,
        mut cpp_heap: unique_ptr<CppHeap, default_delete<CppHeap>>,
    ) {
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        if (*this).release_cpp_heap_callback.is_some() {
            // Invalidate the isolate alive token, as the CppHeap will continue to exist
            // after the isolate is destroyed.
            cpp_heap::CppHeap::invalidate_isolate_alive_token(cpp_heap::CppHeap::from(cpp_heap.get()));
            rt::known((*this).release_cpp_heap_callback)(rt::same_bytes(
                unique_ptr::<CppHeap, default_delete<CppHeap>>::new_move(&raw mut cpp_heap),
            ));
        }
    }

    pub unsafe fn cpp_heap_isolate_alive_token(this: *const Self) -> shared_ptr<bool> {
        cpp_heap::CppHeap::isolate_alive_token(cpp_heap::CppHeap::from(Heap::cpp_heap(&raw const (*this).heap)))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_promise_hook(this: *mut Self, hook: Option<unsafe fn(i32, usize, usize)>) {
        (*this).promise_hook = hook;
        Self::promise_hook_state_updated(this);
    }

    pub unsafe fn run_all_promise_hooks(
        this: *mut Self,
        type_: PromiseHookType,
        promise: DirectHandle<JSPromise>,
        parent: DirectHandle<Object>,
    ) {
        if Self::has_isolate_promise_hooks(this) || Self::has_async_event_delegate(this) {
            Self::run_promise_hook(this, type_, promise, parent);
        }
    }

    pub unsafe fn run_promise_hook(
        this: *mut Self,
        type_: PromiseHookType,
        promise: DirectHandle<JSPromise>,
        parent: DirectHandle<Object>,
    ) {
        if !Self::has_isolate_promise_hooks(this) {
            return;
        }
        rt::known((*this).promise_hook)(
            type_ as i32,
            rt::same_bytes(Utils::to_local_js_promise(promise)),
            rt::same_bytes(Utils::to_local_object(parent)),
        );
    }

    /// Async function and promise instrumentation support.
    pub unsafe fn on_async_function_suspended(
        this: *mut Self,
        promise: DirectHandle<JSPromise>,
        parent: DirectHandle<JSPromise>,
        skip_frame_count: i32,
    ) {
        Self::run_all_promise_hooks(
            this,
            PromiseHookType::Init,
            promise,
            DirectHandle::<Object>::from_direct_handle_js_promise(parent),
        );
        if Self::has_async_event_delegate(this) {
            (*this).current_async_task_id = JSPromise::get_next_async_task_id((*this).current_async_task_id);
            JSPromise::set_async_task_id(promise.arrow().arrow().arrow(), (*this).current_async_task_id);
            AsyncEventDelegate::async_event_occurred(
                (*this).async_event_delegate,
                DebugAsyncActionType::DebugAwait,
                JSPromise::async_task_id(promise.arrow().arrow().arrow()) as i32,
                false,
                skip_frame_count,
            );
        }
    }

    pub unsafe fn on_promise_then(this: *mut Self, promise: DirectHandle<JSPromise>) {
        if !Self::has_async_event_delegate(this) {
            return;
        }
        let mut action_type = nothing_debug_async_action_type();
        {
            rt::local!(frame_it = JavaScriptStackFrameIterator::construct(this));
            while !JavaScriptStackFrameIterator::done(frame_it) {
                {
                    rt::scoped!(VectorSharedFunctionInfoHandle, infos = VectorSharedFunctionInfoHandle::new());
                    JavaScriptFrame::get_functions_handle(
                        JavaScriptStackFrameIterator::frame(frame_it),
                        &raw mut infos,
                    );
                    let range = reversed::<
                        *mut VectorSharedFunctionInfoHandle,
                        reverse_iterator<__wrap_iter<*mut Handle<SharedFunctionInfo>>>,
                        VectorSharedFunctionInfoHandle,
                    >(&raw mut infos);
                    let mut begin = range.begin();
                    let end = range.end();
                    while ne_wrap_iter::<*mut Handle<SharedFunctionInfo>>(begin, end) {
                        'next: {
                            let info = DirectHandle::<SharedFunctionInfo>::from_handle(*begin.deref());
                            if SharedFunctionInfo::has_builtin_id(info.arrow().arrow().arrow()) {
                                // We should not report PromiseThen and PromiseCatch which is called
                                // indirectly, e.g. Promise.all calls Promise.then internally.
                                match SharedFunctionInfo::builtin_id(info.arrow().arrow().arrow()) {
                                    builtin::PromisePrototypeCatch => {
                                        action_type =
                                            just::<DebugAsyncActionType>(DebugAsyncActionType::DebugPromiseCatch);
                                        break 'next;
                                    }
                                    builtin::PromisePrototypeFinally => {
                                        action_type =
                                            just::<DebugAsyncActionType>(DebugAsyncActionType::DebugPromiseFinally);
                                        break 'next;
                                    }
                                    builtin::PromisePrototypeThen => {
                                        action_type =
                                            just::<DebugAsyncActionType>(DebugAsyncActionType::DebugPromiseThen);
                                        break 'next;
                                    }
                                    _ => return,
                                }
                            }
                            if SharedFunctionInfo::is_user_java_script(info.arrow().arrow().arrow())
                                && action_type.is_just()
                            {
                                (*this).current_async_task_id =
                                    JSPromise::get_next_async_task_id((*this).current_async_task_id);
                                JSPromise::set_async_task_id(
                                    promise.arrow().arrow().arrow(),
                                    (*this).current_async_task_id,
                                );
                                let dont_skip_frames: i32 = 0;
                                AsyncEventDelegate::async_event_occurred(
                                    (*this).async_event_delegate,
                                    Maybe::<DebugAsyncActionType>::from_just(&raw const action_type),
                                    JSPromise::async_task_id(promise.arrow().arrow().arrow()) as i32,
                                    Debug::is_blackboxed(Self::debug(this), info),
                                    dont_skip_frames,
                                );
                            }
                            return;
                        }
                        reverse_iterator::<__wrap_iter<*mut Handle<SharedFunctionInfo>>>::inc_2(&raw mut begin);
                    }
                }
                JavaScriptStackFrameIterator::advance(frame_it);
            }
        }
    }

    pub unsafe fn on_promise_before(this: *mut Self, promise: DirectHandle<JSPromise>) {
        Self::run_promise_hook(
            this,
            PromiseHookType::Before,
            promise,
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
        );
        if Self::has_async_event_delegate(this) {
            if JSPromise::has_async_task_id(promise.arrow().arrow().arrow()) {
                let dont_skip_frames: i32 = 0;
                AsyncEventDelegate::async_event_occurred(
                    (*this).async_event_delegate,
                    DebugAsyncActionType::DebugWillHandle,
                    JSPromise::async_task_id(promise.arrow().arrow().arrow()) as i32,
                    false,
                    dont_skip_frames,
                );
            }
        }
    }

    pub unsafe fn on_promise_after(this: *mut Self, promise: DirectHandle<JSPromise>) {
        Self::run_promise_hook(
            this,
            PromiseHookType::After,
            promise,
            DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
        );
        if Self::has_async_event_delegate(this) {
            if JSPromise::has_async_task_id(promise.arrow().arrow().arrow()) {
                let dont_skip_frames: i32 = 0;
                AsyncEventDelegate::async_event_occurred(
                    (*this).async_event_delegate,
                    DebugAsyncActionType::DebugDidHandle,
                    JSPromise::async_task_id(promise.arrow().arrow().arrow()) as i32,
                    false,
                    dont_skip_frames,
                );
            }
        }
    }

    pub unsafe fn on_stack_trace_captured(this: *mut Self, stack_trace: DirectHandle<StackTraceInfo>) {
        if Self::has_async_event_delegate(this) {
            let dont_skip_frames: i32 = 0;
            AsyncEventDelegate::async_event_occurred(
                (*this).async_event_delegate,
                DebugAsyncActionType::DebugStackTraceCaptured,
                StackTraceInfo::id(stack_trace.arrow().arrow().arrow()),
                false,
                dont_skip_frames,
            );
        }
    }

    pub unsafe fn on_termination_during_run_microtasks(this: *mut Self) {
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
        let current_microtask = DirectHandle::<Microtask>::with_object(
            cast::<TaggedHeapObject, Tagged<Microtask>, Microtask, HeapObject>(Heap::current_microtask(
                Self::heap_mut(this),
            )),
            this,
        );
        Heap::set_current_microtask(
            Self::heap_mut(this),
            ReadOnlyRoots::from_isolate(this).undefined_value().base.base,
        );
        if is_promise_reaction_job_task_heap_object(current_microtask.deref().base) {
            let promise_reaction_job_task = cast::<
                DirectHandle<Microtask>,
                DirectHandle<PromiseReactionJobTask>,
                PromiseReactionJobTask,
                Microtask,
            >(current_microtask);
            let mut promise_or_capability = DirectHandle::<HeapObject>::with_object_heap_object(
                PromiseReactionJobTask::promise_or_capability(promise_reaction_job_task.arrow().arrow().arrow()).base,
                this,
            );
            if is_promise_capability_heap_object(promise_or_capability.deref_heap_object()) {
                promise_or_capability =
                    DirectHandle::<HeapObject>::from_direct_handle_js_receiver_union(direct_handle_tagged::<
                        TaggedUnion<Union<JSReceiver, Undefined>>,
                        Union<JSReceiver, Undefined>,
                    >(
                        PromiseCapability::promise(
                            cast::<
                                DirectHandle<HeapObject>,
                                DirectHandle<PromiseCapability>,
                                PromiseCapability,
                                HeapObject,
                            >(promise_or_capability)
                            .arrow()
                            .arrow()
                            .arrow(),
                        ),
                        this,
                    ));
            }
            if is_js_promise_heap_object(promise_or_capability.deref_heap_object()) {
                Self::on_promise_after(
                    this,
                    cast::<DirectHandle<HeapObject>, DirectHandle<JSPromise>, JSPromise, HeapObject>(
                        promise_or_capability,
                    ),
                );
            }
        } else if is_promise_resolve_thenable_job_task_heap_object(current_microtask.deref().base) {
            let promise_resolve_thenable_job_task = cast::<
                DirectHandle<Microtask>,
                DirectHandle<PromiseResolveThenableJobTask>,
                PromiseResolveThenableJobTask,
                Microtask,
            >(current_microtask);
            let promise_to_resolve = DirectHandle::<JSPromise>::with_object(
                PromiseResolveThenableJobTask::promise_to_resolve(
                    promise_resolve_thenable_job_task.arrow().arrow().arrow(),
                ),
                this,
            );
            Self::on_promise_after(this, promise_to_resolve);
        }
        Self::set_termination_on_external_try_catch(this);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_promise_reject_callback(this: *mut Self, callback: Option<unsafe fn(PromiseRejectMessage)>) {
        (*this).promise_reject_callback = callback;
    }

    pub unsafe fn report_promise_reject(
        this: *mut Self,
        promise: DirectHandle<JSPromise>,
        value: DirectHandle<Object>,
        event: PromiseRejectEvent,
    ) {
        if (*this).promise_reject_callback.is_none() {
            return;
        }
        rt::known((*this).promise_reject_callback)(PromiseRejectMessage::new(
            Utils::to_local_js_promise(promise),
            event,
            Utils::to_local_object(value),
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_use_counter_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*mut v8_isolate::Isolate, u32)>,
    ) {
        (*this).use_counter_callback = callback;
    }

    pub unsafe fn count_usage(this: *mut Self, feature: UseCounterFeature) {
        Self::count_usage_vector(
            this,
            vector_of_initializer_list::<UseCounterFeature>(initializer_list::of(&[feature])),
        );
    }

    /// Count multiple usages at once; cheaper than calling the {CountUsage}
    /// separately for each feature.
    pub unsafe fn count_usage_vector(this: *mut Self, features: ConstVector<UseCounterFeature>) {
        // The counter callback
        // - may cause the embedder to call into V8, which is not generally possible
        //   during GC.
        // - requires a current native context, which may not always exist.
        // TODO(jgruber): Consider either removing the native context requirement in
        // blink, or passing it to the callback explicitly.
        if matches!(Heap::gc_state(&raw const (*this).heap), HeapState::NOT_IN_GC)
            && !Self::context(this).base.is_null()
        {
            if (*this).use_counter_callback.is_some() {
                let _handle_scope = rt::scoped(HandleScope::new(this));
                for feature in rt::values(features.begin(), features.end()) {
                    rt::known((*this).use_counter_callback)(this as *mut v8_isolate::Isolate, feature as u32);
                }
            }
        } else {
            Heap::increment_deferred_counts(&raw mut (*this).heap, features);
        }
    }

    pub unsafe fn get_next_script_id(this: *mut Self) -> i32 { Heap::next_script_id(Self::heap_mut(this)) }

    pub unsafe fn get_turbo_cfg_file_name(ret: *mut string, isolate: *mut Self) {
        let filename = V8_FLAGS.trace_turbo_cfg_file.to_str();
        if !filename.is_null() {
            *ret = string::with_s(filename, rt::zeroed!(allocator<i8>));
            return;
        }
        rt::object!(os = ostringstream::construct());
        print_str(
            ostream::shl_i32(print_str(os as *mut ostream, c"turbo-".as_ptr()), OS::get_current_process_id()),
            c"-".as_ptr(),
        );
        if !isolate.is_null() {
            ostream::shl_i32(os as *mut ostream, Self::id(isolate));
        } else {
            print_str(os as *mut ostream, c"any".as_ptr());
        }
        print_str(os as *mut ostream, c".cfg".as_ptr());
        ostringstream::str(ret, os);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Heap::detached_contexts tracks detached contexts as pairs
    /// (the context, number of GC since the context was detached).
    pub unsafe fn add_detached_context(this: *mut Self, context: DirectHandle<contexts::Context>) {
        let _scope = rt::scoped(HandleScope::new(this));
        let mut detached_contexts = Factory::detached_contexts(Self::factory(this));
        detached_contexts = WeakArrayList::add_to_end_with_value2(
            this,
            detached_contexts,
            MaybeObjectDirectHandle::weak(DirectHandle::<Object>::from_direct_handle_context(context)),
            Smi::zero(),
        );
        Heap::set_detached_contexts(Self::heap_mut(this), detached_contexts.deref());
    }

    pub unsafe fn check_detached_contexts_after_gc(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(this));
        let detached_contexts =
            DirectHandle::<WeakArrayList>::from_handle(Factory::detached_contexts(Self::factory(this)));
        let length =
            *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(detached_contexts.arrow().arrow().arrow()));
        if length == 0 {
            return;
        }
        let mut new_length: u32 = 0;
        let mut i: u32 = 0;
        while i < length {
            let context = WeakArrayList::get(detached_contexts.arrow().arrow().arrow(), i);
            if !context.base.is_cleared_weak() {
                let mark_sweeps =
                    WeakArrayList::get(detached_contexts.arrow().arrow().arrow(), i + 1).base.to_smi().value();
                WeakArrayList::set_maybe_object(
                    detached_contexts.arrow().arrow().arrow(),
                    new_length,
                    context,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                WeakArrayList::set(
                    detached_contexts.arrow().arrow().arrow(),
                    new_length.wrapping_add(1),
                    Smi::from_int(mark_sweeps.wrapping_add(1)),
                );
                new_length = new_length.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        WeakArrayList::set_length(detached_contexts.arrow().arrow().arrow(), new_length);
        let mut last_context_index = new_length;
        while last_context_index < length {
            WeakArrayList::set(detached_contexts.arrow().arrow().arrow(), last_context_index, Smi::zero());
            last_context_index += 1;
        }
        if V8_FLAGS.trace_detached_contexts.to_bool() {
            print_f(
                c"%d detached contexts are collected out of %d\n".as_ptr(),
                rt::va!(length.wrapping_sub(new_length), length),
            );
            let mut i: u32 = 0;
            while i < new_length {
                let context = WeakArrayList::get(detached_contexts.arrow().arrow().arrow(), i);
                let mark_sweeps =
                    WeakArrayList::get(detached_contexts.arrow().arrow().arrow(), i + 1).base.to_smi().value();
                if mark_sweeps > 3 {
                    print_f(
                        c"detached context %p\n survived %d GCs (leak?)\n".as_ptr(),
                        rt::va!(context.base.ptr() as *mut rt::c_void, mark_sweeps),
                    );
                }
                i = i.wrapping_add(2);
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Detach the environment from its outer global object.
    pub unsafe fn detach_global(this: *mut Self, env: DirectHandle<NativeContext>) {
        if NativeContext::is_detached(env.arrow().arrow().arrow()) {
            // Respective global_proxy_for_api object must be "attached" to the
            // global object.
            return;
        }
        // Create a copy of JSGlobalProxy that will be used as holder for contextual
        // accesses to global properties in detached context that involve Api
        // callbacks (both accessor and interceptor).
        // This JSGlobalProxy keeps 1:1 relationship to JSGlobalObject but looses
        // the global object identity and looses connection to respective embedder
        // fields and Api wrappers.
        let _cmp = cmp_eq_impl_tagged::<JSGlobalProxy, JSGlobalProxy>(
            JSGlobalObject::global_proxy_for_api(NativeContext::global_object(env.arrow().arrow().arrow()).arrow()),
            JSGlobalObject::global_proxy(NativeContext::global_object(env.arrow().arrow().arrow()).arrow()),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"env->global_object()->global_proxy_for_api() == env->global_object()->global_proxy()"
        );
        let map = DirectHandle::<Map>::with_object(
            HeapObject::map(
                JSGlobalObject::global_proxy_for_api(NativeContext::global_object(env.arrow().arrow().arrow()).arrow())
                    .arrow() as *const HeapObject,
            ),
            this,
        );
        let global_proxy_for_api =
            DirectHandle::<JSGlobalProxy>::from_handle(cast::<
                Handle<JSObject>,
                Handle<JSGlobalProxy>,
                JSGlobalProxy,
                JSObject,
            >(Factory::new_js_object_from_map(
                Self::factory(this),
                map,
                AllocationType::Old,
                MaybeDirectHandle::<AllocationSite>::new(),
                NewJSObjectType::MaybeEmbedderFieldsAndApiWrapper,
            )));
        JSGlobalObject::set_global_proxy_for_api(
            NativeContext::global_object(env.arrow().arrow().arrow()).arrow(),
            global_proxy_for_api.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let global_proxy =
            DirectHandle::<JSGlobalProxy>::with_object(NativeContext::global_proxy(env.arrow().arrow().arrow()), this);
        JSGlobalProxy::migrate_to_contextless_map(
            this,
            global_proxy,
            DirectHandle::<JSPrototype>::from_handle_null(FactoryBase::<Factory>::null_value(
                Self::factory(this) as *mut FactoryBase<Factory>
            )),
            DirectHandle::<Union<FunctionTemplateInfo, Null>>::from_handle_null(FactoryBase::<Factory>::null_value(
                Self::factory(this) as *mut FactoryBase<Factory>,
            )),
            c"DetachGlobal".as_ptr(),
        );
        if V8_FLAGS.track_detached_contexts.to_bool() {
            Self::add_detached_context(this, DirectHandle::<contexts::Context>::from_direct_handle_native_context(env));
        }
        NativeContext::set_microtask_queue(
            env.arrow().arrow().arrow(),
            IsolateForPointerCompression::new(this),
            std::ptr::null_mut::<MicrotaskQueue>(),
        );
        // Invalidate the enqueue_microtask cache if it references this context.
        if Self::current_microtask_native_context(this).base.eq(env.deref().base.base) {
            Self::set_current_microtask_native_context(this, TaggedObject::from_tagged_impl(Smi::zero().base));
        }
        // Set security token back to default (unique) state making sure that only
        // accesses from the same native context are allowed.
        contexts::Context::set_security_token(
            env.arrow().arrow().arrow() as *mut contexts::Context,
            TaggedObject::from_tagged_impl(NativeContext::global_object(env.arrow().arrow().arrow()).base.base),
        );
        // Invalidate LoadGlobalIC/StoreGlobalIC handlers to enforce access checks
        // for the rewired global proxy from the detached context.
        JSObject::invalidate_prototype_validity_cell(NativeContext::global_object(env.arrow().arrow().arrow()));
    }

    pub unsafe fn set_is_loading(this: *mut Self, is_loading: bool) {
        if is_loading {
            Heap::notify_loading_started(Self::heap_mut(this));
        } else {
            Heap::notify_loading_ended(Self::heap_mut(this), LeaveHeapState::Notify);
        }
        if V8_FLAGS.trace_rail.to_bool() {
            // TODO(crbug.com/373688984): Switch to a trace flag for loading state.
            print_isolate(
                this as *mut rt::c_void,
                c"RAIL mode: %s\n".as_ptr(),
                rt::va!(if is_loading { c"LOAD".as_ptr() } else { c"ANIMATION".as_ptr() }),
            );
        }
    }

    pub unsafe fn set_is_input_handling(this: *mut Self, is_input_handling: bool) {
        if is_input_handling {
            Heap::notify_input_handling_started(Self::heap_mut(this));
        } else {
            Heap::notify_input_handling_ended(Self::heap_mut(this), LeaveHeapState::Notify);
        }
    }

    pub unsafe fn set_priority(this: *mut Self, priority: IsolatePriority) {
        AtomicIsolatePriority::assign(&raw mut (*this).priority, priority);
        GCTracer::update_current_event_priority(
            Heap::tracer(Self::heap_mut(this)),
            __atomic_base::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_isolate_priority(
                &raw const (*this).priority.base,
            ),
        );
        if matches!(
            __atomic_base::<IsolatePriority, __cxx_atomic_base_impl<IsolatePriority>>::to_isolate_priority(
                &raw const (*this).priority.base
            ),
            IsolatePriority::BestEffort
        ) {
            Heap::activate_memory_reducer_if_needed(Self::heap_mut(this));
        }
    }
}

pub static PRINT_WITH_TIMESTAMP_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
impl Isolate {
    pub unsafe fn print_with_timestamp(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(PRINT_WITH_TIMESTAMP_MUTEX.p())));
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        vsnprintf(OUTPUT_BUFFER.p() as *mut i8, BUFFER_SIZE, format, &raw mut arguments as *mut __va_list_tag);
        OS::print(
            c"[%d:%p:%d] %8.0f ms: %s".as_ptr(),
            rt::va!(
                OS::get_current_process_id(),
                this as *mut rt::c_void,
                Self::id(this),
                Self::time_millis_since_init(this),
                OUTPUT_BUFFER.p() as *mut i8
            ),
        );
    }
}

pub const BUFFER_SIZE: usize = (16 * KB) as usize;

pub static OUTPUT_BUFFER: rt::Global<[i8; (16 * KB) as usize]> = rt::Global::zeroed();

impl Isolate {
    pub unsafe fn set_idle(this: *mut Self, is_idle: bool) {
        let state = Self::current_vm_state(this);
        if Self::js_entry_sp(this) != NULL_ADDRESS {
            return;
        }
        if is_idle {
            Self::set_current_vm_state(this, StateTag::IDLE);
        } else if matches!(state, StateTag::IDLE) {
            Self::set_current_vm_state(this, StateTag::IDLE_EXTERNAL);
        }
    }

    /// Changing various modes can cause differences in generated bytecode which
    /// interferes with lazy source positions, so this should be called immediately
    /// before such a mode change to ensure that this cannot happen.
    pub unsafe fn collect_source_positions_for_all_bytecode_arrays(this: *mut Self) {
        if !(*this).initialized {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(this));
        rt::scoped!(VectorSharedFunctionInfoHandle, sfis = VectorSharedFunctionInfoHandle::new());
        {
            rt::object!(
                iterator = HeapObjectIterator::construct(Self::heap_mut(this), HeapObjectsFiltering::NoFiltering)
            );
            let mut obj = HeapObjectIterator::next(iterator);
            while !obj.is_null() {
                'next: {
                    if !is_shared_function_info_heap_object(obj) {
                        break 'next;
                    }
                    let sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(obj);
                    // If the script is a Smi, then the SharedFunctionInfo is in
                    // the process of being deserialized.
                    let script = SharedFunctionInfo::raw_script(sfi.arrow(), ACQUIRE_LOAD);
                    if is_smi_object(script) {
                        break 'next;
                    }
                    if !SharedFunctionInfo::can_collect_source_position(sfi.arrow(), this) {
                        break 'next;
                    }
                    VectorSharedFunctionInfoHandle::push_back_move(
                        &raw mut sfis,
                        Handle::<SharedFunctionInfo>::with_object(sfi, this),
                    );
                }
                obj = HeapObjectIterator::next(iterator);
            }
        }
        for sfi in rt::values(
            VectorSharedFunctionInfoHandle::begin_mut(&raw mut sfis).__i,
            VectorSharedFunctionInfoHandle::end_mut(&raw mut sfis).__i,
        ) {
            SharedFunctionInfo::ensure_source_positions_available(
                this,
                DirectHandle::<SharedFunctionInfo>::from_handle(sfi),
            );
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_string_from_locales(ret: *mut string, isolate: *mut Isolate, locales: DirectHandle<Object>) {
    if is_undefined_object(locales.deref_object()) {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret = {
        string::with_s(
            rt::scoped(crate::src::objects::string::String::to_c_string(
                cast::<
                    TaggedObject,
                    Tagged<crate::src::objects::string::String>,
                    crate::src::objects::string::String,
                    Object,
                >(locales.deref_object())
                .arrow(),
                std::ptr::null_mut::<usize>(),
            ))
            .0
            .get(),
            rt::zeroed!(allocator<i8>),
        )
    };
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn string_equals_locales(isolate: *mut Isolate, str_: *const string, locales: DirectHandle<Object>) -> bool {
    if is_undefined_object(locales.deref_object()) {
        return string::empty(str_);
    }
    crate::src::objects::string::String::is_equal_to::<i8, { EqualityType::WholeString as i32 }>(
        cast::<
            DirectHandle<Object>,
            DirectHandle<crate::src::objects::string::String>,
            crate::src::objects::string::String,
            Object,
        >(locales)
        .arrow()
        .arrow()
        .arrow(),
        vector_of_with_size::<*const i8, ConstVector<i8>>(string::c_str(str_), string::length(str_)),
    )
}

impl Isolate {
    pub unsafe fn default_locale(this: *mut Self) -> *const string {
        if string::empty(&raw const (*this).default_locale) {
            rt::object!(Locale, default_locale = construct_3());
            // Translate ICU's fallback locale to a well-known locale.
            if strcmp(get_name(default_locale), c"en_US_POSIX".as_ptr()) == 0
                || strcmp(get_name(default_locale), c"c".as_ptr()) == 0
            {
                Self::set_default_locale(
                    this,
                    &rt::scoped(string::with_s(c"en-US".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                );
            } else {
                // Set the locale
                {
                    rt::temp!(t, Maybe<string>);
                    rt::temp!(t_2, string);
                    if Locale::is_bogus(default_locale) != 0 {
                        *t_2.p() = string::with_s(c"und".as_ptr(), rt::zeroed!(allocator<i8>));
                    } else {
                        Maybe::<string>::from_just_move_string(t_2.p(), {
                            Intl::to_language_tag(t.p(), default_locale);
                            t.live()
                        });
                    }
                    Self::set_default_locale(this, t_2.live());
                }
            }
        }
        &raw const (*this).default_locale
    }
}

rt::forward!(Isolate as DefaultLocale: default_locale(this: *mut Self) -> *const string = Self::default_locale);

impl Isolate {
    pub unsafe fn set_default_locale(this: *mut Self, locale: *const string) {
        string::assign_str_str_2(&raw mut (*this).default_locale, locale);
        (*this).isolate_data.default_locale_may_require_special_case_mapping =
            Intl::locale_requires_special_case_mapping(string::to_string_view(&raw const (*this).default_locale)) as u8;
    }

    pub unsafe fn reset_default_locale(this: *mut Self) {
        string::clear(&raw mut (*this).default_locale);
        (*this).isolate_data.default_locale_may_require_special_case_mapping = true as u8;
        Self::clear_cached_icu_objects(this);
        // We inline fast paths assuming certain locales. Since this path is rarely
        // taken, we deoptimize everything to keep things simple.
        Deoptimizer::deoptimize_all(this);
    }

    /// Returns a shared_ptr, not a raw pointer, so that the object stays alive
    /// while the caller uses it, even if the cache entry is replaced.
    pub unsafe fn get_cached_icu_object(
        this: *mut Self,
        cache_type: ICUObjectCacheType,
        locales: DirectHandle<Object>,
    ) -> shared_ptr<UMemory> {
        let entry = (&raw mut (*this).icu_object_cache as *mut ICUObjectCacheEntry).offset(cache_type as isize)
            as *const ICUObjectCacheEntry;
        if string_equals_locales(this, &raw const (*entry).locales, locales) {
            <shared_ptr<UMemory>>::new_copy((*entry).obj)
        } else {
            <shared_ptr<UMemory>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        }
    }

    pub unsafe fn set_icu_object_in_cache(
        this: *mut Self,
        cache_type: ICUObjectCacheType,
        locales: DirectHandle<Object>,
        mut obj: shared_ptr<UMemory>,
    ) {
        let _obj = rt::guard(&raw mut obj);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, ICUObjectCacheEntry);
            ICUObjectCacheEntry::assign_move(
                (&raw mut (*this).icu_object_cache as *mut ICUObjectCacheEntry).offset(cache_type as isize),
                {
                    get_string_from_locales(t.p(), this, locales);
                    *t_2.p() =
                        ICUObjectCacheEntry::with_locales(t.live(), <shared_ptr<UMemory>>::new_move(&raw mut obj));
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn clear_cached_icu_object(this: *mut Self, cache_type: ICUObjectCacheType) {
        ICUObjectCacheEntry::assign_move(
            (&raw mut (*this).icu_object_cache as *mut ICUObjectCacheEntry).offset(cache_type as isize),
            &mut rt::scoped(ICUObjectCacheEntry::new()).0,
        );
    }

    pub unsafe fn clear_cached_icu_objects(this: *mut Self) {
        for i in 0..Self::ICU_OBJECT_CACHE_TYPE_COUNT {
            Self::clear_cached_icu_object(this, ICUObjectCacheType::from_raw(i));
        }
    }
}

impl StackLimitCheck {
    pub unsafe fn handle_stack_overflow_and_termination_request(this: *mut Self) -> bool {
        if (*this).has_overflowed() {
            Isolate::stack_overflow((*this).isolate);
            return true;
        }
        if StackGuard::has_termination_request(Isolate::stack_guard((*this).isolate)) {
            Isolate::terminate_execution((*this).isolate);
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
    pub unsafe fn js_has_overflowed(this: *const Self, gap: usize) -> bool {
        let stack_guard = Isolate::stack_guard((*this).isolate);
        stack_below_limit_with_gap(get_current_stack_position(), gap, StackGuard::real_climit(stack_guard))
    }

    /// Use this to check for stack-overflow when entering runtime from Wasm code.
    /// If it is called from the central stack, while a switch was performed,
    /// it checks logical stack limit of a secondary stack stored in the isolate,
    /// instead checking actual one.
    pub unsafe fn wasm_has_overflowed(this: *const Self, gap: usize) -> bool {
        let stack_guard = Isolate::stack_guard((*this).isolate);
        let active_stack = IsolateData::active_stack(Isolate::isolate_data_mut((*this).isolate));
        let fp = (*Isolate::thread_local_top_mut((*this).isolate)).c_entry_fp;
        // This must be called from a runtime function, so we must be on the central
        // stack and the c_entry FP must be set.
        let sp: usize;
        let limit: usize;
        if StackMemory::contains(active_stack, fp) {
            // If wasm was running on a secondary stack, we had to switch to the central
            // stack to perform this check, and the current SP is not relevant in this
            // case. Check whether the wasm SP overflowed the wasm stack limit instead.
            sp = fp.wrapping_add(ExitFrameConstants::CALLER_SP_DISPLACEMENT as usize);
            limit = StackMemory::jslimit(active_stack) as usize;
        } else {
            sp = get_current_stack_position();
            limit = StackGuard::real_climit(stack_guard);
        }
        stack_below_limit_with_gap(sp, gap, limit)
    }

    /// Initial stack check for growable stacks. Called from a fast C call.
    pub unsafe fn wasm_growable_stack_has_overflowed(this: *const Self, gap: usize) -> bool {
        // Initial stack overflow check for growable stacks.
        // Called from a fast C call, check the current SP directly.
        let active_stack = IsolateData::active_stack(Isolate::isolate_data_mut((*this).isolate));
        let sp = get_current_stack_position();
        let limit = StackMemory::jslimit(active_stack) as usize;
        stack_below_limit_with_gap(sp, gap, limit)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl SaveContext {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).context = Handle::<contexts::Context>::new();
        (*this).topmost_script_having_context = Handle::<contexts::Context>::new();
        if !Isolate::context(isolate).base.is_null() {
            (*this).context = Handle::<contexts::Context>::with_object(Isolate::context(isolate), isolate);
        }
        if !Isolate::topmost_script_having_context(isolate).base.is_null() {
            (*this).topmost_script_having_context =
                Handle::<contexts::Context>::with_object(Isolate::topmost_script_having_context(isolate), isolate);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_context(
            (*this).isolate,
            if (*this).context.base.is_null() { <Tagged<contexts::Context>>::new() } else { (*this).context.deref() },
        );
        Isolate::set_topmost_script_having_context(
            (*this).isolate,
            if (*this).topmost_script_having_context.base.is_null() {
                <Tagged<contexts::Context>>::new()
            } else {
                (*this).topmost_script_having_context.deref()
            },
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl SaveAndSwitchContext {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, new_context: Tagged<contexts::Context>) {
        SaveContext::construct(this as *mut SaveContext, isolate);
        Isolate::set_context(isolate, new_context);
    }
}

impl Isolate {
    pub unsafe fn add_code_memory_range(this: *mut Self, mut range: MemoryRange) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).code_pages_mutex));
        let old_code_pages = Self::get_code_pages(this);
        let new_code_pages: *mut vector<MemoryRange, allocator<MemoryRange>> =
            if old_code_pages == &raw mut (*this).code_pages_buffer1 {
                &raw mut (*this).code_pages_buffer2
            } else {
                &raw mut (*this).code_pages_buffer1
            };
        // Copy all existing data from the old vector to the new vector and insert the
        // new page.
        vector::<MemoryRange, allocator<MemoryRange>>::clear(new_code_pages);
        vector::<MemoryRange, allocator<MemoryRange>>::reserve(
            new_code_pages,
            vector::<MemoryRange, allocator<MemoryRange>>::size(old_code_pages).wrapping_add(1),
        );
        merge(
            vector::<MemoryRange, allocator<MemoryRange>>::begin_mut(old_code_pages),
            vector::<MemoryRange, allocator<MemoryRange>>::end_mut(old_code_pages),
            &raw mut range,
            (&raw mut range).add(1),
            back_inserter::<vector<MemoryRange, allocator<MemoryRange>>>(new_code_pages),
            |a: MemoryRange, b: MemoryRange| a.start < b.start,
        );
        // Atomically switch out the pointer
        Self::set_code_pages(this, new_code_pages);
    }

    /// |chunk| is either a Page or an executable LargePage.
    pub unsafe fn add_code_memory_chunk(this: *mut Self, chunk: *mut MutablePage) {}

    pub unsafe fn add_code_range(this: *mut Self, begin: usize, length_in_bytes: usize) {
        Self::add_code_memory_range(this, MemoryRange { start: begin as *mut rt::c_void, length_in_bytes });
    }

    pub unsafe fn requires_code_range(this: *const Self) -> bool { PLATFORM_REQUIRES_CODE_RANGE && !(*this).jitless }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_or_register_recorder_context_id(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
    ) -> RecorderContextId {
        if (*this).serializer_enabled {
            return RecorderContextId::empty();
        }
        let id = contexts::Context::recorder_context_id(context.arrow().arrow().arrow() as *const contexts::Context);
        if is_null_or_undefined(id) {
            let _cmp = cmp_lt_impl_lhs::<usize>((*this).last_recorder_context_id, Smi::MAX_VALUE);
            rt::check!(_cmp, v8_fatal, c"last_recorder_context_id_ < i::Smi::kMaxValue");
            contexts::Context::set_recorder_context_id(
                context.arrow().arrow().arrow() as *mut contexts::Context,
                TaggedObject::from_tagged_impl(
                    Smi::from_intptr({
                        (*this).last_recorder_context_id = (*this).last_recorder_context_id.wrapping_add(1);
                        (*this).last_recorder_context_id
                    } as isize)
                    .base,
                ),
            );
            let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(this as *mut v8_isolate::Isolate));
            let result = UnorderedMapContext::emplace_usize_ref(
                &raw mut (*this).recorder_context_id_map,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*mut usize, tuple_1_2<*mut usize>>(&raw mut (*this).last_recorder_context_id),
                &mut forward_as_tuple_2::<
                    *mut *mut v8_isolate::Isolate,
                    Local<Context>,
                    tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>,
                    *mut v8_isolate::Isolate,
                    Local<Context>,
                >(
                    &mut (this as *mut v8_isolate::Isolate),
                    &mut to_api_handle::<Context>(DirectHandle::<Object>::from_direct_handle_native_context(context)),
                ),
            );
            PersistentBase::<Context>::set_weak_with_parameter_void(
                &raw mut (*result.first.arrow()).second as *mut PersistentBase<Context>,
                (*this).last_recorder_context_id as *mut rt::c_void,
                Some(Self::remove_context_id_callback),
                WeakCallbackType::Parameter,
            );
            RecorderContextId::with_id((*this).last_recorder_context_id)
        } else {
            RecorderContextId::with_id(Smi::to_int(id) as usize)
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_context_from_recorder_context_id(this: *mut Self, id: RecorderContextId) -> MaybeLocal<Context> {
        let result = UnorderedMapContext::find_mut_usize(&raw mut (*this).recorder_context_id_map, &raw const id.id);
        if unordered_map::eq::<usize, Global<Context>>(
            result,
            UnorderedMapContext::end_mut(&raw mut (*this).recorder_context_id_map),
        ) || (*result.arrow()).second.base.base.is_empty()
        {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(PersistentBase::<Context>::get(
            &raw mut (*result.arrow()).second as *const PersistentBase<Context>,
            this as *mut v8_isolate::Isolate,
        ))
    }

    pub unsafe fn update_long_task_stats(this: *mut Self) {
        if (*this).last_long_task_stats_counter != (*this).isolate_data.long_task_stats_counter {
            (*this).last_long_task_stats_counter = (*this).isolate_data.long_task_stats_counter;
            (*this).long_task_stats = LongTaskStats {
                gc_full_atomic_wall_clock_duration_us: 0,
                gc_full_incremental_wall_clock_duration_us: 0,
                gc_young_wall_clock_duration_us: 0,
                v8_execute_us: 0,
            };
        }
    }

    pub unsafe fn get_current_long_task_stats(this: *mut Self) -> *mut LongTaskStats {
        Self::update_long_task_stats(this);
        &raw mut (*this).long_task_stats
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remove_context_id_callback(data: *const WeakCallbackInfo<(), rt::c_void>) {
        let isolate = WeakCallbackInfo::<(), rt::c_void>::get_isolate(data) as *mut Self;
        let context_id = WeakCallbackInfo::<(), rt::c_void>::get_parameter(data) as usize;
        UnorderedMapContext::erase_k_usize(&raw mut (*isolate).recorder_context_id_map, &raw const context_id);
    }

    pub unsafe fn main_thread_local_heap(this: *mut Self) -> *mut LocalHeap {
        LocalIsolate::heap_mut(Self::main_thread_local_isolate(this))
    }

    /// |chunk| is either a Page or an executable LargePage.
    pub unsafe fn remove_code_memory_chunk(this: *mut Self, chunk: *mut MutablePage) {}

    pub unsafe fn load_from_stack_count_address(function_name: *const i8) -> usize {
        if (*STACK_ACCESS_COUNT_MAP.p()).is_null() {
            let p = rt::operator_new(size_of::<MapUsizePairString>()) as *mut MapUsizePairString;
            MapUsizePairString::construct(p);
            *STACK_ACCESS_COUNT_MAP.p() = p;
        }
        let map = *STACK_ACCESS_COUNT_MAP.p();
        rt::scoped!(string, name = string::with_s(function_name, rt::zeroed!(allocator<i8>)));
        // It is safe to return the address of std::map values.
        // Only iterators and references to the erased elements are invalidated.
        &raw mut (*MapUsizePairString::index_copy_usize_pair(map, &raw const name)).first as usize
    }

    pub unsafe fn store_to_stack_count_address(function_name: *const i8) -> usize {
        if (*STACK_ACCESS_COUNT_MAP.p()).is_null() {
            let p = rt::operator_new(size_of::<MapUsizePairString>()) as *mut MapUsizePairString;
            MapUsizePairString::construct(p);
            *STACK_ACCESS_COUNT_MAP.p() = p;
        }
        let map = *STACK_ACCESS_COUNT_MAP.p();
        rt::scoped!(string, name = string::with_s(function_name, rt::zeroed!(allocator<i8>)));
        // It is safe to return the address of std::map values.
        // Only iterators and references to the erased elements are invalidated.
        &raw mut (*MapUsizePairString::index_copy_usize_pair(map, &raw const name)).second as usize
    }

    /// Access to the global "locals block list cache". Caches outer-stack
    /// allocated variables per ScopeInfo for debug-evaluate.
    /// We also store a strong reference to the outer ScopeInfo to keep all
    /// blocklists along a scope chain alive.
    pub unsafe fn locals_block_list_cache_rehash(this: *mut Self) {
        if heap_object::is_ephemeron_hash_table(Heap::locals_block_list_cache(Self::heap_mut(this))) {
            let cache = cast::<TaggedHeapObject, Tagged<EphemeronHashTable>, EphemeronHashTable, HeapObject>(
                Heap::locals_block_list_cache(Self::heap_mut(this)),
            );
            HashTable::<EphemeronHashTable, EphemeronHashTableShape>::rehash_ephemeron_hash_table(
                cache.arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>
            );
        }
    }

    pub unsafe fn locals_block_list_cache_set(
        this: *mut Self,
        scope_info: DirectHandle<ScopeInfo>,
        outer_scope_info: DirectHandle<ScopeInfo>,
        locals_blocklist: DirectHandle<StringSet>,
    ) {
        let mut cache: Handle<EphemeronHashTable> =
            if heap_object::is_ephemeron_hash_table(Heap::locals_block_list_cache(Self::heap_mut(this))) {
                handle::<Tagged<EphemeronHashTable>, EphemeronHashTable>(
                    cast::<TaggedHeapObject, Tagged<EphemeronHashTable>, EphemeronHashTable, HeapObject>(
                        Heap::locals_block_list_cache(Self::heap_mut(this)),
                    ),
                    this,
                )
            } else {
                check!(
                    is_undefined(Heap::locals_block_list_cache(Self::heap_mut(this))),
                    c"IsUndefined(heap()->locals_block_list_cache())"
                );
                let initial_capacity: i32 = 8;
                HashTable::<EphemeronHashTable, EphemeronHashTableShape>::make(
                    this,
                    initial_capacity as u32,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                )
            };
        let value: DirectHandle<Object> = if !outer_scope_info.is_null() {
            DirectHandle::<Object>::from_direct_handle_tuple2(Factory::new_tuple2(
                Self::factory(this),
                DirectHandle::<Object>::from_direct_handle_scope_info(outer_scope_info),
                DirectHandle::<Object>::from_direct_handle_string_set(locals_blocklist),
                AllocationType::Young,
            ))
        } else {
            DirectHandle::<Object>::from_direct_handle_string_set(locals_blocklist)
        };
        check!(!value.is_null(), c"!value.is_null()");
        cache = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::put(
            this,
            cache,
            DirectHandle::<Object>::from_direct_handle_scope_info(scope_info),
            value,
        );
        Heap::set_locals_block_list_cache(Self::heap_mut(this), cache.deref().base);
    }

    /// Returns either `TheHole` or `StringSet`.
    pub unsafe fn locals_block_list_cache_get(
        this: *mut Self,
        scope_info: DirectHandle<ScopeInfo>,
    ) -> TaggedUnion<Union<TheHole, StringSet>> {
        if !heap_object::is_ephemeron_hash_table(Heap::locals_block_list_cache(Self::heap_mut(this))) {
            return <TaggedUnion<Union<TheHole, StringSet>>>::from_tagged_read_only::<TheHole>(
                ReadOnlyRoots::from_isolate(this).the_hole_value(),
            );
        }
        let maybe_value = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::lookup(
            cast::<TaggedHeapObject, Tagged<EphemeronHashTable>, EphemeronHashTable, HeapObject>(
                Heap::locals_block_list_cache(Self::heap_mut(this)),
            )
            .arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
            DirectHandle::<Object>::from_direct_handle_scope_info(scope_info),
        );
        if is_the_hole_object(maybe_value) {
            return <TaggedUnion<Union<TheHole, StringSet>>>::from_tagged::<TheHole>(cast::<
                TaggedObject,
                Tagged<TheHole>,
                TheHole,
                Object,
            >(maybe_value));
        }
        let mut tuple = <Tagged<Tuple2>>::new();
        if try_cast::<TaggedObject, Tagged<Tuple2>, Tuple2, Object, (), (), (), (), (), (), false>(
            maybe_value,
            &raw mut tuple,
        ) {
            return <TaggedUnion<Union<TheHole, StringSet>>>::from_tagged::<StringSet>(cast::<
                TaggedObject,
                Tagged<StringSet>,
                StringSet,
                Object,
            >(Tuple2::value2(
                tuple.arrow(),
            )));
        }
        check!(is_string_set(maybe_value), c"IsStringSet(maybe_value)");
        <TaggedUnion<Union<TheHole, StringSet>>>::from_tagged::<StringSet>(cast::<
            TaggedObject,
            Tagged<StringSet>,
            StringSet,
            Object,
        >(maybe_value))
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn default_wasm_async_resolve_promise_callback(
    isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    resolver: Local<PromiseResolver>,
    result: Local<Value>,
    success: WasmAsyncSuccess,
) {
    rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
    let ret_: Maybe<bool> = if matches!(success, WasmAsyncSuccess::Success) {
        PromiseResolver::resolve(Local::<PromiseResolver>::arrow(&raw const resolver), context, result)
    } else {
        PromiseResolver::reject(Local::<PromiseResolver>::arrow(&raw const resolver), context, result)
    };
    // It's guaranteed that no exceptions will be thrown by these
    // operations, but execution might be terminating.
    check!(
        (if ret_.is_just() {
            Maybe::<bool>::from_just(&raw const ret_)
        } else {
            v8_isolate::Isolate::is_execution_terminating(isolate)
        }),
        c"ret.IsJust() ? ret.FromJust() : isolate->IsExecutionTerminating()"
    );
}

impl Isolate {
    pub unsafe fn initialize_builtin_js_dispatch_table(this: *mut Self) {
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let jdt = Self::js_dispatch_table(this);
        // For static dispatch handles we need:
        // 1. Builtins be shared across isolates.
        // 2. Predictable handles in the dispatch table's r/o segment.
        const { assert!(Builtins::kCodeObjectsAreInROSpace) };
        const { assert!(SegmentedTableBase::USE_CONTIGUOUS_MEMORY) };
        let mut last_handle = NULL_JS_DISPATCH_HANDLE;
        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(&raw mut (*jdt).base.base.base));
        let mut idx = JSBuiltinDispatchHandleRootIdx::FIRST;
        while (idx as i32) < JSBuiltinDispatchHandleRootIdx::Count as i32 {
            let builtin = JSBuiltinDispatchHandleRoot::to_builtin(idx);
            let mut code = Builtins::code(&raw mut (*this).builtins, builtin);
            if Code::is_disabled_builtin(code.arrow()) {
                // Initialize preallocated entry for disabled builtin with Illegal
                // builtin's Code to ensure that the actual builtin's code can't be
                // called by reusing the dispatch table handle.
                code = Builtins::code(&raw mut (*this).builtins, builtin::Illegal);
            }
            // Since we are sharing the dispatch handles we need all isolates to
            // share the builtin code objects.
            // TODO(olivf, 40931165): It might be more robust to get the static
            // parameter count of this builtin.
            let parameter_count = Code::parameter_count(code.arrow()) as i32;
            let handle = JSDispatchTable::allocate_and_initialize_entry(
                jdt,
                Heap::read_only_js_dispatch_table_space(Self::heap_mut(this)),
                parameter_count as u16,
                code,
            );
            // Read only entries should be consecutive.
            last_handle = handle;
            let _cmp = cmp_eq_impl_10::<JSDispatchHandleAliasTag, u32>(
                handle,
                JSDispatchTable::get_static_handle_for_read_only_segment_entry(idx as i32),
            );
            rt::check!(_cmp, v8_fatal, c"handle == JSDispatchTable::GetStaticHandleForReadOnlySegmentEntry(idx)");
            idx = JSBuiltinDispatchHandleRootIdx::from_raw((idx as i32).wrapping_add(1) as u32);
        }
    }

    pub unsafe fn print_number_string_cache_stats(this: *mut Self, comment: *const i8, final_summary: bool) {
        let write_barriers = StatsCounter::get(Counters::write_barriers(Self::counters(this))) as u32;
        let number_string_cache_smi_probes =
            StatsCounter::get(Counters::number_string_cache_smi_probes(Self::counters(this))) as u32;
        let number_string_cache_smi_misses =
            StatsCounter::get(Counters::number_string_cache_smi_misses(Self::counters(this))) as u32;
        let number_string_cache_double_probes =
            StatsCounter::get(Counters::number_string_cache_double_probes(Self::counters(this))) as u32;
        let number_string_cache_double_misses =
            StatsCounter::get(Counters::number_string_cache_double_misses(Self::counters(this))) as u32;
        print_f(c"=== NumberToString cache usage stats (%s):\n".as_ptr(), rt::va!(comment));
        if final_summary && write_barriers == 0 {
            // If write barriers count is zero, then it's most likely because
            // builtins are compiled without --native-code-counters.
            print_f(
                c"=== WARNING: empty stats! Ensure gn args contain: `v8_enable_snapshot_native_code_counters = true`\n"
                    .as_ptr(),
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
        print_f(
            c"=== SmiStringCache miss rate:    %.6f (%d / %d)\n".as_ptr(),
            rt::va!(smi_miss_rate, number_string_cache_smi_misses, number_string_cache_smi_probes),
        );
        //
        print_f(
            c"=== DoubleStringCache miss rate: %.6f (%d / %d)\n".as_ptr(),
            rt::va!(double_miss_rate, number_string_cache_double_misses, number_string_cache_double_probes),
        );
        let smi_string_cache_capacity =
            SmiStringCache::capacity(Factory::smi_string_cache(Self::factory(this)).arrow().arrow());
        let smi_string_used_entries =
            SmiStringCache::get_used_entries_count(Factory::smi_string_cache(Self::factory(this)).arrow().arrow());
        let double_string_cache_capacity =
            DoubleStringCache::capacity(Factory::double_string_cache(Self::factory(this)).arrow().arrow());
        let double_string_used_entries = DoubleStringCache::get_used_entries_count(
            Factory::double_string_cache(Self::factory(this)).arrow().arrow(),
        );
        let smi_cache_utilization_rate = smi_string_used_entries as f64 / smi_string_cache_capacity as f64;
        let double_cache_utilization_rate = double_string_used_entries as f64 / double_string_cache_capacity as f64;
        //
        print_f(
            c"=== SmiStringCache utilization:    %.6f (%d / %d)\n".as_ptr(),
            rt::va!(smi_cache_utilization_rate, smi_string_used_entries, smi_string_cache_capacity),
        );
        //
        print_f(
            c"=== DoubleStringCache utilization: %.6f (%d / %d)\n".as_ptr(),
            rt::va!(double_cache_utilization_rate, double_string_used_entries, double_string_cache_capacity),
        );
        if final_summary {
            print_f(c"=== --smi-string-cache-size=%d\n".as_ptr(), rt::va!(V8_FLAGS.smi_string_cache_size.value()));
            print_f(
                c"=== --double-string-cache-size=%d\n".as_ptr(),
                rt::va!(V8_FLAGS.double_string_cache_size.value()),
            );
        }
        print_f(c"\n".as_ptr(), rt::va!());
    }

    pub unsafe fn mark_context_slot_not_assigned_is_unreliable(this: *mut Self) {
        if Self::is_context_slot_not_assigned_unreliable(this) {
            return;
        }
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).context_slot_not_assigned_is_unreliable.base,
            true,
            MEMORY_ORDER_RELAXED,
        );
        // Abort any in-flight concurrent compilations that may have relied on
        // NotAssigned and deoptimize existing optimized code.
        Self::abort_concurrent_optimization(this, BlockingBehavior::Block);
        Deoptimizer::deoptimize_all(this);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/isolate.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
