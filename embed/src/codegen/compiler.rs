// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/compiler.cc, src/codegen/compiler.h
// What libv8.so has in another form than src/codegen/compiler.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCompileTask {
    /// Data needed for parsing and compilation. These need to be initialized
    /// before the compilation starts.
    pub isolate_for_local_isolate: Ptr<Isolate>,
    pub flags: UnoptimizedCompileFlags,
    pub compile_state: UnoptimizedCompileState,
    pub character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub stack_size: i32,
    pub worker_thread_runtime_call_stats: Ptr<WorkerThreadRuntimeCallStats>,
    pub timer: Ptr<TimedHistogram>,
    pub compilation_details: Ptr<CompilationDetails>,
    /// Data needed for merging onto the main thread after background finalization.
    pub persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub outer_function_sfi: MaybeHandle<SharedFunctionInfo>,
    pub script: Handle_2<Script>,
    pub is_compiled_scope: IsCompiledScope,
    pub finalize_unoptimized_compilation_data: FinalizeUnoptimizedCompilationDataList,
    pub jobs_to_retry_finalization_on_main_thread: DeferredFinalizationJobDataList,
    pub use_counts: SmallVector<UseCounterFeature, 8>,
    pub total_preparse_skipped: i32,
    /// The source is not available on the background thread, so the debug magic
    /// comment values are created from these locations when finalizing.
    pub debug_magic_comment_locations: DebugMagicCommentLocations,
    /// Single function data for top-level function compilation.
    pub input_shared_info: MaybeHandle<SharedFunctionInfo>,
    pub start_position: i32,
    pub end_position: i32,
    pub function_literal_id: i32,
    pub compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    pub compile_hint_callback_data: Ptr<rt::c_void>,
}

impl BackgroundCompileTask {
    /// Creates a new task that when run will parse and compile the streamed
    /// script associated with |data| and can be finalized with finalize_script.
    /// Note: does not take ownership of |data|.
    pub unsafe fn construct_with_streamed_data(
        &self,
        streamed_data: Ptr<ScriptStreamingData>,
        isolate: Ptr<Isolate>,
        type_: ScriptType,
        options: ScriptCompilerCompileOptions,
        compilation_details: Ptr<CompilationDetails>,
        compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: Ptr<rt::c_void>,
    ) {
        self.m().isolate_for_local_isolate = isolate;
        self.m().flags = UnoptimizedCompileFlags::for_toplevel_compile(
            isolate,
            true,
            construct_language_mode(V8_FLAGS.use_strict.to_value()),
            REPLMode::No,
            type_,
            (options & ScriptCompiler::EAGER_COMPILE) == 0 && V8_FLAGS.lazy_streaming.to_value(),
        );
        self.m().compile_state = UnoptimizedCompileState::new();
        self.m().character_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_ptr(
            ScannerStream::for_external_source_stream_base(streamed_data.source_stream.get(), streamed_data.encoding),
        );
        self.m().stack_size = V8_FLAGS.stack_size.to_value();
        self.m().worker_thread_runtime_call_stats = isolate.counters().worker_thread_runtime_call_stats();
        self.m().timer = isolate.counters().compile_script_on_background();
        self.m().compilation_details = compilation_details;
        self.m().persistent_handles = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        self.m().outer_function_sfi = MaybeHandle::<SharedFunctionInfo>::new();
        self.m().script = Handle_2::<Script>::new();
        self.m().is_compiled_scope = IsCompiledScope::new();
        self.m().finalize_unoptimized_compilation_data = FinalizeUnoptimizedCompilationDataList::new();
        self.m().jobs_to_retry_finalization_on_main_thread = DeferredFinalizationJobDataList::new();
        self.use_counts.construct();
        self.m().total_preparse_skipped = 0;
        self.m().debug_magic_comment_locations = DebugMagicCommentLocations::new();
        self.m().input_shared_info = MaybeHandle::<SharedFunctionInfo>::new();
        self.m().start_position = 0;
        self.m().end_position = 0;
        self.m().function_literal_id = FUNCTION_LITERAL_ID_TOP_LEVEL;
        self.m().compile_hint_callback = compile_hint_callback;
        self.m().compile_hint_callback_data = compile_hint_callback_data;
        if (options & ScriptCompiler::PRODUCE_COMPILE_HINTS) as i32 != 0 {
            self.flags.set_produce_compile_hints(true);
        }
        self.flags.set_compile_hints_magic_enabled(
            V8_FLAGS.compile_hints_magic.to_value()
                || (options & ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT) as i32 != 0,
        );
        self.flags.set_compile_hints_per_function_magic_enabled(
            V8_FLAGS.compile_hints_magic.to_value()
                || (options & ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT) as i32 != 0,
        );
    }
}

