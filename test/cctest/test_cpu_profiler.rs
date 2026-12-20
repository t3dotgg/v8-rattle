// Copyright 2010 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// Tests of the CPU profiler and utilities.
//
// From test/cctest/test-cpu-profiler.cc

use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::{v8_isolate, v8_local_handle, v8_primitive, v8_profiler};
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceConfig, TraceObject, TraceWriter, TracingController};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_embedder_state_scope::{EmbedderStateScope, EmbedderStateTag};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilderWithFunctionObjectI32Void, FastApiCallbackOptions, Int64Representation,
};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{DataV2, FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_isolate::{CreateParams, IsolateScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_locker::{Locker, Unlocker};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_platform::{ConvertableToTraceFormatVtable, Platform, PlatformVtable};
use crate::include::v8_primitive::{Boolean, ExternalOneByteStringResource, Integer, Number};
use crate::include::v8_profiler::{
    CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNodeSourceType, CpuProfileSerializationFormat, CpuProfileSource,
    CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode, CpuProfilingOptions,
    CpuProfilingStatus, LineTick, OutputStream,
};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseI32, AtomicBaseTrue, AtomicI32, MEMORY_ORDER_RELAXED};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrCpuProfiler, UniquePtrDiscardedSamplesDelegate, UniquePtrProfilerEventsProcessor, allocator,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseScriptOrigin, optional, optional_2};
use crate::lib::span::span;
use crate::lib::string::{
    CharTraitsI8, add_move_move, add_move_str, add_str, add_str_move, basic_string, eq_str, strstr_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::UnorderedSetIsize;
use crate::lib::vector::{
    VectorCpuProfileDeoptFrame, VectorCpuProfileDeoptInfo, VectorCpuProfileNode, VectorProfileNodePtrAllocator_2,
};
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{
    check, check_2, check_eq, check_eq_2, check_eq_3, check_ge, check_ge_3, check_gt, check_gt_2, check_gt_3, check_le,
    check_le_2, check_ne_4, check_not_null, check_null, cmp_eq_impl_13, cmp_eq_impl_2, cmp_eq_impl_3, cmp_eq_impl_i32,
    cmp_eq_impl_i32_usize, cmp_eq_impl_ptr_ptr, cmp_eq_impl_ptr_ptr_4, cmp_eq_impl_usize, cmp_eq_impl_void,
    cmp_lt_impl, cmp_ne_impl_4, cmp_ne_impl_usize, fatal, v8_fatal,
};
use crate::src::base::macros::arraysize_2;
use crate::src::base::memory::{memory, write_unaligned_value};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strings::sn_print_f;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::{AllocationType, PC_ON_STACK_SIZE};
use crate::src::copies::base::logging::{
    cmp_le_impl_usize_2, cmp_lt_impl_lhs_isize, cmp_lt_impl_lhs_usize, cmp_ne_impl_i32,
};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason_to_string};
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::frame_constants::{CommonFrameConstants, ExitFrameConstants, TypedFrameConstants};
use crate::src::execution::frames::{StackFrame, StackFrameIteratorBase, StackFrameIteratorForProfilerForTesting};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::x64::frame_constants_x64::EntryFrameConstants;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::init::v8::V8;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::{CodeTag, LogEventListener, Logger};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::objects;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, checked_cast_tagged};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{is_bytecode_array_heap_object, is_js_function};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::objects::CastTraitsTrustedByteArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::profiler::cpu_profiler;
use crate::src::profiler::cpu_profiler::{ProfilerCodeObserver, ProfilerEventsProcessor, SamplingEventsProcessor};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryStorage, CpuProfile, CpuProfilesCollection, IDLE_ENTRY_NAME, InstructionStreamMap,
    LineAndColumn, PROGRAM_ENTRY_NAME, ProfileNode, ProfileTree, SourcePositionTable, UNRESOLVED_FUNCTION_NAME,
};
use crate::src::profiler::profiler_listener::{CodeEventObserver, ProfilerListener};
use crate::src::profiler::symbolizer::Symbolizer;
use crate::src::profiler::tick_sample::TickSample;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::print_f;
use crate::test_::cctest::cctest::{
    ApiCheckerResult, CC_TEST_ISOLATE, CcTest, CcTestExtensionId, LocalContext, V8_WRAPPER_OBJECT_INDEX,
    compile_run_checked, compile_run_str, compile_with_origin_str_str, get_internal_field, is_valid_unwrap_object,
    v8_compile_str, v8_str,
};
use crate::test_::cctest::copies::src::base::logging::{
    cmp_eq_impl_cpu_profile_node, cmp_eq_impl_cpu_profile_source, cmp_eq_impl_cpu_profiling_status,
    cmp_eq_impl_embedder_state_tag, cmp_eq_impl_source_type, cmp_eq_impl_time_delta, cmp_le_impl,
};
use crate::test_::cctest::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, abandon_currently_free_memory, force_evacuation_candidate,
    invoke_major_gc,
};
use crate::test_::cctest::jsonstream_helper::{OneByteResource, TestJSONStream};
use crate::test_::cctest::profiler_extension::{LAST_PROFILE, ProfilerExtension};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_ge_impl;
use crate::third_party::libc__::src::src::string::to_string;

pub const FAST_API_RECEIVER_TAG: u16 = 1;

// Helper methods

pub unsafe fn collect_sample(info: *const FunctionCallbackInfo<Value>) {
    CpuProfiler::collect_sample(
        FunctionCallbackInfo::<Value>::get_isolate(info),
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
    );
}

pub unsafe fn install_collect_sample_function(env: Local<Context>) {
    let func_template = FunctionTemplate::make(
        CcTest::isolate(),
        Some(collect_sample),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        env,
    ));
    Function::set_name(Local::<Function>::arrow(&raw const func), v8_str(c"CollectSample".as_ptr()));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
        env,
        Local::<Value>::from_local(v8_str(c"CollectSample".as_ptr())),
        Local::<Value>::from_local_function(func),
    ));
}

pub unsafe fn get_function(env: Local<Context>, name: *const i8) -> Local<Function> {
    Local::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
        env,
        Local::<Value>::from_local(v8_str(name)),
    )))
}

pub unsafe fn offset(src: *const i8, substring: *const i8) -> usize {
    let it = strstr_str(src, substring);
    check_2!(it, c"it");
    rt::ptr_diff(it, src) as usize
}

pub unsafe fn dist(a: usize, b: usize) -> i32 { (a as i32).wrapping_sub(b as i32).wrapping_abs() }

pub unsafe fn reason(reason: DeoptimizeReason) -> *const i8 { deoptimize_reason_to_string(reason) }

pub unsafe fn test_start_stop() {
    let isolate = CcTest::i_isolate();
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    rt::object!(code_observer = ProfilerCodeObserver::construct(isolate, storage));
    rt::local!(symbolizer = Symbolizer::construct(ProfilerCodeObserver::instruction_stream_map(code_observer)));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    rt::scoped!(
        UniquePtrProfilerEventsProcessor,
        processor = UniquePtrProfilerEventsProcessor::with_p(p as *mut ProfilerEventsProcessor)
    );
    check!(Thread::start(processor.arrow() as *mut Thread), c"processor->Start()");
    ProfilerEventsProcessor::stop_synchronously(processor.arrow());
}

pub static REGISTER_TEST_START_STOP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_start_stop() {
    CcTest::construct(
        REGISTER_TEST_START_STOP.p(),
        Some(test_start_stop),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"StartStop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_START_STOP.p());
}

pub unsafe fn enqueue_tick_sample_event(
    proc: *mut ProfilerEventsProcessor,
    frame1: usize,
    frame2: usize,
    frame3: usize,
) {
    rt::local!(sample = TickSample::construct());
    (*sample).pc = frame1 as *mut rt::c_void;
    (*sample).tos = frame1 as *mut rt::c_void;
    (*sample).frames_count = 0;
    if frame2 != NULL_ADDRESS {
        (*sample).stack[0] = frame2 as *mut rt::c_void;
        (*sample).frames_count = 1;
    }
    if frame3 != NULL_ADDRESS {
        (*sample).stack[1] = frame3 as *mut rt::c_void;
        (*sample).frames_count = 2;
    }
    (*sample).timestamp = TimeTicks::now();
    ProfilerEventsProcessor::add_sample(proc, *sample);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSetup {
    pub old_flag_prof_browser_mode: bool,
}

impl TestSetup {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { old_flag_prof_browser_mode: (*V8_FLAGS.p()).prof_browser_mode.to_bool() };
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof_browser_mode, false);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).prof_browser_mode, (*this).old_flag_prof_browser_mode);
    }
}

impl rt::Destroy for TestSetup {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSetup) { TestSetup::destroy(this) }
}

pub unsafe fn create_code(isolate: *mut Isolate, env: *mut LocalContext) -> Tagged<AbstractCode> {
    rt::local!(script, array<i8, 256>);
    rt::local!(name, array<i8, 32>);
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 32>, 32>(name),
        c"function_%d".as_ptr(),
        rt::va!({
            *CREATE_CODE_COUNTER.p() = (*CREATE_CODE_COUNTER.p()).wrapping_add(1);
            *CREATE_CODE_COUNTER.p()
        }),
    );
    let name_start = array::<i8, 32>::data(name) as *const i8;
    sn_print_f(<span<i8>>::from_array::<array<i8, 256>, 256>(script), c"function %s() {\nvar counter = 0;\nfor (var i = 0; i < %d; ++i) counter += i;\nreturn '%s_' + counter;\n}\n%s();\n".as_ptr(), rt::va!(name_start, *CREATE_CODE_COUNTER.p(), name_start, name_start));
    compile_run_str(array::<i8, 256>::data(script));
    let fun = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&get_function(
            LocalContext::local(env),
            name_start,
        ))),
    );
    JSFunction::abstract_code(fun.arrow().arrow().arrow(), isolate)
}

pub static CREATE_CODE_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn test_code_events() {
    CcTest::initialize_vm();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let factory = Isolate::factory(isolate);
    let _test_setup = rt::scoped(TestSetup::new());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let aaa_code = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    let comment_code = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    let comment2_code = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    let moved_code = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    rt::object!(code_observer = ProfilerCodeObserver::construct(isolate, storage));
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p as *mut ProfilerEventsProcessor;
    check!(Thread::start(processor as *mut Thread), c"processor->Start()");
    rt::object!(
        profiler_listener = ProfilerListener::construct(
            isolate,
            if processor.is_null() {
                std::ptr::null_mut::<CodeEventObserver>()
            } else {
                &raw mut (*processor).base_code_event_observer
            },
            ProfilerCodeObserver::code_entries(code_observer),
            ProfilerCodeObserver::weak_code_registry(code_observer),
            CpuProfilingNamingMode::DebugNaming
        )
    );
    check!(
        Logger::add_listener(Isolate::logger(isolate), profiler_listener as *mut LogEventListener),
        c"isolate->logger()->AddListener(&profiler_listener)"
    );
    // Enqueue code creation events.
    let aaa_str: *const i8 = c"aaa".as_ptr();
    let aaa_name = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        factory as *mut FactoryBase<Factory>,
        aaa_str,
        AllocationType::Young,
    ));
    ProfilerListener::code_create_event_name(
        profiler_listener,
        CodeTag::Function,
        aaa_code,
        DirectHandle::<Name>::from_direct_handle(aaa_name),
    );
    ProfilerListener::code_create_event(profiler_listener, CodeTag::Builtin, comment_code, c"comment".as_ptr());
    ProfilerListener::code_create_event(profiler_listener, CodeTag::Builtin, comment2_code, c"comment2".as_ptr());
    if is_bytecode_array_heap_object(comment2_code.deref().base) {
        ProfilerListener::bytecode_move_event(
            profiler_listener,
            AbstractCode::get_bytecode_array(comment2_code.arrow().arrow().arrow()),
            AbstractCode::get_bytecode_array(moved_code.arrow().arrow().arrow()),
        );
    } else {
        ProfilerListener::code_move_event(
            profiler_listener,
            Code::instruction_stream(AbstractCode::get_code(comment2_code.arrow().arrow().arrow()).arrow()),
            Code::instruction_stream(AbstractCode::get_code(moved_code.arrow().arrow().arrow()).arrow()),
        );
    }
    // Enqueue a tick event to enable code events processing.
    enqueue_tick_sample_event(
        processor,
        AbstractCode::instruction_start(aaa_code.arrow().arrow().arrow()),
        NULL_ADDRESS,
        NULL_ADDRESS,
    );
    check!(
        Logger::remove_listener(Isolate::logger(isolate), profiler_listener as *mut LogEventListener),
        c"isolate->logger()->RemoveListener(&profiler_listener)"
    );
    ProfilerEventsProcessor::stop_synchronously(processor);
    // Check the state of the symbolizer.
    let aaa = InstructionStreamMap::find_entry(
        Symbolizer::instruction_stream_map(symbolizer),
        AbstractCode::instruction_start(aaa_code.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(aaa, c"aaa");
    check_eq!(0, strcmp(aaa_str, CodeEntry::name(aaa)), c"0 == strcmp(aaa_str, aaa->name())");
    let comment = InstructionStreamMap::find_entry(
        Symbolizer::instruction_stream_map(symbolizer),
        AbstractCode::instruction_start(comment_code.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(comment, c"comment");
    check_eq!(0, strcmp(c"comment".as_ptr(), CodeEntry::name(comment)), c"0 == strcmp(\"comment\", comment->name())");
    check!(
        InstructionStreamMap::find_entry(
            Symbolizer::instruction_stream_map(symbolizer),
            AbstractCode::instruction_start(comment2_code.arrow().arrow().arrow()),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        c"!symbolizer->instruction_stream_map()->FindEntry( comment2_code->InstructionStart())"
    );
    let comment2 = InstructionStreamMap::find_entry(
        Symbolizer::instruction_stream_map(symbolizer),
        AbstractCode::instruction_start(moved_code.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(comment2, c"comment2");
    check_eq!(
        0,
        strcmp(c"comment2".as_ptr(), CodeEntry::name(comment2)),
        c"0 == strcmp(\"comment2\", comment2->name())"
    );
}

pub static REGISTER_TEST_CODE_EVENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_events() {
    CcTest::construct(
        REGISTER_TEST_CODE_EVENTS.p(),
        Some(test_code_events),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CodeEvents".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_EVENTS.p());
}

pub unsafe fn test_tick_events() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let frame1_code = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    let frame2_code = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    let frame3_code = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::construct(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p as *mut ProfilerEventsProcessor;
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging,
            profiles,
            symbolizer,
            processor,
            code_observer
        )
    );
    let id: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilingOptions::construct(
            t.p(),
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::<Context>::new(),
            CpuProfileSource::Unspecified,
        );
        CpuProfilesCollection::start_profiling(
            profiles,
            std::ptr::null::<i8>(),
            t.live(),
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    check!(Thread::start(processor as *mut Thread), c"processor->Start()");
    rt::object!(
        profiler_listener = ProfilerListener::construct(
            isolate,
            if processor.is_null() {
                std::ptr::null_mut::<CodeEventObserver>()
            } else {
                &raw mut (*processor).base_code_event_observer
            },
            ProfilerCodeObserver::code_entries(code_observer),
            ProfilerCodeObserver::weak_code_registry(code_observer),
            CpuProfilingNamingMode::DebugNaming
        )
    );
    check!(
        Logger::add_listener(Isolate::logger(isolate), profiler_listener as *mut LogEventListener),
        c"isolate->logger()->AddListener(&profiler_listener)"
    );
    ProfilerListener::code_create_event(profiler_listener, CodeTag::Builtin, frame1_code, c"bbb".as_ptr());
    ProfilerListener::code_create_event(profiler_listener, CodeTag::Stub, frame2_code, c"ccc".as_ptr());
    ProfilerListener::code_create_event(profiler_listener, CodeTag::Builtin, frame3_code, c"ddd".as_ptr());
    enqueue_tick_sample_event(
        processor,
        AbstractCode::instruction_start(frame1_code.arrow().arrow().arrow()),
        NULL_ADDRESS,
        NULL_ADDRESS,
    );
    enqueue_tick_sample_event(
        processor,
        AbstractCode::instruction_start(frame2_code.arrow().arrow().arrow())
            .wrapping_add((AbstractCode::instruction_size(frame2_code.arrow().arrow().arrow()) / 2) as usize),
        AbstractCode::instruction_start(frame1_code.arrow().arrow().arrow())
            .wrapping_add((AbstractCode::instruction_size(frame1_code.arrow().arrow().arrow()) / 2) as usize),
        NULL_ADDRESS,
    );
    enqueue_tick_sample_event(
        processor,
        AbstractCode::instruction_end(frame3_code.arrow().arrow().arrow()).wrapping_sub(1),
        AbstractCode::instruction_end(frame2_code.arrow().arrow().arrow()).wrapping_sub(1),
        AbstractCode::instruction_end(frame1_code.arrow().arrow().arrow()).wrapping_sub(1),
    );
    check!(
        Logger::remove_listener(Isolate::logger(isolate), profiler_listener as *mut LogEventListener),
        c"isolate->logger()->RemoveListener(&profiler_listener)"
    );
    ProfilerEventsProcessor::stop_synchronously(processor);
    let profile = CpuProfilesCollection::stop_profiling(profiles, id);
    check_2!(profile, c"profile");
    // Check call trees.
    let top_down_root_children = ProfileNode::children(ProfileTree::root(CpuProfile::top_down(profile)));
    let _cmp = cmp_eq_impl_i32_usize(1, VectorProfileNodePtrAllocator_2::size(top_down_root_children));
    rt::check!(_cmp, v8_fatal, c"1 == top_down_root_children->size()");
    check_eq!(
        0,
        strcmp(
            c"bbb".as_ptr(),
            CodeEntry::name(ProfileNode::entry(*VectorProfileNodePtrAllocator_2::back_const(top_down_root_children)))
        ),
        c"0 == strcmp(\"bbb\", top_down_root_children->back()->entry()->name())"
    );
    let top_down_bbb_children =
        ProfileNode::children(*VectorProfileNodePtrAllocator_2::back_const(top_down_root_children));
    let _cmp = cmp_eq_impl_i32_usize(1, VectorProfileNodePtrAllocator_2::size(top_down_bbb_children));
    rt::check!(_cmp, v8_fatal, c"1 == top_down_bbb_children->size()");
    check_eq!(
        0,
        strcmp(
            c"ccc".as_ptr(),
            CodeEntry::name(ProfileNode::entry(*VectorProfileNodePtrAllocator_2::back_const(top_down_bbb_children)))
        ),
        c"0 == strcmp(\"ccc\", top_down_bbb_children->back()->entry()->name())"
    );
    let top_down_stub_children =
        ProfileNode::children(*VectorProfileNodePtrAllocator_2::back_const(top_down_bbb_children));
    let _cmp = cmp_eq_impl_i32_usize(1, VectorProfileNodePtrAllocator_2::size(top_down_stub_children));
    rt::check!(_cmp, v8_fatal, c"1 == top_down_stub_children->size()");
    check_eq!(
        0,
        strcmp(
            c"ddd".as_ptr(),
            CodeEntry::name(ProfileNode::entry(*VectorProfileNodePtrAllocator_2::back_const(top_down_stub_children)))
        ),
        c"0 == strcmp(\"ddd\", top_down_stub_children->back()->entry()->name())"
    );
    let top_down_ddd_children =
        ProfileNode::children(*VectorProfileNodePtrAllocator_2::back_const(top_down_stub_children));
    check!(VectorProfileNodePtrAllocator_2::empty(top_down_ddd_children), c"top_down_ddd_children->empty()");
}

pub static REGISTER_TEST_TICK_EVENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tick_events() {
    CcTest::construct(
        REGISTER_TEST_TICK_EVENTS.p(),
        Some(test_tick_events),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"TickEvents".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TICK_EVENTS.p());
}

pub unsafe fn test_code_map_cleared_between_profiles_with_lazy_logging() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This gets logged when the profiler starts up and scans the heap.
    DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging
        )
    );
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let profile = cpu_profiler::CpuProfiler::stop_profiling(profiler, rt::EMPTY.as_ptr());
    check_2!(profile, c"profile");
    // Check that the code map is empty.
    let instruction_stream_map = cpu_profiler::CpuProfiler::code_map_for_test(profiler);
    let _cmp = cmp_eq_impl_13::<usize, i32>(InstructionStreamMap::size(instruction_stream_map), 0);
    rt::check!(_cmp, v8_fatal, c"instruction_stream_map->size() == 0");
    cpu_profiler::CpuProfiler::delete_profile(profiler, profile);
    // Create code between profiles. This should not be logged yet.
    let code2 = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    check!(
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            AbstractCode::instruction_start(code2.arrow().arrow().arrow()),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        c"!instruction_stream_map->FindEntry(code2->InstructionStart())"
    );
}

pub static REGISTER_TEST_CODE_MAP_CLEARED_BETWEEN_PROFILES_WITH_LAZY_LOGGING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_cleared_between_profiles_with_lazy_logging() {
    CcTest::construct(
        REGISTER_TEST_CODE_MAP_CLEARED_BETWEEN_PROFILES_WITH_LAZY_LOGGING.p(),
        Some(test_code_map_cleared_between_profiles_with_lazy_logging),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CodeMapClearedBetweenProfilesWithLazyLogging".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_CLEARED_BETWEEN_PROFILES_WITH_LAZY_LOGGING.p());
}

pub unsafe fn test_code_map_not_cleared_between_profiles_with_eager_logging() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This gets logged when the profiler starts up and scans the heap.
    let code1 = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::EagerLogging
        )
    );
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let profile = cpu_profiler::CpuProfiler::stop_profiling(profiler, rt::EMPTY.as_ptr());
    check_2!(profile, c"profile");
    // Check that our code is still in the code map.
    let instruction_stream_map = cpu_profiler::CpuProfiler::code_map_for_test(profiler);
    let mut code1_entry = InstructionStreamMap::find_entry(
        instruction_stream_map,
        AbstractCode::instruction_start(code1.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(code1_entry, c"code1_entry");
    check_eq!(
        0,
        strcmp(c"function_1".as_ptr(), CodeEntry::name(code1_entry)),
        c"0 == strcmp(\"function_1\", code1_entry->name())"
    );
    cpu_profiler::CpuProfiler::delete_profile(profiler, profile);
    // We should still have an entry in EagerLogging mode.
    code1_entry = InstructionStreamMap::find_entry(
        instruction_stream_map,
        AbstractCode::instruction_start(code1.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(code1_entry, c"code1_entry");
    check_eq!(
        0,
        strcmp(c"function_1".as_ptr(), CodeEntry::name(code1_entry)),
        c"0 == strcmp(\"function_1\", code1_entry->name())"
    );
    // Create code between profiles. This should be logged too.
    let code2 = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    check_2!(
        InstructionStreamMap::find_entry(
            instruction_stream_map,
            AbstractCode::instruction_start(code2.arrow().arrow().arrow()),
            std::ptr::null_mut::<usize>()
        ),
        c"instruction_stream_map->FindEntry(code2->InstructionStart())"
    );
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let profile2 = cpu_profiler::CpuProfiler::stop_profiling(profiler, rt::EMPTY.as_ptr());
    check_2!(profile2, c"profile2");
    // Check that we still have code map entries for both code objects.
    code1_entry = InstructionStreamMap::find_entry(
        instruction_stream_map,
        AbstractCode::instruction_start(code1.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(code1_entry, c"code1_entry");
    check_eq!(
        0,
        strcmp(c"function_1".as_ptr(), CodeEntry::name(code1_entry)),
        c"0 == strcmp(\"function_1\", code1_entry->name())"
    );
    let mut code2_entry = InstructionStreamMap::find_entry(
        instruction_stream_map,
        AbstractCode::instruction_start(code2.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(code2_entry, c"code2_entry");
    check_eq!(
        0,
        strcmp(c"function_2".as_ptr(), CodeEntry::name(code2_entry)),
        c"0 == strcmp(\"function_2\", code2_entry->name())"
    );
    cpu_profiler::CpuProfiler::delete_profile(profiler, profile2);
    // Check that we still have code map entries for both code objects, even after
    // the last profile is deleted.
    code1_entry = InstructionStreamMap::find_entry(
        instruction_stream_map,
        AbstractCode::instruction_start(code1.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(code1_entry, c"code1_entry");
    check_eq!(
        0,
        strcmp(c"function_1".as_ptr(), CodeEntry::name(code1_entry)),
        c"0 == strcmp(\"function_1\", code1_entry->name())"
    );
    code2_entry = InstructionStreamMap::find_entry(
        instruction_stream_map,
        AbstractCode::instruction_start(code2.arrow().arrow().arrow()),
        std::ptr::null_mut::<usize>(),
    );
    check_2!(code2_entry, c"code2_entry");
    check_eq!(
        0,
        strcmp(c"function_2".as_ptr(), CodeEntry::name(code2_entry)),
        c"0 == strcmp(\"function_2\", code2_entry->name())"
    );
}

pub static REGISTER_TEST_CODE_MAP_NOT_CLEARED_BETWEEN_PROFILES_WITH_EAGER_LOGGING: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_not_cleared_between_profiles_with_eager_logging() {
    CcTest::construct(
        REGISTER_TEST_CODE_MAP_NOT_CLEARED_BETWEEN_PROFILES_WITH_EAGER_LOGGING.p(),
        Some(test_code_map_not_cleared_between_profiles_with_eager_logging),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CodeMapNotClearedBetweenProfilesWithEagerLogging".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_NOT_CLEARED_BETWEEN_PROFILES_WITH_EAGER_LOGGING.p());
}

/// http://crbug/51594
/// This test must not crash.
pub unsafe fn test_crash_if_stopping_last_non_existent_profile() {
    CcTest::initialize_vm();
    let _test_setup = rt::scoped(TestSetup::new());
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()) as *mut cpu_profiler::CpuProfiler;
    cpu_profiler::CpuProfiler::construct(
        p,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(UniquePtrCpuProfiler, profiler = UniquePtrCpuProfiler::with_p(p));
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    cpu_profiler::CpuProfiler::stop_profiling(profiler.arrow(), c"2".as_ptr());
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    cpu_profiler::CpuProfiler::stop_profiling(profiler.arrow(), rt::EMPTY.as_ptr());
}

pub static REGISTER_TEST_CRASH_IF_STOPPING_LAST_NON_EXISTENT_PROFILE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_crash_if_stopping_last_non_existent_profile() {
    CcTest::construct(
        REGISTER_TEST_CRASH_IF_STOPPING_LAST_NON_EXISTENT_PROFILE.p(),
        Some(test_crash_if_stopping_last_non_existent_profile),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CrashIfStoppingLastNonExistentProfile".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_IF_STOPPING_LAST_NON_EXISTENT_PROFILE.p());
}

/// http://code.google.com/p/v8/issues/detail?id=1398
/// Long stacks (exceeding max frames limit) must not be erased.
pub unsafe fn test_issue1398() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let code = DirectHandle::<AbstractCode>::with_object(create_code(isolate, env), isolate);
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::construct(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p as *mut ProfilerEventsProcessor;
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging,
            profiles,
            symbolizer,
            processor,
            code_observer
        )
    );
    let id: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    check!(Thread::start(processor as *mut Thread), c"processor->Start()");
    rt::object!(
        profiler_listener = ProfilerListener::construct(
            isolate,
            if processor.is_null() {
                std::ptr::null_mut::<CodeEventObserver>()
            } else {
                &raw mut (*processor).base_code_event_observer
            },
            ProfilerCodeObserver::code_entries(code_observer),
            ProfilerCodeObserver::weak_code_registry(code_observer),
            CpuProfilingNamingMode::DebugNaming
        )
    );
    ProfilerListener::code_create_event(profiler_listener, CodeTag::Builtin, code, c"bbb".as_ptr());
    rt::local!(sample = TickSample::construct());
    (*sample).pc = AbstractCode::instruction_start(code.arrow().arrow().arrow()) as *mut rt::c_void;
    (*sample).tos = std::ptr::null_mut::<rt::c_void>();
    (*sample).frames_count = TickSample::MAX_FRAMES_COUNT as u16;
    let mut i: u32 = 0;
    while i < (*sample).frames_count as u32 {
        *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(i as isize) =
            AbstractCode::instruction_start(code.arrow().arrow().arrow()) as *mut rt::c_void;
        i += 1;
    }
    (*sample).timestamp = TimeTicks::now();
    ProfilerEventsProcessor::add_sample(processor, *sample);
    ProfilerEventsProcessor::stop_synchronously(processor);
    let profile = CpuProfilesCollection::stop_profiling(profiles, id);
    check_2!(profile, c"profile");
    let mut actual_depth: u32 = 0;
    let mut node = ProfileTree::root(CpuProfile::top_down(profile)) as *const ProfileNode;
    while !VectorProfileNodePtrAllocator_2::empty(ProfileNode::children(node)) {
        node = *VectorProfileNodePtrAllocator_2::back_const(ProfileNode::children(node));
        actual_depth = actual_depth.wrapping_add(1);
    }
    // +1 for PC.
    let _cmp = cmp_eq_impl_3(1 + TickSample::MAX_FRAMES_COUNT, actual_depth);
    rt::check!(_cmp, v8_fatal, c"1 + TickSample::kMaxFramesCount == actual_depth");
}

pub static REGISTER_TEST_ISSUE1398: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_issue1398() {
    CcTest::construct(
        REGISTER_TEST_ISSUE1398.p(),
        Some(test_issue1398),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Issue1398".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISSUE1398.p());
}

pub unsafe fn test_delete_all_cpu_profiles() {
    CcTest::initialize_vm();
    let _test_setup = rt::scoped(TestSetup::new());
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()) as *mut cpu_profiler::CpuProfiler;
    cpu_profiler::CpuProfiler::construct(
        p,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(UniquePtrCpuProfiler, profiler = UniquePtrCpuProfiler::with_p(p));
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(profiler.arrow()), c"0 == profiler->GetProfilesCount()");
    cpu_profiler::CpuProfiler::delete_all_profiles(profiler.arrow());
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(profiler.arrow()), c"0 == profiler->GetProfilesCount()");
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    cpu_profiler::CpuProfiler::stop_profiling(profiler.arrow(), c"1".as_ptr());
    check_eq!(1, cpu_profiler::CpuProfiler::get_profiles_count(profiler.arrow()), c"1 == profiler->GetProfilesCount()");
    cpu_profiler::CpuProfiler::delete_all_profiles(profiler.arrow());
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(profiler.arrow()), c"0 == profiler->GetProfilesCount()");
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"2".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    cpu_profiler::CpuProfiler::stop_profiling(profiler.arrow(), c"2".as_ptr());
    cpu_profiler::CpuProfiler::stop_profiling(profiler.arrow(), c"1".as_ptr());
    check_eq!(2, cpu_profiler::CpuProfiler::get_profiles_count(profiler.arrow()), c"2 == profiler->GetProfilesCount()");
    cpu_profiler::CpuProfiler::delete_all_profiles(profiler.arrow());
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(profiler.arrow()), c"0 == profiler->GetProfilesCount()");
    // Test profiling cancellation by the 'delete' command.
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"2".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(profiler.arrow()), c"0 == profiler->GetProfilesCount()");
    cpu_profiler::CpuProfiler::delete_all_profiles(profiler.arrow());
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(profiler.arrow()), c"0 == profiler->GetProfilesCount()");
}

pub static REGISTER_TEST_DELETE_ALL_CPU_PROFILES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_delete_all_cpu_profiles() {
    CcTest::construct(
        REGISTER_TEST_DELETE_ALL_CPU_PROFILES.p(),
        Some(test_delete_all_cpu_profiles),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeleteAllCpuProfiles".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETE_ALL_CPU_PROFILES.p());
}

pub unsafe fn find_cpu_profile(v8profiler: *mut CpuProfiler, v8profile: *const v8_profiler::CpuProfile) -> bool {
    let profiler = v8profiler as *mut cpu_profiler::CpuProfiler;
    let profile = v8profile as *const CpuProfile;
    let length = cpu_profiler::CpuProfiler::get_profiles_count(profiler);
    for i in 0..length {
        if profile == cpu_profiler::CpuProfiler::get_profile(profiler, i) as *const CpuProfile {
            return true;
        }
    }
    false
}

pub unsafe fn test_delete_cpu_profile() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    let iprofiler = cpu_profiler as *mut cpu_profiler::CpuProfiler;
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"0 == iprofiler->GetProfilesCount()");
    let name1 = v8_str(c"1".as_ptr());
    CpuProfiler::start_profiling(cpu_profiler, name1, false);
    let p1 = CpuProfiler::stop_profiling(cpu_profiler, name1);
    check_2!(p1, c"p1");
    check_eq!(1, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"1 == iprofiler->GetProfilesCount()");
    check!(find_cpu_profile(cpu_profiler, p1), c"FindCpuProfile(cpu_profiler, p1)");
    v8_profiler::CpuProfile::delete(p1);
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"0 == iprofiler->GetProfilesCount()");
    let name2 = v8_str(c"2".as_ptr());
    CpuProfiler::start_profiling(cpu_profiler, name2, false);
    let p2 = CpuProfiler::stop_profiling(cpu_profiler, name2);
    check_2!(p2, c"p2");
    check_eq!(1, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"1 == iprofiler->GetProfilesCount()");
    check!(find_cpu_profile(cpu_profiler, p2), c"FindCpuProfile(cpu_profiler, p2)");
    let name3 = v8_str(c"3".as_ptr());
    CpuProfiler::start_profiling(cpu_profiler, name3, false);
    let p3 = CpuProfiler::stop_profiling(cpu_profiler, name3);
    check_2!(p3, c"p3");
    check_eq!(2, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"2 == iprofiler->GetProfilesCount()");
    let _cmp = cmp_ne_impl_4::<v8_profiler::CpuProfile>(p2, p3);
    rt::check!(_cmp, v8_fatal, c"p2 != p3");
    check!(find_cpu_profile(cpu_profiler, p3), c"FindCpuProfile(cpu_profiler, p3)");
    check!(find_cpu_profile(cpu_profiler, p2), c"FindCpuProfile(cpu_profiler, p2)");
    v8_profiler::CpuProfile::delete(p2);
    check_eq!(1, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"1 == iprofiler->GetProfilesCount()");
    check!(!find_cpu_profile(cpu_profiler, p2), c"!FindCpuProfile(cpu_profiler, p2)");
    check!(find_cpu_profile(cpu_profiler, p3), c"FindCpuProfile(cpu_profiler, p3)");
    v8_profiler::CpuProfile::delete(p3);
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"0 == iprofiler->GetProfilesCount()");
    CpuProfiler::dispose(cpu_profiler);
}

pub static REGISTER_TEST_DELETE_CPU_PROFILE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_delete_cpu_profile() {
    CcTest::construct(
        REGISTER_TEST_DELETE_CPU_PROFILE.p(),
        Some(test_delete_cpu_profile),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeleteCpuProfile".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETE_CPU_PROFILE.p());
}

pub unsafe fn test_profile_start_end_time() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    let profile_name = v8_str(c"test".as_ptr());
    CpuProfiler::start_profiling(cpu_profiler, profile_name, false);
    let profile = CpuProfiler::stop_profiling(cpu_profiler, profile_name) as *const v8_profiler::CpuProfile;
    check!(
        v8_profiler::CpuProfile::get_start_time(profile) <= v8_profiler::CpuProfile::get_end_time(profile),
        c"profile->GetStartTime() <= profile->GetEndTime()"
    );
    CpuProfiler::dispose(cpu_profiler);
}

pub static REGISTER_TEST_PROFILE_START_END_TIME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_start_end_time() {
    CcTest::construct(
        REGISTER_TEST_PROFILE_START_END_TIME.p(),
        Some(test_profile_start_end_time),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ProfileStartEndTime".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_START_END_TIME.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerHelper {
    pub context: Local<Context>,
    pub profiler: *mut CpuProfiler,
}

impl ProfilerHelper {
    #[inline]
    pub unsafe fn new(context: Local<Context>, logging_mode: CpuProfilingLoggingMode) -> Self {
        let this = Self {
            context,
            profiler: CpuProfiler::make(CcTest::isolate(), CpuProfilingNamingMode::DebugNaming, logging_mode),
        };
        ProfilerExtension::set_profiler(this.profiler);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ProfilerExtension::set_profiler_2(std::ptr::null_mut::<cpu_profiler::CpuProfiler>());
        CpuProfiler::dispose((*this).profiler);
    }

    #[inline]
    pub unsafe fn profiler(this: *mut Self) -> *mut CpuProfiler { (*this).profiler }
}

impl rt::Destroy for ProfilerHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfilerHelper) { ProfilerHelper::destroy(this) }
}

impl ProfilerHelper {
    pub unsafe fn run(
        this: *mut Self,
        function: Local<Function>,
        argv: *mut Local<Value>,
        argc: i32,
        min_js_samples: u32,
        min_external_samples: u32,
        mode: CpuProfilingMode,
        max_samples: u32,
        context: Local<Context>,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) -> *mut v8_profiler::CpuProfile {
        let profile_name = v8_str(c"my_profile".as_ptr());
        CpuProfiler::set_sampling_interval((*this).profiler, 20);
        CpuProfiler::set_sample_context_extractor((*this).profiler, sample_context_extractor);
        {
            rt::temp!(t, CpuProfilingOptions);
            CpuProfiler::start_profiling_cpu_profiling_options(
                (*this).profiler,
                profile_name,
                {
                    CpuProfilingOptions::construct(
                        t.p(),
                        mode,
                        max_samples,
                        0,
                        MaybeLocal::<Context>::from_local(context),
                        CpuProfileSource::Unspecified,
                    );
                    t.live()
                },
                UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
        let iprofiler = (*this).profiler as *mut cpu_profiler::CpuProfiler;
        let sampler = SamplingEventsProcessor::sampler(
            cpu_profiler::CpuProfiler::processor(iprofiler) as *mut SamplingEventsProcessor
        );
        Sampler::start_counting_samples(sampler);
        loop {
            MaybeLocal::<Value>::to_local_checked(&mut Function::call(
                Local::<Function>::arrow(&raw const function),
                (*this).context,
                Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const (*this).context))),
                argc,
                argv,
            ));
            if !(Sampler::js_sample_count(sampler) < min_js_samples
                || Sampler::external_sample_count(sampler) < min_external_samples)
            {
                break;
            }
        }
        let profile = CpuProfiler::stop_profiling((*this).profiler, profile_name);
        check_2!(profile, c"profile");
        // Dump collected profile to have a better diagnostic in case of failure.
        CpuProfile::print(profile as *const CpuProfile);
        profile
    }
}

pub unsafe fn total_hit_count(node: *const CpuProfileNode) -> u32 {
    let mut hit_count = CpuProfileNode::get_hit_count(node);
    let mut i: i32 = 0;
    let count = CpuProfileNode::get_children_count(node);
    while i < count {
        hit_count = hit_count.wrapping_add(total_hit_count(CpuProfileNode::get_child(node, i)));
        i += 1;
    }
    hit_count
}

pub unsafe fn total_hit_count_with_name(node: *const CpuProfileNode, name: *const basic_string<i8>) -> u32 {
    if <basic_string<i8>>::compare_s(name, CpuProfileNode::get_function_name_str(node)) == 0 {
        return total_hit_count(node);
    }
    let mut hit_count: u32 = 0;
    let mut i: i32 = 0;
    let count = CpuProfileNode::get_children_count(node);
    while i < count {
        hit_count = hit_count.wrapping_add(total_hit_count_with_name(CpuProfileNode::get_child(node, i), name));
        i += 1;
    }
    hit_count
}

pub unsafe fn find_child_context(
    context: Local<Context>,
    node: *const CpuProfileNode,
    name: *const i8,
) -> *const CpuProfileNode {
    let count = CpuProfileNode::get_children_count(node);
    let name_handle = v8_str(name);
    for i in 0..count {
        let child = CpuProfileNode::get_child(node, i);
        if Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<v8_primitive::String>::arrow(&raw const name_handle) as *const Value,
            context,
            Local::<Value>::from_local(CpuProfileNode::get_function_name(child)),
        )) {
            return child;
        }
    }
    std::ptr::null::<CpuProfileNode>()
}

