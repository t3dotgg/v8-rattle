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

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::{v8_isolate, v8_local_handle, v8_object, v8_primitive};
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceConfig, TraceObject, TraceWriter, TracingController};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_embedder_state_scope::{EmbedderStateScope, EmbedderStateTag, embedder_state_tag};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{CFunction, FastApiCallbackOptions, Int64Representation};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, GetIsolate, PropertyCallbackInfo};
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_isolate::{CreateParams, IsolateScope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_locker::{Locker, Unlocker};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{Boolean, Integer, Name, Number};
use crate::include::v8_profiler::{
    CpuProfile, CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNodeSourceType, CpuProfileSerializationFormat,
    CpuProfileSource, CpuProfiler, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode,
    CpuProfilingOptions, CpuProfilingStatus, LineTick,
};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_unwinder::StateTag;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalScriptOrigin, optional_2};
use crate::lib::span::span;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_string, eq_str, string, strstr_str};
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetIsize;
use crate::lib::vector::vector;
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::flags::{ApiCheckerResultFlags, bitand_4};
use crate::src::base::logging::{
    check, check_2, check_eq, check_eq_2, check_eq_3, check_ge, check_gt, check_gt_2, check_le, check_lt, check_ne,
    check_not_null, check_null, fatal, v8_fatal,
};
use crate::src::base::macros::arraysize_2;
use crate::src::base::memory::{memory, write_unaligned_value};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strings::snprintf;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{FunctionEntryFilter, IterationFilter, SourcePositionTableIterator};
use crate::src::common::globals::{AllocationType, PC_ON_STACK_SIZE};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason_to_string};
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::frame_constants::{CommonFrameConstants, ExitFrameConstants, TypedFrameConstants};
use crate::src::execution::frames::{StackFrame, StackFrameIteratorForProfilerForTesting};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::x64::frame_constants_x64::EntryFrameConstants;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::heap::normal_page::NormalPage;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::{cast, checked_cast_tagged};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::{is_bytecode_array_heap_object, is_js_function};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{CastTraitsTrustedByteArray, Object};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::{cpu_profiler, profile_generator};
use crate::src::profiler::cpu_profiler::{ProfilerCodeObserver, ProfilerEventsProcessor, SamplingEventsProcessor};
use crate::src::profiler::profile_generator::{
    CodeEntryStorage, CpuProfilesCollection, IDLE_ENTRY_NAME, LineAndColumn, PROGRAM_ENTRY_NAME, ProfileNode,
    SourcePositionTable, UNRESOLVED_FUNCTION_NAME,
};
use crate::src::profiler::profiler_listener::ProfilerListener;
use crate::src::profiler::symbolizer::Symbolizer;
use crate::src::profiler::tick_sample::TickSample;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::printf;
use crate::test_::cctest::cctest::{
    ApiCheckerResult, CC_TEST_ISOLATE, CcTest, CcTestExtensionId, LocalContext, V8_WRAPPER_OBJECT_INDEX,
    compile_run_checked, compile_run_str, compile_with_origin_str_str, get_internal_field, is_valid_unwrap_object,
    v8_compile_str, v8_str,
};
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_time_delta;
use crate::test_::cctest::heap::heap_utils::{
    ManualEvacuationCandidatesSelectionScope, ManualGCScope, abandon_currently_free_memory, force_evacuation_candidate,
    invoke_major_gc,
};
use crate::test_::cctest::jsonstream_helper::{OneByteResource, TestJSONStream};
use crate::test_::cctest::profiler_extension::{LAST_PROFILE, ProfilerExtension};
use crate::test_::common::flag_utils::FlagScope;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

pub const FAST_API_RECEIVER_TAG: u16 = 1;

// Helper methods

pub unsafe fn collect_sample(info: Ptr<FunctionCallbackInfo<Value>>) {
    CpuProfiler::collect_sample(info.get_isolate(), optional_2::from_nullopt_t(NULLOPT));
}

pub unsafe fn collect_sample_plain(p0: *const FunctionCallbackInfo<Value>) { collect_sample(Ptr::new(p0)) }

pub unsafe fn install_collect_sample_function(env: Local<Context>) {
    let func_template = FunctionTemplate::make(
        CcTest::isolate(),
        Some(collect_sample_plain),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let func = Ptr::to(&mut func_template.get_function(env)).to_local_checked();
    func.set_name(v8_str(c"CollectSample".p()));
    Ptr::to(&mut env.global().set(
        env,
        Local::from_local(v8_str(c"CollectSample".p())),
        Local::from_local_function(func),
    ))
    .from_just_move();
}

pub unsafe fn get_function(env: Local<Context>, name: Ptr<i8>) -> Local<Function> {
    Local::cast(Ptr::to(&mut env.global().get(env, Local::from_local(v8_str(name)))).to_local_checked())
}

pub unsafe fn offset(src: Ptr<i8>, substring: Ptr<i8>) -> usize {
    let it = strstr_str(src, substring);
    check_2!(it, c"it");
    rt::ptr_diff(it, src) as usize
}

pub unsafe fn dist(a: usize, b: usize) -> i32 { (a as i32).wrapping_sub(b as i32).wrapping_abs() }

pub unsafe fn reason(reason: DeoptimizeReason) -> Ptr<i8> { deoptimize_reason_to_string(reason) }

pub unsafe fn test_start_stop() {
    let isolate = CcTest::i_isolate();
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    rt::object!(code_observer = ProfilerCodeObserver::construct(isolate, storage));
    rt::local!(symbolizer = Symbolizer::construct(code_observer.instruction_stream_map()));
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    rt::scoped!(unique_ptr<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>, processor = unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::with_ptr(p.cast()));
    check!(processor.start(), c"processor->Start()");
    processor.stop_synchronously();
}

pub static REGISTER_TEST_START_STOP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_start_stop() {
    REGISTER_TEST_START_STOP.p().construct(
        Some(test_start_stop),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"StartStop".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_START_STOP.p());
}

pub unsafe fn enqueue_tick_sample_event(
    proc: Ptr<ProfilerEventsProcessor>,
    frame1: usize,
    frame2: usize,
    frame3: usize,
) {
    rt::local!(sample = TickSample::construct());
    sample.m().pc = Ptr::new(frame1 as *mut rt::c_void);
    sample.m().tos = Ptr::new(frame1 as *mut rt::c_void);
    sample.m().frames_count = 0;
    if frame2 != NULL_ADDRESS {
        sample.m().stack[0] = Ptr::new(frame2 as *mut rt::c_void);
        sample.m().frames_count = 1;
    }
    if frame3 != NULL_ADDRESS {
        sample.m().stack[1] = Ptr::new(frame3 as *mut rt::c_void);
        sample.m().frames_count = 2;
    }
    sample.m().timestamp = TimeTicks::now();
    proc.add_sample(*sample);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSetup {
    pub old_flag_prof_browser_mode: bool,
}

impl TestSetup {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { old_flag_prof_browser_mode: V8_FLAGS.prof_browser_mode.to_value() };
        V8_FLAGS.prof_browser_mode.set(false);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { V8_FLAGS.prof_browser_mode.set(self.old_flag_prof_browser_mode); }
}

impl rt::Destroy for TestSetup {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSetup) { TestSetup::destroy(&*this) }
}

pub unsafe fn create_code(isolate: Ptr<Isolate>, env: Ptr<LocalContext>) -> Tagged<AbstractCode> {
    rt::local!(script, array<i8, 256>);
    rt::local!(name, array<i8, 32>);
    snprintf(
        span::from_array_mut(name),
        c"function_%d".p(),
        rt::va!({
            *CREATE_CODE_COUNTER.p().m() = (*CREATE_CODE_COUNTER.p()).wrapping_add(1);
            *CREATE_CODE_COUNTER.p()
        }),
    );
    let name_start = name.data_mut();
    snprintf(span::from_array_mut(script), c"function %s() {\nvar counter = 0;\nfor (var i = 0; i < %d; ++i) counter += i;\nreturn '%s_' + counter;\n}\n%s();\n".p(), rt::va!(name_start, *CREATE_CODE_COUNTER.p(), name_start, name_start));
    compile_run_str(script.data_mut());
    let fun = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        get_function(env.local(), name_start).deref(),
    ));
    fun.abstract_code(isolate)
}

pub static CREATE_CODE_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn test_code_events() {
    CcTest::initialize_vm();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let factory = isolate.factory();
    let _test_setup = rt::scoped(TestSetup::new());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let aaa_code = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    let comment_code = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    let comment2_code = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    let moved_code = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    rt::object!(code_observer = ProfilerCodeObserver::construct(isolate, storage));
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()).cast::<Symbolizer>();
    symbolizer.construct(code_observer.instruction_stream_map());
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p.cast::<ProfilerEventsProcessor>();
    check!(processor.start(), c"processor->Start()");
    rt::object!(
        profiler_listener = ProfilerListener::construct(
            isolate,
            if processor.is_null() { Ptr::null() } else { processor.cast::<u8>().add(size_of::<Thread>()).cast() },
            code_observer.code_entries(),
            code_observer.weak_code_registry(),
            CpuProfilingNamingMode::DebugNaming
        )
    );
    check!(
        isolate.logger().add_listener(profiler_listener.cast()),
        c"isolate->logger()->AddListener(&profiler_listener)"
    );
    // Enqueue code creation events.
    let aaa_str = c"aaa".p();
    let aaa_name =
        <DirectHandle<String>>::from_handle(factory.new_string_from_ascii_checked(aaa_str, AllocationType::Young));
    profiler_listener.code_create_event_name(CodeTag::Function, aaa_code, DirectHandle::from_direct_handle(aaa_name));
    profiler_listener.code_create_event(CodeTag::Builtin, comment_code, c"comment".p());
    profiler_listener.code_create_event(CodeTag::Builtin, comment2_code, c"comment2".p());
    if is_bytecode_array_heap_object(comment2_code.deref().base) {
        profiler_listener.bytecode_move_event(comment2_code.get_bytecode_array(), moved_code.get_bytecode_array());
    } else {
        profiler_listener
            .code_move_event(comment2_code.get_code().instruction_stream(), moved_code.get_code().instruction_stream());
    }
    // Enqueue a tick event to enable code events processing.
    enqueue_tick_sample_event(processor, aaa_code.instruction_start(), NULL_ADDRESS, NULL_ADDRESS);
    check!(
        isolate.logger().remove_listener(profiler_listener.cast()),
        c"isolate->logger()->RemoveListener(&profiler_listener)"
    );
    processor.stop_synchronously();
    // Check the state of the symbolizer.
    let aaa = symbolizer.instruction_stream_map().find_entry(aaa_code.instruction_start(), Ptr::null());
    check_2!(aaa, c"aaa");
    check_eq!(0, strcmp(aaa_str.raw(), aaa.name().raw()), c"0 == strcmp(aaa_str, aaa->name())");
    let comment = symbolizer.instruction_stream_map().find_entry(comment_code.instruction_start(), Ptr::null());
    check_2!(comment, c"comment");
    check_eq!(0, strcmp(c"comment".as_ptr(), comment.name().raw()), c"0 == strcmp(\"comment\", comment->name())");
    check!(
        symbolizer.instruction_stream_map().find_entry(comment2_code.instruction_start(), Ptr::null()).is_null(),
        c"!symbolizer->instruction_stream_map()->FindEntry( comment2_code->InstructionStart())"
    );
    let comment2 = symbolizer.instruction_stream_map().find_entry(moved_code.instruction_start(), Ptr::null());
    check_2!(comment2, c"comment2");
    check_eq!(0, strcmp(c"comment2".as_ptr(), comment2.name().raw()), c"0 == strcmp(\"comment2\", comment2->name())");
}

pub static REGISTER_TEST_CODE_EVENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_events() {
    REGISTER_TEST_CODE_EVENTS.p().construct(
        Some(test_code_events),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CodeEvents".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_EVENTS.p());
}

pub unsafe fn test_tick_events() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let frame1_code = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    let frame2_code = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    let frame3_code = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
    code_observer.construct(isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()).cast::<Symbolizer>();
    symbolizer.construct(code_observer.instruction_stream_map());
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p.cast::<ProfilerEventsProcessor>();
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
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(Ptr::null(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    check!(processor.start(), c"processor->Start()");
    rt::object!(
        profiler_listener = ProfilerListener::construct(
            isolate,
            if processor.is_null() { Ptr::null() } else { processor.cast::<u8>().add(size_of::<Thread>()).cast() },
            code_observer.code_entries(),
            code_observer.weak_code_registry(),
            CpuProfilingNamingMode::DebugNaming
        )
    );
    check!(
        isolate.logger().add_listener(profiler_listener.cast()),
        c"isolate->logger()->AddListener(&profiler_listener)"
    );
    profiler_listener.code_create_event(CodeTag::Builtin, frame1_code, c"bbb".p());
    profiler_listener.code_create_event(CodeTag::Stub, frame2_code, c"ccc".p());
    profiler_listener.code_create_event(CodeTag::Builtin, frame3_code, c"ddd".p());
    enqueue_tick_sample_event(processor, frame1_code.instruction_start(), NULL_ADDRESS, NULL_ADDRESS);
    enqueue_tick_sample_event(
        processor,
        frame2_code.instruction_start().wrapping_add((frame2_code.instruction_size() / 2) as usize),
        frame1_code.instruction_start().wrapping_add((frame1_code.instruction_size() / 2) as usize),
        NULL_ADDRESS,
    );
    enqueue_tick_sample_event(
        processor,
        frame3_code.instruction_end().wrapping_sub(1),
        frame2_code.instruction_end().wrapping_sub(1),
        frame1_code.instruction_end().wrapping_sub(1),
    );
    check!(
        isolate.logger().remove_listener(profiler_listener.cast()),
        c"isolate->logger()->RemoveListener(&profiler_listener)"
    );
    processor.stop_synchronously();
    let profile = profiles.stop_profiling(id);
    check_2!(profile, c"profile");
    // Check call trees.
    let top_down_root_children = profile.top_down().root().children();
    check_eq_2!(1, top_down_root_children.size(), c"1 == top_down_root_children->size()");
    check_eq!(
        0,
        strcmp(c"bbb".as_ptr(), (*top_down_root_children.back()).entry().name().raw()),
        c"0 == strcmp(\"bbb\", top_down_root_children->back()->entry()->name())"
    );
    let top_down_bbb_children = (*top_down_root_children.back()).children();
    check_eq_2!(1, top_down_bbb_children.size(), c"1 == top_down_bbb_children->size()");
    check_eq!(
        0,
        strcmp(c"ccc".as_ptr(), (*top_down_bbb_children.back()).entry().name().raw()),
        c"0 == strcmp(\"ccc\", top_down_bbb_children->back()->entry()->name())"
    );
    let top_down_stub_children = (*top_down_bbb_children.back()).children();
    check_eq_2!(1, top_down_stub_children.size(), c"1 == top_down_stub_children->size()");
    check_eq!(
        0,
        strcmp(c"ddd".as_ptr(), (*top_down_stub_children.back()).entry().name().raw()),
        c"0 == strcmp(\"ddd\", top_down_stub_children->back()->entry()->name())"
    );
    let top_down_ddd_children = (*top_down_stub_children.back()).children();
    check!(top_down_ddd_children.empty(), c"top_down_ddd_children->empty()");
}

pub static REGISTER_TEST_TICK_EVENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tick_events() {
    REGISTER_TEST_TICK_EVENTS.p().construct(
        Some(test_tick_events),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"TickEvents".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TICK_EVENTS.p());
}

pub unsafe fn test_code_map_cleared_between_profiles_with_lazy_logging() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This gets logged when the profiler starts up and scans the heap.
    <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging
        )
    );
    {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_str(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()));
    }
    let profile = profiler.stop_profiling(Ptr::new(rt::EMPTY.as_ptr()));
    check_2!(profile, c"profile");
    // Check that the code map is empty.
    let instruction_stream_map = profiler.code_map_for_test();
    check_eq_3!(instruction_stream_map.size(), 0, c"instruction_stream_map->size() == 0");
    profiler.delete_profile(profile);
    // Create code between profiles. This should not be logged yet.
    let code2 = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    check!(
        instruction_stream_map.find_entry(code2.instruction_start(), Ptr::null()).is_null(),
        c"!instruction_stream_map->FindEntry(code2->InstructionStart())"
    );
}

pub static REGISTER_TEST_CODE_MAP_CLEARED_BETWEEN_PROFILES_WITH_LAZY_LOGGING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_cleared_between_profiles_with_lazy_logging() {
    REGISTER_TEST_CODE_MAP_CLEARED_BETWEEN_PROFILES_WITH_LAZY_LOGGING.p().construct(
        Some(test_code_map_cleared_between_profiles_with_lazy_logging),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CodeMapClearedBetweenProfilesWithLazyLogging".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_CLEARED_BETWEEN_PROFILES_WITH_LAZY_LOGGING.p());
}

pub unsafe fn test_code_map_not_cleared_between_profiles_with_eager_logging() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This gets logged when the profiler starts up and scans the heap.
    let code1 = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::EagerLogging
        )
    );
    {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_str(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()));
    }
    let profile = profiler.stop_profiling(Ptr::new(rt::EMPTY.as_ptr()));
    check_2!(profile, c"profile");
    // Check that our code is still in the code map.
    let instruction_stream_map = profiler.code_map_for_test();
    let mut code1_entry = instruction_stream_map.find_entry(code1.instruction_start(), Ptr::null());
    check_2!(code1_entry, c"code1_entry");
    check_eq!(
        0,
        strcmp(c"function_1".as_ptr(), code1_entry.name().raw()),
        c"0 == strcmp(\"function_1\", code1_entry->name())"
    );
    profiler.delete_profile(profile);
    // We should still have an entry in EagerLogging mode.
    code1_entry = instruction_stream_map.find_entry(code1.instruction_start(), Ptr::null());
    check_2!(code1_entry, c"code1_entry");
    check_eq!(
        0,
        strcmp(c"function_1".as_ptr(), code1_entry.name().raw()),
        c"0 == strcmp(\"function_1\", code1_entry->name())"
    );
    // Create code between profiles. This should be logged too.
    let code2 = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    check_2!(
        instruction_stream_map.find_entry(code2.instruction_start(), Ptr::null()),
        c"instruction_stream_map->FindEntry(code2->InstructionStart())"
    );
    {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_str(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()));
    }
    let profile2 = profiler.stop_profiling(Ptr::new(rt::EMPTY.as_ptr()));
    check_2!(profile2, c"profile2");
    // Check that we still have code map entries for both code objects.
    code1_entry = instruction_stream_map.find_entry(code1.instruction_start(), Ptr::null());
    check_2!(code1_entry, c"code1_entry");
    check_eq!(
        0,
        strcmp(c"function_1".as_ptr(), code1_entry.name().raw()),
        c"0 == strcmp(\"function_1\", code1_entry->name())"
    );
    let mut code2_entry = instruction_stream_map.find_entry(code2.instruction_start(), Ptr::null());
    check_2!(code2_entry, c"code2_entry");
    check_eq!(
        0,
        strcmp(c"function_2".as_ptr(), code2_entry.name().raw()),
        c"0 == strcmp(\"function_2\", code2_entry->name())"
    );
    profiler.delete_profile(profile2);
    // Check that we still have code map entries for both code objects, even after
    // the last profile is deleted.
    code1_entry = instruction_stream_map.find_entry(code1.instruction_start(), Ptr::null());
    check_2!(code1_entry, c"code1_entry");
    check_eq!(
        0,
        strcmp(c"function_1".as_ptr(), code1_entry.name().raw()),
        c"0 == strcmp(\"function_1\", code1_entry->name())"
    );
    code2_entry = instruction_stream_map.find_entry(code2.instruction_start(), Ptr::null());
    check_2!(code2_entry, c"code2_entry");
    check_eq!(
        0,
        strcmp(c"function_2".as_ptr(), code2_entry.name().raw()),
        c"0 == strcmp(\"function_2\", code2_entry->name())"
    );
}

pub static REGISTER_TEST_CODE_MAP_NOT_CLEARED_BETWEEN_PROFILES_WITH_EAGER_LOGGING: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_code_map_not_cleared_between_profiles_with_eager_logging() {
    REGISTER_TEST_CODE_MAP_NOT_CLEARED_BETWEEN_PROFILES_WITH_EAGER_LOGGING.p().construct(
        Some(test_code_map_not_cleared_between_profiles_with_eager_logging),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CodeMapNotClearedBetweenProfilesWithEagerLogging".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CODE_MAP_NOT_CLEARED_BETWEEN_PROFILES_WITH_EAGER_LOGGING.p());
}

/// http://crbug/51594
/// This test must not crash.
pub unsafe fn test_crash_if_stopping_last_non_existent_profile() {
    CcTest::initialize_vm();
    let _test_setup = rt::scoped(TestSetup::new());
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()).cast::<cpu_profiler::CpuProfiler>();
    p.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>, profiler = unique_ptr::<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>::with_ptr(p));
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"1".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    profiler.stop_profiling(c"2".p());
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"1".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    profiler.stop_profiling(Ptr::new(rt::EMPTY.as_ptr()));
}

pub static REGISTER_TEST_CRASH_IF_STOPPING_LAST_NON_EXISTENT_PROFILE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_crash_if_stopping_last_non_existent_profile() {
    REGISTER_TEST_CRASH_IF_STOPPING_LAST_NON_EXISTENT_PROFILE.p().construct(
        Some(test_crash_if_stopping_last_non_existent_profile),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CrashIfStoppingLastNonExistentProfile".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_IF_STOPPING_LAST_NON_EXISTENT_PROFILE.p());
}

/// http://code.google.com/p/v8/issues/detail?id=1398
/// Long stacks (exceeding max frames limit) must not be erased.
pub unsafe fn test_issue1398() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let code = <DirectHandle<AbstractCode>>::with_object(create_code(isolate, env), isolate);
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
    code_observer.construct(isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()).cast::<Symbolizer>();
    symbolizer.construct(code_observer.instruction_stream_map());
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p.cast::<ProfilerEventsProcessor>();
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
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    check!(processor.start(), c"processor->Start()");
    rt::object!(
        profiler_listener = ProfilerListener::construct(
            isolate,
            if processor.is_null() { Ptr::null() } else { processor.cast::<u8>().add(size_of::<Thread>()).cast() },
            code_observer.code_entries(),
            code_observer.weak_code_registry(),
            CpuProfilingNamingMode::DebugNaming
        )
    );
    profiler_listener.code_create_event(CodeTag::Builtin, code, c"bbb".p());
    rt::local!(sample = TickSample::construct());
    sample.m().pc = Ptr::new(code.instruction_start() as *mut rt::c_void);
    sample.m().tos = Ptr::null();
    sample.m().frames_count = TickSample::MAX_FRAMES_COUNT as u16;
    let mut i: u32 = 0;
    while i < sample.frames_count as u32 {
        *sample.stack.p().cast::<Ptr<rt::c_void>>().offset(i as isize).m() =
            Ptr::new(code.instruction_start() as *mut rt::c_void);
        i += 1;
    }
    sample.m().timestamp = TimeTicks::now();
    processor.add_sample(*sample);
    processor.stop_synchronously();
    let profile = profiles.stop_profiling(id);
    check_2!(profile, c"profile");
    let mut actual_depth: u32 = 0;
    let mut node = profile.top_down().root();
    while !node.children().empty() {
        node = *node.children().back();
        actual_depth = actual_depth.wrapping_add(1);
    }
    // +1 for PC.
    let _cmp = 1 + TickSample::MAX_FRAMES_COUNT == actual_depth;
    rt::check!(_cmp, v8_fatal, c"1 + TickSample::kMaxFramesCount == actual_depth");
}

pub static REGISTER_TEST_ISSUE1398: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_issue1398() {
    REGISTER_TEST_ISSUE1398.p().construct(
        Some(test_issue1398),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"Issue1398".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISSUE1398.p());
}

pub unsafe fn test_delete_all_cpu_profiles() {
    CcTest::initialize_vm();
    let _test_setup = rt::scoped(TestSetup::new());
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()).cast::<cpu_profiler::CpuProfiler>();
    p.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>, profiler = unique_ptr::<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>::with_ptr(p));
    check_eq!(0, profiler.get_profiles_count(), c"0 == profiler->GetProfilesCount()");
    profiler.delete_all_profiles();
    check_eq!(0, profiler.get_profiles_count(), c"0 == profiler->GetProfilesCount()");
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"1".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    profiler.stop_profiling(c"1".p());
    check_eq!(1, profiler.get_profiles_count(), c"1 == profiler->GetProfilesCount()");
    profiler.delete_all_profiles();
    check_eq!(0, profiler.get_profiles_count(), c"0 == profiler->GetProfilesCount()");
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"1".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"2".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    profiler.stop_profiling(c"2".p());
    profiler.stop_profiling(c"1".p());
    check_eq!(2, profiler.get_profiles_count(), c"2 == profiler->GetProfilesCount()");
    profiler.delete_all_profiles();
    check_eq!(0, profiler.get_profiles_count(), c"0 == profiler->GetProfilesCount()");
    // Test profiling cancellation by the 'delete' command.
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"1".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"2".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    check_eq!(0, profiler.get_profiles_count(), c"0 == profiler->GetProfilesCount()");
    profiler.delete_all_profiles();
    check_eq!(0, profiler.get_profiles_count(), c"0 == profiler->GetProfilesCount()");
}

pub static REGISTER_TEST_DELETE_ALL_CPU_PROFILES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_delete_all_cpu_profiles() {
    REGISTER_TEST_DELETE_ALL_CPU_PROFILES.p().construct(
        Some(test_delete_all_cpu_profiles),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DeleteAllCpuProfiles".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETE_ALL_CPU_PROFILES.p());
}

pub unsafe fn find_cpu_profile(v8profiler: Ptr<CpuProfiler>, v8profile: Ptr<CpuProfile>) -> bool {
    let profiler = v8profiler.cast::<cpu_profiler::CpuProfiler>();
    let profile = v8profile.cast::<profile_generator::CpuProfile>();
    let length = profiler.get_profiles_count();
    for i in 0..length {
        if profile == profiler.get_profile(i) {
            return true;
        }
    }
    false
}

pub unsafe fn test_delete_cpu_profile() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    let cpu_profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let iprofiler = cpu_profiler.cast::<cpu_profiler::CpuProfiler>();
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    let name1 = v8_str(c"1".p());
    cpu_profiler.start_profiling(name1, false);
    let p1 = cpu_profiler.stop_profiling(name1);
    check_2!(p1, c"p1");
    check_eq!(1, iprofiler.get_profiles_count(), c"1 == iprofiler->GetProfilesCount()");
    check!(find_cpu_profile(cpu_profiler, p1), c"FindCpuProfile(cpu_profiler, p1)");
    p1.delete();
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    let name2 = v8_str(c"2".p());
    cpu_profiler.start_profiling(name2, false);
    let p2 = cpu_profiler.stop_profiling(name2);
    check_2!(p2, c"p2");
    check_eq!(1, iprofiler.get_profiles_count(), c"1 == iprofiler->GetProfilesCount()");
    check!(find_cpu_profile(cpu_profiler, p2), c"FindCpuProfile(cpu_profiler, p2)");
    let name3 = v8_str(c"3".p());
    cpu_profiler.start_profiling(name3, false);
    let p3 = cpu_profiler.stop_profiling(name3);
    check_2!(p3, c"p3");
    check_eq!(2, iprofiler.get_profiles_count(), c"2 == iprofiler->GetProfilesCount()");
    check_ne!(p2, p3, c"p2 != p3");
    check!(find_cpu_profile(cpu_profiler, p3), c"FindCpuProfile(cpu_profiler, p3)");
    check!(find_cpu_profile(cpu_profiler, p2), c"FindCpuProfile(cpu_profiler, p2)");
    p2.delete();
    check_eq!(1, iprofiler.get_profiles_count(), c"1 == iprofiler->GetProfilesCount()");
    check!(!find_cpu_profile(cpu_profiler, p2), c"!FindCpuProfile(cpu_profiler, p2)");
    check!(find_cpu_profile(cpu_profiler, p3), c"FindCpuProfile(cpu_profiler, p3)");
    p3.delete();
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    cpu_profiler.dispose();
}

