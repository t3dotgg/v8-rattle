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
use crate::include::libplatform::v8_tracing::{TraceBuffer, TraceConfig, TraceObject, TraceWriter, TracingController};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_embedder_state_scope::{EmbedderStateScope, EmbedderStateTag, embedder_state_tag};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{CFunction, FastApiCallbackOptions, c_function_info_int64_representation};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_isolate::{Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_locker::{Locker, Unlocker};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_platform::{ConvertableToTraceFormat_vtable, Platform, Platform_vtable};
use crate::include::v8_primitive::{Boolean, Integer, Number, String_, String__ExternalOneByteStringResource};
use crate::include::v8_profiler::{
    CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNode_LineTick, CpuProfiler, CpuProfilingLoggingMode,
    CpuProfilingMode, CpuProfilingOptions, CpuProfilingStatus, OutputStream, cpu_profile_source, cpu_profiling_status,
    kCallerLineNumbers, kDebugNaming, kEagerLogging, kLazyLogging, kLeafNodeLineNumbers, kStandardNaming,
};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_unwinder::{EXTERNAL, GC, IDLE, LOGGING};
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __atomic_base_i32_0, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_CpuProfiler, unique_ptr_DiscardedSamplesDelegate, unique_ptr_ProfilerEventsProcessor,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ScriptOrigin_1};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_CpuProfileDeoptFrame, vector_CpuProfileDeoptInfo, vector_ProfileNode_ptr, vector_const_CpuProfileNode_ptr,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8, string,
    strstr_i8_ptr_i8_ptr_28cc0,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_isize;
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize, CmpEQImpl_usize_usize, CmpEQImpl_void_ptr_void_ptr, CmpGTImpl_i32_i32,
    CmpGTImpl_usize_usize, CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, CmpLTImpl_i32_i32, CmpNEImpl_usize_usize,
    V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_5d25d,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_c3c0b, base_CmpEQImpl_T_T_424_d4273,
    base_CmpNEImpl_T_T_425_5d83d, base_CmpNEImpl_T_T_425_f95b9,
};
use crate::src::base::memory::{Memory, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strings::SNPrintF;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_02473;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::base::logging::CmpGEImpl_u32_u32;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::SourcePositionTableIterator;
use crate::src::common::globals::{allocation_type, kPCOnStackSize};
use crate::src::copies::base::logging::{
    CmpEQImpl_usize_i32, CmpGEImpl_i32_i32, CmpGTImpl_usize_i32, CmpLEImpl_u32_usize, CmpLTImpl_isize_isize,
    CmpLTImpl_u32_usize, CmpNEImpl_i32_i32,
};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, DeoptimizeReasonToString, deoptimize_reason};
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::frame_constants::{CommonFrameConstants, ExitFrameConstants, TypedFrameConstants};
use crate::src::execution::frames::{StackFrame, StackFrameIteratorBase, StackFrameIteratorForProfilerForTesting};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::protectors::Protectors;
use crate::src::execution::x64::frame_constants_x64::EntryFrameConstants;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::init::v8::V8;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::{LogEventListener, Logger, log_event_listener_code_tag};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::{IsBytecodeArray_Tagged_HeapObject, IsJSFunction};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;
use crate::src::profiler::cpu_profiler::{ProfilerCodeObserver, ProfilerEventsProcessor, SamplingEventsProcessor};
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryStorage, CodeEntry_kIdleEntryName, CodeEntry_kProgramEntryName,
    CodeEntry_kUnresolvedFunctionName, CpuProfile, CpuProfilesCollection, InstructionStreamMap, LineAndColumn,
    ProfileNode, ProfileTree, SourcePositionTable,
};
use crate::src::profiler::profiler_listener::{CodeEventObserver, ProfilerListener};
use crate::src::profiler::symbolizer::Symbolizer;
use crate::src::profiler::tick_sample::TickSample;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::PrintF;
use crate::test_::cctest::cctest::{
    CcTest, CcTestExtensionId, CcTest_isolate_, CompileRun, CompileRunChecked, CompileWithOrigin, GetInternalField,
    IsValidUnwrapObject, LocalContext, PROFILER_EXTENSION_ID, api_checker_result, kV8WrapperObjectIndex, v8_compile,
    v8_str,
};
use crate::test_::cctest::copies::src::base::logging::{
    CmpEQImpl_71bf, CmpEQImpl_TimeDelta_ref_TimeDelta_ref, CmpLEImpl_i32_f64,
};
use crate::test_::cctest::copies::src::objects::casting::CheckedCast_TrustedByteArray_ed92;
use crate::test_::cctest::heap::heap_utils::{
    AbandonCurrentlyFreeMemory, ForceEvacuationCandidate, InvokeMajorGC, ManualEvacuationCandidatesSelectionScope,
    ManualGCScope,
};
use crate::test_::cctest::jsonstream_helper::{OneByteResource, TestJSONStream};
use crate::test_::cctest::profiler_extension::{ProfilerExtension, ProfilerExtension_last_profile};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::CmpGEImpl_f64_f64;
use crate::third_party::libc__::src::src::string::to_string_i32;

pub const kFastApiReceiverTag: u16 = 1;

// Helper methods

pub unsafe fn CollectSample(info: *const FunctionCallbackInfo<Value>) {
    CpuProfiler::CollectSample(
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
        __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
    );
}

pub unsafe fn InstallCollectSampleFunction(env: Local<Context>) {
    let func_template = FunctionTemplate::New(
        CcTest::isolate(),
        Some(CollectSample),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        env,
    ));
    Function::SetName(Local::<Function>::op_arrow(&raw const func), v8_str(c"CollectSample".as_ptr()));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env))),
        env,
        Local::<Value>::new_T_373::<String_>(v8_str(c"CollectSample".as_ptr())),
        Local::<Value>::new_T_373::<Function>(func),
    ));
}

pub unsafe fn GetFunction(env: Local<Context>, name: *const i8) -> Local<Function> {
    Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
        &mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env))),
            env,
            Local::<Value>::new_T_373::<String_>(v8_str(name)),
        ),
    ))
}

pub unsafe fn offset(src: *const i8, substring: *const i8) -> usize {
    let it = strstr_i8_ptr_i8_ptr_28cc0(src, substring);
    rt::check!(!it.is_null(), V8_Fatal, c"it");
    rt::ptr_diff(it, src) as usize
}

pub unsafe fn dist_usize_usize(a: usize, b: usize) -> i32 { (a as i32).wrapping_sub(b as i32).wrapping_abs() }

pub unsafe fn reason(reason: DeoptimizeReason) -> *const i8 { DeoptimizeReasonToString(reason) }

pub unsafe fn TestStartStop() {
    let isolate = CcTest::i_isolate();
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    rt::local!(profiles, CpuProfilesCollection);
    CpuProfilesCollection::ctor(profiles, isolate);
    let _profiles = rt::guard(profiles);
    rt::local!(code_observer, ProfilerCodeObserver);
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let _code_observer = rt::guard(code_observer);
    rt::local!(symbolizer, Symbolizer);
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_1 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_1,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let mut processor = unique_ptr_ProfilerEventsProcessor::new_165(p_1 as *mut ProfilerEventsProcessor);
    let _processor = rt::guard(&raw mut processor);
    rt::check!(Thread::Start(processor.op_arrow() as *mut Thread), V8_Fatal, c"processor->Start()");
    ProfilerEventsProcessor::StopSynchronously(processor.op_arrow());
}

pub static register_test_StartStop: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StartStop() {
    CcTest::ctor(
        register_test_StartStop.p(),
        Some(TestStartStop),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"StartStop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StartStop.p());
}

pub unsafe fn EnqueueTickSampleEvent(proc: *mut ProfilerEventsProcessor, frame1: usize, frame2: usize, frame3: usize) {
    rt::local!(sample, TickSample);
    TickSample::ctor(sample);
    (*sample).pc = frame1 as *mut rt::c_void;
    (*sample).tos = frame1 as *mut rt::c_void;
    (*sample).frames_count = 0;
    if frame2 != kNullAddress {
        (*sample).stack[0] = frame2 as *mut rt::c_void;
        (*sample).frames_count = 1;
    }
    if frame3 != kNullAddress {
        (*sample).stack[1] = frame3 as *mut rt::c_void;
        (*sample).frames_count = 2;
    }
    (*sample).timestamp = TimeTicks::Now();
    ProfilerEventsProcessor::AddSample(proc, *sample);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSetup {
    pub old_flag_prof_browser_mode_: bool,
}

impl rt::Destroy for TestSetup {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSetup) { TestSetup::dtor(this) }
}

impl TestSetup {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { old_flag_prof_browser_mode_: (*v8_flags.p()).prof_browser_mode.to_bool() };
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).prof_browser_mode, false);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).prof_browser_mode, (*this).old_flag_prof_browser_mode_);
    }
}

pub unsafe fn CreateCode(
    isolate: *mut Isolate,
    env: *mut LocalContext,
) -> internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject> {
    rt::local!(script, __Cr_array_b7f31<i8, 256>);
    rt::local!(name, __Cr_array_b7f31<i8, 32>);
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<32>(name),
        c"function_%d".as_ptr(),
        rt::va!({
            *CreateCode_counter.p() = (*CreateCode_counter.p()).wrapping_add(1);
            *CreateCode_counter.p()
        }),
    );
    let name_start = __Cr_array_b7f31::<i8, 32>::data(name) as *const i8;
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<256>(script), c"function %s() {\nvar counter = 0;\nfor (var i = 0; i < %d; ++i) counter += i;\nreturn '%s_' + counter;\n}\n%s();\n".as_ptr(), rt::va!(name_start, *CreateCode_counter.p(), name_start, name_start));
    CompileRun(__Cr_array_b7f31::<i8, 256>::data(script));
    let fun = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&GetFunction(LocalContext::local(env), name_start)),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    JSFunction::abstract_code_Isolate(fun.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate)
}

pub static CreateCode_counter: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn TestCodeEvents() {
    CcTest::InitializeVM();
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let factory = Isolate::factory(isolate);
    let _test_setup = rt::scoped(TestSetup::new());
    let _scope = rt::scoped(HandleScope::new(isolate));
    let aaa_code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    let comment_code =
        DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    let comment2_code =
        DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    let moved_code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    rt::local!(code_observer, ProfilerCodeObserver);
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let _code_observer = rt::guard(code_observer);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_3 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_3,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p_3 as *mut ProfilerEventsProcessor;
    rt::check!(Thread::Start(processor as *mut Thread), V8_Fatal, c"processor->Start()");
    rt::local!(profiler_listener, ProfilerListener);
    ProfilerListener::ctor(
        profiler_listener,
        isolate,
        if processor.is_null() {
            std::ptr::null_mut::<CodeEventObserver>()
        } else {
            &raw mut (*processor).base_CodeEventObserver
        },
        ProfilerCodeObserver::code_entries(code_observer),
        ProfilerCodeObserver::weak_code_registry(code_observer),
        kDebugNaming,
    );
    let _profiler_listener = rt::guard(profiler_listener);
    rt::check!(
        Logger::AddListener(Isolate::logger(isolate), profiler_listener as *mut LogEventListener),
        V8_Fatal,
        c"isolate->logger()->AddListener(&profiler_listener)"
    );
    // Enqueue code creation events.
    let aaa_str: *const i8 = c"aaa".as_ptr();
    let aaa_name = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            aaa_str,
            allocation_type::kYoung,
        ),
    );
    ProfilerListener::CodeCreateEvent_DirectHandle_Name(
        profiler_listener,
        log_event_listener_code_tag::kFunction,
        aaa_code,
        DirectHandle::<Name>::new_T_669::<crate::src::objects::string::String_>(aaa_name),
    );
    ProfilerListener::CodeCreateEvent(
        profiler_listener,
        log_event_listener_code_tag::kBuiltin,
        comment_code,
        c"comment".as_ptr(),
    );
    ProfilerListener::CodeCreateEvent(
        profiler_listener,
        log_event_listener_code_tag::kBuiltin,
        comment2_code,
        c"comment2".as_ptr(),
    );
    if IsBytecodeArray_Tagged_HeapObject(comment2_code.internal_op_deref_const_6bcd5().base) {
        ProfilerListener::BytecodeMoveEvent(
            profiler_listener,
            AbstractCode::GetBytecodeArray(comment2_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            AbstractCode::GetBytecodeArray(moved_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
    } else {
        ProfilerListener::CodeMoveEvent(
            profiler_listener,
            Code::instruction_stream(
                AbstractCode::GetCode(comment2_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            Code::instruction_stream(
                AbstractCode::GetCode(moved_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
        );
    }
    // Enqueue a tick event to enable code events processing.
    EnqueueTickSampleEvent(
        processor,
        AbstractCode::InstructionStart(aaa_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        kNullAddress,
        kNullAddress,
    );
    rt::check!(
        Logger::RemoveListener(Isolate::logger(isolate), profiler_listener as *mut LogEventListener),
        V8_Fatal,
        c"isolate->logger()->RemoveListener(&profiler_listener)"
    );
    ProfilerEventsProcessor::StopSynchronously(processor);
    // Check the state of the symbolizer.
    let aaa = InstructionStreamMap::FindEntry(
        Symbolizer::instruction_stream_map(symbolizer),
        AbstractCode::InstructionStart(aaa_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!aaa.is_null(), V8_Fatal, c"aaa");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(aaa_str, CodeEntry::name(aaa)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(aaa_str, aaa->name())");
    let comment = InstructionStreamMap::FindEntry(
        Symbolizer::instruction_stream_map(symbolizer),
        AbstractCode::InstructionStart(comment_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!comment.is_null(), V8_Fatal, c"comment");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"comment".as_ptr(), CodeEntry::name(comment)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"comment\", comment->name())");
    rt::check!(
        InstructionStreamMap::FindEntry(
            Symbolizer::instruction_stream_map(symbolizer),
            AbstractCode::InstructionStart(comment2_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!symbolizer->instruction_stream_map()->FindEntry( comment2_code->InstructionStart())"
    );
    let comment2 = InstructionStreamMap::FindEntry(
        Symbolizer::instruction_stream_map(symbolizer),
        AbstractCode::InstructionStart(moved_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!comment2.is_null(), V8_Fatal, c"comment2");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"comment2".as_ptr(), CodeEntry::name(comment2)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"comment2\", comment2->name())");
}

pub static register_test_CodeEvents: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeEvents() {
    CcTest::ctor(
        register_test_CodeEvents.p(),
        Some(TestCodeEvents),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CodeEvents".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CodeEvents.p());
}

pub unsafe fn TestTickEvents() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let frame1_code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    let frame2_code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    let frame3_code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_4 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_4,
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p_4 as *mut ProfilerEventsProcessor;
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor_CpuProfilesCollection_ptr(
        profiler,
        isolate,
        kDebugNaming,
        kLazyLogging,
        profiles,
        symbolizer,
        processor,
        code_observer,
    );
    let _profiler = rt::guard(profiler);
    let id: u32 = {
        rt::temp!(t_5, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            t_5.p(),
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kUnspecified,
        );
        CpuProfilesCollection::StartProfiling(
            profiles,
            std::ptr::null::<i8>(),
            t_5.live(),
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    rt::check!(Thread::Start(processor as *mut Thread), V8_Fatal, c"processor->Start()");
    rt::local!(profiler_listener, ProfilerListener);
    ProfilerListener::ctor(
        profiler_listener,
        isolate,
        if processor.is_null() {
            std::ptr::null_mut::<CodeEventObserver>()
        } else {
            &raw mut (*processor).base_CodeEventObserver
        },
        ProfilerCodeObserver::code_entries(code_observer),
        ProfilerCodeObserver::weak_code_registry(code_observer),
        kDebugNaming,
    );
    let _profiler_listener = rt::guard(profiler_listener);
    rt::check!(
        Logger::AddListener(Isolate::logger(isolate), profiler_listener as *mut LogEventListener),
        V8_Fatal,
        c"isolate->logger()->AddListener(&profiler_listener)"
    );
    ProfilerListener::CodeCreateEvent(
        profiler_listener,
        log_event_listener_code_tag::kBuiltin,
        frame1_code,
        c"bbb".as_ptr(),
    );
    ProfilerListener::CodeCreateEvent(
        profiler_listener,
        log_event_listener_code_tag::kStub,
        frame2_code,
        c"ccc".as_ptr(),
    );
    ProfilerListener::CodeCreateEvent(
        profiler_listener,
        log_event_listener_code_tag::kBuiltin,
        frame3_code,
        c"ddd".as_ptr(),
    );
    EnqueueTickSampleEvent(
        processor,
        AbstractCode::InstructionStart(frame1_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        kNullAddress,
        kNullAddress,
    );
    EnqueueTickSampleEvent(
        processor,
        AbstractCode::InstructionStart(frame2_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).wrapping_add(
            (AbstractCode::InstructionSize(frame2_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) / 2)
                as usize,
        ),
        AbstractCode::InstructionStart(frame1_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).wrapping_add(
            (AbstractCode::InstructionSize(frame1_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) / 2)
                as usize,
        ),
        kNullAddress,
    );
    EnqueueTickSampleEvent(
        processor,
        AbstractCode::InstructionEnd(frame3_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).wrapping_sub(1),
        AbstractCode::InstructionEnd(frame2_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).wrapping_sub(1),
        AbstractCode::InstructionEnd(frame1_code.op_arrow().internal_op_arrow_const_e867b().op_arrow()).wrapping_sub(1),
    );
    rt::check!(
        Logger::RemoveListener(Isolate::logger(isolate), profiler_listener as *mut LogEventListener),
        V8_Fatal,
        c"isolate->logger()->RemoveListener(&profiler_listener)"
    );
    ProfilerEventsProcessor::StopSynchronously(processor);
    let profile = CpuProfilesCollection::StopProfiling(profiles, id);
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    // Check call trees.
    let top_down_root_children = ProfileNode::children(ProfileTree::root(CpuProfile::top_down(profile)));
    let _cmp = CmpEQImpl_i32_usize(1, vector_ProfileNode_ptr::size(top_down_root_children));
    rt::check!(_cmp, V8_Fatal, c"1 == top_down_root_children->size()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(
            c"bbb".as_ptr(),
            CodeEntry::name(ProfileNode::entry(*vector_ProfileNode_ptr::back_const(top_down_root_children))),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"bbb\", top_down_root_children->back()->entry()->name())");
    let top_down_bbb_children = ProfileNode::children(*vector_ProfileNode_ptr::back_const(top_down_root_children));
    let _cmp = CmpEQImpl_i32_usize(1, vector_ProfileNode_ptr::size(top_down_bbb_children));
    rt::check!(_cmp, V8_Fatal, c"1 == top_down_bbb_children->size()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(
            c"ccc".as_ptr(),
            CodeEntry::name(ProfileNode::entry(*vector_ProfileNode_ptr::back_const(top_down_bbb_children))),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"ccc\", top_down_bbb_children->back()->entry()->name())");
    let top_down_stub_children = ProfileNode::children(*vector_ProfileNode_ptr::back_const(top_down_bbb_children));
    let _cmp = CmpEQImpl_i32_usize(1, vector_ProfileNode_ptr::size(top_down_stub_children));
    rt::check!(_cmp, V8_Fatal, c"1 == top_down_stub_children->size()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(
            c"ddd".as_ptr(),
            CodeEntry::name(ProfileNode::entry(*vector_ProfileNode_ptr::back_const(top_down_stub_children))),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"ddd\", top_down_stub_children->back()->entry()->name())");
    let top_down_ddd_children = ProfileNode::children(*vector_ProfileNode_ptr::back_const(top_down_stub_children));
    rt::check!(vector_ProfileNode_ptr::empty(top_down_ddd_children), V8_Fatal, c"top_down_ddd_children->empty()");
}

pub static register_test_TickEvents: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TickEvents() {
    CcTest::ctor(
        register_test_TickEvents.p(),
        Some(TestTickEvents),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"TickEvents".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TickEvents.p());
}

pub unsafe fn TestCodeMapClearedBetweenProfilesWithLazyLogging() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This gets logged when the profiler starts up and scans the heap.
    DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(profiler, isolate, kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    {
        rt::temp!(t_1, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let profile = crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler, rt::EMPTY.as_ptr());
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    // Check that the code map is empty.
    let instruction_stream_map = crate::src::profiler::cpu_profiler::CpuProfiler::code_map_for_test(profiler);
    let _cmp = CmpEQImpl_usize_i32(InstructionStreamMap::size(instruction_stream_map), 0);
    rt::check!(_cmp, V8_Fatal, c"instruction_stream_map->size() == 0");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteProfile(profiler, profile);
    // Create code between profiles. This should not be logged yet.
    let code2 = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    rt::check!(
        InstructionStreamMap::FindEntry(
            instruction_stream_map,
            AbstractCode::InstructionStart(code2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"!instruction_stream_map->FindEntry(code2->InstructionStart())"
    );
}

pub static register_test_CodeMapClearedBetweenProfilesWithLazyLogging: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeMapClearedBetweenProfilesWithLazyLogging() {
    CcTest::ctor(
        register_test_CodeMapClearedBetweenProfilesWithLazyLogging.p(),
        Some(TestCodeMapClearedBetweenProfilesWithLazyLogging),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CodeMapClearedBetweenProfilesWithLazyLogging".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CodeMapClearedBetweenProfilesWithLazyLogging.p());
}

pub unsafe fn TestCodeMapNotClearedBetweenProfilesWithEagerLogging() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // This gets logged when the profiler starts up and scans the heap.
    let code1 = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(profiler, isolate, kDebugNaming, kEagerLogging);
    let _profiler = rt::guard(profiler);
    {
        rt::temp!(t_1, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let profile = crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler, rt::EMPTY.as_ptr());
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    // Check that our code is still in the code map.
    let instruction_stream_map = crate::src::profiler::cpu_profiler::CpuProfiler::code_map_for_test(profiler);
    let mut code1_entry = InstructionStreamMap::FindEntry(
        instruction_stream_map,
        AbstractCode::InstructionStart(code1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!code1_entry.is_null(), V8_Fatal, c"code1_entry");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"function_1".as_ptr(), CodeEntry::name(code1_entry)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"function_1\", code1_entry->name())");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteProfile(profiler, profile);
    // We should still have an entry in kEagerLogging mode.
    code1_entry = InstructionStreamMap::FindEntry(
        instruction_stream_map,
        AbstractCode::InstructionStart(code1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!code1_entry.is_null(), V8_Fatal, c"code1_entry");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"function_1".as_ptr(), CodeEntry::name(code1_entry)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"function_1\", code1_entry->name())");
    // Create code between profiles. This should be logged too.
    let code2 = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    rt::check!(
        !InstructionStreamMap::FindEntry(
            instruction_stream_map,
            AbstractCode::InstructionStart(code2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            std::ptr::null_mut::<usize>()
        )
        .is_null(),
        V8_Fatal,
        c"instruction_stream_map->FindEntry(code2->InstructionStart())"
    );
    {
        rt::temp!(t_2, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_2.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_2.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let profile2 = crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler, rt::EMPTY.as_ptr());
    rt::check!(!profile2.is_null(), V8_Fatal, c"profile2");
    // Check that we still have code map entries for both code objects.
    code1_entry = InstructionStreamMap::FindEntry(
        instruction_stream_map,
        AbstractCode::InstructionStart(code1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!code1_entry.is_null(), V8_Fatal, c"code1_entry");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"function_1".as_ptr(), CodeEntry::name(code1_entry)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"function_1\", code1_entry->name())");
    let mut code2_entry = InstructionStreamMap::FindEntry(
        instruction_stream_map,
        AbstractCode::InstructionStart(code2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!code2_entry.is_null(), V8_Fatal, c"code2_entry");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"function_2".as_ptr(), CodeEntry::name(code2_entry)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"function_2\", code2_entry->name())");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteProfile(profiler, profile2);
    // Check that we still have code map entries for both code objects, even after
    // the last profile is deleted.
    code1_entry = InstructionStreamMap::FindEntry(
        instruction_stream_map,
        AbstractCode::InstructionStart(code1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!code1_entry.is_null(), V8_Fatal, c"code1_entry");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"function_1".as_ptr(), CodeEntry::name(code1_entry)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"function_1\", code1_entry->name())");
    code2_entry = InstructionStreamMap::FindEntry(
        instruction_stream_map,
        AbstractCode::InstructionStart(code2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!code2_entry.is_null(), V8_Fatal, c"code2_entry");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"function_2".as_ptr(), CodeEntry::name(code2_entry)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"function_2\", code2_entry->name())");
}

pub static register_test_CodeMapNotClearedBetweenProfilesWithEagerLogging: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeMapNotClearedBetweenProfilesWithEagerLogging() {
    CcTest::ctor(
        register_test_CodeMapNotClearedBetweenProfilesWithEagerLogging.p(),
        Some(TestCodeMapNotClearedBetweenProfilesWithEagerLogging),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CodeMapNotClearedBetweenProfilesWithEagerLogging".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CodeMapNotClearedBetweenProfilesWithEagerLogging.p());
}

/// http://crbug/51594
/// This test must not crash.
pub unsafe fn TestCrashIfStoppingLastNonExistentProfile() {
    CcTest::InitializeVM();
    let _test_setup = rt::scoped(TestSetup::new());
    let p_1 = rt::operator_new(size_of::<crate::src::profiler::cpu_profiler::CpuProfiler>())
        as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(p_1, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut profiler = unique_ptr_CpuProfiler::new_165(p_1);
    let _profiler = rt::guard(&raw mut profiler);
    {
        rt::temp!(t_2, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_2.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_2.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler.op_arrow(), c"2".as_ptr());
    {
        rt::temp!(t_3, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_3.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_3.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler.op_arrow(), rt::EMPTY.as_ptr());
}

pub static register_test_CrashIfStoppingLastNonExistentProfile: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CrashIfStoppingLastNonExistentProfile() {
    CcTest::ctor(
        register_test_CrashIfStoppingLastNonExistentProfile.p(),
        Some(TestCrashIfStoppingLastNonExistentProfile),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CrashIfStoppingLastNonExistentProfile".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CrashIfStoppingLastNonExistentProfile.p());
}

/// http://code.google.com/p/v8/issues/detail?id=1398
/// Long stacks (exceeding max frames limit) must not be erased.
pub unsafe fn TestIssue1398() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(CreateCode(isolate, env), isolate);
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_4 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_4,
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p_4 as *mut ProfilerEventsProcessor;
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor_CpuProfilesCollection_ptr(
        profiler,
        isolate,
        kDebugNaming,
        kLazyLogging,
        profiles,
        symbolizer,
        processor,
        code_observer,
    );
    let _profiler = rt::guard(profiler);
    let id: u32 = {
        rt::temp!(t_5, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            profiles,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_5.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_5.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    rt::check!(Thread::Start(processor as *mut Thread), V8_Fatal, c"processor->Start()");
    rt::local!(profiler_listener, ProfilerListener);
    ProfilerListener::ctor(
        profiler_listener,
        isolate,
        if processor.is_null() {
            std::ptr::null_mut::<CodeEventObserver>()
        } else {
            &raw mut (*processor).base_CodeEventObserver
        },
        ProfilerCodeObserver::code_entries(code_observer),
        ProfilerCodeObserver::weak_code_registry(code_observer),
        kDebugNaming,
    );
    let _profiler_listener = rt::guard(profiler_listener);
    ProfilerListener::CodeCreateEvent(profiler_listener, log_event_listener_code_tag::kBuiltin, code, c"bbb".as_ptr());
    rt::local!(sample, TickSample);
    TickSample::ctor(sample);
    (*sample).pc =
        AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut rt::c_void;
    (*sample).tos = std::ptr::null_mut::<rt::c_void>();
    (*sample).frames_count = TickSample::kMaxFramesCount as u16;
    let mut i: u32 = 0;
    while i < (*sample).frames_count as u32 {
        *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(i as isize) =
            AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                as *mut rt::c_void;
        i = i.wrapping_add(1);
    }
    (*sample).timestamp = TimeTicks::Now();
    ProfilerEventsProcessor::AddSample(processor, *sample);
    ProfilerEventsProcessor::StopSynchronously(processor);
    let profile = CpuProfilesCollection::StopProfiling(profiles, id);
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    let mut actual_depth: u32 = 0;
    let mut node = ProfileTree::root(CpuProfile::top_down(profile)) as *const ProfileNode;
    while !vector_ProfileNode_ptr::empty(ProfileNode::children(node)) {
        node = *vector_ProfileNode_ptr::back_const(ProfileNode::children(node));
        actual_depth = actual_depth.wrapping_add(1);
    }
    // +1 for PC.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(1 + TickSample::kMaxFramesCount, actual_depth);
    rt::check!(_cmp, V8_Fatal, c"1 + TickSample::kMaxFramesCount == actual_depth");
}

pub static register_test_Issue1398: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Issue1398() {
    CcTest::ctor(
        register_test_Issue1398.p(),
        Some(TestIssue1398),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Issue1398".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Issue1398.p());
}

pub unsafe fn TestDeleteAllCpuProfiles() {
    CcTest::InitializeVM();
    let _test_setup = rt::scoped(TestSetup::new());
    let p_1 = rt::operator_new(size_of::<crate::src::profiler::cpu_profiler::CpuProfiler>())
        as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(p_1, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut profiler = unique_ptr_CpuProfiler::new_165(p_1);
    let _profiler = rt::guard(&raw mut profiler);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == profiler->GetProfilesCount()");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteAllProfiles(profiler.op_arrow());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == profiler->GetProfilesCount()");
    {
        rt::temp!(t_2, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_2.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_2.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler.op_arrow(), c"1".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == profiler->GetProfilesCount()");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteAllProfiles(profiler.op_arrow());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == profiler->GetProfilesCount()");
    {
        rt::temp!(t_3, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_3.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_3.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    {
        rt::temp!(t_4, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"2".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_4.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_4.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler.op_arrow(), c"2".as_ptr());
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler.op_arrow(), c"1".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == profiler->GetProfilesCount()");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteAllProfiles(profiler.op_arrow());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == profiler->GetProfilesCount()");
    // Test profiling cancellation by the 'delete' command.
    {
        rt::temp!(t_5, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_5.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_5.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    {
        rt::temp!(t_6, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"2".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_6.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_6.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == profiler->GetProfilesCount()");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteAllProfiles(profiler.op_arrow());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == profiler->GetProfilesCount()");
}

pub static register_test_DeleteAllCpuProfiles: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DeleteAllCpuProfiles() {
    CcTest::ctor(
        register_test_DeleteAllCpuProfiles.p(),
        Some(TestDeleteAllCpuProfiles),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeleteAllCpuProfiles".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DeleteAllCpuProfiles.p());
}

pub unsafe fn FindCpuProfile(
    v8profiler: *mut CpuProfiler,
    v8profile: *const crate::include::v8_profiler::CpuProfile,
) -> bool {
    let profiler = v8profiler as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    let profile = v8profile as *const CpuProfile;
    let length = crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(profiler);
    for i in 0..length {
        if profile == crate::src::profiler::cpu_profiler::CpuProfiler::GetProfile(profiler, i) as *const CpuProfile {
            return true;
        }
    }
    false
}

pub unsafe fn TestDeleteCpuProfile() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    let iprofiler = cpu_profiler as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    let name1 = v8_str(c"1".as_ptr());
    CpuProfiler::StartProfiling(cpu_profiler, name1, false);
    let p1 = CpuProfiler::StopProfiling(cpu_profiler, name1);
    rt::check!(!p1.is_null(), V8_Fatal, c"p1");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"1 == iprofiler->GetProfilesCount()");
    rt::check!(FindCpuProfile(cpu_profiler, p1), V8_Fatal, c"FindCpuProfile(cpu_profiler, p1)");
    crate::include::v8_profiler::CpuProfile::Delete(p1);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    let name2 = v8_str(c"2".as_ptr());
    CpuProfiler::StartProfiling(cpu_profiler, name2, false);
    let p2 = CpuProfiler::StopProfiling(cpu_profiler, name2);
    rt::check!(!p2.is_null(), V8_Fatal, c"p2");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"1 == iprofiler->GetProfilesCount()");
    rt::check!(FindCpuProfile(cpu_profiler, p2), V8_Fatal, c"FindCpuProfile(cpu_profiler, p2)");
    let name3 = v8_str(c"3".as_ptr());
    CpuProfiler::StartProfiling(cpu_profiler, name3, false);
    let p3 = CpuProfiler::StopProfiling(cpu_profiler, name3);
    rt::check!(!p3.is_null(), V8_Fatal, c"p3");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(2, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"2 == iprofiler->GetProfilesCount()");
    let _cmp = base_CmpNEImpl_T_T_425_5d83d::<crate::include::v8_profiler::CpuProfile>(p2, p3);
    rt::check!(_cmp, V8_Fatal, c"p2 != p3");
    rt::check!(FindCpuProfile(cpu_profiler, p3), V8_Fatal, c"FindCpuProfile(cpu_profiler, p3)");
    rt::check!(FindCpuProfile(cpu_profiler, p2), V8_Fatal, c"FindCpuProfile(cpu_profiler, p2)");
    crate::include::v8_profiler::CpuProfile::Delete(p2);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"1 == iprofiler->GetProfilesCount()");
    rt::check!(!FindCpuProfile(cpu_profiler, p2), V8_Fatal, c"!FindCpuProfile(cpu_profiler, p2)");
    rt::check!(FindCpuProfile(cpu_profiler, p3), V8_Fatal, c"FindCpuProfile(cpu_profiler, p3)");
    crate::include::v8_profiler::CpuProfile::Delete(p3);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    CpuProfiler::Dispose(cpu_profiler);
}

pub static register_test_DeleteCpuProfile: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DeleteCpuProfile() {
    CcTest::ctor(
        register_test_DeleteCpuProfile.p(),
        Some(TestDeleteCpuProfile),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeleteCpuProfile".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DeleteCpuProfile.p());
}

pub unsafe fn TestProfileStartEndTime() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    let profile_name = v8_str(c"test".as_ptr());
    CpuProfiler::StartProfiling(cpu_profiler, profile_name, false);
    let profile =
        CpuProfiler::StopProfiling(cpu_profiler, profile_name) as *const crate::include::v8_profiler::CpuProfile;
    rt::check!(
        crate::include::v8_profiler::CpuProfile::GetStartTime(profile)
            <= crate::include::v8_profiler::CpuProfile::GetEndTime(profile),
        V8_Fatal,
        c"profile->GetStartTime() <= profile->GetEndTime()"
    );
    CpuProfiler::Dispose(cpu_profiler);
}

pub static register_test_ProfileStartEndTime: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProfileStartEndTime() {
    CcTest::ctor(
        register_test_ProfileStartEndTime.p(),
        Some(TestProfileStartEndTime),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ProfileStartEndTime".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ProfileStartEndTime.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerHelper {
    pub context_: Local<Context>,
    pub profiler_: *mut CpuProfiler,
}

impl rt::Destroy for ProfilerHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfilerHelper) { ProfilerHelper::dtor(this) }
}

impl ProfilerHelper {
    #[inline]
    pub unsafe fn new(context: Local<Context>, logging_mode: CpuProfilingLoggingMode) -> Self {
        let this =
            Self { context_: context, profiler_: CpuProfiler::New(CcTest::isolate(), kDebugNaming, logging_mode) };
        ProfilerExtension::internal_set_profiler_CpuProfiler_ptr_ee535(this.profiler_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ProfilerExtension::internal_set_profiler_CpuProfiler_ptr_9acef(std::ptr::null_mut::<
            crate::src::profiler::cpu_profiler::CpuProfiler,
        >());
        CpuProfiler::Dispose((*this).profiler_);
    }

    #[inline]
    pub unsafe fn profiler(this: *mut Self) -> *mut CpuProfiler { (*this).profiler_ }

    pub unsafe fn Run(
        this: *mut Self,
        function: Local<Function>,
        argv: *mut Local<Value>,
        argc: i32,
        min_js_samples: u32,
        min_external_samples: u32,
        mode: CpuProfilingMode,
        max_samples: u32,
        context: Local<Context>,
        sample_context_extractor: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void>,
    ) -> *mut crate::include::v8_profiler::CpuProfile {
        let profile_name = v8_str(c"my_profile".as_ptr());
        CpuProfiler::SetSamplingInterval((*this).profiler_, 20);
        CpuProfiler::SetSampleContextExtractor((*this).profiler_, sample_context_extractor);
        {
            rt::temp!(t_1, CpuProfilingOptions);
            CpuProfiler::StartProfiling_CpuProfilingOptions(
                (*this).profiler_,
                profile_name,
                {
                    CpuProfilingOptions::ctor_CpuProfilingMode(
                        t_1.p(),
                        mode,
                        max_samples,
                        0,
                        MaybeLocal::<Context>::v8_new_T_741_65e77(context),
                        cpu_profile_source::kUnspecified,
                    );
                    t_1.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
        let iprofiler = (*this).profiler_ as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
        let sampler = SamplingEventsProcessor::sampler(crate::src::profiler::cpu_profiler::CpuProfiler::processor(
            iprofiler,
        ) as *mut SamplingEventsProcessor);
        Sampler::StartCountingSamples(sampler);
        loop {
            MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
                Local::<Function>::op_arrow(&raw const function),
                (*this).context_,
                Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(
                    &raw const (*this).context_,
                ))),
                argc,
                argv,
            ));
            if !(Sampler::js_sample_count(sampler) < min_js_samples
                || Sampler::external_sample_count(sampler) < min_external_samples)
            {
                break;
            }
        }
        let profile = CpuProfiler::StopProfiling((*this).profiler_, profile_name);
        rt::check!(!profile.is_null(), V8_Fatal, c"profile");
        // Dump collected profile to have a better diagnostic in case of failure.
        CpuProfile::Print(profile as *const CpuProfile);
        profile
    }
}

pub unsafe fn TotalHitCount(node: *const CpuProfileNode) -> u32 {
    let mut hit_count = CpuProfileNode::GetHitCount(node);
    let mut i: i32 = 0;
    let count = CpuProfileNode::GetChildrenCount(node);
    while i < count {
        hit_count = hit_count.wrapping_add(TotalHitCount(CpuProfileNode::GetChild(node, i)));
        i = i.wrapping_add(1);
    }
    hit_count
}

pub unsafe fn TotalHitCount_string_ref(node: *const CpuProfileNode, name: *const string) -> u32 {
    if string::compare(name, CpuProfileNode::GetFunctionNameStr(node)) == 0 {
        return TotalHitCount(node);
    }
    let mut hit_count: u32 = 0;
    let mut i: i32 = 0;
    let count = CpuProfileNode::GetChildrenCount(node);
    while i < count {
        hit_count = hit_count.wrapping_add(TotalHitCount_string_ref(CpuProfileNode::GetChild(node, i), name));
        i = i.wrapping_add(1);
    }
    hit_count
}

pub unsafe fn FindChild_Local_Context(
    context: Local<Context>,
    node: *const CpuProfileNode,
    name: *const i8,
) -> *const CpuProfileNode {
    let count = CpuProfileNode::GetChildrenCount(node);
    let name_handle = v8_str(name);
    for i in 0..count {
        let child = CpuProfileNode::GetChild(node, i);
        if Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&raw const name_handle) as *const Value,
            context,
            Local::<Value>::new_T_373::<String_>(CpuProfileNode::GetFunctionName(child)),
        )) {
            return child;
        }
    }
    std::ptr::null::<CpuProfileNode>()
}

pub unsafe fn FindChild(node: *const CpuProfileNode, name: *const i8) -> *const CpuProfileNode {
    let mut i: i32 = 0;
    let count = CpuProfileNode::GetChildrenCount(node);
    while i < count {
        let child = CpuProfileNode::GetChild(node, i);
        if strcmp(CpuProfileNode::GetFunctionNameStr(child), name) == 0 {
            return child;
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<CpuProfileNode>()
}

pub unsafe fn GetChild_Local_Context(
    context: Local<Context>,
    node: *const CpuProfileNode,
    name: *const i8,
) -> *const CpuProfileNode {
    let result = FindChild_Local_Context(context, node, name);
    if result.is_null() {
        V8_Fatal(c"Failed to GetChild: %s".as_ptr(), rt::va!(name));
    }
    result
}

pub unsafe fn CheckSimpleBranch(
    context: Local<Context>,
    mut node: *const CpuProfileNode,
    names: *mut *const i8,
    length: i32,
) {
    for i in 0..length {
        let name = *names.offset(i as isize);
        node = GetChild_Local_Context(context, node, name);
    }
}

pub unsafe fn GetSimpleBranch(
    context: Local<Context>,
    profile: *mut crate::include::v8_profiler::CpuProfile,
    names: *mut *const i8,
    length: i32,
) -> *const ProfileNode {
    let mut node = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    for i in 0..length {
        node = GetChild_Local_Context(context, node, *names.offset(i as isize));
    }
    node as *const ProfileNode
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameLinePair {
    pub name: *const i8,
    pub line_number: i32,
}

pub unsafe fn FindChild_NameLinePair(node: *const CpuProfileNode, pair: NameLinePair) -> *const CpuProfileNode {
    let mut i: i32 = 0;
    let count = CpuProfileNode::GetChildrenCount(node);
    while i < count {
        let child = CpuProfileNode::GetChild(node, i);
        // The name and line number must match, or if the requested line number was
        // -1, then match any function of the same name.
        if strcmp(CpuProfileNode::GetFunctionNameStr(child), pair.name) == 0
            && (CpuProfileNode::GetLineNumber(child) == pair.line_number || pair.line_number == -1)
        {
            return child;
        }
        i = i.wrapping_add(1);
    }
    std::ptr::null::<CpuProfileNode>()
}

pub unsafe fn GetChild(node: *const CpuProfileNode, pair: NameLinePair) -> *const CpuProfileNode {
    let result = FindChild_NameLinePair(node, pair);
    if result.is_null() {
        V8_Fatal(c"Failed to GetChild: %s:%d".as_ptr(), rt::va!(pair.name, pair.line_number));
    }
    result
}

pub unsafe fn CheckBranch(mut node: *const CpuProfileNode, path: *mut NameLinePair, length: i32) {
    for i in 0..length {
        let pair = *path.offset(i as isize);
        node = GetChild(node, pair);
    }
}

pub static cpu_profiler_test_source: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(loop);\n%NeverOptimizeFunction(delay);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(baz);\n%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(start);\nfunction loop() {\n  CollectSample();\n}\nfunction delay() { loop(); }\nfunction bar() { delay(); }\nfunction baz() { delay(); }\nfunction foo() {\n  delay();\n  bar();\n  delay();\n  baz();\n}\nfunction start() {\n  foo();\n}\n".as_ptr());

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
pub unsafe fn TestCollectCpuProfile() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*cpu_profiler_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    let foo_node = GetChild_Local_Context(LocalContext::local(env), start_node, c"foo".as_ptr());
    let mut bar_branch: [*const i8; 3] = [c"bar".as_ptr(), c"delay".as_ptr(), c"loop".as_ptr()];
    CheckSimpleBranch(
        LocalContext::local(env),
        foo_node,
        &raw mut bar_branch as *mut *const i8,
        rt::len(&raw const bar_branch) as i32,
    );
    let mut baz_branch: [*const i8; 3] = [c"baz".as_ptr(), c"delay".as_ptr(), c"loop".as_ptr()];
    CheckSimpleBranch(
        LocalContext::local(env),
        foo_node,
        &raw mut baz_branch as *mut *const i8,
        rt::len(&raw const baz_branch) as i32,
    );
    let mut delay_branch: [*const i8; 2] = [c"delay".as_ptr(), c"loop".as_ptr()];
    CheckSimpleBranch(
        LocalContext::local(env),
        foo_node,
        &raw mut delay_branch as *mut *const i8,
        rt::len(&raw const delay_branch) as i32,
    );
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_CollectCpuProfile: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CollectCpuProfile() {
    CcTest::ctor(
        register_test_CollectCpuProfile.p(),
        Some(TestCollectCpuProfile),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectCpuProfile".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CollectCpuProfile.p());
}

pub unsafe fn TestCollectCpuProfileCallerLineNumbers() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*cpu_profiler_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kCallerLineNumbers,
        0,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild(root, NameLinePair { name: c"start".as_ptr(), line_number: 19 });
    let foo_node = GetChild(start_node, NameLinePair { name: c"foo".as_ptr(), line_number: 20 });
    let mut bar_branch: [NameLinePair; 3] = [
        NameLinePair { name: c"bar".as_ptr(), line_number: 15 },
        NameLinePair { name: c"delay".as_ptr(), line_number: 11 },
        NameLinePair { name: c"loop".as_ptr(), line_number: 10 },
    ];
    CheckBranch(foo_node, &raw mut bar_branch as *mut NameLinePair, rt::len(&raw const bar_branch) as i32);
    let mut baz_branch: [NameLinePair; 3] = [
        NameLinePair { name: c"baz".as_ptr(), line_number: 17 },
        NameLinePair { name: c"delay".as_ptr(), line_number: 12 },
        NameLinePair { name: c"loop".as_ptr(), line_number: 10 },
    ];
    CheckBranch(foo_node, &raw mut baz_branch as *mut NameLinePair, rt::len(&raw const baz_branch) as i32);
    let mut delay_at22_branch: [NameLinePair; 2] = [
        NameLinePair { name: c"delay".as_ptr(), line_number: 16 },
        NameLinePair { name: c"loop".as_ptr(), line_number: 10 },
    ];
    CheckBranch(
        foo_node,
        &raw mut delay_at22_branch as *mut NameLinePair,
        rt::len(&raw const delay_at22_branch) as i32,
    );
    let mut delay_at24_branch: [NameLinePair; 2] = [
        NameLinePair { name: c"delay".as_ptr(), line_number: 14 },
        NameLinePair { name: c"loop".as_ptr(), line_number: 10 },
    ];
    CheckBranch(
        foo_node,
        &raw mut delay_at24_branch as *mut NameLinePair,
        rt::len(&raw const delay_at24_branch) as i32,
    );
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_CollectCpuProfileCallerLineNumbers: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CollectCpuProfileCallerLineNumbers() {
    CcTest::ctor(
        register_test_CollectCpuProfileCallerLineNumbers.p(),
        Some(TestCollectCpuProfileCallerLineNumbers),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectCpuProfileCallerLineNumbers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CollectCpuProfileCallerLineNumbers.p());
}

pub static hot_deopt_no_frame_entry_test_source: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(start);\nfunction foo(a, b) {\n  return a + b;\n}\nfunction start(timeout) {\n  var start = Date.now();\n  do {\n    for (var i = 1; i < 1000; ++i) foo(1, i);\n    var duration = Date.now() - start;\n  } while (duration < timeout);\n  return duration;\n}\n".as_ptr());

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
pub unsafe fn TestHotDeoptNoFrameEntry() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    CompileRun(*hot_deopt_no_frame_entry_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let profiling_interval_ms: i32 = 200;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::new_T_373::<Integer>(Integer::New(LocalContext::isolate(env), profiling_interval_ms))];
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        1000,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const function),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Object>(Context::Global(LocalContext::op_arrow(env))),
        rt::len(&raw const args) as i32,
        &raw mut args as *mut Local<Value>,
    ));
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"foo".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_HotDeoptNoFrameEntry: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_HotDeoptNoFrameEntry() {
    CcTest::ctor(
        register_test_HotDeoptNoFrameEntry.p(),
        Some(TestHotDeoptNoFrameEntry),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"HotDeoptNoFrameEntry".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_HotDeoptNoFrameEntry.p());
}

pub unsafe fn TestCollectCpuProfileSamplesOrder() {
    // Deopt events trigger slightly-async samples and cause slight out-of-order
    // samples.

    rt::local!(scope_turbofan0, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_turbofan0, &raw mut (*v8_flags.p()).turbofan, false);
    let _scope_turbofan0 = rt::guard(scope_turbofan0);
    rt::local!(scope_maglev1, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_maglev1, &raw mut (*v8_flags.p()).maglev, false);
    let _scope_maglev1 = rt::guard(scope_maglev1);
    if (*v8_flags.p()).turbofan.to_bool() {
        return;
    }
    rt::local!(scope_allow_natives_syntax2, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_allow_natives_syntax2,
        &raw mut (*v8_flags.p()).allow_natives_syntax,
        true,
    );
    let _scope_allow_natives_syntax2 = rt::guard(scope_allow_natives_syntax2);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    // Don't use the native CollectSample helper to avoid subtle sample ordering
    // issues when combining them with the ones from the sampling-thread.
    CompileRun(c"\n    function CollectSample() {\n      const timeout = 10;\n      const start = Date.now();\n      do {\n        var duration = Date.now() - start;\n      } while (duration < timeout);\n      return duration;\n    }\n  ".as_ptr());
    CompileRun(*cpu_profiler_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let _cmp = CmpLEImpl_i32_i32(100, crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile));
    rt::check!(_cmp, V8_Fatal, c"100 <= profile->GetSamplesCount()");
    let end_time = crate::include::v8_profiler::CpuProfile::GetEndTime(profile) as usize;
    let mut current_time = crate::include::v8_profiler::CpuProfile::GetStartTime(profile) as usize;
    let _cmp = CmpLEImpl_usize_usize(current_time, end_time);
    rt::check!(_cmp, V8_Fatal, c"current_time <= end_time");
    let mut i: i32 = 0;
    while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile) {
        rt::check!(
            !crate::include::v8_profiler::CpuProfile::GetSample(profile, i).is_null(),
            V8_Fatal,
            c"profile->GetSample(i)"
        );
        let timestamp = crate::include::v8_profiler::CpuProfile::GetSampleTimestamp(profile, i) as usize;
        let _cmp = CmpLEImpl_usize_usize(current_time, timestamp);
        rt::check!(_cmp, V8_Fatal, c"current_time <= timestamp");
        let _cmp = CmpLEImpl_usize_usize(timestamp, end_time);
        rt::check!(_cmp, V8_Fatal, c"timestamp <= end_time");
        current_time = timestamp;
        i = i.wrapping_add(1);
    }
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_CollectCpuProfileSamplesOrder: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CollectCpuProfileSamplesOrder() {
    CcTest::ctor(
        register_test_CollectCpuProfileSamplesOrder.p(),
        Some(TestCollectCpuProfileSamplesOrder),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectCpuProfileSamplesOrder".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CollectCpuProfileSamplesOrder.p());
}

pub static cpu_profiler_test_source2: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(loop);\n%NeverOptimizeFunction(delay);\n%NeverOptimizeFunction(start);\nfunction loop() {}\nfunction delay() { loop(); }\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 10000; ++i) delay();\n  } while (Date.now() - start < duration);\n}".as_ptr());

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
pub unsafe fn TestSampleWhenFrameIsNotSetup() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    CompileRun(*cpu_profiler_test_source2.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let duration_ms: i32 = 100;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::new_T_373::<Integer>(Integer::New(LocalContext::isolate(env), duration_ms))];
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        1000,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    let delay_node = GetChild_Local_Context(LocalContext::local(env), start_node, c"delay".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), delay_node, c"loop".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_SampleWhenFrameIsNotSetup: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleWhenFrameIsNotSetup() {
    CcTest::ctor(
        register_test_SampleWhenFrameIsNotSetup.p(),
        Some(TestSampleWhenFrameIsNotSetup),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleWhenFrameIsNotSetup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SampleWhenFrameIsNotSetup.p());
}

pub static native_accessor_test_source: rt::Global<*const i8> = rt::Global::new(c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    var o = instance.foo;\n    instance.foo = o + 1;\n  }\n}\n".as_ptr());

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kTestApiCallbacksTag: u16 = 19;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestApiCallbacks {
    pub is_warming_up_: bool,
}

impl TestApiCallbacks {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_warming_up_: false } }

    #[inline]
    pub unsafe fn Getter(name: Local<crate::include::v8_primitive::Name>, info: *const PropertyCallbackInfo<Value>) {
        let data = Self::FromInfo::<
            Value,
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        Self::CollectSample(
            data,
            PropertyCallbackInfo::<Value>::GetIsolate::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
        );
    }

    pub unsafe fn Getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::Getter(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn Setter(
        name: Local<crate::include::v8_primitive::Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let data = Self::FromInfo::<
            Boolean,
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex },
            { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
        >(info);
        Self::CollectSample(
            data,
            PropertyCallbackInfo::<Boolean>::GetIsolate::<
                { PropertyCallbackInfo::<Boolean>::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex },
            >(info),
        );
    }

    pub unsafe fn Setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::Setter(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn Callback(info: *const FunctionCallbackInfo<Value>) {
        let data = Self::FromInfo_FunctionCallbackInfo_Value(info);
        Self::CollectSample(
            data,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
        );
    }

    #[inline]
    pub unsafe fn set_warming_up(this: *mut Self, value: bool) { (*this).is_warming_up_ = value; }

    #[inline]
    pub unsafe fn CollectSample(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) {
        if (*this).is_warming_up_ {
            return;
        }
        CpuProfiler::CollectSample(isolate, __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt));
    }

    #[inline]
    pub unsafe fn FromInfo_FunctionCallbackInfo_Value(info: *const FunctionCallbackInfo<Value>) -> *mut Self {
        let callback_data = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let data =
            External::Value(External::Cast(Local::<Data>::op_deref(&raw const callback_data)), kTestApiCallbacksTag);
        data as *mut Self
    }

    #[inline]
    pub unsafe fn FromInfo<T: Copy, const N: u32, const M: u32>(info: *const PropertyCallbackInfo<T>) -> *mut Self {
        let callback_data = PropertyCallbackInfo::<T>::DataV2::<N, M>(info);
        let data =
            External::Value(External::Cast(Local::<Data>::op_deref(&raw const callback_data)), kTestApiCallbacksTag);
        data as *mut Self
    }
}

/// Test that native accessors are properly reported in the CPU profile.
/// This test checks the case when the long-running accessors are called
/// only once and the optimizer doesn't have chance to change the invocation
/// code.
pub unsafe fn TestNativeAccessorUninitializedIC() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    let func_template = FunctionTemplate::New(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let instance_template =
        FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const func_template));
    let mut accessors = TestApiCallbacks::new();
    let data = External::New(isolate, &raw mut accessors as *mut rt::c_void, kTestApiCallbacksTag);
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const instance_template) as *mut Template,
        Local::<crate::include::v8_primitive::Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        Some(TestApiCallbacks::Getter_plain),
        Some(TestApiCallbacks::Setter_plain),
        Local::<Data>::new_T_373::<External>(data),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        LocalContext::local(env),
    ));
    let instance = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&raw const func),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"instance".as_ptr())),
        Local::<Value>::new_T_373::<Object>(instance),
    ));
    CompileRun(*native_accessor_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let repeat_count: i32 = 1;
    let mut args: [Local<Value>; 1] = [Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, repeat_count))];
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        0,
        100,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"get foo".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"set foo".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_NativeAccessorUninitializedIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeAccessorUninitializedIC() {
    CcTest::ctor(
        register_test_NativeAccessorUninitializedIC.p(),
        Some(TestNativeAccessorUninitializedIC),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeAccessorUninitializedIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NativeAccessorUninitializedIC.p());
}

/// Test that native accessors are properly reported in the CPU profile.
/// This test makes sure that the accessors are called enough times to become
/// hot and to trigger optimizations.
pub unsafe fn TestNativeAccessorMonomorphicIC() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    let func_template = FunctionTemplate::New(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let instance_template =
        FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const func_template));
    let mut accessors = TestApiCallbacks::new();
    let data = External::New(isolate, &raw mut accessors as *mut rt::c_void, kTestApiCallbacksTag);
    Template::SetNativeDataProperty(
        Local::<ObjectTemplate>::op_arrow(&raw const instance_template) as *mut Template,
        Local::<crate::include::v8_primitive::Name>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
        Some(TestApiCallbacks::Getter_plain),
        Some(TestApiCallbacks::Setter_plain),
        Local::<Data>::new_T_373::<External>(data),
        None_,
        side_effect_type::kHasSideEffect,
        side_effect_type::kHasSideEffect,
    );
    let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        LocalContext::local(env),
    ));
    let instance = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&raw const func),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"instance".as_ptr())),
        Local::<Value>::new_T_373::<Object>(instance),
    ));
    CompileRun(*native_accessor_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    {
        // Make sure accessors ICs are in monomorphic state before starting
        // profiling.
        TestApiCallbacks::set_warming_up(&raw mut accessors, true);
        let warm_up_iterations: i32 = 3;
        let mut args: [Local<Value>; 1] =
            [Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, warm_up_iterations))];
        MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const function),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Object>(Context::Global(LocalContext::op_arrow(env))),
            rt::len(&raw const args) as i32,
            &raw mut args as *mut Local<Value>,
        ));
        TestApiCallbacks::set_warming_up(&raw mut accessors, false);
    }
    let repeat_count: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, repeat_count))];
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        0,
        100,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"get foo".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"set foo".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_NativeAccessorMonomorphicIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeAccessorMonomorphicIC() {
    CcTest::ctor(
        register_test_NativeAccessorMonomorphicIC.p(),
        Some(TestNativeAccessorMonomorphicIC),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeAccessorMonomorphicIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NativeAccessorMonomorphicIC.p());
}

