// Copyright 2011 the V8 project authors. All rights reserved.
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
// Tests of profiler-related functions from log.h
//
// From test/unittests/logging/log-stack-tracer-unittest.cc

use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_internal::SMI_VALUE_SIZE;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrExtension, UniquePtrLogStackTracerTestCFromJSStackTraceTest, UniquePtrLogStackTracerTestJsEntrySpTest,
    UniquePtrLogStackTracerTestPureCStackTraceTest, UniquePtrLogStackTracerTestPureJSStackTraceTest,
    UniquePtrTraceExtension, allocator, make_unique, make_unique_2,
};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::src::api::api::{Utils, register_extension, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, check_eq_3, cmp_eq_impl_13, v8_fatal};
use crate::src::base::strings::sn_print_f;
use crate::src::execution::isolate;
use crate::src::execution::frames::{StackFrame, StackFrameIterator, StackFrameVtable};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::objects::objects;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::profiler::tick_sample::TickSample;
use crate::test_::unittests::api::api_test_utils::{compile_run_str, v8_int, v8_str};
use crate::test_::unittests::copies::src::base::logging::cmp_gt_impl_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::logging::trace_extension::TraceExtension;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn new_trace_context(isolate: *mut Isolate) -> Local<Context> {
    if NEW_TRACE_CONTEXT_REGISTERED_GUARD.begin() {
        *NEW_TRACE_CONTEXT_REGISTERED.p() = {
            rt::temp!(t, UniquePtrTraceExtension);
            *t.p() = make_unique_2::<TraceExtension>();
            register_extension(UniquePtrExtension::from_unique_ptr::<UniquePtrTraceExtension, TraceExtension>(
                t.live(),
            ));
            true
        };
        NEW_TRACE_CONTEXT_REGISTERED_GUARD.end();
    }
    let mut extension_names: [*const i8; 1] = [c"v8/trace".as_ptr()];
    let mut config = ExtensionConfiguration::with_name_count(1, &raw mut extension_names as *mut *const i8);
    Context::make(
        isolate,
        &raw mut config,
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    )
}

pub static NEW_TRACE_CONTEXT_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub static NEW_TRACE_CONTEXT_REGISTERED_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn is_address_within_func_code(
    function: Tagged<JSFunction>,
    isolate: *mut isolate::Isolate,
    addr: *mut rt::c_void,
) -> bool {
    let code = JSFunction::abstract_code(function.arrow(), isolate);
    AbstractCode::contains(code.arrow(), isolate, addr as usize)
}

pub unsafe fn is_address_within_func_code_context(
    context: Local<Context>,
    isolate: *mut isolate::Isolate,
    func_name: *const i8,
    addr: *mut rt::c_void,
) -> bool {
    let func = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
        context,
        Local::<Value>::from_local(v8_str(func_name)),
    ));
    check!(Value::is_function(Local::<Value>::arrow(&raw const func)), c"func->IsFunction()");
    let js_func = cast::<TaggedObject, Tagged<JSFunction>, JSFunction, objects::Object>(
        Utils::open_direct_handle_data(Local::<Value>::deref(&raw const func) as *const Data).deref_object(),
    );
    is_address_within_func_code(js_func, isolate, addr)
}