pub static REGISTER_TEST_DELETE_CPU_PROFILE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_delete_cpu_profile() {
    REGISTER_TEST_DELETE_CPU_PROFILE.p().construct(
        Some(test_delete_cpu_profile),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DeleteCpuProfile".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETE_CPU_PROFILE.p());
}

pub unsafe fn test_profile_start_end_time() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    let cpu_profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let profile_name = v8_str(c"test".p());
    cpu_profiler.start_profiling(profile_name, false);
    let profile = cpu_profiler.stop_profiling(profile_name);
    check!(profile.get_start_time() <= profile.get_end_time(), c"profile->GetStartTime() <= profile->GetEndTime()");
    cpu_profiler.dispose();
}

pub static REGISTER_TEST_PROFILE_START_END_TIME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profile_start_end_time() {
    REGISTER_TEST_PROFILE_START_END_TIME.p().construct(
        Some(test_profile_start_end_time),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"ProfileStartEndTime".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFILE_START_END_TIME.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerHelper {
    pub context: Local<Context>,
    pub profiler: Ptr<CpuProfiler>,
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
    pub unsafe fn destroy(&self) {
        ProfilerExtension::set_profiler_2(Ptr::null());
        self.profiler.dispose();
    }

    #[inline]
    pub unsafe fn profiler(&self) -> Ptr<CpuProfiler> { self.profiler }
}

impl rt::Destroy for ProfilerHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfilerHelper) { ProfilerHelper::destroy(&*this) }
}

impl ProfilerHelper {
    pub unsafe fn run(
        &self,
        function: Local<Function>,
        argv: Ptr<Local<Value>>,
        argc: i32,
        min_js_samples: u32,
        min_external_samples: u32,
        mode: CpuProfilingMode,
        max_samples: u32,
        context: Local<Context>,
        sample_context_extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) -> Ptr<CpuProfile> {
        let profile_name = v8_str(c"my_profile".p());
        self.profiler.set_sampling_interval(20);
        self.profiler.set_sample_context_extractor(sample_context_extractor);
        {
            rt::temp!(t, CpuProfilingOptions);
            self.profiler.start_profiling_cpu_profiling_options(
                profile_name,
                {
                    t.p().construct(
                        mode,
                        max_samples,
                        0,
                        MaybeLocal::from_local(context),
                        CpuProfileSource::Unspecified,
                    );
                    t.live()
                },
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
        let iprofiler = self.profiler.cast::<cpu_profiler::CpuProfiler>();
        let sampler = iprofiler.processor().cast::<SamplingEventsProcessor>().sampler();
        sampler.start_counting_samples();
        loop {
            Ptr::to(&mut function.call(self.context, Local::from_local_object(self.context.global()), argc, argv))
                .to_local_checked();
            if !(sampler.js_sample_count() < min_js_samples || sampler.external_sample_count() < min_external_samples) {
                break;
            }
        }
        let profile = self.profiler.stop_profiling(profile_name);
        check_2!(profile, c"profile");
        // Dump collected profile to have a better diagnostic in case of failure.
        profile.cast::<profile_generator::CpuProfile>().print();
        profile
    }
}

pub unsafe fn total_hit_count(node: Ptr<CpuProfileNode>) -> u32 {
    let mut hit_count = node.get_hit_count();
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        hit_count = hit_count.wrapping_add(total_hit_count(node.get_child(i)));
        i += 1;
    }
    hit_count
}

pub unsafe fn total_hit_count_with_name(node: Ptr<CpuProfileNode>, name: Ptr<string>) -> u32 {
    if name.compare_value(node.get_function_name_str()) == 0 {
        return total_hit_count(node);
    }
    let mut hit_count: u32 = 0;
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        hit_count = hit_count.wrapping_add(total_hit_count_with_name(node.get_child(i), name));
        i += 1;
    }
    hit_count
}

pub unsafe fn find_child_context(
    context: Local<Context>,
    node: Ptr<CpuProfileNode>,
    name: Ptr<i8>,
) -> Ptr<CpuProfileNode> {
    let count = node.get_children_count();
    let name_handle = v8_str(name);
    for i in 0..count {
        let child = node.get_child(i);
        if Ptr::to(&mut name_handle.equals(context, Local::from_local(child.get_function_name()))).from_just_move() {
            return child;
        }
    }
    Ptr::null()
}

pub unsafe fn find_child(node: Ptr<CpuProfileNode>, name: Ptr<i8>) -> Ptr<CpuProfileNode> {
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        let child = node.get_child(i);
        if strcmp(child.get_function_name_str().raw(), name.raw()) == 0 {
            return child;
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn get_child_context(
    context: Local<Context>,
    node: Ptr<CpuProfileNode>,
    name: Ptr<i8>,
) -> Ptr<CpuProfileNode> {
    let result = find_child_context(context, node, name);
    if result.is_null() {
        fatal!(c"Failed to GetChild: %s".p(), name);
    }
    result
}

pub unsafe fn check_simple_branch(
    context: Local<Context>,
    mut node: Ptr<CpuProfileNode>,
    names: Ptr<Ptr<i8>>,
    length: i32,
) {
    for i in 0..length {
        let name = *names.offset(i as isize);
        node = get_child_context(context, node, name);
    }
}

pub unsafe fn get_simple_branch(
    context: Local<Context>,
    profile: Ptr<CpuProfile>,
    names: Ptr<Ptr<i8>>,
    length: i32,
) -> Ptr<ProfileNode> {
    let mut node = profile.get_top_down_root();
    for i in 0..length {
        node = get_child_context(context, node, *names.offset(i as isize));
    }
    node.cast()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameLinePair {
    pub name: Ptr<i8>,
    pub line_number: i32,
}

pub unsafe fn find_child_name_line_pair(node: Ptr<CpuProfileNode>, pair: NameLinePair) -> Ptr<CpuProfileNode> {
    let mut i: i32 = 0;
    let count = node.get_children_count();
    while i < count {
        let child = node.get_child(i);
        // The name and line number must match, or if the requested line number was
        // -1, then match any function of the same name.
        if strcmp(child.get_function_name_str().raw(), pair.name.raw()) == 0
            && (child.get_line_number() == pair.line_number || pair.line_number == -1)
        {
            return child;
        }
        i += 1;
    }
    Ptr::null()
}

pub unsafe fn get_child(node: Ptr<CpuProfileNode>, pair: NameLinePair) -> Ptr<CpuProfileNode> {
    let result = find_child_name_line_pair(node, pair);
    if result.is_null() {
        v8_fatal(c"Failed to GetChild: %s:%d".p(), rt::va!(pair.name, pair.line_number));
    }
    result
}

pub unsafe fn check_branch(mut node: Ptr<CpuProfileNode>, path: Ptr<NameLinePair>, length: i32) {
    for i in 0..length {
        let pair = *path.offset(i as isize);
        node = get_child(node, pair);
    }
}

pub static CPU_PROFILER_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(loop);\n%NeverOptimizeFunction(delay);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(baz);\n%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(start);\nfunction loop() {\n  CollectSample();\n}\nfunction delay() { loop(); }\nfunction bar() { delay(); }\nfunction baz() { delay(); }\nfunction foo() {\n  delay();\n  bar();\n  delay();\n  baz();\n}\nfunction start() {\n  foo();\n}\n".as_ptr()));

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
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    compile_run_str(*CPU_PROFILER_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    let foo_node = get_child_context(env.local(), start_node, c"foo".p());
    let mut bar_branch: [Ptr<i8>; 3] = [c"bar".p(), c"delay".p(), c"loop".p()];
    check_simple_branch(env.local(), foo_node, bar_branch.p().cast(), arraysize_2!(bar_branch));
    let mut baz_branch: [Ptr<i8>; 3] = [c"baz".p(), c"delay".p(), c"loop".p()];
    check_simple_branch(env.local(), foo_node, baz_branch.p().cast(), arraysize_2!(baz_branch));
    let mut delay_branch: [Ptr<i8>; 2] = [c"delay".p(), c"loop".p()];
    check_simple_branch(env.local(), foo_node, delay_branch.p().cast(), arraysize_2!(delay_branch));
    profile.delete();
}

pub static REGISTER_TEST_COLLECT_CPU_PROFILE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_cpu_profile() {
    REGISTER_TEST_COLLECT_CPU_PROFILE.p().construct(
        Some(test_collect_cpu_profile),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CollectCpuProfile".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_CPU_PROFILE.p());
}

pub unsafe fn test_collect_cpu_profile_caller_line_numbers() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    compile_run_str(*CPU_PROFILER_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile =
        helper.run(function, Ptr::null(), 0, 0, 0, CpuProfilingMode::CallerLineNumbers, 0, Local::new(), None);
    let root = profile.get_top_down_root();
    let start_node = get_child(root, NameLinePair { name: c"start".p(), line_number: 19 });
    let foo_node = get_child(start_node, NameLinePair { name: c"foo".p(), line_number: 20 });
    let mut bar_branch: [NameLinePair; 3] = [
        NameLinePair { name: c"bar".p(), line_number: 15 },
        NameLinePair { name: c"delay".p(), line_number: 11 },
        NameLinePair { name: c"loop".p(), line_number: 10 },
    ];
    check_branch(foo_node, bar_branch.p().cast(), arraysize_2!(bar_branch));
    let mut baz_branch: [NameLinePair; 3] = [
        NameLinePair { name: c"baz".p(), line_number: 17 },
        NameLinePair { name: c"delay".p(), line_number: 12 },
        NameLinePair { name: c"loop".p(), line_number: 10 },
    ];
    check_branch(foo_node, baz_branch.p().cast(), arraysize_2!(baz_branch));
    let mut delay_at22_branch: [NameLinePair; 2] =
        [NameLinePair { name: c"delay".p(), line_number: 16 }, NameLinePair { name: c"loop".p(), line_number: 10 }];
    check_branch(foo_node, delay_at22_branch.p().cast(), arraysize_2!(delay_at22_branch));
    let mut delay_at24_branch: [NameLinePair; 2] =
        [NameLinePair { name: c"delay".p(), line_number: 14 }, NameLinePair { name: c"loop".p(), line_number: 10 }];
    check_branch(foo_node, delay_at24_branch.p().cast(), arraysize_2!(delay_at24_branch));
    profile.delete();
}

pub static REGISTER_TEST_COLLECT_CPU_PROFILE_CALLER_LINE_NUMBERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_cpu_profile_caller_line_numbers() {
    REGISTER_TEST_COLLECT_CPU_PROFILE_CALLER_LINE_NUMBERS.p().construct(
        Some(test_collect_cpu_profile_caller_line_numbers),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CollectCpuProfileCallerLineNumbers".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_CPU_PROFILE_CALLER_LINE_NUMBERS.p());
}

pub static HOT_DEOPT_NO_FRAME_ENTRY_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(start);\nfunction foo(a, b) {\n  return a + b;\n}\nfunction start(timeout) {\n  var start = Date.now();\n  do {\n    for (var i = 1; i < 1000; ++i) foo(1, i);\n    var duration = Date.now() - start;\n  } while (duration < timeout);\n  return duration;\n}\n".as_ptr()));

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
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    compile_run_str(*HOT_DEOPT_NO_FRAME_ENTRY_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    let profiling_interval_ms: i32 = 200;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::from_local_integer(Integer::make(env.isolate(), profiling_interval_ms))];
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    Ptr::to(&mut function.call(
        env.local(),
        Local::from_local_object(env.arrow().global()),
        arraysize_2!(args),
        args.p().cast(),
    ))
    .to_local_checked();
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    get_child_context(env.local(), start_node, c"foo".p());
    profile.delete();
}

pub static REGISTER_TEST_HOT_DEOPT_NO_FRAME_ENTRY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_hot_deopt_no_frame_entry() {
    REGISTER_TEST_HOT_DEOPT_NO_FRAME_ENTRY.p().construct(
        Some(test_hot_deopt_no_frame_entry),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"HotDeoptNoFrameEntry".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HOT_DEOPT_NO_FRAME_ENTRY.p());
}

pub unsafe fn test_collect_cpu_profile_samples_order() {
    // Deopt events trigger slightly-async samples and cause slight out-of-order
    // samples.

    rt::object!(scope_turbofan = FlagScope::<bool>::construct(V8_FLAGS.p().turbofan.p(), false));
    rt::object!(scope_maglev = FlagScope::<bool>::construct(V8_FLAGS.p().maglev.p(), false));
    if V8_FLAGS.turbofan.to_value() {
        return;
    }
    rt::object!(scope_allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    // Don't use the native collect_sample helper to avoid subtle sample ordering
    // issues when combining them with the ones from the sampling-thread.
    compile_run_str(c"\n    function CollectSample() {\n      const timeout = 10;\n      const start = Date.now();\n      do {\n        var duration = Date.now() - start;\n      } while (duration < timeout);\n      return duration;\n    }\n  ".p());
    compile_run_str(*CPU_PROFILER_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    check_le!(100, profile.get_samples_count(), c"100 <= profile->GetSamplesCount()");
    let end_time = profile.get_end_time() as usize;
    let mut current_time = profile.get_start_time() as usize;
    check_le!(current_time, end_time, c"current_time <= end_time");
    let mut i: i32 = 0;
    while i < profile.get_samples_count() {
        check_2!(profile.get_sample(i), c"profile->GetSample(i)");
        let timestamp = profile.get_sample_timestamp(i) as usize;
        check_le!(current_time, timestamp, c"current_time <= timestamp");
        check_le!(timestamp, end_time, c"timestamp <= end_time");
        current_time = timestamp;
        i += 1;
    }
    profile.delete();
}

pub static REGISTER_TEST_COLLECT_CPU_PROFILE_SAMPLES_ORDER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_cpu_profile_samples_order() {
    REGISTER_TEST_COLLECT_CPU_PROFILE_SAMPLES_ORDER.p().construct(
        Some(test_collect_cpu_profile_samples_order),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CollectCpuProfileSamplesOrder".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_CPU_PROFILE_SAMPLES_ORDER.p());
}

pub static CPU_PROFILER_TEST_SOURCE2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(loop);\n%NeverOptimizeFunction(delay);\n%NeverOptimizeFunction(start);\nfunction loop() {}\nfunction delay() { loop(); }\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 10000; ++i) delay();\n  } while (Date.now() - start < duration);\n}".as_ptr()));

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
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    compile_run_str(*CPU_PROFILER_TEST_SOURCE2.p());
    let function = get_function(env.local(), c"start".p());
    let duration_ms: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(env.isolate(), duration_ms))];
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    let delay_node = get_child_context(env.local(), start_node, c"delay".p());
    get_child_context(env.local(), delay_node, c"loop".p());
    profile.delete();
}

pub static REGISTER_TEST_SAMPLE_WHEN_FRAME_IS_NOT_SETUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_when_frame_is_not_setup() {
    REGISTER_TEST_SAMPLE_WHEN_FRAME_IS_NOT_SETUP.p().construct(
        Some(test_sample_when_frame_is_not_setup),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SampleWhenFrameIsNotSetup".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_WHEN_FRAME_IS_NOT_SETUP.p());
}

pub static NATIVE_ACCESSOR_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    var o = instance.foo;\n    instance.foo = o + 1;\n  }\n}\n".as_ptr()));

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
    pub unsafe fn getter(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let data = Self::from_info::<_, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info);
        data.collect_sample(info.get_isolate());
    }

    pub unsafe fn getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::getter(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn setter(name: Local<Name>, value: Local<Value>, info: Ptr<PropertyCallbackInfo<Boolean>>) {
        let data = Self::from_info::<_, { PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>(info);
        data.collect_sample(info.get_isolate());
    }

    pub unsafe fn setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::setter(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = Self::from_info_value(info);
        data.collect_sample(info.get_isolate());
    }

    pub unsafe fn callback_plain(p0: *const FunctionCallbackInfo<Value>) { Self::callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn set_warming_up(&self, value: bool) { self.m().is_warming_up = value; }

    #[inline]
    pub unsafe fn collect_sample(&self, isolate: Ptr<v8_isolate::Isolate>) {
        if self.is_warming_up {
            return;
        }
        CpuProfiler::collect_sample(isolate, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn from_info_value(info: Ptr<FunctionCallbackInfo<Value>>) -> Ptr<Self> {
        let callback_data = info.data_v2();
        let data = External::cast(callback_data.deref()).value(TEST_API_CALLBACKS_TAG);
        data.cast()
    }

    #[inline]
    pub unsafe fn from_info<T: Copy, const N: u32>(info: Ptr<PropertyCallbackInfo<T>>) -> Ptr<Self>
    where
        PropertyCallbackInfo<T>: GetIsolate,
    {
        let callback_data = info.data_v2::<N>();
        let data = External::cast(callback_data.deref()).value(TEST_API_CALLBACKS_TAG);
        data.cast()
    }
}

/// Test that native accessors are properly reported in the CPU profile.
/// This test checks the case when the long-running accessors are called
/// only once and the optimizer doesn't have chance to change the invocation
/// code.
pub unsafe fn test_native_accessor_uninitialized_ic() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let func_template = FunctionTemplate::make(
        isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let instance_template = func_template.instance_template();
    let mut accessors = TestApiCallbacks::new();
    let data = External::make(isolate, accessors.p().cast(), TEST_API_CALLBACKS_TAG);
    instance_template.set_native_data_property(
        Local::from_local(v8_str(c"foo".p())),
        Some(TestApiCallbacks::getter_plain),
        Some(TestApiCallbacks::setter_plain),
        Local::from_local_external(data),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let func = Ptr::to(&mut func_template.get_function(env.local())).to_local_checked();
    let instance = Ptr::to(&mut func.new_instance(env.local())).to_local_checked();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"instance".p())),
        Local::from_local_object(instance),
    ))
    .from_just_move();
    compile_run_str(*NATIVE_ACCESSOR_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let repeat_count: i32 = 1;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(isolate, repeat_count))];
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        0,
        100,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    get_child_context(env.local(), start_node, c"get foo".p());
    get_child_context(env.local(), start_node, c"set foo".p());
    profile.delete();
}

pub static REGISTER_TEST_NATIVE_ACCESSOR_UNINITIALIZED_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_accessor_uninitialized_ic() {
    REGISTER_TEST_NATIVE_ACCESSOR_UNINITIALIZED_IC.p().construct(
        Some(test_native_accessor_uninitialized_ic),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"NativeAccessorUninitializedIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_ACCESSOR_UNINITIALIZED_IC.p());
}

/// Test that native accessors are properly reported in the CPU profile.
/// This test makes sure that the accessors are called enough times to become
/// hot and to trigger optimizations.
pub unsafe fn test_native_accessor_monomorphic_ic() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let func_template = FunctionTemplate::make(
        isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let instance_template = func_template.instance_template();
    let mut accessors = TestApiCallbacks::new();
    let data = External::make(isolate, accessors.p().cast(), TEST_API_CALLBACKS_TAG);
    instance_template.set_native_data_property(
        Local::from_local(v8_str(c"foo".p())),
        Some(TestApiCallbacks::getter_plain),
        Some(TestApiCallbacks::setter_plain),
        Local::from_local_external(data),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    let func = Ptr::to(&mut func_template.get_function(env.local())).to_local_checked();
    let instance = Ptr::to(&mut func.new_instance(env.local())).to_local_checked();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"instance".p())),
        Local::from_local_object(instance),
    ))
    .from_just_move();
    compile_run_str(*NATIVE_ACCESSOR_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    {
        // Make sure accessors ICs are in monomorphic state before starting
        // profiling.
        accessors.set_warming_up(true);
        let warm_up_iterations: i32 = 3;
        let mut args: [Local<Value>; 1] =
            [Local::<Value>::from_local_integer(Integer::make(isolate, warm_up_iterations))];
        Ptr::to(&mut function.call(
            env.local(),
            Local::from_local_object(env.arrow().global()),
            arraysize_2!(args),
            args.p().cast(),
        ))
        .to_local_checked();
        accessors.set_warming_up(false);
    }
    let repeat_count: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(isolate, repeat_count))];
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        0,
        100,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    get_child_context(env.local(), start_node, c"get foo".p());
    get_child_context(env.local(), start_node, c"set foo".p());
    profile.delete();
}

pub static REGISTER_TEST_NATIVE_ACCESSOR_MONOMORPHIC_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_accessor_monomorphic_ic() {
    REGISTER_TEST_NATIVE_ACCESSOR_MONOMORPHIC_IC.p().construct(
        Some(test_native_accessor_monomorphic_ic),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"NativeAccessorMonomorphicIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_ACCESSOR_MONOMORPHIC_IC.p());
}

pub static NATIVE_METHOD_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    instance.fooMethod();\n  }\n}\n".as_ptr(),
));

pub unsafe fn test_native_method_uninitialized_ic() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let mut callbacks = TestApiCallbacks::new();
    let data = External::make(isolate, callbacks.p().cast(), TEST_API_CALLBACKS_TAG);
    let func_template = FunctionTemplate::make(
        isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    func_template.set_class_name(v8_str(c"Test_InstanceConstructor".p()));
    let proto_template = func_template.prototype_template();
    let signature = Signature::make(isolate, func_template);
    proto_template.set_isolate(
        isolate,
        c"fooMethod".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(TestApiCallbacks::callback_plain),
            Local::from_local_external(data),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )),
        NONE,
    );
    let func = Ptr::to(&mut func_template.get_function(env.local())).to_local_checked();
    let instance = Ptr::to(&mut func.new_instance(env.local())).to_local_checked();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"instance".p())),
        Local::from_local_object(instance),
    ))
    .from_just_move();
    compile_run_str(*NATIVE_METHOD_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let repeat_count: i32 = 1;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(isolate, repeat_count))];
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        0,
        100,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    get_child_context(env.local(), start_node, c"fooMethod".p());
    profile.delete();
}

pub static REGISTER_TEST_NATIVE_METHOD_UNINITIALIZED_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_method_uninitialized_ic() {
    REGISTER_TEST_NATIVE_METHOD_UNINITIALIZED_IC.p().construct(
        Some(test_native_method_uninitialized_ic),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"NativeMethodUninitializedIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_METHOD_UNINITIALIZED_IC.p());
}

pub unsafe fn test_native_method_monomorphic_ic() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let mut callbacks = TestApiCallbacks::new();
    let data = External::make(isolate, callbacks.p().cast(), TEST_API_CALLBACKS_TAG);
    let func_template = FunctionTemplate::make(
        isolate,
        None,
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    func_template.set_class_name(v8_str(c"Test_InstanceCostructor".p()));
    let proto_template = func_template.prototype_template();
    let signature = Signature::make(isolate, func_template);
    proto_template.set_isolate(
        isolate,
        c"fooMethod".p(),
        Local::<Data>::from_local_function_template(FunctionTemplate::make(
            isolate,
            Some(TestApiCallbacks::callback_plain),
            Local::from_local_external(data),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )),
        NONE,
    );
    let func = Ptr::to(&mut func_template.get_function(env.local())).to_local_checked();
    let instance = Ptr::to(&mut func.new_instance(env.local())).to_local_checked();
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"instance".p())),
        Local::from_local_object(instance),
    ))
    .from_just_move();
    compile_run_str(*NATIVE_METHOD_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    {
        // Make sure method ICs are in monomorphic state before starting
        // profiling.
        callbacks.set_warming_up(true);
        let warm_up_iterations: i32 = 3;
        let mut args: [Local<Value>; 1] =
            [Local::<Value>::from_local_integer(Integer::make(isolate, warm_up_iterations))];
        Ptr::to(&mut function.call(
            env.local(),
            Local::from_local_object(env.arrow().global()),
            arraysize_2!(args),
            args.p().cast(),
        ))
        .to_local_checked();
        callbacks.set_warming_up(false);
    }
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let repeat_count: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(isolate, repeat_count))];
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        0,
        200,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    get_child_context(env.local(), root, c"start".p());
    let start_node = get_child_context(env.local(), root, c"start".p());
    get_child_context(env.local(), start_node, c"fooMethod".p());
    profile.delete();
}

pub static REGISTER_TEST_NATIVE_METHOD_MONOMORPHIC_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_method_monomorphic_ic() {
    REGISTER_TEST_NATIVE_METHOD_MONOMORPHIC_IC.p().construct(
        Some(test_native_method_monomorphic_ic),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"NativeMethodMonomorphicIC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NATIVE_METHOD_MONOMORPHIC_IC.p());
}

pub static BOUND_FUNCTION_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function foo() {\n  startProfiling('my_profile');\n}\nfunction start() {\n  var callback = foo.bind(this);\n  callback();\n}".as_ptr()));

pub unsafe fn test_bound_function_call() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    compile_run_str(*BOUND_FUNCTION_TEST_SOURCE.p());
    let function = get_function(env, c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env, root, c"start".p());
    get_child_context(env, start_node, c"foo".p());
    profile.delete();
}

pub static REGISTER_TEST_BOUND_FUNCTION_CALL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bound_function_call() {
    REGISTER_TEST_BOUND_FUNCTION_CALL.p().construct(
        Some(test_bound_function_call),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"BoundFunctionCall".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BOUND_FUNCTION_CALL.p());
}