pub static native_method_test_source: rt::Global<*const i8> = rt::Global::new(
    c"function start(count) {\n  for (var i = 0; i < count; i++) {\n    instance.fooMethod();\n  }\n}\n".as_ptr(),
);

pub unsafe fn TestNativeMethodUninitializedIC() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    let mut callbacks = TestApiCallbacks::new();
    let data = External::New(isolate, &raw mut callbacks as *mut rt::c_void, kTestApiCallbacksTag);
    let func_template = FunctionTemplate::New(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::SetClassName(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        v8_str(c"Test_InstanceConstructor".as_ptr()),
    );
    let proto_template =
        FunctionTemplate::PrototypeTemplate(Local::<FunctionTemplate>::op_arrow(&raw const func_template));
    let signature = Signature::New(isolate, func_template);
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const proto_template) as *mut Template,
        isolate,
        c"fooMethod".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(TestApiCallbacks::Callback),
            Local::<Data>::new_T_373::<External>(data),
            signature,
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        None_,
    );
    let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        LocalContext::local(env),
    ));
    let instance = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&raw const func),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"instance".as_ptr())),
        Local::<Value>::new_T_373::<Object>(instance),
    ));
    CompileRun(*native_method_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let repeat_count: i32 = 1;
    let mut args: [Local<Value>; 1] = [Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, repeat_count))];
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        0,
        100,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"fooMethod".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_NativeMethodUninitializedIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeMethodUninitializedIC() {
    CcTest::ctor(
        register_test_NativeMethodUninitializedIC.p(),
        Some(TestNativeMethodUninitializedIC),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeMethodUninitializedIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NativeMethodUninitializedIC.p());
}

pub unsafe fn TestNativeMethodMonomorphicIC() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    let mut callbacks = TestApiCallbacks::new();
    let data = External::New(isolate, &raw mut callbacks as *mut rt::c_void, kTestApiCallbacksTag);
    let func_template = FunctionTemplate::New(
        isolate,
        None,
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    FunctionTemplate::SetClassName(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        v8_str(c"Test_InstanceCostructor".as_ptr()),
    );
    let proto_template =
        FunctionTemplate::PrototypeTemplate(Local::<FunctionTemplate>::op_arrow(&raw const func_template));
    let signature = Signature::New(isolate, func_template);
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const proto_template) as *mut Template,
        isolate,
        c"fooMethod".as_ptr(),
        Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
            isolate,
            Some(TestApiCallbacks::Callback),
            Local::<Data>::new_T_373::<External>(data),
            signature,
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        None_,
    );
    let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        LocalContext::local(env),
    ));
    let instance = MaybeLocal::<Object>::ToLocalChecked(&mut Function::NewInstance(
        Local::<Function>::op_arrow(&raw const func),
        LocalContext::local(env),
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"instance".as_ptr())),
        Local::<Value>::new_T_373::<Object>(instance),
    ));
    CompileRun(*native_method_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    {
        // Make sure method ICs are in monomorphic state before starting
        // profiling.
        TestApiCallbacks::set_warming_up(&raw mut callbacks, true);
        let warm_up_iterations: i32 = 3;
        let mut args: [Local<Value>; 1] =
            [Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, warm_up_iterations))];
        MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const function),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Object>(Context::Global(LocalContext::op_arrow(env))),
            rt::len(&raw const args) as i32,
            &raw mut args as *mut Local<Value>,
        ));
        TestApiCallbacks::set_warming_up(&raw mut callbacks, false);
    }
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let repeat_count: i32 = 100;
    let mut args: [Local<Value>; 1] = [Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, repeat_count))];
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        0,
        200,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"fooMethod".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_NativeMethodMonomorphicIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeMethodMonomorphicIC() {
    CcTest::ctor(
        register_test_NativeMethodMonomorphicIC.p(),
        Some(TestNativeMethodMonomorphicIC),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeMethodMonomorphicIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NativeMethodMonomorphicIC.p());
}

pub static bound_function_test_source: rt::Global<*const i8> = rt::Global::new(c"function foo() {\n  startProfiling('my_profile');\n}\nfunction start() {\n  var callback = foo.bind(this);\n  callback();\n}".as_ptr());

