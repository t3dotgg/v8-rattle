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
    pub isolate_for_local_isolate: *mut Isolate,
    pub flags: UnoptimizedCompileFlags,
    pub compile_state: UnoptimizedCompileState,
    pub character_stream: unique_ptr<Utf16CharacterStream, default_delete<Utf16CharacterStream>>,
    pub stack_size: i32,
    pub worker_thread_runtime_call_stats: *mut WorkerThreadRuntimeCallStats,
    pub timer: *mut TimedHistogram,
    pub compilation_details: *mut CompilationDetails,
    /// Data needed for merging onto the main thread after background finalization.
    pub persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub outer_function_sfi: MaybeHandle<SharedFunctionInfo>,
    pub script: Handle<Script>,
    pub is_compiled_scope: shared_function_info::IsCompiledScope,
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
    pub compile_hint_callback_data: *mut rt::c_void,
}

impl BackgroundCompileTask {
    /// Creates a new task that when run will parse and compile the streamed
    /// script associated with |data| and can be finalized with finalize_script.
    /// Note: does not take ownership of |data|.
    pub unsafe fn construct_with_streamed_data(
        this: *mut Self,
        streamed_data: *mut ScriptStreamingData,
        isolate: *mut Isolate,
        type_: ScriptType,
        options: ScriptCompilerCompileOptions,
        compilation_details: *mut CompilationDetails,
        compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: *mut rt::c_void,
    ) {
        (*this).isolate_for_local_isolate = isolate;
        (*this).flags = UnoptimizedCompileFlags::for_toplevel_compile(
            isolate,
            true,
            construct_language_mode(V8_FLAGS.use_strict.to_bool()),
            REPLMode::No,
            type_,
            (options & ScriptCompiler::EAGER_COMPILE) == 0 && V8_FLAGS.lazy_streaming.to_bool(),
        );
        (*this).compile_state = UnoptimizedCompileState::new();
        (*this).character_stream = unique_ptr::<Utf16CharacterStream, default_delete<Utf16CharacterStream>>::with_p(
            ScannerStream::for_external_source_stream_base(
                (*streamed_data).source_stream.get(),
                (*streamed_data).encoding,
            ),
        );
        (*this).stack_size = V8_FLAGS.stack_size.to_i32();
        (*this).worker_thread_runtime_call_stats =
            Counters::worker_thread_runtime_call_stats(Isolate::counters(isolate));
        (*this).timer = Counters::compile_script_on_background(Isolate::counters(isolate));
        (*this).compilation_details = compilation_details;
        (*this).persistent_handles = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new();
        (*this).outer_function_sfi = MaybeHandle::<SharedFunctionInfo>::new();
        (*this).script = Handle::<Script>::new();
        (*this).is_compiled_scope = shared_function_info::IsCompiledScope::new();
        (*this).finalize_unoptimized_compilation_data = FinalizeUnoptimizedCompilationDataList::new();
        (*this).jobs_to_retry_finalization_on_main_thread = DeferredFinalizationJobDataList::new();
        <SmallVector<UseCounterFeature, 8>>::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).use_counts);
        (*this).total_preparse_skipped = 0;
        (*this).debug_magic_comment_locations = DebugMagicCommentLocations::new();
        (*this).input_shared_info = MaybeHandle::<SharedFunctionInfo>::new();
        (*this).start_position = 0;
        (*this).end_position = 0;
        (*this).function_literal_id = FUNCTION_LITERAL_ID_TOP_LEVEL;
        (*this).compile_hint_callback = compile_hint_callback;
        (*this).compile_hint_callback_data = compile_hint_callback_data;
        if (options & ScriptCompiler::PRODUCE_COMPILE_HINTS) as i32 != 0 {
            UnoptimizedCompileFlags::set_produce_compile_hints(&raw mut (*this).flags, true);
        }
        UnoptimizedCompileFlags::set_compile_hints_magic_enabled(
            &raw mut (*this).flags,
            V8_FLAGS.compile_hints_magic.to_bool()
                || (options & ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT) as i32 != 0,
        );
        UnoptimizedCompileFlags::set_compile_hints_per_function_magic_enabled(
            &raw mut (*this).flags,
            V8_FLAGS.compile_hints_magic.to_bool()
                || (options & ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT) as i32 != 0,
        );
    }
}

