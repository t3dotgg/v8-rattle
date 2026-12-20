// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-stack-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_exception::Exception;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrI8Array, UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest,
    UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest,
    UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest,
    UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest,
    UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest,
    UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorWasmType;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_eq, check_gt_4, check_le_2, check_ne_4, cmp_eq_impl_13, cmp_ne_impl_usize, v8_fatal,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::vector_of_array_ref;
use crate::src::common::globals::ShouldThrow;
use crate::src::execution::isolate;
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::string;
use crate::src::objects::call_site_info::{CallSiteInfo, serialize_call_site_info_should_throw};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{is_js_error, is_string_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSReceiver};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::script::Script;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedStringUnion};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject};
use crate::src::wasm::wasm_opcodes::{EXPR_CALL_FUNCTION, EXPR_NOP, EXPR_UNREACHABLE};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_run_utils::{
    ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    test_execution_tier,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner_2, compile_run};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn print_stack_trace(isolate: *mut Isolate, stack: Local<StackTrace>) {
    rt::printf(
        c"Stack Trace (length %d):\n".as_ptr(),
        rt::va!(StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack))),
    );
    let mut i: i32 = 0;
    let e = StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack));
    while i != e {
        let frame = StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack), isolate, i as u32);
        let script = StackFrame::get_script_name(Local::<StackFrame>::arrow(&raw const frame));
        let func = StackFrame::get_function_name(Local::<StackFrame>::arrow(&raw const frame));
        {
            rt::temp!(t, Utf8Value);
            rt::temp!(t_2, Utf8Value);
            rt::printf(
                c"[%d] (%s) %s:%d:%d\n".as_ptr(),
                rt::va!(
                    i,
                    if script.base.base.is_empty() {
                        c"<null>".as_ptr()
                    } else {
                        Utf8Value::construct(t.p(), isolate, Local::<Value>::from_local(script));
                        Utf8Value::deref(t.live()) as *const i8
                    },
                    if func.base.base.is_empty() {
                        c"<null>".as_ptr()
                    } else {
                        Utf8Value::construct(t_2.p(), isolate, Local::<Value>::from_local(func));
                        Utf8Value::deref(t_2.live()) as *const i8
                    },
                    StackFrame::get_line_number(Local::<StackFrame>::arrow(&raw const frame)),
                    StackFrame::get_column(Local::<StackFrame>::arrow(&raw const frame))
                ),
            );
        }
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionInfo {
    pub func_name: *const i8,
    /// 1-based
    pub line_nr: i32,
    /// 1-based
    pub column: i32,
}

pub unsafe fn check_exception_infos<const N: usize, const N_2: i32>(
    i_isolate: *mut isolate::Isolate,
    exc: DirectHandle<Object>,
    exc_infos: *const [ExceptionInfo; N],
) {
    // Check that it's indeed an Error object.
    check!(is_js_error(exc.deref_object()), c"IsJSError(*exc)");
    let v8_isolate = i_isolate as *mut Isolate;
    // Extract stack frame from the exception.
    let local_exc = Utils::to_local_object(exc);
    let stack = Exception::get_stack_trace(local_exc);
    print_stack_trace(v8_isolate, stack);
    check!(!stack.base.base.is_empty(), c"!stack.IsEmpty()");
    check_eq!(
        N_2,
        StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack)),
        c"N == stack->GetFrameCount()"
    );
    for frame_nr in 0..N_2 {
        let frame = StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack), v8_isolate, frame_nr as u32);
        rt::object!(
            fun_name = Utf8Value::construct(
                v8_isolate,
                Local::<Value>::from_local(StackFrame::get_function_name(Local::<StackFrame>::arrow(&raw const frame)))
            )
        );
        let exp_ = (*(exc_infos as *const ExceptionInfo).offset(frame_nr as isize)).func_name;
        let found_ = Utf8Value::deref(fun_name) as *const i8;
        if found_.is_null() || strcmp(exp_, found_) != 0 {
            v8_fatal(
                c"Check failed: (%s) != (%s) ('%s' vs '%s').".as_ptr(),
                rt::va!(
                    c"excInfos[frameNr].func_name".as_ptr(),
                    c"*funName".as_ptr(),
                    exp_,
                    if !found_.is_null() { found_ } else { c"<null>".as_ptr() }
                ),
            );
        }
        // Line and column are 1-based in v8::StackFrame, just as in ExceptionInfo.
        check_eq!(
            (*(exc_infos as *const ExceptionInfo).offset(frame_nr as isize)).line_nr,
            StackFrame::get_line_number(Local::<StackFrame>::arrow(&raw const frame)),
            c"excInfos[frameNr].line_nr == frame->GetLineNumber()"
        );
        check_eq!(
            (*(exc_infos as *const ExceptionInfo).offset(frame_nr as isize)).column,
            StackFrame::get_column(Local::<StackFrame>::arrow(&raw const frame)),
            c"excInfos[frameNr].column == frame->GetColumn()"
        );
        let script_source = StackFrame::get_script_source(Local::<StackFrame>::arrow(&raw const frame));
        if StackFrame::is_wasm(Local::<StackFrame>::arrow(&raw const frame)) {
            check!(script_source.base.base.is_empty(), c"scriptSource.IsEmpty()");
        } else {
            check!(
                Value::is_string(Local::<String>::arrow(&raw const script_source) as *const Value),
                c"scriptSource->IsString()"
            );
        }
    }
    check_compute_location(
        i_isolate,
        exc,
        &raw const (*exc_infos)[0],
        StackTrace::get_frame(Local::<StackTrace>::arrow(&raw const stack), v8_isolate, 0),
    );
}