pub unsafe fn TestBoundFunctionCall() {
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    CompileRun(*bound_function_test_source.p());
    let function = GetFunction(env, c"start".as_ptr());
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(env, root, c"start".as_ptr());
    GetChild_Local_Context(env, start_node, c"foo".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_BoundFunctionCall: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BoundFunctionCall() {
    CcTest::ctor(
        register_test_BoundFunctionCall.p(),
        Some(TestBoundFunctionCall),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"BoundFunctionCall".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_BoundFunctionCall.p());
}

/// This tests checks distribution of the samples through the source lines.
pub unsafe fn TickLines(optimize: bool) {
    if optimize && !(*v8_flags.p()).turbofan.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).turbofan, optimize);
    // TODO(v8:7700): Also test maglev here.
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).maglev, false);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev, false);
    CcTest::InitializeVM();
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let isolate = LocalContext::i_isolate(env);
    let factory = Isolate::factory(isolate);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Ensure that source positions are collected everywhere.
    Isolate::SetIsProfiling(isolate, true);
    rt::local!(script, __Cr_array_b7f31<i8, 512>);
    rt::local!(prepare_opt, __Cr_array_b7f31<i8, 64>);
    rt::local!(optimize_call, __Cr_array_b7f31<i8, 64>);
    let func_name: *const i8 = c"func".as_ptr();
    if optimize {
        SNPrintF(
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<64>(prepare_opt),
            c"%%PrepareFunctionForOptimization(%s);\n".as_ptr(),
            rt::va!(func_name),
        );
        SNPrintF(
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<64>(optimize_call),
            c"%%OptimizeFunctionOnNextCall(%s);\n".as_ptr(),
            rt::va!(func_name),
        );
    } else if (*v8_flags.p()).sparkplug.to_bool() {
        SNPrintF(
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<64>(prepare_opt),
            c"%%CompileBaseline(%s);\n".as_ptr(),
            rt::va!(func_name),
        );
        *__Cr_array_b7f31::<i8, 64>::op_index(optimize_call, 0) = 0;
    } else {
        *__Cr_array_b7f31::<i8, 64>::op_index(prepare_opt, 0) = 0;
        *__Cr_array_b7f31::<i8, 64>::op_index(optimize_call, 0) = 0;
    }
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<512>(script), c"function %s() {\n  var n = 0;\n  var m = 20;\n  while (m > 1) {\n    m--;\n    n += m * m * m;\n  }\n}\n%s%s();\n%s%s();\n".as_ptr(), rt::va!(func_name, __Cr_array_b7f31::<i8, 64>::data(prepare_opt), func_name, __Cr_array_b7f31::<i8, 64>::data(optimize_call), func_name));
    CompileRun(__Cr_array_b7f31::<i8, 512>::data(script));
    let func = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&GetFunction(LocalContext::local(env), func_name)),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    rt::check!(
        !JSFunction::shared(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.is_null(),
        V8_Fatal,
        c"!func->shared().is_null()"
    );
    rt::check!(
        !SharedFunctionInfo::abstract_code(
            JSFunction::shared(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            isolate
        )
        .base
        .is_null(),
        V8_Fatal,
        c"!func->shared()->abstract_code(isolate).is_null()"
    );
    rt::check!(
        !optimize
            || JSFunction::HasAttachedOptimizedCode(
                func.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate)
            )
            || !Isolate::use_optimizer(isolate),
        V8_Fatal,
        c"!optimize || func->HasAttachedOptimizedCode(isolate) || !isolate->use_optimizer()"
    );
    let code = DirectHandle::<AbstractCode>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::abstract_code_Isolate(func.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate),
        isolate,
    );
    rt::check!(!code.internal_op_deref_const_6bcd5().base.is_null(), V8_Fatal, c"!(*code).is_null()");
    let code_address = AbstractCode::InstructionStart(code.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _cmp = CmpNEImpl_usize_usize(code_address, kNullAddress);
    rt::check!(_cmp, V8_Fatal, c"code_address != kNullAddress");
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_4 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_4,
        CcTest::i_isolate(),
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(100),
        true,
        /* sample_context_extractor */ None,
    );
    let processor = p_4 as *mut ProfilerEventsProcessor;
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor_CpuProfilesCollection_ptr(
        profiler,
        isolate,
        kDebugNaming,
        kLazyLogging,
        profiles,
        symbolizer,
        processor,
        code_observer,
    );
    let _profiler = rt::guard(profiler);
    let id: u32 = {
        rt::temp!(t_5, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            t_5.p(),
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kUnspecified,
        );
        CpuProfilesCollection::StartProfiling(
            profiles,
            std::ptr::null::<i8>(),
            t_5.live(),
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    // TODO(delphick): Stop using the CpuProfiler internals here: This forces
    // LogCompiledFunctions so that source positions are collected everywhere.
    // This would normally happen automatically with CpuProfiler::StartProfiling
    // but doesn't because it's constructed with a symbolizer and a processor.
    V8FileLogger::LogCompiledFunctions(Isolate::v8_file_logger(isolate), true);
    rt::check!(Thread::Start(processor as *mut Thread), V8_Fatal, c"processor->Start()");
    rt::local!(profiler_listener, ProfilerListener);
    ProfilerListener::ctor(
        profiler_listener,
        isolate,
        if processor.is_null() {
            std::ptr::null_mut::<CodeEventObserver>()
        } else {
            &raw mut (*processor).base_CodeEventObserver
        },
        ProfilerCodeObserver::code_entries(code_observer),
        ProfilerCodeObserver::weak_code_registry(code_observer),
        kDebugNaming,
    );
    let _profiler_listener = rt::guard(profiler_listener);
    // Enqueue code creation events.
    let str_ = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            func_name,
            allocation_type::kYoung,
        ),
    );
    let line: i32 = 1;
    let column: i32 = 1;
    ProfilerListener::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__2050d(
        profiler_listener,
        log_event_listener_code_tag::kFunction,
        code,
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
            JSFunction::shared(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ),
        DirectHandle::<Name>::new_T_669::<crate::src::objects::string::String_>(str_),
        line,
        column,
    );
    // Enqueue a tick event to enable code events processing.
    EnqueueTickSampleEvent(processor, code_address, kNullAddress, kNullAddress);
    ProfilerEventsProcessor::StopSynchronously(processor);
    let profile = CpuProfilesCollection::StopProfiling(profiles, id);
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    // Check the state of the symbolizer.
    let func_entry = InstructionStreamMap::FindEntry(
        Symbolizer::instruction_stream_map(symbolizer),
        code_address,
        std::ptr::null_mut::<usize>(),
    );
    rt::check!(!func_entry.is_null(), V8_Fatal, c"func_entry");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(func_name, CodeEntry::name(func_entry)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(func_name, func_entry->name())");
    let line_info = CodeEntry::line_info(func_entry);
    rt::check!(!line_info.is_null(), V8_Fatal, c"line_info");
    let _cmp =
        CmpNEImpl_i32_i32(CpuProfileNode::kNoLineNumberInfo, SourcePositionTable::GetSourceLineNumber(line_info, 100));
    rt::check!(_cmp, V8_Fatal, c"v8::CpuProfileNode::kNoLineNumberInfo != line_info->GetSourceLineNumber(100)");
    // Check the hit source lines using V8 Public APIs.
    let tree = CpuProfile::top_down(profile);
    let root = ProfileTree::root(tree);
    rt::check!(!root.is_null(), V8_Fatal, c"root");
    let func_node = ProfileNode::FindChild(
        root,
        func_entry,
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
    );
    rt::check!(!func_node.is_null(), V8_Fatal, c"func_node");
    // Add 10 faked ticks to source position #5:1.
    let hit_line: i32 = 5;
    let hit_col: i32 = 1;
    let hit_count: i32 = 10;
    for _ in 0..hit_count {
        ProfileNode::IncrementLineAndColumnTicks(func_node, LineAndColumn { line: hit_line, column: hit_col });
    }
    let line_count = ProfileNode::GetHitLineCount(func_node);
    // Expect two hit source lines - #1 and #5.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(2, line_count);
    rt::check!(_cmp, V8_Fatal, c"2u == line_count");
    let mut entries = rt::room!(UniqueArray<CpuProfileNode_LineTick, *mut CpuProfileNode_LineTick>);
    UniqueArray::<CpuProfileNode_LineTick, *mut CpuProfileNode_LineTick>::base_NewForOverwrite_usize_e4919(
        &raw mut entries,
        line_count as usize,
    );
    let _entries = rt::guard(&raw mut entries);
    rt::check!(
        ProfileNode::GetLineTicks(
            func_node,
            UniqueArray::<CpuProfileNode_LineTick, *mut CpuProfileNode_LineTick>::base_op_index_usize_const_9276d(
                &raw const entries,
                0
            ),
            line_count
        ),
        V8_Fatal,
        c"func_node->GetLineTicks(&entries[0], line_count)"
    );
    let mut value: i32 = 0;
    for i in 0..UniqueArray::<CpuProfileNode_LineTick, *mut CpuProfileNode_LineTick>::size(&raw const entries) {
        if (*UniqueArray::<CpuProfileNode_LineTick, *mut CpuProfileNode_LineTick>::base_op_index_usize_const_9276d(
            &raw const entries,
            i,
        ))
        .line
            == hit_line
            && (*UniqueArray::<CpuProfileNode_LineTick, *mut CpuProfileNode_LineTick>::base_op_index_usize_const_9276d(
                &raw const entries,
                i,
            ))
            .column
                == hit_col
        {
            value =
                (*UniqueArray::<CpuProfileNode_LineTick, *mut CpuProfileNode_LineTick>::base_op_index_usize_const_9276d(
                    &raw const entries,
                    i,
                ))
                .hit_count as i32;
            break;
        }
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(hit_count, value);
    rt::check!(_cmp, V8_Fatal, c"hit_count == value");
}

pub unsafe fn TestTickLinesBaseline() { TickLines(false); }

pub static register_test_TickLinesBaseline: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TickLinesBaseline() {
    CcTest::ctor(
        register_test_TickLinesBaseline.p(),
        Some(TestTickLinesBaseline),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"TickLinesBaseline".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TickLinesBaseline.p());
}

pub unsafe fn TestTickLinesOptimized() { TickLines(true); }

pub static register_test_TickLinesOptimized: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TickLinesOptimized() {
    CcTest::ctor(
        register_test_TickLinesOptimized.p(),
        Some(TestTickLinesOptimized),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"TickLinesOptimized".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TickLinesOptimized.p());
}

pub static call_function_test_source: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction bar(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 100; ++i)\n      bar.call(this, 1000);\n  } while (Date.now() - start < duration);\n}".as_ptr());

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
pub unsafe fn TestFunctionCallSample() {
    // Skip test if concurrent sparkplug is enabled. The test becomes flaky,
    // since it requires a precise trace.
    if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    // Collect garbage that might have be generated while installing
    // extensions.
    InvokeMajorGC(CcTest::heap());
    CompileRun(*call_function_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let duration_ms: i32 = 100;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::new_T_373::<Integer>(Integer::New(LocalContext::isolate(env), duration_ms))];
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        1000,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"bar".as_ptr());
    let unresolved_node =
        FindChild_Local_Context(LocalContext::local(env), root, *CodeEntry_kUnresolvedFunctionName.p());
    rt::check!(
        unresolved_node.is_null()
            || !GetChild_Local_Context(LocalContext::local(env), unresolved_node, c"call".as_ptr()).is_null(),
        V8_Fatal,
        c"!unresolved_node || GetChild(env.local(), unresolved_node, \"call\")"
    );
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_FunctionCallSample: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FunctionCallSample() {
    CcTest::ctor(
        register_test_FunctionCallSample.p(),
        Some(TestFunctionCallSample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FunctionCallSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_FunctionCallSample.p());
}

pub static function_apply_test_source: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(test);\n%NeverOptimizeFunction(start);\nfunction bar() {\n  CollectSample();\n}\nfunction test() {\n  bar.apply(this);\n}\nfunction start(duration) {\n  var start = Date.now();\n  do {\n    for (var i = 0; i < 100; ++i) test();\n  } while (Date.now() - start < duration);\n}".as_ptr());

/// [Top down]:
///    94     0   (root) [-1] #0 1
///     2     2    (garbage collector) [-1] #0 7
///    82    49    start [-1] #16 3
///     1     0      (unresolved function) [-1] #0 8
///     1     1        apply [-1] #0 9
///    32    21      test [-1] #16 4
///     2     2        bar [-1] #16 6
///    10    10    (program) [-1] #0 2
pub unsafe fn TestFunctionApplySample() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*function_apply_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    let test_node = GetChild_Local_Context(LocalContext::local(env), start_node, c"test".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), test_node, c"bar".as_ptr());
    let unresolved_node =
        FindChild_Local_Context(LocalContext::local(env), start_node, *CodeEntry_kUnresolvedFunctionName.p());
    rt::check!(
        unresolved_node.is_null()
            || !GetChild_Local_Context(LocalContext::local(env), unresolved_node, c"apply".as_ptr()).is_null(),
        V8_Fatal,
        c"!unresolved_node || GetChild(env.local(), unresolved_node, \"apply\")"
    );
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_FunctionApplySample: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FunctionApplySample() {
    CcTest::ctor(
        register_test_FunctionApplySample.p(),
        Some(TestFunctionApplySample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FunctionApplySample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_FunctionApplySample.p());
}

pub static cpu_profiler_deep_stack_test_source: rt::Global<*const i8> = rt::Global::new(c"function foo(n) {\n  if (n)\n    foo(n - 1);\n  else\n    collectSample();\n}\nfunction start() {\n  startProfiling('my_profile');\n  foo(250);\n}\n".as_ptr());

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
pub unsafe fn TestCpuProfileDeepStack() {
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    CompileRun(*cpu_profiler_deep_stack_test_source.p());
    let function = GetFunction(env, c"start".as_ptr());
    let profile_name = v8_str(c"my_profile".as_ptr());
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const function),
        env,
        Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const env))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let profile = CpuProfiler::StopProfiling(ProfilerHelper::profiler(&raw mut helper), profile_name);
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    CpuProfile::Print(profile as *const CpuProfile);
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let mut node = GetChild_Local_Context(env, root, c"start".as_ptr());
    let mut i: i32 = 0;
    while i <= 250 {
        node = GetChild_Local_Context(env, node, c"foo".as_ptr());
        i = i.wrapping_add(1);
    }
    rt::check!(
        FindChild_Local_Context(env, node, c"foo".as_ptr()).is_null(),
        V8_Fatal,
        c"!FindChild(env, node, \"foo\")"
    );
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_CpuProfileDeepStack: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CpuProfileDeepStack() {
    CcTest::ctor(
        register_test_CpuProfileDeepStack.p(),
        Some(TestCpuProfileDeepStack),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CpuProfileDeepStack".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CpuProfileDeepStack.p());
}

pub static js_native_js_test_source: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nfunction bar() {\n  foo(1000);\n}\nfunction start() {\n  CallJsFunction(bar);\n}".as_ptr());

pub unsafe fn CallJsFunction(info: *const FunctionCallbackInfo<Value>) {
    let function = FunctionCallbackInfo::<Value>::op_index::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info, 0)
    .v8_As_const_432_fa655::<Function>();
    let mut argv: [Local<Value>; 1] = [FunctionCallbackInfo::<Value>::op_index::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info, 1)];
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const function),
        crate::include::v8_isolate::Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        Local::<Value>::new_T_373::<Object>(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info)),
        rt::len(&raw const argv) as i32,
        &raw mut argv as *mut Local<Value>,
    ));
}

/// [Top down]:
///    58     0   (root) #0 1
///     2     2    (program) #0 2
///    56     1    start #16 3
///    55     0      CallJsFunction #0 4
///    55     1        bar #16 5
///    54    54          foo #16 6
pub unsafe fn TestJsNativeJsSample() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let func_template = FunctionTemplate::New(
        CcTest::isolate(),
        Some(CallJsFunction),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        env,
    ));
    Function::SetName(Local::<Function>::op_arrow(&raw const func), v8_str(c"CallJsFunction".as_ptr()));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env))),
        env,
        Local::<Value>::new_T_373::<String_>(v8_str(c"CallJsFunction".as_ptr())),
        Local::<Value>::new_T_373::<Function>(func),
    ));
    CompileRun(*js_native_js_test_source.p());
    let function = GetFunction(env, c"start".as_ptr());
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        1000,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(env, root, c"start".as_ptr());
    let native_node = GetChild_Local_Context(env, start_node, c"CallJsFunction".as_ptr());
    let bar_node = GetChild_Local_Context(env, native_node, c"bar".as_ptr());
    GetChild_Local_Context(env, bar_node, c"foo".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_JsNativeJsSample: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JsNativeJsSample() {
    CcTest::ctor(
        register_test_JsNativeJsSample.p(),
        Some(TestJsNativeJsSample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"JsNativeJsSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_JsNativeJsSample.p());
}

pub static js_native_js_runtime_js_test_source: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo(n) {\n  var s = 0;\n  for (var i = 0; i < n; i++) s += i * i * i;\n  return s;\n}\nvar bound = foo.bind(this);\nfunction bar() {\n  bound(1000);\n}\nfunction start() {\n  CallJsFunction(bar);\n}".as_ptr());

/// [Top down]:
///    57     0   (root) #0 1
///    55     1    start #16 3
///    54     0      CallJsFunction #0 4
///    54     3        bar #16 5
///    51    51          foo #16 6
///     2     2    (program) #0 2
pub unsafe fn TestJsNativeJsRuntimeJsSample() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let func_template = FunctionTemplate::New(
        CcTest::isolate(),
        Some(CallJsFunction),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        env,
    ));
    Function::SetName(Local::<Function>::op_arrow(&raw const func), v8_str(c"CallJsFunction".as_ptr()));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env))),
        env,
        Local::<Value>::new_T_373::<String_>(v8_str(c"CallJsFunction".as_ptr())),
        Local::<Value>::new_T_373::<Function>(func),
    ));
    CompileRun(*js_native_js_runtime_js_test_source.p());
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let function = GetFunction(env, c"start".as_ptr());
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        1000,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(env, root, c"start".as_ptr());
    let native_node = GetChild_Local_Context(env, start_node, c"CallJsFunction".as_ptr());
    let bar_node = GetChild_Local_Context(env, native_node, c"bar".as_ptr());
    GetChild_Local_Context(env, bar_node, c"foo".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_JsNativeJsRuntimeJsSample: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JsNativeJsRuntimeJsSample() {
    CcTest::ctor(
        register_test_JsNativeJsRuntimeJsSample.p(),
        Some(TestJsNativeJsRuntimeJsSample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"JsNativeJsRuntimeJsSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_JsNativeJsRuntimeJsSample.p());
}

pub unsafe fn CallJsFunction2(info: *const FunctionCallbackInfo<Value>) {
    OS::Print(c"In CallJsFunction2\n".as_ptr(), rt::va!());
    CallJsFunction(info);
}

pub static js_native1_js_native2_js_test_source: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo() {\n  var s = 0;\n  for (var i = 0; i < 1000; i++) s += i * i * i;\n  return s;\n}\nfunction bar() {\n  CallJsFunction2(foo);\n}\nfunction start() {\n  CallJsFunction1(bar);\n}".as_ptr());

/// [Top down]:
///    57     0   (root) #0 1
///    55     1    start #16 3
///    54     0      CallJsFunction1 #0 4
///    54     0        bar #16 5
///    54     0          CallJsFunction2 #0 6
///    54    54            foo #16 7
///     2     2    (program) #0 2
pub unsafe fn TestJsNative1JsNative2JsSample() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let func1 = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&FunctionTemplate::New(
            CcTest::isolate(),
            Some(CallJsFunction),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        env,
    ));
    Function::SetName(Local::<Function>::op_arrow(&raw const func1), v8_str(c"CallJsFunction1".as_ptr()));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env))),
        env,
        Local::<Value>::new_T_373::<String_>(v8_str(c"CallJsFunction1".as_ptr())),
        Local::<Value>::new_T_373::<Function>(func1),
    ));
    let func2 = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&FunctionTemplate::New(
            CcTest::isolate(),
            Some(CallJsFunction2),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )),
        env,
    ));
    Function::SetName(Local::<Function>::op_arrow(&raw const func2), v8_str(c"CallJsFunction2".as_ptr()));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env))),
        env,
        Local::<Value>::new_T_373::<String_>(v8_str(c"CallJsFunction2".as_ptr())),
        Local::<Value>::new_T_373::<Function>(func2),
    ));
    CompileRun(*js_native1_js_native2_js_test_source.p());
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let function = GetFunction(env, c"start".as_ptr());
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        1000,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(env, root, c"start".as_ptr());
    let native_node1 = GetChild_Local_Context(env, start_node, c"CallJsFunction1".as_ptr());
    let bar_node = GetChild_Local_Context(env, native_node1, c"bar".as_ptr());
    let native_node2 = GetChild_Local_Context(env, bar_node, c"CallJsFunction2".as_ptr());
    GetChild_Local_Context(env, native_node2, c"foo".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_JsNative1JsNative2JsSample: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JsNative1JsNative2JsSample() {
    CcTest::ctor(
        register_test_JsNative1JsNative2JsSample.p(),
        Some(TestJsNative1JsNative2JsSample),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"JsNative1JsNative2JsSample".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_JsNative1JsNative2JsSample.p());
}

pub static js_force_collect_sample_source: rt::Global<*const i8> =
    rt::Global::new(c"function start() {\n  CollectSample();\n}".as_ptr());

pub unsafe fn TestCollectSampleAPI() {
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    InstallCollectSampleFunction(env);
    CompileRun(*js_force_collect_sample_source.p());
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let function = GetFunction(env, c"start".as_ptr());
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(env, root, c"start".as_ptr());
    let _cmp = CmpLEImpl_i32_i32(1, CpuProfileNode::GetChildrenCount(start_node));
    rt::check!(_cmp, V8_Fatal, c"1 <= start_node->GetChildrenCount()");
    GetChild_Local_Context(env, start_node, c"CollectSample".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_CollectSampleAPI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CollectSampleAPI() {
    CcTest::ctor(
        register_test_CollectSampleAPI.p(),
        Some(TestCollectSampleAPI),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectSampleAPI".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CollectSampleAPI.p());
}

pub static js_native_js_runtime_multiple_test_source: rt::Global<*const i8> = rt::Global::new(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n%NeverOptimizeFunction(start);\nfunction foo() {\n  return Math.sin(Math.random());\n}\nvar bound = foo.bind(this);\nfunction bar() {\n  return bound();\n}\nfunction start() {\n  startProfiling('my_profile');\n  var startTime = Date.now();\n  do {\n    CallJsFunction(bar);\n  } while (Date.now() - startTime < 200);\n}".as_ptr());

/// The test check multiple entrances/exits between JS and native code.
///
/// [Top down]:
///    (root) #0 1
///      start #16 3
///        CallJsFunction #0 4
///          bar #16 5
///            foo #16 6
///      (program) #0 2
pub unsafe fn TestJsNativeJsRuntimeJsSampleMultiple() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let func_template = FunctionTemplate::New(
        CcTest::isolate(),
        Some(CallJsFunction),
        Local::<Data>::new(),
        Local::<Signature>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
        Local::<FunctionTemplate>::op_arrow(&raw const func_template),
        env,
    ));
    Function::SetName(Local::<Function>::op_arrow(&raw const func), v8_str(c"CallJsFunction".as_ptr()));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const env))),
        env,
        Local::<Value>::new_T_373::<String_>(v8_str(c"CallJsFunction".as_ptr())),
        Local::<Value>::new_T_373::<Function>(func),
    ));
    CompileRun(*js_native_js_runtime_multiple_test_source.p());
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let function = GetFunction(env, c"start".as_ptr());
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        500,
        500,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(env, root, c"start".as_ptr());
    let native_node = GetChild_Local_Context(env, start_node, c"CallJsFunction".as_ptr());
    let bar_node = GetChild_Local_Context(env, native_node, c"bar".as_ptr());
    GetChild_Local_Context(env, bar_node, c"foo".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_JsNativeJsRuntimeJsSampleMultiple: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_JsNativeJsRuntimeJsSampleMultiple() {
    CcTest::ctor(
        register_test_JsNativeJsRuntimeJsSampleMultiple.p(),
        Some(TestJsNativeJsRuntimeJsSampleMultiple),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"JsNativeJsRuntimeJsSampleMultiple".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_JsNativeJsRuntimeJsSampleMultiple.p());
}

pub static inlining_test_source: rt::Global<*const i8> = rt::Global::new(c"var finish = false;\nfunction action(n) {\n  var s = 0;\n  for (var i = 0; i < n; ++i) s += i*i*i;\n  if (finish)\n    startProfiling('my_profile');\n  return s;\n}\nfunction level3() { return action(100); }\nfunction level2() { return level3() * 2; }\nfunction level1() { return level2(); }\nfunction start() {\n  var n = 100;\n  while (--n)\n    level1();\n  finish = true;\n  level1();\n}%PrepareFunctionForOptimization(level1);\n%PrepareFunctionForOptimization(level2);\n%PrepareFunctionForOptimization(level3);\n%NeverOptimizeFunction(action);\n%NeverOptimizeFunction(start);\nlevel1();\n%OptimizeFunctionOnNextCall(level1);\n%OptimizeFunctionOnNextCall(level2);\n%OptimizeFunctionOnNextCall(level3);\n".as_ptr());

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
pub unsafe fn TestInlining() {
    if !(*v8_flags.p()).turbofan.to_bool() {
        return;
    }
    if (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    // Ensure that source positions are collected everywhere.
    Isolate::SetIsProfiling(CcTest::i_isolate(), true);
    CompileRun(*inlining_test_source.p());
    let function = GetFunction(env, c"start".as_ptr());
    let profile_name = v8_str(c"my_profile".as_ptr());
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const function),
        env,
        Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const env))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let profile = CpuProfiler::StopProfiling(ProfilerHelper::profiler(&raw mut helper), profile_name);
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    CpuProfile::Print(profile as *const CpuProfile);
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(env, root, c"start".as_ptr());
    let level1_node = GetChild_Local_Context(env, start_node, c"level1".as_ptr());
    let level2_node = GetChild_Local_Context(env, level1_node, c"level2".as_ptr());
    let level3_node = GetChild_Local_Context(env, level2_node, c"level3".as_ptr());
    GetChild_Local_Context(env, level3_node, c"action".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_Inlining: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Inlining() {
    CcTest::ctor(
        register_test_Inlining.p(),
        Some(TestInlining),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Inlining".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Inlining.p());
}

pub static inlining_top_level_test_source: rt::Global<*const i8> = rt::Global::new(c"function action(n = 100) {\n  var s = 0;\n  for (var i = 0; i < n; ++i) s += i*i*i;\n  collectSample();\n  return s;\n}\nfunction proxy() { return action(10); }\nfunction start() {\n  proxy();\n}%PrepareFunctionForOptimization(action);\n%PrepareFunctionForOptimization(proxy);\n%PrepareFunctionForOptimization(start);\nstart();\n%OptimizeFunctionOnNextCall(action);\n%OptimizeFunctionOnNextCall(proxy);\n%OptimizeFunctionOnNextCall(start);\n".as_ptr());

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
pub unsafe fn TestInliningTopLevel() {
    if !(*v8_flags.p()).turbofan.to_bool() {
        return;
    }
    if (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    // Ensure that source positions are collected everywhere.
    Isolate::SetIsProfiling(CcTest::i_isolate(), true);
    CompileRun(*inlining_top_level_test_source.p());
    let function = GetFunction(env, c"start".as_ptr());
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(env, root, c"start".as_ptr());
    let proxy_node = GetChild_Local_Context(env, start_node, c"proxy".as_ptr());
    GetChild_Local_Context(env, proxy_node, c"action".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_InliningTopLevel: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InliningTopLevel() {
    CcTest::ctor(
        register_test_InliningTopLevel.p(),
        Some(TestInliningTopLevel),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"InliningTopLevel".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InliningTopLevel.p());
}

pub static inlining_test_source2: rt::Global<*const i8> = rt::Global::new(c"\n    function action(n) {\n      var s = 0;\n      for (var i = 0; i < n; ++i) s += i*i*i;\n      return s;\n    }\n    function level4() {\n      action(100);\n      return action(100);\n    }\n    function level3() {\n      const a = level4();\n      const b = level4();\n      return a + b * 1.1;\n    }\n    function level2() {\n      return level3() * 2;\n    }\n    function level1() {\n      action(1);\n      action(200);\n      action(1);\n      return level2();\n    }\n    function start(n) {\n      while (--n)\n        level1();\n    };\n    %NeverOptimizeFunction(action);\n    %NeverOptimizeFunction(start);\n    %PrepareFunctionForOptimization(level1);\n    %PrepareFunctionForOptimization(level2);\n    %PrepareFunctionForOptimization(level3);\n    %PrepareFunctionForOptimization(level4);\n    level1();\n    level1();\n    %OptimizeFunctionOnNextCall(level1);\n    %OptimizeFunctionOnNextCall(level2);\n    %OptimizeFunctionOnNextCall(level3);\n    %OptimizeFunctionOnNextCall(level4);\n    level1();\n  ".as_ptr());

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
pub unsafe fn TestInlining2() {
    if !(*v8_flags.p()).turbofan.to_bool() {
        return;
    }
    if (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev.to_bool() {
        return;
    }
    // Skip test if concurrent sparkplug is enabled. The test becomes flaky,
    // since it requires a precise trace.
    if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    CpuProfiler::UseDetailedSourcePositionsForProfiling(isolate);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    CompileRun(*inlining_test_source2.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::new_T_373::<Integer>(Integer::New(LocalContext::isolate(env), 20))];
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        TestInlining2_min_samples,
        TestInlining2_min_ext_samples,
        kCallerLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    let mut l421_a17: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"level2".as_ptr(), line_number: 23 },
        NameLinePair { name: c"level3".as_ptr(), line_number: 17 },
        NameLinePair { name: c"level4".as_ptr(), line_number: 12 },
        NameLinePair { name: c"action".as_ptr(), line_number: 8 },
    ];
    CheckBranch(start_node, &raw mut l421_a17 as *mut NameLinePair, rt::len(&raw const l421_a17) as i32);
    let mut l422_a17: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"level2".as_ptr(), line_number: 23 },
        NameLinePair { name: c"level3".as_ptr(), line_number: 17 },
        NameLinePair { name: c"level4".as_ptr(), line_number: 13 },
        NameLinePair { name: c"action".as_ptr(), line_number: 8 },
    ];
    CheckBranch(start_node, &raw mut l422_a17 as *mut NameLinePair, rt::len(&raw const l422_a17) as i32);
    let mut l421_a18: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"level2".as_ptr(), line_number: 23 },
        NameLinePair { name: c"level3".as_ptr(), line_number: 17 },
        NameLinePair { name: c"level4".as_ptr(), line_number: 12 },
        NameLinePair { name: c"action".as_ptr(), line_number: 9 },
    ];
    CheckBranch(start_node, &raw mut l421_a18 as *mut NameLinePair, rt::len(&raw const l421_a18) as i32);
    let mut l422_a18: [NameLinePair; 5] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"level2".as_ptr(), line_number: 23 },
        NameLinePair { name: c"level3".as_ptr(), line_number: 17 },
        NameLinePair { name: c"level4".as_ptr(), line_number: 13 },
        NameLinePair { name: c"action".as_ptr(), line_number: 9 },
    ];
    CheckBranch(start_node, &raw mut l422_a18 as *mut NameLinePair, rt::len(&raw const l422_a18) as i32);
    let mut action_direct: [NameLinePair; 2] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 27 },
        NameLinePair { name: c"action".as_ptr(), line_number: 21 },
    ];
    CheckBranch(start_node, &raw mut action_direct as *mut NameLinePair, rt::len(&raw const action_direct) as i32);
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_Inlining2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Inlining2() {
    CcTest::ctor(
        register_test_Inlining2.p(),
        Some(TestInlining2),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Inlining2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Inlining2.p());
}

pub const TestInlining2_min_samples: u32 = 4000;

pub const TestInlining2_min_ext_samples: u32 = 0;

pub static cross_script_source_a: rt::Global<*const i8> = rt::Global::new(c"\n\n\n\n\n\n    %NeverOptimizeFunction(action);\n    function action(n) {\n      var s = 0;\n      for (var i = 0; i < n; ++i) s += i*i*i;\n      return s;\n    }\n    function level1() {\n      const a = action(1);\n      const b = action(200);\n      const c = action(1);\n      return a + b + c;\n    }\n  ".as_ptr());

pub static cross_script_source_b: rt::Global<*const i8> = rt::Global::new(c"\n    %PrepareFunctionForOptimization(start);\n    %PrepareFunctionForOptimization(level1);\n    start(1);\n    start(1);\n    %OptimizeFunctionOnNextCall(start);\n    %OptimizeFunctionOnNextCall(level1);\n    start(1);\n    function start(n) {\n      while (--n)\n        level1();\n    };\n  ".as_ptr());

pub unsafe fn TestCrossScriptInliningCallerLineNumbers() {
    // Skip test if concurrent sparkplug is enabled. The test becomes flaky,
    // since it requires a precise trace.
    if (*v8_flags.p()).concurrent_sparkplug.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    CpuProfiler::UseDetailedSourcePositionsForProfiling(isolate);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let script_a = CompileWithOrigin(*cross_script_source_a.p(), c"script_a".as_ptr(), false);
    let script_b = CompileWithOrigin(*cross_script_source_b.p(), c"script_b".as_ptr(), false);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script_a),
        LocalContext::local(env),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script_b),
        LocalContext::local(env),
    ));
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::new_T_373::<Integer>(Integer::New(LocalContext::isolate(env), 10))];
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        TestCrossScriptInliningCallerLineNumbers_min_samples,
        TestCrossScriptInliningCallerLineNumbers_min_ext_samples,
        kCallerLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(c"script_b".as_ptr(), CpuProfileNode::GetScriptResourceNameStr(start_node)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"script_b\", start_node->GetScriptResourceNameStr())");
    let mut l19_a10: [NameLinePair; 2] = [
        NameLinePair { name: c"level1".as_ptr(), line_number: 11 },
        NameLinePair { name: c"action".as_ptr(), line_number: 15 },
    ];
    CheckBranch(start_node, &raw mut l19_a10 as *mut NameLinePair, rt::len(&raw const l19_a10) as i32);
    let level1_node = GetChild_Local_Context(LocalContext::local(env), start_node, c"level1".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(c"script_a".as_ptr(), CpuProfileNode::GetScriptResourceNameStr(level1_node)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"script_a\", level1_node->GetScriptResourceNameStr())");
    let action_node = GetChild_Local_Context(LocalContext::local(env), level1_node, c"action".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(c"script_a".as_ptr(), CpuProfileNode::GetScriptResourceNameStr(action_node)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"script_a\", action_node->GetScriptResourceNameStr())");
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_CrossScriptInliningCallerLineNumbers: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CrossScriptInliningCallerLineNumbers() {
    CcTest::ctor(
        register_test_CrossScriptInliningCallerLineNumbers.p(),
        Some(TestCrossScriptInliningCallerLineNumbers),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CrossScriptInliningCallerLineNumbers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CrossScriptInliningCallerLineNumbers.p());
}

pub const TestCrossScriptInliningCallerLineNumbers_min_samples: u32 = 1000;

pub const TestCrossScriptInliningCallerLineNumbers_min_ext_samples: u32 = 0;

pub static cross_script_source_c: rt::Global<*const i8> = rt::Global::new(c"\n    function level3() {\n      const a = action(1);\n      const b = action(100);\n      const c = action(1);\n      return a + b + c;\n    }\n    %NeverOptimizeFunction(action);\n    function action(n) {\n      CollectSample();\n      return n;\n    }\n  ".as_ptr());

pub static cross_script_source_d: rt::Global<*const i8> = rt::Global::new(
    c"\n    function level2() {\n      const p = level3();\n      const q = level3();\n      return p + q;\n    }\n  "
        .as_ptr(),
);

pub static cross_script_source_e: rt::Global<*const i8> =
    rt::Global::new(c"\n    function level1() {\n      return level2() + 1000;\n    }\n  ".as_ptr());

pub static cross_script_source_f: rt::Global<*const i8> = rt::Global::new(c"\n    %PrepareFunctionForOptimization(start);\n    %PrepareFunctionForOptimization(level1);\n    %PrepareFunctionForOptimization(level2);\n    %PrepareFunctionForOptimization(level3);\n    start(1);\n    start(1);\n    %OptimizeFunctionOnNextCall(start);\n    %OptimizeFunctionOnNextCall(level1);\n    %OptimizeFunctionOnNextCall(level2);\n    %OptimizeFunctionOnNextCall(level3);\n    start(1);\n    function start(n) {\n      while (--n)\n        level1();\n    };\n  ".as_ptr());

pub unsafe fn TestCrossScriptInliningCallerLineNumbers2() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    // Install CollectSample callback for more deterministic sampling.
    InstallCollectSampleFunction(LocalContext::local(env));
    let script_c = CompileWithOrigin(*cross_script_source_c.p(), c"script_c".as_ptr(), false);
    let script_d = CompileWithOrigin(*cross_script_source_d.p(), c"script_d".as_ptr(), false);
    let script_e = CompileWithOrigin(*cross_script_source_e.p(), c"script_e".as_ptr(), false);
    let script_f = CompileWithOrigin(*cross_script_source_f.p(), c"script_f".as_ptr(), false);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script_c),
        LocalContext::local(env),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script_d),
        LocalContext::local(env),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script_e),
        LocalContext::local(env),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script_f),
        LocalContext::local(env),
    ));
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::new_T_373::<Integer>(Integer::New(LocalContext::isolate(env), 10))];
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        TestCrossScriptInliningCallerLineNumbers2_min_samples,
        TestCrossScriptInliningCallerLineNumbers2_min_ext_samples,
        kCallerLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(c"script_f".as_ptr(), CpuProfileNode::GetScriptResourceNameStr(start_node)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"script_f\", start_node->GetScriptResourceNameStr())");
    let level1_node = GetChild_Local_Context(LocalContext::local(env), start_node, c"level1".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(c"script_e".as_ptr(), CpuProfileNode::GetScriptResourceNameStr(level1_node)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"script_e\", level1_node->GetScriptResourceNameStr())");
    let level2_node = GetChild_Local_Context(LocalContext::local(env), level1_node, c"level2".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(c"script_d".as_ptr(), CpuProfileNode::GetScriptResourceNameStr(level2_node)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"script_d\", level2_node->GetScriptResourceNameStr())");
    let level3_node = GetChild_Local_Context(LocalContext::local(env), level2_node, c"level3".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(c"script_c".as_ptr(), CpuProfileNode::GetScriptResourceNameStr(level3_node)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"script_c\", level3_node->GetScriptResourceNameStr())");
    let action_node = GetChild_Local_Context(LocalContext::local(env), level3_node, c"action".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        strcmp(c"script_c".as_ptr(), CpuProfileNode::GetScriptResourceNameStr(action_node)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"script_c\", action_node->GetScriptResourceNameStr())");
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_CrossScriptInliningCallerLineNumbers2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CrossScriptInliningCallerLineNumbers2() {
    CcTest::ctor(
        register_test_CrossScriptInliningCallerLineNumbers2.p(),
        Some(TestCrossScriptInliningCallerLineNumbers2),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CrossScriptInliningCallerLineNumbers2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CrossScriptInliningCallerLineNumbers2.p());
}

pub const TestCrossScriptInliningCallerLineNumbers2_min_samples: u32 = 0;

pub const TestCrossScriptInliningCallerLineNumbers2_min_ext_samples: u32 = 0;

/// [Top down]:
///     0   (root) #0 1
///     2    (program) #0 2
///     3    (idle) #0 3
pub unsafe fn TestIdleTime() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    let profile_name = v8_str(c"my_profile".as_ptr());
    CpuProfiler::StartProfiling(cpu_profiler, profile_name, false);
    let isolate = CcTest::i_isolate();
    let processor = crate::src::profiler::cpu_profiler::CpuProfiler::processor(
        cpu_profiler as *const crate::src::profiler::cpu_profiler::CpuProfiler,
    );
    ProfilerEventsProcessor::AddCurrentStack(
        processor,
        true,
        __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
    );
    Isolate::SetIdle(isolate, true);
    for _ in 0..3i32 {
        ProfilerEventsProcessor::AddCurrentStack(
            processor,
            true,
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
        );
    }
    Isolate::SetIdle(isolate, false);
    ProfilerEventsProcessor::AddCurrentStack(
        processor,
        true,
        __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
    );
    let profile = CpuProfiler::StopProfiling(cpu_profiler, profile_name);
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    // Dump collected profile to have a better diagnostic in case of failure.
    CpuProfile::Print(profile as *const CpuProfile);
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let program_node = GetChild_Local_Context(LocalContext::local(env), root, *CodeEntry_kProgramEntryName.p());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, CpuProfileNode::GetChildrenCount(program_node));
    rt::check!(_cmp, V8_Fatal, c"0 == program_node->GetChildrenCount()");
    let _cmp = CmpGEImpl_u32_u32(CpuProfileNode::GetHitCount(program_node), 1);
    rt::check!(_cmp, V8_Fatal, c"program_node->GetHitCount() >= 1u");
    let idle_node = GetChild_Local_Context(LocalContext::local(env), root, *CodeEntry_kIdleEntryName.p());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, CpuProfileNode::GetChildrenCount(idle_node));
    rt::check!(_cmp, V8_Fatal, c"0 == idle_node->GetChildrenCount()");
    let _cmp = CmpGEImpl_u32_u32(CpuProfileNode::GetHitCount(idle_node), 4);
    rt::check!(_cmp, V8_Fatal, c"idle_node->GetHitCount() >= 4u");
    crate::include::v8_profiler::CpuProfile::Delete(profile);
    CpuProfiler::Dispose(cpu_profiler);
}

pub static register_test_IdleTime: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IdleTime() {
    CcTest::ctor(
        register_test_IdleTime.p(),
        Some(TestIdleTime),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"IdleTime".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IdleTime.p());
}

pub unsafe fn CheckFunctionDetails(
    isolate: *mut crate::include::v8_isolate::Isolate,
    node: *const CpuProfileNode,
    name: *const i8,
    script_name: *const i8,
    is_shared_cross_origin: bool,
    script_id: i32,
    line: i32,
    column: i32,
    parent: *const CpuProfileNode,
) {
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(isolate);
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(name)) as *const Value,
            context,
            Local::<Value>::new_T_373::<String_>(CpuProfileNode::GetFunctionName(node))
        )),
        V8_Fatal,
        c"v8_str(name)->Equals(context, node->GetFunctionName()).FromJust()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(name, CpuProfileNode::GetFunctionNameStr(node)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(name, node->GetFunctionNameStr())");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<String_>::op_arrow(&v8_str(script_name)) as *const Value,
            context,
            Local::<Value>::new_T_373::<String_>(CpuProfileNode::GetScriptResourceName(node))
        )),
        V8_Fatal,
        c"v8_str(script_name) ->Equals(context, node->GetScriptResourceName()) .FromJust()"
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(script_name, CpuProfileNode::GetScriptResourceNameStr(node)));
    rt::check!(_cmp, V8_Fatal, c"0 == strcmp(script_name, node->GetScriptResourceNameStr())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(script_id, CpuProfileNode::GetScriptId(node));
    rt::check!(_cmp, V8_Fatal, c"script_id == node->GetScriptId()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(line, CpuProfileNode::GetLineNumber(node));
    rt::check!(_cmp, V8_Fatal, c"line == node->GetLineNumber()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(column, CpuProfileNode::GetColumnNumber(node));
    rt::check!(_cmp, V8_Fatal, c"column == node->GetColumnNumber()");
    let _cmp = base_CmpEQImpl_T_T_424_c3c0b::<CpuProfileNode>(parent, CpuProfileNode::GetParent(node));
    rt::check!(_cmp, V8_Fatal, c"parent == node->GetParent()");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(CpuProfileNode::kScript, CpuProfileNode::GetSourceType(node));
    rt::check!(_cmp, V8_Fatal, c"v8::CpuProfileNode::kScript == node->GetSourceType()");
}

pub unsafe fn TestFunctionDetails() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let _helper = rt::scoped(ProfilerHelper::new(env, kLazyLogging));
    let script_a = CompileWithOrigin(c"%NeverOptimizeFunction(foo);\n%NeverOptimizeFunction(bar);\n    function foo\n() { bar(); }\n function bar() { startProfiling(); }\n".as_ptr(), c"script_a".as_ptr(), false);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script_a), env));
    let script_b = CompileWithOrigin(
        c"%NeverOptimizeFunction(baz);\n\n   function baz() { foo(); }\n\n\nbaz();\nstopProfiling();\n".as_ptr(),
        c"script_b".as_ptr(),
        true,
    );
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script_b), env));
    let profile = *ProfilerExtension_last_profile.p() as *const crate::include::v8_profiler::CpuProfile;
    CpuProfile::Print(profile as *const CpuProfile);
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
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let _cmp = CmpEQImpl_71bf(CpuProfileNode::GetParent(root), std::ptr::null_mut::<rt::c_void>());
    rt::check!(_cmp, V8_Fatal, c"root->GetParent() == nullptr");
    let script = GetChild_Local_Context(env, root, rt::EMPTY.as_ptr());
    CheckFunctionDetails(
        CcTest::isolate(),
        script,
        rt::EMPTY.as_ptr(),
        c"script_b".as_ptr(),
        true,
        Script::ScriptId(Local::<Script>::op_arrow(&raw const script_b)),
        CpuProfileNode::kNoLineNumberInfo,
        CpuProfileNode::kNoColumnNumberInfo,
        root,
    );
    let baz = GetChild_Local_Context(env, script, c"baz".as_ptr());
    CheckFunctionDetails(
        CcTest::isolate(),
        baz,
        c"baz".as_ptr(),
        c"script_b".as_ptr(),
        true,
        Script::ScriptId(Local::<Script>::op_arrow(&raw const script_b)),
        3,
        16,
        script,
    );
    let foo = GetChild_Local_Context(env, baz, c"foo".as_ptr());
    CheckFunctionDetails(
        CcTest::isolate(),
        foo,
        c"foo".as_ptr(),
        c"script_a".as_ptr(),
        false,
        Script::ScriptId(Local::<Script>::op_arrow(&raw const script_a)),
        4,
        1,
        baz,
    );
    let bar = GetChild_Local_Context(env, foo, c"bar".as_ptr());
    CheckFunctionDetails(
        CcTest::isolate(),
        bar,
        c"bar".as_ptr(),
        c"script_a".as_ptr(),
        false,
        Script::ScriptId(Local::<Script>::op_arrow(&raw const script_a)),
        5,
        14,
        foo,
    );
}