pub unsafe fn compile_script_on_main_thread(
    flags: UnoptimizedCompileFlags,
    source: DirectHandle<String>,
    script_details: *const ScriptDetails,
    natives: NativesFlag,
    extension: *mut Extension,
    isolate: *mut Isolate,
    maybe_script: MaybeHandle<Script>,
    is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    rt::object!(
        main_thread_timer = NestedTimedHistogramScope::construct(
            Counters::compile_script_main_thread(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>()
        )
    );
    rt::object!(
        main_thread_script_type_timer = NestedTimedHistogramScope::construct(
            if flags.is_module() {
                Counters::compile_script_main_thread_module(Isolate::counters(isolate))
            } else {
                Counters::compile_script_main_thread_classic(Isolate::counters(isolate))
            },
            std::ptr::null_mut::<Isolate>()
        )
    );
    rt::scoped!(UnoptimizedCompileState, compile_state = UnoptimizedCompileState::new());
    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
    rt::object!(parse_info = ParseInfo::construct(isolate, flags, &raw mut compile_state, reusable_state));
    ParseInfo::set_extension(parse_info, extension);
    ParseInfo::set_compile_hint_callback_and_data(parse_info, compile_hint_callback, compile_hint_callback_data);
    let mut script = Handle::<Script>::new();
    if !maybe_script.to_handle(&raw mut script) {
        script = new_script(isolate, parse_info, source, *script_details, natives);
    }
    MaybeDirectHandle::from_maybe_handle(Compiler::compile_toplevel(parse_info, script, isolate, is_compiled_scope))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut SourceStream),
    pub delete: unsafe extern "C" fn(*mut SourceStream),
    pub get_more_data: unsafe extern "C" fn(*mut SourceStream, *mut *const u8) -> usize,
}

unsafe extern "C" fn source_stream_vtable_destroy(p0: *mut SourceStream) { SourceStream::destroy(p0) }

unsafe extern "C" fn source_stream_vtable_delete(p0: *mut SourceStream) {
    SourceStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn source_stream_vtable_get_more_data(p0: *mut SourceStream, p1: *mut *const u8) -> usize {
    SourceStream::get_more_data(p0, p1)
}

pub static SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<SourceStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourceStreamVtable {
        destroy: source_stream_vtable_destroy,
        delete: source_stream_vtable_delete,
        get_more_data: source_stream_vtable_get_more_data,
    },
},));