pub unsafe fn find_child(node: *const CpuProfileNode, name: *const i8) -> *const CpuProfileNode {
    let mut i: i32 = 0;
    let count = CpuProfileNode::get_children_count(node);
    while i < count {
        let child = CpuProfileNode::get_child(node, i);
        if strcmp(CpuProfileNode::get_function_name_str(child), name) == 0 {
            return child;
        }
        i += 1;
    }
    std::ptr::null::<CpuProfileNode>()
}

pub unsafe fn get_child_context(
    context: Local<Context>,
    node: *const CpuProfileNode,
    name: *const i8,
) -> *const CpuProfileNode {
    let result = find_child_context(context, node, name);
    if result.is_null() {
        fatal!(c"Failed to GetChild: %s".as_ptr(), name);
    }
    result
}

pub unsafe fn check_simple_branch(
    context: Local<Context>,
    mut node: *const CpuProfileNode,
    names: *mut *const i8,
    length: i32,
) {
    for i in 0..length {
        let name = *names.offset(i as isize);
        node = get_child_context(context, node, name);
    }
}

pub unsafe fn get_simple_branch(
    context: Local<Context>,
    profile: *mut v8_profiler::CpuProfile,
    names: *mut *const i8,
    length: i32,
) -> *const ProfileNode {
    let mut node = v8_profiler::CpuProfile::get_top_down_root(profile);
    for i in 0..length {
        node = get_child_context(context, node, *names.offset(i as isize));
    }
    node as *const ProfileNode
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameLinePair {
    pub name: *const i8,
    pub line_number: i32,
}

pub unsafe fn find_child_name_line_pair(node: *const CpuProfileNode, pair: NameLinePair) -> *const CpuProfileNode {
    let mut i: i32 = 0;
    let count = CpuProfileNode::get_children_count(node);
    while i < count {
        let child = CpuProfileNode::get_child(node, i);
        // The name and line number must match, or if the requested line number was
        // -1, then match any function of the same name.
        if strcmp(CpuProfileNode::get_function_name_str(child), pair.name) == 0
            && (CpuProfileNode::get_line_number(child) == pair.line_number || pair.line_number == -1)
        {
            return child;
        }
        i += 1;
    }
    std::ptr::null::<CpuProfileNode>()
}

pub unsafe fn get_child(node: *const CpuProfileNode, pair: NameLinePair) -> *const CpuProfileNode {
    let result = find_child_name_line_pair(node, pair);
    if result.is_null() {
        fatal!(c"Failed to GetChild: %s:%d".as_ptr(), pair.name, pair.line_number);
    }
    result
}

pub unsafe fn check_branch(mut node: *const CpuProfileNode, path: *mut NameLinePair, length: i32) {
    for i in 0..length {
        let pair = *path.offset(i as isize);
        node = get_child(node, pair);
    }
}

pub static CPU_PROFILER_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(loop);\n%NeverOptimizeFunction(delay);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(baz);\n%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(start);\nfunction loop() {\n  CollectSample();\n}\nfunction delay() { loop(); }\nfunction bar() { delay(); }\nfunction baz() { delay(); }\nfunction foo() {\n  delay();\n  bar();\n  delay();\n  baz();\n}\nfunction start() {\n  foo();\n}\n".as_ptr());

/// Check that the profile tree for the script above will look like the
/// following:
///
/// [Top down]:
///  1062     0   (root) [-1]
///  1054     0    start [-1]
///  1054     1      foo [-1]
///   265     0        baz [-1]
///   265     1          delay [-1]
///   264   264            loop [-1]
///   525     3        delay [-1]
///   522   522          loop [-1]
///   263     0        bar [-1]
///   263     1          delay [-1]
///   262   262            loop [-1]
///     2     2    (program) [-1]
///     6     6    (garbage collector) [-1]
pub unsafe fn test_collect_cpu_profile() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*CPU_PROFILER_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    let foo_node = get_child_context(LocalContext::local(env), start_node, c"foo".as_ptr());
    let mut bar_branch: [*const i8; 3] = [c"bar".as_ptr(), c"delay".as_ptr(), c"loop".as_ptr()];
    check_simple_branch(
        LocalContext::local(env),
        foo_node,
        &raw mut bar_branch as *mut *const i8,
        arraysize_2!(bar_branch),
    );
    let mut baz_branch: [*const i8; 3] = [c"baz".as_ptr(), c"delay".as_ptr(), c"loop".as_ptr()];
    check_simple_branch(
        LocalContext::local(env),
        foo_node,
        &raw mut baz_branch as *mut *const i8,
        arraysize_2!(baz_branch),
    );
    let mut delay_branch: [*const i8; 2] = [c"delay".as_ptr(), c"loop".as_ptr()];
    check_simple_branch(
        LocalContext::local(env),
        foo_node,
        &raw mut delay_branch as *mut *const i8,
        arraysize_2!(delay_branch),
    );
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_COLLECT_CPU_PROFILE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_cpu_profile() {
    CcTest::construct(
        REGISTER_TEST_COLLECT_CPU_PROFILE.p(),
        Some(test_collect_cpu_profile),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectCpuProfile".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_CPU_PROFILE.p());
}

pub unsafe fn test_collect_cpu_profile_caller_line_numbers() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*CPU_PROFILER_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::CallerLineNumbers,
        0,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child(root, NameLinePair { name: c"start".as_ptr(), line_number: 19 });
    let foo_node = get_child(start_node, NameLinePair { name: c"foo".as_ptr(), line_number: 20 });
    let mut bar_branch: [NameLinePair; 3] = [
        NameLinePair { name: c"bar".as_ptr(), line_number: 15 },
        NameLinePair { name: c"delay".as_ptr(), line_number: 11 },
        NameLinePair { name: c"loop".as_ptr(), line_number: 10 },
    ];
    check_branch(foo_node, &raw mut bar_branch as *mut NameLinePair, arraysize_2!(bar_branch));
    let mut baz_branch: [NameLinePair; 3] = [
        NameLinePair { name: c"baz".as_ptr(), line_number: 17 },
        NameLinePair { name: c"delay".as_ptr(), line_number: 12 },
        NameLinePair { name: c"loop".as_ptr(), line_number: 10 },
    ];
    check_branch(foo_node, &raw mut baz_branch as *mut NameLinePair, arraysize_2!(baz_branch));
    let mut delay_at22_branch: [NameLinePair; 2] = [
        NameLinePair { name: c"delay".as_ptr(), line_number: 16 },
        NameLinePair { name: c"loop".as_ptr(), line_number: 10 },
    ];
    check_branch(foo_node, &raw mut delay_at22_branch as *mut NameLinePair, arraysize_2!(delay_at22_branch));
    let mut delay_at24_branch: [NameLinePair; 2] = [
        NameLinePair { name: c"delay".as_ptr(), line_number: 14 },
        NameLinePair { name: c"loop".as_ptr(), line_number: 10 },
    ];
    check_branch(foo_node, &raw mut delay_at24_branch as *mut NameLinePair, arraysize_2!(delay_at24_branch));
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_COLLECT_CPU_PROFILE_CALLER_LINE_NUMBERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_cpu_profile_caller_line_numbers() {
    CcTest::construct(
        REGISTER_TEST_COLLECT_CPU_PROFILE_CALLER_LINE_NUMBERS.p(),
        Some(test_collect_cpu_profile_caller_line_numbers),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectCpuProfileCallerLineNumbers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_CPU_PROFILE_CALLER_LINE_NUMBERS.p());
}

pub static HOT_DEOPT_NO_FRAME_ENTRY_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(start);\nfunction foo(a, b) {\n  return a + b;\n}\nfunction start(timeout) {\n  var start = Date.now();\n  do {\n    for (var i = 1; i < 1000; ++i) foo(1, i);\n    var duration = Date.now() - start;\n  } while (duration < timeout);\n  return duration;\n}\n".as_ptr());

/// Check that the profile tree for the script above will look like the
/// following:
///
/// [Top down]:
///  1062     0  (root) [-1]
///  1054     0    start [-1]
///  1054     1      foo [-1]
///     2     2    (program) [-1]
///     6     6    (garbage collector) [-1]
///
/// The test checks no FP ranges are present in a deoptimized function.
/// If 'foo' has no ranges the samples falling into the prologue will miss the
/// 'start' function on the stack, so 'foo' will be attached to the (root).
pub unsafe fn test_hot_deopt_no_frame_entry() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    compile_run_str(*HOT_DEOPT_NO_FRAME_ENTRY_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    let profiling_interval_ms: i32 = 200;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(LocalContext::isolate(env), profiling_interval_ms))];
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const function),
        LocalContext::local(env),
        Local::<Value>::from_local_object(Context::global(LocalContext::arrow(env))),
        arraysize_2!(args),
        &raw mut args as *mut Local<Value>,
    ));
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"foo".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_HOT_DEOPT_NO_FRAME_ENTRY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_hot_deopt_no_frame_entry() {
    CcTest::construct(
        REGISTER_TEST_HOT_DEOPT_NO_FRAME_ENTRY.p(),
        Some(test_hot_deopt_no_frame_entry),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"HotDeoptNoFrameEntry".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HOT_DEOPT_NO_FRAME_ENTRY.p());
}

pub unsafe fn test_collect_cpu_profile_samples_order() {
    // Deopt events trigger slightly-async samples and cause slight out-of-order
    // samples.

    rt::object!(scope_turbofan = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbofan, false));
    rt::object!(scope_maglev = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev, false));
    if (*V8_FLAGS.p()).turbofan.to_bool() {
        return;
    }
    rt::object!(
        scope_allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    // Don't use the native collect_sample helper to avoid subtle sample ordering
    // issues when combining them with the ones from the sampling-thread.
    compile_run_str(c"\n    function CollectSample() {\n      const timeout = 10;\n      const start = Date.now();\n      do {\n        var duration = Date.now() - start;\n      } while (duration < timeout);\n      return duration;\n    }\n  ".as_ptr());
    compile_run_str(*CPU_PROFILER_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    check_le_2!(100, v8_profiler::CpuProfile::get_samples_count(profile), c"100 <= profile->GetSamplesCount()");
    let end_time = v8_profiler::CpuProfile::get_end_time(profile) as usize;
    let mut current_time = v8_profiler::CpuProfile::get_start_time(profile) as usize;
    check_le!(current_time, end_time, c"current_time <= end_time");
    let mut i: i32 = 0;
    while i < v8_profiler::CpuProfile::get_samples_count(profile) {
        check_2!(v8_profiler::CpuProfile::get_sample(profile, i), c"profile->GetSample(i)");
        let timestamp = v8_profiler::CpuProfile::get_sample_timestamp(profile, i) as usize;
        check_le!(current_time, timestamp, c"current_time <= timestamp");
        check_le!(timestamp, end_time, c"timestamp <= end_time");
        current_time = timestamp;
        i += 1;
    }
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_COLLECT_CPU_PROFILE_SAMPLES_ORDER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_cpu_profile_samples_order() {
    CcTest::construct(
        REGISTER_TEST_COLLECT_CPU_PROFILE_SAMPLES_ORDER.p(),
        Some(test_collect_cpu_profile_samples_order),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectCpuProfileSamplesOrder".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_CPU_PROFILE_SAMPLES_ORDER.p());
}

pub static CPU_PROFILER_TEST_SOURCE2: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(loop);\n%NeverOptimizeFunction(delay);\n%NeverOptimizeFunction(start);\nfunction loop() {}\nfunction delay() { loop(); }\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 10000; ++i) delay();\n  } while (Date.now() - start < duration);\n}".as_ptr());

/// Check that the profile tree doesn't contain unexpected traces:
///  - 'loop' can be called only by 'delay'
///  - 'delay' may be called only by 'start'
/// The profile will look like the following:
///
/// [Top down]:
///   135     0   (root) [-1] #1
///   121    72    start [-1] #3
///    49    33      delay [-1] #4
///    16    16        loop [-1] #5
///    14    14    (program) [-1] #2
pub unsafe fn test_sample_when_frame_is_not_setup() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    compile_run_str(*CPU_PROFILER_TEST_SOURCE2.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    let duration_ms: i32 = 100;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(LocalContext::isolate(env), duration_ms))];
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    let delay_node = get_child_context(LocalContext::local(env), start_node, c"delay".as_ptr());
    get_child_context(LocalContext::local(env), delay_node, c"loop".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_SAMPLE_WHEN_FRAME_IS_NOT_SETUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_when_frame_is_not_setup() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_WHEN_FRAME_IS_NOT_SETUP.p(),
        Some(test_sample_when_frame_is_not_setup),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleWhenFrameIsNotSetup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_WHEN_FRAME_IS_NOT_SETUP.p());
}

pub static NATIVE_ACCESSOR_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    var o = instance.foo;\n    instance.foo = o + 1;\n  }\n}\n".as_ptr());

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const TEST_API_CALLBACKS_TAG: u16 = 19;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestApiCallbacks {
    pub is_warming_up: bool,
}

impl TestApiCallbacks {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_warming_up: false } }

    #[inline]
    pub unsafe fn getter(name: Local<v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        let data = Self::from_info::<PropertyCallbackInfo<Value>, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(
            info,
        );
        Self::collect_sample(data, PropertyCallbackInfo::<Value>::get_isolate(info));
    }

    pub unsafe fn getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::getter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn setter(
        name: Local<v8_primitive::Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let data = Self::from_info::<
            PropertyCallbackInfo<Boolean>,
            { PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX },
        >(info);
        Self::collect_sample(data, PropertyCallbackInfo::<Boolean>::get_isolate(info));
    }

    pub unsafe fn setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn callback(info: *const FunctionCallbackInfo<Value>) {
        let data = Self::from_info::<FunctionCallbackInfo<Value>, 0>(info);
        Self::collect_sample(data, FunctionCallbackInfo::<Value>::get_isolate(info));
    }

    #[inline]
    pub unsafe fn set_warming_up(this: *mut Self, value: bool) { (*this).is_warming_up = value; }

    #[inline]
    pub unsafe fn collect_sample(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        if (*this).is_warming_up {
            return;
        }
        CpuProfiler::collect_sample(isolate, optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn from_info<T: Copy, const N: u32>(info: *const T) -> *mut Self
    where
        T: DataV2<N>,
    {
        let callback_data = <T as DataV2<N>>::data_v2(info);
        let data =
            External::value(External::cast(Local::<Data>::deref(&raw const callback_data)), TEST_API_CALLBACKS_TAG);
        data as *mut Self
    }
}

/// Test that native accessors are properly reported in the CPU profile.
/// This test checks the case when the long-running accessors are called
/// only once and the optimizer doesn't have chance to change the invocation
/// code.
pub unsafe fn test_native_accessor_uninitialized_ic() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let func_template = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let instance_template =
        FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const func_template));
    let mut accessors = TestApiCallbacks::new();
    let data = External::make(isolate, &raw mut accessors as *mut rt::c_void, TEST_API_CALLBACKS_TAG);
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const instance_template) as *mut Template,
        Local::<v8_primitive::Name>::from_local(v8_str(c"foo".as_ptr())),
        Some(TestApiCallbacks::getter_plain),
        Some(TestApiCallbacks::setter_plain),
        Local::<Data>::from_local_external(data),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        LocalContext::local(env),
    ));
    let instance = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&raw const func),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"instance".as_ptr())),
        Local::<Value>::from_local_object(instance),
    ));
    compile_run_str(*NATIVE_ACCESSOR_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let repeat_count: i32 = 1;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(isolate, repeat_count))];
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        0,
        100,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"get foo".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"set foo".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_NATIVE_ACCESSOR_UNINITIALIZED_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_accessor_uninitialized_ic() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_ACCESSOR_UNINITIALIZED_IC.p(),
        Some(test_native_accessor_uninitialized_ic),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeAccessorUninitializedIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_ACCESSOR_UNINITIALIZED_IC.p());
}

/// Test that native accessors are properly reported in the CPU profile.
/// This test makes sure that the accessors are called enough times to become
/// hot and to trigger optimizations.
pub unsafe fn test_native_accessor_monomorphic_ic() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let func_template = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let instance_template =
        FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const func_template));
    let mut accessors = TestApiCallbacks::new();
    let data = External::make(isolate, &raw mut accessors as *mut rt::c_void, TEST_API_CALLBACKS_TAG);
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const instance_template) as *mut Template,
        Local::<v8_primitive::Name>::from_local(v8_str(c"foo".as_ptr())),
        Some(TestApiCallbacks::getter_plain),
        Some(TestApiCallbacks::setter_plain),
        Local::<Data>::from_local_external(data),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        LocalContext::local(env),
    ));
    let instance = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&raw const func),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"instance".as_ptr())),
        Local::<Value>::from_local_object(instance),
    ));
    compile_run_str(*NATIVE_ACCESSOR_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    {
        // Make sure accessors ICs are in monomorphic state before starting
        // profiling.
        TestApiCallbacks::set_warming_up(&raw mut accessors, true);
        let warm_up_iterations: i32 = 3;
        let mut args: [Local<Value>; 1] =
            [Local::<Value>::from_local_integer(Integer::make(isolate, warm_up_iterations))];
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const function),
            LocalContext::local(env),
            Local::<Value>::from_local_object(Context::global(LocalContext::arrow(env))),
            arraysize_2!(args),
            &raw mut args as *mut Local<Value>,
        ));
        TestApiCallbacks::set_warming_up(&raw mut accessors, false);
    }
    let repeat_count: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(isolate, repeat_count))];
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        0,
        100,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"get foo".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"set foo".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_NATIVE_ACCESSOR_MONOMORPHIC_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_accessor_monomorphic_ic() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_ACCESSOR_MONOMORPHIC_IC.p(),
        Some(test_native_accessor_monomorphic_ic),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeAccessorMonomorphicIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_ACCESSOR_MONOMORPHIC_IC.p());
}

pub static NATIVE_METHOD_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(
    c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    instance.fooMethod();\n  }\n}\n".as_ptr(),
);

pub unsafe fn test_native_method_uninitialized_ic() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let mut callbacks = TestApiCallbacks::new();
    let data = External::make(isolate, &raw mut callbacks as *mut rt::c_void, TEST_API_CALLBACKS_TAG);
    let func_template = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::set_class_name(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        v8_str(c"Test_InstanceConstructor".as_ptr()),
    );
    let proto_template =
        FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(&raw const func_template));
    let signature = Signature::make(isolate, func_template);
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const proto_template) as *mut Template,
        isolate,
        c"fooMethod".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(TestApiCallbacks::callback),
            Local::<Data>::from_local_external(data),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        NONE,
    );
    let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        LocalContext::local(env),
    ));
    let instance = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&raw const func),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"instance".as_ptr())),
        Local::<Value>::from_local_object(instance),
    ));
    compile_run_str(*NATIVE_METHOD_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let repeat_count: i32 = 1;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(isolate, repeat_count))];
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        0,
        100,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"fooMethod".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_NATIVE_METHOD_UNINITIALIZED_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_method_uninitialized_ic() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_METHOD_UNINITIALIZED_IC.p(),
        Some(test_native_method_uninitialized_ic),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeMethodUninitializedIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_METHOD_UNINITIALIZED_IC.p());
}

pub unsafe fn test_native_method_monomorphic_ic() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let mut callbacks = TestApiCallbacks::new();
    let data = External::make(isolate, &raw mut callbacks as *mut rt::c_void, TEST_API_CALLBACKS_TAG);
    let func_template = FunctionTemplate::make(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::set_class_name(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        v8_str(c"Test_InstanceCostructor".as_ptr()),
    );
    let proto_template =
        FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(&raw const func_template));
    let signature = Signature::make(isolate, func_template);
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const proto_template) as *mut Template,
        isolate,
        c"fooMethod".as_ptr(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(TestApiCallbacks::callback),
            Local::<Data>::from_local_external(data),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        NONE,
    );
    let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        LocalContext::local(env),
    ));
    let instance = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&raw const func),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"instance".as_ptr())),
        Local::<Value>::from_local_object(instance),
    ));
    compile_run_str(*NATIVE_METHOD_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    {
        // Make sure method ICs are in monomorphic state before starting
        // profiling.
        TestApiCallbacks::set_warming_up(&raw mut callbacks, true);
        let warm_up_iterations: i32 = 3;
        let mut args: [Local<Value>; 1] =
            [Local::<Value>::from_local_integer(Integer::make(isolate, warm_up_iterations))];
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const function),
            LocalContext::local(env),
            Local::<Value>::from_local_object(Context::global(LocalContext::arrow(env))),
            arraysize_2!(args),
            &raw mut args as *mut Local<Value>,
        ));
        TestApiCallbacks::set_warming_up(&raw mut callbacks, false);
    }
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let repeat_count: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(isolate, repeat_count))];
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        0,
        200,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"fooMethod".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_NATIVE_METHOD_MONOMORPHIC_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_method_monomorphic_ic() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_METHOD_MONOMORPHIC_IC.p(),
        Some(test_native_method_monomorphic_ic),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeMethodMonomorphicIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_METHOD_MONOMORPHIC_IC.p());
}

pub static BOUND_FUNCTION_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"function foo() {\n  startProfiling('my_profile');\n}\nfunction start() {\n  var callback = foo.bind(this);\n  callback();\n}".as_ptr());