pub static register_test_FunctionDetails: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FunctionDetails() {
    CcTest::ctor(
        register_test_FunctionDetails.p(),
        Some(TestFunctionDetails),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FunctionDetails".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_FunctionDetails.p());
}

pub unsafe fn TestFunctionDetailsInlining() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let _helper = rt::scoped(ProfilerHelper::new(env, kLazyLogging));
    // alpha is in a_script, beta in b_script. beta is
    // inlined in alpha, but it should be attributed to b_script.

    let script_b = CompileWithOrigin(c"function beta(k) {\n  let sum = 2;\n  for(let i = 0; i < k; i ++) {\n    sum += i;\n    sum = sum + 'a';\n  }\n  return sum;\n}\n\n".as_ptr(), c"script_b".as_ptr(), true);
    let script_a = CompileWithOrigin(c"function alpha(p) {\n  let res = beta(p);\n  res = res + res;\n  return res;\n}\nlet p = 2;\n\n\n// Warm up before profiling or the inlining doesn't happen.\n%PrepareFunctionForOptimization(alpha);\np = alpha(p);\np = alpha(p);\n%OptimizeFunctionOnNextCall(alpha);\np = alpha(p);\n\n\nstartProfiling();\nfor(let i = 0; i < 10000; i++) {\n  p = alpha(p);\n}\nstopProfiling();\n\n\n".as_ptr(), c"script_a".as_ptr(), false);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script_b), env));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script_a), env));
    let profile = *ProfilerExtension_last_profile.p() as *const crate::include::v8_profiler::CpuProfile;
    CpuProfile::Print(profile as *const CpuProfile);
    //   The tree should look like this:
    //  0  (root) 0 #1
    //  5    (program) 0 #6
    //  2     14 #2 script_a:0
    //    ;;; deopted at script_id: 14 position: 299 with reason 'Insufficient
    //    type feedback for call'.
    //  1      alpha 14 #4 script_a:1
    //  9        beta 13 #5 script_b:0
    //  0      startProfiling 0 #3

    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let _cmp = CmpEQImpl_71bf(CpuProfileNode::GetParent(root), std::ptr::null_mut::<rt::c_void>());
    rt::check!(_cmp, V8_Fatal, c"root->GetParent() == nullptr");
    let script = GetChild_Local_Context(env, root, rt::EMPTY.as_ptr());
    CheckFunctionDetails(
        CcTest::isolate(),
        script,
        rt::EMPTY.as_ptr(),
        c"script_a".as_ptr(),
        false,
        Script::ScriptId(Local::<Script>::op_arrow(&raw const script_a)),
        CpuProfileNode::kNoLineNumberInfo,
        CpuProfileNode::kNoColumnNumberInfo,
        root,
    );
    let alpha = FindChild_Local_Context(env, script, c"alpha".as_ptr());
    // Return early if profiling didn't sample alpha.
    if alpha.is_null() {
        return;
    }
    CheckFunctionDetails(
        CcTest::isolate(),
        alpha,
        c"alpha".as_ptr(),
        c"script_a".as_ptr(),
        false,
        Script::ScriptId(Local::<Script>::op_arrow(&raw const script_a)),
        1,
        15,
        script,
    );
    let beta = FindChild_Local_Context(env, alpha, c"beta".as_ptr());
    if beta.is_null() {
        return;
    }
    CheckFunctionDetails(
        CcTest::isolate(),
        beta,
        c"beta".as_ptr(),
        c"script_b".as_ptr(),
        true,
        Script::ScriptId(Local::<Script>::op_arrow(&raw const script_b)),
        1,
        14,
        alpha,
    );
}

pub static register_test_FunctionDetailsInlining: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FunctionDetailsInlining() {
    CcTest::ctor(
        register_test_FunctionDetailsInlining.p(),
        Some(TestFunctionDetailsInlining),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FunctionDetailsInlining".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_FunctionDetailsInlining.p());
}

pub static pre_profiling_osr_script: rt::Global<*const i8> = rt::Global::new(c"\n    const kMinIterationDurationMs = 1;\n    function whenPass(pass, optDuration) {\n      if (pass == 5) startProfiling();\n    }\n    function hot(optDuration, deoptDuration) {\n      %PrepareFunctionForOptimization(hot);\n      for (let pass = 0; pass <= optDuration + deoptDuration; pass++) {\n        const startTime = Date.now();\n        // Let a few passes go by to ensure we have enough feeback info\n        if (pass == 3) %OptimizeOsr();\n        // Force deoptimization. %DeoptimizeNow and %DeoptimizeFunction don't\n        // doptimize OSRs.\n        if (pass == optDuration) whenPass = () => {};\n        whenPass(pass, optDuration);\n        while (Date.now() - startTime < kMinIterationDurationMs) {\n          for (let j = 0; j < 1000; j++) {\n            x = Math.random() * j;\n          }\n        }\n      }\n    }\n    function notHot(optDuration, deoptDuration) {\n      hot(optDuration, deoptDuration);\n      stopProfiling()\n    }\n  ".as_ptr());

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

pub unsafe fn TestStartProfilingAfterOsr() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    CpuProfiler::SetSamplingInterval(ProfilerHelper::profiler(&raw mut helper), 100);
    CompileRun(*pre_profiling_osr_script.p());
    let function = GetFunction(env, c"notHot".as_ptr());
    let profiling_optimized_ms: i32 = 120;
    let profiling_deoptimized_ms: i32 = 40;
    let mut args: [Local<Value>; 2] = [
        Local::<Value>::new_T_373::<Integer>(Integer::New(CcTest::isolate(), profiling_optimized_ms)),
        Local::<Value>::new_T_373::<Integer>(Integer::New(CcTest::isolate(), profiling_deoptimized_ms)),
    ];
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const function),
        env,
        Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const env))),
        rt::len(&raw const args) as i32,
        &raw mut args as *mut Local<Value>,
    ));
    let profile = *ProfilerExtension_last_profile.p() as *const crate::include::v8_profiler::CpuProfile;
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    CpuProfile::Print(profile as *const CpuProfile);
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let notHotNode = GetChild_Local_Context(env, root, c"notHot".as_ptr());
    GetChild_Local_Context(env, notHotNode, c"hot".as_ptr());
    // If/when OSR sampling is fixed the following CHECK_GT could/should be
    // uncommented and the node = node line deleted.
    // CHECK_GT(hotNode->GetHitCount(), notHotNode->GetHitCount());
}

pub static register_test_StartProfilingAfterOsr: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StartProfilingAfterOsr() {
    CcTest::ctor(
        register_test_StartProfilingAfterOsr.p(),
        Some(TestStartProfilingAfterOsr),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"StartProfilingAfterOsr".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StartProfilingAfterOsr.p());
}

pub unsafe fn TestDontStopOnFinishedProfileDelete() {
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let profiler = CpuProfiler::New(CcTest::isolate(), kDebugNaming, kLazyLogging);
    let iprofiler = profiler as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    let outer = v8_str(c"outer".as_ptr());
    CpuProfiler::StartProfiling(profiler, outer, false);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    let inner = v8_str(c"inner".as_ptr());
    CpuProfiler::StartProfiling(profiler, inner, false);
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    let mut inner_profile = CpuProfiler::StopProfiling(profiler, inner);
    rt::check!(!inner_profile.is_null(), V8_Fatal, c"inner_profile");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"1 == iprofiler->GetProfilesCount()");
    crate::include::v8_profiler::CpuProfile::Delete(inner_profile);
    inner_profile = std::ptr::null_mut::<crate::include::v8_profiler::CpuProfile>();
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    let mut outer_profile = CpuProfiler::StopProfiling(profiler, outer);
    rt::check!(!outer_profile.is_null(), V8_Fatal, c"outer_profile");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(1, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"1 == iprofiler->GetProfilesCount()");
    crate::include::v8_profiler::CpuProfile::Delete(outer_profile);
    outer_profile = std::ptr::null_mut::<crate::include::v8_profiler::CpuProfile>();
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(0, crate::src::profiler::cpu_profiler::CpuProfiler::GetProfilesCount(iprofiler));
    rt::check!(_cmp, V8_Fatal, c"0 == iprofiler->GetProfilesCount()");
    CpuProfiler::Dispose(profiler);
}

pub static register_test_DontStopOnFinishedProfileDelete: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DontStopOnFinishedProfileDelete() {
    CcTest::ctor(
        register_test_DontStopOnFinishedProfileDelete.p(),
        Some(TestDontStopOnFinishedProfileDelete),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DontStopOnFinishedProfileDelete".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DontStopOnFinishedProfileDelete.p());
}

pub unsafe fn GetBranchDeoptReason(
    context: Local<Context>,
    iprofile: *mut CpuProfile,
    branch: *mut *const i8,
    length: i32,
) -> *const i8 {
    let profile = iprofile as *mut crate::include::v8_profiler::CpuProfile;
    let mut iopt_function = GetSimpleBranch(context, profile, branch, length);
    if vector_CpuProfileDeoptInfo::size(ProfileNode::deopt_infos(iopt_function)) == 0 {
        iopt_function = ProfileNode::parent(iopt_function);
    }
    let _cmp = CmpLEImpl_u32_usize(1, vector_CpuProfileDeoptInfo::size(ProfileNode::deopt_infos(iopt_function)));
    rt::check!(_cmp, V8_Fatal, c"1U <= iopt_function->deopt_infos().size()");
    (*vector_CpuProfileDeoptInfo::op_index_const(ProfileNode::deopt_infos(iopt_function), 0)).deopt_reason
}

/// deopt at top function
pub unsafe fn TestCollectDeoptEvents() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let iprofiler = ProfilerHelper::profiler(&raw mut helper) as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    for i in 0..3i32 {
        rt::local!(buffer, __Cr_array_b7f31<i8, 221>);
        SNPrintF(
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<221>(buffer),
            TestCollectDeoptEvents_opt_source.p() as *const i8,
            rt::va!(i, i),
        );
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                env,
                v8_str(__Cr_array_b7f31::<i8, 221>::data(buffer)),
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
            env,
        ));
    }
    let source: *const i8 = c"startProfiling();\n\n%PrepareFunctionForOptimization(opt_function0);\n\nopt_function0(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function0)\n\nopt_function0(1, 1);\n\nopt_function0(undefined, 1);\n\n%PrepareFunctionForOptimization(opt_function1);\n\nopt_function1(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function1)\n\nopt_function1(1, 1);\n\nopt_function1(NaN, 1);\n\n%PrepareFunctionForOptimization(opt_function2);\n\nopt_function2(1, 1);\n\n%OptimizeFunctionOnNextCall(opt_function2)\n\nopt_function2(1, 1);\n\nopt_function2(0, 1);\n\nstopProfiling();\n\n".as_ptr();
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            env,
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        env,
    ));
    let iprofile = crate::src::profiler::cpu_profiler::CpuProfiler::GetProfile(iprofiler, 0);
    CpuProfile::Print(iprofile);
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
            GetBranchDeoptReason(env, iprofile, &raw mut branch as *mut *const i8, rt::len(&raw const branch) as i32);
        if deopt_reason != reason(deoptimize_reason::kNotAHeapNumber)
            && deopt_reason != reason(deoptimize_reason::kNotASmi)
        {
            V8_Fatal(c"%s".as_ptr(), rt::va!(deopt_reason));
        }
    }
    {
        let mut branch: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"opt_function1".as_ptr(), c"opt_function1".as_ptr()];
        let deopt_reason =
            GetBranchDeoptReason(env, iprofile, &raw mut branch as *mut *const i8, rt::len(&raw const branch) as i32);
        if deopt_reason != reason(deoptimize_reason::kLostPrecisionOrNaN)
            && deopt_reason != reason(deoptimize_reason::kNotASmi)
        {
            V8_Fatal(c"%s".as_ptr(), rt::va!(deopt_reason));
        }
    }
    {
        let mut branch: [*const i8; 3] = [rt::EMPTY.as_ptr(), c"opt_function2".as_ptr(), c"opt_function2".as_ptr()];
        let deopt_reason =
            GetBranchDeoptReason(env, iprofile, &raw mut branch as *mut *const i8, rt::len(&raw const branch) as i32);
        if deopt_reason != reason(deoptimize_reason::kDivisionByZero)
            && deopt_reason != reason(deoptimize_reason::kNotInt32)
        {
            V8_Fatal(c"%s".as_ptr(), rt::va!(deopt_reason));
        }
    }
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteProfile(iprofiler, iprofile);
}

pub static register_test_CollectDeoptEvents: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CollectDeoptEvents() {
    CcTest::ctor(
        register_test_CollectDeoptEvents.p(),
        Some(TestCollectDeoptEvents),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CollectDeoptEvents".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CollectDeoptEvents.p());
}

pub static TestCollectDeoptEvents_opt_source: rt::Const<[i8; 121]> = rt::Const::new(rt::chars(b"function opt_function%d(value, depth) {\n  if (depth) return opt_function%d(value, depth - 1);\n\n  return  10 / value;\n}\n\n"));

pub unsafe fn TestSourceLocation() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let source: *const i8 = c"function CompareStatementWithThis() {\n  if (this === 1) {}\n}\n%PrepareFunctionForOptimization(CompareStatementWithThis);\nCompareStatementWithThis();\n%OptimizeFunctionOnNextCall(CompareStatementWithThis);\nCompareStatementWithThis();\n".as_ptr();
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            LocalContext::local(env),
            v8_str(source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        LocalContext::local(env),
    ));
}

pub static register_test_SourceLocation: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SourceLocation() {
    CcTest::ctor(
        register_test_SourceLocation.p(),
        Some(TestSourceLocation),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SourceLocation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SourceLocation.p());
}

pub static inlined_source: rt::Global<*const i8> =
    rt::Global::new(c"function opt_function(left, right) { var k = left*right; return k + 1; }\n".as_ptr());

//   0.........1.........2.........3.........4....*....5.........6......*..7

//   0.........1.........2.........3.........4....*....5.........6......*..7

/// deopt at the first level inlined function
pub unsafe fn TestDeoptAtFirstLevelInlinedSource() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let iprofiler = ProfilerHelper::profiler(&raw mut helper) as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    //   0.........1.........2.........3.........4.........5.........6.........7
    let source: *const i8 = c"function test(left, right) { return opt_function(left, right); }\n\nstartProfiling();\n\n%EnsureFeedbackVectorForFunction(opt_function);\n%PrepareFunctionForOptimization(test);\n\ntest(10, 10);\n\n%OptimizeFunctionOnNextCall(test)\n\ntest(10, 10);\n\ntest(undefined, 1e9);\n\nstopProfiling();\n\n".as_ptr();
    let inlined_script = v8_compile(*inlined_source.p());
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const inlined_script), env));
    let inlined_script_id = Script::ScriptId(Local::<Script>::op_arrow(&raw const inlined_script));
    let script = v8_compile(source);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), env));
    let script_id = Script::ScriptId(Local::<Script>::op_arrow(&raw const script));
    let iprofile = crate::src::profiler::cpu_profiler::CpuProfiler::GetProfile(iprofiler, 0);
    CpuProfile::Print(iprofile);
    // The expected profile output
    // [Top down]:
    // 0  (root) 0 #1
    // 10     30 #2
    // 1      test 30 #3
    // ;;; deopted at script_id: 29 position: 45 with reason 'not a
    // heap number'.
    // ;;;     Inline point: script_id 30 position: 36.
    // 4        opt_function 29 #4
    let profile = iprofile as *mut crate::include::v8_profiler::CpuProfile;
    let mut branch: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"test".as_ptr()];
    let itest_node =
        GetSimpleBranch(env, profile, &raw mut branch as *mut *const i8, rt::len(&raw const branch) as i32);
    let deopt_infos = ProfileNode::deopt_infos(itest_node);
    let _cmp = CmpEQImpl_usize(1, vector_CpuProfileDeoptInfo::size(deopt_infos));
    rt::check!(_cmp, V8_Fatal, c"1U == deopt_infos.size()");
    let info = vector_CpuProfileDeoptInfo::op_index_const(deopt_infos, 0);
    rt::check!(reason(deoptimize_reason::kNotASmi) == (*info).deopt_reason || reason(deoptimize_reason::kNotAHeapNumber) == (*info).deopt_reason, V8_Fatal, c"reason(i::DeoptimizeReason::kNotASmi) == info.deopt_reason || reason(i::DeoptimizeReason::kNotAHeapNumber) == info.deopt_reason");
    let _cmp = CmpEQImpl_usize(2, vector_CpuProfileDeoptFrame::size(&raw const (*info).stack));
    rt::check!(_cmp, V8_Fatal, c"2U == info.stack.size()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        inlined_script_id,
        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 0)).script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"inlined_script_id == info.stack[0].script_id");
    let _cmp = CmpLEImpl_i32_i32(
        dist_usize_usize(
            offset(*inlined_source.p(), c"*right".as_ptr()),
            (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 0)).position,
        ),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"dist(offset(inlined_source, \"*right\"), info.stack[0].position) <= 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        script_id,
        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 1)).script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"script_id == info.stack[1].script_id");
    let _cmp = CmpEQImpl_usize_usize(
        offset(source, c"opt_function(left,".as_ptr()),
        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 1)).position,
    );
    rt::check!(_cmp, V8_Fatal, c"offset(source, \"opt_function(left,\") == info.stack[1].position");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteProfile(iprofiler, iprofile);
}

pub static register_test_DeoptAtFirstLevelInlinedSource: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DeoptAtFirstLevelInlinedSource() {
    CcTest::ctor(
        register_test_DeoptAtFirstLevelInlinedSource.p(),
        Some(TestDeoptAtFirstLevelInlinedSource),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeoptAtFirstLevelInlinedSource".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DeoptAtFirstLevelInlinedSource.p());
}

/// deopt at the second level inlined function
pub unsafe fn TestDeoptAtSecondLevelInlinedSource() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let iprofiler = ProfilerHelper::profiler(&raw mut helper) as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    //   0.........1.........2.........3.........4.........5.........6.........7
    let source: *const i8 = c"function test2(left, right) { return opt_function(left, right); }\nfunction test1(left, right) { return test2(left, right); } \n\nstartProfiling();\n\n%EnsureFeedbackVectorForFunction(opt_function);\n%EnsureFeedbackVectorForFunction(test2);\n%PrepareFunctionForOptimization(test1);\n\ntest1(10, 10);\n\n%OptimizeFunctionOnNextCall(test1)\n\ntest1(10, 10);\n\ntest1(undefined, 1e9);\n\nstopProfiling();\n\n".as_ptr();
    let inlined_script = v8_compile(*inlined_source.p());
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const inlined_script), env));
    let inlined_script_id = Script::ScriptId(Local::<Script>::op_arrow(&raw const inlined_script));
    let script = v8_compile(source);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), env));
    let script_id = Script::ScriptId(Local::<Script>::op_arrow(&raw const script));
    let iprofile = crate::src::profiler::cpu_profiler::CpuProfiler::GetProfile(iprofiler, 0);
    CpuProfile::Print(iprofile);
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

    let profile = iprofile as *mut crate::include::v8_profiler::CpuProfile;
    let mut branch: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"test1".as_ptr()];
    let itest_node =
        GetSimpleBranch(env, profile, &raw mut branch as *mut *const i8, rt::len(&raw const branch) as i32);
    let deopt_infos = ProfileNode::deopt_infos(itest_node);
    let _cmp = CmpEQImpl_usize(1, vector_CpuProfileDeoptInfo::size(deopt_infos));
    rt::check!(_cmp, V8_Fatal, c"1U == deopt_infos.size()");
    rt::local!(info, CpuProfileDeoptInfo);
    CpuProfileDeoptInfo::ctor(info, vector_CpuProfileDeoptInfo::op_index_const(deopt_infos, 0));
    let _info = rt::guard(info);
    rt::check!(reason(deoptimize_reason::kNotASmi) == (*info).deopt_reason || reason(deoptimize_reason::kNotAHeapNumber) == (*info).deopt_reason, V8_Fatal, c"reason(i::DeoptimizeReason::kNotASmi) == info.deopt_reason || reason(i::DeoptimizeReason::kNotAHeapNumber) == info.deopt_reason");
    let _cmp = CmpEQImpl_usize(3, vector_CpuProfileDeoptFrame::size(&raw const (*info).stack));
    rt::check!(_cmp, V8_Fatal, c"3U == info.stack.size()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        inlined_script_id,
        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 0)).script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"inlined_script_id == info.stack[0].script_id");
    let _cmp = CmpLEImpl_i32_i32(
        dist_usize_usize(
            offset(*inlined_source.p(), c"*right".as_ptr()),
            (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 0)).position,
        ),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"dist(offset(inlined_source, \"*right\"), info.stack[0].position) <= 1");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        script_id,
        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 1)).script_id,
    );
    rt::check!(_cmp, V8_Fatal, c"script_id == info.stack[1].script_id");
    let _cmp = CmpEQImpl_usize_usize(
        offset(source, c"opt_function(left,".as_ptr()),
        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 1)).position,
    );
    rt::check!(_cmp, V8_Fatal, c"offset(source, \"opt_function(left,\") == info.stack[1].position");
    let _cmp = CmpEQImpl_usize_usize(
        offset(source, c"test2(left, right);".as_ptr()),
        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 2)).position,
    );
    rt::check!(_cmp, V8_Fatal, c"offset(source, \"test2(left, right);\") == info.stack[2].position");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteProfile(iprofiler, iprofile);
}

pub static register_test_DeoptAtSecondLevelInlinedSource: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DeoptAtSecondLevelInlinedSource() {
    CcTest::ctor(
        register_test_DeoptAtSecondLevelInlinedSource.p(),
        Some(TestDeoptAtSecondLevelInlinedSource),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeoptAtSecondLevelInlinedSource".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DeoptAtSecondLevelInlinedSource.p());
}

/// deopt in untracked function
pub unsafe fn TestDeoptUntrackedFunction() {
    if !Isolate::use_optimizer(CcTest::i_isolate()) {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let iprofiler = ProfilerHelper::profiler(&raw mut helper) as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    //   0.........1.........2.........3.........4.........5.........6.........7
    // profiler started after compilation.
    let source: *const i8 = c"function test(left, right) { return opt_function(left, right); }\n\n%EnsureFeedbackVectorForFunction(opt_function);%PrepareFunctionForOptimization(test);\n\ntest(10, 10);\n\n%OptimizeFunctionOnNextCall(test)\n\ntest(10, 10);\n\nstartProfiling();\n\ntest(undefined, 10);\n\nstopProfiling();\n\n".as_ptr();
    let inlined_script = v8_compile(*inlined_source.p());
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const inlined_script), env));
    let script = v8_compile(source);
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), env));
    let iprofile = crate::src::profiler::cpu_profiler::CpuProfiler::GetProfile(iprofiler, 0);
    CpuProfile::Print(iprofile);
    let profile = iprofile as *mut crate::include::v8_profiler::CpuProfile;
    let mut branch: [*const i8; 2] = [rt::EMPTY.as_ptr(), c"test".as_ptr()];
    let itest_node =
        GetSimpleBranch(env, profile, &raw mut branch as *mut *const i8, rt::len(&raw const branch) as i32);
    let _cmp = CmpEQImpl_usize(0, vector_CpuProfileDeoptInfo::size(ProfileNode::deopt_infos(itest_node)));
    rt::check!(_cmp, V8_Fatal, c"0U == itest_node->deopt_infos().size()");
    crate::src::profiler::cpu_profiler::CpuProfiler::DeleteProfile(iprofiler, iprofile);
}

pub static register_test_DeoptUntrackedFunction: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DeoptUntrackedFunction() {
    CcTest::ctor(
        register_test_DeoptUntrackedFunction.p(),
        Some(TestDeoptUntrackedFunction),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DeoptUntrackedFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DeoptUntrackedFunction.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileEventChecker {
    pub base: TraceWriter,
    pub result_json_: string,
    pub profile_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileEventChecker_vtable {
    pub destroy: unsafe fn(*mut CpuProfileEventChecker),
    pub delete: unsafe fn(*mut CpuProfileEventChecker),
    pub AppendTraceEvent: unsafe fn(*mut CpuProfileEventChecker, *mut TraceObject),
    pub Flush: unsafe fn(*mut CpuProfileEventChecker),
}

pub static CpuProfileEventChecker_VTABLE: rt::Const<(rt::VTable<CpuProfileEventChecker_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CpuProfileEventChecker_vtable {
            destroy: CpuProfileEventChecker::dtor,
            delete: |p0| unsafe {
                CpuProfileEventChecker::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AppendTraceEvent: CpuProfileEventChecker::AppendTraceEvent,
            Flush: CpuProfileEventChecker::Flush,
        },
    },));

impl CpuProfileEventChecker {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut TraceWriter) = TraceWriter::new();
        (*this).base.vptr = &raw const CpuProfileEventChecker_VTABLE.0.0.slots as *const rt::Table;
        string::ctor(&raw mut (*this).result_json_);
        (*this).profile_id_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CpuProfileEventChecker_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_dtor_8796b(&raw mut (*this).result_json_);
        TraceWriter::dtor(this as *mut TraceWriter);
    }

    #[inline]
    pub unsafe fn AppendTraceEvent(this: *mut Self, trace_event: *mut TraceObject) {
        if {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"Profile".as_ptr(), rt::zeroed!(allocator<i8>));
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), TraceObject::name(trace_event))
                && !op_eq_i8_char_traits_i8_allocator_i8(
                    {
                        string::ctor_0(t_2.p(), c"ProfileChunk".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    TraceObject::name(trace_event),
                )
        } {
            return;
        }
        rt::check!(
            (*this).profile_id_ == 0 || TraceObject::id(trace_event) == (*this).profile_id_,
            V8_Fatal,
            c"!profile_id_ || trace_event->id() == profile_id_"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, TraceObject::num_args(trace_event));
        rt::check!(_cmp, V8_Fatal, c"1 == trace_event->num_args()");
        let _cmp = base_CmpEQImpl_T_T_424_16181(8, *TraceObject::arg_types(trace_event).add(0));
        rt::check!(_cmp, V8_Fatal, c"(static_cast<unsigned char>(8)) == trace_event->arg_types()[0]");
        (*this).profile_id_ = TraceObject::id(trace_event);
        let arg = (*TraceObject::arg_convertables(trace_event).add(0)).get();
        string::op_add_assign_i8_ptr(
            &raw mut (*this).result_json_,
            if string::__Cr_empty_const_672c8(&raw const (*this).result_json_) {
                c"[".as_ptr()
            } else {
                c",\n".as_ptr()
            },
        );
        ((**(arg as *const *const ConvertableToTraceFormat_vtable)).AppendAsTraceFormat)(
            arg,
            &raw mut (*this).result_json_,
        );
    }

    #[inline]
    pub unsafe fn Flush(this: *mut Self) { string::op_add_assign_i8_ptr(&raw mut (*this).result_json_, c"]".as_ptr()); }

    #[inline]
    pub unsafe fn result_json(this: *const Self) -> *const string { &raw const (*this).result_json_ }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        string::clear(&raw mut (*this).result_json_);
        (*this).profile_id_ = 0;
    }
}