pub unsafe fn get_shared_function_info_for_script_impl(
    isolate: *mut Isolate,
    source: Handle<String>,
    script_details: *const ScriptDetails,
    extension: *mut Extension,
    cached_data: *mut AlignedCachedData,
    deserialize_task: *mut BackgroundDeserializeTask,
    compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
    compile_hint_callback_data: *mut rt::c_void,
    compile_options: ScriptCompilerCompileOptions,
    no_cache_reason: NoCacheReason,
    natives: NativesFlag,
    compilation_details: *mut CompilationDetails,
) -> MaybeDirectHandle<SharedFunctionInfo> {
    let script_type: ScriptType =
        if (*script_details).origin_options.is_module() { ScriptType::Module } else { ScriptType::Classic };
    rt::object!(
        compile_timer = ScriptCompileTimerScope::construct(isolate, no_cache_reason, script_type, compilation_details)
    );
    if (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0 {
        // Have to have exactly one of cached_data or deserialize_task.
    }
    (*compilation_details).background_time_in_microseconds = if !deserialize_task.is_null() {
        BackgroundDeserializeTask::background_time_in_microseconds(deserialize_task)
    } else {
        0
    };
    let language_mode = construct_language_mode(V8_FLAGS.use_strict.to_bool());
    let compilation_cache = Isolate::compilation_cache(isolate);
    // For extensions or REPL mode scripts neither do a compilation cache lookup,
    // nor put the compilation result back into the cache.
    let use_compilation_cache = extension.is_null() && matches!((*script_details).repl_mode, REPLMode::No);
    let mut maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::new();
    let mut maybe_script = MaybeHandle::<Script>::new();
    let mut is_compiled_scope = shared_function_info::IsCompiledScope::new();
    if use_compilation_cache {
        let can_consume_code_cache = (compile_options & ScriptCompiler::CONSUME_CODE_CACHE) as i32 != 0
            && !Isolate::requires_bytecode_for_code_coverage(isolate);
        if can_consume_code_cache {
            ScriptCompileTimerScope::set_consuming_code_cache(compile_timer);
        }
        // First check per-isolate compilation cache.
        let lookup_result = CompilationCache::lookup_script(compilation_cache, source, script_details, language_mode);
        (*compilation_details).in_memory_cache_result = categorize_lookup_result(&raw const lookup_result);
        maybe_script = CompilationCacheScriptLookupResult::script(&raw const lookup_result);
        maybe_result = MaybeDirectHandle::<SharedFunctionInfo>::from_maybe_handle(
            CompilationCacheScriptLookupResult::toplevel_sfi(&raw const lookup_result),
        );
        is_compiled_scope = CompilationCacheScriptLookupResult::is_compiled_scope(&raw const lookup_result);
        if !maybe_result.is_null() {
            ScriptCompileTimerScope::set_hit_isolate_cache(compile_timer);
        } else if can_consume_code_cache {
            ScriptCompileTimerScope::set_consuming_code_cache(compile_timer);
            // Then check cached code provided by embedder.
            rt::object!(
                timer = NestedTimedHistogramScope::construct(
                    Counters::compile_deserialize(Isolate::counters(isolate)),
                    std::ptr::null_mut::<Isolate>()
                )
            );
            rt::object!(
                script_type_timer = NestedTimedHistogramScope::construct(
                    if matches!(script_type, ScriptType::Module) {
                        Counters::compile_deserialize_module(Isolate::counters(isolate))
                    } else {
                        Counters::compile_deserialize_classic(Isolate::counters(isolate))
                    },
                    std::ptr::null_mut::<Isolate>()
                )
            );
            if !deserialize_task.is_null() {
                // If there's a cache consume task, finish it.
                maybe_result = BackgroundDeserializeTask::finish(
                    deserialize_task,
                    isolate,
                    DirectHandle::<String>::from_handle(source),
                    script_details,
                );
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
                        Counters::compile_deserialize_main_thread(Isolate::counters(isolate)),
                        std::ptr::null_mut::<Isolate>()
                    )
                );
                rt::object!(
                    main_thread_script_type_timer = NestedTimedHistogramScope::construct(
                        if matches!(script_type, ScriptType::Module) {
                            Counters::compile_deserialize_main_thread_module(Isolate::counters(isolate))
                        } else {
                            Counters::compile_deserialize_main_thread_classic(Isolate::counters(isolate))
                        },
                        std::ptr::null_mut::<Isolate>()
                    )
                );
                maybe_result = CodeSerializer::deserialize(
                    isolate,
                    cached_data,
                    DirectHandle::<String>::from_handle(source),
                    script_details,
                    MaybeDirectHandle::<Script>::from_maybe_handle(maybe_script),
                );
            }
            let mut consuming_code_cache_succeeded = false;
            let mut result = DirectHandle::<SharedFunctionInfo>::new();
            if maybe_result.to_handle(&raw mut result) {
                is_compiled_scope =
                    SharedFunctionInfo::is_compiled_scope_isolate(result.arrow().arrow().arrow(), isolate);
                if is_compiled_scope.is_compiled() {
                    consuming_code_cache_succeeded = true;
                    // Promote to per-isolate compilation cache.
                    CompilationCache::put_script(compilation_cache, source, language_mode, result);
                }
            }
            if !consuming_code_cache_succeeded {
                // Deserializer failed. Fall through to compile.
                ScriptCompileTimerScope::set_consuming_code_cache_failed(compile_timer);
            }
        }
    }
    if maybe_result.is_null() {
        // No cache entry found compile the script.
        if V8_FLAGS.stress_background_compile.to_bool()
            && can_background_compile(script_details, extension, compile_options, natives)
        {
            // If the --stress-background-compile flag is set, do the actual
            // compilation on a background thread, and wait for its result.
            maybe_result = compile_script_on_both_background_and_main_thread(
                source,
                script_details,
                isolate,
                &raw mut is_compiled_scope,
            );
        } else {
            let mut flags = UnoptimizedCompileFlags::for_toplevel_compile(
                isolate,
                matches!(natives, NativesFlag::NOT_NATIVES_CODE),
                language_mode,
                (*script_details).repl_mode,
                script_type,
                V8_FLAGS.lazy.to_bool(),
            );
            UnoptimizedCompileFlags::set_is_eager(
                &raw mut flags,
                (compile_options & ScriptCompiler::EAGER_COMPILE) as i32 != 0,
            );
            UnoptimizedCompileFlags::set_compile_hints_magic_enabled(
                &raw mut flags,
                V8_FLAGS.compile_hints_magic.to_bool()
                    || (compile_options & ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT) as i32 != 0,
            );
            UnoptimizedCompileFlags::set_compile_hints_per_function_magic_enabled(
                &raw mut flags,
                V8_FLAGS.compile_hints_magic.to_bool()
                    || (compile_options & ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT) as i32 != 0,
            );
            let mut script = DirectHandle::<Script>::new();
            if maybe_script.to_handle_direct_handle(&raw mut script) {
                UnoptimizedCompileFlags::set_script_id(&raw mut flags, Script::id(script.arrow().arrow().arrow()));
            }
            maybe_result = compile_script_on_main_thread(
                flags,
                DirectHandle::<String>::from_handle(source),
                script_details,
                natives,
                extension,
                isolate,
                maybe_script,
                &raw mut is_compiled_scope,
                compile_hint_callback,
                compile_hint_callback_data,
            );
        }
        // Add the result to the isolate cache.
        let mut result = DirectHandle::<SharedFunctionInfo>::new();
        if use_compilation_cache && maybe_result.to_handle(&raw mut result) {
            CompilationCache::put_script(compilation_cache, source, language_mode, result);
        } else if maybe_result.is_null() && !matches!(natives, NativesFlag::EXTENSION_CODE) {
            Isolate::report_pending_messages(isolate, true);
        }
    }
    let mut result = DirectHandle::<SharedFunctionInfo>::new();
    if (compile_options & ScriptCompiler::PRODUCE_COMPILE_HINTS) as i32 != 0 && maybe_result.to_handle(&raw mut result)
    {
        Script::set_produce_compile_hints(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                result.arrow().arrow().arrow(),
            ))
            .arrow(),
            true,
        );
    }
    maybe_result
}