/// Check whether embedder allows code generation in this context.
/// (via v8::Isolate::set_modify_code_generation_from_strings_callback)
pub unsafe fn modify_code_generation_from_strings(
    isolate: Ptr<Isolate>,
    context: DirectHandle<NativeContext>,
    source: Ptr<Handle<Object>>,
    is_code_like: bool,
) -> bool {
    // Callback set. Run it, and use the return value as source, or block
    // execution if it's not set.
    let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
    let result: ModifyCodeGenerationFromStringsResult = rt::same_bytes(rt::known(isolate.modify_code_gen_callback())(
        rt::same_bytes(Utils::to_local_native_context(context)),
        rt::same_bytes(Utils::to_local::<Object, _, Value>(*source)),
        is_code_like,
    ));
    if result.codegen_allowed && !result.modified_source.is_empty() {
        // Use the new source (which might be the same as the old source).
        *source.m() = Handle::from_handle(Utils::open_handle_ptr(result.modified_source.to_local_checked().deref()));
    }
    result.codegen_allowed
}

pub unsafe fn compile_script_on_main_thread(
    flags: UnoptimizedCompileFlags,
    source: DirectHandle<String>,
    script_details: Ptr<ScriptDetails>,
    natives: NativesFlag,
    extension: Ptr<Extension>,
    isolate: Ptr<Isolate>,
    maybe_script: MaybeHandle<Script>,
    is_compiled_scope: Ptr<IsCompiledScope>,
    compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: Ptr<rt::c_void>,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    rt::object!(
        main_thread_timer =
            NestedTimedHistogramScope::construct(isolate.counters().compile_script_main_thread(), Ptr::null())
    );
    rt::object!(
        main_thread_script_type_timer = NestedTimedHistogramScope::construct(
            if flags.is_module() {
                isolate.counters().compile_script_main_thread_module()
            } else {
                isolate.counters().compile_script_main_thread_classic()
            },
            Ptr::null()
        )
    );
    rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
    rt::object!(parse_info = ParseInfo::construct(isolate, flags, compile_state.p(), reusable_state));
    parse_info.set_extension(extension);
    parse_info.set_compile_hint_callback_and_data(compile_hint_callback, compile_hint_callback_data);
    let mut script = Handle_2::<Script>::new();
    if !maybe_script.to_handle(script.p()) {
        script = new_script(isolate, parse_info, source, *script_details, natives);
    }
    MaybeDirectHandle::from_maybe_handle(Compiler::compile_toplevel(parse_info, script, isolate, is_compiled_scope))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut SourceStream),
    pub delete: unsafe extern "C" fn(*mut SourceStream),
    pub get_more_data: unsafe extern "C" fn(*mut SourceStream, *mut Ptr<u8>) -> usize,
}

unsafe extern "C" fn source_stream_vtable_destroy(p0: *mut SourceStream) { (*p0).destroy() }

unsafe extern "C" fn source_stream_vtable_delete(p0: *mut SourceStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn source_stream_vtable_get_more_data(p0: *mut SourceStream, p1: *mut Ptr<u8>) -> usize {
    (*p0).get_more_data(Ptr::new(p1))
}

pub static SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<SourceStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SourceStreamVtable {
        destroy: source_stream_vtable_destroy,
        delete: source_stream_vtable_delete,
        get_more_data: source_stream_vtable_get_more_data,
    },
},));