/// This tests checks distribution of the samples through the source lines.
pub unsafe fn tick_lines(optimize: bool) {
    if optimize && !V8_FLAGS.turbofan.to_value() {
        return;
    }
    V8_FLAGS.turbofan.set(optimize);
    // TODO(v8:7700): Also test maglev here.
    V8_FLAGS.maglev.set(false);
    V8_FLAGS.optimize_on_next_call_optimizes_to_maglev.set(false);
    CcTest::initialize_vm();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    V8_FLAGS.allow_natives_syntax.set(true);
    let isolate = env.i_isolate();
    let factory = isolate.factory();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Ensure that source positions are collected everywhere.
    isolate.set_is_profiling(true);
    rt::local!(script, array<i8, 512>);
    rt::local!(prepare_opt, array<i8, 64>);
    rt::local!(optimize_call, array<i8, 64>);
    let func_name = c"func".p();
    if optimize {
        snprintf(span::from_array_mut(prepare_opt), c"%%PrepareFunctionForOptimization(%s);\n".p(), rt::va!(func_name));
        snprintf(span::from_array_mut(optimize_call), c"%%OptimizeFunctionOnNextCall(%s);\n".p(), rt::va!(func_name));
    } else if V8_FLAGS.sparkplug.to_value() {
        snprintf(span::from_array_mut(prepare_opt), c"%%CompileBaseline(%s);\n".p(), rt::va!(func_name));
        *optimize_call.index_mut(0).m() = 0;
    } else {
        *prepare_opt.index_mut(0).m() = 0;
        *optimize_call.index_mut(0).m() = 0;
    }
    snprintf(span::from_array_mut(script), c"function %s() {\n  var n = 0;\n  var m = 20;\n  while (m > 1) {\n    m--;\n    n += m * m * m;\n  }\n}\n%s%s();\n%s%s();\n".p(), rt::va!(func_name, prepare_opt.data_mut(), func_name, optimize_call.data_mut(), func_name));
    compile_run_str(script.data_mut());
    let func = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        get_function(env.local(), func_name).deref(),
    ));
    check!(!func.shared().base.is_null(), c"!func->shared().is_null()");
    check!(!func.shared().abstract_code(isolate).base.is_null(), c"!func->shared()->abstract_code(isolate).is_null()");
    check!(
        !optimize
            || func.has_attached_optimized_code(IsolateForSandbox::from_isolate(isolate))
            || !isolate.use_optimizer(),
        c"!optimize || func->HasAttachedOptimizedCode(isolate) || !isolate->use_optimizer()"
    );
    let code = <DirectHandle<AbstractCode>>::with_object(func.abstract_code(isolate), isolate);
    check!(!code.deref().base.is_null(), c"!(*code).is_null()");
    let code_address = code.instruction_start();
    let _cmp = code_address != NULL_ADDRESS;
    rt::check!(_cmp, v8_fatal, c"code_address != kNullAddress");
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
    code_observer.construct(isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()).cast::<Symbolizer>();
    symbolizer.construct(code_observer.instruction_stream_map());
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p.cast::<ProfilerEventsProcessor>();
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
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(Ptr::null(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    // TODO(delphick): Stop using the CpuProfiler internals here: This forces
    // log_compiled_functions so that source positions are collected everywhere.
    // This would normally happen automatically with CpuProfiler::start_profiling
    // but doesn't because it's constructed with a symbolizer and a processor.
    isolate.v8_file_logger().log_compiled_functions(true);
    check!(processor.start(), c"processor->Start()");
    rt::object!(
        profiler_listener = ProfilerListener::construct(
            isolate,
            if processor.is_null() { Ptr::null() } else { processor.cast::<u8>().add(size_of::<Thread>()).cast() },
            code_observer.code_entries(),
            code_observer.weak_code_registry(),
            CpuProfilingNamingMode::DebugNaming
        )
    );
    // Enqueue code creation events.
    let str_ =
        <DirectHandle<String>>::from_handle(factory.new_string_from_ascii_checked(func_name, AllocationType::Young));
    let line: i32 = 1;
    let column: i32 = 1;
    profiler_listener.code_create_event_shared_function_info_with_line(
        CodeTag::Function,
        code,
        direct_handle_tagged(func.shared(), isolate),
        DirectHandle::from_direct_handle(str_),
        line,
        column,
    );
    // Enqueue a tick event to enable code events processing.
    enqueue_tick_sample_event(processor, code_address, NULL_ADDRESS, NULL_ADDRESS);
    processor.stop_synchronously();
    let profile = profiles.stop_profiling(id);
    check_2!(profile, c"profile");
    // Check the state of the symbolizer.
    let func_entry = symbolizer.instruction_stream_map().find_entry(code_address, Ptr::null());
    check_2!(func_entry, c"func_entry");
    check_eq!(0, strcmp(func_name.raw(), func_entry.name().raw()), c"0 == strcmp(func_name, func_entry->name())");
    let line_info = func_entry.line_info();
    check_2!(line_info, c"line_info");
    let _cmp = CpuProfileNode::NO_LINE_NUMBER_INFO != line_info.get_source_line_number(100);
    rt::check!(_cmp, v8_fatal, c"v8::CpuProfileNode::kNoLineNumberInfo != line_info->GetSourceLineNumber(100)");
    // Check the hit source lines using V8 Public APIs.
    let tree = profile.top_down();
    let root = tree.root();
    check_2!(root, c"root");
    let func_node = root.find_child(
        func_entry,
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
    );
    check_2!(func_node, c"func_node");
    // Add 10 faked ticks to source position #5:1.
    let hit_line: i32 = 5;
    let hit_col: i32 = 1;
    let hit_count: i32 = 10;
    for _ in 0..hit_count {
        func_node.increment_line_and_column_ticks(LineAndColumn { line: hit_line, column: hit_col });
    }
    let line_count = func_node.get_hit_line_count();
    // Expect two hit source lines - #1 and #5.
    let _cmp = 2 == line_count;
    rt::check!(_cmp, v8_fatal, c"2u == line_count");
    rt::object!(mut entries = UniqueArray::<LineTick>::new_for_overwrite(line_count as usize));
    check!(func_node.get_line_ticks(entries.index(0), line_count), c"func_node->GetLineTicks(&entries[0], line_count)");
    let mut value: i32 = 0;
    for i in 0..entries.size() {
        if entries.index(i).line == hit_line && entries.index(i).column == hit_col {
            value = entries.index(i).hit_count as i32;
            break;
        }
    }
    check_eq!(hit_count, value, c"hit_count == value");
}

pub unsafe fn test_tick_lines_baseline() { tick_lines(false); }

pub static REGISTER_TEST_TICK_LINES_BASELINE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tick_lines_baseline() {
    REGISTER_TEST_TICK_LINES_BASELINE.p().construct(
        Some(test_tick_lines_baseline),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"TickLinesBaseline".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TICK_LINES_BASELINE.p());
}

pub unsafe fn test_tick_lines_optimized() { tick_lines(true); }

pub static REGISTER_TEST_TICK_LINES_OPTIMIZED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tick_lines_optimized() {
    REGISTER_TEST_TICK_LINES_OPTIMIZED.p().construct(
        Some(test_tick_lines_optimized),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"TickLinesOptimized".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TICK_LINES_OPTIMIZED.p());
}

pub static CALL_FUNCTION_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction bar(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 100; ++i)\n      bar.call(this, 1000);\n  } while (Date.now() - start < duration);\n}".as_ptr()));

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
    if V8_FLAGS.concurrent_sparkplug.to_value() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    // Collect garbage that might have be generated while installing
    // extensions.
    invoke_major_gc(CcTest::heap());
    compile_run_str(*CALL_FUNCTION_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let duration_ms: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(env.isolate(), duration_ms))];
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    get_child_context(env.local(), start_node, c"bar".p());
    let unresolved_node = find_child_context(env.local(), root, *UNRESOLVED_FUNCTION_NAME.p());
    check!(
        unresolved_node.is_null() || !get_child_context(env.local(), unresolved_node, c"call".p()).is_null(),
        c"!unresolved_node || GetChild(env.local(), unresolved_node, \"call\")"
    );
    profile.delete();
}

pub static REGISTER_TEST_FUNCTION_CALL_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_function_call_sample() {
    REGISTER_TEST_FUNCTION_CALL_SAMPLE.p().construct(
        Some(test_function_call_sample),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"FunctionCallSample".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FUNCTION_CALL_SAMPLE.p());
}

pub static FUNCTION_APPLY_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(test);\n%NeverOptimizeFunction(start);\nfunction bar() {\n  CollectSample();\n}\nfunction test() {\n  bar.apply(this);\n}\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 100; ++i) test();\n  } while (Date.now() - start < duration);\n}".as_ptr()));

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
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    compile_run_str(*FUNCTION_APPLY_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    let test_node = get_child_context(env.local(), start_node, c"test".p());
    get_child_context(env.local(), test_node, c"bar".p());
    let unresolved_node = find_child_context(env.local(), start_node, *UNRESOLVED_FUNCTION_NAME.p());
    check!(
        unresolved_node.is_null() || !get_child_context(env.local(), unresolved_node, c"apply".p()).is_null(),
        c"!unresolved_node || GetChild(env.local(), unresolved_node, \"apply\")"
    );
    profile.delete();
}

pub static REGISTER_TEST_FUNCTION_APPLY_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_function_apply_sample() {
    REGISTER_TEST_FUNCTION_APPLY_SAMPLE.p().construct(
        Some(test_function_apply_sample),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"FunctionApplySample".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FUNCTION_APPLY_SAMPLE.p());
}

pub static CPU_PROFILER_DEEP_STACK_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function foo(n) {\n  if (n)\n    foo(n - 1);\n  else\n    collectSample();\n}\nfunction start() {\n  startProfiling('my_profile');\n  foo(250);\n}\n".as_ptr()));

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
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    compile_run_str(*CPU_PROFILER_DEEP_STACK_TEST_SOURCE.p());
    let function = get_function(env, c"start".p());
    let profile_name = v8_str(c"my_profile".p());
    Ptr::to(&mut function.call(env, Local::from_local_object(env.global()), 0, Ptr::null())).to_local_checked();
    let profile = helper.profiler().stop_profiling(profile_name);
    check_2!(profile, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    profile.cast::<profile_generator::CpuProfile>().print();
    let root = profile.get_top_down_root();
    let mut node = get_child_context(env, root, c"start".p());
    let mut i: i32 = 0;
    while i <= 250 {
        node = get_child_context(env, node, c"foo".p());
        i += 1;
    }
    check!(find_child_context(env, node, c"foo".p()).is_null(), c"!FindChild(env, node, \"foo\")");
    profile.delete();
}

pub static REGISTER_TEST_CPU_PROFILE_DEEP_STACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profile_deep_stack() {
    REGISTER_TEST_CPU_PROFILE_DEEP_STACK.p().construct(
        Some(test_cpu_profile_deep_stack),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CpuProfileDeepStack".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILE_DEEP_STACK.p());
}

pub static JS_NATIVE_JS_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nfunction bar() {\n  foo(1000);\n}\nfunction start() {\n  CallJsFunction(bar);\n}".as_ptr()));

pub unsafe fn call_js_function(info: Ptr<FunctionCallbackInfo<Value>>) {
    let function = info.index(0).as_function();
    let mut argv: [Local<Value>; 1] = [info.index(1)];
    Ptr::to(&mut function.call(
        info.get_isolate().get_current_context(),
        Local::from_local_object(info.this_()),
        arraysize_2!(argv),
        argv.p().cast(),
    ))
    .to_local_checked();
}

pub unsafe fn call_js_function_plain(p0: *const FunctionCallbackInfo<Value>) { call_js_function(Ptr::new(p0)) }

/// [Top down]:
///    58     0   (root) #0 1
///     2     2    (program) #0 2
///    56     1    start #16 3
///    55     0      call_js_function #0 4
///    55     1        bar #16 5
///    54    54          foo #16 6
pub unsafe fn test_js_native_js_sample() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let func_template = FunctionTemplate::make(
        CcTest::isolate(),
        Some(call_js_function_plain),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let func = Ptr::to(&mut func_template.get_function(env)).to_local_checked();
    func.set_name(v8_str(c"CallJsFunction".p()));
    Ptr::to(&mut env.global().set(
        env,
        Local::from_local(v8_str(c"CallJsFunction".p())),
        Local::from_local_function(func),
    ))
    .from_just_move();
    compile_run_str(*JS_NATIVE_JS_TEST_SOURCE.p());
    let function = get_function(env, c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env, root, c"start".p());
    let native_node = get_child_context(env, start_node, c"CallJsFunction".p());
    let bar_node = get_child_context(env, native_node, c"bar".p());
    get_child_context(env, bar_node, c"foo".p());
    profile.delete();
}

pub static REGISTER_TEST_JS_NATIVE_JS_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_native_js_sample() {
    REGISTER_TEST_JS_NATIVE_JS_SAMPLE.p().construct(
        Some(test_js_native_js_sample),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"JsNativeJsSample".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_NATIVE_JS_SAMPLE.p());
}

pub static JS_NATIVE_JS_RUNTIME_JS_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nvar bound = foo.bind(this);\nfunction bar() {\n  bound(1000);\n}\nfunction start() {\n  CallJsFunction(bar);\n}".as_ptr()));

/// [Top down]:
///    57     0   (root) #0 1
///    55     1    start #16 3
///    54     0      call_js_function #0 4
///    54     3        bar #16 5
///    51    51          foo #16 6
///     2     2    (program) #0 2
pub unsafe fn test_js_native_js_runtime_js_sample() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let func_template = FunctionTemplate::make(
        CcTest::isolate(),
        Some(call_js_function_plain),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let func = Ptr::to(&mut func_template.get_function(env)).to_local_checked();
    func.set_name(v8_str(c"CallJsFunction".p()));
    Ptr::to(&mut env.global().set(
        env,
        Local::from_local(v8_str(c"CallJsFunction".p())),
        Local::from_local_function(func),
    ))
    .from_just_move();
    compile_run_str(*JS_NATIVE_JS_RUNTIME_JS_TEST_SOURCE.p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let function = get_function(env, c"start".p());
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env, root, c"start".p());
    let native_node = get_child_context(env, start_node, c"CallJsFunction".p());
    let bar_node = get_child_context(env, native_node, c"bar".p());
    get_child_context(env, bar_node, c"foo".p());
    profile.delete();
}

pub static REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_native_js_runtime_js_sample() {
    REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE.p().construct(
        Some(test_js_native_js_runtime_js_sample),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"JsNativeJsRuntimeJsSample".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE.p());
}

pub unsafe fn call_js_function2(info: Ptr<FunctionCallbackInfo<Value>>) {
    OS::print(c"In CallJsFunction2\n".p(), rt::va!());
    call_js_function(info);
}

pub unsafe fn call_js_function2_plain(p0: *const FunctionCallbackInfo<Value>) { call_js_function2(Ptr::new(p0)) }

pub static JS_NATIVE1_JS_NATIVE2_JS_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo() {\n  var s = 0;\n  for (var i = 0; i < 1000; i++) s += i * i * i;\n  return s;\n}\nfunction bar() {\n  CallJsFunction2(foo);\n}\nfunction start() {\n  CallJsFunction1(bar);\n}".as_ptr()));

/// [Top down]:
///    57     0   (root) #0 1
///    55     1    start #16 3
///    54     0      CallJsFunction1 #0 4
///    54     0        bar #16 5
///    54     0          call_js_function2 #0 6
///    54    54            foo #16 7
///     2     2    (program) #0 2
pub unsafe fn test_js_native1_js_native2_js_sample() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let func1 = Ptr::to(
        &mut FunctionTemplate::make(
            CcTest::isolate(),
            Some(call_js_function_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )
        .get_function(env),
    )
    .to_local_checked();
    func1.set_name(v8_str(c"CallJsFunction1".p()));
    Ptr::to(&mut env.global().set(
        env,
        Local::from_local(v8_str(c"CallJsFunction1".p())),
        Local::from_local_function(func1),
    ))
    .from_just_move();
    let func2 = Ptr::to(
        &mut FunctionTemplate::make(
            CcTest::isolate(),
            Some(call_js_function2_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )
        .get_function(env),
    )
    .to_local_checked();
    func2.set_name(v8_str(c"CallJsFunction2".p()));
    Ptr::to(&mut env.global().set(
        env,
        Local::from_local(v8_str(c"CallJsFunction2".p())),
        Local::from_local_function(func2),
    ))
    .from_just_move();
    compile_run_str(*JS_NATIVE1_JS_NATIVE2_JS_TEST_SOURCE.p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let function = get_function(env, c"start".p());
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env, root, c"start".p());
    let native_node1 = get_child_context(env, start_node, c"CallJsFunction1".p());
    let bar_node = get_child_context(env, native_node1, c"bar".p());
    let native_node2 = get_child_context(env, bar_node, c"CallJsFunction2".p());
    get_child_context(env, native_node2, c"foo".p());
    profile.delete();
}

pub static REGISTER_TEST_JS_NATIVE1_JS_NATIVE2_JS_SAMPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_native1_js_native2_js_sample() {
    REGISTER_TEST_JS_NATIVE1_JS_NATIVE2_JS_SAMPLE.p().construct(
        Some(test_js_native1_js_native2_js_sample),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"JsNative1JsNative2JsSample".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_NATIVE1_JS_NATIVE2_JS_SAMPLE.p());
}

pub static JS_FORCE_COLLECT_SAMPLE_SOURCE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"function start() {\n  CollectSample();\n}".as_ptr()));

pub unsafe fn test_collect_sample_api() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    install_collect_sample_function(env);
    compile_run_str(*JS_FORCE_COLLECT_SAMPLE_SOURCE.p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let function = get_function(env, c"start".p());
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env, root, c"start".p());
    check_le!(1, start_node.get_children_count(), c"1 <= start_node->GetChildrenCount()");
    get_child_context(env, start_node, c"CollectSample".p());
    profile.delete();
}

pub static REGISTER_TEST_COLLECT_SAMPLE_API: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_sample_api() {
    REGISTER_TEST_COLLECT_SAMPLE_API.p().construct(
        Some(test_collect_sample_api),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CollectSampleAPI".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_SAMPLE_API.p());
}

pub static JS_NATIVE_JS_RUNTIME_MULTIPLE_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo() {\n  return Math.sin(Math.random());\n}\nvar bound = foo.bind(this);\nfunction bar() {\n  return bound();\n}\nfunction start() {\n  startProfiling('my_profile');\n  var startTime = Date.now();\n  do {\n    CallJsFunction(bar);\n  } while (Date.now() - startTime < 200);\n}".as_ptr()));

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
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let func_template = FunctionTemplate::make(
        CcTest::isolate(),
        Some(call_js_function_plain),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let func = Ptr::to(&mut func_template.get_function(env)).to_local_checked();
    func.set_name(v8_str(c"CallJsFunction".p()));
    Ptr::to(&mut env.global().set(
        env,
        Local::from_local(v8_str(c"CallJsFunction".p())),
        Local::from_local_function(func),
    ))
    .from_just_move();
    compile_run_str(*JS_NATIVE_JS_RUNTIME_MULTIPLE_TEST_SOURCE.p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let function = get_function(env, c"start".p());
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        500,
        500,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env, root, c"start".p());
    let native_node = get_child_context(env, start_node, c"CallJsFunction".p());
    let bar_node = get_child_context(env, native_node, c"bar".p());
    get_child_context(env, bar_node, c"foo".p());
    profile.delete();
}

pub static REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE_MULTIPLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_js_native_js_runtime_js_sample_multiple() {
    REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE_MULTIPLE.p().construct(
        Some(test_js_native_js_runtime_js_sample_multiple),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"JsNativeJsRuntimeJsSampleMultiple".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_JS_NATIVE_JS_RUNTIME_JS_SAMPLE_MULTIPLE.p());
}

pub static INLINING_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"var finish = false;\nfunction action(n) {\n  var s = 0;\n  for (var i = 0; i < n; ++i) s += i*i*i;\n  if (finish)\n    startProfiling('my_profile');\n  return s;\n}\nfunction level3() { return action(100); }\nfunction level2() { return level3() * 2; }\nfunction level1() { return level2(); }\nfunction start() {\n  var n = 100;\n  while (--n)\n    level1();\n  finish = true;\n  level1();\n}%PrepareFunctionForOptimization(level1);\n%PrepareFunctionForOptimization(level2);\n%PrepareFunctionForOptimization(level3);\n%NeverOptimizeFunction(action);\n%NeverOptimizeFunction(start);\nlevel1();\n%OptimizeFunctionOnNextCall(level1);\n%OptimizeFunctionOnNextCall(level2);\n%OptimizeFunctionOnNextCall(level3);\n".as_ptr()));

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
    if !V8_FLAGS.turbofan.to_value() {
        return;
    }
    if V8_FLAGS.optimize_on_next_call_optimizes_to_maglev.to_value() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    // Ensure that source positions are collected everywhere.
    CcTest::i_isolate().set_is_profiling(true);
    compile_run_str(*INLINING_TEST_SOURCE.p());
    let function = get_function(env, c"start".p());
    let profile_name = v8_str(c"my_profile".p());
    Ptr::to(&mut function.call(env, Local::from_local_object(env.global()), 0, Ptr::null())).to_local_checked();
    let profile = helper.profiler().stop_profiling(profile_name);
    check_2!(profile, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    profile.cast::<profile_generator::CpuProfile>().print();
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env, root, c"start".p());
    let level1_node = get_child_context(env, start_node, c"level1".p());
    let level2_node = get_child_context(env, level1_node, c"level2".p());
    let level3_node = get_child_context(env, level2_node, c"level3".p());
    get_child_context(env, level3_node, c"action".p());
    profile.delete();
}

pub static REGISTER_TEST_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_inlining() {
    REGISTER_TEST_INLINING.p().construct(
        Some(test_inlining),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"Inlining".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INLINING.p());
}

pub static INLINING_TOP_LEVEL_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function action(n = 100) {\n  var s = 0;\n  for (var i = 0; i < n; ++i) s += i*i*i;\n  collectSample();\n  return s;\n}\nfunction proxy() { return action(10); }\nfunction start() {\n  proxy();\n}%PrepareFunctionForOptimization(action);\n%PrepareFunctionForOptimization(proxy);\n%PrepareFunctionForOptimization(start);\nstart();\n%OptimizeFunctionOnNextCall(action);\n%OptimizeFunctionOnNextCall(proxy);\n%OptimizeFunctionOnNextCall(start);\n".as_ptr()));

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
    if !V8_FLAGS.turbofan.to_value() {
        return;
    }
    if V8_FLAGS.optimize_on_next_call_optimizes_to_maglev.to_value() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    // Ensure that source positions are collected everywhere.
    CcTest::i_isolate().set_is_profiling(true);
    compile_run_str(*INLINING_TOP_LEVEL_TEST_SOURCE.p());
    let function = get_function(env, c"start".p());
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env, root, c"start".p());
    let proxy_node = get_child_context(env, start_node, c"proxy".p());
    get_child_context(env, proxy_node, c"action".p());
    profile.delete();
}

pub static REGISTER_TEST_INLINING_TOP_LEVEL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_inlining_top_level() {
    REGISTER_TEST_INLINING_TOP_LEVEL.p().construct(
        Some(test_inlining_top_level),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"InliningTopLevel".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INLINING_TOP_LEVEL.p());
}

pub static INLINING_TEST_SOURCE2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n    function action(n) {\n      var s = 0;\n      for (var i = 0; i < n; ++i) s += i*i*i;\n      return s;\n    }\n    function level4() {\n      action(100);\n      return action(100);\n    }\n    function level3() {\n      const a = level4();\n      const b = level4();\n      return a + b * 1.1;\n    }\n    function level2() {\n      return level3() * 2;\n    }\n    function level1() {\n      action(1);\n      action(200);\n      action(1);\n      return level2();\n    }\n    function start(n) {\n      while (--n)\n        level1();\n    };\n    %NeverOptimizeFunction(action);\n    %NeverOptimizeFunction(start);\n    %PrepareFunctionForOptimization(level1);\n    %PrepareFunctionForOptimization(level2);\n    %PrepareFunctionForOptimization(level3);\n    %PrepareFunctionForOptimization(level4);\n    level1();\n    level1();\n    %OptimizeFunctionOnNextCall(level1);\n    %OptimizeFunctionOnNextCall(level2);\n    %OptimizeFunctionOnNextCall(level3);\n    %OptimizeFunctionOnNextCall(level4);\n    level1();\n  ".as_ptr()));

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
    if !V8_FLAGS.turbofan.to_value() {
        return;
    }
    if V8_FLAGS.optimize_on_next_call_optimizes_to_maglev.to_value() {
        return;
    }
    // Skip test if concurrent sparkplug is enabled. The test becomes flaky,
    // since it requires a precise trace.
    if V8_FLAGS.concurrent_sparkplug.to_value() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    CpuProfiler::use_detailed_source_positions_for_profiling(isolate);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    compile_run_str(*INLINING_TEST_SOURCE2.p());
    let function = get_function(env.local(), c"start".p());
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(env.isolate(), 20))];
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        MIN_SAMPLES,
        MIN_EXT_SAMPLES,
        CpuProfilingMode::CallerLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    check_2!(profile, c"profile");
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    let mut l421_a17: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".p(), line_number: 27 },
        NameLinePair { name: c"level2".p(), line_number: 23 },
        NameLinePair { name: c"level3".p(), line_number: 17 },
        NameLinePair { name: c"level4".p(), line_number: 12 },
        NameLinePair { name: c"action".p(), line_number: 8 },
    ];
    check_branch(start_node, l421_a17.p().cast(), arraysize_2!(l421_a17));
    let mut l422_a17: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".p(), line_number: 27 },
        NameLinePair { name: c"level2".p(), line_number: 23 },
        NameLinePair { name: c"level3".p(), line_number: 17 },
        NameLinePair { name: c"level4".p(), line_number: 13 },
        NameLinePair { name: c"action".p(), line_number: 8 },
    ];
    check_branch(start_node, l422_a17.p().cast(), arraysize_2!(l422_a17));
    let mut l421_a18: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".p(), line_number: 27 },
        NameLinePair { name: c"level2".p(), line_number: 23 },
        NameLinePair { name: c"level3".p(), line_number: 17 },
        NameLinePair { name: c"level4".p(), line_number: 12 },
        NameLinePair { name: c"action".p(), line_number: 9 },
    ];
    check_branch(start_node, l421_a18.p().cast(), arraysize_2!(l421_a18));
    let mut l422_a18: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".p(), line_number: 27 },
        NameLinePair { name: c"level2".p(), line_number: 23 },
        NameLinePair { name: c"level3".p(), line_number: 17 },
        NameLinePair { name: c"level4".p(), line_number: 13 },
        NameLinePair { name: c"action".p(), line_number: 9 },
    ];
    check_branch(start_node, l422_a18.p().cast(), arraysize_2!(l422_a18));
    let mut action_direct: [NameLinePair; 2] =
        [NameLinePair { name: c"level1".p(), line_number: 27 }, NameLinePair { name: c"action".p(), line_number: 21 }];
    check_branch(start_node, action_direct.p().cast(), arraysize_2!(action_direct));
    profile.delete();
}

pub static REGISTER_TEST_INLINING2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_inlining2() {
    REGISTER_TEST_INLINING2.p().construct(
        Some(test_inlining2),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"Inlining2".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INLINING2.p());
}

pub const MIN_SAMPLES: u32 = 4000;

pub const MIN_EXT_SAMPLES: u32 = 0;

pub static CROSS_SCRIPT_SOURCE_A: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n\n\n\n\n\n    %NeverOptimizeFunction(action);\n    function action(n) {\n      var s = 0;\n      for (var i = 0; i < n; ++i) s += i*i*i;\n      return s;\n    }\n    function level1() {\n      const a = action(1);\n      const b = action(200);\n      const c = action(1);\n      return a + b + c;\n    }\n  ".as_ptr()));

pub static CROSS_SCRIPT_SOURCE_B: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n    %PrepareFunctionForOptimization(start);\n    %PrepareFunctionForOptimization(level1);\n    start(1);\n    start(1);\n    %OptimizeFunctionOnNextCall(start);\n    %OptimizeFunctionOnNextCall(level1);\n    start(1);\n    function start(n) {\n      while (--n)\n        level1();\n    };\n  ".as_ptr()));

pub unsafe fn test_cross_script_inlining_caller_line_numbers() {
    // Skip test if concurrent sparkplug is enabled. The test becomes flaky,
    // since it requires a precise trace.
    if V8_FLAGS.concurrent_sparkplug.to_value() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    CpuProfiler::use_detailed_source_positions_for_profiling(isolate);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let script_a = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_A.p(), c"script_a".p(), false);
    let script_b = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_B.p(), c"script_b".p(), false);
    Ptr::to(&mut script_a.run(env.local())).to_local_checked();
    Ptr::to(&mut script_b.run(env.local())).to_local_checked();
    let function = get_function(env.local(), c"start".p());
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(env.isolate(), 10))];
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS_MIN_SAMPLES,
        TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS_MIN_EXT_SAMPLES,
        CpuProfilingMode::CallerLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    check_2!(profile, c"profile");
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    check_eq!(
        0,
        strcmp(c"script_b".as_ptr(), start_node.get_script_resource_name_str().raw()),
        c"0 == strcmp(\"script_b\", start_node->GetScriptResourceNameStr())"
    );
    let mut l19_a10: [NameLinePair; 2] =
        [NameLinePair { name: c"level1".p(), line_number: 11 }, NameLinePair { name: c"action".p(), line_number: 15 }];
    check_branch(start_node, l19_a10.p().cast(), arraysize_2!(l19_a10));
    let level1_node = get_child_context(env.local(), start_node, c"level1".p());
    check_eq!(
        0,
        strcmp(c"script_a".as_ptr(), level1_node.get_script_resource_name_str().raw()),
        c"0 == strcmp(\"script_a\", level1_node->GetScriptResourceNameStr())"
    );
    let action_node = get_child_context(env.local(), level1_node, c"action".p());
    check_eq!(
        0,
        strcmp(c"script_a".as_ptr(), action_node.get_script_resource_name_str().raw()),
        c"0 == strcmp(\"script_a\", action_node->GetScriptResourceNameStr())"
    );
    profile.delete();
}

pub static REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cross_script_inlining_caller_line_numbers() {
    REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS.p().construct(
        Some(test_cross_script_inlining_caller_line_numbers),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CrossScriptInliningCallerLineNumbers".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS.p());
}

pub const TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS_MIN_SAMPLES: u32 = 1000;

pub const TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS_MIN_EXT_SAMPLES: u32 = 0;

pub static CROSS_SCRIPT_SOURCE_C: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n    function level3() {\n      const a = action(1);\n      const b = action(100);\n      const c = action(1);\n      return a + b + c;\n    }\n    %NeverOptimizeFunction(action);\n    function action(n) {\n      CollectSample();\n      return n;\n    }\n  ".as_ptr()));

pub static CROSS_SCRIPT_SOURCE_D: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"\n    function level2() {\n      const p = level3();\n      const q = level3();\n      return p + q;\n    }\n  "
        .as_ptr(),
));

pub static CROSS_SCRIPT_SOURCE_E: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"\n    function level1() {\n      return level2() + 1000;\n    }\n  ".as_ptr()));

pub static CROSS_SCRIPT_SOURCE_F: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n    %PrepareFunctionForOptimization(start);\n    %PrepareFunctionForOptimization(level1);\n    %PrepareFunctionForOptimization(level2);\n    %PrepareFunctionForOptimization(level3);\n    start(1);\n    start(1);\n    %OptimizeFunctionOnNextCall(start);\n    %OptimizeFunctionOnNextCall(level1);\n    %OptimizeFunctionOnNextCall(level2);\n    %OptimizeFunctionOnNextCall(level3);\n    start(1);\n    function start(n) {\n      while (--n)\n        level1();\n    };\n  ".as_ptr()));