pub unsafe fn TestTracingCpuProfiler() {
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let this_1 = V8::GetCurrentPlatform();
    let tracing_controller =
        ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1) as *mut TracingController;
    let event_checker = rt::operator_new(size_of::<CpuProfileEventChecker>()) as *mut CpuProfileEventChecker;
    CpuProfileEventChecker::ctor(event_checker);
    let ring_buffer = TraceBuffer::CreateTraceBufferRingBuffer(1, event_checker as *mut TraceWriter);
    TracingController::Initialize(tracing_controller, ring_buffer);
    let mut result = false;
    let mut run_duration: i32 = 50;
    while !result {
        {
            let trace_config =
                rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
            TraceConfig::AddIncludedCategory(trace_config, c"disabled-by-default-v8.cpu_profiler".as_ptr());
            let mut test_code = rt::room!(string);
            {
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(
                    t_4.p(),
                    c"\n        function foo() {\n          let s = 0;\n          const endTime = Date.now() + "
                        .as_ptr(),
                    {
                        to_string_i32(t_5.p(), run_duration);
                        t_5.live()
                    },
                );
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut test_code, t_4.live(), c"\n          while (Date.now() < endTime) s += Math.cos(s);\n          return s;\n        }\n        foo();".as_ptr());
            }
            let _test_code = rt::guard(&raw mut test_code);
            TracingController::StartTracing(tracing_controller, trace_config);
            CompileRun(string::__Cr_c_str_const_e0295(&raw const test_code));
            TracingController::StopTracing(tracing_controller);
            rt::local!(profile_json, string);
            string::__Cr_ctor_string_ref_366d5(profile_json, CpuProfileEventChecker::result_json(event_checker));
            let _profile_json = rt::guard(profile_json);
            CpuProfileEventChecker::Reset(event_checker);
            let _cmp = CmpLTImpl_u32_usize(0, string::__Cr_length_const_f9999(profile_json));
            rt::check!(_cmp, V8_Fatal, c"0u < profile_json.length()");
            rt::printf(c"Profile JSON: %s\n".as_ptr(), rt::va!(string::__Cr_c_str_const_e0295(profile_json)));
            let mut profile_checker_code = rt::room!(string);
            {
                rt::temp!(t_6, string);
                op_add_i8_char_traits_i8_allocator_i8(t_6.p(), c"\n        function checkProfile(json) {\n          const profile_header = json[0];\n          if (typeof profile_header['startTime'] !== 'number')\n            return false;\n          if (profile_header.source !== 'Internal')\n            return false;\n          if (!json.every(event => event.source === 'Internal'))\n            return false;\n          return json.some(event => (event.lines || []).some(line => line)) &&\n              json.filter(e => e.cpuProfile && e.cpuProfile.nodes)\n              .some(e => e.cpuProfile.nodes\n                  .some(n => n.callFrame.codeType == \"JS\"));\n        }\n        checkProfile(".as_ptr(), profile_json);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut profile_checker_code,
                    t_6.live(),
                    c")".as_ptr(),
                );
            }
            let _profile_checker_code = rt::guard(&raw mut profile_checker_code);
            result = Value::IsTrue(Local::<Value>::op_arrow(&CompileRunChecked(
                CcTest::isolate(),
                string::__Cr_c_str_const_e0295(&raw const profile_checker_code),
            )));
        }
        run_duration = run_duration.wrapping_add(50);
    }
    let this_7 = V8::GetCurrentPlatform();
    TracingController::Initialize(
        ((**(this_7 as *const *const Platform_vtable)).GetTracingController)(this_7) as *mut TracingController,
        std::ptr::null_mut::<TraceBuffer>(),
    );
}

pub static register_test_TracingCpuProfiler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TracingCpuProfiler() {
    CcTest::ctor(
        register_test_TracingCpuProfiler.p(),
        Some(TestTracingCpuProfiler),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"TracingCpuProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TracingCpuProfiler.p());
}

pub unsafe fn TestCpuProfilingOptionsProfileSource() {
    {
        rt::local!(options, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            options,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kUnspecified,
        );
        let _options = rt::guard(options);
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            cpu_profile_source::kUnspecified,
            CpuProfilingOptions::profile_source(options),
        );
        rt::check!(_cmp, V8_Fatal, c"v8::CpuProfileSource::kUnspecified == options.profile_source()");
    }
    {
        rt::local!(options, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            options,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kInspector,
        );
        let _options_2 = rt::guard(options);
        let _cmp =
            base_CmpEQImpl_T_T_424_16181(cpu_profile_source::kInspector, CpuProfilingOptions::profile_source(options));
        rt::check!(_cmp, V8_Fatal, c"v8::CpuProfileSource::kInspector == options.profile_source()");
    }
    {
        rt::local!(options, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            options,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kSelfProfiling,
        );
        let _options_3 = rt::guard(options);
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            cpu_profile_source::kSelfProfiling,
            CpuProfilingOptions::profile_source(options),
        );
        rt::check!(_cmp, V8_Fatal, c"v8::CpuProfileSource::kSelfProfiling == options.profile_source()");
    }
    {
        rt::local!(options, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            options,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kInternal,
        );
        let _options_4 = rt::guard(options);
        let _cmp =
            base_CmpEQImpl_T_T_424_16181(cpu_profile_source::kInternal, CpuProfilingOptions::profile_source(options));
        rt::check!(_cmp, V8_Fatal, c"v8::CpuProfileSource::kInternal == options.profile_source()");
    }
}

pub static register_test_CpuProfilingOptionsProfileSource: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CpuProfilingOptionsProfileSource() {
    CcTest::ctor(
        register_test_CpuProfilingOptionsProfileSource.p(),
        Some(TestCpuProfilingOptionsProfileSource),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CpuProfilingOptionsProfileSource".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CpuProfilingOptionsProfileSource.p());
}

pub unsafe fn TestIssue763073() {
    let _allow_natives_syntax_scope = rt::scoped(TestIssue763073_AllowNativesSyntax::new());
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    // Create first closure, optimize it, and deoptimize it.
    // Create second closure, and optimize it. This will create another
    // optimized code object and put in the (shared) type feedback vector.
    CompileRun(c"function f() { return function g(x) { }; }var g = f();%PrepareFunctionForOptimization(g);\ng(1);%OptimizeFunctionOnNextCall(g);g(1);%DeoptimizeFunction(g);var h = f();%PrepareFunctionForOptimization(h);\nh(1);%OptimizeFunctionOnNextCall(h);h(1);".as_ptr());
    // Start profiling.
    let cpu_profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    let profile_name = v8_str(c"test".as_ptr());
    // Here we test that the heap iteration upon profiling start is not
    // confused by having a deoptimized code object for a closure while
    // having a different optimized code object in the type feedback vector.
    CpuProfiler::StartProfiling(cpu_profiler, profile_name, false);
    let p = CpuProfiler::StopProfiling(cpu_profiler, profile_name);
    crate::include::v8_profiler::CpuProfile::Delete(p);
    CpuProfiler::Dispose(cpu_profiler);
}

pub static register_test_Issue763073: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Issue763073() {
    CcTest::ctor(
        register_test_Issue763073.p(),
        Some(TestIssue763073),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Issue763073".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Issue763073.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestIssue763073_AllowNativesSyntax {
    pub allow_natives_syntax_: bool,
    pub trace_deopt_: bool,
}

impl rt::Destroy for TestIssue763073_AllowNativesSyntax {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestIssue763073_AllowNativesSyntax) { TestIssue763073_AllowNativesSyntax::dtor(this) }
}

impl TestIssue763073_AllowNativesSyntax {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            allow_natives_syntax_: (*v8_flags.p()).allow_natives_syntax.to_bool(),
            trace_deopt_: (*v8_flags.p()).trace_deopt.to_bool(),
        };
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).trace_deopt, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, (*this).allow_natives_syntax_);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).trace_deopt, (*this).trace_deopt_);
    }
}

pub static js_collect_sample_api_source: rt::Global<*const i8> =
    rt::Global::new(c"%NeverOptimizeFunction(start);\nfunction start() {\n  CollectSample();\n}".as_ptr());

pub unsafe fn TestStaticCollectSampleAPI() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*js_collect_sample_api_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let start_node = GetChild_Local_Context(LocalContext::local(env), root, c"start".as_ptr());
    GetChild_Local_Context(LocalContext::local(env), start_node, c"CollectSample".as_ptr());
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_StaticCollectSampleAPI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StaticCollectSampleAPI() {
    CcTest::ctor(
        register_test_StaticCollectSampleAPI.p(),
        Some(TestStaticCollectSampleAPI),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"StaticCollectSampleAPI".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StaticCollectSampleAPI.p());
}

pub unsafe fn TestCodeEntriesMemoryLeak() {
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    rt::local!(source, string);
    string::ctor_0(source, c"function start() {}\n".as_ptr(), rt::zeroed!(allocator<i8>));
    let _source = rt::guard(source);
    for i in 0..1000i32 {
        {
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_8, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_9, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_4.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_5.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                                        t_6.p(),
                                                        c"function foo".as_ptr(),
                                                        {
                                                            to_string_i32(t_7.p(), i);
                                                            t_7.live()
                                                        },
                                                    );
                                                    t_6.live()
                                                },
                                                c"() { return ".as_ptr(),
                                            );
                                            t_5.live()
                                        },
                                        {
                                            to_string_i32(t_8.p(), i);
                                            t_8.live()
                                        },
                                    );
                                    t_4.live()
                                },
                                c"; }\nfoo".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            to_string_i32(t_9.p(), i);
                            t_9.live()
                        },
                    );
                    t_2.live()
                },
                c"();\n".as_ptr(),
            );
            string::op_add_assign_string_ref(source, t_1.live());
        }
    }
    CompileRun(string::__Cr_c_str_const_e0295(source));
    let function = GetFunction(env, c"start".as_ptr());
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    for _ in 0..100i32 {
        let profile = ProfilerHelper::Run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            Local::<Context>::new(),
            None,
        );
        crate::include::v8_profiler::CpuProfile::Delete(profile);
    }
    let profiler = ProfilerHelper::profiler(&raw mut helper) as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    rt::check!(
        crate::src::profiler::cpu_profiler::CpuProfiler::profiler_listener_for_test(profiler).is_null(),
        V8_Fatal,
        c"!profiler->profiler_listener_for_test()"
    );
}