pub unsafe fn check_compute_location(
    i_isolate: *mut isolate::Isolate,
    exc: DirectHandle<Object>,
    top_location: *const ExceptionInfo,
    stack_frame: Local<StackFrame>,
) {
    rt::local!(loc = MessageLocation::construct());
    check!(
        isolate::Isolate::compute_location_from_simple_stack_trace(i_isolate, loc, exc),
        c"i_isolate->ComputeLocationFromSimpleStackTrace(&loc, exc)"
    );
    rt::printf(
        c"loc start: %d, end: %d\n".as_ptr(),
        rt::va!(MessageLocation::start_pos(loc), MessageLocation::end_pos(loc)),
    );
    let message = DirectHandle::<JSMessageObject>::from_handle(isolate::Isolate::create_message(
        i_isolate,
        exc,
        std::ptr::null_mut::<MessageLocation>(),
    ));
    JSMessageObject::ensure_source_positions_available(i_isolate, message);
    rt::printf(
        c"msg start: %d, end: %d, line: %d, col: %d\n".as_ptr(),
        rt::va!(
            JSMessageObject::get_start_position(message.arrow().arrow().arrow()),
            JSMessageObject::get_end_position(message.arrow().arrow().arrow()),
            JSMessageObject::get_line_number(message.arrow().arrow().arrow()),
            JSMessageObject::get_column_number(message.arrow().arrow().arrow())
        ),
    );
    check_eq!(
        MessageLocation::start_pos(loc),
        JSMessageObject::get_start_position(message.arrow().arrow().arrow()),
        c"loc.start_pos() == message->GetStartPosition()"
    );
    check_eq!(
        MessageLocation::end_pos(loc),
        JSMessageObject::get_end_position(message.arrow().arrow().arrow()),
        c"loc.end_pos() == message->GetEndPosition()"
    );
    // In the message, the line is 1-based, but the column is 0-based.
    check_eq!(
        (*top_location).line_nr,
        JSMessageObject::get_line_number(message.arrow().arrow().arrow()),
        c"topLocation.line_nr == message->GetLineNumber()"
    );
    check_le_2!(1, (*top_location).column, c"1 <= topLocation.column");
    // TODO(szuend): Remove or re-enable the following check once it is decided
    //               whether Script::PositionInfo.column should be the offset
    //               relative to the module or relative to the function.
    // CHECK_EQ(topLocation.column - 1, message->get_column_number());
    let script_source = JSMessageObject::get_source(message.arrow().arrow().arrow());
    check!(is_string_heap_object(script_source.base), c"IsString(scriptSource)");
    if StackFrame::is_wasm(Local::<StackFrame>::arrow(&raw const stack_frame)) {
        let _cmp = cmp_eq_impl_13::<u32, i32>(string::String::length(script_source.arrow()), 0);
        rt::check!(_cmp, v8_fatal, c"scriptSource->length() == 0");
    } else {
        check_gt_4!(string::String::length(script_source.arrow()), 0, c"scriptSource->length() > 0");
    }
}