pub unsafe fn test_cross_script_inlining_caller_line_numbers2() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(env.local());
    let script_c = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_C.p(), c"script_c".p(), false);
    let script_d = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_D.p(), c"script_d".p(), false);
    let script_e = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_E.p(), c"script_e".p(), false);
    let script_f = compile_with_origin_str_str(*CROSS_SCRIPT_SOURCE_F.p(), c"script_f".p(), false);
    Ptr::to(&mut script_c.run(env.local())).to_local_checked();
    Ptr::to(&mut script_d.run(env.local())).to_local_checked();
    Ptr::to(&mut script_e.run(env.local())).to_local_checked();
    Ptr::to(&mut script_f.run(env.local())).to_local_checked();
    let function = get_function(env.local(), c"start".p());
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(env.isolate(), 10))];
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2_MIN_SAMPLES,
        TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2_MIN_EXT_SAMPLES,
        CpuProfilingMode::CallerLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    check_2!(profile, c"profile");
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    check_eq!(
        0,
        strcmp(c"script_f".as_ptr(), start_node.get_script_resource_name_str().raw()),
        c"0 == strcmp(\"script_f\", start_node->GetScriptResourceNameStr())"
    );
    let level1_node = get_child_context(env.local(), start_node, c"level1".p());
    check_eq!(
        0,
        strcmp(c"script_e".as_ptr(), level1_node.get_script_resource_name_str().raw()),
        c"0 == strcmp(\"script_e\", level1_node->GetScriptResourceNameStr())"
    );
    let level2_node = get_child_context(env.local(), level1_node, c"level2".p());
    check_eq!(
        0,
        strcmp(c"script_d".as_ptr(), level2_node.get_script_resource_name_str().raw()),
        c"0 == strcmp(\"script_d\", level2_node->GetScriptResourceNameStr())"
    );
    let level3_node = get_child_context(env.local(), level2_node, c"level3".p());
    check_eq!(
        0,
        strcmp(c"script_c".as_ptr(), level3_node.get_script_resource_name_str().raw()),
        c"0 == strcmp(\"script_c\", level3_node->GetScriptResourceNameStr())"
    );
    let action_node = get_child_context(env.local(), level3_node, c"action".p());
    check_eq!(
        0,
        strcmp(c"script_c".as_ptr(), action_node.get_script_resource_name_str().raw()),
        c"0 == strcmp(\"script_c\", action_node->GetScriptResourceNameStr())"
    );
    profile.delete();
}

pub static REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cross_script_inlining_caller_line_numbers2() {
    REGISTER_TEST_CROSS_SCRIPT_INLINING_CALLER_LINE_NUMBERS2.p().construct(
        Some(test_cross_script_inlining_caller_line_numbers2),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CrossScriptInliningCallerLineNumbers2".p(),
        true,
        true,
        Ptr::null(),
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
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    let cpu_profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let profile_name = v8_str(c"my_profile".p());
    cpu_profiler.start_profiling(profile_name, false);
    let isolate = CcTest::i_isolate();
    let processor = cpu_profiler.cast::<cpu_profiler::CpuProfiler>().processor();
    processor.add_current_stack(true, optional_2::from_nullopt_t(NULLOPT));
    isolate.set_idle(true);
    for _ in 0..3i32 {
        processor.add_current_stack(true, optional_2::from_nullopt_t(NULLOPT));
    }
    isolate.set_idle(false);
    processor.add_current_stack(true, optional_2::from_nullopt_t(NULLOPT));
    let profile = cpu_profiler.stop_profiling(profile_name);
    check_2!(profile, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    profile.cast::<profile_generator::CpuProfile>().print();
    let root = profile.get_top_down_root();
    let program_node = get_child_context(env.local(), root, *PROGRAM_ENTRY_NAME.p());
    check_eq!(0, program_node.get_children_count(), c"0 == program_node->GetChildrenCount()");
    check_ge!(program_node.get_hit_count(), 1, c"program_node->GetHitCount() >= 1u");
    let idle_node = get_child_context(env.local(), root, *IDLE_ENTRY_NAME.p());
    check_eq!(0, idle_node.get_children_count(), c"0 == idle_node->GetChildrenCount()");
    check_ge!(idle_node.get_hit_count(), 4, c"idle_node->GetHitCount() >= 4u");
    profile.delete();
    cpu_profiler.dispose();
}

pub static REGISTER_TEST_IDLE_TIME: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_idle_time() {
    REGISTER_TEST_IDLE_TIME.p().construct(
        Some(test_idle_time),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"IdleTime".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IDLE_TIME.p());
}

pub unsafe fn check_function_details(
    isolate: Ptr<v8_isolate::Isolate>,
    node: Ptr<CpuProfileNode>,
    name: Ptr<i8>,
    script_name: Ptr<i8>,
    is_shared_cross_origin: bool,
    script_id: i32,
    line: i32,
    column: i32,
    parent: Ptr<CpuProfileNode>,
) {
    let context = isolate.get_current_context();
    check!(
        Ptr::to(&mut v8_str(name).equals(context, Local::from_local(node.get_function_name()))).from_just_move(),
        c"v8_str(name)->Equals(context, node->GetFunctionName()).FromJust()"
    );
    check_eq!(
        0,
        strcmp(name.raw(), node.get_function_name_str().raw()),
        c"0 == strcmp(name, node->GetFunctionNameStr())"
    );
    check!(
        Ptr::to(&mut v8_str(script_name).equals(context, Local::from_local(node.get_script_resource_name())))
            .from_just_move(),
        c"v8_str(script_name) ->Equals(context, node->GetScriptResourceName()) .FromJust()"
    );
    check_eq!(
        0,
        strcmp(script_name.raw(), node.get_script_resource_name_str().raw()),
        c"0 == strcmp(script_name, node->GetScriptResourceNameStr())"
    );
    check_eq!(script_id, node.get_script_id(), c"script_id == node->GetScriptId()");
    check_eq!(line, node.get_line_number(), c"line == node->GetLineNumber()");
    check_eq!(column, node.get_column_number(), c"column == node->GetColumnNumber()");
    check_eq!(parent, node.get_parent(), c"parent == node->GetParent()");
    let _cmp = matches!(node.get_source_type(), CpuProfileNodeSourceType::Script);
    rt::check!(_cmp, v8_fatal, c"v8::CpuProfileNode::kScript == node->GetSourceType()");
}

pub unsafe fn test_function_details() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let _helper = rt::scoped(ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let script_a = compile_with_origin_str_str(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n    function foo\n() { bar(); }\n function bar() { startProfiling(); }\n".p(), c"script_a".p(), false);
    Ptr::to(&mut script_a.run(env)).to_local_checked();
    let script_b = compile_with_origin_str_str(
        c"%NeverOptimizeFunction(baz);\n\n   function baz() { foo(); }\n\n\nbaz();\nstopProfiling();\n".p(),
        c"script_b".p(),
        true,
    );
    Ptr::to(&mut script_b.run(env)).to_local_checked();
    let profile = *LAST_PROFILE.p();
    profile.cast::<profile_generator::CpuProfile>().print();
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
    let root = profile.get_top_down_root();
    let _cmp = root.get_parent().is_null();
    rt::check!(_cmp, v8_fatal, c"root->GetParent() == nullptr");
    let script = get_child_context(env, root, Ptr::new(rt::EMPTY.as_ptr()));
    check_function_details(
        CcTest::isolate(),
        script,
        Ptr::new(rt::EMPTY.as_ptr()),
        c"script_b".p(),
        true,
        script_b.script_id(),
        CpuProfileNode::NO_LINE_NUMBER_INFO,
        CpuProfileNode::NO_COLUMN_NUMBER_INFO,
        root,
    );
    let baz = get_child_context(env, script, c"baz".p());
    check_function_details(
        CcTest::isolate(),
        baz,
        c"baz".p(),
        c"script_b".p(),
        true,
        script_b.script_id(),
        3,
        16,
        script,
    );
    let foo = get_child_context(env, baz, c"foo".p());
    check_function_details(CcTest::isolate(), foo, c"foo".p(), c"script_a".p(), false, script_a.script_id(), 4, 1, baz);
    let bar = get_child_context(env, foo, c"bar".p());
    check_function_details(
        CcTest::isolate(),
        bar,
        c"bar".p(),
        c"script_a".p(),
        false,
        script_a.script_id(),
        5,
        14,
        foo,
    );
}

pub static REGISTER_TEST_FUNCTION_DETAILS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_function_details() {
    REGISTER_TEST_FUNCTION_DETAILS.p().construct(
        Some(test_function_details),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"FunctionDetails".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FUNCTION_DETAILS.p());
}

pub unsafe fn test_function_details_inlining() {
    if !CcTest::i_isolate().use_optimizer() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let _helper = rt::scoped(ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    // alpha is in a_script, beta in b_script. beta is
    // inlined in alpha, but it should be attributed to b_script.

    let script_b = compile_with_origin_str_str(c"function beta(k) {\n  let sum = 2;\n  for(let i = 0; i < k; i ++) {\n    sum += i;\n    sum = sum + 'a';\n  }\n  return sum;\n}\n\n".p(), c"script_b".p(), true);
    let script_a = compile_with_origin_str_str(c"function alpha(p) {\n  let res = beta(p);\n  res = res + res;\n  return res;\n}\nlet p = 2;\n\n\n// Warm up before profiling or the inlining doesn't happen.\n%PrepareFunctionForOptimization(alpha);\np = alpha(p);\np = alpha(p);\n%OptimizeFunctionOnNextCall(alpha);\np = alpha(p);\n\n\nstartProfiling();\nfor(let i = 0; i < 10000; i++) {\n  p = alpha(p);\n}\nstopProfiling();\n\n\n".p(), c"script_a".p(), false);
    Ptr::to(&mut script_b.run(env)).to_local_checked();
    Ptr::to(&mut script_a.run(env)).to_local_checked();
    let profile = *LAST_PROFILE.p();
    profile.cast::<profile_generator::CpuProfile>().print();
    //   The tree should look like this:
    //  0  (root) 0 #1
    //  5    (program) 0 #6
    //  2     14 #2 script_a:0
    //    ;;; deopted at script_id: 14 position: 299 with reason 'Insufficient
    //    type feedback for call'.
    //  1      alpha 14 #4 script_a:1
    //  9        beta 13 #5 script_b:0
    //  0      startProfiling 0 #3

    let root = profile.get_top_down_root();
    let _cmp = root.get_parent().is_null();
    rt::check!(_cmp, v8_fatal, c"root->GetParent() == nullptr");
    let script = get_child_context(env, root, Ptr::new(rt::EMPTY.as_ptr()));
    check_function_details(
        CcTest::isolate(),
        script,
        Ptr::new(rt::EMPTY.as_ptr()),
        c"script_a".p(),
        false,
        script_a.script_id(),
        CpuProfileNode::NO_LINE_NUMBER_INFO,
        CpuProfileNode::NO_COLUMN_NUMBER_INFO,
        root,
    );
    let alpha = find_child_context(env, script, c"alpha".p());
    // Return early if profiling didn't sample alpha.
    if alpha.is_null() {
        return;
    }
    check_function_details(
        CcTest::isolate(),
        alpha,
        c"alpha".p(),
        c"script_a".p(),
        false,
        script_a.script_id(),
        1,
        15,
        script,
    );
    let beta = find_child_context(env, alpha, c"beta".p());
    if beta.is_null() {
        return;
    }
    check_function_details(
        CcTest::isolate(),
        beta,
        c"beta".p(),
        c"script_b".p(),
        true,
        script_b.script_id(),
        1,
        14,
        alpha,
    );
}

pub static REGISTER_TEST_FUNCTION_DETAILS_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_function_details_inlining() {
    REGISTER_TEST_FUNCTION_DETAILS_INLINING.p().construct(
        Some(test_function_details_inlining),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"FunctionDetailsInlining".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FUNCTION_DETAILS_INLINING.p());
}

pub static PRE_PROFILING_OSR_SCRIPT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n    const kMinIterationDurationMs = 1;\n    function whenPass(pass, optDuration) {\n      if (pass == 5) startProfiling();\n    }\n    function hot(optDuration, deoptDuration) {\n      %PrepareFunctionForOptimization(hot);\n      for (let pass = 0; pass <= optDuration + deoptDuration; pass++) {\n        const startTime = Date.now();\n        // Let a few passes go by to ensure we have enough feeback info\n        if (pass == 3) %OptimizeOsr();\n        // Force deoptimization. %DeoptimizeNow and %DeoptimizeFunction don't\n        // doptimize OSRs.\n        if (pass == optDuration) whenPass = () => {};\n        whenPass(pass, optDuration);\n        while (Date.now() - startTime < kMinIterationDurationMs) {\n          for (let j = 0; j < 1000; j++) {\n            x = Math.random() * j;\n          }\n        }\n      }\n    }\n    function notHot(optDuration, deoptDuration) {\n      hot(optDuration, deoptDuration);\n      stopProfiling()\n    }\n  ".as_ptr()));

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
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    helper.profiler().set_sampling_interval(100);
    compile_run_str(*PRE_PROFILING_OSR_SCRIPT.p());
    let function = get_function(env, c"notHot".p());
    let profiling_optimized_ms: i32 = 120;
    let profiling_deoptimized_ms: i32 = 40;
    let mut args: [Local<Value>; 2] = [
        Local::<Value>::from_local_integer(Integer::make(CcTest::isolate(), profiling_optimized_ms)),
        Local::<Value>::from_local_integer(Integer::make(CcTest::isolate(), profiling_deoptimized_ms)),
    ];
    Ptr::to(&mut function.call(env, Local::from_local_object(env.global()), arraysize_2!(args), args.p().cast()))
        .to_local_checked();
    let profile = *LAST_PROFILE.p();
    check_2!(profile, c"profile");
    profile.cast::<profile_generator::CpuProfile>().print();
    let root = profile.get_top_down_root();
    let not_hot_node = get_child_context(env, root, c"notHot".p());
    get_child_context(env, not_hot_node, c"hot".p());
    // If/when OSR sampling is fixed the following CHECK_GT could/should be
    // uncommented and the node = node line deleted.
    // CHECK_GT(hotNode->get_hit_count(), notHotNode->get_hit_count());
}

pub static REGISTER_TEST_START_PROFILING_AFTER_OSR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_start_profiling_after_osr() {
    REGISTER_TEST_START_PROFILING_AFTER_OSR.p().construct(
        Some(test_start_profiling_after_osr),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"StartProfilingAfterOsr".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_START_PROFILING_AFTER_OSR.p());
}

pub unsafe fn test_dont_stop_on_finished_profile_delete() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let profiler =
        CpuProfiler::make(CcTest::isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let iprofiler = profiler.cast::<cpu_profiler::CpuProfiler>();
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    let outer = v8_str(c"outer".p());
    profiler.start_profiling(outer, false);
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    let inner = v8_str(c"inner".p());
    profiler.start_profiling(inner, false);
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    let mut inner_profile = profiler.stop_profiling(inner);
    check_2!(inner_profile, c"inner_profile");
    check_eq!(1, iprofiler.get_profiles_count(), c"1 == iprofiler->GetProfilesCount()");
    inner_profile.delete();
    inner_profile = Ptr::null();
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    let mut outer_profile = profiler.stop_profiling(outer);
    check_2!(outer_profile, c"outer_profile");
    check_eq!(1, iprofiler.get_profiles_count(), c"1 == iprofiler->GetProfilesCount()");
    outer_profile.delete();
    outer_profile = Ptr::null();
    check_eq!(0, iprofiler.get_profiles_count(), c"0 == iprofiler->GetProfilesCount()");
    profiler.dispose();
}

pub static REGISTER_TEST_DONT_STOP_ON_FINISHED_PROFILE_DELETE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dont_stop_on_finished_profile_delete() {
    REGISTER_TEST_DONT_STOP_ON_FINISHED_PROFILE_DELETE.p().construct(
        Some(test_dont_stop_on_finished_profile_delete),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DontStopOnFinishedProfileDelete".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DONT_STOP_ON_FINISHED_PROFILE_DELETE.p());
}

pub unsafe fn get_branch_deopt_reason(
    context: Local<Context>,
    iprofile: Ptr<profile_generator::CpuProfile>,
    branch: Ptr<Ptr<i8>>,
    length: i32,
) -> Ptr<i8> {
    let profile = iprofile.cast::<CpuProfile>();
    let mut iopt_function = get_simple_branch(context, profile, branch, length);
    if iopt_function.deopt_infos().size() == 0 {
        iopt_function = iopt_function.parent();
    }
    check_le!(1, iopt_function.deopt_infos().size(), c"1U <= iopt_function->deopt_infos().size()");
    iopt_function.deopt_infos().index(0).deopt_reason
}

/// deopt at top function
pub unsafe fn test_collect_deopt_events() {
    if !CcTest::i_isolate().use_optimizer() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let iprofiler = helper.profiler().cast::<cpu_profiler::CpuProfiler>();
    for i in 0..3i32 {
        rt::local!(buffer, array<i8, 221>);
        snprintf(span::from_array_mut(buffer), OPT_SOURCE.p().cast(), rt::va!(i, i));
        Ptr::to(
            &mut Ptr::to(&mut Script::compile(env, v8_str(buffer.data_mut()), Ptr::null())).to_local_checked().run(env),
        )
        .to_local_checked();
    }
    let source = c"startProfiling();\n\n%PrepareFunctionForOptimization(opt_function0);\n\nopt_function0(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function0)\n\nopt_function0(1, 1);\n\nopt_function0(undefined, 1);\n\n%PrepareFunctionForOptimization(opt_function1);\n\nopt_function1(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function1)\n\nopt_function1(1, 1);\n\nopt_function1(NaN, 1);\n\n%PrepareFunctionForOptimization(opt_function2);\n\nopt_function2(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function2)\n\nopt_function2(1, 1);\n\nopt_function2(0, 1);\n\nstopProfiling();\n\n".p();
    Ptr::to(&mut Ptr::to(&mut Script::compile(env, v8_str(source), Ptr::null())).to_local_checked().run(env))
        .to_local_checked();
    let iprofile = iprofiler.get_profile(0);
    iprofile.print();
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
        let mut branch: [Ptr<i8>; 3] = [Ptr::new(rt::EMPTY.as_ptr()), c"opt_function0".p(), c"opt_function0".p()];
        let deopt_reason = get_branch_deopt_reason(env, iprofile, branch.p().cast(), arraysize_2!(branch));
        if deopt_reason != reason(DeoptimizeReason::NotAHeapNumber) && deopt_reason != reason(DeoptimizeReason::NotASmi)
        {
            fatal!(c"%s".p(), deopt_reason);
        }
    }
    {
        let mut branch: [Ptr<i8>; 3] = [Ptr::new(rt::EMPTY.as_ptr()), c"opt_function1".p(), c"opt_function1".p()];
        let deopt_reason = get_branch_deopt_reason(env, iprofile, branch.p().cast(), arraysize_2!(branch));
        if deopt_reason != reason(DeoptimizeReason::LostPrecisionOrNaN)
            && deopt_reason != reason(DeoptimizeReason::NotASmi)
        {
            fatal!(c"%s".p(), deopt_reason);
        }
    }
    {
        let mut branch: [Ptr<i8>; 3] = [Ptr::new(rt::EMPTY.as_ptr()), c"opt_function2".p(), c"opt_function2".p()];
        let deopt_reason = get_branch_deopt_reason(env, iprofile, branch.p().cast(), arraysize_2!(branch));
        if deopt_reason != reason(DeoptimizeReason::DivisionByZero)
            && deopt_reason != reason(DeoptimizeReason::NotInt32)
        {
            fatal!(c"%s".p(), deopt_reason);
        }
    }
    iprofiler.delete_profile(iprofile);
}

pub static REGISTER_TEST_COLLECT_DEOPT_EVENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_collect_deopt_events() {
    REGISTER_TEST_COLLECT_DEOPT_EVENTS.p().construct(
        Some(test_collect_deopt_events),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CollectDeoptEvents".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_COLLECT_DEOPT_EVENTS.p());
}

pub static OPT_SOURCE: rt::Const<[i8; 121]> = rt::Const::new(rt::chars(b"function opt_function%d(value, depth) {\n  if (depth) return opt_function%d(value, depth - 1);\n\n  return  10 / value;\n}\n\n"));

pub unsafe fn test_source_location() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    let source = c"function CompareStatementWithThis() {\n  if (this === 1) {}\n}\n%PrepareFunctionForOptimization(CompareStatementWithThis);\nCompareStatementWithThis();\n%OptimizeFunctionOnNextCall(CompareStatementWithThis);\nCompareStatementWithThis();\n".p();
    Ptr::to(
        &mut Ptr::to(&mut Script::compile(env.local(), v8_str(source), Ptr::null()))
            .to_local_checked()
            .run(env.local()),
    )
    .to_local_checked();
}

pub static REGISTER_TEST_SOURCE_LOCATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_source_location() {
    REGISTER_TEST_SOURCE_LOCATION.p().construct(
        Some(test_source_location),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SourceLocation".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SOURCE_LOCATION.p());
}

pub static INLINED_SOURCE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"function opt_function(left, right) { var k = left*right; return k + 1; }\n".as_ptr()));

//   0.........1.........2.........3.........4....*....5.........6......*..7

//   0.........1.........2.........3.........4....*....5.........6......*..7

/// deopt at the first level inlined function
pub unsafe fn test_deopt_at_first_level_inlined_source() {
    if !CcTest::i_isolate().use_optimizer() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let iprofiler = helper.profiler().cast::<cpu_profiler::CpuProfiler>();
    //   0.........1.........2.........3.........4.........5.........6.........7
    let source = c"function test(left, right) { return opt_function(left, right); }\n\nstartProfiling();\n\n%EnsureFeedbackVectorForFunction(opt_function);\n%PrepareFunctionForOptimization(test);\n\ntest(10, 10);\n\n%OptimizeFunctionOnNextCall(test)\n\ntest(10, 10);\n\ntest(undefined, 1e9);\n\nstopProfiling();\n\n".p();
    let inlined_script = v8_compile_str(*INLINED_SOURCE.p());
    Ptr::to(&mut inlined_script.run(env)).to_local_checked();
    let inlined_script_id = inlined_script.script_id();
    let script = v8_compile_str(source);
    Ptr::to(&mut script.run(env)).to_local_checked();
    let script_id = script.script_id();
    let iprofile = iprofiler.get_profile(0);
    iprofile.print();
    // The expected profile output
    // [Top down]:
    // 0  (root) 0 #1
    // 10     30 #2
    // 1      test 30 #3
    // ;;; deopted at script_id: 29 position: 45 with reason 'not a
    // heap number'.
    // ;;;     Inline point: script_id 30 position: 36.
    // 4        opt_function 29 #4
    let profile = iprofile.cast::<CpuProfile>();
    let mut branch: [Ptr<i8>; 2] = [Ptr::new(rt::EMPTY.as_ptr()), c"test".p()];
    let itest_node = get_simple_branch(env, profile, branch.p().cast(), arraysize_2!(branch));
    let deopt_infos = itest_node.deopt_infos();
    check_eq!(1, deopt_infos.size(), c"1U == deopt_infos.size()");
    let info = deopt_infos.index(0);
    check!(reason(DeoptimizeReason::NotASmi) == info.deopt_reason || reason(DeoptimizeReason::NotAHeapNumber) == info.deopt_reason, c"reason(i::DeoptimizeReason::kNotASmi) == info.deopt_reason || reason(i::DeoptimizeReason::kNotAHeapNumber) == info.deopt_reason");
    check_eq!(2, info.stack.size(), c"2U == info.stack.size()");
    check_eq!(inlined_script_id, info.stack.index(0).script_id, c"inlined_script_id == info.stack[0].script_id");
    check_le!(
        dist(offset(*INLINED_SOURCE.p(), c"*right".p()), info.stack.index(0).position),
        1,
        c"dist(offset(inlined_source, \"*right\"), info.stack[0].position) <= 1"
    );
    check_eq!(script_id, info.stack.index(1).script_id, c"script_id == info.stack[1].script_id");
    check_eq!(
        offset(source, c"opt_function(left,".p()),
        info.stack.index(1).position,
        c"offset(source, \"opt_function(left,\") == info.stack[1].position"
    );
    iprofiler.delete_profile(iprofile);
}

pub static REGISTER_TEST_DEOPT_AT_FIRST_LEVEL_INLINED_SOURCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_deopt_at_first_level_inlined_source() {
    REGISTER_TEST_DEOPT_AT_FIRST_LEVEL_INLINED_SOURCE.p().construct(
        Some(test_deopt_at_first_level_inlined_source),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DeoptAtFirstLevelInlinedSource".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEOPT_AT_FIRST_LEVEL_INLINED_SOURCE.p());
}

/// deopt at the second level inlined function
pub unsafe fn test_deopt_at_second_level_inlined_source() {
    if !CcTest::i_isolate().use_optimizer() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let iprofiler = helper.profiler().cast::<cpu_profiler::CpuProfiler>();
    //   0.........1.........2.........3.........4.........5.........6.........7
    let source = c"function test2(left, right) { return opt_function(left, right); }\nfunction test1(left, right) { return test2(left, right); } \n\nstartProfiling();\n\n%EnsureFeedbackVectorForFunction(opt_function);\n%EnsureFeedbackVectorForFunction(test2);\n%PrepareFunctionForOptimization(test1);\n\ntest1(10, 10);\n\n%OptimizeFunctionOnNextCall(test1)\n\ntest1(10, 10);\n\ntest1(undefined, 1e9);\n\nstopProfiling();\n\n".p();
    let inlined_script = v8_compile_str(*INLINED_SOURCE.p());
    Ptr::to(&mut inlined_script.run(env)).to_local_checked();
    let inlined_script_id = inlined_script.script_id();
    let script = v8_compile_str(source);
    Ptr::to(&mut script.run(env)).to_local_checked();
    let script_id = script.script_id();
    let iprofile = iprofiler.get_profile(0);
    iprofile.print();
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

    let profile = iprofile.cast::<CpuProfile>();
    let mut branch: [Ptr<i8>; 2] = [Ptr::new(rt::EMPTY.as_ptr()), c"test1".p()];
    let itest_node = get_simple_branch(env, profile, branch.p().cast(), arraysize_2!(branch));
    let deopt_infos = itest_node.deopt_infos();
    check_eq!(1, deopt_infos.size(), c"1U == deopt_infos.size()");
    rt::scoped!(CpuProfileDeoptInfo, info = CpuProfileDeoptInfo::new_copy(deopt_infos.index(0)));
    check!(reason(DeoptimizeReason::NotASmi) == info.deopt_reason || reason(DeoptimizeReason::NotAHeapNumber) == info.deopt_reason, c"reason(i::DeoptimizeReason::kNotASmi) == info.deopt_reason || reason(i::DeoptimizeReason::kNotAHeapNumber) == info.deopt_reason");
    check_eq!(3, info.stack.size(), c"3U == info.stack.size()");
    check_eq!(inlined_script_id, info.stack.index(0).script_id, c"inlined_script_id == info.stack[0].script_id");
    check_le!(
        dist(offset(*INLINED_SOURCE.p(), c"*right".p()), info.stack.index(0).position),
        1,
        c"dist(offset(inlined_source, \"*right\"), info.stack[0].position) <= 1"
    );
    check_eq!(script_id, info.stack.index(1).script_id, c"script_id == info.stack[1].script_id");
    check_eq!(
        offset(source, c"opt_function(left,".p()),
        info.stack.index(1).position,
        c"offset(source, \"opt_function(left,\") == info.stack[1].position"
    );
    check_eq!(
        offset(source, c"test2(left, right);".p()),
        info.stack.index(2).position,
        c"offset(source, \"test2(left, right);\") == info.stack[2].position"
    );
    iprofiler.delete_profile(iprofile);
}

pub static REGISTER_TEST_DEOPT_AT_SECOND_LEVEL_INLINED_SOURCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_deopt_at_second_level_inlined_source() {
    REGISTER_TEST_DEOPT_AT_SECOND_LEVEL_INLINED_SOURCE.p().construct(
        Some(test_deopt_at_second_level_inlined_source),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DeoptAtSecondLevelInlinedSource".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEOPT_AT_SECOND_LEVEL_INLINED_SOURCE.p());
}

/// deopt in untracked function
pub unsafe fn test_deopt_untracked_function() {
    if !CcTest::i_isolate().use_optimizer() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let iprofiler = helper.profiler().cast::<cpu_profiler::CpuProfiler>();
    //   0.........1.........2.........3.........4.........5.........6.........7
    // profiler started after compilation.
    let source = c"function test(left, right) { return opt_function(left, right); }\n\n%EnsureFeedbackVectorForFunction(opt_function);%PrepareFunctionForOptimization(test);\n\ntest(10, 10);\n\n%OptimizeFunctionOnNextCall(test)\n\ntest(10, 10);\n\nstartProfiling();\n\ntest(undefined, 10);\n\nstopProfiling();\n\n".p();
    let inlined_script = v8_compile_str(*INLINED_SOURCE.p());
    Ptr::to(&mut inlined_script.run(env)).to_local_checked();
    let script = v8_compile_str(source);
    Ptr::to(&mut script.run(env)).to_local_checked();
    let iprofile = iprofiler.get_profile(0);
    iprofile.print();
    let profile = iprofile.cast::<CpuProfile>();
    let mut branch: [Ptr<i8>; 2] = [Ptr::new(rt::EMPTY.as_ptr()), c"test".p()];
    let itest_node = get_simple_branch(env, profile, branch.p().cast(), arraysize_2!(branch));
    check_eq!(0, itest_node.deopt_infos().size(), c"0U == itest_node->deopt_infos().size()");
    iprofiler.delete_profile(iprofile);
}

pub static REGISTER_TEST_DEOPT_UNTRACKED_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_deopt_untracked_function() {
    REGISTER_TEST_DEOPT_UNTRACKED_FUNCTION.p().construct(
        Some(test_deopt_untracked_function),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DeoptUntrackedFunction".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEOPT_UNTRACKED_FUNCTION.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileEventChecker {
    pub base: TraceWriter,
    pub result_json: string,
    pub profile_id: usize,
}

rt::derives!(CpuProfileEventChecker, base: TraceWriter);

impl CpuProfileEventChecker {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TraceWriter::new(), result_json: string::new(), profile_id: 0 };
        this.vptr = Ptr::new(rt::table!(CPU_PROFILE_EVENT_CHECKER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CPU_PROFILE_EVENT_CHECKER_VTABLE));
        self.result_json.destroy();
        TraceWriter::destroy(self);
    }

    #[inline]
    pub unsafe fn append_trace_event(&self, trace_event: Ptr<TraceObject>) {
        if {
            rt::scoped!(string, t = string::with_value(c"Profile".p(), rt::zeroed!(allocator<i8>)));
            !eq_str(t.p(), trace_event.name()) && {
                rt::scoped!(string, t_2 = string::with_value(c"ProfileChunk".p(), rt::zeroed!(allocator<i8>)));
                !eq_str(t_2.p(), trace_event.name())
            }
        } {
            return;
        }
        check!(
            self.profile_id == 0 || trace_event.id() == self.profile_id,
            c"!profile_id_ || trace_event->id() == profile_id_"
        );
        check_eq!(1, trace_event.num_args(), c"1 == trace_event->num_args()");
        check_eq!(
            8,
            *trace_event.arg_types().add(0),
            c"(static_cast<unsigned char>(8)) == trace_event->arg_types()[0]"
        );
        self.m().profile_id = trace_event.id();
        let arg = trace_event.arg_convertables().add(0).get();
        self.result_json.add_assign_2(if self.result_json.empty() { c"[".p() } else { c",\n".p() });
        arg.append_as_trace_format(self.result_json.p());
    }

    #[inline]
    pub unsafe fn flush(&self) { self.result_json.add_assign_2(c"]".p()); }

    #[inline]
    pub unsafe fn result_json(&self) -> Ptr<string> { self.result_json.p() }

    #[inline]
    pub unsafe fn reset(&self) {
        self.result_json.clear();
        self.m().profile_id = 0;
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
        type_info: ptr::null(),
        slots: CpuProfileEventCheckerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            append_trace_event: |p0, p1| unsafe { (*p0).append_trace_event(Ptr::new(p1)) },
            flush: |p0| unsafe { (*p0).flush() },
        },
    },));

pub unsafe fn test_tracing_cpu_profiler() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let tracing_controller = V8::get_current_platform().get_tracing_controller().cast::<TracingController>();
    let event_checker = rt::new_at(
        rt::operator_new(size_of::<CpuProfileEventChecker>()).cast::<CpuProfileEventChecker>(),
        CpuProfileEventChecker::new(),
    );
    let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, event_checker.cast());
    tracing_controller.initialize(ring_buffer);
    let mut result = false;
    let mut run_duration: i32 = 50;
    while !result {
        {
            let trace_config =
                rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
            trace_config.add_included_category(c"disabled-by-default-v8.cpu_profiler".p());
            let mut test_code = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string(t.p().raw(), run_duration);
                rt::object!(
                    string,
                    t_2 = add_str(
                        c"\n        function foo() {\n          let s = 0;\n          const endTime = Date.now() + "
                            .p(),
                        t.live()
                    )
                );
                add_string(test_code.p(), t_2, c"\n          while (Date.now() < endTime) s += Math.cos(s);\n          return s;\n        }\n        foo();".p());
            }
            let _test_code = rt::guard(test_code.p());
            tracing_controller.start_tracing(trace_config);
            compile_run_str(test_code.c_str());
            tracing_controller.stop_tracing();
            rt::scoped!(string, profile_json = string::new_copy(event_checker.result_json()));
            event_checker.reset();
            check_lt!(0, profile_json.length(), c"0u < profile_json.length()");
            rt::printf(c"Profile JSON: %s\n".p(), rt::va!(profile_json.c_str()));
            let mut profile_checker_code = rt::room!(string);
            {
                rt::object!(string, t = add_str_copy(c"\n        function checkProfile(json) {\n          const profile_header = json[0];\n          if (typeof profile_header['startTime'] !== 'number')\n            return false;\n          if (profile_header.source !== 'Internal')\n            return false;\n          if (!json.every(event => event.source === 'Internal'))\n            return false;\n          return json.some(event => (event.lines || []).some(line => line)) &&\n              json.filter(e => e.cpuProfile && e.cpuProfile.nodes)\n              .some(e => e.cpuProfile.nodes\n                  .some(n => n.callFrame.codeType == \"JS\"));\n        }\n        checkProfile(".p(), profile_json.p()));
                add_string(profile_checker_code.p(), t, c")".p());
            }
            let _profile_checker_code = rt::guard(profile_checker_code.p());
            result = compile_run_checked(CcTest::isolate(), profile_checker_code.c_str()).is_true();
        }
        run_duration = run_duration.wrapping_add(50);
    }
    V8::get_current_platform().get_tracing_controller().cast::<TracingController>().initialize(Ptr::null());
}