/// This C++ function is called as a constructor, to grab the frame pointer
/// from the calling function.  When this function runs, the stack contains
/// a C_Entry frame and a Construct frame above the calling function's frame.
pub unsafe fn construct_call(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
    rt::local!(frame_iterator = StackFrameIterator::construct(isolate));
    check!(StackFrame::is_exit(StackFrameIterator::frame(frame_iterator)) || StackFrame::is_builtin_exit(StackFrameIterator::frame(frame_iterator)) || StackFrame::is_api_callback_exit(StackFrameIterator::frame(frame_iterator)), c"frame_iterator.frame()->is_exit() || frame_iterator.frame()->is_builtin_exit() || frame_iterator.frame()->is_api_callback_exit()");
    StackFrameIterator::advance(frame_iterator);
    check!(
        StackFrame::is_construct(StackFrameIterator::frame(frame_iterator))
            || StackFrame::is_fast_construct(StackFrameIterator::frame(frame_iterator)),
        c"frame_iterator.frame()->is_construct() || frame_iterator.frame()->is_fast_construct()"
    );
    StackFrameIterator::advance(frame_iterator);
    let object = StackFrameIterator::frame(frame_iterator) as *const StackFrame;
    if ((**(object as *const *const StackFrameVtable)).type_)(object) == StackFrame::STUB {
        // Skip over bytecode handler frame.
        StackFrameIterator::advance(frame_iterator);
    }
    let calling_frame = StackFrameIterator::frame(frame_iterator);
    check!(StackFrame::is_javascript(calling_frame), c"calling_frame->is_javascript()");
    let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
    let mut fp = StackFrame::fp(calling_frame);
    let smi_value_mask: usize = (1 << (SMI_VALUE_SIZE - 1)) - 1;
    let low_bits = (fp & smi_value_mask) as i32;
    fp >>= SMI_VALUE_SIZE - 1;
    let high_bits = (fp & smi_value_mask) as i32;
    fp >>= SMI_VALUE_SIZE - 1;
    // Ensure all the bits are successfully encoded.
    let _cmp = cmp_eq_impl_13::<usize, i32>(fp, 0);
    rt::check!(_cmp, v8_fatal, c"fp == 0");
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&FunctionCallbackInfo::<Value>::this_(info)),
        context,
        Local::<Value>::from_local(v8_str(c"low_bits".as_ptr())),
        Local::<Value>::from_local_integer(v8_int(low_bits)),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&FunctionCallbackInfo::<Value>::this_(info)),
        context,
        Local::<Value>::from_local(v8_str(c"high_bits".as_ptr())),
        Local::<Value>::from_local_integer(v8_int(high_bits)),
    ));
    ReturnValue::<Value>::set_local::<Object>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        FunctionCallbackInfo::<Value>::this_(info),
    );
}

/// Use the API to create a JSFunction object that calls the above C++ function.
pub unsafe fn create_frame_pointer_grabber_constructor(context: Local<Context>, constructor_name: *const i8) {
    let constructor_template = FunctionTemplate::make(
        Isolate::get_current(),
        Some(construct_call),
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
        Local::<FunctionTemplate>::arrow(&raw const constructor_template),
        v8_str(c"FPGrabber".as_ptr()),
    );
    let fun = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const constructor_template),
        context,
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
        context,
        Local::<Value>::from_local(v8_str(constructor_name)),
        Local::<Value>::from_local_function(fun),
    ));
}

/// Creates a global function named 'func_name' that calls the tracing
/// function 'trace_func_name' with an actual EBP register value,
/// encoded as one or two Smis.
pub unsafe fn create_trace_caller_function(context: Local<Context>, func_name: *const i8, trace_func_name: *const i8) {
    rt::local!(trace_call_buf, array<i8, 256>);
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 256>, 256>(trace_call_buf),
        c"function %s() {  fp = new FPGrabber();  %s(fp.low_bits, fp.high_bits);}".as_ptr(),
        rt::va!(func_name, trace_func_name),
    );
    // Create the FPGrabber function, which grabs the caller's frame pointer
    // when called as a constructor.
    create_frame_pointer_grabber_constructor(context, c"FPGrabber".as_ptr());
    // Compile the script.
    compile_run_str(array::<i8, 256>::data(trace_call_buf));
}