pub unsafe fn test_bound_function_call() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    compile_run_str(*BOUND_FUNCTION_TEST_SOURCE.p());
    let function = get_function(env, c"start".as_ptr());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(env, root, c"start".as_ptr());
    get_child_context(env, start_node, c"foo".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_BOUND_FUNCTION_CALL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bound_function_call() {
    CcTest::construct(
        REGISTER_TEST_BOUND_FUNCTION_CALL.p(),
        Some(test_bound_function_call),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"BoundFunctionCall".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BOUND_FUNCTION_CALL.p());
}

/// This tests checks distribution of the samples through the source lines.
pub unsafe fn tick_lines(optimize: bool) {
    if optimize && !(*V8_FLAGS.p()).turbofan.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbofan, optimize);
    // TODO(v8:7700): Also test maglev here.
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).maglev, false);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).optimize_on_next_call_optimizes_to_maglev, false);
    CcTest::initialize_vm();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let isolate = LocalContext::i_isolate(env);
    let factory = Isolate::factory(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Ensure that source positions are collected everywhere.
    Isolate::set_is_profiling(isolate, true);
    rt::local!(script, array<i8, 512>);
    rt::local!(prepare_opt, array<i8, 64>);
    rt::local!(optimize_call, array<i8, 64>);
    let func_name: *const i8 = c"func".as_ptr();
    if optimize {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 64>, 64>(prepare_opt),
            c"%%PrepareFunctionForOptimization(%s);\n".as_ptr(),
            rt::va!(func_name),
        );
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 64>, 64>(optimize_call),
            c"%%OptimizeFunctionOnNextCall(%s);\n".as_ptr(),
            rt::va!(func_name),
        );
    } else if (*V8_FLAGS.p()).sparkplug.to_bool() {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 64>, 64>(prepare_opt),
            c"%%CompileBaseline(%s);\n".as_ptr(),
            rt::va!(func_name),
        );
        *array::<i8, 64>::index(optimize_call, 0) = 0;
    } else {
        *array::<i8, 64>::index(prepare_opt, 0) = 0;
        *array::<i8, 64>::index(optimize_call, 0) = 0;
    }
    sn_print_f(<span<i8>>::from_array::<array<i8, 512>, 512>(script), c"function %s() {\n  var n = 0;\n  var m = 20;\n  while (m > 1) {\n    m--;\n    n += m * m * m;\n  }\n}\n%s%s();\n%s%s();\n".as_ptr(), rt::va!(func_name, array::<i8, 64>::data(prepare_opt), func_name, array::<i8, 64>::data(optimize_call), func_name));
    compile_run_str(array::<i8, 512>::data(script));
    let func = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&get_function(
            LocalContext::local(env),
            func_name,
        ))),
    );
    check!(!JSFunction::shared(func.arrow().arrow().arrow()).base.is_null(), c"!func->shared().is_null()");
    check!(
        !SharedFunctionInfo::abstract_code(JSFunction::shared(func.arrow().arrow().arrow()).arrow(), isolate)
            .base
            .is_null(),
        c"!func->shared()->abstract_code(isolate).is_null()"
    );
    check!(
        !optimize
            || JSFunction::has_attached_optimized_code(
                func.arrow().arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate)
            )
            || !Isolate::use_optimizer(isolate),
        c"!optimize || func->HasAttachedOptimizedCode(isolate) || !isolate->use_optimizer()"
    );
    let code = DirectHandle::<AbstractCode>::with_object(
        JSFunction::abstract_code(func.arrow().arrow().arrow(), isolate),
        isolate,
    );
    check!(!code.deref().base.is_null(), c"!(*code).is_null()");
    let code_address = AbstractCode::instruction_start(code.arrow().arrow().arrow());
    let _cmp = cmp_ne_impl_usize(code_address, NULL_ADDRESS);
    rt::check!(_cmp, v8_fatal, c"code_address != kNullAddress");
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::construct(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p as *mut ProfilerEventsProcessor;
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging,
            profiles,
            symbolizer,
            processor,
            code_observer
        )
    );
    let id: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilingOptions::construct(
            t.p(),
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::<Context>::new(),
            CpuProfileSource::Unspecified,
        );
        CpuProfilesCollection::start_profiling(
            profiles,
            std::ptr::null::<i8>(),
            t.live(),
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    // TODO(delphick): Stop using the CpuProfiler internals here: This forces
    // log_compiled_functions so that source positions are collected everywhere.
    // This would normally happen automatically with CpuProfiler::start_profiling
    // but doesn't because it's constructed with a symbolizer and a processor.
    V8FileLogger::log_compiled_functions(Isolate::v8_file_logger(isolate), true);
    check!(Thread::start(processor as *mut Thread), c"processor->Start()");
    rt::object!(
        profiler_listener = ProfilerListener::construct(
            isolate,
            if processor.is_null() {
                std::ptr::null_mut::<CodeEventObserver>()
            } else {
                &raw mut (*processor).base_code_event_observer
            },
            ProfilerCodeObserver::code_entries(code_observer),
            ProfilerCodeObserver::weak_code_registry(code_observer),
            CpuProfilingNamingMode::DebugNaming
        )
    );
    // Enqueue code creation events.
    let str_ = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        factory as *mut FactoryBase<Factory>,
        func_name,
        AllocationType::Young,
    ));
    let line: i32 = 1;
    let column: i32 = 1;
    ProfilerListener::code_create_event_shared_function_info_with_line(
        profiler_listener,
        CodeTag::Function,
        code,
        direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            JSFunction::shared(func.arrow().arrow().arrow()),
            isolate,
        ),
        DirectHandle::<Name>::from_direct_handle(str_),
        line,
        column,
    );
    // Enqueue a tick event to enable code events processing.
    enqueue_tick_sample_event(processor, code_address, NULL_ADDRESS, NULL_ADDRESS);
    ProfilerEventsProcessor::stop_synchronously(processor);
    let profile = CpuProfilesCollection::stop_profiling(profiles, id);
    check_2!(profile, c"profile");
    // Check the state of the symbolizer.
    let func_entry = InstructionStreamMap::find_entry(
        Symbolizer::instruction_stream_map(symbolizer),
        code_address,
        std::ptr::null_mut::<usize>(),
    );
    check_2!(func_entry, c"func_entry");
    check_eq!(0, strcmp(func_name, CodeEntry::name(func_entry)), c"0 == strcmp(func_name, func_entry->name())");
    let line_info = CodeEntry::line_info(func_entry);
    check_2!(line_info, c"line_info");
    let _cmp = cmp_ne_impl_i32(
        CpuProfileNode::NO_LINE_NUMBER_INFO,
        SourcePositionTable::get_source_line_number(line_info, 100),
    );
    rt::check!(_cmp, v8_fatal, c"v8::CpuProfileNode::kNoLineNumberInfo != line_info->GetSourceLineNumber(100)");
    // Check the hit source lines using V8 Public APIs.
    let tree = CpuProfile::top_down(profile);
    let root = ProfileTree::root(tree);
    check_2!(root, c"root");
    let func_node = ProfileNode::find_child(
        root,
        func_entry,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(func_node, c"func_node");
    // Add 10 faked ticks to source position #5:1.
    let hit_line: i32 = 5;
    let hit_col: i32 = 1;
    let hit_count: i32 = 10;
    for _ in 0..hit_count {
        ProfileNode::increment_line_and_column_ticks(func_node, LineAndColumn { line: hit_line, column: hit_col });
    }
    let line_count = ProfileNode::get_hit_line_count(func_node);
    // Expect two hit source lines - #1 and #5.
    let _cmp = cmp_eq_impl_3(2, line_count);
    rt::check!(_cmp, v8_fatal, c"2u == line_count");
    let mut entries = rt::room!(UniqueArray<LineTick>);
    <UniqueArray<LineTick>>::new_for_overwrite(&raw mut entries, line_count as usize);
    let _entries = rt::guard(&raw mut entries);
    check!(
        ProfileNode::get_line_ticks(func_node, <UniqueArray<LineTick>>::index(&raw const entries, 0), line_count),
        c"func_node->GetLineTicks(&entries[0], line_count)"
    );
    let mut value: i32 = 0;
    for i in 0..<UniqueArray<LineTick>>::size(&raw const entries) {
        if (*<UniqueArray<LineTick>>::index(&raw const entries, i)).line == hit_line
            && (*<UniqueArray<LineTick>>::index(&raw const entries, i)).column == hit_col
        {
            value = (*<UniqueArray<LineTick>>::index(&raw const entries, i)).hit_count as i32;
            break;
        }
    }
    check_eq!(hit_count, value, c"hit_count == value");
}

pub unsafe fn test_tick_lines_baseline() { tick_lines(false); }

pub static REGISTER_TEST_TICK_LINES_BASELINE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tick_lines_baseline() {
    CcTest::construct(
        REGISTER_TEST_TICK_LINES_BASELINE.p(),
        Some(test_tick_lines_baseline),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"TickLinesBaseline".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TICK_LINES_BASELINE.p());
}

pub unsafe fn test_tick_lines_optimized() { tick_lines(true); }

pub static REGISTER_TEST_TICK_LINES_OPTIMIZED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tick_lines_optimized() {
    CcTest::construct(
        REGISTER_TEST_TICK_LINES_OPTIMIZED.p(),
        Some(test_tick_lines_optimized),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"TickLinesOptimized".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TICK_LINES_OPTIMIZED.p());
}

pub static CALL_FUNCTION_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction bar(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 100; ++i)\n      bar.call(this, 1000);\n  } while (Date.now() - start < duration);\n}".as_ptr());

/// Test that if we sampled thread when it was inside FunctionCall builtin then
/// its caller frame will be '(unresolved function)' as we have no reliable way
/// to resolve it.
///
/// [Top down]:
///    96     0   (root) [-1] #1
///     1     1    (garbage collector) [-1] #4
///     5     0    (unresolved function) [-1] #5
///     5     5      call [-1] #6
///    71    70    start [-1] #3
///     1     1      bar [-1] #7
///    19    19    (program) [-1] #2
pub unsafe fn test_function_call_sample() {
    // Skip test if concurrent sparkplug is enabled. The test becomes flaky,
    // since it requires a precise trace.
    if (*V8_FLAGS.p()).concurrent_sparkplug.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    // Collect garbage that might have be generated while installing
    // extensions.
    invoke_major_gc(CcTest::heap());
    compile_run_str(*CALL_FUNCTION_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let duration_ms: i32 = 100;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(LocalContext::isolate(env), duration_ms))];
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"bar".as_ptr());
    let unresolved_node = find_child_context(LocalContext::local(env), root, *UNRESOLVED_FUNCTION_NAME.p());
    check!(
        unresolved_node.is_null()
            || !get_child_context(LocalContext::local(env), unresolved_node, c"call".as_ptr()).is_null(),
        c"!unresolved_node || GetChild(env.local(), unresolved_node, \"call\")"
    );
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_FUNCTION_CALL_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_function_call_sample() {
    CcTest::construct(
        REGISTER_TEST_FUNCTION_CALL_SAMPLE.p(),
        Some(test_function_call_sample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FunctionCallSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FUNCTION_CALL_SAMPLE.p());
}

pub static FUNCTION_APPLY_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(test);\n%NeverOptimizeFunction(start);\nfunction bar() {\n  CollectSample();\n}\nfunction test() {\n  bar.apply(this);\n}\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 100; ++i) test();\n  } while (Date.now() - start < duration);\n}".as_ptr());

/// [Top down]:
///    94     0   (root) [-1] #0 1
///     2     2    (garbage collector) [-1] #0 7
///    82    49    start [-1] #16 3
///     1     0      (unresolved function) [-1] #0 8
///     1     1        apply [-1] #0 9
///    32    21      test [-1] #16 4
///     2     2        bar [-1] #16 6
///    10    10    (program) [-1] #0 2
pub unsafe fn test_function_apply_sample() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*FUNCTION_APPLY_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    let test_node = get_child_context(LocalContext::local(env), start_node, c"test".as_ptr());
    get_child_context(LocalContext::local(env), test_node, c"bar".as_ptr());
    let unresolved_node = find_child_context(LocalContext::local(env), start_node, *UNRESOLVED_FUNCTION_NAME.p());
    check!(
        unresolved_node.is_null()
            || !get_child_context(LocalContext::local(env), unresolved_node, c"apply".as_ptr()).is_null(),
        c"!unresolved_node || GetChild(env.local(), unresolved_node, \"apply\")"
    );
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_FUNCTION_APPLY_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_function_apply_sample() {
    CcTest::construct(
        REGISTER_TEST_FUNCTION_APPLY_SAMPLE.p(),
        Some(test_function_apply_sample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FunctionApplySample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FUNCTION_APPLY_SAMPLE.p());
}

pub static CPU_PROFILER_DEEP_STACK_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"function foo(n) {\n  if (n)\n    foo(n - 1);\n  else\n    collectSample();\n}\nfunction start() {\n  startProfiling('my_profile');\n  foo(250);\n}\n".as_ptr());

/// Check a deep stack
///
/// [Top down]:
///    0  (root) 0 #1
///    2    (program) 0 #2
///    0    start 21 #3 no reason
///    0      foo 21 #4 no reason
///    0        foo 21 #5 no reason
///                ....
///    0          foo 21 #254 no reason
pub unsafe fn test_cpu_profile_deep_stack() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    compile_run_str(*CPU_PROFILER_DEEP_STACK_TEST_SOURCE.p());
    let function = get_function(env, c"start".as_ptr());
    let profile_name = v8_str(c"my_profile".as_ptr());
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const function),
        env,
        Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const env))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let profile = CpuProfiler::stop_profiling(ProfilerHelper::profiler(&raw mut helper), profile_name);
    check_2!(profile, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    CpuProfile::print(profile as *const CpuProfile);
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let mut node = get_child_context(env, root, c"start".as_ptr());
    let mut i: i32 = 0;
    while i <= 250 {
        node = get_child_context(env, node, c"foo".as_ptr());
        i += 1;
    }
    check!(find_child_context(env, node, c"foo".as_ptr()).is_null(), c"!FindChild(env, node, \"foo\")");
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_CPU_PROFILE_DEEP_STACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profile_deep_stack() {
    CcTest::construct(
        REGISTER_TEST_CPU_PROFILE_DEEP_STACK.p(),
        Some(test_cpu_profile_deep_stack),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CpuProfileDeepStack".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILE_DEEP_STACK.p());
}

pub static JS_NATIVE_JS_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nfunction bar() {\n  foo(1000);\n}\nfunction start() {\n  CallJsFunction(bar);\n}".as_ptr());

pub unsafe fn call_js_function(info: *const FunctionCallbackInfo<Value>) {
    let function = FunctionCallbackInfo::<Value>::index(info, 0).as_function();
    let mut argv: [Local<Value>; 1] = [FunctionCallbackInfo::<Value>::index(info, 1)];
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const function),
        v8_isolate::Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
        Local::<Value>::from_local_object(FunctionCallbackInfo::<Value>::this_(info)),
        arraysize_2!(argv),
        &raw mut argv as *mut Local<Value>,
    ));
}

/// [Top down]:
///    58     0   (root) #0 1
///     2     2    (program) #0 2
///    56     1    start #16 3
///    55     0      call_js_function #0 4
///    55     1        bar #16 5
///    54    54          foo #16 6
pub unsafe fn test_js_native_js_sample() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let func_template = FunctionTemplate::make(
        CcTest::isolate(),
        Some(call_js_function),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        env,
    ));
    Function::set_name(Local::<Function>::arrow(&raw const func), v8_str(c"CallJsFunction".as_ptr()));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
        env,
        Local::<Value>::from_local(v8_str(c"CallJsFunction".as_ptr())),
        Local::<Value>::from_local_function(func),
    ));
    compile_run_str(*JS_NATIVE_JS_TEST_SOURCE.p());
    let function = get_function(env, c"start".as_ptr());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(env, root, c"start".as_ptr());
    let native_node = get_child_context(env, start_node, c"CallJsFunction".as_ptr());
    let bar_node = get_child_context(env, native_node, c"bar".as_ptr());
    get_child_context(env, bar_node, c"foo".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_JS_NATIVE_JS_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_native_js_sample() {
    CcTest::construct(
        REGISTER_TEST_JS_NATIVE_JS_SAMPLE.p(),
        Some(test_js_native_js_sample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"JsNativeJsSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_NATIVE_JS_SAMPLE.p());
}

pub static JS_NATIVE_JS_RUNTIME_JS_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nvar bound = foo.bind(this);\nfunction bar() {\n  bound(1000);\n}\nfunction start() {\n  CallJsFunction(bar);\n}".as_ptr());

/// [Top down]:
///    57     0   (root) #0 1
///    55     1    start #16 3
///    54     0      call_js_function #0 4
///    54     3        bar #16 5
///    51    51          foo #16 6
///     2     2    (program) #0 2
pub unsafe fn test_js_native_js_runtime_js_sample() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let func_template = FunctionTemplate::make(
        CcTest::isolate(),
        Some(call_js_function),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        env,
    ));
    Function::set_name(Local::<Function>::arrow(&raw const func), v8_str(c"CallJsFunction".as_ptr()));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
        env,
        Local::<Value>::from_local(v8_str(c"CallJsFunction".as_ptr())),
        Local::<Value>::from_local_function(func),
    ));
    compile_run_str(*JS_NATIVE_JS_RUNTIME_JS_TEST_SOURCE.p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let function = get_function(env, c"start".as_ptr());
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(env, root, c"start".as_ptr());
    let native_node = get_child_context(env, start_node, c"CallJsFunction".as_ptr());
    let bar_node = get_child_context(env, native_node, c"bar".as_ptr());
    get_child_context(env, bar_node, c"foo".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_native_js_runtime_js_sample() {
    CcTest::construct(
        REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE.p(),
        Some(test_js_native_js_runtime_js_sample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"JsNativeJsRuntimeJsSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE.p());
}

pub unsafe fn call_js_function2(info: *const FunctionCallbackInfo<Value>) {
    OS::print(c"In CallJsFunction2\n".as_ptr(), rt::va!());
    call_js_function(info);
}

pub static JS_NATIVE1_JS_NATIVE2_JS_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo() {\n  var s = 0;\n  for (var i = 0; i < 1000; i++) s += i * i * i;\n  return s;\n}\nfunction bar() {\n  CallJsFunction2(foo);\n}\nfunction start() {\n  CallJsFunction1(bar);\n}".as_ptr());

/// [Top down]:
///    57     0   (root) #0 1
///    55     1    start #16 3
///    54     0      CallJsFunction1 #0 4
///    54     0        bar #16 5
///    54     0          call_js_function2 #0 6
///    54    54            foo #16 7
///     2     2    (program) #0 2
pub unsafe fn test_js_native1_js_native2_js_sample() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let func1 = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&FunctionTemplate::make(
            CcTest::isolate(),
            Some(call_js_function),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        env,
    ));
    Function::set_name(Local::<Function>::arrow(&raw const func1), v8_str(c"CallJsFunction1".as_ptr()));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
        env,
        Local::<Value>::from_local(v8_str(c"CallJsFunction1".as_ptr())),
        Local::<Value>::from_local_function(func1),
    ));
    let func2 = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&FunctionTemplate::make(
            CcTest::isolate(),
            Some(call_js_function2),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        env,
    ));
    Function::set_name(Local::<Function>::arrow(&raw const func2), v8_str(c"CallJsFunction2".as_ptr()));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
        env,
        Local::<Value>::from_local(v8_str(c"CallJsFunction2".as_ptr())),
        Local::<Value>::from_local_function(func2),
    ));
    compile_run_str(*JS_NATIVE1_JS_NATIVE2_JS_TEST_SOURCE.p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let function = get_function(env, c"start".as_ptr());
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(env, root, c"start".as_ptr());
    let native_node1 = get_child_context(env, start_node, c"CallJsFunction1".as_ptr());
    let bar_node = get_child_context(env, native_node1, c"bar".as_ptr());
    let native_node2 = get_child_context(env, bar_node, c"CallJsFunction2".as_ptr());
    get_child_context(env, native_node2, c"foo".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_JS_NATIVE1_JS_NATIVE2_JS_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_native1_js_native2_js_sample() {
    CcTest::construct(
        REGISTER_TEST_JS_NATIVE1_JS_NATIVE2_JS_SAMPLE.p(),
        Some(test_js_native1_js_native2_js_sample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"JsNative1JsNative2JsSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_NATIVE1_JS_NATIVE2_JS_SAMPLE.p());
}

pub static JS_FORCE_COLLECT_SAMPLE_SOURCE: rt::Global<*const i8> =
    rt::Global::new(c"function start() {\n  CollectSample();\n}".as_ptr());

pub unsafe fn test_collect_sample_api() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    install_collect_sample_function(env);
    compile_run_str(*JS_FORCE_COLLECT_SAMPLE_SOURCE.p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let function = get_function(env, c"start".as_ptr());
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(env, root, c"start".as_ptr());
    check_le_2!(1, CpuProfileNode::get_children_count(start_node), c"1 <= start_node->GetChildrenCount()");
    get_child_context(env, start_node, c"CollectSample".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_COLLECT_SAMPLE_API: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_sample_api() {
    CcTest::construct(
        REGISTER_TEST_COLLECT_SAMPLE_API.p(),
        Some(test_collect_sample_api),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectSampleAPI".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_SAMPLE_API.p());
}

pub static JS_NATIVE_JS_RUNTIME_MULTIPLE_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo() {\n  return Math.sin(Math.random());\n}\nvar bound = foo.bind(this);\nfunction bar() {\n  return bound();\n}\nfunction start() {\n  startProfiling('my_profile');\n  var startTime = Date.now();\n  do {\n    CallJsFunction(bar);\n  } while (Date.now() - startTime < 200);\n}".as_ptr());

/// The test check multiple entrances/exits between JS and native code.
///
/// [Top down]:
///    (root) #0 1
///      start #16 3
///        call_js_function #0 4
///          bar #16 5
///            foo #16 6
///      (program) #0 2
pub unsafe fn test_js_native_js_runtime_js_sample_multiple() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let func_template = FunctionTemplate::make(
        CcTest::isolate(),
        Some(call_js_function),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const func_template),
        env,
    ));
    Function::set_name(Local::<Function>::arrow(&raw const func), v8_str(c"CallJsFunction".as_ptr()));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const env))),
        env,
        Local::<Value>::from_local(v8_str(c"CallJsFunction".as_ptr())),
        Local::<Value>::from_local_function(func),
    ));
    compile_run_str(*JS_NATIVE_JS_RUNTIME_MULTIPLE_TEST_SOURCE.p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let function = get_function(env, c"start".as_ptr());
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        500,
        500,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(env, root, c"start".as_ptr());
    let native_node = get_child_context(env, start_node, c"CallJsFunction".as_ptr());
    let bar_node = get_child_context(env, native_node, c"bar".as_ptr());
    get_child_context(env, bar_node, c"foo".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE_MULTIPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_native_js_runtime_js_sample_multiple() {
    CcTest::construct(
        REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE_MULTIPLE.p(),
        Some(test_js_native_js_runtime_js_sample_multiple),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"JsNativeJsRuntimeJsSampleMultiple".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE_MULTIPLE.p());
}

pub static INLINING_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"var finish = false;\nfunction action(n) {\n  var s = 0;\n  for (var i = 0; i < n; ++i) s += i*i*i;\n  if (finish)\n    startProfiling('my_profile');\n  return s;\n}\nfunction level3() { return action(100); }\nfunction level2() { return level3() * 2; }\nfunction level1() { return level2(); }\nfunction start() {\n  var n = 100;\n  while (--n)\n    level1();\n  finish = true;\n  level1();\n}%PrepareFunctionForOptimization(level1);\n%PrepareFunctionForOptimization(level2);\n%PrepareFunctionForOptimization(level3);\n%NeverOptimizeFunction(action);\n%NeverOptimizeFunction(start);\nlevel1();\n%OptimizeFunctionOnNextCall(level1);\n%OptimizeFunctionOnNextCall(level2);\n%OptimizeFunctionOnNextCall(level3);\n".as_ptr());

/// The test check multiple entrances/exits between JS and native code.
///
/// [Top down]:
///    (root) #0 1
///      start #16 3
///        level1 #0 4
///          level2 #16 5
///            level3 #16 6
///              action #16 7
///      (program) #0 2
pub unsafe fn test_inlining() {
    if !(*V8_FLAGS.p()).turbofan.to_bool() {
        return;
    }
    if (*V8_FLAGS.p()).optimize_on_next_call_optimizes_to_maglev.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    // Ensure that source positions are collected everywhere.
    Isolate::set_is_profiling(CcTest::i_isolate(), true);
    compile_run_str(*INLINING_TEST_SOURCE.p());
    let function = get_function(env, c"start".as_ptr());
    let profile_name = v8_str(c"my_profile".as_ptr());
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const function),
        env,
        Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const env))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let profile = CpuProfiler::stop_profiling(ProfilerHelper::profiler(&raw mut helper), profile_name);
    check_2!(profile, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    CpuProfile::print(profile as *const CpuProfile);
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(env, root, c"start".as_ptr());
    let level1_node = get_child_context(env, start_node, c"level1".as_ptr());
    let level2_node = get_child_context(env, level1_node, c"level2".as_ptr());
    let level3_node = get_child_context(env, level2_node, c"level3".as_ptr());
    get_child_context(env, level3_node, c"action".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_inlining() {
    CcTest::construct(
        REGISTER_TEST_INLINING.p(),
        Some(test_inlining),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Inlining".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INLINING.p());
}

pub static INLINING_TOP_LEVEL_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"function action(n = 100) {\n  var s = 0;\n  for (var i = 0; i < n; ++i) s += i*i*i;\n  collectSample();\n  return s;\n}\nfunction proxy() { return action(10); }\nfunction start() {\n  proxy();\n}%PrepareFunctionForOptimization(action);\n%PrepareFunctionForOptimization(proxy);\n%PrepareFunctionForOptimization(start);\nstart();\n%OptimizeFunctionOnNextCall(action);\n%OptimizeFunctionOnNextCall(proxy);\n%OptimizeFunctionOnNextCall(start);\n".as_ptr());

/// https://issues.chromium.org/issues/436562902
/// The test checks that the inlined stack for an optimized frame (start)
/// at the top of the stack is restored correctly
///
/// [Top down]:
///     0  (root):0:0 3 0 #1
///     0    start:7:15 0 4 #4
///     0      proxy:6:15 0 4 #5
///    10        action:1:16 0 4 #6
///    23    (program):0:0 3 0 #3
///     0    (idle):0:0 3 0 #2
pub unsafe fn test_inlining_top_level() {
    if !(*V8_FLAGS.p()).turbofan.to_bool() {
        return;
    }
    if (*V8_FLAGS.p()).optimize_on_next_call_optimizes_to_maglev.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    // Ensure that source positions are collected everywhere.
    Isolate::set_is_profiling(CcTest::i_isolate(), true);
    compile_run_str(*INLINING_TOP_LEVEL_TEST_SOURCE.p());
    let function = get_function(env, c"start".as_ptr());
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(env, root, c"start".as_ptr());
    let proxy_node = get_child_context(env, start_node, c"proxy".as_ptr());
    get_child_context(env, proxy_node, c"action".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_INLINING_TOP_LEVEL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_inlining_top_level() {
    CcTest::construct(
        REGISTER_TEST_INLINING_TOP_LEVEL.p(),
        Some(test_inlining_top_level),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"InliningTopLevel".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INLINING_TOP_LEVEL.p());
}

pub static INLINING_TEST_SOURCE2: rt::Global<*const i8> = rt::Global::new(c"\n    function action(n) {\n      var s = 0;\n      for (var i = 0; i < n; ++i) s += i*i*i;\n      return s;\n    }\n    function level4() {\n      action(100);\n      return action(100);\n    }\n    function level3() {\n      const a = level4();\n      const b = level4();\n      return a + b * 1.1;\n    }\n    function level2() {\n      return level3() * 2;\n    }\n    function level1() {\n      action(1);\n      action(200);\n      action(1);\n      return level2();\n    }\n    function start(n) {\n      while (--n)\n        level1();\n    };\n    %NeverOptimizeFunction(action);\n    %NeverOptimizeFunction(start);\n    %PrepareFunctionForOptimization(level1);\n    %PrepareFunctionForOptimization(level2);\n    %PrepareFunctionForOptimization(level3);\n    %PrepareFunctionForOptimization(level4);\n    level1();\n    level1();\n    %OptimizeFunctionOnNextCall(level1);\n    %OptimizeFunctionOnNextCall(level2);\n    %OptimizeFunctionOnNextCall(level3);\n    %OptimizeFunctionOnNextCall(level4);\n    level1();\n  ".as_ptr());

/// [Top down]:
///     0  (root):0 0 #1
///    13    start:34 6 #3
///              bailed out due to 'Optimization is always disabled'
///    19      level1:36 6 #4
///    16        action:29 6 #14
///                  bailed out due to 'Optimization is always disabled'
///  2748        action:30 6 #10
///                  bailed out due to 'Optimization is always disabled'
///    18        action:31 6 #15
///                  bailed out due to 'Optimization is always disabled'
///     0        level2:32 6 #5
///     0          level3:26 6 #6
///    12            level4:22 6 #11
///  1315              action:17 6 #13
///                        bailed out due to 'Optimization is always disabled'
///  1324              action:18 6 #12
///                        bailed out due to 'Optimization is always disabled'
///    16            level4:21 6 #7
///  1268              action:17 6 #9
///                        bailed out due to 'Optimization is always disabled'
///  1322              action:18 6 #8
///                        bailed out due to 'Optimization is always disabled'
///     2    (program):0 0 #2
pub unsafe fn test_inlining2() {
    if !(*V8_FLAGS.p()).turbofan.to_bool() {
        return;
    }
    if (*V8_FLAGS.p()).optimize_on_next_call_optimizes_to_maglev.to_bool() {
        return;
    }
    // Skip test if concurrent sparkplug is enabled. The test becomes flaky,
    // since it requires a precise trace.
    if (*V8_FLAGS.p()).concurrent_sparkplug.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    CpuProfiler::use_detailed_source_positions_for_profiling(isolate);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    compile_run_str(*INLINING_TEST_SOURCE2.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(LocalContext::isolate(env), 20))];
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        MIN_SAMPLES,
        MIN_EXT_SAMPLES,
        CpuProfilingMode::CallerLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    check_2!(profile, c"profile");
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    let mut l421_a17: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"level2".as_ptr(), line_number: 23 },
        NameLinePair { name: c"level3".as_ptr(), line_number: 17 },
        NameLinePair { name: c"level4".as_ptr(), line_number: 12 },
        NameLinePair { name: c"action".as_ptr(), line_number: 8 },
    ];
    check_branch(start_node, &raw mut l421_a17 as *mut NameLinePair, arraysize_2!(l421_a17));
    let mut l422_a17: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"level2".as_ptr(), line_number: 23 },
        NameLinePair { name: c"level3".as_ptr(), line_number: 17 },
        NameLinePair { name: c"level4".as_ptr(), line_number: 13 },
        NameLinePair { name: c"action".as_ptr(), line_number: 8 },
    ];
    check_branch(start_node, &raw mut l422_a17 as *mut NameLinePair, arraysize_2!(l422_a17));
    let mut l421_a18: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"level2".as_ptr(), line_number: 23 },
        NameLinePair { name: c"level3".as_ptr(), line_number: 17 },
        NameLinePair { name: c"level4".as_ptr(), line_number: 12 },
        NameLinePair { name: c"action".as_ptr(), line_number: 9 },
    ];
    check_branch(start_node, &raw mut l421_a18 as *mut NameLinePair, arraysize_2!(l421_a18));
    let mut l422_a18: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"level2".as_ptr(), line_number: 23 },
        NameLinePair { name: c"level3".as_ptr(), line_number: 17 },
        NameLinePair { name: c"level4".as_ptr(), line_number: 13 },
        NameLinePair { name: c"action".as_ptr(), line_number: 9 },
    ];
    check_branch(start_node, &raw mut l422_a18 as *mut NameLinePair, arraysize_2!(l422_a18));
    let mut action_direct: [NameLinePair; 2] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"action".as_ptr(), line_number: 21 },
    ];
    check_branch(start_node, &raw mut action_direct as *mut NameLinePair, arraysize_2!(action_direct));
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_INLINING2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_inlining2() {
    CcTest::construct(
        REGISTER_TEST_INLINING2.p(),
        Some(test_inlining2),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Inlining2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INLINING2.p());
}

pub const MIN_SAMPLES: u32 = 4000;

pub const MIN_EXT_SAMPLES: u32 = 0;

pub static CROSS_SCRIPT_SOURCE_A: rt::Global<*const i8> = rt::Global::new(c"\n\n\n\n\n\n    %NeverOptimizeFunction(action);\n    function action(n) {\n      var s = 0;\n      for (var i = 0; i < n; ++i) s += i*i*i;\n      return s;\n    }\n    function level1() {\n      const a = action(1);\n      const b = action(200);\n      const c = action(1);\n      return a + b + c;\n    }\n  ".as_ptr());

pub static CROSS_SCRIPT_SOURCE_B: rt::Global<*const i8> = rt::Global::new(c"\n    %PrepareFunctionForOptimization(start);\n    %PrepareFunctionForOptimization(level1);\n    start(1);\n    start(1);\n    %OptimizeFunctionOnNextCall(start);\n    %OptimizeFunctionOnNextCall(level1);\n    start(1);\n    function start(n) {\n      while (--n)\n        level1();\n    };\n  ".as_ptr());

pub unsafe fn test_cross_script_inlining_caller_line_numbers() {
    // Skip test if concurrent sparkplug is enabled. The test becomes flaky,
    // since it requires a precise trace.
    if (*V8_FLAGS.p()).concurrent_sparkplug.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    CpuProfiler::use_detailed_source_positions_for_profiling(isolate);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let script_a = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_A.p(), c"script_a".as_ptr(), false);
    let script_b = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_B.p(), c"script_b".as_ptr(), false);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script_a),
        LocalContext::local(env),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script_b),
        LocalContext::local(env),
    ));
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(LocalContext::isolate(env), 10))];
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS_MIN_SAMPLES,
        TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS_MIN_EXT_SAMPLES,
        CpuProfilingMode::CallerLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    check_2!(profile, c"profile");
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    check_eq!(
        0,
        strcmp(c"script_b".as_ptr(), CpuProfileNode::get_script_resource_name_str(start_node)),
        c"0 == strcmp(\"script_b\", start_node->GetScriptResourceNameStr())"
    );
    let mut l19_a10: [NameLinePair; 2] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 11 },
        NameLinePair { name: c"action".as_ptr(), line_number: 15 },
    ];
    check_branch(start_node, &raw mut l19_a10 as *mut NameLinePair, arraysize_2!(l19_a10));
    let level1_node = get_child_context(LocalContext::local(env), start_node, c"level1".as_ptr());
    check_eq!(
        0,
        strcmp(c"script_a".as_ptr(), CpuProfileNode::get_script_resource_name_str(level1_node)),
        c"0 == strcmp(\"script_a\", level1_node->GetScriptResourceNameStr())"
    );
    let action_node = get_child_context(LocalContext::local(env), level1_node, c"action".as_ptr());
    check_eq!(
        0,
        strcmp(c"script_a".as_ptr(), CpuProfileNode::get_script_resource_name_str(action_node)),
        c"0 == strcmp(\"script_a\", action_node->GetScriptResourceNameStr())"
    );
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cross_script_inlining_caller_line_numbers() {
    CcTest::construct(
        REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS.p(),
        Some(test_cross_script_inlining_caller_line_numbers),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CrossScriptInliningCallerLineNumbers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS.p());
}

pub const TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS_MIN_SAMPLES: u32 = 1000;

pub const TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS_MIN_EXT_SAMPLES: u32 = 0;