pub static REGISTER_TEST_TRACING_CPU_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_tracing_cpu_profiler() {
    REGISTER_TEST_TRACING_CPU_PROFILER.p().construct(
        Some(test_tracing_cpu_profiler),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"TracingCpuProfiler".p(),
        true,
        true,
        Ptr::null(),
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
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        let _cmp = matches!(options.profile_source(), CpuProfileSource::Unspecified);
        rt::check!(_cmp, v8_fatal, c"v8::CpuProfileSource::kUnspecified == options.profile_source()");
    }
    {
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Inspector
            )
        );
        let _cmp = matches!(options.profile_source(), CpuProfileSource::Inspector);
        rt::check!(_cmp, v8_fatal, c"v8::CpuProfileSource::kInspector == options.profile_source()");
    }
    {
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::SelfProfiling
            )
        );
        let _cmp = matches!(options.profile_source(), CpuProfileSource::SelfProfiling);
        rt::check!(_cmp, v8_fatal, c"v8::CpuProfileSource::kSelfProfiling == options.profile_source()");
    }
    rt::object!(
        options = CpuProfilingOptions::construct(
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::new(),
            CpuProfileSource::Internal
        )
    );
    let _cmp = matches!(options.profile_source(), CpuProfileSource::Internal);
    rt::check!(_cmp, v8_fatal, c"v8::CpuProfileSource::kInternal == options.profile_source()");
}

pub static REGISTER_TEST_CPU_PROFILING_OPTIONS_PROFILE_SOURCE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profiling_options_profile_source() {
    REGISTER_TEST_CPU_PROFILING_OPTIONS_PROFILE_SOURCE.p().construct(
        Some(test_cpu_profiling_options_profile_source),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CpuProfilingOptionsProfileSource".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILING_OPTIONS_PROFILE_SOURCE.p());
}

pub unsafe fn test_issue763073() {
    let _allow_natives_syntax_scope = rt::scoped(AllowNativesSyntax::new());
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    // Create first closure, optimize it, and deoptimize it.
    // Create second closure, and optimize it. This will create another
    // optimized code object and put in the (shared) type feedback vector.
    compile_run_str(c"function f() { return function g(x) { }; }var g = f();%PrepareFunctionForOptimization(g);\ng(1);%OptimizeFunctionOnNextCall(g);g(1);%DeoptimizeFunction(g);var h = f();%PrepareFunctionForOptimization(h);\nh(1);%OptimizeFunctionOnNextCall(h);h(1);".p());
    // Start profiling.
    let cpu_profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let profile_name = v8_str(c"test".p());
    // Here we test that the heap iteration upon profiling start is not
    // confused by having a deoptimized code object for a closure while
    // having a different optimized code object in the type feedback vector.
    cpu_profiler.start_profiling(profile_name, false);
    let p = cpu_profiler.stop_profiling(profile_name);
    p.delete();
    cpu_profiler.dispose();
}

pub static REGISTER_TEST_ISSUE763073: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_issue763073() {
    REGISTER_TEST_ISSUE763073.p().construct(
        Some(test_issue763073),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"Issue763073".p(),
        true,
        true,
        Ptr::null(),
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
            allow_natives_syntax: V8_FLAGS.allow_natives_syntax.to_value(),
            trace_deopt: V8_FLAGS.trace_deopt.to_value(),
        };
        V8_FLAGS.allow_natives_syntax.set(true);
        V8_FLAGS.trace_deopt.set(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        V8_FLAGS.allow_natives_syntax.set(self.allow_natives_syntax);
        V8_FLAGS.trace_deopt.set(self.trace_deopt);
    }
}

impl rt::Destroy for AllowNativesSyntax {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowNativesSyntax) { AllowNativesSyntax::destroy(&*this) }
}

pub static JS_COLLECT_SAMPLE_API_SOURCE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"%NeverOptimizeFunction(start);\nfunction start() {\n  CollectSample();\n}".as_ptr()));

pub unsafe fn test_static_collect_sample_api() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    compile_run_str(*JS_COLLECT_SAMPLE_API_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = get_child_context(env.local(), root, c"start".p());
    get_child_context(env.local(), start_node, c"CollectSample".p());
    profile.delete();
}

pub static REGISTER_TEST_STATIC_COLLECT_SAMPLE_API: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_static_collect_sample_api() {
    REGISTER_TEST_STATIC_COLLECT_SAMPLE_API.p().construct(
        Some(test_static_collect_sample_api),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"StaticCollectSampleAPI".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STATIC_COLLECT_SAMPLE_API.p());
}

pub unsafe fn test_code_entries_memory_leak() {
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    rt::scoped!(string, source = string::with_value(c"function start() {}\n".p(), rt::zeroed!(allocator<i8>)));
    for i in 0..1000i32 {
        rt::temp!(t, string);
        to_string(t.p().raw(), i);
        rt::object!(string, t_6 = add_str(c"function foo".p(), t.live()));
        rt::object!(string, t_5 = add_string(t_6, c"() { return ".p()));
        rt::temp!(t_7, string);
        rt::object!(
            string,
            t_4 = add_string_string(t_5, {
                to_string(t_7.p().raw(), i);
                t_7.live()
            })
        );
        rt::object!(string, t_3 = add_string(t_4, c"; }\nfoo".p()));
        rt::temp!(t_8, string);
        rt::object!(
            string,
            t_2 = add_string_string(t_3, {
                to_string(t_8.p().raw(), i);
                t_8.live()
            })
        );
        rt::object!(string, t_9 = add_string(t_2, c"();\n".p()));
        source.add_assign(t_9);
    }
    compile_run_str(source.c_str());
    let function = get_function(env, c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    for _ in 0..100i32 {
        let profile = helper.run(
            function,
            Ptr::null(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            Local::new(),
            None,
        );
        profile.delete();
    }
    let profiler = helper.profiler().cast::<cpu_profiler::CpuProfiler>();
    check!(profiler.profiler_listener_for_test().is_null(), c"!profiler->profiler_listener_for_test()");
}

pub static REGISTER_TEST_CODE_ENTRIES_MEMORY_LEAK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_code_entries_memory_leak() {
    REGISTER_TEST_CODE_ENTRIES_MEMORY_LEAK.p().construct(
        Some(test_code_entries_memory_leak),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CodeEntriesMemoryLeak".p(),
        true,
        true,
        Ptr::null(),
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
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    let source = c"\n      function jsFunction() {\n        var s = {};\n        for (var i = 0; i < 1e4; ++i) {\n          for (var j = 0; j < 100; j++) {\n            s['item' + j] = 'alph';\n          }\n        }\n      }".p();
    compile_run_str(source);
    let function = get_function(env, c"jsFunction".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env, CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    // Count the fraction of samples landing in 'jsFunction' (valid stack)
    // vs '(program)' (no stack captured).
    let root = profile.get_top_down_root();
    let js_function = find_child(root, c"jsFunction".p());
    let program = find_child(root, c"(program)".p());
    if !program.is_null() {
        let js_function_samples = total_hit_count(js_function);
        let program_samples = total_hit_count(program);
        let valid_samples_ratio: f64 =
            1.0 * js_function_samples as f64 / js_function_samples.wrapping_add(program_samples) as f64;
        printf(c"Ratio: %f\n".p(), rt::va!(valid_samples_ratio));
        // TODO(alph): Investigate other causes of dropped frames. The ratio
        // should be close to 99%.
        check_ge!(valid_samples_ratio, 0.3, c"valid_samples_ratio >= 0.3");
    }
    profile.delete();
}

pub static REGISTER_TEST_NATIVE_FRAME_STACK_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_native_frame_stack_trace() {
    REGISTER_TEST_NATIVE_FRAME_STACK_TRACE.p().construct(
        Some(test_native_frame_stack_trace),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"NativeFrameStackTrace".p(),
        true,
        true,
        Ptr::null(),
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
        info.get_source_line_number(i32::MIN),
        c"no_info == info.GetSourceLineNumber(std::numeric_limits<int>::min())"
    );
    check_eq!(no_info, info.get_source_line_number(0), c"no_info == info.GetSourceLineNumber(0)");
    let _cmp = SourcePosition::NOT_INLINED == info.get_inlining_id(0);
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(0)");
    check_eq!(no_info, info.get_source_line_number(1), c"no_info == info.GetSourceLineNumber(1)");
    check_eq!(no_info, info.get_source_line_number(9), c"no_info == info.GetSourceLineNumber(9)");
    check_eq!(no_info, info.get_source_line_number(10), c"no_info == info.GetSourceLineNumber(10)");
    check_eq!(no_info, info.get_source_line_number(11), c"no_info == info.GetSourceLineNumber(11)");
    check_eq!(no_info, info.get_source_line_number(19), c"no_info == info.GetSourceLineNumber(19)");
    check_eq!(no_info, info.get_source_line_number(20), c"no_info == info.GetSourceLineNumber(20)");
    check_eq!(no_info, info.get_source_line_number(21), c"no_info == info.GetSourceLineNumber(21)");
    check_eq!(no_info, info.get_source_line_number(100), c"no_info == info.GetSourceLineNumber(100)");
    let _cmp = SourcePosition::NOT_INLINED == info.get_inlining_id(100);
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(100)");
    check_eq!(
        no_info,
        info.get_source_line_number(i32::MAX),
        c"no_info == info.GetSourceLineNumber(std::numeric_limits<int>::max())"
    );
    info.set_position(10, LineAndColumn { line: 1, column: 0 }, SourcePosition::NOT_INLINED);
    info.set_position(20, LineAndColumn { line: 2, column: 0 }, SourcePosition::NOT_INLINED);
    // The only valid return values are 1 or 2 - every pc maps to a line
    // number.
    check_eq!(
        1,
        info.get_source_line_number(i32::MIN),
        c"1 == info.GetSourceLineNumber(std::numeric_limits<int>::min())"
    );
    check_eq!(1, info.get_source_line_number(0), c"1 == info.GetSourceLineNumber(0)");
    check_eq!(1, info.get_source_line_number(1), c"1 == info.GetSourceLineNumber(1)");
    check_eq!(1, info.get_source_line_number(9), c"1 == info.GetSourceLineNumber(9)");
    check_eq!(1, info.get_source_line_number(10), c"1 == info.GetSourceLineNumber(10)");
    check_eq!(1, info.get_source_line_number(11), c"1 == info.GetSourceLineNumber(11)");
    check_eq!(1, info.get_source_line_number(19), c"1 == info.GetSourceLineNumber(19)");
    check_eq!(1, info.get_source_line_number(20), c"1 == info.GetSourceLineNumber(20)");
    check_eq!(2, info.get_source_line_number(21), c"2 == info.GetSourceLineNumber(21)");
    check_eq!(2, info.get_source_line_number(100), c"2 == info.GetSourceLineNumber(100)");
    check_eq!(
        2,
        info.get_source_line_number(i32::MAX),
        c"2 == info.GetSourceLineNumber(std::numeric_limits<int>::max())"
    );
    let _cmp = SourcePosition::NOT_INLINED == info.get_inlining_id(0);
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(0)");
    let _cmp = SourcePosition::NOT_INLINED == info.get_inlining_id(100);
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(100)");
    // Test set_position behavior.
    info.set_position(25, LineAndColumn { line: 3, column: 0 }, 0);
    check_eq!(2, info.get_source_line_number(21), c"2 == info.GetSourceLineNumber(21)");
    check_eq!(3, info.get_source_line_number(100), c"3 == info.GetSourceLineNumber(100)");
    check_eq!(
        3,
        info.get_source_line_number(i32::MAX),
        c"3 == info.GetSourceLineNumber(std::numeric_limits<int>::max())"
    );
    let _cmp = SourcePosition::NOT_INLINED == info.get_inlining_id(21);
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(21)");
    check_eq!(0, info.get_inlining_id(100), c"0 == info.GetInliningId(100)");
    // Test that subsequent set_position calls with the same pc_offset are ignored.
    info.set_position(25, LineAndColumn { line: 4, column: 0 }, SourcePosition::NOT_INLINED);
    check_eq!(2, info.get_source_line_number(21), c"2 == info.GetSourceLineNumber(21)");
    check_eq!(3, info.get_source_line_number(100), c"3 == info.GetSourceLineNumber(100)");
    check_eq!(
        3,
        info.get_source_line_number(i32::MAX),
        c"3 == info.GetSourceLineNumber(std::numeric_limits<int>::max())"
    );
    let _cmp = SourcePosition::NOT_INLINED == info.get_inlining_id(21);
    rt::check!(_cmp, v8_fatal, c"SourcePosition::kNotInlined == info.GetInliningId(21)");
    check_eq!(0, info.get_inlining_id(100), c"0 == info.GetInliningId(100)");
}

pub static REGISTER_TEST_SOURCE_POSITION_TABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_source_position_table() {
    REGISTER_TEST_SOURCE_POSITION_TABLE.p().construct(
        Some(test_source_position_table),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SourcePositionTable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SOURCE_POSITION_TABLE.p());
}

pub unsafe fn test_multiple_profilers() {
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()).cast::<cpu_profiler::CpuProfiler>();
    p.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>, profiler1 = unique_ptr::<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>::with_ptr(p));
    let p_2 = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()).cast::<cpu_profiler::CpuProfiler>();
    p_2.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>, profiler2 = unique_ptr::<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>::with_ptr(p_2));
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler1.start_profiling_str(
            c"1".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler2.start_profiling_str(
            c"2".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    profiler1.stop_profiling(c"1".p());
    profiler2.stop_profiling(c"2".p());
}

pub static REGISTER_TEST_MULTIPLE_PROFILERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_multiple_profilers() {
    REGISTER_TEST_MULTIPLE_PROFILERS.p().construct(
        Some(test_multiple_profilers),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"MultipleProfilers".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MULTIPLE_PROFILERS.p());
}

/// Tests that logged code_create_event calls do not crash a reused CpuProfiler.
/// crbug.com/929928
pub unsafe fn test_crash_reused_profiler() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()).cast::<cpu_profiler::CpuProfiler>();
    p.construct(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>, profiler = unique_ptr::<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>::with_ptr(p));
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"1".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    profiler.stop_profiling(c"1".p());
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            c"2".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    create_code(isolate, env);
    profiler.stop_profiling(c"2".p());
}