impl Compiler {
    pub unsafe fn get_shared_function_info_for_script_with_compile_hints(
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: *const ScriptDetails,
        compile_hint_callback: Option<unsafe extern "C" fn(i32, *mut rt::c_void) -> bool>,
        compile_hint_callback_data: *mut rt::c_void,
        compile_options: ScriptCompilerCompileOptions,
        no_cache_reason: NoCacheReason,
        natives: NativesFlag,
        compilation_details: *mut CompilationDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        get_shared_function_info_for_script_impl(
            isolate,
            source,
            script_details,
            std::ptr::null_mut::<Extension>(),
            std::ptr::null_mut::<AlignedCachedData>(),
            std::ptr::null_mut::<BackgroundDeserializeTask>(),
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
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
        is_compiled_scope: *mut shared_function_info::IsCompiledScope,
    ) {
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(function.arrow().arrow().arrow()),
            isolate,
        );
        // If code is compiled to bytecode, then allocate a
        // feedback and check for optimized code.
        if (*is_compiled_scope).is_compiled() && SharedFunctionInfo::has_bytecode_array(shared.arrow().arrow().arrow())
        {
            // Don't reset budget if there is a closure feedback cell array already. We
            // are just creating a new closure that shares the same feedback cell.
            JSFunction::initialize_feedback_cell(isolate, function, is_compiled_scope, false);
        }
        if SharedFunctionInfo::is_toplevel(shared.arrow().arrow().arrow())
            || SharedFunctionInfo::is_wrapped(shared.arrow().arrow().arrow())
        {
            // If it's a top-level script, report compilation to the debugger.
            let script = DirectHandle::<Script>::with_object(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared.arrow().arrow().arrow(),
                )),
                isolate,
            );
            Debug::on_after_compile(Isolate::debug(isolate), script);
            let mut trace_event_unique_category_group_enabled =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC4797.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object,
                    c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC4797.p(),
                    trace_event_unique_category_group_enabled as usize as isize,
                );
            }
            let source_rundown_enabled = (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8)
                as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0;
            if source_rundown_enabled {
                Script::trace_script_rundown(script.arrow().arrow().arrow());
            }
            let mut trace_event_unique_category_group_enabled_2 =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC4802.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled_2.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled_2 = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object,
                    c"disabled-by-default-devtools.v8-source-rundown-sources".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC4802.p(),
                    trace_event_unique_category_group_enabled_2 as usize as isize,
                );
            }
            let source_rundown_sources_enabled =
                (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0;
            if source_rundown_sources_enabled {
                Script::trace_script_rundown_sources(script.arrow().arrow().arrow());
            }
        }
    }
}

impl ScriptStreamingData {
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<BackgroundCompileTask, default_delete<BackgroundCompileTask>>::destroy_2::<()>(
            &raw mut (*this).task,
        );
        unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::destroy_external_source_stream_base(&raw mut (*this).source_stream);
    }
}