/// This test verifies that stack tracing works when called during
/// execution of a native function called from JS code. In this case,
/// TickSample::Trace uses Isolate::c_entry_fp as a starting point for stack
/// walking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestCFromJSStackTraceTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LogStackTracerTestCFromJSStackTraceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // BUG(1303) Inlining of JSFuncDoTrace() in js_trace below breaks this test.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, false);
        rt::local!(sample = TickSample::construct());
        TraceExtension::init_trace_env(sample);
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let context =
            new_trace_context(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
        rt::object!(context_scope = ContextScope::construct(context));
        // Create global function JSFuncDoTrace which calls
        // extension function trace() with the current frame pointer value.
        create_trace_caller_function(context, c"JSFuncDoTrace".as_ptr(), c"trace".as_ptr());
        let result = compile_run_str(c"function JSTrace() {         JSFuncDoTrace();};\nJSTrace();\ntrue;".as_ptr());
        check!(!result.base.base.is_empty(), c"!result.IsEmpty()");
        // When stack tracer is invoked, the stack should look as follows:
        // script [JS]
        //   js_trace() [JS]
        //     JSFuncDoTrace() [JS] [captures EBP value and encodes it as Smi]
        //       trace(EBP) [native (extension)]
        //         do_trace(EBP) [native]
        //           TickSample::Trace

        check!((*sample).has_external_callback, c"sample.has_external_callback");
        check_eq_3!(rt::fn_address(TraceExtension::trace as unsafe fn(*const FunctionCallbackInfo<Value>)), *(*sample).external_callback_entry() as usize, c"(reinterpret_cast<v8::internal::Address>(i::TraceExtension::Trace)) == reinterpret_cast<Address>(sample.external_callback_entry)");
        // Stack tracing will start from the first JS function, i.e. "JSFuncDoTrace"
        let base: u32 = 0;
        let _cmp = cmp_gt_impl_u16((*sample).frames_count, base + 1);
        rt::check!(_cmp, v8_fatal, c"sample.frames_count > base + 1");
        check!(is_address_within_func_code_context(context, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"JSFuncDoTrace".as_ptr(), *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(base as isize)), c"IsAddressWithinFuncCode(context, i_isolate(), \"JSFuncDoTrace\", sample.stack[base + 0])");
        check!(is_address_within_func_code_context(context, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"JSTrace".as_ptr(), *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset((base + 1) as isize)), c"IsAddressWithinFuncCode(context, i_isolate(), \"JSTrace\", sample.stack[base + 1])");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogStackTracerTestCFromJSStackTraceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CFromJSStackTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(), 159
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(), 159
            ),
            UniquePtrLogStackTracerTestCFromJSStackTraceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogStackTracerTestCFromJSStackTraceTest>>(TestFactoryImplVtable::<LogStackTracerTestCFromJSStackTraceTest>::new_log_stack_tracer_test_c_from_js_stack_trace_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTestCFromJSStackTraceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LOG_STACK_TRACER_TEST_C_FROM_JS_STACK_TRACE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // This test verifies that stack tracing works when called during
        // execution of a native function called from JS code. In this case,
        // TickSample::Trace uses Isolate::c_entry_fp as a starting point for stack
        // walking.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestCFromJSStackTraceTestVtable {
    pub destroy: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub delete: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub set_up: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub tear_down: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub test_body: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest),
    pub setup: unsafe fn(*mut LogStackTracerTestCFromJSStackTraceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_STACK_TRACER_TEST_C_FROM_JS_STACK_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTestCFromJSStackTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogStackTracerTestCFromJSStackTraceTestVtable {
        destroy: LogStackTracerTestCFromJSStackTraceTest::destroy,
        delete: |p0| unsafe {
            LogStackTracerTestCFromJSStackTraceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogStackTracerTestCFromJSStackTraceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// This test verifies that stack tracing works when called during
/// execution of JS code. However, as calling TickSample::Trace requires
/// entering native code, we can only emulate pure JS by erasing
/// Isolate::c_entry_fp value. In this case, TickSample::Trace uses passed frame
/// pointer value as a starting point for stack walking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestPureJSStackTraceTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LogStackTracerTestPureJSStackTraceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This test does not pass with inlining enabled since inlined functions
        // don't appear in the stack trace.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, false);
        rt::local!(sample = TickSample::construct());
        TraceExtension::init_trace_env(sample);
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let context =
            new_trace_context(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
        rt::object!(context_scope = ContextScope::construct(context));
        // Create global function JSFuncDoTrace which calls
        // extension function js_trace() with the current frame pointer value.
        create_trace_caller_function(context, c"JSFuncDoTrace".as_ptr(), c"js_trace".as_ptr());
        let result = compile_run_str(c"function JSTrace() {         JSFuncDoTrace();};\nfunction OuterJSTrace() {         JSTrace();};\nOuterJSTrace();\ntrue;".as_ptr());
        check!(!result.base.base.is_empty(), c"!result.IsEmpty()");
        // When stack tracer is invoked, the stack should look as follows:
        // script [JS]
        //   OuterJSTrace() [JS]
        //     js_trace() [JS]
        //       JSFuncDoTrace() [JS]
        //         js_trace(EBP) [native (extension)]
        //           do_trace_hide_c_entry_fp_address(EBP) [native]
        //             TickSample::Trace
        //

        check!((*sample).has_external_callback, c"sample.has_external_callback");
        check_eq_3!(rt::fn_address(TraceExtension::js_trace as unsafe fn(*const FunctionCallbackInfo<Value>)), *(*sample).external_callback_entry() as usize, c"(reinterpret_cast<v8::internal::Address>(i::TraceExtension::JSTrace)) == reinterpret_cast<Address>(sample.external_callback_entry)");
        // Stack sampling will start from the caller of JSFuncDoTrace, i.e. "JSTrace"
        let base: u32 = 0;
        let _cmp = cmp_gt_impl_u16((*sample).frames_count, base + 1);
        rt::check!(_cmp, v8_fatal, c"sample.frames_count > base + 1");
        check!(is_address_within_func_code_context(context, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"JSTrace".as_ptr(), *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset(base as isize)), c"IsAddressWithinFuncCode(context, i_isolate(), \"JSTrace\", sample.stack[base + 0])");
        check!(is_address_within_func_code_context(context, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"OuterJSTrace".as_ptr(), *(&raw mut (*sample).stack as *mut *mut rt::c_void).offset((base + 1) as isize)), c"IsAddressWithinFuncCode(context, i_isolate(), \"OuterJSTrace\", sample.stack[base + 1])");
    }
}

pub static LOG_STACK_TRACER_TEST_PURE_JS_STACK_TRACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_stack_tracer_test_pure_js_stack_trace_test_test_info() {
    *LOG_STACK_TRACER_TEST_PURE_JS_STACK_TRACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogStackTracerTestPureJSStackTraceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PureJSStackTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(), 207
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(), 207
            ),
            UniquePtrLogStackTracerTestPureJSStackTraceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogStackTracerTestPureJSStackTraceTest>>(TestFactoryImplVtable::<LogStackTracerTestPureJSStackTraceTest>::new_log_stack_tracer_test_pure_js_stack_trace_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTestPureJSStackTraceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LOG_STACK_TRACER_TEST_PURE_JS_STACK_TRACE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // This test verifies that stack tracing works when called during
        // execution of JS code. However, as calling TickSample::Trace requires
        // entering native code, we can only emulate pure JS by erasing
        // Isolate::c_entry_fp value. In this case, TickSample::Trace uses passed frame
        // pointer value as a starting point for stack walking.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestPureJSStackTraceTestVtable {
    pub destroy: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub delete: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub set_up: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub tear_down: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub test_body: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest),
    pub setup: unsafe fn(*mut LogStackTracerTestPureJSStackTraceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_STACK_TRACER_TEST_PURE_JS_STACK_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTestPureJSStackTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogStackTracerTestPureJSStackTraceTestVtable {
        destroy: LogStackTracerTestPureJSStackTraceTest::destroy,
        delete: |p0| unsafe {
            LogStackTracerTestPureJSStackTraceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogStackTracerTestPureJSStackTraceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn c_func_do_trace(dummy_param: u8) {
    let fp = rt::frame_address() as usize;
    TraceExtension::do_trace(fp);
}

pub unsafe fn c_func(depth: i32) -> i32 {
    if depth <= 0 {
        c_func_do_trace(0);
        0
    } else {
        c_func(depth - 1).wrapping_add(1)
    }
}

/// This test verifies that stack tracing doesn't crash when called on
/// pure native code. TickSample::Trace only unrolls JS code, so we can't
/// get any meaningful info here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestPureCStackTraceTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LogStackTracerTestPureCStackTraceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(sample = TickSample::construct());
        TraceExtension::init_trace_env(sample);
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let context =
            new_trace_context(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
        rt::object!(context_scope = ContextScope::construct(context));
        // Check that sampler doesn't crash
        check_eq!(10, c_func(10), c"10 == CFunc(10)");
    }
}

pub static LOG_STACK_TRACER_TEST_PURE_C_STACK_TRACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_stack_tracer_test_pure_c_stack_trace_test_test_info() {
    *LOG_STACK_TRACER_TEST_PURE_C_STACK_TRACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogStackTracerTestPureCStackTraceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PureCStackTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    281,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(), 281
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(), 281
            ),
            UniquePtrLogStackTracerTestPureCStackTraceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogStackTracerTestPureCStackTraceTest>>(TestFactoryImplVtable::<LogStackTracerTestPureCStackTraceTest>::new_log_stack_tracer_test_pure_c_stack_trace_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTestPureCStackTraceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LOG_STACK_TRACER_TEST_PURE_C_STACK_TRACE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // This test verifies that stack tracing doesn't crash when called on
        // pure native code. TickSample::Trace only unrolls JS code, so we can't
        // get any meaningful info here.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestPureCStackTraceTestVtable {
    pub destroy: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub delete: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub set_up: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub tear_down: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub test_body: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest),
    pub setup: unsafe fn(*mut LogStackTracerTestPureCStackTraceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_STACK_TRACER_TEST_PURE_C_STACK_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTestPureCStackTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogStackTracerTestPureCStackTraceTestVtable {
        destroy: LogStackTracerTestPureCStackTraceTest::destroy,
        delete: |p0| unsafe {
            LogStackTracerTestPureCStackTraceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogStackTracerTestPureCStackTraceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestJsEntrySpTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl LogStackTracerTestJsEntrySpTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let context =
            new_trace_context(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
        rt::object!(context_scope = ContextScope::construct(context));
        check!(TraceExtension::get_js_entry_sp() == 0, c"!i::TraceExtension::GetJsEntrySp()");
        compile_run_str(c"a = 1; b = a + 1;".as_ptr());
        check!(TraceExtension::get_js_entry_sp() == 0, c"!i::TraceExtension::GetJsEntrySp()");
        compile_run_str(c"js_entry_sp();".as_ptr());
        check!(TraceExtension::get_js_entry_sp() == 0, c"!i::TraceExtension::GetJsEntrySp()");
        compile_run_str(c"js_entry_sp_level2();".as_ptr());
        check!(TraceExtension::get_js_entry_sp() == 0, c"!i::TraceExtension::GetJsEntrySp()");
    }
}

pub static LOG_STACK_TRACER_TEST_JS_ENTRY_SP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_log_stack_tracer_test_js_entry_sp_test_test_info() {
    *LOG_STACK_TRACER_TEST_JS_ENTRY_SP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLogStackTracerTestJsEntrySpTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LogStackTracerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JsEntrySp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(), 291
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/logging/log-stack-tracer-unittest.cc".as_ptr(), 291
            ),
            UniquePtrLogStackTracerTestJsEntrySpTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LogStackTracerTestJsEntrySpTest>>(TestFactoryImplVtable::<LogStackTracerTestJsEntrySpTest>::new_log_stack_tracer_test_js_entry_sp_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LogStackTracerTestJsEntrySpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const LOG_STACK_TRACER_TEST_JS_ENTRY_SP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogStackTracerTestJsEntrySpTestVtable {
    pub destroy: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub delete: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub set_up: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub tear_down: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub test_body: unsafe fn(*mut LogStackTracerTestJsEntrySpTest),
    pub setup: unsafe fn(*mut LogStackTracerTestJsEntrySpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOG_STACK_TRACER_TEST_JS_ENTRY_SP_TEST_VTABLE: rt::Const<(
    rt::VTable<LogStackTracerTestJsEntrySpTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LogStackTracerTestJsEntrySpTestVtable {
        destroy: LogStackTracerTestJsEntrySpTest::destroy,
        delete: |p0| unsafe {
            LogStackTracerTestJsEntrySpTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LogStackTracerTestJsEntrySpTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