pub static REGISTER_TEST_CRASH_REUSED_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_crash_reused_profiler() {
    REGISTER_TEST_CRASH_REUSED_PROFILER.p().construct(
        Some(test_crash_reused_profiler),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CrashReusedProfiler".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_REUSED_PROFILER.p());
}

/// Tests that samples from different profilers on the same isolate do not leak
/// samples to each other. See crbug.com/v8/8835.
pub unsafe fn test_multiple_profilers_sample_independently() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Create two profilers- one slow ticking one, and one fast ticking one.
    // Ensure that the slow ticking profiler does not receive samples from the
    // fast ticking one.
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()).cast::<cpu_profiler::CpuProfiler>();
    p.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>, slow_profiler = unique_ptr::<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>::with_ptr(p));
    slow_profiler.set_sampling_interval(TimeDelta::from_seconds(1));
    {
        rt::temp!(t, CpuProfilingOptions);
        slow_profiler.start_profiling_str(
            c"1".p(),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    compile_run_str(c"\n    function start() {\n      let val = 1;\n      for (let i = 0; i < 10e3; i++) {\n        val = (val * 2) % 3;\n      }\n      return val;\n    }\n  ".p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        100,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    let slow_profile = slow_profiler.stop_profiling(c"1".p());
    check_gt!(
        profile.get_samples_count(),
        slow_profile.samples_count(),
        c"profile->GetSamplesCount() > slow_profile->samples_count()"
    );
}

pub static REGISTER_TEST_MULTIPLE_PROFILERS_SAMPLE_INDEPENDENTLY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_multiple_profilers_sample_independently() {
    REGISTER_TEST_MULTIPLE_PROFILERS_SAMPLE_INDEPENDENTLY.p().construct(
        Some(test_multiple_profilers_sample_independently),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"MultipleProfilersSampleIndependently".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MULTIPLE_PROFILERS_SAMPLE_INDEPENDENTLY.p());
}

pub unsafe fn profile_some_code(isolate: Ptr<v8_isolate::Isolate>) {
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::object!(context = LocalContext::construct_with_isolate(isolate, Ptr::null(), Local::new(), Local::new()));
    let profiler =
        CpuProfiler::make(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let profile_name = v8_str(c"1".p());
    profiler.start_profiling(profile_name, false);
    let source = c"\n      function foo() {\n        var x = 0;\n        for (var i = 0; i < 1e3; i++) {\n          for (var j = 0; j < 1e3; j++) {\n            x = i * j;\n          }\n        }\n        return x;\n      }\n      foo();\n    ".p();
    compile_run_str(source);
    profiler.stop_profiling(profile_name);
    profiler.dispose();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateThread {
    pub base: SandboxableThread,
}

rt::derives!(IsolateThread, base: SandboxableThread);

impl IsolateThread {
    #[inline]
    pub unsafe fn destroy(&self) { SandboxableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        SandboxableThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"IsolateThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(ISOLATE_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = v8_isolate::Isolate::make(create_params);
        profile_some_code(isolate);
        isolate.dispose();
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
    unsafe fn destroy(this: *mut IsolateThread) { IsolateThread::destroy(&*this) }
}

pub static ISOLATE_THREAD_VTABLE: rt::Const<(rt::VTable<IsolateThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

/// Checking for crashes and TSAN issues with multiple isolates profiling.
pub unsafe fn test_multiple_isolates() {
    rt::object!(thread1 = IsolateThread::construct());
    rt::object!(thread2 = IsolateThread::construct());
    check!(thread1.start(), c"thread1.Start()");
    check!(thread2.start(), c"thread2.Start()");
    thread1.join();
    thread2.join();
}

pub static REGISTER_TEST_MULTIPLE_ISOLATES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_multiple_isolates() {
    REGISTER_TEST_MULTIPLE_ISOLATES.p().construct(
        Some(test_multiple_isolates),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"MultipleIsolates".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MULTIPLE_ISOLATES.p());
}

/// Varying called function frame sizes increases the chance of something going
/// wrong if sampling an unlocked frame. We also prevent optimization to prevent
/// inlining so each function call has its own frame.
pub static VARYING_FRAME_SIZE_SCRIPT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n    %NeverOptimizeFunction(maybeYield0);\n    %NeverOptimizeFunction(maybeYield1);\n    %NeverOptimizeFunction(maybeYield2);\n    %NeverOptimizeFunction(bar);\n    %NeverOptimizeFunction(foo);\n    function maybeYield0(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    function maybeYield1(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    function maybeYield2(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    maybeYield = [maybeYield0 ,maybeYield1, maybeYield2];\n    function bar(threadNumber, a, b, c, d) {\n      maybeYield[threadNumber](Math.random());\n      return a.length + b.length + c.length + d.length;\n    }\n    function foo(timeLimit, yieldProbability, threadNumber) {\n      yieldLimit = 1 - yieldProbability;\n      const startTime = Date.now();\n      for (let i = 0; i < 1e6; i++) {\n        maybeYield[threadNumber](1);\n        bar(threadNumber, \"Hickory\", \"Dickory\", \"Doc\", \"Mouse\");\n        YieldIsolate(Math.random() > 0.999);\n        if ((Date.now() - startTime) > timeLimit) break;\n      }\n    }\n  ".as_ptr()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnlockingThread {
    pub base: SandboxableThread,
    pub env: Persistent<Context>,
    pub thread_number: i32,
}

rt::derives!(UnlockingThread, base: SandboxableThread);

impl UnlockingThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNLOCKING_THREAD_VTABLE));
        self.env.destroy();
        SandboxableThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, env: Local<Context>, thread_number: i32) {
        SandboxableThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"UnlockingThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(UNLOCKING_THREAD_VTABLE));
        self.m().env = Persistent::with_isolate(CcTest::isolate(), env);
        self.m().thread_number = thread_number;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let isolate = CcTest::isolate();
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let env = Local::make_persistent_base(isolate, self.env.base.p());
        Self::profile(env, self.thread_number);
    }

    #[inline]
    pub unsafe fn profile(env: Local<Context>, thread_number: i32) {
        let _cmp = thread_number < Self::MAX_THREADS;
        rt::check!(_cmp, v8_fatal, c"threadNumber < maxThreads_");
        let isolate = CcTest::isolate();
        rt::object!(context_scope = ContextScope::construct(env));
        let profiler =
            CpuProfiler::make(isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
        profiler.set_sampling_interval(200);
        let profile_name = v8_str(c"1".p());
        profiler.start_profiling(profile_name, false);
        let time_limit: i32 = 200;
        let yield_probability: f64 = 0.001;
        let mut args: [Local<Value>; 3] = [
            Local::<Value>::from_local_integer(Integer::make(isolate, time_limit)),
            Local::<Value>::from_local_number(Number::make_f64(isolate, yield_probability)),
            Local::<Value>::from_local_integer(Integer::make(isolate, thread_number)),
        ];
        let function = get_function(env, c"foo".p());
        Ptr::to(&mut function.call(env, Local::from_local_object(env.global()), arraysize_2!(args), args.p().cast()))
            .to_local_checked();
        let profile = profiler.stop_profiling(profile_name);
        let root = profile.get_top_down_root();
        for number in 0..Self::MAX_THREADS {
            let mut maybe_yield = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string(t.p().raw(), number);
                add_str(maybe_yield.p(), c"maybeYield".p(), t.live());
            }
            let _maybe_yield = rt::guard(maybe_yield.p());
            let hit_count = total_hit_count_with_name(root, maybe_yield.p());
            if hit_count != 0 {
                check_eq!(number, thread_number, c"number == threadNumber");
            }
        }
        profiler.dispose();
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
    unsafe fn destroy(this: *mut UnlockingThread) { UnlockingThread::destroy(&*this) }
}

pub static UNLOCKING_THREAD_VTABLE: rt::Const<(rt::VTable<UnlockingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnlockingThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

/// Checking for crashes with multiple thread/single Isolate profiling.
pub unsafe fn test_multiple_threads_single_isolate() {
    V8_FLAGS.allow_natives_syntax.set(true);
    let isolate = CcTest::isolate();
    rt::object!(locker = Locker::construct(isolate));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    let env = CcTest::new_context_cc_test_extension_id(
        initializer_list::of(&[CcTestExtensionId::PROFILER_EXTENSION_ID]),
        CcTest::isolate(),
    );
    rt::object!(context_scope = ContextScope::construct(env));
    CcTest::add_global_function(
        env,
        c"YieldIsolate".p(),
        Some(|info: *const FunctionCallbackInfo<Value>| {
            let info = Ptr::new(info);
            let isolate = info.get_isolate();
            if !info.index(0).is_true() {
                return;
            }
            isolate.exit();
            {
                rt::object!(unlocker = Unlocker::construct(isolate));
                OS::sleep(TimeDelta::from_milliseconds(1));
            }
            isolate.enter();
        }),
    );
    compile_run_str(*VARYING_FRAME_SIZE_SCRIPT.p());
    rt::object!(thread1 = UnlockingThread::construct(env, 1));
    rt::object!(thread2 = UnlockingThread::construct(env, 2));
    check!(thread1.start(), c"thread1.Start()");
    check!(thread2.start(), c"thread2.Start()");
    // For good measure, profile on our own thread
    UnlockingThread::profile(env, 0);
    isolate.exit();
    {
        rt::object!(unlocker = Unlocker::construct(isolate));
        thread1.join();
        thread2.join();
    }
    isolate.enter();
}

pub static REGISTER_TEST_MULTIPLE_THREADS_SINGLE_ISOLATE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_multiple_threads_single_isolate() {
    REGISTER_TEST_MULTIPLE_THREADS_SINGLE_ISOLATE.p().construct(
        Some(test_multiple_threads_single_isolate),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"MultipleThreadsSingleIsolate".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MULTIPLE_THREADS_SINGLE_ISOLATE.p());
}

/// Tests that stop_profiling doesn't wait for the next sample tick in order to
/// stop, but rather exits early before a given wait threshold.
pub unsafe fn test_fast_stop_profiling() {
    let p = rt::operator_new(size_of::<cpu_profiler::CpuProfiler>()).cast::<cpu_profiler::CpuProfiler>();
    p.construct(CcTest::i_isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    rt::scoped!(unique_ptr<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>, profiler = unique_ptr::<cpu_profiler::CpuProfiler, default_delete<cpu_profiler::CpuProfiler>>::with_ptr(p));
    profiler.set_sampling_interval(LONG_INTERVAL);
    {
        rt::temp!(t, CpuProfilingOptions);
        profiler.start_profiling_str(
            Ptr::new(rt::EMPTY.as_ptr()),
            {
                t.p().construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    0,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified,
                );
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }
    let platform = V8::get_current_platform();
    let start = platform.current_clock_time_milliseconds();
    profiler.stop_profiling(Ptr::new(rt::EMPTY.as_ptr()));
    let duration = platform.current_clock_time_milliseconds().wrapping_sub(start);
    check_lt!(duration, WAIT_THRESHOLD_STATIC.p().in_milliseconds(), c"duration < kWaitThreshold.InMilliseconds()");
}

pub static REGISTER_TEST_FAST_STOP_PROFILING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fast_stop_profiling() {
    REGISTER_TEST_FAST_STOP_PROFILING.p().construct(
        Some(test_fast_stop_profiling),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"FastStopProfiling".p(),
        true,
        true,
        Ptr::null(),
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
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    // Spin up first profiler. Verify that status is Started
    let first_status: CpuProfilingStatus = {
        let a = v8_str(c"1us".p());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                1,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_cpu_profiling_options(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    };
    let _cmp = matches!(first_status, CpuProfilingStatus::Started);
    rt::check!(_cmp, v8_fatal, c"firstStatus == CpuProfilingStatus::kStarted");
    // Spin up profiler with same title. Verify that status is AlreadyStarted
    let started_status: CpuProfilingStatus = {
        let a = v8_str(c"1us".p());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                1,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_cpu_profiling_options(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    };
    let _cmp = matches!(started_status, CpuProfilingStatus::AlreadyStarted);
    rt::check!(_cmp, v8_fatal, c"startedStatus == CpuProfilingStatus::kAlreadyStarted");
    // Spin up 99 more profilers, maxing out CpuProfilersCollection.
    // Check they all return status of Started
    let mut i: i32 = 2;
    while i <= CpuProfilesCollection::MAX_SIMULTANEOUS_PROFILES {
        let status: CpuProfilingStatus = {
            rt::temp!(t, string);
            to_string(t.p().raw(), i);
            rt::object!(string, t_2 = add_string(t.live(), c"us".p()));
            let a = v8_str(t_2.c_str());
            rt::object!(
                t_3 = CpuProfilingOptions::construct(
                    CpuProfilingMode::LeafNodeLineNumbers,
                    CpuProfilingOptions::NO_SAMPLE_LIMIT,
                    i,
                    MaybeLocal::new(),
                    CpuProfileSource::Unspecified
                )
            );
            profiler.start_profiling_cpu_profiling_options(a, t_3, unique_ptr::from_ptrrtcvoid(Ptr::null()))
        };
        let _cmp = matches!(status, CpuProfilingStatus::Started);
        rt::check!(_cmp, v8_fatal, c"status == CpuProfilingStatus::kStarted");
        i += 1;
    }
    // Spin up 101st profiler. Verify status is ErrorTooManyProfilers
    let error_status: CpuProfilingStatus = {
        let a = v8_str(c"101us".p());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                2,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_cpu_profiling_options(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    };
    let _cmp = matches!(error_status, CpuProfilingStatus::ErrorTooManyProfilers);
    rt::check!(_cmp, v8_fatal, c"errorStatus == CpuProfilingStatus::kErrorTooManyProfilers");
    // Clean up, otherwise will show a crash.
    let mut i: i32 = 1;
    while i <= CpuProfilesCollection::MAX_SIMULTANEOUS_PROFILES + 1 {
        {
            rt::temp!(t, string);
            to_string(t.p().raw(), i);
            rt::object!(string, t_2 = add_string(t.live(), c"us".p()));
            profiler.stop_profiling(v8_str(t_2.c_str()));
        }
        i += 1;
    }
}

pub static REGISTER_TEST_MAX_SIMULTANEOUS_PROFILES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_max_simultaneous_profiles() {
    REGISTER_TEST_MAX_SIMULTANEOUS_PROFILES.p().construct(
        Some(test_max_simultaneous_profiles),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"MaxSimultaneousProfiles".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_MAX_SIMULTANEOUS_PROFILES.p());
}

pub unsafe fn test_low_precision_sampling_start_stop_internal() {
    let isolate = CcTest::i_isolate();
    rt::object!(storage = CodeEntryStorage::construct());
    rt::object!(profiles = CpuProfilesCollection::construct(isolate));
    rt::object!(code_observer = ProfilerCodeObserver::construct(isolate, storage));
    rt::local!(symbolizer = Symbolizer::construct(code_observer.instruction_stream_map()));
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(100),
        false,
        /* sample_context_extractor */ None,
    );
    rt::scoped!(unique_ptr<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>, processor = unique_ptr::<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>::with_ptr(p.cast()));
    check!(processor.start(), c"processor->Start()");
    processor.stop_synchronously();
}

pub static REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_INTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_low_precision_sampling_start_stop_internal() {
    REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_INTERNAL.p().construct(
        Some(test_low_precision_sampling_start_stop_internal),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"LowPrecisionSamplingStartStopInternal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_INTERNAL.p());
}

pub unsafe fn test_low_precision_sampling_start_stop_public() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    let cpu_profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    cpu_profiler.set_use_precise_sampling(false);
    let profile_name = v8_str(Ptr::new(rt::EMPTY.as_ptr()));
    cpu_profiler.start_profiling(profile_name, true);
    cpu_profiler.stop_profiling(profile_name);
    cpu_profiler.dispose();
}

pub static REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_PUBLIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_low_precision_sampling_start_stop_public() {
    REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_PUBLIC.p().construct(
        Some(test_low_precision_sampling_start_stop_public),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"LowPrecisionSamplingStartStopPublic".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOW_PRECISION_SAMPLING_START_STOP_PUBLIC.p());
}

pub static NAMING_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n  (function testAssignmentPropertyNamedFunction() {\n    let object = {};\n    object.propNamed = function () {\n      CollectSample();\n    };\n    object.propNamed();\n  })();\n  ".as_ptr()));

pub unsafe fn test_standard_naming() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    install_collect_sample_function(env.local());
    let profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::StandardNaming, CpuProfilingLoggingMode::LazyLogging);
    let profile_name = v8_str(Ptr::new(rt::EMPTY.as_ptr()));
    profiler.start_profiling(profile_name, false);
    compile_run_str(*NAMING_TEST_SOURCE.p());
    let profile = profiler.stop_profiling(profile_name);
    let root = profile.get_top_down_root();
    let toplevel = find_child(root, Ptr::new(rt::EMPTY.as_ptr()));
    rt::dcheck!(!toplevel.is_null());
    let prop_assignment_named_test =
        get_child_context(env.local(), toplevel, c"testAssignmentPropertyNamedFunction".p());
    check_2!(
        find_child(prop_assignment_named_test, Ptr::new(rt::EMPTY.as_ptr())),
        c"FindChild(prop_assignment_named_test, \"\")"
    );
    profiler.dispose();
}

pub static REGISTER_TEST_STANDARD_NAMING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_standard_naming() {
    REGISTER_TEST_STANDARD_NAMING.p().construct(
        Some(test_standard_naming),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"StandardNaming".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STANDARD_NAMING.p());
}

pub unsafe fn test_debug_naming() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    install_collect_sample_function(env.local());
    let profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let profile_name = v8_str(Ptr::new(rt::EMPTY.as_ptr()));
    profiler.start_profiling(profile_name, false);
    compile_run_str(*NAMING_TEST_SOURCE.p());
    let profile = profiler.stop_profiling(profile_name);
    let root = profile.get_top_down_root();
    let toplevel = find_child(root, Ptr::new(rt::EMPTY.as_ptr()));
    rt::dcheck!(!toplevel.is_null());
    let prop_assignment_named_test =
        get_child_context(env.local(), toplevel, c"testAssignmentPropertyNamedFunction".p());
    check_2!(
        find_child(prop_assignment_named_test, c"object.propNamed".p()),
        c"FindChild(prop_assignment_named_test, \"object.propNamed\")"
    );
    profiler.dispose();
}

pub static REGISTER_TEST_DEBUG_NAMING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_debug_naming() {
    REGISTER_TEST_DEBUG_NAMING.p().construct(
        Some(test_debug_naming),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DebugNaming".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEBUG_NAMING.p());
}

pub unsafe fn test_sample_limit() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    compile_run_str(c"\n    function start() {\n      let val = 1;\n      for (let i = 0; i < 10e3; i++) {\n        val = (val * 2) % 3;\n      }\n      return val;\n    }\n  ".p());
    // Take 100 samples of `start`, but set the max samples to 50.
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile =
        helper.run(function, Ptr::null(), 0, 100, 0, CpuProfilingMode::LeafNodeLineNumbers, 50, Local::new(), None);
    check_eq!(profile.get_samples_count(), 50, c"profile->GetSamplesCount() == 50");
}

pub static REGISTER_TEST_SAMPLE_LIMIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_limit() {
    REGISTER_TEST_SAMPLE_LIMIT.p().construct(
        Some(test_sample_limit),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SampleLimit".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_LIMIT.p());
}

/// Tests that a CpuProfile instance subsamples from a stream of tick samples
/// appropriately.
pub unsafe fn test_profliler_subsampling() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
    code_observer.construct(isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()).cast::<Symbolizer>();
    symbolizer.construct(code_observer.instruction_stream_map());
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p.cast::<ProfilerEventsProcessor>();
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
    rt::local!(profile, profile_generator::CpuProfile);
    {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                8,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profile.construct(profiler, 1, a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()));
    }
    let _profile = rt::guard(profile);
    // Verify that the first sample is always included.
    check!(
        profile.check_subsample(TimeDelta::from_microseconds(10)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(10))"
    );
    // 4 2us samples should result in one 8us sample.
    check!(
        !profile.check_subsample(TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        !profile.check_subsample(TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        !profile.check_subsample(TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        profile.check_subsample(TimeDelta::from_microseconds(2)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    // Profiles should expect the source sample interval to change, in which case
    // they should still take the first sample elapsed after their interval.
    check!(
        !profile.check_subsample(TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        !profile.check_subsample(TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        !profile.check_subsample(TimeDelta::from_microseconds(2)),
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    check!(
        profile.check_subsample(TimeDelta::from_microseconds(4)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(4))"
    );
    // Aligned samples (at 8us) are always included.
    check!(
        profile.check_subsample(TimeDelta::from_microseconds(8)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(8))"
    );
    // Samples with a rate of 0 should always be included.
    check!(
        profile.check_subsample(TimeDelta::from_microseconds(0)),
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(0))"
    );
}

pub static REGISTER_TEST_PROFLILER_SUBSAMPLING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_profliler_subsampling() {
    REGISTER_TEST_PROFLILER_SUBSAMPLING.p().construct(
        Some(test_profliler_subsampling),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"ProflilerSubsampling".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROFLILER_SUBSAMPLING.p());
}

/// Tests that the base sampling rate of a CpuProfilesCollection is dynamically
/// chosen based on the GCD of its child profiles.
pub unsafe fn test_dynamic_resampling() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
    code_observer.construct(isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()).cast::<Symbolizer>();
    symbolizer.construct(code_observer.instruction_stream_map());
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p.cast::<ProfilerEventsProcessor>();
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
    profiler.set_sampling_interval(TimeDelta::from_microseconds(1));
    // Verify that the sampling interval with no started profilers is unset.
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::new());
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // Add a 10us profiler, verify that the base sampling interval is as high as
    // possible (10us).
    let id_10us: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                10,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(c"10us".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(10));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(10)");
    // Add a 5us profiler, verify that the base sampling interval is as high as
    // possible given a 10us and 5us profiler (5us).
    let id_5us: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                5,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(c"5us".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(5));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(5)");
    // Add a 3us profiler, verify that the base sampling interval is 1us (due to
    // coprime intervals).
    let id_3us: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                3,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(c"3us".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(1));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(1)");
    // Remove the 5us profiler, verify that the sample interval stays at 1us.
    profiles.stop_profiling(id_5us);
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(1));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(1)");
    // Remove the 10us profiler, verify that the sample interval becomes 3us.
    profiles.stop_profiling(id_10us);
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(3));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(3)");
    // Remove the 3us profiler, verify that the sample interval becomes unset.
    profiles.stop_profiling(id_3us);
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::new());
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
}

pub static REGISTER_TEST_DYNAMIC_RESAMPLING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dynamic_resampling() {
    REGISTER_TEST_DYNAMIC_RESAMPLING.p().construct(
        Some(test_dynamic_resampling),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DynamicResampling".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DYNAMIC_RESAMPLING.p());
}

/// Ensures that when a non-unit base sampling interval is set on the profiler,
/// that the sampling rate gets snapped to the nearest multiple prior to GCD
/// computation.
pub unsafe fn test_dynamic_resampling_with_base_interval() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
    code_observer.construct(isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()).cast::<Symbolizer>();
    symbolizer.construct(code_observer.instruction_stream_map());
    let p =
        SamplingEventsProcessor::operator_new(size_of::<SamplingEventsProcessor>()).cast::<SamplingEventsProcessor>();
    p.construct(
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::from_microseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p.cast::<ProfilerEventsProcessor>();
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
    profiler.set_sampling_interval(TimeDelta::from_microseconds(7));
    // Verify that the sampling interval with no started profilers is unset.
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::new());
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // Add a profiler with an unset sampling interval, verify that the common
    // sampling interval is equal to the base.
    let unset_id: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(c"unset".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(7));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(7)");
    profiles.stop_profiling(unset_id);
    // Adding a 8us sampling interval rounds to a 14us base interval.
    let id_8us: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                8,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(c"8us".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(14));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(14)");
    // Adding a 4us sampling interval should cause a lowering to a 7us interval.
    let id_4us: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                4,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(c"4us".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(7));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(7)");
    // Removing the 4us sampling interval should restore the 14us sampling
    // interval.
    profiles.stop_profiling(id_4us);
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(14));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(14)");
    // Removing the 8us sampling interval should unset the common sampling
    // interval.
    profiles.stop_profiling(id_8us);
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::new());
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // A sampling interval of 0us should enforce all profiles to have a sampling
    // interval of 0us (the only multiple of 0).
    profiler.set_sampling_interval(TimeDelta::from_microseconds(0));
    let id_5us: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                5,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiles.start_profiling(c"5us".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let _cmp = cmp_eq_impl_time_delta(profiles.get_common_sampling_interval(), TimeDelta::from_microseconds(0));
    rt::check!(_cmp, v8_fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(0)");
    profiles.stop_profiling(id_5us);
}

pub static REGISTER_TEST_DYNAMIC_RESAMPLING_WITH_BASE_INTERVAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_dynamic_resampling_with_base_interval() {
    REGISTER_TEST_DYNAMIC_RESAMPLING_WITH_BASE_INTERVAL.p().construct(
        Some(test_dynamic_resampling_with_base_interval),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DynamicResamplingWithBaseInterval".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DYNAMIC_RESAMPLING_WITH_BASE_INTERVAL.p());
}

/// Tests that functions compiled after a started profiler is stopped are still
/// visible when the profiler is started again. (https://crbug.com/v8/9151)
pub unsafe fn test_bug9151_stale_code_entries() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    let profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::EagerLogging);
    let profile_name = v8_str(Ptr::new(rt::EMPTY.as_ptr()));
    // Warm up the profiler to create the initial code map.
    profiler.start_profiling(profile_name, false);
    profiler.stop_profiling(profile_name);
    // Log a function compilation (executed once to force a compilation).
    compile_run_str(c"\n      function start() {\n        CollectSample();\n      }\n      start();\n  ".p());
    // Restart the profiler, and execute both the JS function and callback.
    profiler.start_profiling(profile_name, true);
    compile_run_str(c"start();".p());
    let profile = profiler.stop_profiling(profile_name);
    let root = profile.get_top_down_root();
    let toplevel = get_child_context(env.local(), root, Ptr::new(rt::EMPTY.as_ptr()));
    let start = find_child_context(env.local(), toplevel, c"start".p());
    check_2!(start, c"start");
    let callback = find_child_context(env.local(), start, c"CollectSample".p());
    check_2!(callback, c"callback");
}

pub static REGISTER_TEST_BUG9151_STALE_CODE_ENTRIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bug9151_stale_code_entries() {
    REGISTER_TEST_BUG9151_STALE_CODE_ENTRIES.p().construct(
        Some(test_bug9151_stale_code_entries),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"Bug9151StaleCodeEntries".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BUG9151_STALE_CODE_ENTRIES.p());
}

/// Tests that functions from other contexts aren't recorded when filtering for
/// another context.
pub unsafe fn test_context_isolation() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(execution_env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(execution_env.i_isolate()));
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(execution_env.local());
    rt::scoped!(
        ProfilerHelper,
        helper = ProfilerHelper::new(execution_env.local(), CpuProfilingLoggingMode::LazyLogging)
    );
    compile_run_str(c"\n    function optimized() {\n      CollectSample();\n    }\n\n    function unoptimized() {\n      CollectSample();\n    }\n\n    function start() {\n      // Test optimized functions\n      %PrepareFunctionForOptimization(optimized);\n      optimized();\n      optimized();\n      %OptimizeFunctionOnNextCall(optimized);\n      optimized();\n\n      // Test unoptimized functions\n      %NeverOptimizeFunction(unoptimized);\n      unoptimized();\n\n      // Test callback\n      CollectSample();\n    }\n  ".p());
    let function = get_function(execution_env.local(), c"start".p());
    let same_context_profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        execution_env.local(),
        None,
    );
    let root = same_context_profile.get_top_down_root();
    let start_node = find_child(root, c"start".p());
    check_2!(start_node, c"start_node");
    let optimized_node = find_child(start_node, c"optimized".p());
    check_2!(optimized_node, c"optimized_node");
    let unoptimized_node = find_child(start_node, c"unoptimized".p());
    check_2!(unoptimized_node, c"unoptimized_node");
    let callback_node = find_child(start_node, c"CollectSample".p());
    check_2!(callback_node, c"callback_node");
    rt::object!(filter_env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let diff_context_profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        filter_env.local(),
        None,
    );
    let diff_root = diff_context_profile.get_top_down_root();
    // Ensure that no children were recorded (including callbacks, builtins).
    check!(find_child(diff_root, c"start".p()).is_null(), c"!FindChild(diff_root, \"start\")");
    check_gt!(diff_context_profile.get_samples_count(), 0, c"diff_context_profile->GetSamplesCount() > 0");
    let mut i: i32 = 0;
    while i < diff_context_profile.get_samples_count() {
        // GC State do not have a context
        // first frame and native code reports as external
        rt::check!(matches!(diff_context_profile.get_sample_state(i), StateTag::IDLE) || matches!(diff_context_profile.get_sample_state(i), StateTag::GC) || matches!(diff_context_profile.get_sample_state(i), StateTag::EXTERNAL), v8_fatal, c"diff_context_profile->GetSampleState(i) == StateTag::IDLE || diff_context_profile->GetSampleState(i) == StateTag::GC || diff_context_profile->GetSampleState(i) == StateTag::EXTERNAL");
        i += 1;
    }
}

pub static REGISTER_TEST_CONTEXT_ISOLATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_isolation() {
    REGISTER_TEST_CONTEXT_ISOLATION.p().construct(
        Some(test_context_isolation),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"ContextIsolation".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_ISOLATION.p());
}

pub unsafe fn validate_embedder_state(profile: Ptr<CpuProfile>, expected_tag: EmbedderStateTag) {
    let mut i: i32 = 0;
    while i < profile.get_samples_count() {
        if matches!(profile.get_sample_state(i), StateTag::GC)
            || matches!(profile.get_sample_state(i), StateTag::LOGGING)
        {
            // Samples captured during a GC (including logging during GC) might not
            // have an EmbedderState
            check!(profile.get_sample_embedder_state(i) == expected_tag || profile.get_sample_embedder_state(i) == embedder_state_tag::EMPTY, c"profile->GetSampleEmbedderState(i) == expected_tag || profile->GetSampleEmbedderState(i) == EmbedderStateTag::EMPTY");
        } else {
            check_eq!(
                profile.get_sample_embedder_state(i),
                expected_tag,
                c"profile->GetSampleEmbedderState(i) == expected_tag"
            );
        }
        i += 1;
    }
}

/// Tests that embedder states from other contexts aren't recorded
pub unsafe fn test_embedder_context_isolation() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(execution_env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _handle_scope = rt::scoped(HandleScope::new(execution_env.i_isolate()));
    let isolate = execution_env.isolate();
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(execution_env.local());
    let diff_context = Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    {
        check_null!(
            CcTest::i_isolate().current_embedder_state(),
            c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
        );
        // prepare other embedder state
        rt::object!(scope = EmbedderStateScope::construct(isolate, diff_context, embedder_state_tag::OTHER));
        check_eq!(
            CcTest::i_isolate().current_embedder_state().get_state(),
            embedder_state_tag::OTHER,
            c"CcTest::i_isolate()->current_embedder_state()->GetState() == EmbedderStateTag::OTHER"
        );
        rt::scoped!(
            ProfilerHelper,
            helper = ProfilerHelper::new(execution_env.local(), CpuProfilingLoggingMode::LazyLogging)
        );
        compile_run_str(c"\n      function optimized() {\n        CollectSample();\n      }\n\n      function unoptimized() {\n        CollectSample();\n      }\n\n      function start() {\n        // Test optimized functions\n        %PrepareFunctionForOptimization(optimized);\n        optimized();\n        optimized();\n        %OptimizeFunctionOnNextCall(optimized);\n        optimized();\n\n        // Test unoptimized functions\n        %NeverOptimizeFunction(unoptimized);\n        unoptimized();\n\n        // Test callback\n        CollectSample();\n      }\n    ".p());
        let function = get_function(execution_env.local(), c"start".p());
        let profile = helper.run(
            function,
            Ptr::null(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            execution_env.local(),
            None,
        );
        validate_embedder_state(profile, embedder_state_tag::EMPTY);
    }
    check_null!(
        CcTest::i_isolate().current_embedder_state(),
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static REGISTER_TEST_EMBEDDER_CONTEXT_ISOLATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_context_isolation() {
    REGISTER_TEST_EMBEDDER_CONTEXT_ISOLATION.p().construct(
        Some(test_embedder_context_isolation),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"EmbedderContextIsolation".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_CONTEXT_ISOLATION.p());
}

/// Tests that embedder states from same context are recorded
pub unsafe fn test_embedder_state_propagate() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(execution_env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(execution_env.i_isolate()));
    let isolate = execution_env.isolate();
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(execution_env.local());
    {
        // prepare embedder state
        rt::object!(
            embedder_state = EmbedderState::construct(isolate, execution_env.local(), embedder_state_tag::OTHER)
        );
        check_eq!(
            CcTest::i_isolate().current_embedder_state(),
            embedder_state,
            c"CcTest::i_isolate()->current_embedder_state() == &embedderState"
        );
        rt::scoped!(
            ProfilerHelper,
            helper = ProfilerHelper::new(execution_env.local(), CpuProfilingLoggingMode::LazyLogging)
        );
        compile_run_str(c"\n      function optimized() {\n        CollectSample();\n      }\n\n      function unoptimized() {\n        CollectSample();\n      }\n\n      function start() {\n        // Test optimized functions\n        %PrepareFunctionForOptimization(optimized);\n        optimized();\n        optimized();\n        %OptimizeFunctionOnNextCall(optimized);\n        optimized();\n\n        // Test unoptimized functions\n        %NeverOptimizeFunction(unoptimized);\n        unoptimized();\n\n        // Test callback\n        CollectSample();\n      }\n    ".p());
        let function = get_function(execution_env.local(), c"start".p());
        let profile = helper.run(
            function,
            Ptr::null(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            execution_env.local(),
            None,
        );
        validate_embedder_state(profile, embedder_state_tag::OTHER);
    }
    check_null!(
        CcTest::i_isolate().current_embedder_state(),
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static REGISTER_TEST_EMBEDDER_STATE_PROPAGATE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_state_propagate() {
    REGISTER_TEST_EMBEDDER_STATE_PROPAGATE.p().construct(
        Some(test_embedder_state_propagate),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"EmbedderStatePropagate".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_STATE_PROPAGATE.p());
}

/// Tests that embedder states from same context are recorded
/// even after native context move
pub unsafe fn test_embedder_state_propagate_native_context_move() {
    // Reusing context addresses will cause this test to fail.
    if V8_FLAGS.gc_global.to_value()
        || V8_FLAGS.stress_compaction.to_value()
        || V8_FLAGS.stress_incremental_marking.to_value()
    {
        return;
    }
    // If no compaction is performed when a GC with stack is invoked (which
    // happens, e.g., with conservative stack scanning), this test will fail.
    if !V8_FLAGS.compact_with_stack.to_value() {
        return;
    }
    if V8_FLAGS.conservative_stack_scanning.to_value() {
        return;
    }
    if V8_FLAGS.precise_object_pinning.to_value() {
        return;
    }
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(manual_gc_scope = ManualGCScope::construct((*CC_TEST_ISOLATE.p()).cast()));
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
    let _scope = rt::scoped(HandleScope::new(CcTest::i_isolate()));
    // Ensures that the context isn't allocated on a NEVER_EVACUATE page.
    abandon_currently_free_memory(CcTest::i_isolate().heap_mut().old_space().cast());
    rt::object!(execution_env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = execution_env.isolate();
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(execution_env.local());
    {
        // prepare embedder state
        rt::object!(
            embedder_state = EmbedderState::construct(isolate, execution_env.local(), embedder_state_tag::OTHER)
        );
        check_eq!(
            CcTest::i_isolate().current_embedder_state(),
            embedder_state,
            c"CcTest::i_isolate()->current_embedder_state() == &embedderState"
        );
        let initial_address = CcTest::i_isolate().current_embedder_state().native_context_address();
        check!(
            !NormalPage::from_address(initial_address).never_evacuate(),
            c"!NormalPage::FromAddress(initial_address)->never_evacuate()"
        );
        // Install a function that triggers the native context to be moved.
        let move_func_template = FunctionTemplate::make(
            execution_env.isolate(),
            Some(|info: *const FunctionCallbackInfo<Value>| {
                let info = Ptr::new(info);
                let isolate = info.get_isolate().cast::<Isolate>();
                force_evacuation_candidate(NormalPage::from_heap_object(isolate.raw_native_context().base));
                invoke_major_gc(isolate.heap_mut());
            }),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let move_func = Ptr::to(&mut move_func_template.get_function(execution_env.local())).to_local_checked();
        move_func.set_name(v8_str(c"ForceNativeContextMove".p()));
        Ptr::to(&mut execution_env.arrow().global().set(
            execution_env.local(),
            Local::from_local(v8_str(c"ForceNativeContextMove".p())),
            Local::from_local_function(move_func),
        ))
        .from_just_move();
        rt::scoped!(
            ProfilerHelper,
            helper = ProfilerHelper::new(execution_env.local(), CpuProfilingLoggingMode::LazyLogging)
        );
        compile_run_str(
            c"\n      function start() {\n        ForceNativeContextMove();\n        CollectSample();\n      }\n    "
                .p(),
        );
        let function = get_function(execution_env.local(), c"start".p());
        let profile = helper.run(
            function,
            Ptr::null(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            execution_env.local(),
            None,
        );
        validate_embedder_state(profile, embedder_state_tag::OTHER);
        let new_address = CcTest::i_isolate().current_embedder_state().native_context_address();
        check_ne!(initial_address, new_address, c"initial_address != new_address");
    }
    check_null!(
        CcTest::i_isolate().current_embedder_state(),
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static REGISTER_TEST_EMBEDDER_STATE_PROPAGATE_NATIVE_CONTEXT_MOVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_embedder_state_propagate_native_context_move() {
    REGISTER_TEST_EMBEDDER_STATE_PROPAGATE_NATIVE_CONTEXT_MOVE.p().construct(
        Some(test_embedder_state_propagate_native_context_move),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"EmbedderStatePropagateNativeContextMove".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMBEDDER_STATE_PROPAGATE_NATIVE_CONTEXT_MOVE.p());
}

/// Sentinel value returned by the test extractor. Must be a non-null,
/// non-trivial bit pattern so we can distinguish "extractor ran and stored
/// its value" from "context never set" (nullptr) and from accidental write
/// of zero/one. The extractor counter records how many times the extractor
/// was invoked, for sanity-checking.
pub static SAMPLE_CONTEXT_SENTINEL: rt::Const<Ptr<rt::c_void>> =
    rt::Const::new(Ptr::new(3405705229usize as *mut rt::c_void));

pub static G_EXTRACTOR_CALL_COUNT: rt::Global<atomic<i32, __atomic_base<i32>>> = rt::Global::zeroed();

pub unsafe fn test_sample_context_extractor_plain(p0: *mut v8_isolate::Isolate) -> *mut rt::c_void {
    test_sample_context_extractor_with_isolate(Ptr::new(p0)).raw()
}

pub unsafe fn test_sample_context_extractor_with_isolate(p1: Ptr<v8_isolate::Isolate>) -> Ptr<rt::c_void> {
    G_EXTRACTOR_CALL_COUNT.p().fetch_add(1, MEMORY_ORDER_RELAXED);
    *SAMPLE_CONTEXT_SENTINEL.p()
}

/// Samples are requested explicitly rather than waiting for the sampling
/// thread, so that the expectations below hold regardless of how slowly the
/// build under test executes.
pub const COLLECT_SAMPLE_COUNT: i32 = 10;

pub static SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"function start() {\n  for (var i = 0; i < 10; i++) {\n    CollectSample();\n  }\n}\n".as_ptr(),
));

/// Tests that an embedder SampleContextExtractor installed via
/// CpuProfiler::set_sample_context_extractor is invoked for each sample and its
/// return value is retrievable through CpuProfile::get_sample_context.
pub unsafe fn test_sample_context_extractor() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    G_EXTRACTOR_CALL_COUNT.p().store(0, MEMORY_ORDER_RELAXED);
    install_collect_sample_function(env.local());
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        Some(test_sample_context_extractor_plain),
    );
    // Every explicitly collected sample is recorded, plus the stack captured
    // when profiling started, plus however many the sampling thread managed.
    check_ge!(profile.get_samples_count(), c"profile->GetSamplesCount() >= kCollectSampleCount");
    // Every sample carries the value the extractor returned, whichever path
    // captured it. Any other value would mean V8 mangled the pointer in
    // transit.
    let mut i: i32 = 0;
    while i < profile.get_samples_count() {
        check_eq!(
            *SAMPLE_CONTEXT_SENTINEL.p(),
            profile.get_sample_context(i),
            c"kSampleContextSentinel == profile->GetSampleContext(i)"
        );
        i += 1;
    }
    // The extractor runs once per captured sample, including any that were
    // dropped before reaching the profile.
    check_ge!(
        G_EXTRACTOR_CALL_COUNT.p().load(MEMORY_ORDER_RELAXED),
        profile.get_samples_count(),
        c"g_extractor_call_count.load(std::memory_order_relaxed) >= profile->GetSamplesCount()"
    );
    profile.delete();
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor() {
    REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR.p().construct(
        Some(test_sample_context_extractor),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SampleContextExtractor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR.p());
}

/// Tests that when no extractor is installed on the CpuProfiler, every
/// sample's get_sample_context() returns nullptr (i.e. the default carries
/// through, no spurious writes).
pub unsafe fn test_sample_context_extractor_absent() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    // helper.Run() installs no extractor by default.
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    check_ge!(profile.get_samples_count(), c"profile->GetSamplesCount() >= kCollectSampleCount");
    let mut i: i32 = 0;
    while i < profile.get_samples_count() {
        check_null!(profile.get_sample_context(i), c"(profile->GetSampleContext(i)) == nullptr");
        i += 1;
    }
    profile.delete();
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_ABSENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor_absent() {
    REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_ABSENT.p().construct(
        Some(test_sample_context_extractor_absent),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SampleContextExtractorAbsent".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_ABSENT.p());
}

// Tests that two CpuProfiler instances on the same isolate keep their
// extractors isolated from one another: each only sees the value its own
// extractor returned.

pub static EXTRACTOR_A_SENTINEL: rt::Const<Ptr<rt::c_void>> =
    rt::Const::new(Ptr::new(2863311530usize as *mut rt::c_void));

pub static EXTRACTOR_B_SENTINEL: rt::Const<Ptr<rt::c_void>> =
    rt::Const::new(Ptr::new(3149642683usize as *mut rt::c_void));

pub unsafe fn extractor_a_plain(p0: *mut v8_isolate::Isolate) -> *mut rt::c_void { extractor_a(Ptr::new(p0)).raw() }

pub unsafe fn extractor_a(p1: Ptr<v8_isolate::Isolate>) -> Ptr<rt::c_void> { *EXTRACTOR_A_SENTINEL.p() }

pub unsafe fn extractor_b_plain(p0: *mut v8_isolate::Isolate) -> *mut rt::c_void { extractor_b(Ptr::new(p0)).raw() }

pub unsafe fn extractor_b(p1: Ptr<v8_isolate::Isolate>) -> Ptr<rt::c_void> { *EXTRACTOR_B_SENTINEL.p() }

pub unsafe fn test_sample_context_extractor_per_profiler_isolation() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    let profiler_a =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let profiler_b =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    profiler_a.set_sample_context_extractor(Some(extractor_a_plain));
    profiler_b.set_sample_context_extractor(Some(extractor_b_plain));
    let name_a = v8_str(c"profile_a".p());
    let name_b = v8_str(c"profile_b".p());
    let result_a = profiler_a.start_string(name_a, /* record_samples */ true);
    let result_b = profiler_b.start_string(name_b, /* record_samples */ true);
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
    Ptr::to(&mut function.call(env.local(), Local::from_local_object(env.local().global()), 0, Ptr::null()))
        .to_local_checked();
    let profile_a = profiler_a.stop_profiling(name_a);
    let profile_b = profiler_b.stop_profiling(name_b);
    check_2!(profile_a, c"profile_a");
    check_2!(profile_b, c"profile_b");
    // Each profile must contain only its own sentinel — confirming the
    // extractor is scoped to its CpuProfiler instance.
    check_ge!(profile_a.get_samples_count(), c"profile_a->GetSamplesCount() >= kCollectSampleCount");
    let mut i: i32 = 0;
    while i < profile_a.get_samples_count() {
        check_eq!(
            *EXTRACTOR_A_SENTINEL.p(),
            profile_a.get_sample_context(i),
            c"kExtractorASentinel == profile_a->GetSampleContext(i)"
        );
        i += 1;
    }
    check_ge!(profile_b.get_samples_count(), c"profile_b->GetSamplesCount() >= kCollectSampleCount");
    let mut i: i32 = 0;
    while i < profile_b.get_samples_count() {
        check_eq!(
            *EXTRACTOR_B_SENTINEL.p(),
            profile_b.get_sample_context(i),
            c"kExtractorBSentinel == profile_b->GetSampleContext(i)"
        );
        i += 1;
    }
    profile_a.delete();
    profile_b.delete();
    profiler_a.dispose();
    profiler_b.dispose();
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_PER_PROFILER_ISOLATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor_per_profiler_isolation() {
    REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_PER_PROFILER_ISOLATION.p().construct(
        Some(test_sample_context_extractor_per_profiler_isolation),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SampleContextExtractorPerProfilerIsolation".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_PER_PROFILER_ISOLATION.p());
}

/// Tests that the extractor installed on a CpuProfiler is read anew each time
/// it starts profiling, so it can be replaced or removed between sessions.
pub unsafe fn test_sample_context_extractor_replaced() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    for session in rt::each_in(TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED_SESSIONS.p()) {
        let profile = helper.run(
            function,
            Ptr::null(),
            0,
            0,
            0,
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            Local::new(),
            session.extractor,
        );
        check_ge!(profile.get_samples_count(), c"profile->GetSamplesCount() >= kCollectSampleCount");
        let mut i: i32 = 0;
        while i < profile.get_samples_count() {
            check_eq!(
                session.expected,
                profile.get_sample_context(i),
                c"session.expected == profile->GetSampleContext(i)"
            );
            i += 1;
        }
        profile.delete();
    }
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor_replaced() {
    REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED.p().construct(
        Some(test_sample_context_extractor_replaced),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SampleContextExtractorReplaced".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSampleContextExtractorReplacedStruct {
    pub extractor: Option<unsafe fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    pub expected: Ptr<rt::c_void>,
}

pub static TEST_SAMPLE_CONTEXT_EXTRACTOR_REPLACED_SESSIONS: rt::Const<[TestSampleContextExtractorReplacedStruct; 3]> =
    rt::Const::new([
        TestSampleContextExtractorReplacedStruct {
            extractor: Some(extractor_a_plain),
            expected: Ptr::new(2863311530usize as *mut rt::c_void),
        },
        TestSampleContextExtractorReplacedStruct {
            extractor: Some(extractor_b_plain),
            expected: Ptr::new(3149642683usize as *mut rt::c_void),
        },
        TestSampleContextExtractorReplacedStruct { extractor: None, expected: Ptr::null() },
    ]);

/// Tests that the extractor keeps being invoked for as long as the CpuProfiler
/// records any profile, including after the profile that was active when it
/// started profiling has stopped.
pub unsafe fn test_sample_context_extractor_outlives_first_profile() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    install_collect_sample_function(env.local());
    compile_run_str(*SAMPLE_CONTEXT_EXTRACTOR_TEST_SOURCE.p());
    let function = get_function(env.local(), c"start".p());
    let profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    profiler.set_sample_context_extractor(Some(extractor_a_plain));
    let first = v8_str(c"first".p());
    let second = v8_str(c"second".p());
    // record_samples
    rt::check!(
        matches!(profiler.start_string(first, true).status, CpuProfilingStatus::Started),
        v8_fatal,
        c"profiler->Start(first, true).status == v8::CpuProfilingStatus::kStarted"
    );
    // record_samples
    rt::check!(
        matches!(profiler.start_string(second, true).status, CpuProfilingStatus::Started),
        v8_fatal,
        c"profiler->Start(second, true).status == v8::CpuProfilingStatus::kStarted"
    );
    profiler.stop_profiling(first).delete();
    Ptr::to(&mut function.call(env.local(), Local::from_local_object(env.local().global()), 0, Ptr::null()))
        .to_local_checked();
    // Stopping the last profile drains all samples still queued for it.
    let profile = profiler.stop_profiling(second);
    check_2!(profile, c"profile");
    check_ge!(profile.get_samples_count(), c"profile->GetSamplesCount() >= kCollectSampleCount");
    let mut i: i32 = 0;
    while i < profile.get_samples_count() {
        check_eq!(
            *EXTRACTOR_A_SENTINEL.p(),
            profile.get_sample_context(i),
            c"kExtractorASentinel == profile->GetSampleContext(i)"
        );
        i += 1;
    }
    profile.delete();
    profiler.dispose();
}

pub static REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_OUTLIVES_FIRST_PROFILE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_sample_context_extractor_outlives_first_profile() {
    REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_OUTLIVES_FIRST_PROFILE.p().construct(
        Some(test_sample_context_extractor_outlives_first_profile),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SampleContextExtractorOutlivesFirstProfile".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SAMPLE_CONTEXT_EXTRACTOR_OUTLIVES_FIRST_PROFILE.p());
}

/// Tests that when a native context that's being filtered is moved, we continue
/// to track its execution.
pub unsafe fn test_context_filter_moved_native_context() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(manual_gc_scope = ManualGCScope::construct((*CC_TEST_ISOLATE.p()).cast()));
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(HandleScope::new(env.i_isolate()));
    // Install collect_sample callback for more deterministic sampling.
    install_collect_sample_function(env.local());
    // Install a function that triggers the native context to be moved.
    let move_func_template = FunctionTemplate::make(
        env.isolate(),
        Some(|info: *const FunctionCallbackInfo<Value>| {
            let info = Ptr::new(info);
            let isolate = info.get_isolate().cast::<Isolate>();
            force_evacuation_candidate(NormalPage::from_heap_object(isolate.raw_native_context().base));
            invoke_major_gc(isolate.heap_mut());
        }),
        Local::new(),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let move_func = Ptr::to(&mut move_func_template.get_function(env.local())).to_local_checked();
    move_func.set_name(v8_str(c"ForceNativeContextMove".p()));
    Ptr::to(&mut env.arrow().global().set(
        env.local(),
        Local::from_local(v8_str(c"ForceNativeContextMove".p())),
        Local::from_local_function(move_func),
    ))
    .from_just_move();
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    compile_run_str(
        c"\n      function start() {\n        ForceNativeContextMove();\n        CollectSample();\n      }\n    ".p(),
    );
    let function = get_function(env.local(), c"start".p());
    let profile = helper.run(
        function,
        Ptr::null(),
        0,
        0,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        env.local(),
        None,
    );
    let root = profile.get_top_down_root();
    let start_node = find_child(root, c"start".p());
    check_2!(start_node, c"start_node");
    // Verify that after moving the native context, collect_sample is still
    // recorded.
    let callback_node = find_child(start_node, c"CollectSample".p());
    check_2!(callback_node, c"callback_node");
}

pub static REGISTER_TEST_CONTEXT_FILTER_MOVED_NATIVE_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_context_filter_moved_native_context() {
    REGISTER_TEST_CONTEXT_FILTER_MOVED_NATIVE_CONTEXT.p().construct(
        Some(test_context_filter_moved_native_context),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"ContextFilterMovedNativeContext".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CONTEXT_FILTER_MOVED_NATIVE_CONTEXT.p());
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EntryCountMode {
    All,
    OnlyInlined,
}

/// Count the number of unique source positions.
pub unsafe fn get_source_position_entry_count(isolate: Ptr<Isolate>, source: Ptr<i8>, mode: EntryCountMode) -> i32 {
    rt::scoped!(UnorderedSetIsize, raw_position_set = UnorderedSetIsize::new());
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_data(
        compile_run_str(source).deref().cast(),
    ));
    if function.active_tier_is_ignition(IsolateForSandbox::from_isolate(isolate)) {
        return -1;
    }
    let code = <DirectHandle<Code>>::with_object(function.code(IsolateForSandbox::from_isolate(isolate)), isolate);
    rt::local!(
        iterator = SourcePositionTableIterator::construct(
            checked_cast_tagged::<TrustedByteArray, _, _, CastTraitsTrustedByteArray, _>(code.source_position_table()),
            IterationFilter::JavaScriptOnly,
            FunctionEntryFilter::SkipFunctionEntry
        )
    );
    while !iterator.done() {
        if matches!(mode, EntryCountMode::All) || iterator.source_position().is_inlined() {
            raw_position_set.insert(Ptr::to(&mut iterator.source_position().raw()));
        }
        iterator.advance();
    }
    raw_position_set.size() as i32
}

pub unsafe fn test_detailed_source_position_api() {
    V8_FLAGS.detailed_line_info.set(false);
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = v8_isolate::Isolate::make(create_params);
    let source = c"function fib(i) {  if (i <= 1) return 1;   return fib(i - 1) +         fib(i - 2);}%PrepareFunctionForOptimization(fib);\nfib(5);%OptimizeFunctionOnNextCall(fib);fib(5);fib".p();
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let i_isolate = isolate.cast::<Isolate>();
        check!(
            !i_isolate.needs_detailed_optimized_code_line_info(),
            c"!i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let non_detailed_positions = get_source_position_entry_count(i_isolate, source, EntryCountMode::All);
        CpuProfiler::use_detailed_source_positions_for_profiling(isolate);
        check!(i_isolate.needs_detailed_optimized_code_line_info(), c"i_isolate->NeedsDetailedOptimizedCodeLineInfo()");
        let detailed_positions = get_source_position_entry_count(i_isolate, source, EntryCountMode::All);
        check!((non_detailed_positions == -1 && detailed_positions == -1) || non_detailed_positions <= detailed_positions, c"(non_detailed_positions == -1 && detailed_positions == -1) || non_detailed_positions <= detailed_positions");
    }
    isolate.dispose();
}

pub static REGISTER_TEST_DETAILED_SOURCE_POSITION_API: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_detailed_source_position_api() {
    REGISTER_TEST_DETAILED_SOURCE_POSITION_API.p().construct(
        Some(test_detailed_source_position_api),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DetailedSourcePositionAPI".p(),
        true,
        false,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DETAILED_SOURCE_POSITION_API.p());
}

pub unsafe fn test_detailed_source_position_api_inlining() {
    V8_FLAGS.detailed_line_info.set(false);
    V8_FLAGS.turbo_inlining.set(true);
    V8_FLAGS.stress_inline.set(true);
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = v8_isolate::Isolate::make(create_params);
    let source = c"\n    function foo(x) {\n      return bar(x) + 1;\n    }\n\n    function bar(x) {\n      var y = 1;\n      for (var i = 0; i < x; ++i) {\n        y = y * x;\n      }\n      return x;\n    }\n\n    %EnsureFeedbackVectorForFunction(bar);\n    %PrepareFunctionForOptimization(foo);\n    foo(5);\n    %OptimizeFunctionOnNextCall(foo);\n    foo(5);\n    foo;\n  ".p();
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let i_isolate = isolate.cast::<Isolate>();
        check!(
            !i_isolate.needs_detailed_optimized_code_line_info(),
            c"!i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let non_detailed_positions = get_source_position_entry_count(i_isolate, source, EntryCountMode::All);
        let non_detailed_inlined_positions =
            get_source_position_entry_count(i_isolate, source, EntryCountMode::OnlyInlined);
        CpuProfiler::use_detailed_source_positions_for_profiling(isolate);
        check!(i_isolate.needs_detailed_optimized_code_line_info(), c"i_isolate->NeedsDetailedOptimizedCodeLineInfo()");
        let detailed_positions = get_source_position_entry_count(i_isolate, source, EntryCountMode::All);
        let detailed_inlined_positions =
            get_source_position_entry_count(i_isolate, source, EntryCountMode::OnlyInlined);
        if non_detailed_positions == -1 {
            check_eq!(non_detailed_positions, detailed_positions, c"non_detailed_positions == detailed_positions");
        } else {
            check_le!(non_detailed_positions, detailed_positions, c"non_detailed_positions <= detailed_positions");
            check_le!(
                non_detailed_inlined_positions,
                detailed_inlined_positions,
                c"non_detailed_inlined_positions <= detailed_inlined_positions"
            );
        }
    }
    isolate.dispose();
}

pub static REGISTER_TEST_DETAILED_SOURCE_POSITION_API_INLINING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_detailed_source_position_api_inlining() {
    REGISTER_TEST_DETAILED_SOURCE_POSITION_API_INLINING.p().construct(
        Some(test_detailed_source_position_api_inlining),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"DetailedSourcePositionAPI_Inlining".p(),
        true,
        false,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DETAILED_SOURCE_POSITION_API_INLINING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiReceiver {
    pub result: ApiCheckerResultFlags,
}

impl FastApiReceiver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { result: ApiCheckerResultFlags::from_flag_api_checker_result(ApiCheckerResult::NotCalled) }
    }

    #[inline]
    pub unsafe fn fast_callback(
        receiver_obj: Local<v8_object::Object>,
        argument: i32,
        options: Ptr<FastApiCallbackOptions>,
    ) {
        // TODO(mslekova): The fallback is not used by the test. Replace this
        // with a CHECK.
        check!(is_valid_unwrap_object(receiver_obj.deref()), c"IsValidUnwrapObject(*receiver_obj)");
        let receiver = get_internal_field::<Self>(receiver_obj.deref(), FAST_API_RECEIVER_TAG);
        receiver.result.bitor_assign(ApiCheckerResult::FastCalled);
        // Artificially slow down the callback with a predictable amount of time.
        // This ensures the test has a relatively stable run time on various
        // platforms and protects it from flakyness.
        OS::sleep(TimeDelta::from_milliseconds(100));
    }

    pub unsafe fn fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let receiver_obj = info.this_().deref();
        if !is_valid_unwrap_object(receiver_obj) {
            info.get_isolate().throw_error::<26, 26>(Ptr::new(rt::literal(b"Called with a non-object.\0")));
            return;
        }
        let receiver = get_internal_field::<Self>(receiver_obj, FAST_API_RECEIVER_TAG);
        receiver.result.bitor_assign(ApiCheckerResult::SlowCalled);
    }

    pub unsafe fn slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) { Self::slow_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn did_call_fast(&self) -> bool {
        bitand_4(self.result, ApiCheckerResult::FastCalled).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn did_call_slow(&self) -> bool {
        bitand_4(self.result, ApiCheckerResult::SlowCalled).to_mask_type() != 0
    }
}

pub unsafe fn create_api_code(env: Ptr<LocalContext>) -> Local<Function> {
    let foo_name = c"foo".p();
    let script = c"function foo(arg) {  for (let i = 0; i < arg; ++i) { receiver.api_func(i); }}%PrepareFunctionForOptimization(foo);foo(42); foo(42);%OptimizeFunctionOnNextCall(foo);".p();
    compile_run_str(script);
    get_function(env.local(), foo_name)
}

pub unsafe fn test_can_start_stop_profiler_with_titles_and_ids() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging
        )
    );
    let anonymous_id_1: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling(t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let title_id: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_str(c"title".p(), t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    let anonymous_id_2: u32 = {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling(t, unique_ptr::from_ptrrtcvoid(Ptr::null())).id
    };
    check_ne!(anonymous_id_1, title_id, c"anonymous_id_1 != title_id");
    check_ne!(anonymous_id_1, anonymous_id_2, c"anonymous_id_1 != anonymous_id_2");
    check_ne!(anonymous_id_2, title_id, c"anonymous_id_2 != title_id");
    let profile_with_title = profiler.stop_profiling(c"title".p());
    check_2!(profile_with_title, c"profile_with_title");
    check_eq!(title_id, profile_with_title.id(), c"title_id == profile_with_title->id()");
    let profile_with_id = profiler.stop_profiling_u32(anonymous_id_1);
    check_2!(profile_with_id, c"profile_with_id");
    check_eq!(anonymous_id_1, profile_with_id.id(), c"anonymous_id_1 == profile_with_id->id()");
    let profile_with_id_2 = profiler.stop_profiling_u32(anonymous_id_2);
    check_2!(profile_with_id_2, c"profile_with_id_2");
    check_eq!(anonymous_id_2, profile_with_id_2.id(), c"anonymous_id_2 == profile_with_id_2->id()");
}

pub static REGISTER_TEST_CAN_START_STOP_PROFILER_WITH_TITLES_AND_IDS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_can_start_stop_profiler_with_titles_and_ids() {
    REGISTER_TEST_CAN_START_STOP_PROFILER_WITH_TITLES_AND_IDS.p().construct(
        Some(test_can_start_stop_profiler_with_titles_and_ids),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CanStartStopProfilerWithTitlesAndIds".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CAN_START_STOP_PROFILER_WITH_TITLES_AND_IDS.p());
}

pub unsafe fn test_no_profiling_protector_cpu_profiler() {
    if V8_FLAGS.jitless.to_value() {
        return;
    }
    rt::object!(scope_turbofan = FlagScope::<bool>::construct(V8_FLAGS.p().turbofan.p(), true));
    rt::object!(scope_maglev = FlagScope::<bool>::construct(V8_FLAGS.p().maglev.p(), true));
    rt::object!(scope_allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
    CcTest::initialize_vm();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let i_isolate = isolate.cast::<Isolate>();
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let receiver_templ = FunctionTemplate::make(
        isolate,
        Some(|info: *const FunctionCallbackInfo<Value>| {
            let info = Ptr::new(info);
            check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
            // Artificially slow down the callback with a predictable amount of
            // time. This ensures the test has a relatively stable run time on
            // various platforms and protects it from flakyness.
            OS::sleep(TimeDelta::from_milliseconds(100));
        }),
        Local::<Data>::from_local_value(Local::new()),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        Ptr::null(),
        0,
        0,
        0,
    );
    let object_template = ObjectTemplate::make(isolate, Local::new());
    let api_func_str = c"api_func".p();
    object_template.set_isolate(
        isolate,
        api_func_str,
        Local::<Data>::from_local_function_template(receiver_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    env.arrow()
        .global()
        .set(env.local(), Local::from_local(v8_str(c"receiver".p())), Local::from_local_object(object))
        .check();
    // Prepare the code.
    let function = create_api_code(env);
    let i_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        function.deref(),
    ));
    check!(
        !i_function.code(IsolateForSandbox::from_isolate(i_isolate)).is_optimized_code(),
        c"!i_function->code(i_isolate)->is_optimized_code()"
    );
    compile_run_str(c"foo(42);".p());
    let code =
        <DirectHandle<Code>>::with_object(i_function.code(IsolateForSandbox::from_isolate(i_isolate)), i_isolate);
    check!(code.is_optimized_code(), c"code->is_optimized_code()");
    check!(!code.marked_for_deoptimization(), c"!code->marked_for_deoptimization()");
    check!(Protectors::is_no_profiling_intact(i_isolate), c"Protectors::IsNoProfilingIntact(i_isolate)");
    // Setup and start CPU profiler.
    let num_runs_arg: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(env.isolate(), num_runs_arg))];
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::EagerLogging));
    // Run some code to ensure that interrupt request that should invalidate
    // NoProfilingProtector is processed.
    compile_run_str(c"(function () {})();".p());
    // Enabling of the profiler should trigger code deoptimization.
    check!(!Protectors::is_no_profiling_intact(i_isolate), c"!Protectors::IsNoProfilingIntact(i_isolate)");
    check!(code.marked_for_deoptimization(), c"code->marked_for_deoptimization()");
    // Optimize function again, now it should be compiled with support for
    // Api functions profiling.
    compile_run_str(c"%OptimizeFunctionOnNextCall(foo); foo(55);".p());
    let external_samples: u32 = 1000;
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        0,
        external_samples,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    // Check that generated profile has the expected structure.
    let root = profile.get_top_down_root();
    let foo_node = get_child_context(env.local(), root, c"foo".p());
    let api_func_node = get_child_context(env.local(), foo_node, api_func_str);
    check_not_null!(api_func_node, c"(api_func_node) != nullptr");
    let _cmp = matches!(api_func_node.get_source_type(), CpuProfileNodeSourceType::Callback);
    rt::check!(_cmp, v8_fatal, c"api_func_node->GetSourceType() == CpuProfileNode::kCallback");
    // Ensure the API function frame appears only once in the stack trace.
    let api_func_node2 = find_child_context(env.local(), api_func_node, api_func_str);
    check_null!(api_func_node2, c"(api_func_node2) == nullptr");
    let foo_ticks = foo_node.get_hit_count() as i32;
    let api_func_ticks = api_func_node.get_hit_count() as i32;
    // Check that at least 80% of the samples in foo hit the fast callback.
    let _cmp = foo_ticks as f64 <= api_func_ticks as f64 * 0.2;
    rt::check!(_cmp, v8_fatal, c"foo_ticks <= api_func_ticks * 0.2");
    // The following constant in the CHECK is because above we expect at least
    // 1000 samples with EXTERNAL type (see external_samples). Since the only
    // thing that generates those kind of samples is the fast callback, then
    // we're supposed to have close to 1000 ticks in its node. Since the CPU
    // profiler is nondeterministic, we've allowed for some slack, otherwise
    // this could be 1000 instead of 800.
    check_ge!(api_func_ticks, 800, c"api_func_ticks >= 800");
    profile.delete();
}

pub static REGISTER_TEST_NO_PROFILING_PROTECTOR_CPU_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_profiling_protector_cpu_profiler() {
    REGISTER_TEST_NO_PROFILING_PROTECTOR_CPU_PROFILER.p().construct(
        Some(test_no_profiling_protector_cpu_profiler),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"NoProfilingProtectorCPUProfiler".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_PROFILING_PROTECTOR_CPU_PROFILER.p());
}

pub unsafe fn test_fast_api_cpu_profiler() {
    // None of the following configurations include JSCallReducer.
    if V8_FLAGS.jitless.to_value() {
        return;
    }
    rt::object!(scope_turbofan = FlagScope::<bool>::construct(V8_FLAGS.p().turbofan.p(), true));
    rt::object!(scope_turbo_fast_api_calls = FlagScope::<bool>::construct(V8_FLAGS.p().turbo_fast_api_calls.p(), true));
    rt::object!(scope_allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
    rt::object!(scope_prof_browser_mode = FlagScope::<bool>::construct(V8_FLAGS.p().prof_browser_mode.p(), false));
    rt::object!(scope_maglev = FlagScope::<bool>::construct(V8_FLAGS.p().maglev.p(), false));
    rt::object!(
        scope_optimize_on_next_call_optimizes_to_maglev =
            FlagScope::<bool>::construct(V8_FLAGS.p().optimize_on_next_call_optimizes_to_maglev.p(), false)
    );
    CcTest::initialize_vm();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let i_isolate = isolate.cast::<Isolate>();
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    // Setup the fast call.
    let mut receiver = FastApiReceiver::new();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let mut c_func = CFunction::make::<unsafe fn(usize, i32, *mut FastApiCallbackOptions), (), v8_object::Object, i32>(
        Some(FastApiReceiver::fast_callback_plain),
        Int64Representation::Number,
    );
    let receiver_templ = FunctionTemplate::make(
        isolate,
        Some(FastApiReceiver::slow_callback_plain),
        Local::<Data>::from_local_value(Local::new()),
        Local::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        c_func.p(),
        0,
        0,
        0,
    );
    let object_template = ObjectTemplate::make(isolate, Local::new());
    object_template.set_internal_field_count(V8_WRAPPER_OBJECT_INDEX + 1);
    let api_func_str = c"api_func".p();
    object_template.set_isolate(
        isolate,
        api_func_str,
        Local::<Data>::from_local_function_template(receiver_templ),
        NONE,
    );
    let object = Ptr::to(&mut object_template.new_instance(env.local())).to_local_checked();
    object.set_aligned_pointer_in_internal_field(V8_WRAPPER_OBJECT_INDEX, receiver.p().cast(), FAST_API_RECEIVER_TAG);
    let num_runs_arg: i32 = 100;
    env.arrow()
        .global()
        .set(env.local(), Local::from_local(v8_str(c"receiver".p())), Local::from_local_object(object))
        .check();
    // Prepare the code.
    let function = create_api_code(env);
    // Setup and start CPU profiler.
    let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_integer(Integer::make(env.isolate(), num_runs_arg))];
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::EagerLogging));
    // TODO(mslekova): We could tweak the following count to reduce test
    // runtime, while still keeping the test stable.
    let external_samples: u32 = 1000;
    let profile = helper.run(
        function,
        args.p().cast(),
        arraysize_2!(args),
        0,
        external_samples,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    // Check if the fast and slow callbacks got executed.
    check!(receiver.did_call_fast(), c"receiver.DidCallFast()");
    check!(receiver.did_call_slow(), c"receiver.DidCallSlow()");
    check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    // Check that generated profile has the expected structure.
    let root = profile.get_top_down_root();
    let foo_node = get_child_context(env.local(), root, c"foo".p());
    let api_func_node = get_child_context(env.local(), foo_node, api_func_str);
    check_not_null!(api_func_node, c"(api_func_node) != nullptr");
    let _cmp = matches!(api_func_node.get_source_type(), CpuProfileNodeSourceType::Callback);
    rt::check!(_cmp, v8_fatal, c"api_func_node->GetSourceType() == CpuProfileNode::kCallback");
    // Ensure the API function frame appears only once in the stack trace.
    let api_func_node2 = find_child_context(env.local(), api_func_node, api_func_str);
    check_null!(api_func_node2, c"(api_func_node2) == nullptr");
    // Check that the CodeEntry is the expected one, i.e. the fast callback.
    let code_entry = api_func_node.cast::<ProfileNode>().entry();
    let instruction_stream_map = profile.cast::<profile_generator::CpuProfile>().cpu_profiler().code_map_for_test();
    let expected_code_entry = instruction_stream_map.find_entry(c_func.get_address().raw() as usize, Ptr::null());
    check_eq!(code_entry, expected_code_entry, c"code_entry == expected_code_entry");
    let foo_ticks = foo_node.get_hit_count() as i32;
    let api_func_ticks = api_func_node.get_hit_count() as i32;
    // Check that at least 80% of the samples in foo hit the fast callback.
    let _cmp = foo_ticks as f64 <= api_func_ticks as f64 * 0.2;
    rt::check!(_cmp, v8_fatal, c"foo_ticks <= api_func_ticks * 0.2");
    // The following constant in the CHECK is because above we expect at least
    // 1000 samples with EXTERNAL type (see external_samples). Since the only
    // thing that generates those kind of samples is the fast callback, then
    // we're supposed to have close to 1000 ticks in its node. Since the CPU
    // profiler is nondeterministic, we've allowed for some slack, otherwise
    // this could be 1000 instead of 800.
    check_ge!(api_func_ticks, 800, c"api_func_ticks >= 800");
    profile.delete();
}

pub static REGISTER_TEST_FAST_API_CPU_PROFILER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_fast_api_cpu_profiler() {
    REGISTER_TEST_FAST_API_CPU_PROFILER.p().construct(
        Some(test_fast_api_cpu_profiler),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"FastApiCPUProfiler".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FAST_API_CPU_PROFILER.p());
}

pub unsafe fn test_bytecode_flush_events_eager_logging() {
    V8_FLAGS.turbofan.set(false);
    V8_FLAGS.optimize_for_size.set(false);
    V8_FLAGS.always_sparkplug.set(false);
    V8_FLAGS.flush_bytecode.set(true);
    V8_FLAGS.allow_natives_syntax.set(true);
    // This test is not compatible with conservative stack scanning, as it
    // expects that the compilation cache is flushed after a number of GCs.
    if V8_FLAGS.conservative_stack_scanning.to_value() {
        return;
    }
    let _test_setup = rt::scoped(TestSetup::new());
    rt::object!(manual_gc_scope = ManualGCScope::construct((*CC_TEST_ISOLATE.p()).cast()));
    CcTest::initialize_vm();
    let isolate = CcTest::isolate();
    let i_isolate = CcTest::i_isolate();
    let factory = i_isolate.factory();
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct(
            i_isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::EagerLogging
        )
    );
    let instruction_stream_map = profiler.code_map_for_test();
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    Context::make(
        isolate,
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    )
    .enter();
    let source = c"function foo() {  var x = 42;  var y = 42;  var z = x + y;};foo()".p();
    let foo_name = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
    // This compile will add the code to the compilation cache.
    {
        let _inner_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        compile_run_str(source);
    }
    // Check function is compiled.
    let func_value = DirectHandle::<Object, Handle<Object>>::from_handle(
        Object::get_property_isolate(
            i_isolate,
            DirectHandle::from_handle_js_global_object(i_isolate.global_object()),
            DirectHandle::from_direct_handle(foo_name),
        )
        .to_handle_checked_2(),
    );
    check!(is_js_function(func_value.deref_object()), c"IsJSFunction(*func_value)");
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(func_value);
    check!(function.shared().is_compiled(), c"function->shared()->is_compiled()");
    let compiled_data = function.shared().get_bytecode_array_isolate(i_isolate);
    let bytecode_start = compiled_data.get_first_bytecode_address();
    check_2!(
        instruction_stream_map.find_entry(bytecode_start, Ptr::null()),
        c"instruction_stream_map->FindEntry(bytecode_start)"
    );
    // The code will survive at least two GCs.
    invoke_major_gc(CcTest::heap());
    invoke_major_gc(CcTest::heap());
    check!(function.shared().is_compiled(), c"function->shared()->is_compiled()");
    SharedFunctionInfo::ensure_old_for_testing(function.shared());
    invoke_major_gc(CcTest::heap());
    // foo should no longer be in the compilation cache
    check!(!function.shared().is_compiled(), c"!function->shared()->is_compiled()");
    check!(!function.is_compiled(IsolateForSandbox::from_isolate(i_isolate)), c"!function->is_compiled(i_isolate)");
    check!(
        instruction_stream_map.find_entry(bytecode_start, Ptr::null()).is_null(),
        c"!instruction_stream_map->FindEntry(bytecode_start)"
    );
}

pub static REGISTER_TEST_BYTECODE_FLUSH_EVENTS_EAGER_LOGGING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_bytecode_flush_events_eager_logging() {
    REGISTER_TEST_BYTECODE_FLUSH_EVENTS_EAGER_LOGGING.p().construct(
        Some(test_bytecode_flush_events_eager_logging),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"BytecodeFlushEventsEagerLogging".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BYTECODE_FLUSH_EVENTS_EAGER_LOGGING.p());
}

/// Ensure that unused code entries are removed after GC with eager logging.
pub unsafe fn test_clear_unused_with_eager_logging() {
    rt::object!(manual_gc = ManualGCScope::construct((*CC_TEST_ISOLATE.p()).cast()));
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(CcTest::heap()));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
    code_observer.construct(isolate, storage);
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::EagerLogging,
            profiles,
            Ptr::null(),
            Ptr::null(),
            code_observer
        )
    );
    let instruction_stream_map = profiler.code_map_for_test();
    let initial_size = instruction_stream_map.size();
    let profiler_size = profiler.get_estimated_memory_usage();
    {
        // Create and run a new script and function, generating 2 code objects.
        // Do this in a new context, so that some_func isn't retained by the
        // context's global object past this scope.
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        compile_run_str(c"function some_func() {}some_func();".p());
        check_gt!(instruction_stream_map.size(), initial_size, c"instruction_stream_map->size() > initial_size");
        check_gt!(
            profiler.get_estimated_memory_usage(),
            profiler_size,
            c"profiler.GetEstimatedMemoryUsage() > profiler_size"
        );
        check_gt!(
            cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
            profiler_size,
            c"profiler.GetAllProfilersMemorySize(isolate) > profiler_size"
        );
    }
    // Clear the compilation cache so that there are no more references to the
    // given two functions.
    isolate.compilation_cache().clear();
    invoke_major_gc(CcTest::heap());
    // Verify that the InstructionStreamMap's size is unchanged post-GC.
    check_eq!(instruction_stream_map.size(), initial_size, c"instruction_stream_map->size() == initial_size");
    check_eq!(
        profiler.get_estimated_memory_usage(),
        profiler_size,
        c"profiler.GetEstimatedMemoryUsage() == profiler_size"
    );
    check_eq!(
        cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
        profiler_size,
        c"profiler.GetAllProfilersMemorySize(isolate) == profiler_size"
    );
}

pub static REGISTER_TEST_CLEAR_UNUSED_WITH_EAGER_LOGGING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_clear_unused_with_eager_logging() {
    REGISTER_TEST_CLEAR_UNUSED_WITH_EAGER_LOGGING.p().construct(
        Some(test_clear_unused_with_eager_logging),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"ClearUnusedWithEagerLogging".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CLEAR_UNUSED_WITH_EAGER_LOGGING.p());
}

/// Ensure that ProfilerCodeObserver doesn't compute estimated size when race
/// condition potential
pub unsafe fn test_skip_estimated_size_when_active_profiling() {
    rt::object!(manual_gc = ManualGCScope::construct((*CC_TEST_ISOLATE.p()).cast()));
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(storage = CodeEntryStorage::construct());
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()).cast::<CpuProfilesCollection>();
    profiles.construct(isolate);
    rt::object!(
        profiler = cpu_profiler::CpuProfiler::construct_with_test_profiles(
            isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::EagerLogging,
            profiles,
            Ptr::null(),
            Ptr::null(),
            {
                let p = rt::operator_new(size_of::<ProfilerCodeObserver>()).cast::<ProfilerCodeObserver>();
                p.construct(isolate, storage);
                p
            }
        )
    );
    check_gt_2!(
        cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
        0,
        c"profiler.GetAllProfilersMemorySize(isolate) > 0"
    );
    check_gt_2!(profiler.get_estimated_memory_usage(), 0, c"profiler.GetEstimatedMemoryUsage() > 0");
    {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        profiler.start_profiling_str(a, t, unique_ptr::from_ptrrtcvoid(Ptr::null()));
    }
    check_eq_3!(
        cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
        0,
        c"profiler.GetAllProfilersMemorySize(isolate) == 0"
    );
    check_eq_3!(profiler.get_estimated_memory_usage(), 0, c"profiler.GetEstimatedMemoryUsage() == 0");
    profiler.stop_profiling(Ptr::new(rt::EMPTY.as_ptr()));
    check_gt_2!(
        cpu_profiler::CpuProfiler::get_all_profilers_memory_size(isolate),
        0,
        c"profiler.GetAllProfilersMemorySize(isolate) > 0"
    );
    check_gt_2!(profiler.get_estimated_memory_usage(), 0, c"profiler.GetEstimatedMemoryUsage() > 0");
}

pub static REGISTER_TEST_SKIP_ESTIMATED_SIZE_WHEN_ACTIVE_PROFILING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_skip_estimated_size_when_active_profiling() {
    REGISTER_TEST_SKIP_ESTIMATED_SIZE_WHEN_ACTIVE_PROFILING.p().construct(
        Some(test_skip_estimated_size_when_active_profiling),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"SkipEstimatedSizeWhenActiveProfiling".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SKIP_ESTIMATED_SIZE_WHEN_ACTIVE_PROFILING.p());
}

pub unsafe fn test_cpu_profile_json_serialization() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    let cpu_profiler =
        CpuProfiler::make(env.isolate(), CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
    let name = v8_str(c"1".p());
    cpu_profiler.start_profiling(name, false);
    let profile = cpu_profiler.stop_profiling(name);
    check_2!(profile, c"profile");
    rt::scoped!(TestJSONStream, stream = TestJSONStream::new());
    profile.serialize(stream.p().cast(), CpuProfileSerializationFormat::JSON);
    profile.delete();
    cpu_profiler.dispose();
    check_gt!(stream.size(), 0, c"stream.size() > 0");
    check_eq!(1, stream.eos_signaled(), c"1 == stream.eos_signaled()");
    rt::object!(mut json = UniqueArray::<i8>::new_for_overwrite(stream.size() as usize));
    stream.write_to(Vector::from_span(json.as_span()));
    // Verify that snapshot string is valid JSON.
    let json_res = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()).cast::<OneByteResource>(),
        OneByteResource::new(Vector::from_span(json.as_span())),
    );
    let json_string =
        Ptr::to(&mut v8_primitive::String::new_external_one_byte(env.isolate(), json_res.cast())).to_local_checked();
    let context = Context::make(
        env.isolate(),
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    let profile_parse_result =
        Ptr::to(&mut JSON::parse(context, json_string, OptionalScriptOrigin::from_nullopt_t(NULLOPT)))
            .to_local_checked();
    check!(!profile_parse_result.base.is_empty(), c"!profile_parse_result.IsEmpty()");
    check!(profile_parse_result.is_object(), c"profile_parse_result->IsObject()");
    let profile_obj = profile_parse_result.as_();
    check!(
        Ptr::to(&mut profile_obj.get(env.local(), Local::from_local(v8_str(c"nodes".p()))))
            .to_local_checked()
            .is_array(),
        c"profile_obj->Get(env.local(), v8_str(\"nodes\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Ptr::to(&mut profile_obj.get(env.local(), Local::from_local(v8_str(c"startTime".p()))))
            .to_local_checked()
            .is_number(),
        c"profile_obj->Get(env.local(), v8_str(\"startTime\")) .ToLocalChecked() ->IsNumber()"
    );
    check!(
        Ptr::to(&mut profile_obj.get(env.local(), Local::from_local(v8_str(c"endTime".p()))))
            .to_local_checked()
            .is_number(),
        c"profile_obj->Get(env.local(), v8_str(\"endTime\")) .ToLocalChecked() ->IsNumber()"
    );
    check!(
        Ptr::to(&mut profile_obj.get(env.local(), Local::from_local(v8_str(c"samples".p()))))
            .to_local_checked()
            .is_array(),
        c"profile_obj->Get(env.local(), v8_str(\"samples\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Ptr::to(&mut profile_obj.get(env.local(), Local::from_local(v8_str(c"timeDeltas".p()))))
            .to_local_checked()
            .is_array(),
        c"profile_obj->Get(env.local(), v8_str(\"timeDeltas\")) .ToLocalChecked() ->IsArray()"
    );
    check!(
        Ptr::to(&mut profile_obj.get(env.local(), Local::from_local(v8_str(c"startTime".p()))))
            .to_local_checked()
            .as_number()
            .value()
            > 0.0,
        c"profile_obj->Get(env.local(), v8_str(\"startTime\")) .ToLocalChecked() .As<v8::Number>() ->Value() > 0"
    );
    check!(
        Ptr::to(&mut profile_obj.get(env.local(), Local::from_local(v8_str(c"endTime".p()))))
            .to_local_checked()
            .as_number()
            .value()
            > 0.0,
        c"profile_obj->Get(env.local(), v8_str(\"endTime\")) .ToLocalChecked() .As<v8::Number>() ->Value() > 0"
    );
}

pub static REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profile_json_serialization() {
    REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION.p().construct(
        Some(test_cpu_profile_json_serialization),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CpuProfileJSONSerialization".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION.p());
}

pub unsafe fn test_cpu_profile_json_serialization_with_escaped_strings() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(env.isolate()));
    // Script URL contains JSON-special characters: double-quote and backslash.
    let origin_url = c"test/\"quoted\"/\\path.js".p();
    let script = compile_with_origin_str_str(c"%NeverOptimizeFunction(foo);\nfunction foo() {\n  var n = 0;\n  for (var i = 0; i < 1e5; i++) n += i;\n  return n;\n}\n".p(), origin_url, false);
    check!(!script.base.is_empty(), c"!script.IsEmpty()");
    Ptr::to(&mut script.run(env.local())).to_local_checked();
    let foo = get_function(env.local(), c"foo".p());
    rt::scoped!(ProfilerHelper, helper = ProfilerHelper::new(env.local(), CpuProfilingLoggingMode::LazyLogging));
    let profile = helper.run(
        foo,
        Ptr::null(),
        0,
        1000,
        0,
        CpuProfilingMode::LeafNodeLineNumbers,
        CpuProfilingOptions::NO_SAMPLE_LIMIT,
        Local::new(),
        None,
    );
    // Walk the profile tree to confirm a node with the special URL exists.
    let mut found_special_url = false;
    rt::scoped!(
        vector<Ptr<CpuProfileNode>, allocator<Ptr<CpuProfileNode>>>,
        stack = vector::<Ptr<CpuProfileNode>, allocator<Ptr<CpuProfileNode>>>::new()
    );
    stack.push_back_move(profile.get_top_down_root());
    while !stack.empty() {
        let node = *stack.back_mut();
        stack.pop_back();
        if strcmp(node.get_script_resource_name_str().raw(), origin_url.raw()) == 0 {
            found_special_url = true;
            break;
        }
        let mut i: i32 = 0;
        while i < node.get_children_count() {
            stack.push_back_move(node.get_child(i));
            i += 1;
        }
    }
    check!(found_special_url, c"found_special_url");
    // If the escaping is broken, json parse will fail
    rt::scoped!(TestJSONStream, stream = TestJSONStream::new());
    profile.serialize(stream.p().cast(), CpuProfileSerializationFormat::JSON);
    profile.delete();
    check_gt!(stream.size(), 0, c"stream.size() > 0");
    check_eq!(1, stream.eos_signaled(), c"1 == stream.eos_signaled()");
    rt::object!(mut json = UniqueArray::<i8>::new_for_overwrite(stream.size() as usize));
    stream.write_to(Vector::from_span(json.as_span()));
    let json_res = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()).cast::<OneByteResource>(),
        OneByteResource::new(Vector::from_span(json.as_span())),
    );
    let json_string =
        Ptr::to(&mut v8_primitive::String::new_external_one_byte(env.isolate(), json_res.cast())).to_local_checked();
    let context = Context::make(
        env.isolate(),
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    Ptr::to(&mut JSON::parse(context, json_string, OptionalScriptOrigin::from_nullopt_t(NULLOPT))).to_local_checked();
}

pub static REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION_WITH_ESCAPED_STRINGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_cpu_profile_json_serialization_with_escaped_strings() {
    REGISTER_TEST_CPU_PROFILE_JSON_SERIALIZATION_WITH_ESCAPED_STRINGS.p().construct(
        Some(test_cpu_profile_json_serialization_with_escaped_strings),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"CpuProfileJSONSerializationWithEscapedStrings".p(),
        true,
        true,
        Ptr::null(),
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
    let fp = stack[512].p().raw() as usize;
    let sp = fp.wrapping_sub(128);
    let pc = isolate.builtins().code(builtin::JSEntry).instruction_start();
    // Set up the EntryFrame layout.
    // We need frame type to be ENTRY.
    *memory::<usize>(fp.wrapping_add(TypedFrameConstants::FRAME_TYPE_OFFSET as usize)).m() =
        StackFrame::type_to_marker(StackFrame::ENTRY) as usize;
    // Set up NEXT_FAST_CALL_FRAME_FP_OFFSET
    *memory::<usize>(fp.wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_FP_OFFSET as usize)).m() =
        fp.wrapping_add(1); // Unaligned but valid stack address!
    // Set up NEXT_EXIT_FRAME_FP_OFFSET to a valid value just in case
    *memory::<usize>(fp.wrapping_add(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET as usize)).m() =
        fp.wrapping_add(128); // valid-ish
    // Iterate over it.
    rt::local!(it = StackFrameIteratorForProfilerForTesting::construct(isolate, pc, fp, sp, NULL_ADDRESS, sp));
    // Advance should safely terminate because has_valid_exit_if_entry_frame will
    // return false when it sees the unaligned fast C call FP, instead of doing an
    // unaligned read.
    while !it.done() {
        it.advance();
    }
}

pub static REGISTER_TEST_UNALIGNED_FAST_C_CALL_FP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_unaligned_fast_c_call_fp() {
    REGISTER_TEST_UNALIGNED_FAST_C_CALL_FP.p().construct(
        Some(test_unaligned_fast_c_call_fp),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"UnalignedFastCCallFP".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UNALIGNED_FAST_C_CALL_FP.p());
}

pub unsafe fn test_unaligned_frame_pointer() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let stack_size: usize = 1024;
    rt::local!(stack, rt::Align8<array<u8, 1024>>);
    stack.m().0 = array::<u8, 1024> { __elems: [0; 1024] };
    let stack_base = (*stack).0.data_mut().raw() as usize;
    let sp = stack_base.wrapping_add(128);
    let fp = stack_base.wrapping_add(512);
    let caller_fp = stack_base.wrapping_add(768);
    let js_entry_sp = stack_base.wrapping_add(stack_size);
    let pc = isolate.builtins().code(builtin::JSEntry).instruction_start();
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
        check!(it.done(), c"it.done()");
    }
    // Case 2: Aligned top frame whose saved caller FP slot is unaligned.
    {
        *memory::<usize>(fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize)).m() =
            StackFrame::type_to_marker(StackFrame::INTERNAL) as usize;
        *memory::<usize>(fp + CommonFrameConstants::CALLER_FP_OFFSET as usize).m() = caller_fp.wrapping_add(1);
        *memory::<usize>(fp.wrapping_add(CommonFrameConstants::CALLER_PC_OFFSET as usize)).m() = pc;
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(isolate, pc, fp, sp, NULL_ADDRESS, js_entry_sp)
        );
        check!(it.done(), c"it.done()");
    }
    // Case 3: EntryFrame whose saved ExitFrame FP points to an unaligned SP.
    {
        let exit_fp = caller_fp;
        let unaligned_exit_sp = exit_fp.wrapping_sub(64).wrapping_add(1);
        *memory::<usize>(fp.wrapping_add(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET as usize)).m() =
            StackFrame::type_to_marker(StackFrame::ENTRY) as usize;
        *memory::<usize>(fp.wrapping_add(EntryFrameConstants::NEXT_FAST_CALL_FRAME_FP_OFFSET as usize)).m() =
            NULL_ADDRESS;
        *memory::<usize>(fp.wrapping_add(EntryFrameConstants::NEXT_EXIT_FRAME_FP_OFFSET as usize)).m() = exit_fp;
        *memory::<usize>(exit_fp.wrapping_add(TypedFrameConstants::FRAME_TYPE_OFFSET as usize)).m() =
            StackFrame::type_to_marker(StackFrame::EXIT) as usize;
        *memory::<usize>(exit_fp.wrapping_add(ExitFrameConstants::SP_OFFSET as usize)).m() = unaligned_exit_sp;
        write_unaligned_value(unaligned_exit_sp.wrapping_sub(PC_ON_STACK_SIZE as usize), pc);
        rt::local!(
            it = StackFrameIteratorForProfilerForTesting::construct(isolate, pc, fp, sp, NULL_ADDRESS, js_entry_sp)
        );
        check!(it.done(), c"it.done()");
    }
    // Case 4: Unaligned IsolateData::fast_c_call_caller_fp.
    {
        let unaligned_fp = fp.wrapping_add(1);
        *memory::<usize>(isolate.isolate_data_mut().fast_c_call_caller_pc_address()).m() = pc;
        *memory::<usize>(isolate.isolate_data_mut().fast_c_call_caller_fp_address()).m() = unaligned_fp;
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
        *memory::<usize>(isolate.isolate_data_mut().fast_c_call_caller_fp_address()).m() = NULL_ADDRESS;
        *memory::<usize>(isolate.isolate_data_mut().fast_c_call_caller_pc_address()).m() = NULL_ADDRESS;
        check!(it.done(), c"it.done()");
    }
    // Case 5: Frameless bytecode handler PC with unaligned SP (and no LR).
    let unaligned_sp = sp.wrapping_add(1);
    let embedded_data = EmbeddedData::from_blob_with_isolate(isolate);
    let bytecode_handler_pc = embedded_data.instruction_start_of_bytecode_handlers();
    let interp_entry_pc = embedded_data.instruction_start_of(builtin::InterpreterEnterAtBytecode);
    write_unaligned_value(unaligned_sp, interp_entry_pc);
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
    check!(it.done(), c"it.done()");
}

pub static REGISTER_TEST_UNALIGNED_FRAME_POINTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_unaligned_frame_pointer() {
    REGISTER_TEST_UNALIGNED_FRAME_POINTER.p().construct(
        Some(test_unaligned_frame_pointer),
        c"../../test/cctest/test-cpu-profiler.cc".p(),
        c"UnalignedFramePointer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UNALIGNED_FRAME_POINTER.p());
}