pub static register_test_CodeEntriesMemoryLeak: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CodeEntriesMemoryLeak() {
    CcTest::ctor(
        register_test_CodeEntriesMemoryLeak.p(),
        Some(TestCodeEntriesMemoryLeak),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CodeEntriesMemoryLeak".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CodeEntriesMemoryLeak.p());
}

pub unsafe fn TestNativeFrameStackTrace() {
    // A test for issue https://crbug.com/768540
    // When a sample lands in a native function which has not EXIT frame
    // stack frame iterator used to bail out and produce an empty stack trace.
    // The source code below makes v8 call the
    // v8::internal::StringTable::TryStringToIndexOrLookupExisting native function
    // without producing an EXIT frame.
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(CcTest::isolate()));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    let source: *const i8 = c"\n      function jsFunction() {\n        var s = {};\n        for (var i = 0; i < 1e4; ++i) {\n          for (var j = 0; j < 100; j++) {\n            s['item' + j] = 'alph';\n          }\n        }\n      }".as_ptr();
    CompileRun(source);
    let function = GetFunction(env, c"jsFunction".as_ptr());
    let mut helper = ProfilerHelper::new(env, kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    // Count the fraction of samples landing in 'jsFunction' (valid stack)
    // vs '(program)' (no stack captured).
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let js_function = FindChild(root, c"jsFunction".as_ptr());
    let program = FindChild(root, c"(program)".as_ptr());
    if !program.is_null() {
        let js_function_samples = TotalHitCount(js_function);
        let program_samples = TotalHitCount(program);
        let valid_samples_ratio: f64 =
            1.0 * js_function_samples as f64 / js_function_samples.wrapping_add(program_samples) as f64;
        PrintF(c"Ratio: %f\n".as_ptr(), rt::va!(valid_samples_ratio));
        // TODO(alph): Investigate other causes of dropped frames. The ratio
        // should be close to 99%.
        let _cmp = CmpGEImpl_f64_f64(valid_samples_ratio, 0.3);
        rt::check!(_cmp, V8_Fatal, c"valid_samples_ratio >= 0.3");
    }
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_NativeFrameStackTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NativeFrameStackTrace() {
    CcTest::ctor(
        register_test_NativeFrameStackTrace.p(),
        Some(TestNativeFrameStackTrace),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NativeFrameStackTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NativeFrameStackTrace.p());
}

pub unsafe fn TestSourcePositionTable() {
    let mut info = SourcePositionTable::new();
    let _info = rt::guard(&raw mut info);
    // Newly created tables should return NoLineNumberInfo for any lookup.
    let no_info = CpuProfileNode::kNoLineNumberInfo;
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, i32::MIN));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(std::numeric_limits<int>::min())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 0));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(0)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        SourcePosition::kNotInlined,
        SourcePositionTable::GetInliningId(&raw const info, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"SourcePosition::kNotInlined == info.GetInliningId(0)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 1));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(1)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 9));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(9)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 10));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(10)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 11));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(11)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 19));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(19)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 20));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(20)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 21));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(21)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, 100));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(100)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        SourcePosition::kNotInlined,
        SourcePositionTable::GetInliningId(&raw const info, 100),
    );
    rt::check!(_cmp, V8_Fatal, c"SourcePosition::kNotInlined == info.GetInliningId(100)");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(no_info, SourcePositionTable::GetSourceLineNumber(&raw const info, i32::MAX));
    rt::check!(_cmp, V8_Fatal, c"no_info == info.GetSourceLineNumber(std::numeric_limits<int>::max())");
    SourcePositionTable::SetPosition(
        &raw mut info,
        10,
        LineAndColumn { line: 1, column: 0 },
        SourcePosition::kNotInlined,
    );
    SourcePositionTable::SetPosition(
        &raw mut info,
        20,
        LineAndColumn { line: 2, column: 0 },
        SourcePosition::kNotInlined,
    );
    // The only valid return values are 1 or 2 - every pc maps to a line
    // number.
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, SourcePositionTable::GetSourceLineNumber(&raw const info, i32::MIN));
    rt::check!(_cmp, V8_Fatal, c"1 == info.GetSourceLineNumber(std::numeric_limits<int>::min())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, SourcePositionTable::GetSourceLineNumber(&raw const info, 0));
    rt::check!(_cmp, V8_Fatal, c"1 == info.GetSourceLineNumber(0)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, SourcePositionTable::GetSourceLineNumber(&raw const info, 1));
    rt::check!(_cmp, V8_Fatal, c"1 == info.GetSourceLineNumber(1)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, SourcePositionTable::GetSourceLineNumber(&raw const info, 9));
    rt::check!(_cmp, V8_Fatal, c"1 == info.GetSourceLineNumber(9)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, SourcePositionTable::GetSourceLineNumber(&raw const info, 10));
    rt::check!(_cmp, V8_Fatal, c"1 == info.GetSourceLineNumber(10)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, SourcePositionTable::GetSourceLineNumber(&raw const info, 11));
    rt::check!(_cmp, V8_Fatal, c"1 == info.GetSourceLineNumber(11)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, SourcePositionTable::GetSourceLineNumber(&raw const info, 19));
    rt::check!(_cmp, V8_Fatal, c"1 == info.GetSourceLineNumber(19)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, SourcePositionTable::GetSourceLineNumber(&raw const info, 20));
    rt::check!(_cmp, V8_Fatal, c"1 == info.GetSourceLineNumber(20)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, SourcePositionTable::GetSourceLineNumber(&raw const info, 21));
    rt::check!(_cmp, V8_Fatal, c"2 == info.GetSourceLineNumber(21)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, SourcePositionTable::GetSourceLineNumber(&raw const info, 100));
    rt::check!(_cmp, V8_Fatal, c"2 == info.GetSourceLineNumber(100)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, SourcePositionTable::GetSourceLineNumber(&raw const info, i32::MAX));
    rt::check!(_cmp, V8_Fatal, c"2 == info.GetSourceLineNumber(std::numeric_limits<int>::max())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        SourcePosition::kNotInlined,
        SourcePositionTable::GetInliningId(&raw const info, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"SourcePosition::kNotInlined == info.GetInliningId(0)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        SourcePosition::kNotInlined,
        SourcePositionTable::GetInliningId(&raw const info, 100),
    );
    rt::check!(_cmp, V8_Fatal, c"SourcePosition::kNotInlined == info.GetInliningId(100)");
    // Test SetPosition behavior.
    SourcePositionTable::SetPosition(&raw mut info, 25, LineAndColumn { line: 3, column: 0 }, 0);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, SourcePositionTable::GetSourceLineNumber(&raw const info, 21));
    rt::check!(_cmp, V8_Fatal, c"2 == info.GetSourceLineNumber(21)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, SourcePositionTable::GetSourceLineNumber(&raw const info, 100));
    rt::check!(_cmp, V8_Fatal, c"3 == info.GetSourceLineNumber(100)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, SourcePositionTable::GetSourceLineNumber(&raw const info, i32::MAX));
    rt::check!(_cmp, V8_Fatal, c"3 == info.GetSourceLineNumber(std::numeric_limits<int>::max())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        SourcePosition::kNotInlined,
        SourcePositionTable::GetInliningId(&raw const info, 21),
    );
    rt::check!(_cmp, V8_Fatal, c"SourcePosition::kNotInlined == info.GetInliningId(21)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, SourcePositionTable::GetInliningId(&raw const info, 100));
    rt::check!(_cmp, V8_Fatal, c"0 == info.GetInliningId(100)");
    // Test that subsequent SetPosition calls with the same pc_offset are ignored.
    SourcePositionTable::SetPosition(
        &raw mut info,
        25,
        LineAndColumn { line: 4, column: 0 },
        SourcePosition::kNotInlined,
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, SourcePositionTable::GetSourceLineNumber(&raw const info, 21));
    rt::check!(_cmp, V8_Fatal, c"2 == info.GetSourceLineNumber(21)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, SourcePositionTable::GetSourceLineNumber(&raw const info, 100));
    rt::check!(_cmp, V8_Fatal, c"3 == info.GetSourceLineNumber(100)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(3, SourcePositionTable::GetSourceLineNumber(&raw const info, i32::MAX));
    rt::check!(_cmp, V8_Fatal, c"3 == info.GetSourceLineNumber(std::numeric_limits<int>::max())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        SourcePosition::kNotInlined,
        SourcePositionTable::GetInliningId(&raw const info, 21),
    );
    rt::check!(_cmp, V8_Fatal, c"SourcePosition::kNotInlined == info.GetInliningId(21)");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, SourcePositionTable::GetInliningId(&raw const info, 100));
    rt::check!(_cmp, V8_Fatal, c"0 == info.GetInliningId(100)");
}

pub static register_test_SourcePositionTable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SourcePositionTable() {
    CcTest::ctor(
        register_test_SourcePositionTable.p(),
        Some(TestSourcePositionTable),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SourcePositionTable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SourcePositionTable.p());
}

pub unsafe fn TestMultipleProfilers() {
    let p_1 = rt::operator_new(size_of::<crate::src::profiler::cpu_profiler::CpuProfiler>())
        as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(p_1, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut profiler1 = unique_ptr_CpuProfiler::new_165(p_1);
    let _profiler1 = rt::guard(&raw mut profiler1);
    let p_2 = rt::operator_new(size_of::<crate::src::profiler::cpu_profiler::CpuProfiler>())
        as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(p_2, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut profiler2 = unique_ptr_CpuProfiler::new_165(p_2);
    let _profiler2 = rt::guard(&raw mut profiler2);
    {
        rt::temp!(t_3, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler1.op_arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_3.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_3.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    {
        rt::temp!(t_4, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler2.op_arrow(),
            c"2".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_4.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_4.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler1.op_arrow(), c"1".as_ptr());
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler2.op_arrow(), c"2".as_ptr());
}

pub static register_test_MultipleProfilers: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_MultipleProfilers() {
    CcTest::ctor(
        register_test_MultipleProfilers.p(),
        Some(TestMultipleProfilers),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MultipleProfilers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_MultipleProfilers.p());
}

/// Tests that logged CodeCreateEvent calls do not crash a reused CpuProfiler.
/// crbug.com/929928
pub unsafe fn TestCrashReusedProfiler() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let p_1 = rt::operator_new(size_of::<crate::src::profiler::cpu_profiler::CpuProfiler>())
        as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(p_1, isolate, kDebugNaming, kLazyLogging);
    let mut profiler = unique_ptr_CpuProfiler::new_165(p_1);
    let _profiler = rt::guard(&raw mut profiler);
    {
        rt::temp!(t_2, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_2.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_2.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler.op_arrow(), c"1".as_ptr());
    {
        rt::temp!(t_3, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            c"2".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_3.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_3.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    CreateCode(isolate, env);
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler.op_arrow(), c"2".as_ptr());
}

pub static register_test_CrashReusedProfiler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CrashReusedProfiler() {
    CcTest::ctor(
        register_test_CrashReusedProfiler.p(),
        Some(TestCrashReusedProfiler),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CrashReusedProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CrashReusedProfiler.p());
}

/// Tests that samples from different profilers on the same isolate do not leak
/// samples to each other. See crbug.com/v8/8835.
pub unsafe fn TestMultipleProfilersSampleIndependently() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Create two profilers- one slow ticking one, and one fast ticking one.
    // Ensure that the slow ticking profiler does not receive samples from the
    // fast ticking one.
    let p_1 = rt::operator_new(size_of::<crate::src::profiler::cpu_profiler::CpuProfiler>())
        as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(p_1, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut slow_profiler = unique_ptr_CpuProfiler::new_165(p_1);
    let _slow_profiler = rt::guard(&raw mut slow_profiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::set_sampling_interval(
        slow_profiler.op_arrow(),
        TimeDelta::FromSeconds(1),
    );
    {
        rt::temp!(t_2, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            slow_profiler.op_arrow(),
            c"1".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_2.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_2.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    CompileRun(c"\n    function start() {\n      let val = 1;\n      for (let i = 0; i < 10e3; i++) {\n        val = (val * 2) % 3;\n      }\n      return val;\n    }\n  ".as_ptr());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let slow_profile =
        crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(slow_profiler.op_arrow(), c"1".as_ptr());
    let _cmp = CmpGTImpl_i32_i32(
        crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile),
        CpuProfile::samples_count(slow_profile),
    );
    rt::check!(_cmp, V8_Fatal, c"profile->GetSamplesCount() > slow_profile->samples_count()");
}

pub static register_test_MultipleProfilersSampleIndependently: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_MultipleProfilersSampleIndependently() {
    CcTest::ctor(
        register_test_MultipleProfilersSampleIndependently.p(),
        Some(TestMultipleProfilersSampleIndependently),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MultipleProfilersSampleIndependently".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_MultipleProfilersSampleIndependently.p());
}

pub unsafe fn ProfileSomeCode(isolate: *mut crate::include::v8_isolate::Isolate) {
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    rt::local!(context, LocalContext);
    LocalContext::ctor_Isolate_ptr(
        context,
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _context = rt::guard(context);
    let profiler = CpuProfiler::New(isolate, kDebugNaming, kLazyLogging);
    let profile_name = v8_str(c"1".as_ptr());
    CpuProfiler::StartProfiling(profiler, profile_name, false);
    let source: *const i8 = c"\n      function foo() {\n        var x = 0;\n        for (var i = 0; i < 1e3; i++) {\n          for (var j = 0; j < 1e3; j++) {\n            x = i * j;\n          }\n        }\n        return x;\n      }\n      foo();\n    ".as_ptr();
    CompileRun(source);
    CpuProfiler::StopProfiling(profiler, profile_name);
    CpuProfiler::Dispose(profiler);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateThread {
    pub base: SandboxableThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateThread_vtable {
    pub destroy: unsafe fn(*mut IsolateThread),
    pub delete: unsafe fn(*mut IsolateThread),
    pub Run: unsafe fn(*mut IsolateThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut IsolateThread),
    pub Dispatch: unsafe fn(*mut IsolateThread),
}

impl rt::Destroy for IsolateThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateThread) { IsolateThread::dtor(this) }
}

pub static IsolateThread_VTABLE: rt::Const<(rt::VTable<IsolateThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateThread_vtable {
        destroy: IsolateThread::dtor,
        delete: |p0| unsafe {
            IsolateThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: IsolateThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl IsolateThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxableThread::dtor(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32(c"IsolateThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const IsolateThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = crate::include::v8_isolate::Isolate::New(create_params);
        ProfileSomeCode(isolate);
        crate::include::v8_isolate::Isolate::Dispose(isolate);
    }
}

/// Checking for crashes and TSAN issues with multiple isolates profiling.
pub unsafe fn TestMultipleIsolates() {
    rt::local!(thread1, IsolateThread);
    IsolateThread::ctor(thread1);
    let _thread1 = rt::guard(thread1);
    rt::local!(thread2, IsolateThread);
    IsolateThread::ctor(thread2);
    let _thread2 = rt::guard(thread2);
    rt::check!(Thread::Start(&raw mut (*thread1).base.base), V8_Fatal, c"thread1.Start()");
    rt::check!(Thread::Start(&raw mut (*thread2).base.base), V8_Fatal, c"thread2.Start()");
    Thread::Join(&raw mut (*thread1).base.base);
    Thread::Join(&raw mut (*thread2).base.base);
}

pub static register_test_MultipleIsolates: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_MultipleIsolates() {
    CcTest::ctor(
        register_test_MultipleIsolates.p(),
        Some(TestMultipleIsolates),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MultipleIsolates".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_MultipleIsolates.p());
}

/// Varying called function frame sizes increases the chance of something going
/// wrong if sampling an unlocked frame. We also prevent optimization to prevent
/// inlining so each function call has its own frame.
pub static varying_frame_size_script: rt::Global<*const i8> = rt::Global::new(c"\n    %NeverOptimizeFunction(maybeYield0);\n    %NeverOptimizeFunction(maybeYield1);\n    %NeverOptimizeFunction(maybeYield2);\n    %NeverOptimizeFunction(bar);\n    %NeverOptimizeFunction(foo);\n    function maybeYield0(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    function maybeYield1(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    function maybeYield2(n) {\n      YieldIsolate(Math.random() > yieldLimit);\n    }\n    maybeYield = [maybeYield0 ,maybeYield1, maybeYield2];\n    function bar(threadNumber, a, b, c, d) {\n      maybeYield[threadNumber](Math.random());\n      return a.length + b.length + c.length + d.length;\n    }\n    function foo(timeLimit, yieldProbability, threadNumber) {\n      yieldLimit = 1 - yieldProbability;\n      const startTime = Date.now();\n      for (let i = 0; i < 1e6; i++) {\n        maybeYield[threadNumber](1);\n        bar(threadNumber, \"Hickory\", \"Dickory\", \"Doc\", \"Mouse\");\n        YieldIsolate(Math.random() > 0.999);\n        if ((Date.now() - startTime) > timeLimit) break;\n      }\n    }\n  ".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnlockingThread {
    pub base: SandboxableThread,
    pub env_: Persistent<Context>,
    pub threadNumber_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnlockingThread_vtable {
    pub destroy: unsafe fn(*mut UnlockingThread),
    pub delete: unsafe fn(*mut UnlockingThread),
    pub Run: unsafe fn(*mut UnlockingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut UnlockingThread),
    pub Dispatch: unsafe fn(*mut UnlockingThread),
}

impl rt::Destroy for UnlockingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnlockingThread) { UnlockingThread::dtor(this) }
}

pub static UnlockingThread_VTABLE: rt::Const<(rt::VTable<UnlockingThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnlockingThread_vtable {
        destroy: UnlockingThread::dtor,
        delete: |p0| unsafe {
            UnlockingThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: UnlockingThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl UnlockingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const UnlockingThread_VTABLE.0.0.slots as *const rt::Table;
        Persistent::<Context>::dtor(&raw mut (*this).env_);
        SandboxableThread::dtor(this as *mut SandboxableThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, env: Local<Context>, threadNumber: i32) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32(c"UnlockingThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const UnlockingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).env_ = Persistent::<Context>::new_Isolate_ptr(CcTest::isolate(), env);
        (*this).threadNumber_ = threadNumber;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let isolate = CcTest::isolate();
        rt::local!(locker, Locker);
        Locker::ctor(locker, isolate);
        let _locker = rt::guard(locker);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        let env = Local::<Context>::v8_New_Isolate_ptr_T_4951b(isolate, &raw const (*this).env_.base);
        Self::Profile(env, (*this).threadNumber_);
    }

    #[inline]
    pub unsafe fn Profile(env: Local<Context>, threadNumber: i32) {
        let _cmp = CmpLTImpl_i32_i32(threadNumber, Self::maxThreads_);
        rt::check!(_cmp, V8_Fatal, c"threadNumber < maxThreads_");
        let isolate = CcTest::isolate();
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, env);
        let _context_scope = rt::guard(context_scope);
        let profiler = CpuProfiler::New(isolate, kDebugNaming, kLazyLogging);
        CpuProfiler::SetSamplingInterval(profiler, 200);
        let profile_name = v8_str(c"1".as_ptr());
        CpuProfiler::StartProfiling(profiler, profile_name, false);
        let time_limit: i32 = 200;
        let yield_probability: f64 = 0.001;
        let mut args: [Local<Value>; 3] = [
            Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, time_limit)),
            Local::<Value>::new_T_373::<Number>(Number::New(isolate, yield_probability)),
            Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, threadNumber)),
        ];
        let function = GetFunction(env, c"foo".as_ptr());
        MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const function),
            env,
            Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&raw const env))),
            rt::len(&raw const args) as i32,
            &raw mut args as *mut Local<Value>,
        ));
        let profile =
            CpuProfiler::StopProfiling(profiler, profile_name) as *const crate::include::v8_profiler::CpuProfile;
        let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
        for number in 0..Self::maxThreads_ {
            let mut maybeYield = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut maybeYield, c"maybeYield".as_ptr(), {
                    to_string_i32(t_1.p(), number);
                    t_1.live()
                });
            }
            let _maybeYield = rt::guard(&raw mut maybeYield);
            let hit_count = TotalHitCount_string_ref(root, &raw const maybeYield);
            if hit_count != 0 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(number, threadNumber);
                rt::check!(_cmp, V8_Fatal, c"number == threadNumber");
            }
        }
        CpuProfiler::Dispose(profiler);
    }

    pub const maxThreads_: i32 = 3;
}

/// Checking for crashes with multiple thread/single Isolate profiling.
pub unsafe fn TestMultipleThreadsSingleIsolate() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    let isolate = CcTest::isolate();
    rt::local!(locker, Locker);
    Locker::ctor(locker, isolate);
    let _locker = rt::guard(locker);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    let env = CcTest::NewContext_initializer_list_CcTestExtensionId(
        initializer_list::<u32> {
            __begin_: &[PROFILER_EXTENSION_ID] as *const [CcTestExtensionId; 1] as *const CcTestExtensionId,
            __size_: 1,
        },
        CcTest::isolate(),
    );
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, env);
    let _context_scope = rt::guard(context_scope);
    CcTest::AddGlobalFunction(
        env,
        c"YieldIsolate".as_ptr(),
        TestMultipleThreadsSingleIsolate_Lambda::to_fn(&TestMultipleThreadsSingleIsolate_Lambda { _empty: 0 }),
    );
    CompileRun(*varying_frame_size_script.p());
    rt::local!(thread1, UnlockingThread);
    UnlockingThread::ctor(thread1, env, 1);
    let _thread1 = rt::guard(thread1);
    rt::local!(thread2, UnlockingThread);
    UnlockingThread::ctor(thread2, env, 2);
    let _thread2 = rt::guard(thread2);
    rt::check!(Thread::Start(&raw mut (*thread1).base.base), V8_Fatal, c"thread1.Start()");
    rt::check!(Thread::Start(&raw mut (*thread2).base.base), V8_Fatal, c"thread2.Start()");
    // For good measure, profile on our own thread
    UnlockingThread::Profile(env, 0);
    crate::include::v8_isolate::Isolate::Exit(isolate);
    {
        rt::local!(unlocker, Unlocker);
        Unlocker::ctor(unlocker, isolate);
        let _unlocker = rt::guard(unlocker);
        Thread::Join(&raw mut (*thread1).base.base);
        Thread::Join(&raw mut (*thread2).base.base);
    }
    crate::include::v8_isolate::Isolate::Enter(isolate);
}

pub static register_test_MultipleThreadsSingleIsolate: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_MultipleThreadsSingleIsolate() {
    CcTest::ctor(
        register_test_MultipleThreadsSingleIsolate.p(),
        Some(TestMultipleThreadsSingleIsolate),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MultipleThreadsSingleIsolate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_MultipleThreadsSingleIsolate.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMultipleThreadsSingleIsolate_Lambda {
    pub _empty: u8,
}

impl TestMultipleThreadsSingleIsolate_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if !Value::IsTrue(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            return;
        }
        crate::include::v8_isolate::Isolate::Exit(isolate);
        {
            rt::local!(unlocker, Unlocker);
            Unlocker::ctor(unlocker, isolate);
            let _unlocker = rt::guard(unlocker);
            OS::Sleep(TimeDelta::FromMilliseconds(1));
        }
        crate::include::v8_isolate::Isolate::Enter(isolate);
    }
}

/// Tests that StopProfiling doesn't wait for the next sample tick in order to
/// stop, but rather exits early before a given wait threshold.
pub unsafe fn TestFastStopProfiling() {
    let p_1 = rt::operator_new(size_of::<crate::src::profiler::cpu_profiler::CpuProfiler>())
        as *mut crate::src::profiler::cpu_profiler::CpuProfiler;
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(p_1, CcTest::i_isolate(), kDebugNaming, kLazyLogging);
    let mut profiler = unique_ptr_CpuProfiler::new_165(p_1);
    let _profiler = rt::guard(&raw mut profiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::set_sampling_interval(
        profiler.op_arrow(),
        TestFastStopProfiling_kLongInterval,
    );
    {
        rt::temp!(t_2, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler.op_arrow(),
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_2.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_2.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let platform = V8::GetCurrentPlatform();
    let start: isize = Platform::CurrentClockTimeMilliseconds(platform);
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler.op_arrow(), rt::EMPTY.as_ptr());
    let duration: isize = Platform::CurrentClockTimeMilliseconds(platform).wrapping_sub(start);
    let _cmp = CmpLTImpl_isize_isize(duration, TimeDelta::InMilliseconds(TestFastStopProfiling_kWaitThreshold_.p()));
    rt::check!(_cmp, V8_Fatal, c"duration < kWaitThreshold.InMilliseconds()");
}

pub static register_test_FastStopProfiling: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FastStopProfiling() {
    CcTest::ctor(
        register_test_FastStopProfiling.p(),
        Some(TestFastStopProfiling),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FastStopProfiling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_FastStopProfiling.p());
}

pub const TestFastStopProfiling_kLongInterval: TimeDelta = TimeDelta { delta_: 10000000 };

pub const TestFastStopProfiling_kWaitThreshold: TimeDelta = TimeDelta { delta_: 5000000 };

pub static TestFastStopProfiling_kWaitThreshold_: rt::Const<TimeDelta> =
    rt::Const::new(TestFastStopProfiling_kWaitThreshold);

/// Tests that when current_profiles->size() is greater than the max allowable
/// number of concurrent profiles (100), we don't allow a new Profile to be
/// profiled
pub unsafe fn TestMaxSimultaneousProfiles() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    // Spin up first profiler. Verify that status is kStarted
    let firstStatus: CpuProfilingStatus = {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfiler::StartProfiling_CpuProfilingOptions(
            profiler,
            v8_str(c"1us".as_ptr()),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_1.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    1,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_1.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = base_CmpEQImpl_T_T_424_d4273(firstStatus, cpu_profiling_status::kStarted);
    rt::check!(_cmp, V8_Fatal, c"firstStatus == CpuProfilingStatus::kStarted");
    // Spin up profiler with same title. Verify that status is kAlreadyStarted
    let startedStatus: CpuProfilingStatus = {
        rt::temp!(t_2, CpuProfilingOptions);
        CpuProfiler::StartProfiling_CpuProfilingOptions(
            profiler,
            v8_str(c"1us".as_ptr()),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_2.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    1,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_2.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = base_CmpEQImpl_T_T_424_d4273(startedStatus, cpu_profiling_status::kAlreadyStarted);
    rt::check!(_cmp, V8_Fatal, c"startedStatus == CpuProfilingStatus::kAlreadyStarted");
    // Spin up 99 more profilers, maxing out CpuProfilersCollection.
    // Check they all return status of kStarted
    let mut i: i32 = 2;
    while i <= CpuProfilesCollection::kMaxSimultaneousProfiles {
        let status: CpuProfilingStatus = {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_5, CpuProfilingOptions);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_3.p(),
                {
                    to_string_i32(t_4.p(), i);
                    t_4.live()
                },
                c"us".as_ptr(),
            );
            CpuProfiler::StartProfiling_CpuProfilingOptions(
                profiler,
                v8_str(string::__Cr_c_str_const_e0295(t_3.live())),
                {
                    CpuProfilingOptions::ctor_CpuProfilingMode(
                        t_5.p(),
                        kLeafNodeLineNumbers,
                        CpuProfilingOptions::kNoSampleLimit,
                        i,
                        MaybeLocal::<Context>::new(),
                        cpu_profile_source::kUnspecified,
                    );
                    t_5.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            )
        };
        let _cmp = base_CmpEQImpl_T_T_424_d4273(status, cpu_profiling_status::kStarted);
        rt::check!(_cmp, V8_Fatal, c"status == CpuProfilingStatus::kStarted");
        i = i.wrapping_add(1);
    }
    // Spin up 101st profiler. Verify status is kErrorTooManyProfilers
    let errorStatus: CpuProfilingStatus = {
        rt::temp!(t_6, CpuProfilingOptions);
        CpuProfiler::StartProfiling_CpuProfilingOptions(
            profiler,
            v8_str(c"101us".as_ptr()),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_6.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    2,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_6.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
    };
    let _cmp = base_CmpEQImpl_T_T_424_d4273(errorStatus, cpu_profiling_status::kErrorTooManyProfilers);
    rt::check!(_cmp, V8_Fatal, c"errorStatus == CpuProfilingStatus::kErrorTooManyProfilers");
    // Clean up, otherwise will show a crash.
    let mut i: i32 = 1;
    while i <= CpuProfilesCollection::kMaxSimultaneousProfiles + 1 {
        {
            rt::temp!(t_8, string);
            rt::temp!(t_7, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_7.p(),
                {
                    to_string_i32(t_8.p(), i);
                    t_8.live()
                },
                c"us".as_ptr(),
            );
            CpuProfiler::StopProfiling(profiler, v8_str(string::__Cr_c_str_const_e0295(t_7.live())));
        }
        i = i.wrapping_add(1);
    }
}

pub static register_test_MaxSimultaneousProfiles: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_MaxSimultaneousProfiles() {
    CcTest::ctor(
        register_test_MaxSimultaneousProfiles.p(),
        Some(TestMaxSimultaneousProfiles),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"MaxSimultaneousProfiles".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_MaxSimultaneousProfiles.p());
}

pub unsafe fn TestLowPrecisionSamplingStartStopInternal() {
    let isolate = CcTest::i_isolate();
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    rt::local!(profiles, CpuProfilesCollection);
    CpuProfilesCollection::ctor(profiles, isolate);
    let _profiles = rt::guard(profiles);
    rt::local!(code_observer, ProfilerCodeObserver);
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let _code_observer = rt::guard(code_observer);
    rt::local!(symbolizer, Symbolizer);
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_1 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_1,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(100),
        false,
        /* sample_context_extractor */ None,
    );
    let mut processor = unique_ptr_ProfilerEventsProcessor::new_165(p_1 as *mut ProfilerEventsProcessor);
    let _processor = rt::guard(&raw mut processor);
    rt::check!(Thread::Start(processor.op_arrow() as *mut Thread), V8_Fatal, c"processor->Start()");
    ProfilerEventsProcessor::StopSynchronously(processor.op_arrow());
}

pub static register_test_LowPrecisionSamplingStartStopInternal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LowPrecisionSamplingStartStopInternal() {
    CcTest::ctor(
        register_test_LowPrecisionSamplingStartStopInternal.p(),
        Some(TestLowPrecisionSamplingStartStopInternal),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"LowPrecisionSamplingStartStopInternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LowPrecisionSamplingStartStopInternal.p());
}

pub unsafe fn TestLowPrecisionSamplingStartStopPublic() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    CpuProfiler::SetUsePreciseSampling(cpu_profiler, false);
    let profile_name = v8_str(rt::EMPTY.as_ptr());
    CpuProfiler::StartProfiling(cpu_profiler, profile_name, true);
    CpuProfiler::StopProfiling(cpu_profiler, profile_name);
    CpuProfiler::Dispose(cpu_profiler);
}

pub static register_test_LowPrecisionSamplingStartStopPublic: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LowPrecisionSamplingStartStopPublic() {
    CcTest::ctor(
        register_test_LowPrecisionSamplingStartStopPublic.p(),
        Some(TestLowPrecisionSamplingStartStopPublic),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"LowPrecisionSamplingStartStopPublic".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LowPrecisionSamplingStartStopPublic.p());
}

pub static naming_test_source: rt::Global<*const i8> = rt::Global::new(c"\n  (function testAssignmentPropertyNamedFunction() {\n    let object = {};\n    object.propNamed = function () {\n      CollectSample();\n    };\n    object.propNamed();\n  })();\n  ".as_ptr());

pub unsafe fn TestStandardNaming() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    InstallCollectSampleFunction(LocalContext::local(env));
    let profiler = CpuProfiler::New(LocalContext::isolate(env), kStandardNaming, kLazyLogging);
    let profile_name = v8_str(rt::EMPTY.as_ptr());
    CpuProfiler::StartProfiling(profiler, profile_name, false);
    CompileRun(*naming_test_source.p());
    let profile = CpuProfiler::StopProfiling(profiler, profile_name);
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let toplevel = FindChild(root, rt::EMPTY.as_ptr());
    let prop_assignment_named_test =
        GetChild_Local_Context(LocalContext::local(env), toplevel, c"testAssignmentPropertyNamedFunction".as_ptr());
    rt::check!(
        !FindChild(prop_assignment_named_test, rt::EMPTY.as_ptr()).is_null(),
        V8_Fatal,
        c"FindChild(prop_assignment_named_test, \"\")"
    );
    CpuProfiler::Dispose(profiler);
}

pub static register_test_StandardNaming: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StandardNaming() {
    CcTest::ctor(
        register_test_StandardNaming.p(),
        Some(TestStandardNaming),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"StandardNaming".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StandardNaming.p());
}

pub unsafe fn TestDebugNaming() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    InstallCollectSampleFunction(LocalContext::local(env));
    let profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    let profile_name = v8_str(rt::EMPTY.as_ptr());
    CpuProfiler::StartProfiling(profiler, profile_name, false);
    CompileRun(*naming_test_source.p());
    let profile = CpuProfiler::StopProfiling(profiler, profile_name);
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let toplevel = FindChild(root, rt::EMPTY.as_ptr());
    let prop_assignment_named_test =
        GetChild_Local_Context(LocalContext::local(env), toplevel, c"testAssignmentPropertyNamedFunction".as_ptr());
    rt::check!(
        !FindChild(prop_assignment_named_test, c"object.propNamed".as_ptr()).is_null(),
        V8_Fatal,
        c"FindChild(prop_assignment_named_test, \"object.propNamed\")"
    );
    CpuProfiler::Dispose(profiler);
}

pub static register_test_DebugNaming: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DebugNaming() {
    CcTest::ctor(
        register_test_DebugNaming.p(),
        Some(TestDebugNaming),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DebugNaming".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DebugNaming.p());
}

pub unsafe fn TestSampleLimit() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    CompileRun(c"\n    function start() {\n      let val = 1;\n      for (let i = 0; i < 10e3; i++) {\n        val = (val * 2) % 3;\n      }\n      return val;\n    }\n  ".as_ptr());
    // Take 100 samples of `start`, but set the max samples to 50.
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        100,
        0,
        kLeafNodeLineNumbers,
        50,
        Local::<Context>::new(),
        None,
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile), 50);
    rt::check!(_cmp, V8_Fatal, c"profile->GetSamplesCount() == 50");
}

pub static register_test_SampleLimit: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleLimit() {
    CcTest::ctor(
        register_test_SampleLimit.p(),
        Some(TestSampleLimit),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleLimit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SampleLimit.p());
}

/// Tests that a CpuProfile instance subsamples from a stream of tick samples
/// appropriately.
pub unsafe fn TestProflilerSubsampling() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_4 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_4,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p_4 as *mut ProfilerEventsProcessor;
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor_CpuProfilesCollection_ptr(
        profiler,
        isolate,
        kDebugNaming,
        kLazyLogging,
        profiles,
        symbolizer,
        processor,
        code_observer,
    );
    let _profiler = rt::guard(profiler);
    // Create a new CpuProfile that wants samples at 8us.
    rt::local!(profile, CpuProfile);
    {
        rt::temp!(t_5, CpuProfilingOptions);
        CpuProfile::ctor(
            profile,
            profiler,
            1,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_5.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    8,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_5.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let _profile = rt::guard(profile);
    // Verify that the first sample is always included.
    rt::check!(
        CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(10)),
        V8_Fatal,
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(10))"
    );
    // 4 2us samples should result in one 8us sample.
    rt::check!(
        !CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(2)),
        V8_Fatal,
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    rt::check!(
        !CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(2)),
        V8_Fatal,
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    rt::check!(
        !CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(2)),
        V8_Fatal,
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    rt::check!(
        CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(2)),
        V8_Fatal,
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    // Profiles should expect the source sample interval to change, in which case
    // they should still take the first sample elapsed after their interval.
    rt::check!(
        !CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(2)),
        V8_Fatal,
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    rt::check!(
        !CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(2)),
        V8_Fatal,
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    rt::check!(
        !CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(2)),
        V8_Fatal,
        c"!profile.CheckSubsample(base::TimeDelta::FromMicroseconds(2))"
    );
    rt::check!(
        CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(4)),
        V8_Fatal,
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(4))"
    );
    // Aligned samples (at 8us) are always included.
    rt::check!(
        CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(8)),
        V8_Fatal,
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(8))"
    );
    // Samples with a rate of 0 should always be included.
    rt::check!(
        CpuProfile::CheckSubsample(profile, TimeDelta::FromMicroseconds(0)),
        V8_Fatal,
        c"profile.CheckSubsample(base::TimeDelta::FromMicroseconds(0))"
    );
}

pub static register_test_ProflilerSubsampling: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ProflilerSubsampling() {
    CcTest::ctor(
        register_test_ProflilerSubsampling.p(),
        Some(TestProflilerSubsampling),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ProflilerSubsampling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ProflilerSubsampling.p());
}

/// Tests that the base sampling rate of a CpuProfilesCollection is dynamically
/// chosen based on the GCD of its child profiles.
pub unsafe fn TestDynamicResampling() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_4 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_4,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p_4 as *mut ProfilerEventsProcessor;
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor_CpuProfilesCollection_ptr(
        profiler,
        isolate,
        kDebugNaming,
        kLazyLogging,
        profiles,
        symbolizer,
        processor,
        code_observer,
    );
    let _profiler = rt::guard(profiler);
    // Set a 1us base sampling rate, dividing all possible intervals.
    crate::src::profiler::cpu_profiler::CpuProfiler::set_sampling_interval(profiler, TimeDelta::FromMicroseconds(1));
    // Verify that the sampling interval with no started profilers is unset.
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::new(),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // Add a 10us profiler, verify that the base sampling interval is as high as
    // possible (10us).
    let id_10us: u32 = {
        rt::temp!(t_5, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            profiles,
            c"10us".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_5.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    10,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_5.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(10),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(10)");
    // Add a 5us profiler, verify that the base sampling interval is as high as
    // possible given a 10us and 5us profiler (5us).
    let id_5us: u32 = {
        rt::temp!(t_6, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            profiles,
            c"5us".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_6.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    5,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_6.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(5),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(5)");
    // Add a 3us profiler, verify that the base sampling interval is 1us (due to
    // coprime intervals).
    let id_3us: u32 = {
        rt::temp!(t_7, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            profiles,
            c"3us".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_7.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    3,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_7.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(1),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(1)");
    // Remove the 5us profiler, verify that the sample interval stays at 1us.
    CpuProfilesCollection::StopProfiling(profiles, id_5us);
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(1),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(1)");
    // Remove the 10us profiler, verify that the sample interval becomes 3us.
    CpuProfilesCollection::StopProfiling(profiles, id_10us);
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(3),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(3)");
    // Remove the 3us profiler, verify that the sample interval becomes unset.
    CpuProfilesCollection::StopProfiling(profiles, id_3us);
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::new(),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
}

pub static register_test_DynamicResampling: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DynamicResampling() {
    CcTest::ctor(
        register_test_DynamicResampling.p(),
        Some(TestDynamicResampling),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DynamicResampling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DynamicResampling.p());
}

/// Ensures that when a non-unit base sampling interval is set on the profiler,
/// that the sampling rate gets snapped to the nearest multiple prior to GCD
/// computation.
pub unsafe fn TestDynamicResamplingWithBaseInterval() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    let symbolizer = rt::operator_new(size_of::<Symbolizer>()) as *mut Symbolizer;
    Symbolizer::ctor(symbolizer, ProfilerCodeObserver::instruction_stream_map(code_observer));
    let p_4 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
    SamplingEventsProcessor::ctor(
        p_4,
        isolate,
        symbolizer,
        code_observer,
        profiles,
        TimeDelta::FromMicroseconds(1),
        /* use_precise_sampling */ true,
        /* sample_context_extractor */ None,
    );
    let processor = p_4 as *mut ProfilerEventsProcessor;
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor_CpuProfilesCollection_ptr(
        profiler,
        isolate,
        kDebugNaming,
        kLazyLogging,
        profiles,
        symbolizer,
        processor,
        code_observer,
    );
    let _profiler = rt::guard(profiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::set_sampling_interval(profiler, TimeDelta::FromMicroseconds(7));
    // Verify that the sampling interval with no started profilers is unset.
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::new(),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // Add a profiler with an unset sampling interval, verify that the common
    // sampling interval is equal to the base.
    let unset_id: u32 = {
        rt::temp!(t_5, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            profiles,
            c"unset".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_5.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_5.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(7),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(7)");
    CpuProfilesCollection::StopProfiling(profiles, unset_id);
    // Adding a 8us sampling interval rounds to a 14us base interval.
    let id_8us: u32 = {
        rt::temp!(t_6, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            profiles,
            c"8us".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_6.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    8,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_6.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(14),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(14)");
    // Adding a 4us sampling interval should cause a lowering to a 7us interval.
    let id_4us: u32 = {
        rt::temp!(t_7, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            profiles,
            c"4us".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_7.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    4,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_7.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(7),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(7)");
    // Removing the 4us sampling interval should restore the 14us sampling
    // interval.
    CpuProfilesCollection::StopProfiling(profiles, id_4us);
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(14),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(14)");
    // Removing the 8us sampling interval should unset the common sampling
    // interval.
    CpuProfilesCollection::StopProfiling(profiles, id_8us);
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::new(),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta()");
    // A sampling interval of 0us should enforce all profiles to have a sampling
    // interval of 0us (the only multiple of 0).
    crate::src::profiler::cpu_profiler::CpuProfiler::set_sampling_interval(profiler, TimeDelta::FromMicroseconds(0));
    let id_5us: u32 = {
        rt::temp!(t_8, CpuProfilingOptions);
        CpuProfilesCollection::StartProfiling(
            profiles,
            c"5us".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_8.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    5,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_8.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = CmpEQImpl_TimeDelta_ref_TimeDelta_ref(
        CpuProfilesCollection::GetCommonSamplingInterval(profiles),
        TimeDelta::FromMicroseconds(0),
    );
    rt::check!(_cmp, V8_Fatal, c"profiles->GetCommonSamplingInterval() == base::TimeDelta::FromMicroseconds(0)");
    CpuProfilesCollection::StopProfiling(profiles, id_5us);
}

pub static register_test_DynamicResamplingWithBaseInterval: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DynamicResamplingWithBaseInterval() {
    CcTest::ctor(
        register_test_DynamicResamplingWithBaseInterval.p(),
        Some(TestDynamicResamplingWithBaseInterval),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DynamicResamplingWithBaseInterval".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DynamicResamplingWithBaseInterval.p());
}

/// Tests that functions compiled after a started profiler is stopped are still
/// visible when the profiler is started again. (https://crbug.com/v8/9151)
pub unsafe fn TestBug9151StaleCodeEntries() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    let profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kEagerLogging);
    let profile_name = v8_str(rt::EMPTY.as_ptr());
    // Warm up the profiler to create the initial code map.
    CpuProfiler::StartProfiling(profiler, profile_name, false);
    CpuProfiler::StopProfiling(profiler, profile_name);
    // Log a function compilation (executed once to force a compilation).
    CompileRun(c"\n      function start() {\n        CollectSample();\n      }\n      start();\n  ".as_ptr());
    // Restart the profiler, and execute both the JS function and callback.
    CpuProfiler::StartProfiling(profiler, profile_name, true);
    CompileRun(c"start();".as_ptr());
    let profile = CpuProfiler::StopProfiling(profiler, profile_name);
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let toplevel = GetChild_Local_Context(LocalContext::local(env), root, rt::EMPTY.as_ptr());
    let start = FindChild_Local_Context(LocalContext::local(env), toplevel, c"start".as_ptr());
    rt::check!(!start.is_null(), V8_Fatal, c"start");
    let callback = FindChild_Local_Context(LocalContext::local(env), start, c"CollectSample".as_ptr());
    rt::check!(!callback.is_null(), V8_Fatal, c"callback");
}

pub static register_test_Bug9151StaleCodeEntries: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Bug9151StaleCodeEntries() {
    CcTest::ctor(
        register_test_Bug9151StaleCodeEntries.p(),
        Some(TestBug9151StaleCodeEntries),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"Bug9151StaleCodeEntries".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Bug9151StaleCodeEntries.p());
}

/// Tests that functions from other contexts aren't recorded when filtering for
/// another context.
pub unsafe fn TestContextIsolation() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(execution_env, LocalContext);
    LocalContext::ctor(
        execution_env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _execution_env = rt::guard(execution_env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::i_isolate(execution_env)));
    // Install CollectSample callback for more deterministic sampling.
    InstallCollectSampleFunction(LocalContext::local(execution_env));
    let mut helper = ProfilerHelper::new(LocalContext::local(execution_env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    CompileRun(c"\n    function optimized() {\n      CollectSample();\n    }\n\n    function unoptimized() {\n      CollectSample();\n    }\n\n    function start() {\n      // Test optimized functions\n      %PrepareFunctionForOptimization(optimized);\n      optimized();\n      optimized();\n      %OptimizeFunctionOnNextCall(optimized);\n      optimized();\n\n      // Test unoptimized functions\n      %NeverOptimizeFunction(unoptimized);\n      unoptimized();\n\n      // Test callback\n      CollectSample();\n    }\n  ".as_ptr());
    let function = GetFunction(LocalContext::local(execution_env), c"start".as_ptr());
    let same_context_profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        LocalContext::local(execution_env),
        None,
    );
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(same_context_profile);
    let start_node = FindChild(root, c"start".as_ptr());
    rt::check!(!start_node.is_null(), V8_Fatal, c"start_node");
    let optimized_node = FindChild(start_node, c"optimized".as_ptr());
    rt::check!(!optimized_node.is_null(), V8_Fatal, c"optimized_node");
    let unoptimized_node = FindChild(start_node, c"unoptimized".as_ptr());
    rt::check!(!unoptimized_node.is_null(), V8_Fatal, c"unoptimized_node");
    let callback_node = FindChild(start_node, c"CollectSample".as_ptr());
    rt::check!(!callback_node.is_null(), V8_Fatal, c"callback_node");
    {
        rt::local!(filter_env, LocalContext);
        LocalContext::ctor(
            filter_env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _filter_env = rt::guard(filter_env);
        let diff_context_profile = ProfilerHelper::Run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            LocalContext::local(filter_env),
            None,
        );
        let diff_root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(diff_context_profile);
        // Ensure that no children were recorded (including callbacks, builtins).
        rt::check!(FindChild(diff_root, c"start".as_ptr()).is_null(), V8_Fatal, c"!FindChild(diff_root, \"start\")");
        let _cmp = CmpGTImpl_i32_i32(crate::include::v8_profiler::CpuProfile::GetSamplesCount(diff_context_profile), 0);
        rt::check!(_cmp, V8_Fatal, c"diff_context_profile->GetSamplesCount() > 0");
        let mut i: i32 = 0;
        while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(diff_context_profile) {
            // GC State do not have a context
            // first frame and native code reports as external
            rt::check!(crate::include::v8_profiler::CpuProfile::GetSampleState(diff_context_profile, i) == IDLE || crate::include::v8_profiler::CpuProfile::GetSampleState(diff_context_profile, i) == GC || crate::include::v8_profiler::CpuProfile::GetSampleState(diff_context_profile, i) == EXTERNAL, V8_Fatal, c"diff_context_profile->GetSampleState(i) == StateTag::IDLE || diff_context_profile->GetSampleState(i) == StateTag::GC || diff_context_profile->GetSampleState(i) == StateTag::EXTERNAL");
            i = i.wrapping_add(1);
        }
    }
}

pub static register_test_ContextIsolation: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ContextIsolation() {
    CcTest::ctor(
        register_test_ContextIsolation.p(),
        Some(TestContextIsolation),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ContextIsolation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ContextIsolation.p());
}

pub unsafe fn ValidateEmbedderState(
    profile: *mut crate::include::v8_profiler::CpuProfile,
    expected_tag: EmbedderStateTag,
) {
    let mut i: i32 = 0;
    while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile) {
        if crate::include::v8_profiler::CpuProfile::GetSampleState(profile, i) == GC
            || crate::include::v8_profiler::CpuProfile::GetSampleState(profile, i) == LOGGING
        {
            // Samples captured during a GC (including logging during GC) might not
            // have an EmbedderState
            rt::check!(crate::include::v8_profiler::CpuProfile::GetSampleEmbedderState(profile, i) == expected_tag || crate::include::v8_profiler::CpuProfile::GetSampleEmbedderState(profile, i) == embedder_state_tag::EMPTY, V8_Fatal, c"profile->GetSampleEmbedderState(i) == expected_tag || profile->GetSampleEmbedderState(i) == EmbedderStateTag::EMPTY");
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                crate::include::v8_profiler::CpuProfile::GetSampleEmbedderState(profile, i),
                expected_tag,
            );
            rt::check!(_cmp, V8_Fatal, c"profile->GetSampleEmbedderState(i) == expected_tag");
        }
        i = i.wrapping_add(1);
    }
}

/// Tests that embedder states from other contexts aren't recorded
pub unsafe fn TestEmbedderContextIsolation() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(execution_env, LocalContext);
    LocalContext::ctor(
        execution_env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _execution_env = rt::guard(execution_env);
    let _handle_scope = rt::scoped(HandleScope::new(LocalContext::i_isolate(execution_env)));
    let isolate = LocalContext::isolate(execution_env);
    // Install CollectSample callback for more deterministic sampling.
    InstallCollectSampleFunction(LocalContext::local(execution_env));
    let diff_context = Context::New(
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
        rt::check!(
            Isolate::current_embedder_state(CcTest::i_isolate()).is_null(),
            V8_Fatal,
            c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
        );
        // prepare other embedder state
        rt::local!(scope, EmbedderStateScope);
        EmbedderStateScope::ctor(scope, isolate, diff_context, embedder_state_tag::OTHER);
        let _scope = rt::guard(scope);
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            EmbedderState::GetState(Isolate::current_embedder_state(CcTest::i_isolate())),
            embedder_state_tag::OTHER,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"CcTest::i_isolate()->current_embedder_state()->GetState() == EmbedderStateTag::OTHER"
        );
        let mut helper = ProfilerHelper::new(LocalContext::local(execution_env), kLazyLogging);
        let _helper = rt::guard(&raw mut helper);
        CompileRun(c"\n      function optimized() {\n        CollectSample();\n      }\n\n      function unoptimized() {\n        CollectSample();\n      }\n\n      function start() {\n        // Test optimized functions\n        %PrepareFunctionForOptimization(optimized);\n        optimized();\n        optimized();\n        %OptimizeFunctionOnNextCall(optimized);\n        optimized();\n\n        // Test unoptimized functions\n        %NeverOptimizeFunction(unoptimized);\n        unoptimized();\n\n        // Test callback\n        CollectSample();\n      }\n    ".as_ptr());
        let function = GetFunction(LocalContext::local(execution_env), c"start".as_ptr());
        let profile = ProfilerHelper::Run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            LocalContext::local(execution_env),
            None,
        );
        ValidateEmbedderState(profile, embedder_state_tag::EMPTY);
    }
    rt::check!(
        Isolate::current_embedder_state(CcTest::i_isolate()).is_null(),
        V8_Fatal,
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static register_test_EmbedderContextIsolation: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmbedderContextIsolation() {
    CcTest::ctor(
        register_test_EmbedderContextIsolation.p(),
        Some(TestEmbedderContextIsolation),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"EmbedderContextIsolation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmbedderContextIsolation.p());
}

/// Tests that embedder states from same context are recorded
pub unsafe fn TestEmbedderStatePropagate() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(execution_env, LocalContext);
    LocalContext::ctor(
        execution_env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _execution_env = rt::guard(execution_env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::i_isolate(execution_env)));
    let isolate = LocalContext::isolate(execution_env);
    // Install CollectSample callback for more deterministic sampling.
    InstallCollectSampleFunction(LocalContext::local(execution_env));
    {
        // prepare embedder state
        rt::local!(embedderState, EmbedderState);
        EmbedderState::ctor(embedderState, isolate, LocalContext::local(execution_env), embedder_state_tag::OTHER);
        let _embedderState = rt::guard(embedderState);
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<EmbedderState>(
            Isolate::current_embedder_state(CcTest::i_isolate()),
            embedderState,
        );
        rt::check!(_cmp, V8_Fatal, c"CcTest::i_isolate()->current_embedder_state() == &embedderState");
        let mut helper = ProfilerHelper::new(LocalContext::local(execution_env), kLazyLogging);
        let _helper = rt::guard(&raw mut helper);
        CompileRun(c"\n      function optimized() {\n        CollectSample();\n      }\n\n      function unoptimized() {\n        CollectSample();\n      }\n\n      function start() {\n        // Test optimized functions\n        %PrepareFunctionForOptimization(optimized);\n        optimized();\n        optimized();\n        %OptimizeFunctionOnNextCall(optimized);\n        optimized();\n\n        // Test unoptimized functions\n        %NeverOptimizeFunction(unoptimized);\n        unoptimized();\n\n        // Test callback\n        CollectSample();\n      }\n    ".as_ptr());
        let function = GetFunction(LocalContext::local(execution_env), c"start".as_ptr());
        let profile = ProfilerHelper::Run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            LocalContext::local(execution_env),
            None,
        );
        ValidateEmbedderState(profile, embedder_state_tag::OTHER);
    }
    rt::check!(
        Isolate::current_embedder_state(CcTest::i_isolate()).is_null(),
        V8_Fatal,
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static register_test_EmbedderStatePropagate: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmbedderStatePropagate() {
    CcTest::ctor(
        register_test_EmbedderStatePropagate.p(),
        Some(TestEmbedderStatePropagate),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"EmbedderStatePropagate".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmbedderStatePropagate.p());
}

/// Tests that embedder states from same context are recorded
/// even after native context move
pub unsafe fn TestEmbedderStatePropagateNativeContextMove() {
    // Reusing context addresses will cause this test to fail.
    if (*v8_flags.p()).gc_global.to_bool()
        || (*v8_flags.p()).stress_compaction.to_bool()
        || (*v8_flags.p()).stress_incremental_marking.to_bool()
    {
        return;
    }
    // If no compaction is performed when a GC with stack is invoked (which
    // happens, e.g., with conservative stack scanning), this test will fail.
    if !(*v8_flags.p()).compact_with_stack.to_bool() {
        return;
    }
    if (*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    if (*v8_flags.p()).precise_object_pinning.to_bool() {
        return;
    }
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, *CcTest_isolate_.p() as *mut Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
    let _scope = rt::scoped(HandleScope::new(CcTest::i_isolate()));
    // Ensures that the context isn't allocated on a NEVER_EVACUATE page.
    AbandonCurrentlyFreeMemory(Heap::old_space(Isolate::heap(CcTest::i_isolate())) as *mut PagedSpace);
    rt::local!(execution_env, LocalContext);
    LocalContext::ctor(
        execution_env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _execution_env = rt::guard(execution_env);
    let isolate = LocalContext::isolate(execution_env);
    // Install CollectSample callback for more deterministic sampling.
    InstallCollectSampleFunction(LocalContext::local(execution_env));
    {
        // prepare embedder state
        rt::local!(embedderState, EmbedderState);
        EmbedderState::ctor(embedderState, isolate, LocalContext::local(execution_env), embedder_state_tag::OTHER);
        let _embedderState = rt::guard(embedderState);
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<EmbedderState>(
            Isolate::current_embedder_state(CcTest::i_isolate()),
            embedderState,
        );
        rt::check!(_cmp, V8_Fatal, c"CcTest::i_isolate()->current_embedder_state() == &embedderState");
        let initial_address =
            EmbedderState::native_context_address(Isolate::current_embedder_state(CcTest::i_isolate()));
        rt::check!(
            !BasePage::never_evacuate(NormalPage::FromAddress(initial_address) as *const BasePage),
            V8_Fatal,
            c"!NormalPage::FromAddress(initial_address)->never_evacuate()"
        );
        // Install a function that triggers the native context to be moved.
        let move_func_template = FunctionTemplate::New(
            LocalContext::isolate(execution_env),
            TestEmbedderStatePropagateNativeContextMove_Lambda::to_fn(
                &TestEmbedderStatePropagateNativeContextMove_Lambda { _empty: 0 },
            ),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let move_func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const move_func_template),
            LocalContext::local(execution_env),
        ));
        Function::SetName(
            Local::<Function>::op_arrow(&raw const move_func),
            v8_str(c"ForceNativeContextMove".as_ptr()),
        );
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(execution_env))),
            LocalContext::local(execution_env),
            Local::<Value>::new_T_373::<String_>(v8_str(c"ForceNativeContextMove".as_ptr())),
            Local::<Value>::new_T_373::<Function>(move_func),
        ));
        let mut helper = ProfilerHelper::new(LocalContext::local(execution_env), kLazyLogging);
        let _helper = rt::guard(&raw mut helper);
        CompileRun(
            c"\n      function start() {\n        ForceNativeContextMove();\n        CollectSample();\n      }\n    "
                .as_ptr(),
        );
        let function = GetFunction(LocalContext::local(execution_env), c"start".as_ptr());
        let profile = ProfilerHelper::Run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            LocalContext::local(execution_env),
            None,
        );
        ValidateEmbedderState(profile, embedder_state_tag::OTHER);
        let new_address = EmbedderState::native_context_address(Isolate::current_embedder_state(CcTest::i_isolate()));
        let _cmp = CmpNEImpl_usize_usize(initial_address, new_address);
        rt::check!(_cmp, V8_Fatal, c"initial_address != new_address");
    }
    rt::check!(
        Isolate::current_embedder_state(CcTest::i_isolate()).is_null(),
        V8_Fatal,
        c"(CcTest::i_isolate()->current_embedder_state()) == nullptr"
    );
}

pub static register_test_EmbedderStatePropagateNativeContextMove: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EmbedderStatePropagateNativeContextMove() {
    CcTest::ctor(
        register_test_EmbedderStatePropagateNativeContextMove.p(),
        Some(TestEmbedderStatePropagateNativeContextMove),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"EmbedderStatePropagateNativeContextMove".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EmbedderStatePropagateNativeContextMove.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEmbedderStatePropagateNativeContextMove_Lambda {
    pub _empty: u8,
}

impl TestEmbedderStatePropagateNativeContextMove_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        ForceEvacuationCandidate(NormalPage::FromHeapObject(Isolate::raw_native_context(isolate).base));
        InvokeMajorGC(Isolate::heap(isolate));
    }
}

/// Sentinel value returned by the test extractor. Must be a non-null,
/// non-trivial bit pattern so we can distinguish "extractor ran and stored
/// its value" from "context never set" (nullptr) and from accidental write
/// of zero/one. The extractor counter records how many times the extractor
/// was invoked, for sanity-checking.
pub static kSampleContextSentinel: rt::Const<*mut rt::c_void> = rt::Const::new(3405705229usize as *mut rt::c_void);

pub static g_extractor_call_count: rt::Global<atomic_i32> = rt::Global::zeroed();

pub unsafe fn TestSampleContextExtractor_Isolate_ptr(p1: *mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void {
    __Cr___atomic_base_b8bb1::<i32>::fetch_add(
        g_extractor_call_count.p() as *mut __Cr___atomic_base_b8bb1<i32>,
        1,
        memory_order_relaxed,
    );
    *kSampleContextSentinel.p()
}

/// Samples are requested explicitly rather than waiting for the sampling
/// thread, so that the expectations below hold regardless of how slowly the
/// build under test executes.
pub const kCollectSampleCount: i32 = 10;

pub static sample_context_extractor_test_source: rt::Global<*const i8> =
    rt::Global::new(c"function start() {\n  for (var i = 0; i < 10; i++) {\n    CollectSample();\n  }\n}\n".as_ptr());

/// Tests that an embedder SampleContextExtractor installed via
/// CpuProfiler::SetSampleContextExtractor is invoked for each sample and its
/// return value is retrievable through CpuProfile::GetSampleContext.
pub unsafe fn TestSampleContextExtractor() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    __atomic_base_i32_0::store(&raw mut (*g_extractor_call_count.p()).base.base, 0, memory_order_relaxed);
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*sample_context_extractor_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        Some(TestSampleContextExtractor_Isolate_ptr),
    );
    // Every explicitly collected sample is recorded, plus the stack captured
    // when profiling started, plus however many the sampling thread managed.
    let _cmp =
        CmpGEImpl_i32_i32(crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile), kCollectSampleCount);
    rt::check!(_cmp, V8_Fatal, c"profile->GetSamplesCount() >= kCollectSampleCount");
    // Every sample carries the value the extractor returned, whichever path
    // captured it. Any other value would mean V8 mangled the pointer in
    // transit.
    let mut i: i32 = 0;
    while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile) {
        let _cmp = CmpEQImpl_void_ptr_void_ptr(
            *kSampleContextSentinel.p(),
            crate::include::v8_profiler::CpuProfile::GetSampleContext(profile, i),
        );
        rt::check!(_cmp, V8_Fatal, c"kSampleContextSentinel == profile->GetSampleContext(i)");
        i = i.wrapping_add(1);
    }
    // The extractor runs once per captured sample, including any that were
    // dropped before reaching the profile.
    let _cmp = CmpGEImpl_i32_i32(
        __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*g_extractor_call_count.p()).base.base,
            memory_order_relaxed,
        ),
        crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile),
    );
    rt::check!(_cmp, V8_Fatal, c"g_extractor_call_count.load(std::memory_order_relaxed) >= profile->GetSamplesCount()");
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_SampleContextExtractor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleContextExtractor() {
    CcTest::ctor(
        register_test_SampleContextExtractor.p(),
        Some(TestSampleContextExtractor),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SampleContextExtractor.p());
}

/// Tests that when no extractor is installed on the CpuProfiler, every
/// sample's GetSampleContext() returns nullptr (i.e. the default carries
/// through, no spurious writes).
pub unsafe fn TestSampleContextExtractorAbsent() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*sample_context_extractor_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    // helper.Run() installs no extractor by default.
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        0,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    let _cmp =
        CmpGEImpl_i32_i32(crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile), kCollectSampleCount);
    rt::check!(_cmp, V8_Fatal, c"profile->GetSamplesCount() >= kCollectSampleCount");
    let mut i: i32 = 0;
    while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile) {
        rt::check!(
            crate::include::v8_profiler::CpuProfile::GetSampleContext(profile, i).is_null(),
            V8_Fatal,
            c"(profile->GetSampleContext(i)) == nullptr"
        );
        i = i.wrapping_add(1);
    }
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_SampleContextExtractorAbsent: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleContextExtractorAbsent() {
    CcTest::ctor(
        register_test_SampleContextExtractorAbsent.p(),
        Some(TestSampleContextExtractorAbsent),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractorAbsent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SampleContextExtractorAbsent.p());
}

// Tests that two CpuProfiler instances on the same isolate keep their
// extractors isolated from one another: each only sees the value its own
// extractor returned.

pub static kExtractorASentinel: rt::Const<*mut rt::c_void> = rt::Const::new(2863311530usize as *mut rt::c_void);

pub static kExtractorBSentinel: rt::Const<*mut rt::c_void> = rt::Const::new(3149642683usize as *mut rt::c_void);

pub unsafe fn ExtractorA(p1: *mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void { *kExtractorASentinel.p() }

pub unsafe fn ExtractorB(p1: *mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void { *kExtractorBSentinel.p() }

pub unsafe fn TestSampleContextExtractorPerProfilerIsolation() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*sample_context_extractor_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let profiler_a = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    let profiler_b = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    CpuProfiler::SetSampleContextExtractor(profiler_a, Some(ExtractorA));
    CpuProfiler::SetSampleContextExtractor(profiler_b, Some(ExtractorB));
    let name_a = v8_str(c"profile_a".as_ptr());
    let name_b = v8_str(c"profile_b".as_ptr());
    let result_a = CpuProfiler::Start(profiler_a, name_a, /* record_samples */ true);
    let result_b = CpuProfiler::Start(profiler_b, name_b, /* record_samples */ true);
    rt::check!(
        result_a.status == cpu_profiling_status::kStarted,
        V8_Fatal,
        c"result_a.status == v8::CpuProfilingStatus::kStarted"
    );
    rt::check!(
        result_b.status == cpu_profiling_status::kStarted,
        V8_Fatal,
        c"result_b.status == v8::CpuProfilingStatus::kStarted"
    );
    // CpuProfiler::CollectSample fans out to every profiler on the isolate, so
    // both profiles receive each of these samples.
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const function),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&LocalContext::local(env)))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    let profile_a = CpuProfiler::StopProfiling(profiler_a, name_a);
    let profile_b = CpuProfiler::StopProfiling(profiler_b, name_b);
    rt::check!(!profile_a.is_null(), V8_Fatal, c"profile_a");
    rt::check!(!profile_b.is_null(), V8_Fatal, c"profile_b");
    // Each profile must contain only its own sentinel — confirming the
    // extractor is scoped to its CpuProfiler instance.
    let _cmp =
        CmpGEImpl_i32_i32(crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile_a), kCollectSampleCount);
    rt::check!(_cmp, V8_Fatal, c"profile_a->GetSamplesCount() >= kCollectSampleCount");
    let mut i: i32 = 0;
    while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile_a) {
        let _cmp = CmpEQImpl_void_ptr_void_ptr(
            *kExtractorASentinel.p(),
            crate::include::v8_profiler::CpuProfile::GetSampleContext(profile_a, i),
        );
        rt::check!(_cmp, V8_Fatal, c"kExtractorASentinel == profile_a->GetSampleContext(i)");
        i = i.wrapping_add(1);
    }
    let _cmp =
        CmpGEImpl_i32_i32(crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile_b), kCollectSampleCount);
    rt::check!(_cmp, V8_Fatal, c"profile_b->GetSamplesCount() >= kCollectSampleCount");
    let mut i: i32 = 0;
    while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile_b) {
        let _cmp = CmpEQImpl_void_ptr_void_ptr(
            *kExtractorBSentinel.p(),
            crate::include::v8_profiler::CpuProfile::GetSampleContext(profile_b, i),
        );
        rt::check!(_cmp, V8_Fatal, c"kExtractorBSentinel == profile_b->GetSampleContext(i)");
        i = i.wrapping_add(1);
    }
    crate::include::v8_profiler::CpuProfile::Delete(profile_a);
    crate::include::v8_profiler::CpuProfile::Delete(profile_b);
    CpuProfiler::Dispose(profiler_a);
    CpuProfiler::Dispose(profiler_b);
}