pub static CROSS_SCRIPT_SOURCE_C: rt::Global<*const i8> = rt::Global::new(c"\n    function level3() {\n      const a = action(1);\n      const b = action(100);\n      const c = action(1);\n      return a + b + c;\n    }\n    %NeverOptimizeFunction(action);\n    function action(n) {\n      CollectSample();\n      return n;\n    }\n  ".as_ptr());

pub static CROSS_SCRIPT_SOURCE_D: rt::Global<*const i8> = rt::Global::new(
    c"\n    function level2() {\n      const p = level3();\n      const q = level3();\n      return p + q;\n    }\n  "
        .as_ptr(),
);

pub static CROSS_SCRIPT_SOURCE_E: rt::Global<*const i8> =
    rt::Global::new(c"\n    function level1() {\n      return level2() + 1000;\n    }\n  ".as_ptr());

pub static CROSS_SCRIPT_SOURCE_F: rt::Global<*const i8> = rt::Global::new(c"\n    %PrepareFunctionForOptimization(start);\n    %PrepareFunctionForOptimization(level1);\n    %PrepareFunctionForOptimization(level2);\n    %PrepareFunctionForOptimization(level3);\n    start(1);\n    start(1);\n    %OptimizeFunctionOnNextCall(start);\n    %OptimizeFunctionOnNextCall(level1);\n    %OptimizeFunctionOnNextCall(level2);\n    %OptimizeFunctionOnNextCall(level3);\n    start(1);\n    function start(n) {\n      while (--n)\n        level1();\n    };\n  ".as_ptr());

pub unsafe fn test_cross_script_inlining_caller_line_numbers2() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(LocalContext::local(env));
    let script_c = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_C.p(), c"script_c".as_ptr(), false);
    let script_d = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_D.p(), c"script_d".as_ptr(), false);
    let script_e = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_E.p(), c"script_e".as_ptr(), false);
    let script_f = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_F.p(), c"script_f".as_ptr(), false);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script_c),
        LocalContext::local(env),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script_d),
        LocalContext::local(env),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script_e),
        LocalContext::local(env),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script_f),
        LocalContext::local(env),
    ));
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(LocalContext::isolate(env), 10))];
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2_MIN_SAMPLES,
        TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2_MIN_EXT_SAMPLES,
        CpuProfilingMode::CallerLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    check_2!(profile, c"profile");
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    check_eq!(
        0,
        strcmp(c"script_f".as_ptr(), CpuProfileNode::get_script_resource_name_str(start_node)),
        c"0 == strcmp(\"script_f\", start_node->GetScriptResourceNameStr())"
    );
    let level1_node = get_child_context(LocalContext::local(env), start_node, c"level1".as_ptr());
    check_eq!(
        0,
        strcmp(c"script_e".as_ptr(), CpuProfileNode::get_script_resource_name_str(level1_node)),
        c"0 == strcmp(\"script_e\", level1_node->GetScriptResourceNameStr())"
    );
    let level2_node = get_child_context(LocalContext::local(env), level1_node, c"level2".as_ptr());
    check_eq!(
        0,
        strcmp(c"script_d".as_ptr(), CpuProfileNode::get_script_resource_name_str(level2_node)),
        c"0 == strcmp(\"script_d\", level2_node->GetScriptResourceNameStr())"
    );
    let level3_node = get_child_context(LocalContext::local(env), level2_node, c"level3".as_ptr());
    check_eq!(
        0,
        strcmp(c"script_c".as_ptr(), CpuProfileNode::get_script_resource_name_str(level3_node)),
        c"0 == strcmp(\"script_c\", level3_node->GetScriptResourceNameStr())"
    );
    let action_node = get_child_context(LocalContext::local(env), level3_node, c"action".as_ptr());
    check_eq!(
        0,
        strcmp(c"script_c".as_ptr(), CpuProfileNode::get_script_resource_name_str(action_node)),
        c"0 == strcmp(\"script_c\", action_node->GetScriptResourceNameStr())"
    );
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cross_script_inlining_caller_line_numbers2() {
    CcTest::construct(
        REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2.p(),
        Some(test_cross_script_inlining_caller_line_numbers2),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CrossScriptInliningCallerLineNumbers2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2.p());
}

pub const TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2_MIN_SAMPLES: u32 = 0;

pub const TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2_MIN_EXT_SAMPLES: u32 = 0;

/// [Top down]:
///     0   (root) #0 1
///     2    (program) #0 2
///     3    (idle) #0 3
pub unsafe fn test_idle_time() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    let profile_name = v8_str(c"my_profile".as_ptr());
    CpuProfiler::start_profiling(cpu_profiler, profile_name, false);
    let isolate = CcTest::i_isolate();
    let processor = cpu_profiler::CpuProfiler::processor(cpu_profiler as *const cpu_profiler::CpuProfiler);
    ProfilerEventsProcessor::add_current_stack(processor, true, optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT));
    Isolate::set_idle(isolate, true);
    for _ in 0..3i32 {
        ProfilerEventsProcessor::add_current_stack(
            processor,
            true,
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
        );
    }
    Isolate::set_idle(isolate, false);
    ProfilerEventsProcessor::add_current_stack(processor, true, optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT));
    let profile = CpuProfiler::stop_profiling(cpu_profiler, profile_name);
    check_2!(profile, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    CpuProfile::print(profile as *const CpuProfile);
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let program_node = get_child_context(LocalContext::local(env), root, *PROGRAM_ENTRY_NAME.p());
    check_eq!(0, CpuProfileNode::get_children_count(program_node), c"0 == program_node->GetChildrenCount()");
    check_ge_3!(CpuProfileNode::get_hit_count(program_node), 1, c"program_node->GetHitCount() >= 1u");
    let idle_node = get_child_context(LocalContext::local(env), root, *IDLE_ENTRY_NAME.p());
    check_eq!(0, CpuProfileNode::get_children_count(idle_node), c"0 == idle_node->GetChildrenCount()");
    check_ge_3!(CpuProfileNode::get_hit_count(idle_node), 4, c"idle_node->GetHitCount() >= 4u");
    v8_profiler::CpuProfile::delete(profile);
    CpuProfiler::dispose(cpu_profiler);
}

pub static REGISTER_TEST_IDLE_TIME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_idle_time() {
    CcTest::construct(
        REGISTER_TEST_IDLE_TIME.p(),
        Some(test_idle_time),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"IdleTime".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IDLE_TIME.p());
}

pub unsafe fn check_function_details(
    isolate: *mut v8_isolate::Isolate,
    node: *const CpuProfileNode,
    name: *const i8,
    script_name: *const i8,
    is_shared_cross_origin: bool,
    script_id: i32,
    line: i32,
    column: i32,
    parent: *const CpuProfileNode,
) {
    let context = v8_isolate::Isolate::get_current_context(isolate);
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<v8_primitive::String>::arrow(&v8_str(name)) as *const Value,
            context,
            Local::<Value>::from_local(CpuProfileNode::get_function_name(node))
        )),
        c"v8_str(name)->Equals(context, node->GetFunctionName()).FromJust()"
    );
    check_eq!(
        0,
        strcmp(name, CpuProfileNode::get_function_name_str(node)),
        c"0 == strcmp(name, node->GetFunctionNameStr())"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<v8_primitive::String>::arrow(&v8_str(script_name)) as *const Value,
            context,
            Local::<Value>::from_local(CpuProfileNode::get_script_resource_name(node))
        )),
        c"v8_str(script_name) ->Equals(context, node->GetScriptResourceName()) .FromJust()"
    );
    check_eq!(
        0,
        strcmp(script_name, CpuProfileNode::get_script_resource_name_str(node)),
        c"0 == strcmp(script_name, node->GetScriptResourceNameStr())"
    );
    check_eq!(script_id, CpuProfileNode::get_script_id(node), c"script_id == node->GetScriptId()");
    check_eq!(line, CpuProfileNode::get_line_number(node), c"line == node->GetLineNumber()");
    check_eq!(column, CpuProfileNode::get_column_number(node), c"column == node->GetColumnNumber()");
    let _cmp = cmp_eq_impl_ptr_ptr_4::<CpuProfileNode>(parent, CpuProfileNode::get_parent(node));
    rt::check!(_cmp, v8_fatal, c"parent == node->GetParent()");
    let _cmp = cmp_eq_impl_source_type(CpuProfileNodeSourceType::Script, CpuProfileNode::get_source_type(node));
    rt::check!(_cmp, v8_fatal, c"v8::CpuProfileNode::kScript == node->GetSourceType()");
}

pub unsafe fn test_function_details() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let _helper = rt::scoped(ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let script_a = compile_with_origin_str_str(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n    function foo\n() { bar(); }\n function bar() { startProfiling(); }\n".as_ptr(), c"script_a".as_ptr(), false);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script_a), env));
    let script_b = compile_with_origin_str_str(
        c"%NeverOptimizeFunction(baz);\n\n   function baz() { foo(); }\n\n\nbaz();\nstopProfiling();\n".as_ptr(),
        c"script_b".as_ptr(),
        true,
    );
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script_b), env));
    let profile = *LAST_PROFILE.p() as *const v8_profiler::CpuProfile;
    CpuProfile::print(profile as *const CpuProfile);
    // The tree should look like this:
    //  0  (root):0 3 0 #1
    //  0    :0 0 5 #2 script_b:0
    //  0      baz:3 0 5 #3 script_b:3
    //             bailed out due to 'Optimization is always disabled'
    //  0        foo:4 0 4 #4 script_a:4
    //               bailed out due to 'Optimization is always disabled'
    //  0          bar:5 0 4 #5 script_a:5
    //                 bailed out due to 'Optimization is always disabled'
    //  0            startProfiling:0 2 0 #6
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let _cmp = cmp_eq_impl_cpu_profile_node(CpuProfileNode::get_parent(root), std::ptr::null_mut::<rt::c_void>());
    rt::check!(_cmp, v8_fatal, c"root->GetParent() == nullptr");
    let script = get_child_context(env, root, rt::EMPTY.as_ptr());
    check_function_details(
        CcTest::isolate(),
        script,
        rt::EMPTY.as_ptr(),
        c"script_b".as_ptr(),
        true,
        Script::script_id(Local::<Script>::arrow(&raw const script_b)),
        CpuProfileNode::NO_LINE_NUMBER_INFO,
        CpuProfileNode::NO_COLUMN_NUMBER_INFO,
        root,
    );
    let baz = get_child_context(env, script, c"baz".as_ptr());
    check_function_details(
        CcTest::isolate(),
        baz,
        c"baz".as_ptr(),
        c"script_b".as_ptr(),
        true,
        Script::script_id(Local::<Script>::arrow(&raw const script_b)),
        3,
        16,
        script,
    );
    let foo = get_child_context(env, baz, c"foo".as_ptr());
    check_function_details(
        CcTest::isolate(),
        foo,
        c"foo".as_ptr(),
        c"script_a".as_ptr(),
        false,
        Script::script_id(Local::<Script>::arrow(&raw const script_a)),
        4,
        1,
        baz,
    );
    let bar = get_child_context(env, foo, c"bar".as_ptr());
    check_function_details(
        CcTest::isolate(),
        bar,
        c"bar".as_ptr(),
        c"script_a".as_ptr(),
        false,
        Script::script_id(Local::<Script>::arrow(&raw const script_a)),
        5,
        14,
        foo,
    );
}

pub static REGISTER_TEST_FUNCTION_DETAILS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_function_details() {
    CcTest::construct(
        REGISTER_TEST_FUNCTION_DETAILS.p(),
        Some(test_function_details),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FunctionDetails".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FUNCTION_DETAILS.p());
}

pub unsafe fn test_function_details_inlining() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let _helper = rt::scoped(ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    // alpha is in a_script, beta in b_script. beta is
    // inlined in alpha, but it should be attributed to b_script.

    let script_b = compile_with_origin_str_str(c"function beta(k) {\n  let sum = 2;\n  for(let i = 0; i < k; i ++) {\n    sum += i;\n    sum = sum + 'a';\n  }\n  return sum;\n}\n\n".as_ptr(), c"script_b".as_ptr(), true);
    let script_a = compile_with_origin_str_str(c"function alpha(p) {\n  let res = beta(p);\n  res = res + res;\n  return res;\n}\nlet p = 2;\n\n\n// Warm up before profiling or the inlining doesn't happen.\n%PrepareFunctionForOptimization(alpha);\np = alpha(p);\np = alpha(p);\n%OptimizeFunctionOnNextCall(alpha);\np = alpha(p);\n\n\nstartProfiling();\nfor(let i = 0; i < 10000; i++) {\n  p = alpha(p);\n}\nstopProfiling();\n\n\n".as_ptr(), c"script_a".as_ptr(), false);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script_b), env));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script_a), env));
    let profile = *LAST_PROFILE.p() as *const v8_profiler::CpuProfile;
    CpuProfile::print(profile as *const CpuProfile);
    //   The tree should look like this:
    //  0  (root) 0 #1
    //  5    (program) 0 #6
    //  2     14 #2 script_a:0
    //    ;;; deopted at script_id: 14 position: 299 with reason 'Insufficient
    //    type feedback for call'.
    //  1      alpha 14 #4 script_a:1
    //  9        beta 13 #5 script_b:0
    //  0      startProfiling 0 #3

    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let _cmp = cmp_eq_impl_cpu_profile_node(CpuProfileNode::get_parent(root), std::ptr::null_mut::<rt::c_void>());
    rt::check!(_cmp, v8_fatal, c"root->GetParent() == nullptr");
    let script = get_child_context(env, root, rt::EMPTY.as_ptr());
    check_function_details(
        CcTest::isolate(),
        script,
        rt::EMPTY.as_ptr(),
        c"script_a".as_ptr(),
        false,
        Script::script_id(Local::<Script>::arrow(&raw const script_a)),
        CpuProfileNode::NO_LINE_NUMBER_INFO,
        CpuProfileNode::NO_COLUMN_NUMBER_INFO,
        root,
    );
    let alpha = find_child_context(env, script, c"alpha".as_ptr());
    // Return early if profiling didn't sample alpha.
    if alpha.is_null() {
        return;
    }
    check_function_details(
        CcTest::isolate(),
        alpha,
        c"alpha".as_ptr(),
        c"script_a".as_ptr(),
        false,
        Script::script_id(Local::<Script>::arrow(&raw const script_a)),
        1,
        15,
        script,
    );
    let beta = find_child_context(env, alpha, c"beta".as_ptr());
    if beta.is_null() {
        return;
    }
    check_function_details(
        CcTest::isolate(),
        beta,
        c"beta".as_ptr(),
        c"script_b".as_ptr(),
        true,
        Script::script_id(Local::<Script>::arrow(&raw const script_b)),
        1,
        14,
        alpha,
    );
}

pub static REGISTER_TEST_FUNCTION_DETAILS_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_function_details_inlining() {
    CcTest::construct(
        REGISTER_TEST_FUNCTION_DETAILS_INLINING.p(),
        Some(test_function_details_inlining),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FunctionDetailsInlining".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FUNCTION_DETAILS_INLINING.p());
}

pub static PRE_PROFILING_OSR_SCRIPT: rt::Global<*const i8> = rt::Global::new(c"\n    const kMinIterationDurationMs = 1;\n    function whenPass(pass, optDuration) {\n      if (pass == 5) startProfiling();\n    }\n    function hot(optDuration, deoptDuration) {\n      %PrepareFunctionForOptimization(hot);\n      for (let pass = 0; pass <= optDuration + deoptDuration; pass++) {\n        const startTime = Date.now();\n        // Let a few passes go by to ensure we have enough feeback info\n        if (pass == 3) %OptimizeOsr();\n        // Force deoptimization. %DeoptimizeNow and %DeoptimizeFunction don't\n        // doptimize OSRs.\n        if (pass == optDuration) whenPass = () => {};\n        whenPass(pass, optDuration);\n        while (Date.now() - startTime < kMinIterationDurationMs) {\n          for (let j = 0; j < 1000; j++) {\n            x = Math.random() * j;\n          }\n        }\n      }\n    }\n    function notHot(optDuration, deoptDuration) {\n      hot(optDuration, deoptDuration);\n      stopProfiling()\n    }\n  ".as_ptr());

// Testing profiling of OSR code that was OSR optimized before profiling
// started. Currently the behavior is not quite right so we're currently
// testing a deopt event being sent to the sampling thread for a function
// it knows nothing about. This deopt does mean we start getting samples
// for hot so we expect some samples, just fewer than for notHot.
//
// We should get something like:
//     0  (root):0 3 0 #1
//    12    (garbage collector):0 3 0 #5
//     5    notHot:22 0 4 #2
//    85      hot:5 0 4 #6
//     0      whenPass:2 0 4 #3
//     0        startProfiling:0 2 0 #4
//
// But currently get something like:
//     0  (root):0 3 0 #1
//    12    (garbage collector):0 3 0 #5
//    57    notHot:22 0 4 #2
//    33      hot:5 0 4 #6
//     0      whenPass:2 0 4 #3
//     0        startProfiling:0 2 0 #4

// Testing profiling of OSR code that was OSR optimized before profiling
// started. Currently the behavior is not quite right so we're currently
// testing a deopt event being sent to the sampling thread for a function
// it knows nothing about. This deopt does mean we start getting samples
// for hot so we expect some samples, just fewer than for notHot.
//
// We should get something like:
//     0  (root):0 3 0 #1
//    12    (garbage collector):0 3 0 #5
//     5    notHot:22 0 4 #2
//    85      hot:5 0 4 #6
//     0      whenPass:2 0 4 #3
//     0        startProfiling:0 2 0 #4
//
// But currently get something like:
//     0  (root):0 3 0 #1
//    12    (garbage collector):0 3 0 #5
//    57    notHot:22 0 4 #2
//    33      hot:5 0 4 #6
//     0      whenPass:2 0 4 #3
//     0        startProfiling:0 2 0 #4

pub unsafe fn test_start_profiling_after_osr() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    CpuProfiler::set_sampling_interval(ProfilerHelper::profiler(&raw mut helper), 100);
    compile_run_str(*PRE_PROFILING_OSR_SCRIPT.p());
    let function = get_function(env, c"notHot".as_ptr());
    let profiling_optimized_ms: i32 = 120;
    let profiling_deoptimized_ms: i32 = 40;
    let mut args: [Local<Value>; 2] = [
        Local::<Value>::from_local_integer(Integer::make(CcTest::isolate(), profiling_optimized_ms)),
        Local::<Value>::from_local_integer(Integer::make(CcTest::isolate(), profiling_deoptimized_ms)),
    ];
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const function),
        env,
        Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const env))),
        arraysize_2!(args),
        &raw mut args as *mut Local<Value>,
    ));
    let profile = *LAST_PROFILE.p() as *const v8_profiler::CpuProfile;
    check_2!(profile, c"profile");
    CpuProfile::print(profile as *const CpuProfile);
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let not_hot_node = get_child_context(env, root, c"notHot".as_ptr());
    get_child_context(env, not_hot_node, c"hot".as_ptr());
    // If/when OSR sampling is fixed the following CHECK_GT could/should be
    // uncommented and the node = node line deleted.
    // CHECK_GT(hotNode->get_hit_count(), notHotNode->get_hit_count());
}

pub static REGISTER_TEST_START_PROFILING_AFTER_OSR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_start_profiling_after_osr() {
    CcTest::construct(
        REGISTER_TEST_START_PROFILING_AFTER_OSR.p(),
        Some(test_start_profiling_after_osr),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"StartProfilingAfterOsr".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_START_PROFILING_AFTER_OSR.p());
}

pub unsafe fn test_dont_stop_on_finished_profile_delete() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let profiler =
        CpuProfiler::make(CcTest::isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let iprofiler = profiler as *mut cpu_profiler::CpuProfiler;
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"0 == iprofiler->GetProfilesCount()");
    let outer = v8_str(c"outer".as_ptr());
    CpuProfiler::start_profiling(profiler, outer, false);
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"0 == iprofiler->GetProfilesCount()");
    let inner = v8_str(c"inner".as_ptr());
    CpuProfiler::start_profiling(profiler, inner, false);
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"0 == iprofiler->GetProfilesCount()");
    let mut inner_profile = CpuProfiler::stop_profiling(profiler, inner);
    check_2!(inner_profile, c"inner_profile");
    check_eq!(1, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"1 == iprofiler->GetProfilesCount()");
    v8_profiler::CpuProfile::delete(inner_profile);
    inner_profile = std::ptr::null_mut::<v8_profiler::CpuProfile>();
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"0 == iprofiler->GetProfilesCount()");
    let mut outer_profile = CpuProfiler::stop_profiling(profiler, outer);
    check_2!(outer_profile, c"outer_profile");
    check_eq!(1, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"1 == iprofiler->GetProfilesCount()");
    v8_profiler::CpuProfile::delete(outer_profile);
    outer_profile = std::ptr::null_mut::<v8_profiler::CpuProfile>();
    check_eq!(0, cpu_profiler::CpuProfiler::get_profiles_count(iprofiler), c"0 == iprofiler->GetProfilesCount()");
    CpuProfiler::dispose(profiler);
}

pub static REGISTER_TEST_DONT_STOP_ON_FINISHED_PROFILE_DELETE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dont_stop_on_finished_profile_delete() {
    CcTest::construct(
        REGISTER_TEST_DONT_STOP_ON_FINISHED_PROFILE_DELETE.p(),
        Some(test_dont_stop_on_finished_profile_delete),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DontStopOnFinishedProfileDelete".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DONT_STOP_ON_FINISHED_PROFILE_DELETE.p());
}

pub unsafe fn get_branch_deopt_reason(
    context: Local<Context>,
    iprofile: *mut CpuProfile,
    branch: *mut *const i8,
    length: i32,
) -> *const i8 {
    let profile = iprofile as *mut v8_profiler::CpuProfile;
    let mut iopt_function = get_simple_branch(context, profile, branch, length);
    if VectorCpuProfileDeoptInfo::size(ProfileNode::deopt_infos(iopt_function)) == 0 {
        iopt_function = ProfileNode::parent(iopt_function);
    }
    let _cmp = cmp_le_impl_usize_2(1, VectorCpuProfileDeoptInfo::size(ProfileNode::deopt_infos(iopt_function)));
    rt::check!(_cmp, v8_fatal, c"1U <= iopt_function->deopt_infos().size()");
    (*VectorCpuProfileDeoptInfo::index_const(ProfileNode::deopt_infos(iopt_function), 0)).deopt_reason
}

/// deopt at top function
pub unsafe fn test_collect_deopt_events() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let iprofiler = ProfilerHelper::profiler(&raw mut helper) as *mut cpu_profiler::CpuProfiler;
    for i in 0..3i32 {
        rt::local!(buffer, array<i8, 221>);
        sn_print_f(<span<i8>>::from_array::<array<i8, 221>, 221>(buffer), OPT_SOURCE.p() as *const i8, rt::va!(i, i));
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                env,
                v8_str(array::<i8, 221>::data(buffer)),
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
            env,
        ));
    }
    let source: *const i8 = c"startProfiling();\n\n%PrepareFunctionForOptimization(opt_function0);\n\nopt_function0(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function0)\n\nopt_function0(1, 1);\n\nopt_function0(undefined, 1);\n\n%PrepareFunctionForOptimization(opt_function1);\n\nopt_function1(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function1)\n\nopt_function1(1, 1);\n\nopt_function1(NaN, 1);\n\n%PrepareFunctionForOptimization(opt_function2);\n\nopt_function2(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function2)\n\nopt_function2(1, 1);\n\nopt_function2(0, 1);\n\nstopProfiling();\n\n".as_ptr();
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            env,
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        env,
    ));
    let iprofile = cpu_profiler::CpuProfiler::get_profile(iprofiler, 0);
    CpuProfile::print(iprofile);
    // The expected profile. Note that the deopt reasons can hang off either of
    // the two nodes for each function, depending on the exact timing at runtime.
    // [Top down]:
    // 0  (root) 0 #1
    // 23     32 #2
    // 1      opt_function2 31 #7
    // 1        opt_function2 31 #8
    // ;;; deopted at script_id: 31 position: 106 with reason
    // 'division by zero'.
    // 2      opt_function0 29 #3
    // 4        opt_function0 29 #4
    // ;;; deopted at script_id: 29 position: 108 with reason 'not a
    // heap number'.
    // 0      opt_function1 30 #5
    // 1        opt_function1 30 #6
    // ;;; deopted at script_id: 30 position: 108 with reason 'lost
    // precision or NaN'.

    {
        let mut branch: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"opt_function0".as_ptr(), c"opt_function0".as_ptr()];
        let deopt_reason =
            get_branch_deopt_reason(env, iprofile, &raw mut branch as *mut *const i8, arraysize_2!(branch));
        if deopt_reason != reason(DeoptimizeReason::NotAHeapNumber) && deopt_reason != reason(DeoptimizeReason::NotASmi)
        {
            fatal!(c"%s".as_ptr(), deopt_reason);
        }
    }
    {
        let mut branch: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"opt_function1".as_ptr(), c"opt_function1".as_ptr()];
        let deopt_reason =
            get_branch_deopt_reason(env, iprofile, &raw mut branch as *mut *const i8, arraysize_2!(branch));
        if deopt_reason != reason(DeoptimizeReason::LostPrecisionOrNaN)
            && deopt_reason != reason(DeoptimizeReason::NotASmi)
        {
            fatal!(c"%s".as_ptr(), deopt_reason);
        }
    }
    {
        let mut branch: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"opt_function2".as_ptr(), c"opt_function2".as_ptr()];
        let deopt_reason =
            get_branch_deopt_reason(env, iprofile, &raw mut branch as *mut *const i8, arraysize_2!(branch));
        if deopt_reason != reason(DeoptimizeReason::DivisionByZero)
            && deopt_reason != reason(DeoptimizeReason::NotInt32)
        {
            fatal!(c"%s".as_ptr(), deopt_reason);
        }
    }
    cpu_profiler::CpuProfiler::delete_profile(iprofiler, iprofile);
}

pub static REGISTER_TEST_COLLECT_DEOPT_EVENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_deopt_events() {
    CcTest::construct(
        REGISTER_TEST_COLLECT_DEOPT_EVENTS.p(),
        Some(test_collect_deopt_events),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectDeoptEvents".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_DEOPT_EVENTS.p());
}

pub static OPT_SOURCE: rt::Const<[i8; 121]> = rt::Const::new(rt::chars(b"function opt_function%d(value, depth) {\n  if (depth) return opt_function%d(value, depth - 1);\n\n  return  10 / value;\n}\n\n"));

pub unsafe fn test_source_location() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let source: *const i8 = c"function CompareStatementWithThis() {\n  if (this === 1) {}\n}\n%PrepareFunctionForOptimization(CompareStatementWithThis);\nCompareStatementWithThis();\n%OptimizeFunctionOnNextCall(CompareStatementWithThis);\nCompareStatementWithThis();\n".as_ptr();
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            LocalContext::local(env),
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(env),
    ));
}

pub static REGISTER_TEST_SOURCE_LOCATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_source_location() {
    CcTest::construct(
        REGISTER_TEST_SOURCE_LOCATION.p(),
        Some(test_source_location),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SourceLocation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SOURCE_LOCATION.p());
}

pub static INLINED_SOURCE: rt::Global<*const i8> =
    rt::Global::new(c"function opt_function(left, right) { var k = left*right; return k + 1; }\n".as_ptr());

//   0.........1.........2.........3.........4....*....5.........6......*..7

//   0.........1.........2.........3.........4....*....5.........6......*..7

/// deopt at the first level inlined function
pub unsafe fn test_deopt_at_first_level_inlined_source() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let iprofiler = ProfilerHelper::profiler(&raw mut helper) as *mut cpu_profiler::CpuProfiler;
    //   0.........1.........2.........3.........4.........5.........6.........7
    let source: *const i8 = c"function test(left, right) { return opt_function(left, right); }\n\nstartProfiling();\n\n%EnsureFeedbackVectorForFunction(opt_function);\n%PrepareFunctionForOptimization(test);\n\ntest(10, 10);\n\n%OptimizeFunctionOnNextCall(test)\n\ntest(10, 10);\n\ntest(undefined, 1e9);\n\nstopProfiling();\n\n".as_ptr();
    let inlined_script = v8_compile_str(*INLINED_SOURCE.p());
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const inlined_script), env));
    let inlined_script_id = Script::script_id(Local::<Script>::arrow(&raw const inlined_script));
    let script = v8_compile_str(source);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), env));
    let script_id = Script::script_id(Local::<Script>::arrow(&raw const script));
    let iprofile = cpu_profiler::CpuProfiler::get_profile(iprofiler, 0);
    CpuProfile::print(iprofile);
    // The expected profile output
    // [Top down]:
    // 0  (root) 0 #1
    // 10     30 #2
    // 1      test 30 #3
    // ;;; deopted at script_id: 29 position: 45 with reason 'not a
    // heap number'.
    // ;;;     Inline point: script_id 30 position: 36.
    // 4        opt_function 29 #4
    let profile = iprofile as *mut v8_profiler::CpuProfile;
    let mut branch: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"test".as_ptr()];
    let itest_node = get_simple_branch(env, profile, &raw mut branch as *mut *const i8, arraysize_2!(branch));
    let deopt_infos = ProfileNode::deopt_infos(itest_node);
    let _cmp = cmp_eq_impl_usize(1, VectorCpuProfileDeoptInfo::size(deopt_infos));
    rt::check!(_cmp, v8_fatal, c"1U == deopt_infos.size()");
    let info = VectorCpuProfileDeoptInfo::index_const(deopt_infos, 0);
    check!(reason(DeoptimizeReason::NotASmi) == (*info).deopt_reason || reason(DeoptimizeReason::NotAHeapNumber) == (*info).deopt_reason, c"reason(i::DeoptimizeReason::kNotASmi) == info.deopt_reason || reason(i::DeoptimizeReason::kNotAHeapNumber) == info.deopt_reason");
    let _cmp = cmp_eq_impl_usize(2, VectorCpuProfileDeoptFrame::size(&raw const (*info).stack));
    rt::check!(_cmp, v8_fatal, c"2U == info.stack.size()");
    check_eq!(
        inlined_script_id,
        (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 0)).script_id,
        c"inlined_script_id == info.stack[0].script_id"
    );
    check_le_2!(
        dist(
            offset(*INLINED_SOURCE.p(), c"*right".as_ptr()),
            (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 0)).position
        ),
        1,
        c"dist(offset(inlined_source, \"*right\"), info.stack[0].position) <= 1"
    );
    check_eq!(
        script_id,
        (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 1)).script_id,
        c"script_id == info.stack[1].script_id"
    );
    check_eq_3!(
        offset(source, c"opt_function(left,".as_ptr()),
        (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 1)).position,
        c"offset(source, \"opt_function(left,\") == info.stack[1].position"
    );
    cpu_profiler::CpuProfiler::delete_profile(iprofiler, iprofile);
}