/// Call from JS to wasm to JS and throw an Error from JS.
pub unsafe fn run_wasm_collect_detailed_wasm_stack_explicit_throw_from_js(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::init_isolate_once()));
    let source: *const i8 = c"(function js() {\n function a() {\n throw new Error(); };\n a(); })".as_ptr();
    let js_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(source)))),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::v_v(), js_function };
    let js_throwing_index: u32 = 0;
    rt::object!(r = WasmRunner_2::<()>::construct_manually_imported_js_function(execution_tier, &mut &raw mut import));
    // Add a nop such that we don't always get position 1.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_NOP as u8, EXPR_CALL_FUNCTION as u8, js_throwing_index as u8] as *const [u8; 3]
                as *const u8,
            __size: 3,
        },
    );
    let wasm_index_1 = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
    let f2 = WasmRunnerBase::new_function::<()>(r as *mut WasmRunnerBase, c"call_main".as_ptr());
    WasmFunctionCompiler::build(
        f2,
        initializer_list::<u8> {
            __begin: &[EXPR_CALL_FUNCTION as u8, wasm_index_1 as u8] as *const [u8; 2] as *const u8,
            __size: 2,
        },
    );
    let wasm_index_2 = WasmFunctionCompiler::function_index(f2);
    let js_wasm_wrapper =
        TestingModuleBuilder::wrap_code(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index_2);
    let js_trampoline = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(
            c"(function callFn(fn) { fn(); })".as_ptr(),
        )))),
    );
    let isolate = WasmExecutionTestBase::current_i_isolate();
    isolate::Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Context::global_object(isolate::Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let mut maybe_exc = MaybeDirectHandle::<Object>::new();
    let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_js_function(js_wasm_wrapper)];
    let return_obj_maybe = Execution::try_call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(js_trampoline),
        global,
        vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
        MessageHandling::Report,
        &raw mut maybe_exc,
    );
    check!(return_obj_maybe.is_null(), c"returnObjMaybe.is_null()");
    let expected_exceptions: [ExceptionInfo; 5] = [
        /* - */ ExceptionInfo { func_name: c"a".as_ptr(), line_nr: 3, column: 8 },
        /* - */ ExceptionInfo { func_name: c"js".as_ptr(), line_nr: 4, column: 2 },
        /* - */ ExceptionInfo { func_name: c"$main".as_ptr(), line_nr: 1, column: 8 },
        /* - */ ExceptionInfo { func_name: c"$call_main".as_ptr(), line_nr: 1, column: 21 },
        /* - */ ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
    ];
    check_exception_infos::<5, 5>(isolate, maybe_exc.to_handle_checked(), &raw const expected_exceptions);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Call from JS to wasm to JS and throw an Error from JS.
        run_wasm_collect_detailed_wasm_stack_explicit_throw_from_js(test_execution_tier::LIFTOFF);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest,
                        >::new_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_explicit_throw_from_js_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest {
    pub base: WasmExecutionTestBase,
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Call from JS to wasm to JS and throw an Error from JS.
        run_wasm_collect_detailed_wasm_stack_explicit_throw_from_js(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_explicit_throw_from_js_test_test_info()
 {
    *WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                129,
            ),
            UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest>>(TestFactoryImplVtable::<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest>::new_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_explicit_throw_from_js_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Call from JS to wasm to JS and throw an Error from JS.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Call from JS to wasm to JS and throw an Error from JS.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTestVtable {
    pub destroy: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub delete: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub set_up: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub tear_down: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub test_body: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub setup: unsafe fn(
        *mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTestVtable {
        destroy: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest::destroy,
        delete: |p0| unsafe {
            WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTestVtable {
    pub destroy: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub delete: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub set_up: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub tear_down: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub test_body: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest),
    pub setup: unsafe fn(
        *mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_VTABLE: rt::Const<
    (rt::VTable<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTestVtable {
        destroy: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest::destroy,
        delete: |p0| unsafe {
            WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Trigger a trap in wasm, stack should contain a source url.
pub unsafe fn run_wasm_collect_detailed_wasm_stack_wasm_url(execution_tier: TestExecutionTier) {
    // Create a WasmRunner with stack checks and traps enabled.
    rt::object!(
        r = WasmRunner_2::<i32>::construct_mutrtcvoid(
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            rt::literal(b"main\0")
        )
    );
    rt::object!(trap_code = VectorWasmType::construct_with_x_2(1, &(EXPR_UNREACHABLE as u8)));
    WasmRunnerBase::build_str(
        r as *mut WasmRunnerBase,
        VectorWasmType::data(trap_code),
        VectorWasmType::data(trap_code).add(VectorWasmType::size(trap_code)),
    );
    let f = WasmRunnerBase::new_function::<i32>(r as *mut WasmRunnerBase, c"call_main".as_ptr());
    WasmFunctionCompiler::build(
        f,
        initializer_list::<u8> { __begin: &[EXPR_CALL_FUNCTION as u8, 0] as *const [u8; 2] as *const u8, __size: 2 },
    );
    let wasm_index = WasmFunctionCompiler::function_index(f);
    let js_wasm_wrapper =
        TestingModuleBuilder::wrap_code(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index);
    let js_trampoline = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(
            c"(function callFn(fn) { fn(); })".as_ptr(),
        )))),
    );
    let isolate = WasmExecutionTestBase::current_i_isolate();
    isolate::Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    // Set the wasm script source url.
    let url: *const i8 = c"http://example.com/example.wasm".as_ptr();
    let source_url = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
        isolate::Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8>::from_s(url),
    ));
    Script::set_source_url(
        WasmModuleObject::script(
            WasmInstanceObject::module_object(
                TestingModuleBuilder::instance_object(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                    .arrow()
                    .arrow()
                    .arrow(),
            )
            .arrow(),
        )
        .arrow(),
        TaggedStringUnion::from_tagged::<string::String>(source_url.deref()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    // Run the js wrapper.
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Context::global_object(isolate::Isolate::context(isolate).arrow()).base.base),
        isolate,
    );
    let mut maybe_exc = MaybeDirectHandle::<Object>::new();
    let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_js_function(js_wasm_wrapper)];
    let maybe_return_obj = Execution::try_call(
        isolate,
        DirectHandle::<Object>::from_direct_handle_js_function(js_trampoline),
        global,
        vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
        MessageHandling::Report,
        &raw mut maybe_exc,
    );
    check!(maybe_return_obj.is_null(), c"maybe_return_obj.is_null()");
    let exception = maybe_exc.to_handle_checked();
    // Extract stack trace from the exception.
    let stack_trace_object = DirectHandle::<FixedArray>::from_handle(isolate::Isolate::get_simple_stack_trace(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(exception),
    ));
    check_ne_4!(
        0,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            stack_trace_object.arrow().arrow().arrow() as *const FixedArrayBase
        )),
        c"0u != stack_trace_object->length().value()"
    );
    let stack_frame = DirectHandle::<CallSiteInfo>::with_object(
        cast::<TaggedObject, Tagged<CallSiteInfo>, CallSiteInfo, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            stack_trace_object.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0,
        )),
        isolate,
    );
    let maybe_stack_trace_str = serialize_call_site_info_should_throw(isolate, stack_frame, ShouldThrow::ThrowOnError);
    check!(!maybe_stack_trace_str.is_null(), c"!maybe_stack_trace_str.is_null()");
    let stack_trace_str = maybe_stack_trace_str.to_handle_checked();
    // Check if the source_url is part of the stack trace.
    let _cmp: bool = {
        rt::temp!(t, UniquePtrI8Array);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            t_2.p(),
            (*{
                *t.p() =
                    string::String::to_c_string(stack_trace_str.arrow().arrow().arrow(), std::ptr::null_mut::<usize>());
                t.live()
            })
            .get(),
            rt::zeroed!(allocator<i8>),
        );
        cmp_ne_impl_usize(<basic_string<i8>>::find_str(t_2.live(), url, 0), usize::MAX)
    };
    rt::check!(_cmp, v8_fatal, c"std::string(stack_trace_str->ToCString().get()).find(url) != std::string::npos");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest {
    pub base: WasmExecutionTestBase,
}

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trigger a trap in wasm, stack should contain a source url.
        run_wasm_collect_detailed_wasm_stack_wasm_url(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_wasm_url_test_test_info() {
    *WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest>>(TestFactoryImplVtable::<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest>::new_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_wasm_url_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest {
    pub base: WasmExecutionTestBase,
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trigger a trap in wasm, stack should contain a source url.
        run_wasm_collect_detailed_wasm_stack_wasm_url(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_wasm_url_test_test_info() {
    *WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest>>(TestFactoryImplVtable::<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest>::new_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_wasm_url_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Trigger a trap in wasm, stack should contain a source url.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Trigger a trap in wasm, stack should contain a source url.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTestVtable {
    pub destroy: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest),
    pub delete: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest),
    pub set_up: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest),
    pub tear_down: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest),
    pub test_body: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest),
    pub setup: unsafe fn(
        *mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTestVtable {
        destroy: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest::destroy,
        delete: |p0| unsafe {
            WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTestVtable {
    pub destroy: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest),
    pub delete: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest),
    pub set_up: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest),
    pub tear_down: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest),
    pub test_body: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest),
    pub setup: unsafe fn(
        *mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTestVtable {
        destroy: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest::destroy,
        delete: |p0| unsafe {
            WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
pub unsafe fn run_wasm_collect_detailed_wasm_stack_wasm_error(execution_tier: TestExecutionTier) {
    for pos_shift in 0..3i32 {
        // Test a position with 1, 2 or 3 bytes needed to represent it.
        let unreachable_pos: i32 = 1i32.wrapping_shl((8 * pos_shift) as u32);
        // Create a WasmRunner with stack checks and traps enabled.
        rt::object!(
            r = WasmRunner_2::<i32>::construct_mutrtcvoid(
                execution_tier,
                &mut std::ptr::null_mut::<rt::c_void>(),
                rt::literal(b"main\0")
            )
        );
        rt::object!(trap_code = VectorWasmType::construct_with_x_2((unreachable_pos + 1) as usize, &(EXPR_NOP as u8)));
        *VectorWasmType::index(trap_code, unreachable_pos as usize) = EXPR_UNREACHABLE as u8;
        WasmRunnerBase::build_str(
            r as *mut WasmRunnerBase,
            VectorWasmType::data(trap_code),
            VectorWasmType::data(trap_code).add(VectorWasmType::size(trap_code)),
        );
        let wasm_index_1 = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
        let f2 = WasmRunnerBase::new_function::<i32>(r as *mut WasmRunnerBase, c"call_main".as_ptr());
        WasmFunctionCompiler::build(
            f2,
            initializer_list::<u8> {
                __begin: &[EXPR_CALL_FUNCTION as u8, 0] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        let wasm_index_2 = WasmFunctionCompiler::function_index(f2);
        let js_wasm_wrapper =
            TestingModuleBuilder::wrap_code(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index_2);
        let js_trampoline = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(
                c"(function callFn(fn) { fn(); })".as_ptr(),
            )))),
        );
        let isolate = WasmExecutionTestBase::current_i_isolate();
        isolate::Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
        let global = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(
                Context::global_object(isolate::Isolate::context(isolate).arrow()).base.base,
            ),
            isolate,
        );
        let mut maybe_exc = MaybeDirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 1] =
            [DirectHandle::<Object>::from_direct_handle_js_function(js_wasm_wrapper)];
        let maybe_return_obj = Execution::try_call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(js_trampoline),
            global,
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
            MessageHandling::Report,
            &raw mut maybe_exc,
        );
        check!(maybe_return_obj.is_null(), c"maybe_return_obj.is_null()");
        let exception = maybe_exc.to_handle_checked();
        let main_offset = (*TestingModuleBuilder::get_function_at(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            wasm_index_1 as i32,
        ))
        .code
        .offset() as i32;
        let call_main_offset = (*TestingModuleBuilder::get_function_at(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            wasm_index_2 as i32,
        ))
        .code
        .offset() as i32;
        // Column is 1-based, so add 1 for the expected wasm output. Line number
        // is always 1.
        let expected_main_pos =
            unreachable_pos.wrapping_add(main_offset).wrapping_add(MAIN_LOCALS_LENGTH).wrapping_add(1);
        let expected_call_main_pos = call_main_offset.wrapping_add(MAIN_LOCALS_LENGTH).wrapping_add(1);
        let expected_exceptions: [ExceptionInfo; 3] = [
            /* - */ ExceptionInfo { func_name: c"$main".as_ptr(), line_nr: 1, column: expected_main_pos },
            /* - */
            ExceptionInfo { func_name: c"$call_main".as_ptr(), line_nr: 1, column: expected_call_main_pos },
            /* - */ ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
        ];
        check_exception_infos::<3, 3>(isolate, exception, &raw const expected_exceptions);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest {
    pub base: WasmExecutionTestBase,
}

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
        run_wasm_collect_detailed_wasm_stack_wasm_error(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_wasm_error_test_test_info() {
    *WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CollectDetailedWasmStack_WasmError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest>>(TestFactoryImplVtable::<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest>::new_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_wasm_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest {
    pub base: WasmExecutionTestBase,
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
        run_wasm_collect_detailed_wasm_stack_wasm_error(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_wasm_error_test_test_info() {
    *WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CollectDetailedWasmStack_WasmError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-stack-unittest.cc".as_ptr(),
                236,
            ),
            UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest>>(TestFactoryImplVtable::<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest>::new_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_wasm_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const MAIN_LOCALS_LENGTH: i32 = 1;

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTestVtable {
    pub destroy: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest),
    pub delete: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest),
    pub set_up: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest),
    pub tear_down: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest),
    pub test_body: unsafe fn(*mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest),
    pub setup: unsafe fn(
        *mut WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTestVtable {
        destroy: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest::destroy,
        delete: |p0| unsafe {
            WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTestVtable {
    pub destroy: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest),
    pub delete: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest),
    pub set_up: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest),
    pub tear_down: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest),
    pub test_body: unsafe fn(*mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest),
    pub setup: unsafe fn(
        *mut WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTestVtable {
        destroy: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest::destroy,
        delete: |p0| unsafe {
            WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