pub static register_test_SampleContextExtractorPerProfilerIsolation: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleContextExtractorPerProfilerIsolation() {
    CcTest::ctor(
        register_test_SampleContextExtractorPerProfilerIsolation.p(),
        Some(TestSampleContextExtractorPerProfilerIsolation),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractorPerProfilerIsolation".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SampleContextExtractorPerProfilerIsolation.p());
}

/// Tests that the extractor installed on a CpuProfiler is read anew each time
/// it starts profiling, so it can be replaced or removed between sessions.
pub unsafe fn TestSampleContextExtractorReplaced() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*sample_context_extractor_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    for session in rt::each_in(TestSampleContextExtractorReplaced_sessions.p()) {
        let profile = ProfilerHelper::Run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            Local::<Context>::new(),
            (*session).extractor,
        );
        let _cmp =
            CmpGEImpl_i32_i32(crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile), kCollectSampleCount);
        rt::check!(_cmp, V8_Fatal, c"profile->GetSamplesCount() >= kCollectSampleCount");
        let mut i: i32 = 0;
        while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile) {
            let _cmp = CmpEQImpl_void_ptr_void_ptr(
                (*session).expected,
                crate::include::v8_profiler::CpuProfile::GetSampleContext(profile, i),
            );
            rt::check!(_cmp, V8_Fatal, c"session.expected == profile->GetSampleContext(i)");
            i = i.wrapping_add(1);
        }
        crate::include::v8_profiler::CpuProfile::Delete(profile);
    }
}

pub static register_test_SampleContextExtractorReplaced: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleContextExtractorReplaced() {
    CcTest::ctor(
        register_test_SampleContextExtractorReplaced.p(),
        Some(TestSampleContextExtractorReplaced),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractorReplaced".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SampleContextExtractorReplaced.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSampleContextExtractorReplaced_Struct {
    pub extractor: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void>,
    pub expected: *mut rt::c_void,
}

pub static TestSampleContextExtractorReplaced_sessions: rt::Const<[TestSampleContextExtractorReplaced_Struct; 3]> =
    rt::Const::new([
        TestSampleContextExtractorReplaced_Struct {
            extractor: Some(ExtractorA),
            expected: 2863311530usize as *mut rt::c_void,
        },
        TestSampleContextExtractorReplaced_Struct {
            extractor: Some(ExtractorB),
            expected: 3149642683usize as *mut rt::c_void,
        },
        TestSampleContextExtractorReplaced_Struct { extractor: None, expected: std::ptr::null_mut::<rt::c_void>() },
    ]);

/// Tests that the extractor keeps being invoked for as long as the CpuProfiler
/// records any profile, including after the profile that was active when it
/// started profiling has stopped.
pub unsafe fn TestSampleContextExtractorOutlivesFirstProfile() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    InstallCollectSampleFunction(LocalContext::local(env));
    CompileRun(*sample_context_extractor_test_source.p());
    let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
    let profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    CpuProfiler::SetSampleContextExtractor(profiler, Some(ExtractorA));
    let first = v8_str(c"first".as_ptr());
    let second = v8_str(c"second".as_ptr());
    // record_samples
    rt::check!(
        CpuProfiler::Start(profiler, first, true).status == cpu_profiling_status::kStarted,
        V8_Fatal,
        c"profiler->Start(first, true).status == v8::CpuProfilingStatus::kStarted"
    );
    // record_samples
    rt::check!(
        CpuProfiler::Start(profiler, second, true).status == cpu_profiling_status::kStarted,
        V8_Fatal,
        c"profiler->Start(second, true).status == v8::CpuProfilingStatus::kStarted"
    );
    crate::include::v8_profiler::CpuProfile::Delete(CpuProfiler::StopProfiling(profiler, first));
    MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const function),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Object>(Context::Global(Local::<Context>::op_arrow(&LocalContext::local(env)))),
        0,
        std::ptr::null_mut::<Local<Value>>(),
    ));
    // Stopping the last profile drains all samples still queued for it.
    let profile = CpuProfiler::StopProfiling(profiler, second);
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    let _cmp =
        CmpGEImpl_i32_i32(crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile), kCollectSampleCount);
    rt::check!(_cmp, V8_Fatal, c"profile->GetSamplesCount() >= kCollectSampleCount");
    let mut i: i32 = 0;
    while i < crate::include::v8_profiler::CpuProfile::GetSamplesCount(profile) {
        let _cmp = CmpEQImpl_void_ptr_void_ptr(
            *kExtractorASentinel.p(),
            crate::include::v8_profiler::CpuProfile::GetSampleContext(profile, i),
        );
        rt::check!(_cmp, V8_Fatal, c"kExtractorASentinel == profile->GetSampleContext(i)");
        i = i.wrapping_add(1);
    }
    crate::include::v8_profiler::CpuProfile::Delete(profile);
    CpuProfiler::Dispose(profiler);
}

pub static register_test_SampleContextExtractorOutlivesFirstProfile: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SampleContextExtractorOutlivesFirstProfile() {
    CcTest::ctor(
        register_test_SampleContextExtractorOutlivesFirstProfile.p(),
        Some(TestSampleContextExtractorOutlivesFirstProfile),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SampleContextExtractorOutlivesFirstProfile".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SampleContextExtractorOutlivesFirstProfile.p());
}

/// Tests that when a native context that's being filtered is moved, we continue
/// to track its execution.
pub unsafe fn TestContextFilterMovedNativeContext() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, *CcTest_isolate_.p() as *mut Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    let _manual_evacuation_candidate_selection_scope =
        rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(HandleScope::new(LocalContext::i_isolate(env)));
    {
        // Install CollectSample callback for more deterministic sampling.
        InstallCollectSampleFunction(LocalContext::local(env));
        // Install a function that triggers the native context to be moved.
        let move_func_template = FunctionTemplate::New(
            LocalContext::isolate(env),
            TestContextFilterMovedNativeContext_Lambda::to_fn(&TestContextFilterMovedNativeContext_Lambda {
                _empty: 0,
            }),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let move_func = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const move_func_template),
            LocalContext::local(env),
        ));
        Function::SetName(
            Local::<Function>::op_arrow(&raw const move_func),
            v8_str(c"ForceNativeContextMove".as_ptr()),
        );
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<String_>(v8_str(c"ForceNativeContextMove".as_ptr())),
            Local::<Value>::new_T_373::<Function>(move_func),
        ));
        let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
        let _helper = rt::guard(&raw mut helper);
        CompileRun(
            c"\n      function start() {\n        ForceNativeContextMove();\n        CollectSample();\n      }\n    "
                .as_ptr(),
        );
        let function = GetFunction(LocalContext::local(env), c"start".as_ptr());
        let profile = ProfilerHelper::Run(
            &raw mut helper,
            function,
            std::ptr::null_mut::<Local<Value>>(),
            0,
            0,
            0,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            LocalContext::local(env),
            None,
        );
        let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
        let start_node = FindChild(root, c"start".as_ptr());
        rt::check!(!start_node.is_null(), V8_Fatal, c"start_node");
        // Verify that after moving the native context, CollectSample is still
        // recorded.
        let callback_node = FindChild(start_node, c"CollectSample".as_ptr());
        rt::check!(!callback_node.is_null(), V8_Fatal, c"callback_node");
    }
}

pub static register_test_ContextFilterMovedNativeContext: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ContextFilterMovedNativeContext() {
    CcTest::ctor(
        register_test_ContextFilterMovedNativeContext.p(),
        Some(TestContextFilterMovedNativeContext),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ContextFilterMovedNativeContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ContextFilterMovedNativeContext.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestContextFilterMovedNativeContext_Lambda {
    pub _empty: u8,
}

impl TestContextFilterMovedNativeContext_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut Isolate;
        ForceEvacuationCandidate(NormalPage::FromHeapObject(Isolate::raw_native_context(isolate).base));
        InvokeMajorGC(Isolate::heap(isolate));
    }
}

pub type EntryCountMode = i32;
pub mod entry_count_mode {
    pub const kAll: i32 = 0;
    pub const kOnlyInlined: i32 = 1;
}

/// Count the number of unique source positions.
pub unsafe fn GetSourcePositionEntryCount(isolate: *mut Isolate, source: *const i8, mode: EntryCountMode) -> i32 {
    let mut raw_position_set = unordered_set_isize::new();
    let _raw_position_set = rt::guard(&raw mut raw_position_set);
    let function = internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::objects::Object, JSFunction>(
        Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&CompileRun(source)) as *const Data, false),
        SourceLocation::CurrentIfDebug(),
    );
    if JSFunction::ActiveTierIsIgnition(
        function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    ) {
        return -1;
    }
    let code = DirectHandle::<Code>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::code(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ),
        isolate,
    );
    rt::local!(iterator, SourcePositionTableIterator);
    SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
        iterator,
        CheckedCast_TrustedByteArray_ed92(
            Code::source_position_table(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        SourcePositionTableIterator::kJavaScriptOnly,
        SourcePositionTableIterator::kSkipFunctionEntry,
    );
    while !SourcePositionTableIterator::done(iterator) {
        if mode == entry_count_mode::kAll || SourcePositionTableIterator::source_position(iterator).isInlined() {
            unordered_set_isize::insert_isize_ref(
                &raw mut raw_position_set,
                &mut SourcePositionTableIterator::source_position(iterator).raw(),
            );
        }
        SourcePositionTableIterator::Advance(iterator);
    }
    unordered_set_isize::__Cr_size_const_25261(&raw const raw_position_set) as i32
}

pub unsafe fn TestDetailedSourcePositionAPI() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).detailed_line_info, false);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = crate::include::v8_isolate::Isolate::New(create_params);
    let source: *const i8 = c"function fib(i) {  if (i <= 1) return 1;   return fib(i - 1) +         fib(i - 2);}%PrepareFunctionForOptimization(fib);\nfib(5);%OptimizeFunctionOnNextCall(fib);fib(5);fib".as_ptr();
    {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let i_isolate = isolate as *mut Isolate;
        rt::check!(
            !Isolate::NeedsDetailedOptimizedCodeLineInfo(i_isolate),
            V8_Fatal,
            c"!i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let non_detailed_positions = GetSourcePositionEntryCount(i_isolate, source, entry_count_mode::kAll);
        CpuProfiler::UseDetailedSourcePositionsForProfiling(isolate);
        rt::check!(
            Isolate::NeedsDetailedOptimizedCodeLineInfo(i_isolate),
            V8_Fatal,
            c"i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let detailed_positions = GetSourcePositionEntryCount(i_isolate, source, entry_count_mode::kAll);
        rt::check!((non_detailed_positions == -1 && detailed_positions == -1) || non_detailed_positions <= detailed_positions, V8_Fatal, c"(non_detailed_positions == -1 && detailed_positions == -1) || non_detailed_positions <= detailed_positions");
    }
    crate::include::v8_isolate::Isolate::Dispose(isolate);
}

pub static register_test_DetailedSourcePositionAPI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DetailedSourcePositionAPI() {
    CcTest::ctor(
        register_test_DetailedSourcePositionAPI.p(),
        Some(TestDetailedSourcePositionAPI),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DetailedSourcePositionAPI".as_ptr(),
        true,
        false,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DetailedSourcePositionAPI.p());
}

pub unsafe fn TestDetailedSourcePositionAPI_Inlining() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).detailed_line_info, false);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).turbo_inlining, true);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_inline, true);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = crate::include::v8_isolate::Isolate::New(create_params);
    let source: *const i8 = c"\n    function foo(x) {\n      return bar(x) + 1;\n    }\n\n    function bar(x) {\n      var y = 1;\n      for (var i = 0; i < x; ++i) {\n        y = y * x;\n      }\n      return x;\n    }\n\n    %EnsureFeedbackVectorForFunction(bar);\n    %PrepareFunctionForOptimization(foo);\n    foo(5);\n    %OptimizeFunctionOnNextCall(foo);\n    foo(5);\n    foo;\n  ".as_ptr();
    {
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let i_isolate = isolate as *mut Isolate;
        rt::check!(
            !Isolate::NeedsDetailedOptimizedCodeLineInfo(i_isolate),
            V8_Fatal,
            c"!i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let non_detailed_positions = GetSourcePositionEntryCount(i_isolate, source, entry_count_mode::kAll);
        let non_detailed_inlined_positions =
            GetSourcePositionEntryCount(i_isolate, source, entry_count_mode::kOnlyInlined);
        CpuProfiler::UseDetailedSourcePositionsForProfiling(isolate);
        rt::check!(
            Isolate::NeedsDetailedOptimizedCodeLineInfo(i_isolate),
            V8_Fatal,
            c"i_isolate->NeedsDetailedOptimizedCodeLineInfo()"
        );
        let detailed_positions = GetSourcePositionEntryCount(i_isolate, source, entry_count_mode::kAll);
        let detailed_inlined_positions = GetSourcePositionEntryCount(i_isolate, source, entry_count_mode::kOnlyInlined);
        if non_detailed_positions == -1 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(non_detailed_positions, detailed_positions);
            rt::check!(_cmp, V8_Fatal, c"non_detailed_positions == detailed_positions");
        } else {
            let _cmp = CmpLEImpl_i32_i32(non_detailed_positions, detailed_positions);
            rt::check!(_cmp, V8_Fatal, c"non_detailed_positions <= detailed_positions");
            let _cmp = CmpLEImpl_i32_i32(non_detailed_inlined_positions, detailed_inlined_positions);
            rt::check!(_cmp, V8_Fatal, c"non_detailed_inlined_positions <= detailed_inlined_positions");
        }
    }
    crate::include::v8_isolate::Isolate::Dispose(isolate);
}

pub static register_test_DetailedSourcePositionAPI_Inlining: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DetailedSourcePositionAPI_Inlining() {
    CcTest::ctor(
        register_test_DetailedSourcePositionAPI_Inlining.p(),
        Some(TestDetailedSourcePositionAPI_Inlining),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"DetailedSourcePositionAPI_Inlining".as_ptr(),
        true,
        false,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DetailedSourcePositionAPI_Inlining.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiReceiver {
    pub result_: Flags<u8, u8>,
}

impl FastApiReceiver {
    #[inline]
    pub unsafe fn new() -> Self { Self { result_: Flags::<u8, u8>::base_new_T_a7beb(api_checker_result::kNotCalled) } }

    #[inline]
    pub unsafe fn FastCallback(receiver_obj: Local<Object>, argument: i32, options: *mut FastApiCallbackOptions) {
        // TODO(mslekova): The fallback is not used by the test. Replace this
        // with a CHECK.
        rt::check!(
            IsValidUnwrapObject(Local::<Object>::op_deref(&raw const receiver_obj)),
            V8_Fatal,
            c"IsValidUnwrapObject(*receiver_obj)"
        );
        let receiver =
            GetInternalField::<Self>(Local::<Object>::op_deref(&raw const receiver_obj), kFastApiReceiverTag);
        Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut (*receiver).result_, api_checker_result::kFastCalled);
        // Artificially slow down the callback with a predictable amount of time.
        // This ensures the test has a relatively stable run time on various
        // platforms and protects it from flakyness.
        OS::Sleep(TimeDelta::FromMilliseconds(100));
    }

    pub unsafe fn FastCallback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::FastCallback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn SlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let receiver_obj = Local::<Object>::op_deref(&FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if !IsValidUnwrapObject(receiver_obj) {
            crate::include::v8_isolate::Isolate::ThrowError_i8_array_ref::<26, 26>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Called with a non-object.".as_ptr() as *const [i8; 26],
            );
            return;
        }
        let receiver = GetInternalField::<Self>(receiver_obj, kFastApiReceiverTag);
        Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut (*receiver).result_, api_checker_result::kSlowCalled);
    }

    #[inline]
    pub unsafe fn DidCallFast(this: *const Self) -> bool {
        base_op_and_T_T_da37f((*this).result_, api_checker_result::kFastCalled).base_to_u8_const_a53a3() != 0
    }

    #[inline]
    pub unsafe fn DidCallSlow(this: *const Self) -> bool {
        base_op_and_T_T_da37f((*this).result_, api_checker_result::kSlowCalled).base_to_u8_const_a53a3() != 0
    }
}

pub unsafe fn CreateApiCode(env: *mut LocalContext) -> Local<Function> {
    let foo_name: *const i8 = c"foo".as_ptr();
    let script: *const i8 = c"function foo(arg) {  for (let i = 0; i < arg; ++i) { receiver.api_func(i); }}%PrepareFunctionForOptimization(foo);foo(42); foo(42);%OptimizeFunctionOnNextCall(foo);".as_ptr();
    CompileRun(script);
    GetFunction(LocalContext::local(env), foo_name)
}

pub unsafe fn TestCanStartStopProfilerWithTitlesAndIds() {
    let _test_setup = rt::scoped(TestSetup::new());
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::i_isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(profiler, isolate, kDebugNaming, kLazyLogging);
    let _profiler = rt::guard(profiler);
    let anonymous_id_1: u32 = {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            t_1.p(),
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kUnspecified,
        );
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling(
            profiler,
            t_1.live(),
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let title_id: u32 = {
        rt::temp!(t_2, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler,
            c"title".as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_2.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_2.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let anonymous_id_2: u32 = {
        rt::temp!(t_3, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            t_3.p(),
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kUnspecified,
        );
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling(
            profiler,
            t_3.live(),
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
        .id
    };
    let _cmp = base_CmpNEImpl_T_T_425_f95b9(anonymous_id_1, title_id);
    rt::check!(_cmp, V8_Fatal, c"anonymous_id_1 != title_id");
    let _cmp = base_CmpNEImpl_T_T_425_f95b9(anonymous_id_1, anonymous_id_2);
    rt::check!(_cmp, V8_Fatal, c"anonymous_id_1 != anonymous_id_2");
    let _cmp = base_CmpNEImpl_T_T_425_f95b9(anonymous_id_2, title_id);
    rt::check!(_cmp, V8_Fatal, c"anonymous_id_2 != title_id");
    let profile_with_title =
        crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler, c"title".as_ptr());
    rt::check!(!profile_with_title.is_null(), V8_Fatal, c"profile_with_title");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(title_id, CpuProfile::id(profile_with_title));
    rt::check!(_cmp, V8_Fatal, c"title_id == profile_with_title->id()");
    let profile_with_id = crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling(profiler, anonymous_id_1);
    rt::check!(!profile_with_id.is_null(), V8_Fatal, c"profile_with_id");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(anonymous_id_1, CpuProfile::id(profile_with_id));
    rt::check!(_cmp, V8_Fatal, c"anonymous_id_1 == profile_with_id->id()");
    let profile_with_id_2 = crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling(profiler, anonymous_id_2);
    rt::check!(!profile_with_id_2.is_null(), V8_Fatal, c"profile_with_id_2");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(anonymous_id_2, CpuProfile::id(profile_with_id_2));
    rt::check!(_cmp, V8_Fatal, c"anonymous_id_2 == profile_with_id_2->id()");
}

pub static register_test_CanStartStopProfilerWithTitlesAndIds: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CanStartStopProfilerWithTitlesAndIds() {
    CcTest::ctor(
        register_test_CanStartStopProfilerWithTitlesAndIds.p(),
        Some(TestCanStartStopProfilerWithTitlesAndIds),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CanStartStopProfilerWithTitlesAndIds".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CanStartStopProfilerWithTitlesAndIds.p());
}

pub unsafe fn TestNoProfilingProtectorCPUProfiler() {
    if (*v8_flags.p()).jitless.to_bool() {
        return;
    }
    rt::local!(scope_turbofan3, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_turbofan3, &raw mut (*v8_flags.p()).turbofan, true);
    let _scope_turbofan3 = rt::guard(scope_turbofan3);
    rt::local!(scope_maglev4, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_maglev4, &raw mut (*v8_flags.p()).maglev, true);
    let _scope_maglev4 = rt::guard(scope_maglev4);
    rt::local!(scope_allow_natives_syntax5, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_allow_natives_syntax5,
        &raw mut (*v8_flags.p()).allow_natives_syntax,
        true,
    );
    let _scope_allow_natives_syntax5 = rt::guard(scope_allow_natives_syntax5);
    CcTest::InitializeVM();
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let i_isolate = isolate as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let receiver_templ = FunctionTemplate::New(
        isolate,
        TestNoProfilingProtectorCPUProfiler_Lambda::to_fn(&TestNoProfilingProtectorCPUProfiler_Lambda { _empty: 0 }),
        Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
        Local::<Signature>::new(),
        1,
        constructor_behavior::kThrow,
        side_effect_type::kHasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let object_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    let api_func_str: *const i8 = c"api_func".as_ptr();
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
        isolate,
        api_func_str,
        Local::<Data>::new_T_373::<FunctionTemplate>(receiver_templ),
        None_,
    );
    let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"receiver".as_ptr())),
        Local::<Value>::new_T_373::<Object>(object),
    )
    .Check();
    // Prepare the code.
    let function = CreateApiCode(env);
    let i_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const function), false),
        SourceLocation::CurrentIfDebug(),
    );
    rt::check!(
        !Code::is_optimized_code(
            JSFunction::code(
                i_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(i_isolate)
            )
            .op_arrow()
        ),
        V8_Fatal,
        c"!i_function->code(i_isolate)->is_optimized_code()"
    );
    CompileRun(c"foo(42);".as_ptr());
    let code = DirectHandle::<Code>::internal_new_T_Isolate_ptr_439a9(
        JSFunction::code(
            i_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(i_isolate),
        ),
        i_isolate,
    );
    rt::check!(
        Code::is_optimized_code(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"code->is_optimized_code()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code->marked_for_deoptimization()"
    );
    rt::check!(Protectors::IsNoProfilingIntact(i_isolate), V8_Fatal, c"Protectors::IsNoProfilingIntact(i_isolate)");
    // Setup and start CPU profiler.
    let num_runs_arg: i32 = 100;
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::new_T_373::<Integer>(Integer::New(LocalContext::isolate(env), num_runs_arg))];
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kEagerLogging);
    let _helper = rt::guard(&raw mut helper);
    // Run some code to ensure that interrupt request that should invalidate
    // NoProfilingProtector is processed.
    CompileRun(c"(function () {})();".as_ptr());
    // Enabling of the profiler should trigger code deoptimization.
    rt::check!(!Protectors::IsNoProfilingIntact(i_isolate), V8_Fatal, c"!Protectors::IsNoProfilingIntact(i_isolate)");
    rt::check!(
        Code::marked_for_deoptimization(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"code->marked_for_deoptimization()"
    );
    // Optimize function again, now it should be compiled with support for
    // Api functions profiling.
    CompileRun(c"%OptimizeFunctionOnNextCall(foo); foo(55);".as_ptr());
    let external_samples: u32 = 1000;
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        0,
        external_samples,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    // Check that generated profile has the expected structure.
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let foo_node = GetChild_Local_Context(LocalContext::local(env), root, c"foo".as_ptr());
    let api_func_node = GetChild_Local_Context(LocalContext::local(env), foo_node, api_func_str);
    rt::check!(!api_func_node.is_null(), V8_Fatal, c"(api_func_node) != nullptr");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(CpuProfileNode::GetSourceType(api_func_node), CpuProfileNode::kCallback);
    rt::check!(_cmp, V8_Fatal, c"api_func_node->GetSourceType() == CpuProfileNode::kCallback");
    // Ensure the API function frame appears only once in the stack trace.
    let api_func_node2 = FindChild_Local_Context(LocalContext::local(env), api_func_node, api_func_str);
    rt::check!(api_func_node2.is_null(), V8_Fatal, c"(api_func_node2) == nullptr");
    let foo_ticks = CpuProfileNode::GetHitCount(foo_node) as i32;
    let api_func_ticks = CpuProfileNode::GetHitCount(api_func_node) as i32;
    // Check that at least 80% of the samples in foo hit the fast callback.
    let _cmp = CmpLEImpl_i32_f64(foo_ticks, api_func_ticks as f64 * 0.2);
    rt::check!(_cmp, V8_Fatal, c"foo_ticks <= api_func_ticks * 0.2");
    // The following constant in the CHECK is because above we expect at least
    // 1000 samples with EXTERNAL type (see external_samples). Since the only
    // thing that generates those kind of samples is the fast callback, then
    // we're supposed to have close to 1000 ticks in its node. Since the CPU
    // profiler is nondeterministic, we've allowed for some slack, otherwise
    // this could be 1000 instead of 800.
    let _cmp = CmpGEImpl_i32_i32(api_func_ticks, 800);
    rt::check!(_cmp, V8_Fatal, c"api_func_ticks >= 800");
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_NoProfilingProtectorCPUProfiler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_NoProfilingProtectorCPUProfiler() {
    CcTest::ctor(
        register_test_NoProfilingProtectorCPUProfiler.p(),
        Some(TestNoProfilingProtectorCPUProfiler),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"NoProfilingProtectorCPUProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_NoProfilingProtectorCPUProfiler.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNoProfilingProtectorCPUProfiler_Lambda {
    pub _empty: u8,
}

impl TestNoProfilingProtectorCPUProfiler_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        // Artificially slow down the callback with a predictable amount of
        // time. This ensures the test has a relatively stable run time on
        // various platforms and protects it from flakyness.
        OS::Sleep(TimeDelta::FromMilliseconds(100));
    }
}