pub static REGISTER_TEST_DEOPT_AT_FIRST_LEVEL_INLINED_SOURCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_deopt_at_first_level_inlined_source() {
    CcTest::construct(
        REGISTER_TEST_DEOPT_AT_FIRST_LEVEL_INLINED_SOURCE.p(),
        Some(test_deopt_at_first_level_inlined_source),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeoptAtFirstLevelInlinedSource".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEOPT_AT_FIRST_LEVEL_INLINED_SOURCE.p());
}

/// deopt at the second level inlined function
pub unsafe fn test_deopt_at_second_level_inlined_source() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let iprofiler = ProfilerHelper::profiler(&raw mut helper) as *mut cpu_profiler::CpuProfiler;
    //   0.........1.........2.........3.........4.........5.........6.........7
    let source: *const i8 = c"function test2(left, right) { return opt_function(left, right); }\nfunction test1(left, right) { return test2(left, right); } \n\nstartProfiling();\n\n%EnsureFeedbackVectorForFunction(opt_function);\n%EnsureFeedbackVectorForFunction(test2);\n%PrepareFunctionForOptimization(test1);\n\ntest1(10, 10);\n\n%OptimizeFunctionOnNextCall(test1)\n\ntest1(10, 10);\n\ntest1(undefined, 1e9);\n\nstopProfiling();\n\n".as_ptr();
    let inlined_script = v8_compile_str(*INLINED_SOURCE.p());
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const inlined_script), env));
    let inlined_script_id = Script::script_id(Local::<Script>::arrow(&raw const inlined_script));
    let script = v8_compile_str(source);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), env));
    let script_id = Script::script_id(Local::<Script>::arrow(&raw const script));
    let iprofile = cpu_profiler::CpuProfiler::get_profile(iprofiler, 0);
    CpuProfile::print(iprofile);
    // The expected profile output
    // [Top down]:
    // 0  (root) 0 #1
    // 11     30 #2
    // 1      test1 30 #3
    // ;;; deopted at script_id: 29 position: 45 with reason 'not a
    // heap number'.
    // ;;;     Inline point: script_id 30 position: 37.
    // ;;;     Inline point: script_id 30 position: 103.
    // 1        test2 30 #4
    // 3          opt_function 29 #5

    let profile = iprofile as *mut v8_profiler::CpuProfile;
    let mut branch: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"test1".as_ptr()];
    let itest_node = get_simple_branch(env, profile, &raw mut branch as *mut *const i8, arraysize_2!(branch));
    let deopt_infos = ProfileNode::deopt_infos(itest_node);
    let _cmp = cmp_eq_impl_usize(1, VectorCpuProfileDeoptInfo::size(deopt_infos));
    rt::check!(_cmp, v8_fatal, c"1U == deopt_infos.size()");
    rt::object!(info = CpuProfileDeoptInfo::construct_copy(VectorCpuProfileDeoptInfo::index_const(deopt_infos, 0)));
    check!(reason(DeoptimizeReason::NotASmi) == (*info).deopt_reason || reason(DeoptimizeReason::NotAHeapNumber) == (*info).deopt_reason, c"reason(i::DeoptimizeReason::kNotASmi) == info.deopt_reason || reason(i::DeoptimizeReason::kNotAHeapNumber) == info.deopt_reason");
    let _cmp = cmp_eq_impl_usize(3, VectorCpuProfileDeoptFrame::size(&raw const (*info).stack));
    rt::check!(_cmp, v8_fatal, c"3U == info.stack.size()");
    check_eq!(
        inlined_script_id,
        (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 0)).script_id,
        c"inlined_script_id == info.stack[0].script_id"
    );
    check_le_2!(
        dist(
            offset(*INLINED_SOURCE.p(), c"*right".as_ptr()),
            (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 0)).position
        ),
        1,
        c"dist(offset(inlined_source, \"*right\"), info.stack[0].position) <= 1"
    );
    check_eq!(
        script_id,
        (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 1)).script_id,
        c"script_id == info.stack[1].script_id"
    );
    check_eq_3!(
        offset(source, c"opt_function(left,".as_ptr()),
        (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 1)).position,
        c"offset(source, \"opt_function(left,\") == info.stack[1].position"
    );
    check_eq_3!(
        offset(source, c"test2(left, right);".as_ptr()),
        (*VectorCpuProfileDeoptFrame::index_const(&raw const (*info).stack, 2)).position,
        c"offset(source, \"test2(left, right);\") == info.stack[2].position"
    );
    cpu_profiler::CpuProfiler::delete_profile(iprofiler, iprofile);
}

pub static REGISTER_TEST_DEOPT_AT_SECOND_LEVEL_INLINED_SOURCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_deopt_at_second_level_inlined_source() {
    CcTest::construct(
        REGISTER_TEST_DEOPT_AT_SECOND_LEVEL_INLINED_SOURCE.p(),
        Some(test_deopt_at_second_level_inlined_source),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeoptAtSecondLevelInlinedSource".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEOPT_AT_SECOND_LEVEL_INLINED_SOURCE.p());
}

/// deopt in untracked function
pub unsafe fn test_deopt_untracked_function() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let iprofiler = ProfilerHelper::profiler(&raw mut helper) as *mut cpu_profiler::CpuProfiler;
    //   0.........1.........2.........3.........4.........5.........6.........7
    // profiler started after compilation.
    let source: *const i8 = c"function test(left, right) { return opt_function(left, right); }\n\n%EnsureFeedbackVectorForFunction(opt_function);%PrepareFunctionForOptimization(test);\n\ntest(10, 10);\n\n%OptimizeFunctionOnNextCall(test)\n\ntest(10, 10);\n\nstartProfiling();\n\ntest(undefined, 10);\n\nstopProfiling();\n\n".as_ptr();
    let inlined_script = v8_compile_str(*INLINED_SOURCE.p());
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const inlined_script), env));
    let script = v8_compile_str(source);
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), env));
    let iprofile = cpu_profiler::CpuProfiler::get_profile(iprofiler, 0);
    CpuProfile::print(iprofile);
    let profile = iprofile as *mut v8_profiler::CpuProfile;
    let mut branch: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"test".as_ptr()];
    let itest_node = get_simple_branch(env, profile, &raw mut branch as *mut *const i8, arraysize_2!(branch));
    let _cmp = cmp_eq_impl_usize(0, VectorCpuProfileDeoptInfo::size(ProfileNode::deopt_infos(itest_node)));
    rt::check!(_cmp, v8_fatal, c"0U == itest_node->deopt_infos().size()");
    cpu_profiler::CpuProfiler::delete_profile(iprofiler, iprofile);
}

pub static REGISTER_TEST_DEOPT_UNTRACKED_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_deopt_untracked_function() {
    CcTest::construct(
        REGISTER_TEST_DEOPT_UNTRACKED_FUNCTION.p(),
        Some(test_deopt_untracked_function),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeoptUntrackedFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEOPT_UNTRACKED_FUNCTION.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileEventChecker {
    pub base: TraceWriter,
    pub result_json: basic_string<i8>,
    pub profile_id: usize,
}

impl CpuProfileEventChecker {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TraceWriter) = TraceWriter::new();
        (*this).base.vptr = &raw const CPU_PROFILE_EVENT_CHECKER_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct(&raw mut (*this).result_json);
        (*this).profile_id = 0;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CPU_PROFILE_EVENT_CHECKER_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).result_json);
        TraceWriter::destroy(this as *mut TraceWriter);
    }

    #[inline]
    pub unsafe fn append_trace_event(this: *mut Self, trace_event: *mut TraceObject) {
        if {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Profile".as_ptr(), rt::zeroed!(allocator<i8>));
            !eq_str(t.live(), TraceObject::name(trace_event))
                && !eq_str(
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"ProfileChunk".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    TraceObject::name(trace_event),
                )
        } {
            return;
        }
        check!(
            (*this).profile_id == 0 || TraceObject::id(trace_event) == (*this).profile_id,
            c"!profile_id_ || trace_event->id() == profile_id_"
        );
        check_eq!(1, TraceObject::num_args(trace_event), c"1 == trace_event->num_args()");
        let _cmp = cmp_eq_impl_2(8, *TraceObject::arg_types(trace_event).add(0));
        rt::check!(_cmp, v8_fatal, c"(static_cast<unsigned char>(8)) == trace_event->arg_types()[0]");
        (*this).profile_id = TraceObject::id(trace_event);
        let arg = (*TraceObject::arg_convertables(trace_event).add(0)).get();
        <basic_string<i8>>::add_assign_2(
            &raw mut (*this).result_json,
            if <basic_string<i8>>::empty(&raw const (*this).result_json) { c"[".as_ptr() } else { c",\n".as_ptr() },
        );
        ((**(arg as *const *const ConvertableToTraceFormatVtable)).append_as_trace_format)(
            arg,
            &raw mut (*this).result_json,
        );
    }

    #[inline]
    pub unsafe fn flush(this: *mut Self) {
        <basic_string<i8>>::add_assign_2(&raw mut (*this).result_json, c"]".as_ptr());
    }

    #[inline]
    pub unsafe fn result_json(this: *const Self) -> *const basic_string<i8> { &raw const (*this).result_json }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        <basic_string<i8>>::clear(&raw mut (*this).result_json);
        (*this).profile_id = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileEventCheckerVtable {
    pub destroy: unsafe fn(*mut CpuProfileEventChecker),
    pub delete: unsafe fn(*mut CpuProfileEventChecker),
    pub append_trace_event: unsafe fn(*mut CpuProfileEventChecker, *mut TraceObject),
    pub flush: unsafe fn(*mut CpuProfileEventChecker),
}

pub static CPU_PROFILE_EVENT_CHECKER_VTABLE: rt::Const<(rt::VTable<CpuProfileEventCheckerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CpuProfileEventCheckerVtable {
            destroy: CpuProfileEventChecker::destroy,
            delete: |p0| unsafe {
                CpuProfileEventChecker::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            append_trace_event: CpuProfileEventChecker::append_trace_event,
            flush: CpuProfileEventChecker::flush,
        },
    },));

pub unsafe fn test_tracing_cpu_profiler() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let object = V8::get_current_platform();
    let tracing_controller =
        ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object) as *mut TracingController;
    let event_checker = rt::operator_new(size_of::<CpuProfileEventChecker>()) as *mut CpuProfileEventChecker;
    CpuProfileEventChecker::construct(event_checker);
    let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, event_checker as *mut TraceWriter);
    TracingController::initialize(tracing_controller, ring_buffer);
    let mut result = false;
    let mut run_duration: i32 = 50;
    while !result {
        {
            let trace_config =
                rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
            TraceConfig::add_included_category(trace_config, c"disabled-by-default-v8.cpu_profiler".as_ptr());
            let mut test_code = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(
                    t_2.p(),
                    c"\n        function foo() {\n          let s = 0;\n          const endTime = Date.now() + "
                        .as_ptr(),
                    {
                        to_string(t.p(), run_duration);
                        t.live()
                    },
                );
                add_move_str(&raw mut test_code, t_2.live(), c"\n          while (Date.now() < endTime) s += Math.cos(s);\n          return s;\n        }\n        foo();".as_ptr());
            }
            let _test_code = rt::guard(&raw mut test_code);
            TracingController::start_tracing(tracing_controller, trace_config);
            compile_run_str(<basic_string<i8>>::c_str(&raw const test_code));
            TracingController::stop_tracing(tracing_controller);
            rt::object!(
                basic_string<i8>,
                profile_json = <basic_string<i8>>::construct_copy(CpuProfileEventChecker::result_json(event_checker))
            );
            CpuProfileEventChecker::reset(event_checker);
            let _cmp = cmp_lt_impl_lhs_usize(0, <basic_string<i8>>::length(profile_json));
            rt::check!(_cmp, v8_fatal, c"0u < profile_json.length()");
            rt::printf(c"Profile JSON: %s\n".as_ptr(), rt::va!(<basic_string<i8>>::c_str(profile_json)));
            let mut profile_checker_code = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"\n        function checkProfile(json) {\n          const profile_header = json[0];\n          if (typeof profile_header['startTime'] !== 'number')\n            return false;\n          if (profile_header.source !== 'Internal')\n            return false;\n          if (!json.every(event => event.source === 'Internal'))\n            return false;\n          return json.some(event => (event.lines || []).some(line => line)) &&\n              json.filter(e => e.cpuProfile && e.cpuProfile.nodes)\n              .some(e => e.cpuProfile.nodes\n                  .some(n => n.callFrame.codeType == \"JS\"));\n        }\n        checkProfile(".as_ptr(), profile_json);
                add_move_str(&raw mut profile_checker_code, t.live(), c")".as_ptr());
            }
            let _profile_checker_code = rt::guard(&raw mut profile_checker_code);
            result = Value::is_true(Local::<Value>::arrow(&compile_run_checked(
                CcTest::isolate(),
                <basic_string<i8>>::c_str(&raw const profile_checker_code),
            )));
        }
        run_duration = run_duration.wrapping_add(50);
    }
    let object_2 = V8::get_current_platform();
    TracingController::initialize(
        ((**(object_2 as *const *const PlatformVtable)).get_tracing_controller)(object_2) as *mut TracingController,
        std::ptr::null_mut::<TraceBuffer>(),
    );
}

pub static REGISTER_TEST_TRACING_CPU_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tracing_cpu_profiler() {
    CcTest::construct(
        REGISTER_TEST_TRACING_CPU_PROFILER.p(),
        Some(test_tracing_cpu_profiler),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"TracingCpuProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TRACING_CPU_PROFILER.p());
}

pub unsafe fn test_cpu_profiling_options_profile_source() {
    {
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::<Context>::new(),
                CpuProfileSource::Unspecified
            )
        );
        let _cmp =
            cmp_eq_impl_cpu_profile_source(CpuProfileSource::Unspecified, CpuProfilingOptions::profile_source(options));
        rt::check!(_cmp, v8_fatal, c"v8::CpuProfileSource::kUnspecified == options.profile_source()");
    }
    {
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::<Context>::new(),
                CpuProfileSource::Inspector
            )
        );
        let _cmp =
            cmp_eq_impl_cpu_profile_source(CpuProfileSource::Inspector, CpuProfilingOptions::profile_source(options));
        rt::check!(_cmp, v8_fatal, c"v8::CpuProfileSource::kInspector == options.profile_source()");
    }
    {
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::<Context>::new(),
                CpuProfileSource::SelfProfiling
            )
        );
        let _cmp = cmp_eq_impl_cpu_profile_source(
            CpuProfileSource::SelfProfiling,
            CpuProfilingOptions::profile_source(options),
        );
        rt::check!(_cmp, v8_fatal, c"v8::CpuProfileSource::kSelfProfiling == options.profile_source()");
    }
    {
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::<Context>::new(),
                CpuProfileSource::Internal
            )
        );
        let _cmp =
            cmp_eq_impl_cpu_profile_source(CpuProfileSource::Internal, CpuProfilingOptions::profile_source(options));
        rt::check!(_cmp, v8_fatal, c"v8::CpuProfileSource::kInternal == options.profile_source()");
    }
}

pub static REGISTER_TEST_CPU_PROFILING_OPTIONS_PROFILE_SOURCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profiling_options_profile_source() {
    CcTest::construct(
        REGISTER_TEST_CPU_PROFILING_OPTIONS_PROFILE_SOURCE.p(),
        Some(test_cpu_profiling_options_profile_source),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CpuProfilingOptionsProfileSource".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILING_OPTIONS_PROFILE_SOURCE.p());
}

pub unsafe fn test_issue763073() {
    let _allow_natives_syntax_scope = rt::scoped(AllowNativesSyntax::new());
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    // Create first closure, optimize it, and deoptimize it.
    // Create second closure, and optimize it. This will create another
    // optimized code object and put in the (shared) type feedback vector.
    compile_run_str(c"function f() { return function g(x) { }; }var g = f();%PrepareFunctionForOptimization(g);\ng(1);%OptimizeFunctionOnNextCall(g);g(1);%DeoptimizeFunction(g);var h = f();%PrepareFunctionForOptimization(h);\nh(1);%OptimizeFunctionOnNextCall(h);h(1);".as_ptr());
    // Start profiling.
    let cpu_profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    let profile_name = v8_str(c"test".as_ptr());
    // Here we test that the heap iteration upon profiling start is not
    // confused by having a deoptimized code object for a closure while
    // having a different optimized code object in the type feedback vector.
    CpuProfiler::start_profiling(cpu_profiler, profile_name, false);
    let p = CpuProfiler::stop_profiling(cpu_profiler, profile_name);
    v8_profiler::CpuProfile::delete(p);
    CpuProfiler::dispose(cpu_profiler);
}

pub static REGISTER_TEST_ISSUE763073: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_issue763073() {
    CcTest::construct(
        REGISTER_TEST_ISSUE763073.p(),
        Some(test_issue763073),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Issue763073".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISSUE763073.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowNativesSyntax {
    pub allow_natives_syntax: bool,
    pub trace_deopt: bool,
}

impl AllowNativesSyntax {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            allow_natives_syntax: (*V8_FLAGS.p()).allow_natives_syntax.to_bool(),
            trace_deopt: (*V8_FLAGS.p()).trace_deopt.to_bool(),
        };
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).trace_deopt, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, (*this).allow_natives_syntax);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).trace_deopt, (*this).trace_deopt);
    }
}

impl rt::Destroy for AllowNativesSyntax {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowNativesSyntax) { AllowNativesSyntax::destroy(this) }
}

pub static JS_COLLECT_SAMPLE_API_SOURCE: rt::Global<*const i8> =
    rt::Global::new(c"%NeverOptimizeFunction(start);\nfunction start() {\n  CollectSample();\n}".as_ptr());

pub unsafe fn test_static_collect_sample_api() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*JS_COLLECT_SAMPLE_API_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let start_node = get_child_context(LocalContext::local(env), root, c"start".as_ptr());
    get_child_context(LocalContext::local(env), start_node, c"CollectSample".as_ptr());
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_STATIC_COLLECT_SAMPLE_API: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_static_collect_sample_api() {
    CcTest::construct(
        REGISTER_TEST_STATIC_COLLECT_SAMPLE_API.p(),
        Some(test_static_collect_sample_api),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"StaticCollectSampleAPI".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STATIC_COLLECT_SAMPLE_API.p());
}

pub unsafe fn test_code_entries_memory_leak() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::object!(
        basic_string<i8>,
        source = <basic_string<i8>>::construct_with_s(c"function start() {}\n".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    for i in 0..1000i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            add_move_str(
                t_9.p(),
                {
                    add_move_move(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_move(
                                        t_4.p(),
                                        {
                                            add_move_str(
                                                t_5.p(),
                                                {
                                                    add_str_move(t_6.p(), c"function foo".as_ptr(), {
                                                        to_string(t.p(), i);
                                                        t.live()
                                                    });
                                                    t_6.live()
                                                },
                                                c"() { return ".as_ptr(),
                                            );
                                            t_5.live()
                                        },
                                        {
                                            to_string(t_7.p(), i);
                                            t_7.live()
                                        },
                                    );
                                    t_4.live()
                                },
                                c"; }\nfoo".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            to_string(t_8.p(), i);
                            t_8.live()
                        },
                    );
                    t_2.live()
                },
                c"();\n".as_ptr(),
            );
            <basic_string<i8>>::add_assign(source, t_9.live());
        }
    }
    compile_run_str(<basic_string<i8>>::c_str(source));
    let function = get_function(env, c"start".as_ptr());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    for _ in 0..100i32 {
        let profile = ProfilerHelper::run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            Local::<Context>::new(),
            None,
        );
        v8_profiler::CpuProfile::delete(profile);
    }
    let profiler = ProfilerHelper::profiler(&raw mut helper) as *mut cpu_profiler::CpuProfiler;
    check!(
        cpu_profiler::CpuProfiler::profiler_listener_for_test(profiler).is_null(),
        c"!profiler->profiler_listener_for_test()"
    );
}

pub static REGISTER_TEST_CODE_ENTRIES_MEMORY_LEAK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_entries_memory_leak() {
    CcTest::construct(
        REGISTER_TEST_CODE_ENTRIES_MEMORY_LEAK.p(),
        Some(test_code_entries_memory_leak),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CodeEntriesMemoryLeak".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_ENTRIES_MEMORY_LEAK.p());
}

pub unsafe fn test_native_frame_stack_trace() {
    // A test for issue https://crbug.com/768540
    // When a sample lands in a native function which has not EXIT frame
    // stack frame iterator used to bail out and produce an empty stack trace.
    // The source code below makes v8 call the
    // v8::internal::StringTable::try_string_to_index_or_lookup_existing native function
    // without producing an EXIT frame.
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let source: *const i8 = c"\n      function jsFunction() {\n        var s = {};\n        for (var i = 0; i < 1e4; ++i) {\n          for (var j = 0; j < 100; j++) {\n            s['item' + j] = 'alph';\n          }\n        }\n      }".as_ptr();
    compile_run_str(source);
    let function = get_function(env, c"jsFunction".as_ptr());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    // Count the fraction of samples landing in 'jsFunction' (valid stack)
    // vs '(program)' (no stack captured).
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let js_function = find_child(root, c"jsFunction".as_ptr());
    let program = find_child(root, c"(program)".as_ptr());
    if !program.is_null() {
        let js_function_samples = total_hit_count(js_function);
        let program_samples = total_hit_count(program);
        let valid_samples_ratio: f64 =
            1.0 * js_function_samples as f64 / js_function_samples.wrapping_add(program_samples) as f64;
        print_f(c"Ratio: %f\n".as_ptr(), rt::va!(valid_samples_ratio));
        // TODO(alph): Investigate other causes of dropped frames. The ratio
        // should be close to 99%.
        let _cmp = cmp_ge_impl(valid_samples_ratio, 0.3);
        rt::check!(_cmp, v8_fatal, c"valid_samples_ratio >= 0.3");
    }
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_NATIVE_FRAME_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_frame_stack_trace() {
    CcTest::construct(
        REGISTER_TEST_NATIVE_FRAME_STACK_TRACE.p(),
        Some(test_native_frame_stack_trace),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeFrameStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_FRAME_STACK_TRACE.p());
}

pub unsafe fn test_source_position_table() {
    rt::scoped!(SourcePositionTable, info = SourcePositionTable::new());
    // Newly created tables should return NoLineNumberInfo for any lookup.
    let no_info = CpuProfileNode::NO_LINE_NUMBER_INFO;
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, i32::MIN),
        c"no_info == info.GetSourceLineNumber(std::numeric_limits<int>::min())"
    );
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 0),
        c"no_info == info.GetSourceLineNumber(0)"
    );
    let _cmp = cmp_eq_impl_i32(SourcePosition::NOT_INLINED, SourcePositionTable::get_inlining_id(&raw const info, 0));
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(0)");
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 1),
        c"no_info == info.GetSourceLineNumber(1)"
    );
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 9),
        c"no_info == info.GetSourceLineNumber(9)"
    );
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 10),
        c"no_info == info.GetSourceLineNumber(10)"
    );
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 11),
        c"no_info == info.GetSourceLineNumber(11)"
    );
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 19),
        c"no_info == info.GetSourceLineNumber(19)"
    );
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 20),
        c"no_info == info.GetSourceLineNumber(20)"
    );
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 21),
        c"no_info == info.GetSourceLineNumber(21)"
    );
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, 100),
        c"no_info == info.GetSourceLineNumber(100)"
    );
    let _cmp = cmp_eq_impl_i32(SourcePosition::NOT_INLINED, SourcePositionTable::get_inlining_id(&raw const info, 100));
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(100)");
    check_eq!(
        no_info,
        SourcePositionTable::get_source_line_number(&raw const info, i32::MAX),
        c"no_info == info.GetSourceLineNumber(std::numeric_limits<int>::max())"
    );
    SourcePositionTable::set_position(
        &raw mut info,
        10,
        LineAndColumn { line: 1, column: 0 },
        SourcePosition::NOT_INLINED,
    );
    SourcePositionTable::set_position(
        &raw mut info,
        20,
        LineAndColumn { line: 2, column: 0 },
        SourcePosition::NOT_INLINED,
    );
    // The only valid return values are 1 or 2 - every pc maps to a line
    // number.
    check_eq!(
        1,
        SourcePositionTable::get_source_line_number(&raw const info, i32::MIN),
        c"1 == info.GetSourceLineNumber(std::numeric_limits<int>::min())"
    );
    check_eq!(1, SourcePositionTable::get_source_line_number(&raw const info, 0), c"1 == info.GetSourceLineNumber(0)");
    check_eq!(1, SourcePositionTable::get_source_line_number(&raw const info, 1), c"1 == info.GetSourceLineNumber(1)");
    check_eq!(1, SourcePositionTable::get_source_line_number(&raw const info, 9), c"1 == info.GetSourceLineNumber(9)");
    check_eq!(
        1,
        SourcePositionTable::get_source_line_number(&raw const info, 10),
        c"1 == info.GetSourceLineNumber(10)"
    );
    check_eq!(
        1,
        SourcePositionTable::get_source_line_number(&raw const info, 11),
        c"1 == info.GetSourceLineNumber(11)"
    );
    check_eq!(
        1,
        SourcePositionTable::get_source_line_number(&raw const info, 19),
        c"1 == info.GetSourceLineNumber(19)"
    );
    check_eq!(
        1,
        SourcePositionTable::get_source_line_number(&raw const info, 20),
        c"1 == info.GetSourceLineNumber(20)"
    );
    check_eq!(
        2,
        SourcePositionTable::get_source_line_number(&raw const info, 21),
        c"2 == info.GetSourceLineNumber(21)"
    );
    check_eq!(
        2,
        SourcePositionTable::get_source_line_number(&raw const info, 100),
        c"2 == info.GetSourceLineNumber(100)"
    );
    check_eq!(
        2,
        SourcePositionTable::get_source_line_number(&raw const info, i32::MAX),
        c"2 == info.GetSourceLineNumber(std::numeric_limits<int>::max())"
    );
    let _cmp = cmp_eq_impl_i32(SourcePosition::NOT_INLINED, SourcePositionTable::get_inlining_id(&raw const info, 0));
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(0)");
    let _cmp = cmp_eq_impl_i32(SourcePosition::NOT_INLINED, SourcePositionTable::get_inlining_id(&raw const info, 100));
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(100)");
    // Test set_position behavior.
    SourcePositionTable::set_position(&raw mut info, 25, LineAndColumn { line: 3, column: 0 }, 0);
    check_eq!(
        2,
        SourcePositionTable::get_source_line_number(&raw const info, 21),
        c"2 == info.GetSourceLineNumber(21)"
    );
    check_eq!(
        3,
        SourcePositionTable::get_source_line_number(&raw const info, 100),
        c"3 == info.GetSourceLineNumber(100)"
    );
    check_eq!(
        3,
        SourcePositionTable::get_source_line_number(&raw const info, i32::MAX),
        c"3 == info.GetSourceLineNumber(std::numeric_limits<int>::max())"
    );
    let _cmp = cmp_eq_impl_i32(SourcePosition::NOT_INLINED, SourcePositionTable::get_inlining_id(&raw const info, 21));
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(21)");
    check_eq!(0, SourcePositionTable::get_inlining_id(&raw const info, 100), c"0 == info.GetInliningId(100)");
    // Test that subsequent set_position calls with the same pc_offset are ignored.
    SourcePositionTable::set_position(
        &raw mut info,
        25,
        LineAndColumn { line: 4, column: 0 },
        SourcePosition::NOT_INLINED,
    );
    check_eq!(
        2,
        SourcePositionTable::get_source_line_number(&raw const info, 21),
        c"2 == info.GetSourceLineNumber(21)"
    );
    check_eq!(
        3,
        SourcePositionTable::get_source_line_number(&raw const info, 100),
        c"3 == info.GetSourceLineNumber(100)"
    );
    check_eq!(
        3,
        SourcePositionTable::get_source_line_number(&raw const info, i32::MAX),
        c"3 == info.GetSourceLineNumber(std::numeric_limits<int>::max())"
    );
    let _cmp = cmp_eq_impl_i32(SourcePosition::NOT_INLINED, SourcePositionTable::get_inlining_id(&raw const info, 21));
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(21)");
    check_eq!(0, SourcePositionTable::get_inlining_id(&raw const info, 100), c"0 == info.GetInliningId(100)");
}

pub static REGISTER_TEST_SOURCE_POSITION_TABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_source_position_table() {
    CcTest::construct(
        REGISTER_TEST_SOURCE_POSITION_TABLE.p(),
        Some(test_source_position_table),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SourcePositionTable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SOURCE_POSITION_TABLE.p());
}

pub unsafe fn test_multiple_profilers() {
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()) as *mut cpu_profiler::CpuProfiler;
    cpu_profiler::CpuProfiler::construct(
        p,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(UniquePtrCpuProfiler, profiler1 = UniquePtrCpuProfiler::with_p(p));
    let p_2 = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()) as *mut cpu_profiler::CpuProfiler;
    cpu_profiler::CpuProfiler::construct(
        p_2,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(UniquePtrCpuProfiler, profiler2 = UniquePtrCpuProfiler::with_p(p_2));
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler1.arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler2.arrow(),
            c"2".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    cpu_profiler::CpuProfiler::stop_profiling(profiler1.arrow(), c"1".as_ptr());
    cpu_profiler::CpuProfiler::stop_profiling(profiler2.arrow(), c"2".as_ptr());
}

pub static REGISTER_TEST_MULTIPLE_PROFILERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_multiple_profilers() {
    CcTest::construct(
        REGISTER_TEST_MULTIPLE_PROFILERS.p(),
        Some(test_multiple_profilers),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MultipleProfilers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MULTIPLE_PROFILERS.p());
}

/// Tests that logged code_create_event calls do not crash a reused CpuProfiler.
/// crbug.com/929928
pub unsafe fn test_crash_reused_profiler() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()) as *mut cpu_profiler::CpuProfiler;
    cpu_profiler::CpuProfiler::construct(
        p,
        isolate,
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(UniquePtrCpuProfiler, profiler = UniquePtrCpuProfiler::with_p(p));
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    cpu_profiler::CpuProfiler::stop_profiling(profiler.arrow(), c"1".as_ptr());
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            c"2".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    create_code(isolate, env);
    cpu_profiler::CpuProfiler::stop_profiling(profiler.arrow(), c"2".as_ptr());
}

pub static REGISTER_TEST_CRASH_REUSED_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_crash_reused_profiler() {
    CcTest::construct(
        REGISTER_TEST_CRASH_REUSED_PROFILER.p(),
        Some(test_crash_reused_profiler),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CrashReusedProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_REUSED_PROFILER.p());
}

/// Tests that samples from different profilers on the same isolate do not leak
/// samples to each other. See crbug.com/v8/8835.
pub unsafe fn test_multiple_profilers_sample_independently() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Create two profilers- one slow ticking one, and one fast ticking one.
    // Ensure that the slow ticking profiler does not receive samples from the
    // fast ticking one.
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()) as *mut cpu_profiler::CpuProfiler;
    cpu_profiler::CpuProfiler::construct(
        p,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(UniquePtrCpuProfiler, slow_profiler = UniquePtrCpuProfiler::with_p(p));
    cpu_profiler::CpuProfiler::set_sampling_interval(slow_profiler.arrow(), TimeDelta::from_seconds(1));
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            slow_profiler.arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    compile_run_str(c"\n    function start() {\n      let val = 1;\n      for (let i = 0; i < 10e3; i++) {\n        val = (val * 2) % 3;\n      }\n      return val;\n    }\n  ".as_ptr());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    let slow_profile = cpu_profiler::CpuProfiler::stop_profiling(slow_profiler.arrow(), c"1".as_ptr());
    check_gt!(
        v8_profiler::CpuProfile::get_samples_count(profile),
        CpuProfile::samples_count(slow_profile),
        c"profile->GetSamplesCount() > slow_profile->samples_count()"
    );
}