pub unsafe fn get_shared_function_info_for_script_impl(
    isolate: Ptr<Isolate>,
    source: Handle_2<String>,
    script_details: Ptr<ScriptDetails>,
    extension: Ptr<Extension>,
    cached_data: Ptr<AlignedCachedData>,
    deserialize_task: Ptr<BackgroundDeserializeTask>,
    compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: Ptr<rt::c_void>,
    compile_options: ScriptCompilerCompileOptions,
    no_cache_reason: NoCacheReason,
    natives: NativesFlag,
    compilation_details: Ptr<CompilationDetails>,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    let script_type: ScriptType =
        if script_details.origin_options.is_module() { ScriptType::Module } else { ScriptType::Classic };
    rt::object!(
        compile_timer = ScriptCompileTimerScope::construct(isolate, no_cache_reason, script_type, compilation_details)
    );
    if (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0 {
        // Have to have exactly one of cached_data or deserialize_task.
    }
    compilation_details.m().background_time_in_microseconds =
        if !deserialize_task.is_null() { deserialize_task.background_time_in_microseconds() } else { 0 };
    let language_mode = construct_language_mode(V8_FLAGS.use_strict.to_value());
    let compilation_cache = isolate.compilation_cache();
    // For extensions or REPL mode scripts neither do a compilation cache lookup,
    // nor put the compilation result back into the cache.
    let use_compilation_cache = extension.is_null() && matches!(script_details.repl_mode, REPLMode::No);
    let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
    let mut maybe_script = MaybeHandle::<Script>::new();
    let mut is_compiled_scope = IsCompiledScope::new();
    if use_compilation_cache {
        let can_consume_code_cache = (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0
            && !isolate.requires_bytecode_for_code_coverage();
        if can_consume_code_cache {
            compile_timer.set_consuming_code_cache();
        }
        // First check per-isolate compilation cache.
        let lookup_result = compilation_cache.lookup_script(source, script_details, language_mode);
        compilation_details.m().in_memory_cache_result = categorize_lookup_result(lookup_result.p());
        maybe_script = lookup_result.script();
        maybe_result = MaybeDirectHandle::from_maybe_handle(lookup_result.toplevel_sfi());
        is_compiled_scope = lookup_result.is_compiled_scope();
        if !maybe_result.is_null() {
            compile_timer.set_hit_isolate_cache();
        } else if can_consume_code_cache {
            compile_timer.set_consuming_code_cache();
            // Then check cached code provided by embedder.
            rt::object!(
                timer = NestedTimedHistogramScope::construct(isolate.counters().compile_deserialize(), Ptr::null())
            );
            rt::object!(
                script_type_timer = NestedTimedHistogramScope::construct(
                    if matches!(script_type, ScriptType::Module) {
                        isolate.counters().compile_deserialize_module()
                    } else {
                        isolate.counters().compile_deserialize_classic()
                    },
                    Ptr::null()
                )
            );
            if !deserialize_task.is_null() {
                // If there's a cache consume task, finish it.
                maybe_result = deserialize_task.finish(isolate, DirectHandle::from_handle(source), script_details);
                // It is possible at this point that there is a Script object for this
                // script in the compilation cache (held in the variable maybe_script),
                // which does not match maybe_result->script(). This could happen any of
                // three ways:
                // 1. The embedder didn't call MergeWithExistingScript.
                // 2. At the time the embedder called SourceTextAvailable, there was not
                //    yet a Script in the compilation cache, but it arrived sometime
                //    later.
                // 3. At the time the embedder called SourceTextAvailable, there was a
                //    Script available, and the new content has been merged into that
                //    Script. However, since then, the Script was replaced in the
                //    compilation cache, such as by another evaluation of the script
                //    hitting case 2, or DevTools clearing the cache.
                // This is okay; the new Script object will replace the current Script
                // held by the compilation cache. Both Scripts may remain in use
                // indefinitely, causing increased memory usage, but these cases are
                // sufficiently unlikely, and ensuring a correct merge in the third case
                // would be non-trivial.
            } else {
                rt::object!(
                    main_thread_timer = NestedTimedHistogramScope::construct(
                        isolate.counters().compile_deserialize_main_thread(),
                        Ptr::null()
                    )
                );
                rt::object!(
                    main_thread_script_type_timer = NestedTimedHistogramScope::construct(
                        if matches!(script_type, ScriptType::Module) {
                            isolate.counters().compile_deserialize_main_thread_module()
                        } else {
                            isolate.counters().compile_deserialize_main_thread_classic()
                        },
                        Ptr::null()
                    )
                );
                maybe_result = CodeSerializer::deserialize(
                    isolate,
                    cached_data,
                    DirectHandle::from_handle(source),
                    script_details,
                    MaybeDirectHandle::from_maybe_handle(maybe_script),
                );
            }
            let mut consuming_code_cache_succeeded = false;
            let mut result = <DirectHandle<SharedFunctionInfo>>::new();
            if maybe_result.to_handle(result.p()) {
                is_compiled_scope = result.is_compiled_scope_isolate(isolate);
                if is_compiled_scope.is_compiled() {
                    consuming_code_cache_succeeded = true;
                    // Promote to per-isolate compilation cache.
                    compilation_cache.put_script(source, language_mode, result);
                }
            }
            if !consuming_code_cache_succeeded {
                // Deserializer failed. Fall through to compile.
                compile_timer.set_consuming_code_cache_failed();
            }
        }
    }
    if maybe_result.is_null() {
        // No cache entry found compile the script.
        if V8_FLAGS.stress_background_compile.to_value()
            && can_background_compile(script_details, extension, compile_options, natives)
        {
            // If the --stress-background-compile flag is set, do the actual
            // compilation on a background thread, and wait for its result.
            maybe_result = compile_script_on_both_background_and_main_thread(
                source,
                script_details,
                isolate,
                is_compiled_scope.p(),
            );
        } else {
            let flags = UnoptimizedCompileFlags::for_toplevel_compile(
                isolate,
                matches!(natives, NativesFlag::NOT_NATIVES_CODE),
                language_mode,
                script_details.repl_mode,
                script_type,
                V8_FLAGS.lazy.to_value(),
            );
            flags.set_is_eager((compile_options & ScriptCompiler::EAGER_COMPILE) as i32 != 0);
            flags.set_compile_hints_magic_enabled(
                V8_FLAGS.compile_hints_magic.to_value()
                    || (compile_options & ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT) as i32 != 0,
            );
            flags.set_compile_hints_per_function_magic_enabled(
                V8_FLAGS.compile_hints_magic.to_value()
                    || (compile_options & ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT) as i32 != 0,
            );
            let mut script = <DirectHandle<Script>>::new();
            if maybe_script.to_handle_direct_handle(script.p()) {
                flags.set_script_id(script.id());
            }
            maybe_result = compile_script_on_main_thread(
                flags,
                DirectHandle::from_handle(source),
                script_details,
                natives,
                extension,
                isolate,
                maybe_script,
                is_compiled_scope.p(),
                compile_hint_callback,
                compile_hint_callback_data,
            );
        }
        // Add the result to the isolate cache.
        let mut result = <DirectHandle<SharedFunctionInfo>>::new();
        if use_compilation_cache && maybe_result.to_handle(result.p()) {
            compilation_cache.put_script(source, language_mode, result);
        } else if maybe_result.is_null() && !matches!(natives, NativesFlag::EXTENSION_CODE) {
            isolate.report_pending_messages(true);
        }
    }
    let mut result = <DirectHandle<SharedFunctionInfo>>::new();
    if (compile_options & ScriptCompiler::PRODUCE_COMPILE_HINTS) as i32 != 0 && maybe_result.to_handle(result.p()) {
        cast::<Script, HeapObject, _, Tagged<Script>>(result.script()).set_produce_compile_hints(true);
    }
    maybe_result
}

impl Compiler {
    pub unsafe fn get_shared_function_info_for_script_with_compile_hints(
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: Ptr<ScriptDetails>,
        compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: Ptr<rt::c_void>,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: Ptr<CompilationDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            compile_hint_callback,
            compile_hint_callback_data,
            compile_options,
            no_cache_reason,
            natives,
            compilation_details,
        )
    }
}

impl Compiler {
    /// Give the compiler a chance to perform low-latency initialization tasks of
    /// the given {function} on its instantiation. Note that only the runtime will
    /// offer this chance, optimized closure instantiation will not call this.
    pub unsafe fn post_instantiation(
        isolate: Ptr<Isolate>,
        function: DirectHandle<JSFunction>,
        is_compiled_scope: Ptr<IsCompiledScope>,
    ) {
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(function.shared(), isolate);
        // If code is compiled to bytecode, then allocate a
        // feedback and check for optimized code.
        if is_compiled_scope.is_compiled() && shared.has_bytecode_array() {
            // Don't reset budget if there is a closure feedback cell array already. We
            // are just creating a new closure that shares the same feedback cell.
            JSFunction::initialize_feedback_cell(isolate, function, is_compiled_scope, false);
        }
        if shared.is_toplevel() || shared.is_wrapped() {
            // If it's a top-level script, report compilation to the debugger.
            let script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()),
                isolate,
            );
            isolate.debug().on_after_compile(script);
            let mut trace_event_unique_category_group_enabled =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC4801.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled =
                    Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>()).get_category_group_enabled)(
                        object.raw(),
                        c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                    ));
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC4801.p().raw(),
                    trace_event_unique_category_group_enabled.raw() as usize as isize,
                );
            }
            let source_rundown_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8)
                as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0;
            if source_rundown_enabled {
                script.trace_script_rundown();
            }
            let mut trace_event_unique_category_group_enabled_2 =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC4806.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled_2.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled_2 =
                    Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>()).get_category_group_enabled)(
                        object.raw(),
                        c"disabled-by-default-devtools.v8-source-rundown-sources".as_ptr(),
                    ));
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC4806.p().raw(),
                    trace_event_unique_category_group_enabled_2.raw() as usize as isize,
                );
            }
            let source_rundown_sources_enabled =
                (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0;
            if source_rundown_sources_enabled {
                script.trace_script_rundown_sources();
            }
        }
    }
}