pub unsafe fn TestFastApiCPUProfiler() {
    // None of the following configurations include JSCallReducer.
    if (*v8_flags.p()).jitless.to_bool() {
        return;
    }
    rt::local!(scope_turbofan6, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_turbofan6, &raw mut (*v8_flags.p()).turbofan, true);
    let _scope_turbofan6 = rt::guard(scope_turbofan6);
    rt::local!(scope_turbo_fast_api_calls7, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_turbo_fast_api_calls7,
        &raw mut (*v8_flags.p()).turbo_fast_api_calls,
        true,
    );
    let _scope_turbo_fast_api_calls7 = rt::guard(scope_turbo_fast_api_calls7);
    rt::local!(scope_allow_natives_syntax8, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_allow_natives_syntax8,
        &raw mut (*v8_flags.p()).allow_natives_syntax,
        true,
    );
    let _scope_allow_natives_syntax8 = rt::guard(scope_allow_natives_syntax8);
    rt::local!(scope_prof_browser_mode9, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_prof_browser_mode9,
        &raw mut (*v8_flags.p()).prof_browser_mode,
        false,
    );
    let _scope_prof_browser_mode9 = rt::guard(scope_prof_browser_mode9);
    rt::local!(scope_maglev10, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(scope_maglev10, &raw mut (*v8_flags.p()).maglev, false);
    let _scope_maglev10 = rt::guard(scope_maglev10);
    rt::local!(scope_optimize_on_next_call_optimizes_to_maglev11, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        scope_optimize_on_next_call_optimizes_to_maglev11,
        &raw mut (*v8_flags.p()).optimize_on_next_call_optimizes_to_maglev,
        false,
    );
    let _scope_optimize_on_next_call_optimizes_to_maglev11 =
        rt::guard(scope_optimize_on_next_call_optimizes_to_maglev11);
    CcTest::InitializeVM();
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let i_isolate = isolate as *mut Isolate;
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    // Setup the fast call.
    let mut receiver = FastApiReceiver::new();
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    let c_func = CFunction::v8_Make_fn_fn_Int64Representation_405_161ef(
        Some(FastApiReceiver::FastCallback_plain),
        c_function_info_int64_representation::kNumber,
    );
    let receiver_templ = FunctionTemplate::New(
        isolate,
        Some(FastApiReceiver::SlowCallback),
        Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
        Local::<Signature>::new(),
        1,
        constructor_behavior::kThrow,
        side_effect_type::kHasSideEffect,
        &raw const c_func,
        0,
        0,
        0,
    );
    let object_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::SetInternalFieldCount(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        kV8WrapperObjectIndex + 1,
    );
    let api_func_str: *const i8 = c"api_func".as_ptr();
    Template::Set_Isolate_ptr(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
        isolate,
        api_func_str,
        Local::<Data>::new_T_373::<FunctionTemplate>(receiver_templ),
        None_,
    );
    let object = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
        Local::<ObjectTemplate>::op_arrow(&raw const object_template),
        LocalContext::local(env),
    ));
    Object::SetAlignedPointerInInternalField(
        Local::<Object>::op_arrow(&raw const object),
        kV8WrapperObjectIndex,
        &raw mut receiver as *mut rt::c_void,
        kFastApiReceiverTag,
    );
    let num_runs_arg: i32 = 100;
    Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"receiver".as_ptr())),
        Local::<Value>::new_T_373::<Object>(object),
    )
    .Check();
    // Prepare the code.
    let function = CreateApiCode(env);
    // Setup and start CPU profiler.
    let mut args: [Local<Value>; 1] =
        [Local::<Value>::new_T_373::<Integer>(Integer::New(LocalContext::isolate(env), num_runs_arg))];
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kEagerLogging);
    let _helper = rt::guard(&raw mut helper);
    // TODO(mslekova): We could tweak the following count to reduce test
    // runtime, while still keeping the test stable.
    let external_samples: u32 = 1000;
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        function,
        &raw mut args as *mut Local<Value>,
        rt::len(&raw const args) as i32,
        0,
        external_samples,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    // Check if the fast and slow callbacks got executed.
    rt::check!(FastApiReceiver::DidCallFast(&raw const receiver), V8_Fatal, c"receiver.DidCallFast()");
    rt::check!(FastApiReceiver::DidCallSlow(&raw const receiver), V8_Fatal, c"receiver.DidCallSlow()");
    rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    // Check that generated profile has the expected structure.
    let root = crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile);
    let foo_node = GetChild_Local_Context(LocalContext::local(env), root, c"foo".as_ptr());
    let api_func_node = GetChild_Local_Context(LocalContext::local(env), foo_node, api_func_str);
    rt::check!(!api_func_node.is_null(), V8_Fatal, c"(api_func_node) != nullptr");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(CpuProfileNode::GetSourceType(api_func_node), CpuProfileNode::kCallback);
    rt::check!(_cmp, V8_Fatal, c"api_func_node->GetSourceType() == CpuProfileNode::kCallback");
    // Ensure the API function frame appears only once in the stack trace.
    let api_func_node2 = FindChild_Local_Context(LocalContext::local(env), api_func_node, api_func_str);
    rt::check!(api_func_node2.is_null(), V8_Fatal, c"(api_func_node2) == nullptr");
    // Check that the CodeEntry is the expected one, i.e. the fast callback.
    let code_entry = ProfileNode::entry(api_func_node as *const ProfileNode);
    let instruction_stream_map = crate::src::profiler::cpu_profiler::CpuProfiler::code_map_for_test(
        CpuProfile::cpu_profiler(profile as *const CpuProfile),
    );
    let expected_code_entry = InstructionStreamMap::FindEntry(
        instruction_stream_map,
        c_func.GetAddress() as usize,
        std::ptr::null_mut::<usize>(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_5d25d::<CodeEntry>(code_entry, expected_code_entry);
    rt::check!(_cmp, V8_Fatal, c"code_entry == expected_code_entry");
    let foo_ticks = CpuProfileNode::GetHitCount(foo_node) as i32;
    let api_func_ticks = CpuProfileNode::GetHitCount(api_func_node) as i32;
    // Check that at least 80% of the samples in foo hit the fast callback.
    let _cmp = CmpLEImpl_i32_f64(foo_ticks, api_func_ticks as f64 * 0.2);
    rt::check!(_cmp, V8_Fatal, c"foo_ticks <= api_func_ticks * 0.2");
    // The following constant in the CHECK is because above we expect at least
    // 1000 samples with EXTERNAL type (see external_samples). Since the only
    // thing that generates those kind of samples is the fast callback, then
    // we're supposed to have close to 1000 ticks in its node. Since the CPU
    // profiler is nondeterministic, we've allowed for some slack, otherwise
    // this could be 1000 instead of 800.
    let _cmp = CmpGEImpl_i32_i32(api_func_ticks, 800);
    rt::check!(_cmp, V8_Fatal, c"api_func_ticks >= 800");
    crate::include::v8_profiler::CpuProfile::Delete(profile);
}

pub static register_test_FastApiCPUProfiler: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_FastApiCPUProfiler() {
    CcTest::ctor(
        register_test_FastApiCPUProfiler.p(),
        Some(TestFastApiCPUProfiler),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"FastApiCPUProfiler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_FastApiCPUProfiler.p());
}

pub unsafe fn TestBytecodeFlushEventsEagerLogging() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).turbofan, false);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).optimize_for_size, false);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).always_sparkplug, false);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).flush_bytecode, true);
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // This test is not compatible with conservative stack scanning, as it
    // expects that the compilation cache is flushed after a number of GCs.
    if (*v8_flags.p()).conservative_stack_scanning.to_bool() {
        return;
    }
    let _test_setup = rt::scoped(TestSetup::new());
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, *CcTest_isolate_.p() as *mut Isolate);
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    CcTest::InitializeVM();
    let isolate = CcTest::isolate();
    let i_isolate = CcTest::i_isolate();
    let factory = Isolate::factory(i_isolate);
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor(profiler, i_isolate, kDebugNaming, kEagerLogging);
    let _profiler = rt::guard(profiler);
    let instruction_stream_map = crate::src::profiler::cpu_profiler::CpuProfiler::code_map_for_test(profiler);
    {
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        Context::Enter(Local::<Context>::op_arrow(&Context::New(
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
        let foo_name = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
            Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"foo".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        // This compile will add the code to the compilation cache.
        {
            let _inner_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            CompileRun(source);
        }
        // Check function is compiled.
        let func_value = DirectHandle::<crate::src::objects::objects::Object>::internal_new_T_674_f08ef(
            crate::src::objects::objects::Object::GetProperty_Isolate_ptr(
                i_isolate,
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(i_isolate)),
                DirectHandle::<Name>::new_T_669::<crate::src::objects::string::String_>(foo_name),
            )
            .ToHandleChecked(),
        );
        rt::check!(IsJSFunction(func_value.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsJSFunction(*func_value)");
        let function = internal_Cast_T_SourceLocation_520_cef79::<crate::src::objects::objects::Object, JSFunction>(
            func_value,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            SharedFunctionInfo::is_compiled(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"function->shared()->is_compiled()"
        );
        let compiled_data = SharedFunctionInfo::GetBytecodeArray_Isolate(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            i_isolate,
        );
        let bytecode_start = BytecodeArray::GetFirstBytecodeAddress(compiled_data.op_arrow());
        rt::check!(
            !InstructionStreamMap::FindEntry(instruction_stream_map, bytecode_start, std::ptr::null_mut::<usize>())
                .is_null(),
            V8_Fatal,
            c"instruction_stream_map->FindEntry(bytecode_start)"
        );
        // The code will survive at least two GCs.
        InvokeMajorGC(CcTest::heap());
        InvokeMajorGC(CcTest::heap());
        rt::check!(
            SharedFunctionInfo::is_compiled(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"function->shared()->is_compiled()"
        );
        SharedFunctionInfo::EnsureOldForTesting(JSFunction::shared(
            function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        InvokeMajorGC(CcTest::heap());
        // foo should no longer be in the compilation cache
        rt::check!(
            !SharedFunctionInfo::is_compiled(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"!function->shared()->is_compiled()"
        );
        rt::check!(
            !JSFunction::is_compiled(
                function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(i_isolate)
            ),
            V8_Fatal,
            c"!function->is_compiled(i_isolate)"
        );
        rt::check!(
            InstructionStreamMap::FindEntry(instruction_stream_map, bytecode_start, std::ptr::null_mut::<usize>())
                .is_null(),
            V8_Fatal,
            c"!instruction_stream_map->FindEntry(bytecode_start)"
        );
    }
}

pub static register_test_BytecodeFlushEventsEagerLogging: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BytecodeFlushEventsEagerLogging() {
    CcTest::ctor(
        register_test_BytecodeFlushEventsEagerLogging.p(),
        Some(TestBytecodeFlushEventsEagerLogging),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"BytecodeFlushEventsEagerLogging".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_BytecodeFlushEventsEagerLogging.p());
}

/// Ensure that unused code entries are removed after GC with eager logging.
pub unsafe fn TestClearUnusedWithEagerLogging() {
    rt::local!(manual_gc, ManualGCScope);
    ManualGCScope::ctor(manual_gc, *CcTest_isolate_.p() as *mut Isolate);
    let _manual_gc = rt::guard(manual_gc);
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
    DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, CcTest::heap());
    let _no_stack_scanning = rt::guard(no_stack_scanning);
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    let code_observer = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::ctor(code_observer, isolate, storage);
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor_CpuProfilesCollection_ptr(
        profiler,
        isolate,
        kDebugNaming,
        kEagerLogging,
        profiles,
        std::ptr::null_mut::<Symbolizer>(),
        std::ptr::null_mut::<ProfilerEventsProcessor>(),
        code_observer,
    );
    let _profiler = rt::guard(profiler);
    let instruction_stream_map = crate::src::profiler::cpu_profiler::CpuProfiler::code_map_for_test(profiler);
    let initial_size = InstructionStreamMap::size(instruction_stream_map);
    let profiler_size = crate::src::profiler::cpu_profiler::CpuProfiler::GetEstimatedMemoryUsage(profiler);
    {
        // Create and run a new script and function, generating 2 code objects.
        // Do this in a new context, so that some_func isn't retained by the
        // context's global object past this scope.
        let _inner_scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        CompileRun(c"function some_func() {}some_func();".as_ptr());
        let _cmp = CmpGTImpl_usize_usize(InstructionStreamMap::size(instruction_stream_map), initial_size);
        rt::check!(_cmp, V8_Fatal, c"instruction_stream_map->size() > initial_size");
        let _cmp = CmpGTImpl_usize_usize(
            crate::src::profiler::cpu_profiler::CpuProfiler::GetEstimatedMemoryUsage(profiler),
            profiler_size,
        );
        rt::check!(_cmp, V8_Fatal, c"profiler.GetEstimatedMemoryUsage() > profiler_size");
        let _cmp = CmpGTImpl_usize_usize(
            crate::src::profiler::cpu_profiler::CpuProfiler::GetAllProfilersMemorySize(isolate),
            profiler_size,
        );
        rt::check!(_cmp, V8_Fatal, c"profiler.GetAllProfilersMemorySize(isolate) > profiler_size");
    }
    // Clear the compilation cache so that there are no more references to the
    // given two functions.
    CompilationCache::Clear(Isolate::compilation_cache(isolate));
    InvokeMajorGC(CcTest::heap());
    // Verify that the InstructionStreamMap's size is unchanged post-GC.
    let _cmp = CmpEQImpl_usize_usize(InstructionStreamMap::size(instruction_stream_map), initial_size);
    rt::check!(_cmp, V8_Fatal, c"instruction_stream_map->size() == initial_size");
    let _cmp = CmpEQImpl_usize_usize(
        crate::src::profiler::cpu_profiler::CpuProfiler::GetEstimatedMemoryUsage(profiler),
        profiler_size,
    );
    rt::check!(_cmp, V8_Fatal, c"profiler.GetEstimatedMemoryUsage() == profiler_size");
    let _cmp = CmpEQImpl_usize_usize(
        crate::src::profiler::cpu_profiler::CpuProfiler::GetAllProfilersMemorySize(isolate),
        profiler_size,
    );
    rt::check!(_cmp, V8_Fatal, c"profiler.GetAllProfilersMemorySize(isolate) == profiler_size");
}

pub static register_test_ClearUnusedWithEagerLogging: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ClearUnusedWithEagerLogging() {
    CcTest::ctor(
        register_test_ClearUnusedWithEagerLogging.p(),
        Some(TestClearUnusedWithEagerLogging),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"ClearUnusedWithEagerLogging".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ClearUnusedWithEagerLogging.p());
}

/// Ensure that ProfilerCodeObserver doesn't compute estimated size when race
/// condition potential
pub unsafe fn TestSkipEstimatedSizeWhenActiveProfiling() {
    rt::local!(manual_gc, ManualGCScope);
    ManualGCScope::ctor(manual_gc, *CcTest_isolate_.p() as *mut Isolate);
    let _manual_gc = rt::guard(manual_gc);
    let _test_setup = rt::scoped(TestSetup::new());
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(storage, CodeEntryStorage);
    CodeEntryStorage::ctor(storage);
    let _storage = rt::guard(storage);
    let profiles = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
    CpuProfilesCollection::ctor(profiles, isolate);
    rt::local!(profiler, crate::src::profiler::cpu_profiler::CpuProfiler);
    let p_2 = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
    ProfilerCodeObserver::ctor(p_2, isolate, storage);
    crate::src::profiler::cpu_profiler::CpuProfiler::ctor_CpuProfilesCollection_ptr(
        profiler,
        isolate,
        kDebugNaming,
        kEagerLogging,
        profiles,
        std::ptr::null_mut::<Symbolizer>(),
        std::ptr::null_mut::<ProfilerEventsProcessor>(),
        p_2,
    );
    let _profiler = rt::guard(profiler);
    let _cmp =
        CmpGTImpl_usize_i32(crate::src::profiler::cpu_profiler::CpuProfiler::GetAllProfilersMemorySize(isolate), 0);
    rt::check!(_cmp, V8_Fatal, c"profiler.GetAllProfilersMemorySize(isolate) > 0");
    let _cmp =
        CmpGTImpl_usize_i32(crate::src::profiler::cpu_profiler::CpuProfiler::GetEstimatedMemoryUsage(profiler), 0);
    rt::check!(_cmp, V8_Fatal, c"profiler.GetEstimatedMemoryUsage() > 0");
    {
        rt::temp!(t_3, CpuProfilingOptions);
        crate::src::profiler::cpu_profiler::CpuProfiler::StartProfiling_i8_ptr(
            profiler,
            rt::EMPTY.as_ptr(),
            {
                CpuProfilingOptions::ctor_CpuProfilingMode(
                    t_3.p(),
                    kLeafNodeLineNumbers,
                    CpuProfilingOptions::kNoSampleLimit,
                    0,
                    MaybeLocal::<Context>::new(),
                    cpu_profile_source::kUnspecified,
                );
                t_3.live()
            },
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
    }
    let _cmp =
        CmpEQImpl_usize_i32(crate::src::profiler::cpu_profiler::CpuProfiler::GetAllProfilersMemorySize(isolate), 0);
    rt::check!(_cmp, V8_Fatal, c"profiler.GetAllProfilersMemorySize(isolate) == 0");
    let _cmp =
        CmpEQImpl_usize_i32(crate::src::profiler::cpu_profiler::CpuProfiler::GetEstimatedMemoryUsage(profiler), 0);
    rt::check!(_cmp, V8_Fatal, c"profiler.GetEstimatedMemoryUsage() == 0");
    crate::src::profiler::cpu_profiler::CpuProfiler::StopProfiling_i8_ptr(profiler, rt::EMPTY.as_ptr());
    let _cmp =
        CmpGTImpl_usize_i32(crate::src::profiler::cpu_profiler::CpuProfiler::GetAllProfilersMemorySize(isolate), 0);
    rt::check!(_cmp, V8_Fatal, c"profiler.GetAllProfilersMemorySize(isolate) > 0");
    let _cmp =
        CmpGTImpl_usize_i32(crate::src::profiler::cpu_profiler::CpuProfiler::GetEstimatedMemoryUsage(profiler), 0);
    rt::check!(_cmp, V8_Fatal, c"profiler.GetEstimatedMemoryUsage() > 0");
}

pub static register_test_SkipEstimatedSizeWhenActiveProfiling: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SkipEstimatedSizeWhenActiveProfiling() {
    CcTest::ctor(
        register_test_SkipEstimatedSizeWhenActiveProfiling.p(),
        Some(TestSkipEstimatedSizeWhenActiveProfiling),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"SkipEstimatedSizeWhenActiveProfiling".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SkipEstimatedSizeWhenActiveProfiling.p());
}

pub unsafe fn TestCpuProfileJSONSerialization() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    let cpu_profiler = CpuProfiler::New(LocalContext::isolate(env), kDebugNaming, kLazyLogging);
    let name = v8_str(c"1".as_ptr());
    CpuProfiler::StartProfiling(cpu_profiler, name, false);
    let profile = CpuProfiler::StopProfiling(cpu_profiler, name);
    rt::check!(!profile.is_null(), V8_Fatal, c"profile");
    let mut stream = TestJSONStream::new();
    let _stream = rt::guard(&raw mut stream);
    crate::include::v8_profiler::CpuProfile::Serialize(
        profile,
        &raw mut stream as *mut OutputStream,
        crate::include::v8_profiler::CpuProfile::kJSON,
    );
    crate::include::v8_profiler::CpuProfile::Delete(profile);
    CpuProfiler::Dispose(cpu_profiler);
    let _cmp = CmpGTImpl_i32_i32(TestJSONStream::size(&raw mut stream), 0);
    rt::check!(_cmp, V8_Fatal, c"stream.size() > 0");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, TestJSONStream::eos_signaled(&raw mut stream));
    rt::check!(_cmp, V8_Fatal, c"1 == stream.eos_signaled()");
    let mut json = rt::room!(UniqueArray<i8, *mut i8>);
    UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(
        &raw mut json,
        TestJSONStream::size(&raw mut stream) as usize,
    );
    let _json = rt::guard(&raw mut json);
    TestJSONStream::WriteTo(
        &raw mut stream,
        base_Vector_02473::<i8>::new_T_59(UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(&raw const json)),
    );
    // Verify that snapshot string is valid JSON.
    let json_res = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
        OneByteResource::new(base_Vector_02473::<i8>::new_T_59(UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(
            &raw const json,
        ))),
    );
    let json_string = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalOneByte(
        LocalContext::isolate(env),
        json_res as *mut String__ExternalOneByteStringResource,
    ));
    let context = Context::New(
        LocalContext::isolate(env),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    let profile_parse_result = MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
        context,
        json_string,
        __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
    ));
    rt::check!(!profile_parse_result.base.base.IsEmpty(), V8_Fatal, c"!profile_parse_result.IsEmpty()");
    rt::check!(
        Value::IsObject(Local::<Value>::op_arrow(&raw const profile_parse_result)),
        V8_Fatal,
        c"profile_parse_result->IsObject()"
    );
    let profile_obj = profile_parse_result.v8_As_const_432_fa655::<Object>();
    rt::check!(
        Value::IsArray(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"nodes".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"profile_obj->Get(env.local(), v8_str(\"nodes\")) .ToLocalChecked() ->IsArray()"
    );
    rt::check!(
        Value::IsNumber(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"startTime".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"profile_obj->Get(env.local(), v8_str(\"startTime\")) .ToLocalChecked() ->IsNumber()"
    );
    rt::check!(
        Value::IsNumber(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"endTime".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"profile_obj->Get(env.local(), v8_str(\"endTime\")) .ToLocalChecked() ->IsNumber()"
    );
    rt::check!(
        Value::IsArray(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"samples".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"profile_obj->Get(env.local(), v8_str(\"samples\")) .ToLocalChecked() ->IsArray()"
    );
    rt::check!(
        Value::IsArray(Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"timeDeltas".as_ptr()))
            )
        ))),
        V8_Fatal,
        c"profile_obj->Get(env.local(), v8_str(\"timeDeltas\")) .ToLocalChecked() ->IsArray()"
    );
    rt::check!(
        Number::Value(Local::<Number>::op_arrow(
            &MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"startTime".as_ptr()))
            ))
            .v8_As_const_432_fa655::<Number>()
        )) > 0.0,
        V8_Fatal,
        c"profile_obj->Get(env.local(), v8_str(\"startTime\")) .ToLocalChecked() .As<v8::Number>() ->Value() > 0"
    );
    rt::check!(
        Number::Value(Local::<Number>::op_arrow(
            &MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const profile_obj),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"endTime".as_ptr()))
            ))
            .v8_As_const_432_fa655::<Number>()
        )) > 0.0,
        V8_Fatal,
        c"profile_obj->Get(env.local(), v8_str(\"endTime\")) .ToLocalChecked() .As<v8::Number>() ->Value() > 0"
    );
}

pub static register_test_CpuProfileJSONSerialization: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CpuProfileJSONSerialization() {
    CcTest::ctor(
        register_test_CpuProfileJSONSerialization.p(),
        Some(TestCpuProfileJSONSerialization),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CpuProfileJSONSerialization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CpuProfileJSONSerialization.p());
}

pub unsafe fn TestCpuProfileJSONSerializationWithEscapedStrings() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(LocalContext::isolate(env)));
    // Script URL contains JSON-special characters: double-quote and backslash.
    let origin_url: *const i8 = c"test/\"quoted\"/\\path.js".as_ptr();
    let script = CompileWithOrigin(c"%NeverOptimizeFunction(foo);\nfunction foo() {\n  var n = 0;\n  for (var i = 0; i < 1e5; i++) n += i;\n  return n;\n}\n".as_ptr(), origin_url, false);
    rt::check!(!script.base.base.IsEmpty(), V8_Fatal, c"!script.IsEmpty()");
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
        Local::<Script>::op_arrow(&raw const script),
        LocalContext::local(env),
    ));
    let foo = GetFunction(LocalContext::local(env), c"foo".as_ptr());
    let mut helper = ProfilerHelper::new(LocalContext::local(env), kLazyLogging);
    let _helper = rt::guard(&raw mut helper);
    let profile = ProfilerHelper::Run(
        &raw mut helper,
        foo,
        std::ptr::null_mut::<Local<Value>>(),
        0,
        1000,
        0,
        kLeafNodeLineNumbers,
        CpuProfilingOptions::kNoSampleLimit,
        Local::<Context>::new(),
        None,
    );
    // Walk the profile tree to confirm a node with the special URL exists.
    let mut found_special_url = false;
    let mut stack = vector_const_CpuProfileNode_ptr::new();
    let _stack = rt::guard(&raw mut stack);
    vector_const_CpuProfileNode_ptr::__Cr_push_back_T_780bf(
        &raw mut stack,
        crate::include::v8_profiler::CpuProfile::GetTopDownRoot(profile),
    );
    while !vector_const_CpuProfileNode_ptr::empty(&raw const stack) {
        let node = *vector_const_CpuProfileNode_ptr::back(&raw mut stack);
        vector_const_CpuProfileNode_ptr::__Cr_pop_back_a6347(&raw mut stack);
        if strcmp(CpuProfileNode::GetScriptResourceNameStr(node), origin_url) == 0 {
            found_special_url = true;
            break;
        }
        let mut i: i32 = 0;
        while i < CpuProfileNode::GetChildrenCount(node) {
            vector_const_CpuProfileNode_ptr::__Cr_push_back_T_780bf(&raw mut stack, CpuProfileNode::GetChild(node, i));
            i = i.wrapping_add(1);
        }
    }
    rt::check!(found_special_url, V8_Fatal, c"found_special_url");
    // If the escaping is broken, json parse will fail
    let mut stream = TestJSONStream::new();
    let _stream = rt::guard(&raw mut stream);
    crate::include::v8_profiler::CpuProfile::Serialize(
        profile,
        &raw mut stream as *mut OutputStream,
        crate::include::v8_profiler::CpuProfile::kJSON,
    );
    crate::include::v8_profiler::CpuProfile::Delete(profile);
    let _cmp = CmpGTImpl_i32_i32(TestJSONStream::size(&raw mut stream), 0);
    rt::check!(_cmp, V8_Fatal, c"stream.size() > 0");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, TestJSONStream::eos_signaled(&raw mut stream));
    rt::check!(_cmp, V8_Fatal, c"1 == stream.eos_signaled()");
    let mut json = rt::room!(UniqueArray<i8, *mut i8>);
    UniqueArray::<i8, *mut i8>::base_NewForOverwrite_usize_e4919(
        &raw mut json,
        TestJSONStream::size(&raw mut stream) as usize,
    );
    let _json = rt::guard(&raw mut json);
    TestJSONStream::WriteTo(
        &raw mut stream,
        base_Vector_02473::<i8>::new_T_59(UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(&raw const json)),
    );
    let json_res = rt::new_at(
        rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
        OneByteResource::new(base_Vector_02473::<i8>::new_T_59(UniqueArray::<i8, *mut i8>::base_as_span_const_05b4d(
            &raw const json,
        ))),
    );
    let json_string = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalOneByte(
        LocalContext::isolate(env),
        json_res as *mut String__ExternalOneByteStringResource,
    ));
    let context = Context::New(
        LocalContext::isolate(env),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    MaybeLocal::<Value>::ToLocalChecked(&mut JSON::Parse(
        context,
        json_string,
        __Cr_optional_695cf::<ScriptOrigin, __optional_move_base_ScriptOrigin_1>::__Cr_new_nullopt_t_5c5bd(nullopt),
    ));
}

pub static register_test_CpuProfileJSONSerializationWithEscapedStrings: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_CpuProfileJSONSerializationWithEscapedStrings() {
    CcTest::ctor(
        register_test_CpuProfileJSONSerializationWithEscapedStrings.p(),
        Some(TestCpuProfileJSONSerializationWithEscapedStrings),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"CpuProfileJSONSerializationWithEscapedStrings".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_CpuProfileJSONSerializationWithEscapedStrings.p());
}

pub unsafe fn TestUnalignedFastCCallFP() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    // We want to construct a fake stack that looks like an EntryFrame,
    // but with an unaligned next_fast_c_call_fp.

    // Allocate some memory to act as our stack.
    rt::local!(stack, [u8; 1024]);
    let fp = &raw mut (*stack)[512] as usize;
    let sp = fp.wrapping_sub(128);
    let pc = Code::instruction_start(Builtins::code(Isolate::builtins(isolate), builtin::JSEntry).op_arrow());
    // Set up the EntryFrame layout.
    // We need frame type to be ENTRY.
    *Memory::<usize>(fp.wrapping_add(TypedFrameConstants::kFrameTypeOffset as usize)) =
        StackFrame::TypeToMarker(StackFrame::ENTRY) as usize;
    // Set up kNextFastCallFrameFPOffset
    *Memory::<usize>(fp.wrapping_add(EntryFrameConstants::kNextFastCallFrameFPOffset as usize)) = fp.wrapping_add(1); // Unaligned but valid stack address!
    // Set up kNextExitFrameFPOffset to a valid value just in case
    *Memory::<usize>(fp.wrapping_add(EntryFrameConstants::kNextExitFrameFPOffset as usize)) = fp.wrapping_add(128); // valid-ish
    // Iterate over it.
    rt::local!(it, StackFrameIteratorForProfilerForTesting);
    StackFrameIteratorForProfilerForTesting::ctor(it, isolate, pc, fp, sp, kNullAddress, sp);
    // Advance should safely terminate because HasValidExitIfEntryFrame will
    // return false when it sees the unaligned fast C call FP, instead of doing an
    // unaligned read.
    while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
        StackFrameIteratorForProfilerForTesting::Advance(it);
    }
}

pub static register_test_UnalignedFastCCallFP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_UnalignedFastCCallFP() {
    CcTest::ctor(
        register_test_UnalignedFastCCallFP.p(),
        Some(TestUnalignedFastCCallFP),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"UnalignedFastCCallFP".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_UnalignedFastCCallFP.p());
}

pub unsafe fn TestUnalignedFramePointer() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let kStackSize: usize = 1024;
    rt::local!(stack, rt::Align8<__Cr_array_b7f31<u8, 1024>>);
    (*stack).0 = __Cr_array_b7f31::<u8, 1024> { __elems_: [0; 1024] };
    let stack_base = __Cr_array_b7f31::<u8, 1024>::data(&raw mut (*stack).0) as usize;
    let sp = stack_base.wrapping_add(128);
    let fp = stack_base.wrapping_add(512);
    let caller_fp = stack_base.wrapping_add(768);
    let js_entry_sp = stack_base.wrapping_add(kStackSize);
    let pc = Code::instruction_start(Builtins::code(Isolate::builtins(isolate), builtin::JSEntry).op_arrow());
    // Case 1: Top-most FP register is unaligned (e.g. interrupted in a signal
    // handler or frame-pointer-less C++ code).
    {
        rt::local!(it, StackFrameIteratorForProfilerForTesting);
        StackFrameIteratorForProfilerForTesting::ctor(
            it,
            isolate,
            pc,
            fp.wrapping_add(1),
            sp,
            kNullAddress,
            js_entry_sp,
        );
        rt::check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), V8_Fatal, c"it.done()");
    }
    // Case 2: Aligned top frame whose saved caller FP slot is unaligned.
    {
        *Memory::<usize>(fp.wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize)) =
            StackFrame::TypeToMarker(StackFrame::INTERNAL) as usize;
        *Memory::<usize>(fp.wrapping_add(CommonFrameConstants::kCallerFPOffset as usize)) = caller_fp.wrapping_add(1);
        *Memory::<usize>(fp.wrapping_add(CommonFrameConstants::kCallerPCOffset as usize)) = pc;
        rt::local!(it, StackFrameIteratorForProfilerForTesting);
        StackFrameIteratorForProfilerForTesting::ctor(it, isolate, pc, fp, sp, kNullAddress, js_entry_sp);
        rt::check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), V8_Fatal, c"it.done()");
    }
    // Case 3: EntryFrame whose saved ExitFrame FP points to an unaligned SP.
    {
        let exit_fp = caller_fp;
        let unaligned_exit_sp = exit_fp.wrapping_sub(64).wrapping_add(1);
        *Memory::<usize>(fp.wrapping_add(CommonFrameConstants::kContextOrFrameTypeOffset as usize)) =
            StackFrame::TypeToMarker(StackFrame::ENTRY) as usize;
        *Memory::<usize>(fp.wrapping_add(EntryFrameConstants::kNextFastCallFrameFPOffset as usize)) = kNullAddress;
        *Memory::<usize>(fp.wrapping_add(EntryFrameConstants::kNextExitFrameFPOffset as usize)) = exit_fp;
        *Memory::<usize>(exit_fp.wrapping_add(TypedFrameConstants::kFrameTypeOffset as usize)) =
            StackFrame::TypeToMarker(StackFrame::EXIT) as usize;
        *Memory::<usize>(exit_fp.wrapping_add(ExitFrameConstants::kSPOffset as usize)) = unaligned_exit_sp;
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(unaligned_exit_sp.wrapping_sub(kPCOnStackSize as usize), pc);
        rt::local!(it, StackFrameIteratorForProfilerForTesting);
        StackFrameIteratorForProfilerForTesting::ctor(it, isolate, pc, fp, sp, kNullAddress, js_entry_sp);
        rt::check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), V8_Fatal, c"it.done()");
    }
    // Case 4: Unaligned IsolateData::fast_c_call_caller_fp.
    {
        let unaligned_fp = fp.wrapping_add(1);
        *Memory::<usize>(IsolateData::fast_c_call_caller_pc_address(Isolate::isolate_data(isolate))) = pc;
        *Memory::<usize>(IsolateData::fast_c_call_caller_fp_address(Isolate::isolate_data(isolate))) = unaligned_fp;
        rt::local!(it, StackFrameIteratorForProfilerForTesting);
        StackFrameIteratorForProfilerForTesting::ctor(it, isolate, pc, unaligned_fp, sp, kNullAddress, js_entry_sp);
        *Memory::<usize>(IsolateData::fast_c_call_caller_fp_address(Isolate::isolate_data(isolate))) = kNullAddress;
        *Memory::<usize>(IsolateData::fast_c_call_caller_pc_address(Isolate::isolate_data(isolate))) = kNullAddress;
        rt::check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), V8_Fatal, c"it.done()");
    }
    // Case 5: Frameless bytecode handler PC with unaligned SP (and no LR).
    {
        let unaligned_sp = sp.wrapping_add(1);
        let embedded_data = EmbeddedData::FromBlob_Isolate_ptr(isolate);
        let bytecode_handler_pc = EmbeddedData::InstructionStartOfBytecodeHandlers(&raw const embedded_data);
        let interp_entry_pc =
            EmbeddedData::InstructionStartOf(&raw const embedded_data, builtin::InterpreterEnterAtBytecode);
        base_WriteUnalignedValue_usize_T_53_e5471::<usize>(unaligned_sp, interp_entry_pc);
        rt::local!(it, StackFrameIteratorForProfilerForTesting);
        StackFrameIteratorForProfilerForTesting::ctor(
            it,
            isolate,
            bytecode_handler_pc,
            fp,
            unaligned_sp,
            kNullAddress,
            js_entry_sp,
        );
        rt::check!(StackFrameIteratorBase::done(it as *const StackFrameIteratorBase), V8_Fatal, c"it.done()");
    }
}

pub static register_test_UnalignedFramePointer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_UnalignedFramePointer() {
    CcTest::ctor(
        register_test_UnalignedFramePointer.p(),
        Some(TestUnalignedFramePointer),
        c"../../test/cctest/test-cpu-profiler.cc".as_ptr(),
        c"UnalignedFramePointer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_UnalignedFramePointer.p());
}