pub static REGISTER_TEST_MULTIPLE_PROFILERS_SAMPLE_INDEPENDENTLY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_multiple_profilers_sample_independently() {
    CcTest::construct(
        REGISTER_TEST_MULTIPLE_PROFILERS_SAMPLE_INDEPENDENTLY.p(),
        Some(test_multiple_profilers_sample_independently),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MultipleProfilersSampleIndependently".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MULTIPLE_PROFILERS_SAMPLE_INDEPENDENTLY.p());
}

pub unsafe fn profile_some_code(isolate: *mut v8_isolate::Isolate) {
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::object!(
        context = LocalContext::construct_with_isolate(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let profiler =
        CpuProfiler::make(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let profile_name = v8_str(c"1".as_ptr());
    CpuProfiler::start_profiling(profiler, profile_name, false);
    let source: *const i8 = c"\n      function foo() {\n        var x = 0;\n        for (var i = 0; i < 1e3; i++) {\n          for (var j = 0; j < 1e3; j++) {\n            x = i * j;\n          }\n        }\n        return x;\n      }\n      foo();\n    ".as_ptr();
    compile_run_str(source);
    CpuProfiler::stop_profiling(profiler, profile_name);
    CpuProfiler::dispose(profiler);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateThread {
    pub base: SandboxableThread,
}

impl IsolateThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxableThread::destroy(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name(c"IsolateThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const ISOLATE_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = v8_isolate::Isolate::make(create_params);
        profile_some_code(isolate);
        v8_isolate::Isolate::dispose(isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateThreadVtable {
    pub destroy: unsafe fn(*mut IsolateThread),
    pub delete: unsafe fn(*mut IsolateThread),
    pub run: unsafe fn(*mut IsolateThread),
    pub notify_started_and_dispatch: unsafe fn(*mut IsolateThread),
    pub dispatch: unsafe fn(*mut IsolateThread),
}

impl rt::Destroy for IsolateThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateThread) { IsolateThread::destroy(this) }
}

pub static ISOLATE_THREAD_VTABLE: rt::Const<(rt::VTable<IsolateThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateThreadVtable {
        destroy: IsolateThread::destroy,
        delete: |p0| unsafe {
            IsolateThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: IsolateThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

/// Checking for crashes and TSAN issues with multiple isolates profiling.
pub unsafe fn test_multiple_isolates() {
    rt::object!(thread1 = IsolateThread::construct());
    rt::object!(thread2 = IsolateThread::construct());
    check!(Thread::start(&raw mut (*thread1).base.base), c"thread1.Start()");
    check!(Thread::start(&raw mut (*thread2).base.base), c"thread2.Start()");
    Thread::join(&raw mut (*thread1).base.base);
    Thread::join(&raw mut (*thread2).base.base);
}

pub static REGISTER_TEST_MULTIPLE_ISOLATES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_multiple_isolates() {
    CcTest::construct(
        REGISTER_TEST_MULTIPLE_ISOLATES.p(),
        Some(test_multiple_isolates),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MultipleIsolates".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MULTIPLE_ISOLATES.p());
}

/// Varying called function frame sizes increases the chance of something going
/// wrong if sampling an unlocked frame. We also prevent optimization to prevent
/// inlining so each function call has its own frame.
pub static VARYING_FRAME_SIZE_SCRIPT: rt::Global<*const i8> = rt::Global::new(c"\n    %NeverOptimizeFunction(maybeYield0);\n    %NeverOptimizeFunction(maybeYield1);\n    %NeverOptimizeFunction(maybeYield2);\n    %NeverOptimizeFunction(bar);\n    %NeverOptimizeFunction(foo);\n    function maybeYield0(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    function maybeYield1(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    function maybeYield2(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    maybeYield = [maybeYield0 ,maybeYield1, maybeYield2];\n    function bar(threadNumber, a, b, c, d) {\n      maybeYield[threadNumber](Math.random());\n      return a.length + b.length + c.length + d.length;\n    }\n    function foo(timeLimit, yieldProbability, threadNumber) {\n      yieldLimit = 1 - yieldProbability;\n      const startTime = Date.now();\n      for (let i = 0; i < 1e6; i++) {\n        maybeYield[threadNumber](1);\n        bar(threadNumber, \"Hickory\", \"Dickory\", \"Doc\", \"Mouse\");\n        YieldIsolate(Math.random() > 0.999);\n        if ((Date.now() - startTime) > timeLimit) break;\n      }\n    }\n  ".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnlockingThread {
    pub base: SandboxableThread,
    pub env: Persistent<Context>,
    pub thread_number: i32,
}

impl UnlockingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const UNLOCKING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        Persistent::<Context>::destroy(&raw mut (*this).env);
        SandboxableThread::destroy(this as *mut SandboxableThread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, env: Local<Context>, thread_number: i32) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name(c"UnlockingThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const UNLOCKING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).env = Persistent::<Context>::with_isolate(CcTest::isolate(), env);
        (*this).thread_number = thread_number;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let isolate = CcTest::isolate();
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let env = Local::<Context>::make_persistent_base(isolate, &raw const (*this).env.base);
        Self::profile(env, (*this).thread_number);
    }

    #[inline]
    pub unsafe fn profile(env: Local<Context>, thread_number: i32) {
        let _cmp = cmp_lt_impl(thread_number, Self::MAX_THREADS);
        rt::check!(_cmp, v8_fatal, c"threadNumber < maxThreads_");
        let isolate = CcTest::isolate();
        rt::object!(context_scope = ContextScope::construct(env));
        let profiler =
            CpuProfiler::make(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
        CpuProfiler::set_sampling_interval(profiler, 200);
        let profile_name = v8_str(c"1".as_ptr());
        CpuProfiler::start_profiling(profiler, profile_name, false);
        let time_limit: i32 = 200;
        let yield_probability: f64 = 0.001;
        let mut args: [Local<Value>; 3] = [
            Local::<Value>::from_local_integer(Integer::make(isolate, time_limit)),
            Local::<Value>::from_local_number(Number::make_f64(isolate, yield_probability)),
            Local::<Value>::from_local_integer(Integer::make(isolate, thread_number)),
        ];
        let function = get_function(env, c"foo".as_ptr());
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const function),
            env,
            Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const env))),
            arraysize_2!(args),
            &raw mut args as *mut Local<Value>,
        ));
        let profile = CpuProfiler::stop_profiling(profiler, profile_name) as *const v8_profiler::CpuProfile;
        let root = v8_profiler::CpuProfile::get_top_down_root(profile);
        for number in 0..Self::MAX_THREADS {
            let mut maybe_yield = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut maybe_yield, c"maybeYield".as_ptr(), {
                    to_string(t.p(), number);
                    t.live()
                });
            }
            let _maybe_yield = rt::guard(&raw mut maybe_yield);
            let hit_count = total_hit_count_with_name(root, &raw const maybe_yield);
            if hit_count != 0 {
                check_eq!(number, thread_number, c"number == threadNumber");
            }
        }
        CpuProfiler::dispose(profiler);
    }

    pub const MAX_THREADS: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnlockingThreadVtable {
    pub destroy: unsafe fn(*mut UnlockingThread),
    pub delete: unsafe fn(*mut UnlockingThread),
    pub run: unsafe fn(*mut UnlockingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut UnlockingThread),
    pub dispatch: unsafe fn(*mut UnlockingThread),
}

impl rt::Destroy for UnlockingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnlockingThread) { UnlockingThread::destroy(this) }
}

pub static UNLOCKING_THREAD_VTABLE: rt::Const<(rt::VTable<UnlockingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnlockingThreadVtable {
        destroy: UnlockingThread::destroy,
        delete: |p0| unsafe {
            UnlockingThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: UnlockingThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

/// Checking for crashes with multiple thread/single Isolate profiling.
pub unsafe fn test_multiple_threads_single_isolate() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let isolate = CcTest::isolate();
    rt::object!(locker = Locker::construct(isolate));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::<CcTestExtensionId> {
            __begin: &[CcTestExtensionId::PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1]
                as *const CcTestExtensionId,
            __size: 1,
        },
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    CcTest::add_global_function(
        env,
        c"YieldIsolate".as_ptr(),
        TestMultipleThreadsSingleIsolateClosure::to_fn(&TestMultipleThreadsSingleIsolateClosure { _empty: 0 }),
    );
    compile_run_str(*VARYING_FRAME_SIZE_SCRIPT.p());
    rt::object!(thread1 = UnlockingThread::construct(env, 1));
    rt::object!(thread2 = UnlockingThread::construct(env, 2));
    check!(Thread::start(&raw mut (*thread1).base.base), c"thread1.Start()");
    check!(Thread::start(&raw mut (*thread2).base.base), c"thread2.Start()");
    // For good measure, profile on our own thread
    UnlockingThread::profile(env, 0);
    v8_isolate::Isolate::exit(isolate);
    {
        rt::object!(unlocker = Unlocker::construct(isolate));
        Thread::join(&raw mut (*thread1).base.base);
        Thread::join(&raw mut (*thread2).base.base);
    }
    v8_isolate::Isolate::enter(isolate);
}

pub static REGISTER_TEST_MULTIPLE_THREADS_SINGLE_ISOLATE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_multiple_threads_single_isolate() {
    CcTest::construct(
        REGISTER_TEST_MULTIPLE_THREADS_SINGLE_ISOLATE.p(),
        Some(test_multiple_threads_single_isolate),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MultipleThreadsSingleIsolate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MULTIPLE_THREADS_SINGLE_ISOLATE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMultipleThreadsSingleIsolateClosure {
    pub _empty: u8,
}

impl TestMultipleThreadsSingleIsolateClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if !Value::is_true(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            return;
        }
        v8_isolate::Isolate::exit(isolate);
        {
            rt::object!(unlocker = Unlocker::construct(isolate));
            OS::sleep(TimeDelta::from_milliseconds(1));
        }
        v8_isolate::Isolate::enter(isolate);
    }
}

/// Tests that stop_profiling doesn't wait for the next sample tick in order to
/// stop, but rather exits early before a given wait threshold.
pub unsafe fn test_fast_stop_profiling() {
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()) as *mut cpu_profiler::CpuProfiler;
    cpu_profiler::CpuProfiler::construct(
        p,
        CcTest::i_isolate(),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    rt::scoped!(UniquePtrCpuProfiler, profiler = UniquePtrCpuProfiler::with_p(p));
    cpu_profiler::CpuProfiler::set_sampling_interval(profiler.arrow(), LONG_INTERVAL);
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler.arrow(),
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let platform = V8::get_current_platform();
    let start: isize = Platform::current_clock_time_milliseconds(platform);
    cpu_profiler::CpuProfiler::stop_profiling(profiler.arrow(), rt::EMPTY.as_ptr());
    let duration: isize = Platform::current_clock_time_milliseconds(platform).wrapping_sub(start);
    let _cmp = cmp_lt_impl_lhs_isize(duration, TimeDelta::in_milliseconds(WAIT_THRESHOLD_STATIC.p()));
    rt::check!(_cmp, v8_fatal, c"duration < kWaitThreshold.InMilliseconds()");
}

pub static REGISTER_TEST_FAST_STOP_PROFILING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fast_stop_profiling() {
    CcTest::construct(
        REGISTER_TEST_FAST_STOP_PROFILING.p(),
        Some(test_fast_stop_profiling),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FastStopProfiling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FAST_STOP_PROFILING.p());
}

pub const LONG_INTERVAL: TimeDelta = TimeDelta { delta: 10000000 };

pub const WAIT_THRESHOLD: TimeDelta = TimeDelta { delta: 5000000 };

pub static WAIT_THRESHOLD_STATIC: rt::Const<TimeDelta> = rt::Const::new(WAIT_THRESHOLD);

/// Tests that when current_profiles->size() is greater than the max allowable
/// number of concurrent profiles (100), we don't allow a new Profile to be
/// profiled
pub unsafe fn test_max_simultaneous_profiles() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    // Spin up first profiler. Verify that status is Started
    let first_status: CpuProfilingStatus = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfiler::start_profiling_cpu_profiling_options(
            profiler,
            v8_str(c"1us".as_ptr()),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    1,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = cmp_eq_impl_cpu_profiling_status(first_status, CpuProfilingStatus::Started);
    rt::check!(_cmp, v8_fatal, c"firstStatus == CpuProfilingStatus::kStarted");
    // Spin up profiler with same title. Verify that status is AlreadyStarted
    let started_status: CpuProfilingStatus = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfiler::start_profiling_cpu_profiling_options(
            profiler,
            v8_str(c"1us".as_ptr()),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    1,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = cmp_eq_impl_cpu_profiling_status(started_status, CpuProfilingStatus::AlreadyStarted);
    rt::check!(_cmp, v8_fatal, c"startedStatus == CpuProfilingStatus::kAlreadyStarted");
    // Spin up 99 more profilers, maxing out CpuProfilersCollection.
    // Check they all return status of Started
    let mut i: i32 = 2;
    while i <= CpuProfilesCollection::MAX_SIMULTANEOUS_PROFILES {
        let status: CpuProfilingStatus = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, CpuProfilingOptions);
            add_move_str(
                t_2.p(),
                {
                    to_string(t.p(), i);
                    t.live()
                },
                c"us".as_ptr(),
            );
            CpuProfiler::start_profiling_cpu_profiling_options(
                profiler,
                v8_str(<basic_string<i8>>::c_str(t_2.live())),
                {
                    CpuProfilingOptions::construct(
                        t_3.p(),
                        CpuProfilingMode::LeafNodeLineNumbers,
                        CpuProfilingOptions::NO_SAMPLE_LIMIT,
                        i,
                        MaybeLocal::<Context>::new(),
                        CpuProfileSource::Unspecified,
                    );
                    t_3.live()
                },
                UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            )
        };
        let _cmp = cmp_eq_impl_cpu_profiling_status(status, CpuProfilingStatus::Started);
        rt::check!(_cmp, v8_fatal, c"status == CpuProfilingStatus::kStarted");
        i += 1;
    }
    // Spin up 101st profiler. Verify status is ErrorTooManyProfilers
    let error_status: CpuProfilingStatus = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfiler::start_profiling_cpu_profiling_options(
            profiler,
            v8_str(c"101us".as_ptr()),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    2,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = cmp_eq_impl_cpu_profiling_status(error_status, CpuProfilingStatus::ErrorTooManyProfilers);
    rt::check!(_cmp, v8_fatal, c"errorStatus == CpuProfilingStatus::kErrorTooManyProfilers");
    // Clean up, otherwise will show a crash.
    let mut i: i32 = 1;
    while i <= CpuProfilesCollection::MAX_SIMULTANEOUS_PROFILES + 1 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    to_string(t.p(), i);
                    t.live()
                },
                c"us".as_ptr(),
            );
            CpuProfiler::stop_profiling(profiler, v8_str(<basic_string<i8>>::c_str(t_2.live())));
        }
        i += 1;
    }
}

pub static REGISTER_TEST_MAX_SIMULTANEOUS_PROFILES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_max_simultaneous_profiles() {
    CcTest::construct(
        REGISTER_TEST_MAX_SIMULTANEOUS_PROFILES.p(),
        Some(test_max_simultaneous_profiles),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MaxSimultaneousProfiles".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MAX_SIMULTANEOUS_PROFILES.p());
}

pub unsafe fn test_low_precision_sampling_start_stop_internal() {
    let isolate = CcTest::i_isolate();
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    rt::object!(code_observer = ProfilerCodeObserver::construct(isolate, storage));
    rt::local!(symbolizer = Symbolizer::construct(ProfilerCodeObserver::instruction_stream_map(code_observer)));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        false,
        /* sample_context_extractor */ None,
    );
    rt::scoped!(
        UniquePtrProfilerEventsProcessor,
        processor = UniquePtrProfilerEventsProcessor::with_p(p as *mut ProfilerEventsProcessor)
    );
    check!(Thread::start(processor.arrow() as *mut Thread), c"processor->Start()");
    ProfilerEventsProcessor::stop_synchronously(processor.arrow());
}

pub static REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_INTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_low_precision_sampling_start_stop_internal() {
    CcTest::construct(
        REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_INTERNAL.p(),
        Some(test_low_precision_sampling_start_stop_internal),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"LowPrecisionSamplingStartStopInternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_INTERNAL.p());
}

pub unsafe fn test_low_precision_sampling_start_stop_public() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    CpuProfiler::set_use_precise_sampling(cpu_profiler, false);
    let profile_name = v8_str(rt::EMPTY.as_ptr());
    CpuProfiler::start_profiling(cpu_profiler, profile_name, true);
    CpuProfiler::stop_profiling(cpu_profiler, profile_name);
    CpuProfiler::dispose(cpu_profiler);
}

pub static REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_PUBLIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_low_precision_sampling_start_stop_public() {
    CcTest::construct(
        REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_PUBLIC.p(),
        Some(test_low_precision_sampling_start_stop_public),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"LowPrecisionSamplingStartStopPublic".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_PUBLIC.p());
}

pub static NAMING_TEST_SOURCE: rt::Global<*const i8> = rt::Global::new(c"\n  (function testAssignmentPropertyNamedFunction() {\n    let object = {};\n    object.propNamed = function () {\n      CollectSample();\n    };\n    object.propNamed();\n  })();\n  ".as_ptr());

pub unsafe fn test_standard_naming() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    install_collect_sample_function(LocalContext::local(env));
    let profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::StandardNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    let profile_name = v8_str(rt::EMPTY.as_ptr());
    CpuProfiler::start_profiling(profiler, profile_name, false);
    compile_run_str(*NAMING_TEST_SOURCE.p());
    let profile = CpuProfiler::stop_profiling(profiler, profile_name);
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let toplevel = find_child(root, rt::EMPTY.as_ptr());
    let prop_assignment_named_test =
        get_child_context(LocalContext::local(env), toplevel, c"testAssignmentPropertyNamedFunction".as_ptr());
    check_2!(
        find_child(prop_assignment_named_test, rt::EMPTY.as_ptr()),
        c"FindChild(prop_assignment_named_test, \"\")"
    );
    CpuProfiler::dispose(profiler);
}

pub static REGISTER_TEST_STANDARD_NAMING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_standard_naming() {
    CcTest::construct(
        REGISTER_TEST_STANDARD_NAMING.p(),
        Some(test_standard_naming),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"StandardNaming".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STANDARD_NAMING.p());
}

pub unsafe fn test_debug_naming() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    install_collect_sample_function(LocalContext::local(env));
    let profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    let profile_name = v8_str(rt::EMPTY.as_ptr());
    CpuProfiler::start_profiling(profiler, profile_name, false);
    compile_run_str(*NAMING_TEST_SOURCE.p());
    let profile = CpuProfiler::stop_profiling(profiler, profile_name);
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let toplevel = find_child(root, rt::EMPTY.as_ptr());
    let prop_assignment_named_test =
        get_child_context(LocalContext::local(env), toplevel, c"testAssignmentPropertyNamedFunction".as_ptr());
    check_2!(
        find_child(prop_assignment_named_test, c"object.propNamed".as_ptr()),
        c"FindChild(prop_assignment_named_test, \"object.propNamed\")"
    );
    CpuProfiler::dispose(profiler);
}

pub static REGISTER_TEST_DEBUG_NAMING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_debug_naming() {
    CcTest::construct(
        REGISTER_TEST_DEBUG_NAMING.p(),
        Some(test_debug_naming),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DebugNaming".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEBUG_NAMING.p());
}

pub unsafe fn test_sample_limit() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    compile_run_str(c"\n    function start() {\n      let val = 1;\n      for (let i = 0; i < 10e3; i++) {\n        val = (val * 2) % 3;\n      }\n      return val;\n    }\n  ".as_ptr());
    // Take 100 samples of `start`, but set the max samples to 50.
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        50,
        Local::<Context>::new(),
        None,
    );
    check_eq!(v8_profiler::CpuProfile::get_samples_count(profile), 50, c"profile->GetSamplesCount() == 50");
}

pub static REGISTER_TEST_SAMPLE_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_limit() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_LIMIT.p(),
        Some(test_sample_limit),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_LIMIT.p());
}

/// Tests that a CpuProfile instance subsamples from a stream of tick samples
/// appropriately.
pub unsafe fn test_profliler_subsampling() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::construct(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p as *mut ProfilerEventsProcessor;
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging,
            profiles,
            symbolizer,
            processor,
            code_observer
        )
    );
    // Create a new CpuProfile that wants samples at 8us.
    rt::local!(profile, CpuProfile);
    {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfile::construct(
            profile,
            profiler,
            1,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    8,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let _profile = rt::guard(profile);
    // Verify that the first sample is always included.
    check!(
        CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(10)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(10))"
    );
    // 4 2us samples should result in one 8us sample.
    check!(
        !CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        !CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        !CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(2)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    // Profiles should expect the source sample interval to change, in which case
    // they should still take the first sample elapsed after their interval.
    check!(
        !CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        !CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        !CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(4)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(4))"
    );
    // Aligned samples (at 8us) are always included.
    check!(
        CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(8)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(8))"
    );
    // Samples with a rate of 0 should always be included.
    check!(
        CpuProfile::check_subsample(profile, TimeDelta::from_microseconds(0)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(0))"
    );
}

pub static REGISTER_TEST_PROFLILER_SUBSAMPLING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profliler_subsampling() {
    CcTest::construct(
        REGISTER_TEST_PROFLILER_SUBSAMPLING.p(),
        Some(test_profliler_subsampling),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ProflilerSubsampling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFLILER_SUBSAMPLING.p());
}

/// Tests that the base sampling rate of a CpuProfilesCollection is dynamically
/// chosen based on the GCD of its child profiles.
pub unsafe fn test_dynamic_resampling() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::construct(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p as *mut ProfilerEventsProcessor;
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging,
            profiles,
            symbolizer,
            processor,
            code_observer
        )
    );
    // Set a 1us base sampling rate, dividing all possible intervals.
    cpu_profiler::CpuProfiler::set_sampling_interval(profiler, TimeDelta::from_microseconds(1));
    // Verify that the sampling interval with no started profilers is unset.
    let _cmp = cmp_eq_impl_time_delta(CpuProfilesCollection::get_common_sampling_interval(profiles), TimeDelta::new());
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // Add a 10us profiler, verify that the base sampling interval is as high as
    // possible (10us).
    let id_10us: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            c"10us".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    10,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(10),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(10)");
    // Add a 5us profiler, verify that the base sampling interval is as high as
    // possible given a 10us and 5us profiler (5us).
    let id_5us: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            c"5us".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    5,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(5),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(5)");
    // Add a 3us profiler, verify that the base sampling interval is 1us (due to
    // coprime intervals).
    let id_3us: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            c"3us".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    3,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(1),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(1)");
    // Remove the 5us profiler, verify that the sample interval stays at 1us.
    CpuProfilesCollection::stop_profiling(profiles, id_5us);
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(1),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(1)");
    // Remove the 10us profiler, verify that the sample interval becomes 3us.
    CpuProfilesCollection::stop_profiling(profiles, id_10us);
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(3),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(3)");
    // Remove the 3us profiler, verify that the sample interval becomes unset.
    CpuProfilesCollection::stop_profiling(profiles, id_3us);
    let _cmp = cmp_eq_impl_time_delta(CpuProfilesCollection::get_common_sampling_interval(profiles), TimeDelta::new());
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
}

pub static REGISTER_TEST_DYNAMIC_RESAMPLING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dynamic_resampling() {
    CcTest::construct(
        REGISTER_TEST_DYNAMIC_RESAMPLING.p(),
        Some(test_dynamic_resampling),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DynamicResampling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DYNAMIC_RESAMPLING.p());
}

/// Ensures that when a non-unit base sampling interval is set on the profiler,
/// that the sampling rate gets snapped to the nearest multiple prior to GCD
/// computation.
pub unsafe fn test_dynamic_resampling_with_base_interval() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::construct(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::construct(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p = SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::construct(
        p,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p as *mut ProfilerEventsProcessor;
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging,
            profiles,
            symbolizer,
            processor,
            code_observer
        )
    );
    cpu_profiler::CpuProfiler::set_sampling_interval(profiler, TimeDelta::from_microseconds(7));
    // Verify that the sampling interval with no started profilers is unset.
    let _cmp = cmp_eq_impl_time_delta(CpuProfilesCollection::get_common_sampling_interval(profiles), TimeDelta::new());
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // Add a profiler with an unset sampling interval, verify that the common
    // sampling interval is equal to the base.
    let unset_id: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            c"unset".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(7),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(7)");
    CpuProfilesCollection::stop_profiling(profiles, unset_id);
    // Adding a 8us sampling interval rounds to a 14us base interval.
    let id_8us: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            c"8us".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    8,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(14),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(14)");
    // Adding a 4us sampling interval should cause a lowering to a 7us interval.
    let id_4us: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            c"4us".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    4,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(7),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(7)");
    // Removing the 4us sampling interval should restore the 14us sampling
    // interval.
    CpuProfilesCollection::stop_profiling(profiles, id_4us);
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(14),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(14)");
    // Removing the 8us sampling interval should unset the common sampling
    // interval.
    CpuProfilesCollection::stop_profiling(profiles, id_8us);
    let _cmp = cmp_eq_impl_time_delta(CpuProfilesCollection::get_common_sampling_interval(profiles), TimeDelta::new());
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // A sampling interval of 0us should enforce all profiles to have a sampling
    // interval of 0us (the only multiple of 0).
    cpu_profiler::CpuProfiler::set_sampling_interval(profiler, TimeDelta::from_microseconds(0));
    let id_5us: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilesCollection::start_profiling(
            profiles,
            c"5us".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    5,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = cmp_eq_impl_time_delta(
        CpuProfilesCollection::get_common_sampling_interval(profiles),
        TimeDelta::from_microseconds(0),
    );
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(0)");
    CpuProfilesCollection::stop_profiling(profiles, id_5us);
}

pub static REGISTER_TEST_DYNAMIC_RESAMPLING_WITH_BASE_INTERVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dynamic_resampling_with_base_interval() {
    CcTest::construct(
        REGISTER_TEST_DYNAMIC_RESAMPLING_WITH_BASE_INTERVAL.p(),
        Some(test_dynamic_resampling_with_base_interval),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DynamicResamplingWithBaseInterval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DYNAMIC_RESAMPLING_WITH_BASE_INTERVAL.p());
}

/// Tests that functions compiled after a started profiler is stopped are still
/// visible when the profiler is started again. (https://crbug.com/v8/9151)
pub unsafe fn test_bug9151_stale_code_entries() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    let profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::EagerLogging,
    );
    let profile_name = v8_str(rt::EMPTY.as_ptr());
    // Warm up the profiler to create the initial code map.
    CpuProfiler::start_profiling(profiler, profile_name, false);
    CpuProfiler::stop_profiling(profiler, profile_name);
    // Log a function compilation (executed once to force a compilation).
    compile_run_str(c"\n      function start() {\n        CollectSample();\n      }\n      start();\n  ".as_ptr());
    // Restart the profiler, and execute both the JS function and callback.
    CpuProfiler::start_profiling(profiler, profile_name, true);
    compile_run_str(c"start();".as_ptr());
    let profile = CpuProfiler::stop_profiling(profiler, profile_name);
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let toplevel = get_child_context(LocalContext::local(env), root, rt::EMPTY.as_ptr());
    let start = find_child_context(LocalContext::local(env), toplevel, c"start".as_ptr());
    check_2!(start, c"start");
    let callback = find_child_context(LocalContext::local(env), start, c"CollectSample".as_ptr());
    check_2!(callback, c"callback");
}

pub static REGISTER_TEST_BUG9151_STALE_CODE_ENTRIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bug9151_stale_code_entries() {
    CcTest::construct(
        REGISTER_TEST_BUG9151_STALE_CODE_ENTRIES.p(),
        Some(test_bug9151_stale_code_entries),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Bug9151StaleCodeEntries".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUG9151_STALE_CODE_ENTRIES.p());
}

/// Tests that functions from other contexts aren't recorded when filtering for
/// another context.
pub unsafe fn test_context_isolation() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        execution_env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::i_isolate(execution_env)));
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(LocalContext::local(execution_env));
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(execution_env), CpuProfilingLoggingMode::LazyLogging)
    );
    compile_run_str(c"\n    function optimized() {\n      CollectSample();\n    }\n\n    function unoptimized() {\n      CollectSample();\n    }\n\n    function start() {\n      // Test optimized functions\n      %PrepareFunctionForOptimization(optimized);\n      optimized();\n      optimized();\n      %OptimizeFunctionOnNextCall(optimized);\n      optimized();\n\n      // Test unoptimized functions\n      %NeverOptimizeFunction(unoptimized);\n      unoptimized();\n\n      // Test callback\n      CollectSample();\n    }\n  ".as_ptr());
    let function = get_function(LocalContext::local(execution_env), c"start".as_ptr());
    let same_context_profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        LocalContext::local(execution_env),
        None,
    );
    let root = v8_profiler::CpuProfile::get_top_down_root(same_context_profile);
    let start_node = find_child(root, c"start".as_ptr());
    check_2!(start_node, c"start_node");
    let optimized_node = find_child(start_node, c"optimized".as_ptr());
    check_2!(optimized_node, c"optimized_node");
    let unoptimized_node = find_child(start_node, c"unoptimized".as_ptr());
    check_2!(unoptimized_node, c"unoptimized_node");
    let callback_node = find_child(start_node, c"CollectSample".as_ptr());
    check_2!(callback_node, c"callback_node");
    {
        rt::object!(
            filter_env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let diff_context_profile = ProfilerHelper::run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            LocalContext::local(filter_env),
            None,
        );
        let diff_root = v8_profiler::CpuProfile::get_top_down_root(diff_context_profile);
        // Ensure that no children were recorded (including callbacks, builtins).
        check!(find_child(diff_root, c"start".as_ptr()).is_null(), c"!FindChild(diff_root, \"start\")");
        check_gt!(
            v8_profiler::CpuProfile::get_samples_count(diff_context_profile),
            0,
            c"diff_context_profile->GetSamplesCount() > 0"
        );
        let mut i: i32 = 0;
        while i < v8_profiler::CpuProfile::get_samples_count(diff_context_profile) {
            // GC State do not have a context
            // first frame and native code reports as external
            rt::check!(matches!(v8_profiler::CpuProfile::get_sample_state(diff_context_profile, i), StateTag::IDLE) || matches!(v8_profiler::CpuProfile::get_sample_state(diff_context_profile, i), StateTag::GC) || matches!(v8_profiler::CpuProfile::get_sample_state(diff_context_profile, i), StateTag::EXTERNAL), v8_fatal, c"diff_context_profile->GetSampleState(i) == StateTag::IDLE || diff_context_profile->GetSampleState(i) == StateTag::GC || diff_context_profile->GetSampleState(i) == StateTag::EXTERNAL");
            i += 1;
        }
    }
}

pub static REGISTER_TEST_CONTEXT_ISOLATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_isolation() {
    CcTest::construct(
        REGISTER_TEST_CONTEXT_ISOLATION.p(),
        Some(test_context_isolation),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ContextIsolation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_ISOLATION.p());
}

pub unsafe fn validate_embedder_state(profile: *mut v8_profiler::CpuProfile, expected_tag: EmbedderStateTag) {
    let mut i: i32 = 0;
    while i < v8_profiler::CpuProfile::get_samples_count(profile) {
        if matches!(v8_profiler::CpuProfile::get_sample_state(profile, i), StateTag::GC)
            || matches!(v8_profiler::CpuProfile::get_sample_state(profile, i), StateTag::LOGGING)
        {
            // Samples captured during a GC (including logging during GC) might not
            // have an EmbedderState
            check!(v8_profiler::CpuProfile::get_sample_embedder_state(profile, i) == expected_tag || matches!(v8_profiler::CpuProfile::get_sample_embedder_state(profile, i), EmbedderStateTag::EMPTY), c"profile->GetSampleEmbedderState(i) == expected_tag || profile->GetSampleEmbedderState(i) == EmbedderStateTag::EMPTY");
        } else {
            let _cmp = cmp_eq_impl_embedder_state_tag(
                v8_profiler::CpuProfile::get_sample_embedder_state(profile, i),
                expected_tag,
            );
            rt::check!(_cmp, v8_fatal, c"profile->GetSampleEmbedderState(i) == expected_tag");
        }
        i += 1;
    }
}

/// Tests that embedder states from other contexts aren't recorded
pub unsafe fn test_embedder_context_isolation() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        execution_env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _handle_scope = rt::scoped(HandleScope::new(LocalContext::i_isolate(execution_env)));
    let isolate = LocalContext::isolate(execution_env);
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(LocalContext::local(execution_env));
    let diff_context = Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    {
        check_null!(
            Isolate::current_embedder_state(CcTest::i_isolate()),
            c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
        );
        // prepare other embedder state
        rt::object!(scope = EmbedderStateScope::construct(isolate, diff_context, EmbedderStateTag::OTHER));
        let _cmp = cmp_eq_impl_embedder_state_tag(
            EmbedderState::get_state(Isolate::current_embedder_state(CcTest::i_isolate())),
            EmbedderStateTag::OTHER,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"CcTest::i_isolate()->current_embedder_state()->GetState() == EmbedderStateTag::OTHER"
        );
        rt::scoped!(
            ProfilerHelper,
            helper = ProfilerHelper::new(LocalContext::local(execution_env), CpuProfilingLoggingMode::LazyLogging)
        );
        compile_run_str(c"\n      function optimized() {\n        CollectSample();\n      }\n\n      function unoptimized() {\n        CollectSample();\n      }\n\n      function start() {\n        // Test optimized functions\n        %PrepareFunctionForOptimization(optimized);\n        optimized();\n        optimized();\n        %OptimizeFunctionOnNextCall(optimized);\n        optimized();\n\n        // Test unoptimized functions\n        %NeverOptimizeFunction(unoptimized);\n        unoptimized();\n\n        // Test callback\n        CollectSample();\n      }\n    ".as_ptr());
        let function = get_function(LocalContext::local(execution_env), c"start".as_ptr());
        let profile = ProfilerHelper::run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            LocalContext::local(execution_env),
            None,
        );
        validate_embedder_state(profile, EmbedderStateTag::EMPTY);
    }
    check_null!(
        Isolate::current_embedder_state(CcTest::i_isolate()),
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static REGISTER_TEST_EMBEDDER_CONTEXT_ISOLATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_context_isolation() {
    CcTest::construct(
        REGISTER_TEST_EMBEDDER_CONTEXT_ISOLATION.p(),
        Some(test_embedder_context_isolation),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"EmbedderContextIsolation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_CONTEXT_ISOLATION.p());
}

/// Tests that embedder states from same context are recorded
pub unsafe fn test_embedder_state_propagate() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        execution_env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::i_isolate(execution_env)));
    let isolate = LocalContext::isolate(execution_env);
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(LocalContext::local(execution_env));
    {
        // prepare embedder state
        rt::object!(
            embedder_state =
                EmbedderState::construct(isolate, LocalContext::local(execution_env), EmbedderStateTag::OTHER)
        );
        let _cmp =
            cmp_eq_impl_ptr_ptr::<EmbedderState>(Isolate::current_embedder_state(CcTest::i_isolate()), embedder_state);
        rt::check!(_cmp, v8_fatal, c"CcTest::i_isolate()->current_embedder_state() == &embedderState");
        rt::scoped!(
            ProfilerHelper,
            helper = ProfilerHelper::new(LocalContext::local(execution_env), CpuProfilingLoggingMode::LazyLogging)
        );
        compile_run_str(c"\n      function optimized() {\n        CollectSample();\n      }\n\n      function unoptimized() {\n        CollectSample();\n      }\n\n      function start() {\n        // Test optimized functions\n        %PrepareFunctionForOptimization(optimized);\n        optimized();\n        optimized();\n        %OptimizeFunctionOnNextCall(optimized);\n        optimized();\n\n        // Test unoptimized functions\n        %NeverOptimizeFunction(unoptimized);\n        unoptimized();\n\n        // Test callback\n        CollectSample();\n      }\n    ".as_ptr());
        let function = get_function(LocalContext::local(execution_env), c"start".as_ptr());
        let profile = ProfilerHelper::run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            LocalContext::local(execution_env),
            None,
        );
        validate_embedder_state(profile, EmbedderStateTag::OTHER);
    }
    check_null!(
        Isolate::current_embedder_state(CcTest::i_isolate()),
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static REGISTER_TEST_EMBEDDER_STATE_PROPAGATE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_state_propagate() {
    CcTest::construct(
        REGISTER_TEST_EMBEDDER_STATE_PROPAGATE.p(),
        Some(test_embedder_state_propagate),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"EmbedderStatePropagate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_STATE_PROPAGATE.p());
}

/// Tests that embedder states from same context are recorded
/// even after native context move
pub unsafe fn test_embedder_state_propagate_native_context_move() {
    // Reusing context addresses will cause this test to fail.
    if (*V8_FLAGS.p()).gc_global.to_bool()
        || (*V8_FLAGS.p()).stress_compaction.to_bool()
        || (*V8_FLAGS.p()).stress_incremental_marking.to_bool()
    {
        return;
    }
    // If no compaction is performed when a GC with stack is invoked (which
    // happens, e.g., with conservative stack scanning), this test will fail.
    if !(*V8_FLAGS.p()).compact_with_stack.to_bool() {
        return;
    }
    if (*V8_FLAGS.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    if (*V8_FLAGS.p()).precise_object_pinning.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(manual_gc_scope = ManualGCScope::construct(*CC_TEST_ISOLATE.p() as *mut Isolate));
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
    let _scope = rt::scoped(HandleScope::new(CcTest::i_isolate()));
    // Ensures that the context isn't allocated on a NEVER_EVACUATE page.
    abandon_currently_free_memory(Heap::old_space(Isolate::heap(CcTest::i_isolate())) as *mut PagedSpace);
    rt::object!(
        execution_env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(execution_env);
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(LocalContext::local(execution_env));
    {
        // prepare embedder state
        rt::object!(
            embedder_state =
                EmbedderState::construct(isolate, LocalContext::local(execution_env), EmbedderStateTag::OTHER)
        );
        let _cmp =
            cmp_eq_impl_ptr_ptr::<EmbedderState>(Isolate::current_embedder_state(CcTest::i_isolate()), embedder_state);
        rt::check!(_cmp, v8_fatal, c"CcTest::i_isolate()->current_embedder_state() == &embedderState");
        let initial_address =
            EmbedderState::native_context_address(Isolate::current_embedder_state(CcTest::i_isolate()));
        check!(
            !BasePage::never_evacuate(NormalPage::from_address(initial_address) as *const BasePage),
            c"!NormalPage::FromAddress(initial_address)->never_evacuate()"
        );
        // Install a function that triggers the native context to be moved.
        let move_func_template = FunctionTemplate::make(
            LocalContext::isolate(execution_env),
            TestEmbedderStatePropagateNativeContextMoveClosure::to_fn(
                &TestEmbedderStatePropagateNativeContextMoveClosure { _empty: 0 },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let move_func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const move_func_template),
            LocalContext::local(execution_env),
        ));
        Function::set_name(Local::<Function>::arrow(&raw const move_func), v8_str(c"ForceNativeContextMove".as_ptr()));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(execution_env))),
            LocalContext::local(execution_env),
            Local::<Value>::from_local(v8_str(c"ForceNativeContextMove".as_ptr())),
            Local::<Value>::from_local_function(move_func),
        ));
        rt::scoped!(
            ProfilerHelper,
            helper = ProfilerHelper::new(LocalContext::local(execution_env), CpuProfilingLoggingMode::LazyLogging)
        );
        compile_run_str(
            c"\n      function start() {\n        ForceNativeContextMove();\n        CollectSample();\n      }\n    "
                .as_ptr(),
        );
        let function = get_function(LocalContext::local(execution_env), c"start".as_ptr());
        let profile = ProfilerHelper::run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            LocalContext::local(execution_env),
            None,
        );
        validate_embedder_state(profile, EmbedderStateTag::OTHER);
        let new_address = EmbedderState::native_context_address(Isolate::current_embedder_state(CcTest::i_isolate()));
        let _cmp = cmp_ne_impl_usize(initial_address, new_address);
        rt::check!(_cmp, v8_fatal, c"initial_address != new_address");
    }
    check_null!(
        Isolate::current_embedder_state(CcTest::i_isolate()),
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static REGISTER_TEST_EMBEDDER_STATE_PROPAGATE_NATIVE_CONTEXT_MOVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_state_propagate_native_context_move() {
    CcTest::construct(
        REGISTER_TEST_EMBEDDER_STATE_PROPAGATE_NATIVE_CONTEXT_MOVE.p(),
        Some(test_embedder_state_propagate_native_context_move),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"EmbedderStatePropagateNativeContextMove".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_STATE_PROPAGATE_NATIVE_CONTEXT_MOVE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEmbedderStatePropagateNativeContextMoveClosure {
    pub _empty: u8,
}

impl TestEmbedderStatePropagateNativeContextMoveClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        force_evacuation_candidate(NormalPage::from_heap_object(Isolate::raw_native_context(isolate).base));
        invoke_major_gc(Isolate::heap(isolate));
    }
}

/// Sentinel value returned by the test extractor. Must be a non-null,
/// non-trivial bit pattern so we can distinguish "extractor ran and stored
/// its value" from "context never set" (nullptr) and from accidental write
/// of zero/one. The extractor counter records how many times the extractor
/// was invoked, for sanity-checking.
pub static SAMPLE_CONTEXT_SENTINEL: rt::Const<*mut rt::c_void> = rt::Const::new(3405705229usize as *mut rt::c_void);

pub static G_EXTRACTOR_CALL_COUNT: rt::Global<AtomicI32> = rt::Global::zeroed();

pub unsafe fn test_sample_context_extractor_with_isolate(p1: *mut v8_isolate::Isolate) -> *mut rt::c_void {
    AtomicBaseTrue::<i32>::fetch_add(G_EXTRACTOR_CALL_COUNT.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_RELAXED);
    *SAMPLE_CONTEXT_SENTINEL.p()
}

/// Samples are requested explicitly rather than waiting for the sampling
/// thread, so that the expectations below hold regardless of how slowly the
/// build under test executes.
pub const COLLECT_SAMPLE_COUNT: i32 = 10;

pub static SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE: rt::Global<*const i8> =
    rt::Global::new(c"function start() {\n  for (var i = 0; i < 10; i++) {\n    CollectSample();\n  }\n}\n".as_ptr());

/// Tests that an embedder SampleContextExtractor installed via
/// CpuProfiler::set_sample_context_extractor is invoked for each sample and its
/// return value is retrievable through CpuProfile::get_sample_context.
pub unsafe fn test_sample_context_extractor() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    AtomicBaseI32::store(&raw mut (*G_EXTRACTOR_CALL_COUNT.p()).base.base, 0, MEMORY_ORDER_RELAXED);
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        Some(test_sample_context_extractor_with_isolate),
    );
    // Every explicitly collected sample is recorded, plus the stack captured
    // when profiling started, plus however many the sampling thread managed.
    check_ge!(
        v8_profiler::CpuProfile::get_samples_count(profile),
        c"profile->GetSamplesCount() >= kCollectSampleCount"
    );
    // Every sample carries the value the extractor returned, whichever path
    // captured it. Any other value would mean V8 mangled the pointer in
    // transit.
    let mut i: i32 = 0;
    while i < v8_profiler::CpuProfile::get_samples_count(profile) {
        let _cmp =
            cmp_eq_impl_void(*SAMPLE_CONTEXT_SENTINEL.p(), v8_profiler::CpuProfile::get_sample_context(profile, i));
        rt::check!(_cmp, v8_fatal, c"kSampleContextSentinel == profile->GetSampleContext(i)");
        i += 1;
    }
    // The extractor runs once per captured sample, including any that were
    // dropped before reaching the profile.
    check_ge!(
        AtomicBaseI32::load(&raw const (*G_EXTRACTOR_CALL_COUNT.p()).base.base, MEMORY_ORDER_RELAXED),
        v8_profiler::CpuProfile::get_samples_count(profile),
        c"g_extractor_call_count.load(std::memory_order_relaxed) >= profile->GetSamplesCount()"
    );
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR.p(),
        Some(test_sample_context_extractor),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR.p());
}

/// Tests that when no extractor is installed on the CpuProfiler, every
/// sample's get_sample_context() returns nullptr (i.e. the default carries
/// through, no spurious writes).
pub unsafe fn test_sample_context_extractor_absent() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    // helper.Run() installs no extractor by default.
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    check_ge!(
        v8_profiler::CpuProfile::get_samples_count(profile),
        c"profile->GetSamplesCount() >= kCollectSampleCount"
    );
    let mut i: i32 = 0;
    while i < v8_profiler::CpuProfile::get_samples_count(profile) {
        check_null!(
            v8_profiler::CpuProfile::get_sample_context(profile, i),
            c"(profile->GetSampleContext(i)) == nullptr"
        );
        i += 1;
    }
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_ABSENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor_absent() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_ABSENT.p(),
        Some(test_sample_context_extractor_absent),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractorAbsent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_ABSENT.p());
}

// Tests that two CpuProfiler instances on the same isolate keep their
// extractors isolated from one another: each only sees the value its own
// extractor returned.

pub static EXTRACTOR_A_SENTINEL: rt::Const<*mut rt::c_void> = rt::Const::new(2863311530usize as *mut rt::c_void);

pub static EXTRACTOR_B_SENTINEL: rt::Const<*mut rt::c_void> = rt::Const::new(3149642683usize as *mut rt::c_void);

pub unsafe fn extractor_a(p1: *mut v8_isolate::Isolate) -> *mut rt::c_void { *EXTRACTOR_A_SENTINEL.p() }

pub unsafe fn extractor_b(p1: *mut v8_isolate::Isolate) -> *mut rt::c_void { *EXTRACTOR_B_SENTINEL.p() }

pub unsafe fn test_sample_context_extractor_per_profiler_isolation() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    let profiler_a = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    let profiler_b = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    CpuProfiler::set_sample_context_extractor(profiler_a, Some(extractor_a));
    CpuProfiler::set_sample_context_extractor(profiler_b, Some(extractor_b));
    let name_a = v8_str(c"profile_a".as_ptr());
    let name_b = v8_str(c"profile_b".as_ptr());
    let result_a = CpuProfiler::start_string(profiler_a, name_a, /* record_samples */ true);
    let result_b = CpuProfiler::start_string(profiler_b, name_b, /* record_samples */ true);
    check!(
        matches!(result_a.status, CpuProfilingStatus::Started),
        c"result_a.status == v8::CpuProfilingStatus::kStarted"
    );
    check!(
        matches!(result_b.status, CpuProfilingStatus::Started),
        c"result_b.status == v8::CpuProfilingStatus::kStarted"
    );
    // CpuProfiler::collect_sample fans out to every profiler on the isolate, so
    // both profiles receive each of these samples.
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const function),
        LocalContext::local(env),
        Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&LocalContext::local(env)))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let profile_a = CpuProfiler::stop_profiling(profiler_a, name_a);
    let profile_b = CpuProfiler::stop_profiling(profiler_b, name_b);
    check_2!(profile_a, c"profile_a");
    check_2!(profile_b, c"profile_b");
    // Each profile must contain only its own sentinel — confirming the
    // extractor is scoped to its CpuProfiler instance.
    check_ge!(
        v8_profiler::CpuProfile::get_samples_count(profile_a),
        c"profile_a->GetSamplesCount() >= kCollectSampleCount"
    );
    let mut i: i32 = 0;
    while i < v8_profiler::CpuProfile::get_samples_count(profile_a) {
        let _cmp =
            cmp_eq_impl_void(*EXTRACTOR_A_SENTINEL.p(), v8_profiler::CpuProfile::get_sample_context(profile_a, i));
        rt::check!(_cmp, v8_fatal, c"kExtractorASentinel == profile_a->GetSampleContext(i)");
        i += 1;
    }
    check_ge!(
        v8_profiler::CpuProfile::get_samples_count(profile_b),
        c"profile_b->GetSamplesCount() >= kCollectSampleCount"
    );
    let mut i: i32 = 0;
    while i < v8_profiler::CpuProfile::get_samples_count(profile_b) {
        let _cmp =
            cmp_eq_impl_void(*EXTRACTOR_B_SENTINEL.p(), v8_profiler::CpuProfile::get_sample_context(profile_b, i));
        rt::check!(_cmp, v8_fatal, c"kExtractorBSentinel == profile_b->GetSampleContext(i)");
        i += 1;
    }
    v8_profiler::CpuProfile::delete(profile_a);
    v8_profiler::CpuProfile::delete(profile_b);
    CpuProfiler::dispose(profiler_a);
    CpuProfiler::dispose(profiler_b);
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_PER_PROFILER_ISOLATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor_per_profiler_isolation() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_PER_PROFILER_ISOLATION.p(),
        Some(test_sample_context_extractor_per_profiler_isolation),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractorPerProfilerIsolation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_PER_PROFILER_ISOLATION.p());
}

/// Tests that the extractor installed on a CpuProfiler is read anew each time
/// it starts profiling, so it can be replaced or removed between sessions.
pub unsafe fn test_sample_context_extractor_replaced() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    for session in rt::each_in(TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED_SESSIONS.p()) {
        let profile = ProfilerHelper::run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            Local::<Context>::new(),
            (*session).extractor,
        );
        check_ge!(
            v8_profiler::CpuProfile::get_samples_count(profile),
            c"profile->GetSamplesCount() >= kCollectSampleCount"
        );
        let mut i: i32 = 0;
        while i < v8_profiler::CpuProfile::get_samples_count(profile) {
            let _cmp = cmp_eq_impl_void((*session).expected, v8_profiler::CpuProfile::get_sample_context(profile, i));
            rt::check!(_cmp, v8_fatal, c"session.expected == profile->GetSampleContext(i)");
            i += 1;
        }
        v8_profiler::CpuProfile::delete(profile);
    }
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor_replaced() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED.p(),
        Some(test_sample_context_extractor_replaced),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractorReplaced".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSampleContextExtractorReplacedStruct {
    pub extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    pub expected: *mut rt::c_void,
}

pub static TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED_SESSIONS: rt::Const<[TestSampleContextExtractorReplacedStruct; 3]> =
    rt::Const::new([
        TestSampleContextExtractorReplacedStruct {
            extractor: Some(extractor_a),
            expected: 2863311530usize as *mut rt::c_void,
        },
        TestSampleContextExtractorReplacedStruct {
            extractor: Some(extractor_b),
            expected: 3149642683usize as *mut rt::c_void,
        },
        TestSampleContextExtractorReplacedStruct { extractor: None, expected: std::ptr::null_mut::<rt::c_void>() },
    ]);

/// Tests that the extractor keeps being invoked for as long as the CpuProfiler
/// records any profile, including after the profile that was active when it
/// started profiling has stopped.
pub unsafe fn test_sample_context_extractor_outlives_first_profile() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    install_collect_sample_function(LocalContext::local(env));
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(LocalContext::local(env), c"start".as_ptr());
    let profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    CpuProfiler::set_sample_context_extractor(profiler, Some(extractor_a));
    let first = v8_str(c"first".as_ptr());
    let second = v8_str(c"second".as_ptr());
    // record_samples
    rt::check!(
        matches!(CpuProfiler::start_string(profiler, first, true).status, CpuProfilingStatus::Started),
        v8_fatal,
        c"profiler->Start(first, true).status == v8::CpuProfilingStatus::kStarted"
    );
    // record_samples
    rt::check!(
        matches!(CpuProfiler::start_string(profiler, second, true).status, CpuProfilingStatus::Started),
        v8_fatal,
        c"profiler->Start(second, true).status == v8::CpuProfilingStatus::kStarted"
    );
    v8_profiler::CpuProfile::delete(CpuProfiler::stop_profiling(profiler, first));
    MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const function),
        LocalContext::local(env),
        Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&LocalContext::local(env)))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    // Stopping the last profile drains all samples still queued for it.
    let profile = CpuProfiler::stop_profiling(profiler, second);
    check_2!(profile, c"profile");
    check_ge!(
        v8_profiler::CpuProfile::get_samples_count(profile),
        c"profile->GetSamplesCount() >= kCollectSampleCount"
    );
    let mut i: i32 = 0;
    while i < v8_profiler::CpuProfile::get_samples_count(profile) {
        let _cmp = cmp_eq_impl_void(*EXTRACTOR_A_SENTINEL.p(), v8_profiler::CpuProfile::get_sample_context(profile, i));
        rt::check!(_cmp, v8_fatal, c"kExtractorASentinel == profile->GetSampleContext(i)");
        i += 1;
    }
    v8_profiler::CpuProfile::delete(profile);
    CpuProfiler::dispose(profiler);
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_OUTLIVES_FIRST_PROFILE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor_outlives_first_profile() {
    CcTest::construct(
        REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_OUTLIVES_FIRST_PROFILE.p(),
        Some(test_sample_context_extractor_outlives_first_profile),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractorOutlivesFirstProfile".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_OUTLIVES_FIRST_PROFILE.p());
}

/// Tests that when a native context that's being filtered is moved, we continue
/// to track its execution.
pub unsafe fn test_context_filter_moved_native_context() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(manual_gc_scope = ManualGCScope::construct(*CC_TEST_ISOLATE.p() as *mut Isolate));
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::i_isolate(env)));
    {
        // Install collect_sample callback for more deterministic sampling.
        install_collect_sample_function(LocalContext::local(env));
        // Install a function that triggers the native context to be moved.
        let move_func_template = FunctionTemplate::make(
            LocalContext::isolate(env),
            TestContextFilterMovedNativeContextClosure::to_fn(&TestContextFilterMovedNativeContextClosure {
                _empty: 0,
            }),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let move_func = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const move_func_template),
            LocalContext::local(env),
        ));
        Function::set_name(Local::<Function>::arrow(&raw const move_func), v8_str(c"ForceNativeContextMove".as_ptr()));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"ForceNativeContextMove".as_ptr())),
            Local::<Value>::from_local_function(move_func),
        ));
        rt::scoped!(
            ProfilerHelper,
            helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
        );
        compile_run_str(
            c"\n      function start() {\n        ForceNativeContextMove();\n        CollectSample();\n      }\n    "
                .as_ptr(),
        );
        let function = get_function(LocalContext::local(env), c"start".as_ptr());
        let profile = ProfilerHelper::run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            LocalContext::local(env),
            None,
        );
        let root = v8_profiler::CpuProfile::get_top_down_root(profile);
        let start_node = find_child(root, c"start".as_ptr());
        check_2!(start_node, c"start_node");
        // Verify that after moving the native context, collect_sample is still
        // recorded.
        let callback_node = find_child(start_node, c"CollectSample".as_ptr());
        check_2!(callback_node, c"callback_node");
    }
}

pub static REGISTER_TEST_CONTEXT_FILTER_MOVED_NATIVE_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_filter_moved_native_context() {
    CcTest::construct(
        REGISTER_TEST_CONTEXT_FILTER_MOVED_NATIVE_CONTEXT.p(),
        Some(test_context_filter_moved_native_context),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ContextFilterMovedNativeContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_FILTER_MOVED_NATIVE_CONTEXT.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestContextFilterMovedNativeContextClosure {
    pub _empty: u8,
}

impl TestContextFilterMovedNativeContextClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut Isolate;
        force_evacuation_candidate(NormalPage::from_heap_object(Isolate::raw_native_context(isolate).base));
        invoke_major_gc(Isolate::heap(isolate));
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EntryCountMode {
    All,
    OnlyInlined,
}

/// Count the number of unique source positions.
pub unsafe fn get_source_position_entry_count(isolate: *mut Isolate, source: *const i8, mode: EntryCountMode) -> i32 {
    rt::scoped!(UnorderedSetIsize, raw_position_set = UnorderedSetIsize::new());
    let function = cast::<DirectHandle<objects::Object>, DirectHandle<JSFunction>, JSFunction, objects::Object>(
        Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run_str(source)) as *const Data),
    );
    if JSFunction::active_tier_is_ignition(function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate))
    {
        return -1;
    }
    let code = DirectHandle::<Code>::with_object(
        JSFunction::code(function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
        isolate,
    );
    rt::local!(
        iterator = SourcePositionTableIterator::construct(
            checked_cast_tagged::<
                TrustedByteArray,
                Tagged<TrustedByteArray>,
                TrustedByteArray,
                CastTraitsTrustedByteArray,
                (),
            >(Code::source_position_table(code.arrow().arrow().arrow())),
            IterationFilter::JavaScriptOnly,
            FunctionEntryFilter::SkipFunctionEntry
        )
    );
    while !SourcePositionTableIterator::done(iterator) {
        if matches!(mode, EntryCountMode::All) || SourcePositionTableIterator::source_position(iterator).is_inlined() {
            UnorderedSetIsize::insert(
                &raw mut raw_position_set,
                &mut SourcePositionTableIterator::source_position(iterator).raw(),
            );
        }
        SourcePositionTableIterator::advance(iterator);
    }
    UnorderedSetIsize::size(&raw const raw_position_set) as i32
}

pub unsafe fn test_detailed_source_position_api() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).detailed_line_info, false);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = v8_isolate::Isolate::make(create_params);
    let source: *const i8 = c"function fib(i) {  if (i <= 1) return 1;   return fib(i - 1) +         fib(i - 2);}%PrepareFunctionForOptimization(fib);\nfib(5);%OptimizeFunctionOnNextCall(fib);fib(5);fib".as_ptr();
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let i_isolate = isolate as *mut Isolate;
        check!(
            !Isolate::needs_detailed_optimized_code_line_info(i_isolate),
            c"!i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let non_detailed_positions = get_source_position_entry_count(i_isolate, source, EntryCountMode::All);
        CpuProfiler::use_detailed_source_positions_for_profiling(isolate);
        check!(
            Isolate::needs_detailed_optimized_code_line_info(i_isolate),
            c"i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let detailed_positions = get_source_position_entry_count(i_isolate, source, EntryCountMode::All);
        check!((non_detailed_positions == -1 && detailed_positions == -1) || non_detailed_positions <= detailed_positions, c"(non_detailed_positions == -1 && detailed_positions == -1) || non_detailed_positions <= detailed_positions");
    }
    v8_isolate::Isolate::dispose(isolate);
}

pub static REGISTER_TEST_DETAILED_SOURCE_POSITION_API: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_detailed_source_position_api() {
    CcTest::construct(
        REGISTER_TEST_DETAILED_SOURCE_POSITION_API.p(),
        Some(test_detailed_source_position_api),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DetailedSourcePositionAPI".as_ptr(),
        true,
        false,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DETAILED_SOURCE_POSITION_API.p());
}

pub unsafe fn test_detailed_source_position_api_inlining() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).detailed_line_info, false);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_inline, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = v8_isolate::Isolate::make(create_params);
    let source: *const i8 = c"\n    function foo(x) {\n      return bar(x) + 1;\n    }\n\n    function bar(x) {\n      var y = 1;\n      for (var i = 0; i < x; ++i) {\n        y = y * x;\n      }\n      return x;\n    }\n\n    %EnsureFeedbackVectorForFunction(bar);\n    %PrepareFunctionForOptimization(foo);\n    foo(5);\n    %OptimizeFunctionOnNextCall(foo);\n    foo(5);\n    foo;\n  ".as_ptr();
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let i_isolate = isolate as *mut Isolate;
        check!(
            !Isolate::needs_detailed_optimized_code_line_info(i_isolate),
            c"!i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let non_detailed_positions = get_source_position_entry_count(i_isolate, source, EntryCountMode::All);
        let non_detailed_inlined_positions =
            get_source_position_entry_count(i_isolate, source, EntryCountMode::OnlyInlined);
        CpuProfiler::use_detailed_source_positions_for_profiling(isolate);
        check!(
            Isolate::needs_detailed_optimized_code_line_info(i_isolate),
            c"i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let detailed_positions = get_source_position_entry_count(i_isolate, source, EntryCountMode::All);
        let detailed_inlined_positions =
            get_source_position_entry_count(i_isolate, source, EntryCountMode::OnlyInlined);
        if non_detailed_positions == -1 {
            check_eq!(non_detailed_positions, detailed_positions, c"non_detailed_positions == detailed_positions");
        } else {
            check_le_2!(non_detailed_positions, detailed_positions, c"non_detailed_positions <= detailed_positions");
            check_le_2!(
                non_detailed_inlined_positions,
                detailed_inlined_positions,
                c"non_detailed_inlined_positions <= detailed_inlined_positions"
            );
        }
    }
    v8_isolate::Isolate::dispose(isolate);
}

pub static REGISTER_TEST_DETAILED_SOURCE_POSITION_API_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_detailed_source_position_api_inlining() {
    CcTest::construct(
        REGISTER_TEST_DETAILED_SOURCE_POSITION_API_INLINING.p(),
        Some(test_detailed_source_position_api_inlining),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DetailedSourcePositionAPI_Inlining".as_ptr(),
        true,
        false,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DETAILED_SOURCE_POSITION_API_INLINING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiReceiver {
    pub result: Flags<ApiCheckerResult, u8>,
}

impl FastApiReceiver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { result: <Flags<ApiCheckerResult, u8>>::from_flag_api_checker_result(ApiCheckerResult::NotCalled) }
    }

    #[inline]
    pub unsafe fn fast_callback(receiver_obj: Local<Object>, argument: i32, options: *mut FastApiCallbackOptions) {
        // TODO(mslekova): The fallback is not used by the test. Replace this
        // with a CHECK.
        check!(
            is_valid_unwrap_object(Local::<Object>::deref(&raw const receiver_obj)),
            c"IsValidUnwrapObject(*receiver_obj)"
        );
        let receiver =
            get_internal_field::<Self>(Local::<Object>::deref(&raw const receiver_obj), FAST_API_RECEIVER_TAG);
        <Flags<ApiCheckerResult, u8>>::bitor_assign(&raw mut (*receiver).result, ApiCheckerResult::FastCalled);
        // Artificially slow down the callback with a predictable amount of time.
        // This ensures the test has a relatively stable run time on various
        // platforms and protects it from flakyness.
        OS::sleep(TimeDelta::from_milliseconds(100));
    }

    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let receiver_obj = Local::<Object>::deref(&FunctionCallbackInfo::<Value>::this_(info));
        if !is_valid_unwrap_object(receiver_obj) {
            v8_isolate::Isolate::throw_error::<26, 26>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Called with a non-object.\0"),
            );
            return;
        }
        let receiver = get_internal_field::<Self>(receiver_obj, FAST_API_RECEIVER_TAG);
        <Flags<ApiCheckerResult, u8>>::bitor_assign(&raw mut (*receiver).result, ApiCheckerResult::SlowCalled);
    }

    #[inline]
    pub unsafe fn did_call_fast(this: *const Self) -> bool {
        bitand_4::<ApiCheckerResult, u8>((*this).result, ApiCheckerResult::FastCalled).to_u8() != 0
    }

    #[inline]
    pub unsafe fn did_call_slow(this: *const Self) -> bool {
        bitand_4::<ApiCheckerResult, u8>((*this).result, ApiCheckerResult::SlowCalled).to_u8() != 0
    }
}

pub unsafe fn create_api_code(env: *mut LocalContext) -> Local<Function> {
    let foo_name: *const i8 = c"foo".as_ptr();
    let script: *const i8 = c"function foo(arg) {  for (let i = 0; i < arg; ++i) { receiver.api_func(i); }}%PrepareFunctionForOptimization(foo);foo(42); foo(42);%OptimizeFunctionOnNextCall(foo);".as_ptr();
    compile_run_str(script);
    get_function(LocalContext::local(env), foo_name)
}

pub unsafe fn test_can_start_stop_profiler_with_titles_and_ids() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging
        )
    );
    let anonymous_id_1: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilingOptions::construct(
            t.p(),
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::<Context>::new(),
            CpuProfileSource::Unspecified,
        );
        cpu_profiler::CpuProfiler::start_profiling(
            profiler,
            t.live(),
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let title_id: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler,
            c"title".as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let anonymous_id_2: u32 = {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilingOptions::construct(
            t.p(),
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::<Context>::new(),
            CpuProfileSource::Unspecified,
        );
        cpu_profiler::CpuProfiler::start_profiling(
            profiler,
            t.live(),
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    check_ne_4!(anonymous_id_1, title_id, c"anonymous_id_1 != title_id");
    check_ne_4!(anonymous_id_1, anonymous_id_2, c"anonymous_id_1 != anonymous_id_2");
    check_ne_4!(anonymous_id_2, title_id, c"anonymous_id_2 != title_id");
    let profile_with_title = cpu_profiler::CpuProfiler::stop_profiling(profiler, c"title".as_ptr());
    check_2!(profile_with_title, c"profile_with_title");
    check_eq_2!(title_id, CpuProfile::id(profile_with_title), c"title_id == profile_with_title->id()");
    let profile_with_id = cpu_profiler::CpuProfiler::stop_profiling_u32(profiler, anonymous_id_1);
    check_2!(profile_with_id, c"profile_with_id");
    check_eq_2!(anonymous_id_1, CpuProfile::id(profile_with_id), c"anonymous_id_1 == profile_with_id->id()");
    let profile_with_id_2 = cpu_profiler::CpuProfiler::stop_profiling_u32(profiler, anonymous_id_2);
    check_2!(profile_with_id_2, c"profile_with_id_2");
    check_eq_2!(anonymous_id_2, CpuProfile::id(profile_with_id_2), c"anonymous_id_2 == profile_with_id_2->id()");
}

pub static REGISTER_TEST_CAN_START_STOP_PROFILER_WITH_TITLES_AND_IDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_can_start_stop_profiler_with_titles_and_ids() {
    CcTest::construct(
        REGISTER_TEST_CAN_START_STOP_PROFILER_WITH_TITLES_AND_IDS.p(),
        Some(test_can_start_stop_profiler_with_titles_and_ids),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CanStartStopProfilerWithTitlesAndIds".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAN_START_STOP_PROFILER_WITH_TITLES_AND_IDS.p());
}

pub unsafe fn test_no_profiling_protector_cpu_profiler() {
    if (*V8_FLAGS.p()).jitless.to_bool() {
        return;
    }
    rt::object!(scope_turbofan = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbofan, true));
    rt::object!(scope_maglev = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev, true));
    rt::object!(
        scope_allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
    );
    CcTest::initialize_vm();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let i_isolate = isolate as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let receiver_templ = FunctionTemplate::make(
        isolate,
        TestNoProfilingProtectorCPUProfilerClosure::to_fn(&TestNoProfilingProtectorCPUProfilerClosure { _empty: 0 }),
        Local::<Data>::from_local_value(Local::<Value>::new()),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let api_func_str: *const i8 = c"api_func".as_ptr();
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        api_func_str,
        Local::<Data>::from_local_function_template(receiver_templ),
        NONE,
    );
    let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
        Local::<Value>::from_local_object(object),
    )
    .check();
    // Prepare the code.
    let function = create_api_code(env);
    let i_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&raw const function)),
    );
    check!(
        !Code::is_optimized_code(
            JSFunction::code(i_function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)).arrow()
        ),
        c"!i_function->code(i_isolate)->is_optimized_code()"
    );
    compile_run_str(c"foo(42);".as_ptr());
    let code = DirectHandle::<Code>::with_object(
        JSFunction::code(i_function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)),
        i_isolate,
    );
    check!(Code::is_optimized_code(code.arrow().arrow().arrow()), c"code->is_optimized_code()");
    check!(!Code::marked_for_deoptimization(code.arrow().arrow().arrow()), c"!code->marked_for_deoptimization()");
    check!(Protectors::is_no_profiling_intact(i_isolate), c"Protectors::IsNoProfilingIntact(i_isolate)");
    // Setup and start CPU profiler.
    let num_runs_arg: i32 = 100;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(LocalContext::isolate(env), num_runs_arg))];
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::EagerLogging)
    );
    // Run some code to ensure that interrupt request that should invalidate
    // NoProfilingProtector is processed.
    compile_run_str(c"(function () {})();".as_ptr());
    // Enabling of the profiler should trigger code deoptimization.
    check!(!Protectors::is_no_profiling_intact(i_isolate), c"!Protectors::IsNoProfilingIntact(i_isolate)");
    check!(Code::marked_for_deoptimization(code.arrow().arrow().arrow()), c"code->marked_for_deoptimization()");
    // Optimize function again, now it should be compiled with support for
    // Api functions profiling.
    compile_run_str(c"%OptimizeFunctionOnNextCall(foo); foo(55);".as_ptr());
    let external_samples: u32 = 1000;
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        0,
        external_samples,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    // Check that generated profile has the expected structure.
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let foo_node = get_child_context(LocalContext::local(env), root, c"foo".as_ptr());
    let api_func_node = get_child_context(LocalContext::local(env), foo_node, api_func_str);
    check_not_null!(api_func_node, c"(api_func_node) != nullptr");
    let _cmp =
        cmp_eq_impl_source_type(CpuProfileNode::get_source_type(api_func_node), CpuProfileNodeSourceType::Callback);
    rt::check!(_cmp, v8_fatal, c"api_func_node->GetSourceType() == CpuProfileNode::kCallback");
    // Ensure the API function frame appears only once in the stack trace.
    let api_func_node2 = find_child_context(LocalContext::local(env), api_func_node, api_func_str);
    check_null!(api_func_node2, c"(api_func_node2) == nullptr");
    let foo_ticks = CpuProfileNode::get_hit_count(foo_node) as i32;
    let api_func_ticks = CpuProfileNode::get_hit_count(api_func_node) as i32;
    // Check that at least 80% of the samples in foo hit the fast callback.
    let _cmp = cmp_le_impl(foo_ticks, api_func_ticks as f64 * 0.2);
    rt::check!(_cmp, v8_fatal, c"foo_ticks <= api_func_ticks * 0.2");
    // The following constant in the CHECK is because above we expect at least
    // 1000 samples with EXTERNAL type (see external_samples). Since the only
    // thing that generates those kind of samples is the fast callback, then
    // we're supposed to have close to 1000 ticks in its node. Since the CPU
    // profiler is nondeterministic, we've allowed for some slack, otherwise
    // this could be 1000 instead of 800.
    check_ge!(api_func_ticks, 800, c"api_func_ticks >= 800");
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_NO_PROFILING_PROTECTOR_CPU_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_profiling_protector_cpu_profiler() {
    CcTest::construct(
        REGISTER_TEST_NO_PROFILING_PROTECTOR_CPU_PROFILER.p(),
        Some(test_no_profiling_protector_cpu_profiler),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NoProfilingProtectorCPUProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_PROFILING_PROTECTOR_CPU_PROFILER.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNoProfilingProtectorCPUProfilerClosure {
    pub _empty: u8,
}

impl TestNoProfilingProtectorCPUProfilerClosure {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        // Artificially slow down the callback with a predictable amount of
        // time. This ensures the test has a relatively stable run time on
        // various platforms and protects it from flakyness.
        OS::sleep(TimeDelta::from_milliseconds(100));
    }
}

pub unsafe fn test_fast_api_cpu_profiler() {
    // None of the following configurations include JSCallReducer.
    if (*V8_FLAGS.p()).jitless.to_bool() {
        return;
    }
    rt::object!(scope_turbofan = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbofan, true));
    rt::object!(
        scope_turbo_fast_api_calls = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbo_fast_api_calls, true)
    );
    rt::object!(
        scope_allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
    );
    rt::object!(
        scope_prof_browser_mode = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).prof_browser_mode, false)
    );
    rt::object!(scope_maglev = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev, false));
    rt::object!(
        scope_optimize_on_next_call_optimizes_to_maglev =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).optimize_on_next_call_optimizes_to_maglev, false)
    );
    CcTest::initialize_vm();
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let i_isolate = isolate as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    // Setup the fast call.
    let mut receiver = FastApiReceiver::new();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let c_func = CFunction::make::<
        unsafe fn(usize, i32, *mut FastApiCallbackOptions),
        CFunctionBuilderWithFunctionObjectI32Void,
    >(Some(FastApiReceiver::fast_callback_plain), Int64Representation::Number);
    let receiver_templ = FunctionTemplate::make(
        isolate,
        Some(FastApiReceiver::slow_callback),
        Local::<Data>::from_local_value(Local::<Value>::new()),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        &raw const c_func,
        0,
        0,
        0,
    );
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        V8_WRAPPER_OBJECT_INDEX + 1,
    );
    let api_func_str: *const i8 = c"api_func".as_ptr();
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
        isolate,
        api_func_str,
        Local::<Data>::from_local_function_template(receiver_templ),
        NONE,
    );
    let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    Object::set_aligned_pointer_in_internal_field(
        Local::<Object>::arrow(&raw const object),
        V8_WRAPPER_OBJECT_INDEX,
        &raw mut receiver as *mut rt::c_void,
        FAST_API_RECEIVER_TAG,
    );
    let num_runs_arg: i32 = 100;
    Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"receiver".as_ptr())),
        Local::<Value>::from_local_object(object),
    )
    .check();
    // Prepare the code.
    let function = create_api_code(env);
    // Setup and start CPU profiler.
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(LocalContext::isolate(env), num_runs_arg))];
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::EagerLogging)
    );
    // TODO(mslekova): We could tweak the following count to reduce test
    // runtime, while still keeping the test stable.
    let external_samples: u32 = 1000;
    let profile = ProfilerHelper::run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        arraysize_2!(args),
        0,
        external_samples,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    // Check if the fast and slow callbacks got executed.
    check!(FastApiReceiver::did_call_fast(&raw const receiver), c"receiver.DidCallFast()");
    check!(FastApiReceiver::did_call_slow(&raw const receiver), c"receiver.DidCallSlow()");
    check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    // Check that generated profile has the expected structure.
    let root = v8_profiler::CpuProfile::get_top_down_root(profile);
    let foo_node = get_child_context(LocalContext::local(env), root, c"foo".as_ptr());
    let api_func_node = get_child_context(LocalContext::local(env), foo_node, api_func_str);
    check_not_null!(api_func_node, c"(api_func_node) != nullptr");
    let _cmp =
        cmp_eq_impl_source_type(CpuProfileNode::get_source_type(api_func_node), CpuProfileNodeSourceType::Callback);
    rt::check!(_cmp, v8_fatal, c"api_func_node->GetSourceType() == CpuProfileNode::kCallback");
    // Ensure the API function frame appears only once in the stack trace.
    let api_func_node2 = find_child_context(LocalContext::local(env), api_func_node, api_func_str);
    check_null!(api_func_node2, c"(api_func_node2) == nullptr");
    // Check that the CodeEntry is the expected one, i.e. the fast callback.
    let code_entry = ProfileNode::entry(api_func_node as *const ProfileNode);
    let instruction_stream_map =
        cpu_profiler::CpuProfiler::code_map_for_test(CpuProfile::cpu_profiler(profile as *const CpuProfile));
    let expected_code_entry = InstructionStreamMap::find_entry(
        instruction_stream_map,
        c_func.get_address() as usize,
        std::ptr::null_mut::<usize>(),
    );
    let _cmp = cmp_eq_impl_ptr_ptr::<CodeEntry>(code_entry, expected_code_entry);
    rt::check!(_cmp, v8_fatal, c"code_entry == expected_code_entry");
    let foo_ticks = CpuProfileNode::get_hit_count(foo_node) as i32;
    let api_func_ticks = CpuProfileNode::get_hit_count(api_func_node) as i32;
    // Check that at least 80% of the samples in foo hit the fast callback.
    let _cmp = cmp_le_impl(foo_ticks, api_func_ticks as f64 * 0.2);
    rt::check!(_cmp, v8_fatal, c"foo_ticks <= api_func_ticks * 0.2");
    // The following constant in the CHECK is because above we expect at least
    // 1000 samples with EXTERNAL type (see external_samples). Since the only
    // thing that generates those kind of samples is the fast callback, then
    // we're supposed to have close to 1000 ticks in its node. Since the CPU
    // profiler is nondeterministic, we've allowed for some slack, otherwise
    // this could be 1000 instead of 800.
    check_ge!(api_func_ticks, 800, c"api_func_ticks >= 800");
    v8_profiler::CpuProfile::delete(profile);
}

pub static REGISTER_TEST_FAST_API_CPU_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fast_api_cpu_profiler() {
    CcTest::construct(
        REGISTER_TEST_FAST_API_CPU_PROFILER.p(),
        Some(test_fast_api_cpu_profiler),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FastApiCPUProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FAST_API_CPU_PROFILER.p());
}

pub unsafe fn test_bytecode_flush_events_eager_logging() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbofan, false);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).optimize_for_size, false);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).always_sparkplug, false);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).flush_bytecode, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // This test is not compatible with conservative stack scanning, as it
    // expects that the compilation cache is flushed after a number of GCs.
    if (*V8_FLAGS.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(manual_gc_scope = ManualGCScope::construct(*CC_TEST_ISOLATE.p() as *mut Isolate));
    CcTest::initialize_vm();
    let isolate = CcTest::isolate();
    let i_isolate = CcTest::i_isolate();
    let factory = Isolate::factory(i_isolate);
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct(
            i_isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::EagerLogging
        )
    );
    let instruction_stream_map = cpu_profiler::CpuProfiler::code_map_for_test(profiler);
    {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        Context::enter(Local::<Context>::arrow(&Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        )));
        let source: *const i8 = c"function foo() {  var x = 42;  var y = 42;  var z = x + y;};foo()".as_ptr();
        let foo_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        // This compile will add the code to the compilation cache.
        {
            let _inner_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
            compile_run_str(source);
        }
        // Check function is compiled.
        let func_value = DirectHandle::<objects::Object>::from_handle(
            objects::Object::get_property_isolate(
                i_isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_global_object(Isolate::global_object(i_isolate)),
                DirectHandle::<Name>::from_direct_handle(foo_name),
            )
            .to_handle_checked(),
        );
        check!(is_js_function(func_value.deref_object()), c"IsJSFunction(*func_value)");
        let function =
            cast::<DirectHandle<objects::Object>, DirectHandle<JSFunction>, JSFunction, objects::Object>(func_value);
        check!(
            SharedFunctionInfo::is_compiled(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
            c"function->shared()->is_compiled()"
        );
        let compiled_data = SharedFunctionInfo::get_bytecode_array_isolate(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            i_isolate,
        );
        let bytecode_start = BytecodeArray::get_first_bytecode_address(compiled_data.arrow());
        check_2!(
            InstructionStreamMap::find_entry(instruction_stream_map, bytecode_start, std::ptr::null_mut::<usize>()),
            c"instruction_stream_map->FindEntry(bytecode_start)"
        );
        // The code will survive at least two GCs.
        invoke_major_gc(CcTest::heap());
        invoke_major_gc(CcTest::heap());
        check!(
            SharedFunctionInfo::is_compiled(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
            c"function->shared()->is_compiled()"
        );
        SharedFunctionInfo::ensure_old_for_testing(JSFunction::shared(function.arrow().arrow().arrow()));
        invoke_major_gc(CcTest::heap());
        // foo should no longer be in the compilation cache
        check!(
            !SharedFunctionInfo::is_compiled(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
            c"!function->shared()->is_compiled()"
        );
        check!(
            !JSFunction::is_compiled(function.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_isolate)),
            c"!function->is_compiled(i_isolate)"
        );
        check!(
            InstructionStreamMap::find_entry(instruction_stream_map, bytecode_start, std::ptr::null_mut::<usize>())
                .is_null(),
            c"!instruction_stream_map->FindEntry(bytecode_start)"
        );
    }
}

pub static REGISTER_TEST_BYTECODE_FLUSH_EVENTS_EAGER_LOGGING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bytecode_flush_events_eager_logging() {
    CcTest::construct(
        REGISTER_TEST_BYTECODE_FLUSH_EVENTS_EAGER_LOGGING.p(),
        Some(test_bytecode_flush_events_eager_logging),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"BytecodeFlushEventsEagerLogging".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BYTECODE_FLUSH_EVENTS_EAGER_LOGGING.p());
}

/// Ensure that unused code entries are removed after GC with eager logging.
pub unsafe fn test_clear_unused_with_eager_logging() {
    rt::object!(manual_gc = ManualGCScope::construct(*CC_TEST_ISOLATE.p() as *mut Isolate));
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::construct(code_observer, isolate, storage);
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::EagerLogging,
            profiles,
            std::ptr::null_mut::<Symbolizer>(),
            std::ptr::null_mut::<ProfilerEventsProcessor>(),
            code_observer
        )
    );
    let instruction_stream_map = cpu_profiler::CpuProfiler::code_map_for_test(profiler);
    let initial_size = InstructionStreamMap::size(instruction_stream_map);
    let profiler_size = cpu_profiler::CpuProfiler::get_estimated_memory_usage(profiler);
    {
        // Create and run a new script and function, generating 2 code objects.
        // Do this in a new context, so that some_func isn't retained by the
        // context's global object past this scope.
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        compile_run_str(c"function some_func() {}some_func();".as_ptr());
        check_gt_2!(
            InstructionStreamMap::size(instruction_stream_map),
            initial_size,
            c"instruction_stream_map->size() > initial_size"
        );
        check_gt_2!(
            cpu_profiler::CpuProfiler::get_estimated_memory_usage(profiler),
            profiler_size,
            c"profiler.GetEstimatedMemoryUsage() > profiler_size"
        );
        check_gt_2!(
            cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
            profiler_size,
            c"profiler.GetAllProfilersMemorySize(isolate) > profiler_size"
        );
    }
    // Clear the compilation cache so that there are no more references to the
    // given two functions.
    CompilationCache::clear(Isolate::compilation_cache(isolate));
    invoke_major_gc(CcTest::heap());
    // Verify that the InstructionStreamMap's size is unchanged post-GC.
    check_eq_3!(
        InstructionStreamMap::size(instruction_stream_map),
        initial_size,
        c"instruction_stream_map->size() == initial_size"
    );
    check_eq_3!(
        cpu_profiler::CpuProfiler::get_estimated_memory_usage(profiler),
        profiler_size,
        c"profiler.GetEstimatedMemoryUsage() == profiler_size"
    );
    check_eq_3!(
        cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
        profiler_size,
        c"profiler.GetAllProfilersMemorySize(isolate) == profiler_size"
    );
}

pub static REGISTER_TEST_CLEAR_UNUSED_WITH_EAGER_LOGGING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_clear_unused_with_eager_logging() {
    CcTest::construct(
        REGISTER_TEST_CLEAR_UNUSED_WITH_EAGER_LOGGING.p(),
        Some(test_clear_unused_with_eager_logging),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ClearUnusedWithEagerLogging".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CLEAR_UNUSED_WITH_EAGER_LOGGING.p());
}

/// Ensure that ProfilerCodeObserver doesn't compute estimated size when race
/// condition potential
pub unsafe fn test_skip_estimated_size_when_active_profiling() {
    rt::object!(manual_gc = ManualGCScope::construct(*CC_TEST_ISOLATE.p() as *mut Isolate));
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::construct(profiles, isolate);
    rt::local!(profiler, cpu_profiler::CpuProfiler);
    let p = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::construct(p, isolate, storage);
    cpu_profiler::CpuProfiler::construct_with_test_profiles(
        profiler,
        isolate,
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::EagerLogging,
        profiles,
        std::ptr::null_mut::<Symbolizer>(),
        std::ptr::null_mut::<ProfilerEventsProcessor>(),
        p,
    );
    let _profiler = rt::guard(profiler);
    check_gt_3!(
        cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
        0,
        c"profiler.GetAllProfilersMemorySize(isolate) > 0"
    );
    check_gt_3!(
        cpu_profiler::CpuProfiler::get_estimated_memory_usage(profiler),
        0,
        c"profiler.GetEstimatedMemoryUsage() > 0"
    );
    {
        rt::temp!(t, CpuProfilingOptions);
        cpu_profiler::CpuProfiler::start_profiling_str(
            profiler,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::construct(
                    t.p(),
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::<Context>::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let _cmp = cmp_eq_impl_13::<usize, i32>(cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate), 0);
    rt::check!(_cmp, v8_fatal, c"profiler.GetAllProfilersMemorySize(isolate) == 0");
    let _cmp = cmp_eq_impl_13::<usize, i32>(cpu_profiler::CpuProfiler::get_estimated_memory_usage(profiler), 0);
    rt::check!(_cmp, v8_fatal, c"profiler.GetEstimatedMemoryUsage() == 0");
    cpu_profiler::CpuProfiler::stop_profiling(profiler, rt::EMPTY.as_ptr());
    check_gt_3!(
        cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
        0,
        c"profiler.GetAllProfilersMemorySize(isolate) > 0"
    );
    check_gt_3!(
        cpu_profiler::CpuProfiler::get_estimated_memory_usage(profiler),
        0,
        c"profiler.GetEstimatedMemoryUsage() > 0"
    );
}

pub static REGISTER_TEST_SKIP_ESTIMATED_SIZE_WHEN_ACTIVE_PROFILING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_skip_estimated_size_when_active_profiling() {
    CcTest::construct(
        REGISTER_TEST_SKIP_ESTIMATED_SIZE_WHEN_ACTIVE_PROFILING.p(),
        Some(test_skip_estimated_size_when_active_profiling),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SkipEstimatedSizeWhenActiveProfiling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SKIP_ESTIMATED_SIZE_WHEN_ACTIVE_PROFILING.p());
}

pub unsafe fn test_cpu_profile_json_serialization() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::make(
        LocalContext::isolate(env),
        CpuProfilingNamingMode::DebugNaming,
        CpuProfilingLoggingMode::LazyLogging,
    );
    let name = v8_str(c"1".as_ptr());
    CpuProfiler::start_profiling(cpu_profiler, name, false);
    let profile = CpuProfiler::stop_profiling(cpu_profiler, name);
    check_2!(profile, c"profile");
    rt::scoped!(TestJSONStream, stream = TestJSONStream::new());
    v8_profiler::CpuProfile::serialize(
        profile,
        &raw mut stream as *mut OutputStream,
        CpuProfileSerializationFormat::JSON,
    );
    v8_profiler::CpuProfile::delete(profile);
    CpuProfiler::dispose(cpu_profiler);
    check_gt!(TestJSONStream::size(&raw mut stream), 0, c"stream.size() > 0");
    check_eq!(1, TestJSONStream::eos_signaled(&raw mut stream), c"1 == stream.eos_signaled()");
    let mut json = rt::room!(UniqueArray<i8>);
    <UniqueArray<i8>>::new_for_overwrite(&raw mut json, TestJSONStream::size(&raw mut stream) as usize);
    let _json = rt::guard(&raw mut json);
    TestJSONStream::write_to(&raw mut stream, Vector::<i8>::from_span(<UniqueArray<i8>>::as_span(&raw const json)));
    // Verify that snapshot string is valid JSON.
    let json_res = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
        OneByteResource::new(Vector::<i8>::from_span(<UniqueArray<i8>>::as_span(&raw const json))),
    );
    let json_string =
        MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_external_one_byte(
            LocalContext::isolate(env),
            json_res as *mut ExternalOneByteStringResource,
        ));
    let context = Context::make(
        LocalContext::isolate(env),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    let profile_parse_result = MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
        context,
        json_string,
        optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
    ));
    check!(!profile_parse_result.base.base.is_empty(), c"!profile_parse_result.IsEmpty()");
    check!(
        Value::is_object(Local::<Value>::arrow(&raw const profile_parse_result)),
        c"profile_parse_result->IsObject()"
    );
    let profile_obj = profile_parse_result.as_();
    check!(
        Value::is_array(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const profile_obj),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"nodes".as_ptr()))
        )))),
        c"profile_obj->Get(env.local(), v8_str(\"nodes\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Value::is_number(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const profile_obj),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"startTime".as_ptr()))
        )))),
        c"profile_obj->Get(env.local(), v8_str(\"startTime\")) .ToLocalChecked() ->IsNumber()"
    );
    check!(
        Value::is_number(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const profile_obj),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"endTime".as_ptr()))
        )))),
        c"profile_obj->Get(env.local(), v8_str(\"endTime\")) .ToLocalChecked() ->IsNumber()"
    );
    check!(
        Value::is_array(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const profile_obj),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"samples".as_ptr()))
        )))),
        c"profile_obj->Get(env.local(), v8_str(\"samples\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Value::is_array(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const profile_obj),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"timeDeltas".as_ptr()))
        )))),
        c"profile_obj->Get(env.local(), v8_str(\"timeDeltas\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Number::value(Local::<Number>::arrow(
            &MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"startTime".as_ptr()))
            ))
            .as_number()
        )) > 0.0,
        c"profile_obj->Get(env.local(), v8_str(\"startTime\")) .ToLocalChecked() .As<v8::Number>() ->Value() > 0"
    );
    check!(
        Number::value(Local::<Number>::arrow(
            &MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"endTime".as_ptr()))
            ))
            .as_number()
        )) > 0.0,
        c"profile_obj->Get(env.local(), v8_str(\"endTime\")) .ToLocalChecked() .As<v8::Number>() ->Value() > 0"
    );
}

pub static REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profile_json_serialization() {
    CcTest::construct(
        REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION.p(),
        Some(test_cpu_profile_json_serialization),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CpuProfileJSONSerialization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION.p());
}

pub unsafe fn test_cpu_profile_json_serialization_with_escaped_strings() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    // Script URL contains JSON-special characters: double-quote and backslash.
    let origin_url: *const i8 = c"test/\"quoted\"/\\path.js".as_ptr();
    let script = compile_with_origin_str_str(c"%NeverOptimizeFunction(foo);\nfunction foo() {\n  var n = 0;\n  for (var i = 0; i < 1e5; i++) n += i;\n  return n;\n}\n".as_ptr(), origin_url, false);
    check!(!script.base.base.is_empty(), c"!script.IsEmpty()");
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const script),
        LocalContext::local(env),
    ));
    let foo = get_function(LocalContext::local(env), c"foo".as_ptr());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(LocalContext::local(env), CpuProfilingLoggingMode::LazyLogging)
    );
    let profile = ProfilerHelper::run(
        &raw mut helper,
        foo,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::<Context>::new(),
        None,
    );
    // Walk the profile tree to confirm a node with the special URL exists.
    let mut found_special_url = false;
    rt::scoped!(VectorCpuProfileNode, stack = VectorCpuProfileNode::new());
    VectorCpuProfileNode::push_back_move_move(&raw mut stack, v8_profiler::CpuProfile::get_top_down_root(profile));
    while !VectorCpuProfileNode::empty(&raw const stack) {
        let node = *VectorCpuProfileNode::back(&raw mut stack);
        VectorCpuProfileNode::pop_back(&raw mut stack);
        if strcmp(CpuProfileNode::get_script_resource_name_str(node), origin_url) == 0 {
            found_special_url = true;
            break;
        }
        let mut i: i32 = 0;
        while i < CpuProfileNode::get_children_count(node) {
            VectorCpuProfileNode::push_back_move_move(&raw mut stack, CpuProfileNode::get_child(node, i));
            i += 1;
        }
    }
    check!(found_special_url, c"found_special_url");
    // If the escaping is broken, json parse will fail
    rt::scoped!(TestJSONStream, stream = TestJSONStream::new());
    v8_profiler::CpuProfile::serialize(
        profile,
        &raw mut stream as *mut OutputStream,
        CpuProfileSerializationFormat::JSON,
    );
    v8_profiler::CpuProfile::delete(profile);
    check_gt!(TestJSONStream::size(&raw mut stream), 0, c"stream.size() > 0");
    check_eq!(1, TestJSONStream::eos_signaled(&raw mut stream), c"1 == stream.eos_signaled()");
    let mut json = rt::room!(UniqueArray<i8>);
    <UniqueArray<i8>>::new_for_overwrite(&raw mut json, TestJSONStream::size(&raw mut stream) as usize);
    let _json = rt::guard(&raw mut json);
    TestJSONStream::write_to(&raw mut stream, Vector::<i8>::from_span(<UniqueArray<i8>>::as_span(&raw const json)));
    let json_res = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
        OneByteResource::new(Vector::<i8>::from_span(<UniqueArray<i8>>::as_span(&raw const json))),
    );
    let json_string =
        MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_external_one_byte(
            LocalContext::isolate(env),
            json_res as *mut ExternalOneByteStringResource,
        ));
    let context = Context::make(
        LocalContext::isolate(env),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
        context,
        json_string,
        optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
    ));
}

pub static REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION_WITH_ESCAPED_STRINGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profile_json_serialization_with_escaped_strings() {
    CcTest::construct(
        REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION_WITH_ESCAPED_STRINGS.p(),
        Some(test_cpu_profile_json_serialization_with_escaped_strings),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CpuProfileJSONSerializationWithEscapedStrings".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION_WITH_ESCAPED_STRINGS.p());
}

pub unsafe fn test_unaligned_fast_c_call_fp() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    // We want to construct a fake stack that looks like an EntryFrame,
    // but with an unaligned next_fast_c_call_fp.

    // Allocate some memory to act as our stack.
    rt::local!(stack, [u8; 1024]);
    let fp = &raw mut (*stack)[512] as usize;
    let sp = fp.wrapping_sub(128);
    let pc = Code::instruction_start(Builtins::code(Isolate::builtins(isolate), builtin::JSEntry).arrow());
    // Set up the EntryFrame layout.
    // We need frame type to be ENTRY.
    *memory::<usize>(fp.wrapping_add(TypedFrameConstants::FRAME_TYPE_OFFSET as usize)) =
        StackFrame::type_to_marker(StackFrame::ENTRY) as usize;
    // Set up NEXT_FAST_CALL_FRAME_FP_OFFSET
    *memory::<usize>(fp.wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_FP_OFFSET as usize)) =
        fp.wrapping_add(1); // Unaligned but valid stack address!
    // Set up NEXT_EXIT_FRAME_FP_OFFSET to a valid value just in case
    *memory::<usize>(fp.wrapping_add(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET as usize)) = fp.wrapping_add(128); // valid-ish
    // Iterate over it.
    rt::local!(it = StackFrameIteratorForProfilerForTesting::construct(isolate, pc, fp, sp, NULL_ADDRESS, sp));
    // Advance should safely terminate because has_valid_exit_if_entry_frame will
    // return false when it sees the unaligned fast C call FP, instead of doing an
    // unaligned read.
    while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
        StackFrameIteratorForProfilerForTesting::advance(it);
    }
}

pub static REGISTER_TEST_UNALIGNED_FAST_C_CALL_FP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_unaligned_fast_c_call_fp() {
    CcTest::construct(
        REGISTER_TEST_UNALIGNED_FAST_C_CALL_FP.p(),
        Some(test_unaligned_fast_c_call_fp),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"UnalignedFastCCallFP".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UNALIGNED_FAST_C_CALL_FP.p());
}

pub unsafe fn test_unaligned_frame_pointer() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let stack_size: usize = 1024;
    rt::local!(stack, rt::Align8<array<u8, 1024>>);
    (*stack).0 = array::<u8, 1024> { __elems: [0; 1024] };
    let stack_base = array::<u8, 1024>::data(&raw mut (*stack).0) as usize;
    let sp = stack_base.wrapping_add(128);
    let fp = stack_base.wrapping_add(512);
    let caller_fp = stack_base.wrapping_add(768);
    let js_entry_sp = stack_base.wrapping_add(stack_size);
    let pc = Code::instruction_start(Builtins::code(Isolate::builtins(isolate), builtin::JSEntry).arrow());
    // Case 1: Top-most FP register is unaligned (e.g. interrupted in a signal
    // handler or frame-pointer-less C++ code).
    {
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(
                isolate,
                pc,
                fp.wrapping_add(1),
                sp,
                NULL_ADDRESS,
                js_entry_sp
            )
        );
        check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), c"it.done()");
    }
    // Case 2: Aligned top frame whose saved caller FP slot is unaligned.
    {
        *memory::<usize>(fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize)) =
            StackFrame::type_to_marker(StackFrame::INTERNAL) as usize;
        *memory::<usize>(fp + CommonFrameConstants::CALLER_FP_OFFSET as usize) = caller_fp.wrapping_add(1);
        *memory::<usize>(fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize)) = pc;
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(isolate, pc, fp, sp, NULL_ADDRESS, js_entry_sp)
        );
        check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), c"it.done()");
    }
    // Case 3: EntryFrame whose saved ExitFrame FP points to an unaligned SP.
    {
        let exit_fp = caller_fp;
        let unaligned_exit_sp = exit_fp.wrapping_sub(64).wrapping_add(1);
        *memory::<usize>(fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize)) =
            StackFrame::type_to_marker(StackFrame::ENTRY) as usize;
        *memory::<usize>(fp.wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_FP_OFFSET as usize)) = NULL_ADDRESS;
        *memory::<usize>(fp.wrapping_add(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET as usize)) = exit_fp;
        *memory::<usize>(exit_fp.wrapping_add(TypedFrameConstants::FRAME_TYPE_OFFSET as usize)) =
            StackFrame::type_to_marker(StackFrame::EXIT) as usize;
        *memory::<usize>(exit_fp.wrapping_add(ExitFrameConstants::SP_OFFSET as usize)) = unaligned_exit_sp;
        write_unaligned_value::<usize>(unaligned_exit_sp.wrapping_sub(PC_ON_STACK_SIZE as usize), pc);
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(isolate, pc, fp, sp, NULL_ADDRESS, js_entry_sp)
        );
        check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), c"it.done()");
    }
    // Case 4: Unaligned IsolateData::fast_c_call_caller_fp.
    {
        let unaligned_fp = fp.wrapping_add(1);
        *memory::<usize>(IsolateData::fast_c_call_caller_pc_address(Isolate::isolate_data_mut(isolate))) = pc;
        *memory::<usize>(IsolateData::fast_c_call_caller_fp_address(Isolate::isolate_data_mut(isolate))) = unaligned_fp;
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(
                isolate,
                pc,
                unaligned_fp,
                sp,
                NULL_ADDRESS,
                js_entry_sp
            )
        );
        *memory::<usize>(IsolateData::fast_c_call_caller_fp_address(Isolate::isolate_data_mut(isolate))) = NULL_ADDRESS;
        *memory::<usize>(IsolateData::fast_c_call_caller_pc_address(Isolate::isolate_data_mut(isolate))) = NULL_ADDRESS;
        check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), c"it.done()");
    }
    // Case 5: Frameless bytecode handler PC with unaligned SP (and no LR).
    {
        let unaligned_sp = sp.wrapping_add(1);
        let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
        let bytecode_handler_pc = EmbeddedData::instruction_start_of_bytecode_handlers(&raw const embedded_data);
        let interp_entry_pc =
            EmbeddedData::instruction_start_of(&raw const embedded_data, builtin::InterpreterEnterAtBytecode);
        write_unaligned_value::<usize>(unaligned_sp, interp_entry_pc);
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(
                isolate,
                bytecode_handler_pc,
                fp,
                unaligned_sp,
                NULL_ADDRESS,
                js_entry_sp
            )
        );
        check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), c"it.done()");
    }
}

pub static REGISTER_TEST_UNALIGNED_FRAME_POINTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_unaligned_frame_pointer() {
    CcTest::construct(
        REGISTER_TEST_UNALIGNED_FRAME_POINTER.p(),
        Some(test_unaligned_frame_pointer),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"UnalignedFramePointer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UNALIGNED_FRAME_POINTER.p());
}
