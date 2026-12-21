// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-stack-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_exception::Exception;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::Utf8Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest,
    UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest,
    UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest,
    UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest,
    UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest,
    UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_eq_3, check_gt_2, check_le, check_ne, v8_fatal};
use crate::src::base::vector::vector_of_2;
use crate::src::common::globals::ShouldThrow;
use crate::src::execution::isolate;
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::call_site_info::{CallSiteInfo, serialize_call_site_info_should_throw};
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{is_js_error, is_string_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSReceiver};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::wasm::wasm_opcodes::{EXPR_CALL_FUNCTION, EXPR_NOP, EXPR_UNREACHABLE};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_run_utils::{ManuallyImportedJSFunction, TestExecutionTier, test_execution_tier};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner0, compile_run};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_stack_trace(isolate: Ptr<Isolate>, stack: Local<StackTrace>) {
    rt::printf(c"Stack Trace (length %d):\n".p(), rt::va!(stack.get_frame_count()));
    let mut i: i32 = 0;
    let e = stack.get_frame_count();
    while i != e {
        {
            let frame = stack.get_frame(isolate, i as u32);
            let script = frame.get_script_name();
            let func = frame.get_function_name();
            rt::temp!(t, Utf8Value);
            rt::temp!(t_2, Utf8Value);
            rt::printf(
                c"[%d] (%s) %s:%d:%d\n".p(),
                rt::va!(
                    i,
                    if script.base.is_empty() {
                        c"<null>".p()
                    } else {
                        t.p().construct(isolate, Local::from_local(script));
                        (*t.live()).deref_mut()
                    },
                    if func.base.is_empty() {
                        c"<null>".p()
                    } else {
                        t_2.p().construct(isolate, Local::from_local(func));
                        (*t_2.live()).deref_mut()
                    },
                    frame.get_line_number(),
                    frame.get_column()
                ),
            );
        }
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionInfo {
    pub func_name: Ptr<i8>,
    /// 1-based
    pub line_nr: i32,
    /// 1-based
    pub column: i32,
}

pub unsafe fn check_exception_infos<const N_2: i32, const N: usize>(
    i_isolate: Ptr<isolate::Isolate>,
    exc: DirectHandle<Object, Handle<Object>>,
    exc_infos: Ptr<[ExceptionInfo; N]>,
) {
    // Check that it's indeed an Error object.
    check!(is_js_error(exc.deref_object()), c"IsJSError(*exc)");
    let v8_isolate = i_isolate.cast::<Isolate>();
    // Extract stack frame from the exception.
    let local_exc = Utils::to_local_object(exc);
    let stack = Exception::get_stack_trace(local_exc);
    print_stack_trace(v8_isolate, stack);
    check!(!stack.base.is_empty(), c"!stack.IsEmpty()");
    check_eq!(N_2, stack.get_frame_count(), c"N == stack->GetFrameCount()");
    for frame_nr in 0..N_2 {
        let frame = stack.get_frame(v8_isolate, frame_nr as u32);
        rt::object!(fun_name = Utf8Value::construct(v8_isolate, Local::from_local(frame.get_function_name())));
        let exp_ = exc_infos.cast::<ExceptionInfo>().offset(frame_nr as isize).func_name;
        let found_ = (*fun_name).deref_mut();
        // DCHECK_NOT_NULL(exp);
        if found_.is_null() || strcmp(exp_.raw(), found_.raw()) != 0 {
            v8_fatal(
                c"Check failed: (%s) != (%s) ('%s' vs '%s').".p(),
                rt::va!(
                    c"excInfos[frameNr].func_name".p(),
                    c"*funName".p(),
                    exp_,
                    if !found_.is_null() { found_ } else { c"<null>".p() }
                ),
            );
        }
        // Line and column are 1-based in v8::StackFrame, just as in ExceptionInfo.
        check_eq!(
            exc_infos.cast::<ExceptionInfo>().offset(frame_nr as isize).line_nr,
            frame.get_line_number(),
            c"excInfos[frameNr].line_nr == frame->GetLineNumber()"
        );
        check_eq!(
            exc_infos.cast::<ExceptionInfo>().offset(frame_nr as isize).column,
            frame.get_column(),
            c"excInfos[frameNr].column == frame->GetColumn()"
        );
        let script_source = frame.get_script_source();
        if frame.is_wasm() {
            check!(script_source.base.is_empty(), c"scriptSource.IsEmpty()");
        } else {
            check!(script_source.is_string(), c"scriptSource->IsString()");
        }
    }
    check_compute_location(i_isolate, exc, exc_infos[0].p(), stack.get_frame(v8_isolate, 0));
}

pub unsafe fn check_compute_location(
    i_isolate: Ptr<isolate::Isolate>,
    exc: DirectHandle<Object, Handle<Object>>,
    top_location: Ptr<ExceptionInfo>,
    stack_frame: Local<StackFrame>,
) {
    rt::local!(loc = MessageLocation::construct());
    check!(
        i_isolate.compute_location_from_simple_stack_trace(loc, exc),
        c"i_isolate->ComputeLocationFromSimpleStackTrace(&loc, exc)"
    );
    rt::printf(c"loc start: %d, end: %d\n".p(), rt::va!(loc.start_pos(), loc.end_pos()));
    let message = <DirectHandle<JSMessageObject>>::from_handle(i_isolate.create_message(exc, Ptr::null()));
    JSMessageObject::ensure_source_positions_available(i_isolate, message);
    rt::printf(
        c"msg start: %d, end: %d, line: %d, col: %d\n".p(),
        rt::va!(
            message.get_start_position(),
            message.get_end_position(),
            message.get_line_number(),
            message.get_column_number()
        ),
    );
    check_eq!(loc.start_pos(), message.get_start_position(), c"loc.start_pos() == message->GetStartPosition()");
    check_eq!(loc.end_pos(), message.get_end_position(), c"loc.end_pos() == message->GetEndPosition()");
    // In the message, the line is 1-based, but the column is 0-based.
    check_eq!(top_location.line_nr, message.get_line_number(), c"topLocation.line_nr == message->GetLineNumber()");
    check_le!(1, top_location.column, c"1 <= topLocation.column");
    // TODO(szuend): Remove or re-enable the following check once it is decided
    //               whether Script::PositionInfo.column should be the offset
    //               relative to the module or relative to the function.
    // CHECK_EQ(topLocation.column - 1, message->get_column_number());
    let script_source = message.get_source();
    check!(is_string_heap_object(script_source.base), c"IsString(scriptSource)");
    if stack_frame.is_wasm() {
        check_eq_3!(script_source.length(), 0, c"scriptSource->length() == 0");
    } else {
        check_gt_2!(script_source.length(), 0, c"scriptSource->length() > 0");
    }
}

/// Call from JS to wasm to JS and throw an Error from JS.
pub unsafe fn run_wasm_collect_detailed_wasm_stack_explicit_throw_from_js(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::init_isolate_once()));
    let source = c"(function js() {\n function a() {\n throw new Error(); };\n a(); })".p();
    let js_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        Local::<Function>::cast(compile_run(source)).deref(),
    ));
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::v_v(), js_function };
    let js_throwing_index: u32 = 0;
    rt::object!(
        r = WasmRunner0::<()>::construct_manually_imported_js_function(execution_tier, Ptr::to(&mut import.p()))
    );
    // Add a nop such that we don't always get position 1.
    r.build(initializer_list::of(&[EXPR_NOP as u8, EXPR_CALL_FUNCTION as u8, js_throwing_index as u8]));
    let wasm_index_1 = r.function().func_index;
    let f2 = r.new_function::<()>(c"call_main".p());
    f2.build(initializer_list::of(&[EXPR_CALL_FUNCTION as u8, wasm_index_1 as u8]));
    let wasm_index_2 = f2.function_index();
    let js_wasm_wrapper = r.builder().wrap_code(wasm_index_2);
    let js_trampoline =
        cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            Local::<Function>::cast(compile_run(c"(function callFn(fn) { fn(); })".p())).deref(),
        ));
    let isolate = WasmExecutionTestBase::current_i_isolate();
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let mut maybe_exc = MaybeDirectHandle::<Object>::new();
    let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
        [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(js_wasm_wrapper)];
    let return_obj_maybe = Execution::try_call(
        isolate,
        DirectHandle::from_direct_handle_js_function(js_trampoline),
        global,
        vector_of_2(args.p()).to_vector(),
        MessageHandling::Report,
        maybe_exc.p(),
    );
    check!(return_obj_maybe.is_null(), c"returnObjMaybe.is_null()");
    let expected_exceptions: [ExceptionInfo; 5] = [
        /* - */ ExceptionInfo { func_name: c"a".p(), line_nr: 3, column: 8 },
        /* - */ ExceptionInfo { func_name: c"js".p(), line_nr: 4, column: 2 },
        /* - */ ExceptionInfo { func_name: c"$main".p(), line_nr: 1, column: 8 },
        /* - */ ExceptionInfo { func_name: c"$call_main".p(), line_nr: 1, column: 21 },
        /* - */ ExceptionInfo { func_name: c"callFn".p(), line_nr: 1, column: 24 },
    ];
    check_exception_infos::<5, _>(isolate, maybe_exc.to_handle_checked_2(), expected_exceptions.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest, base: WasmExecutionTestBase);

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest {
    pub unsafe fn test_body(&self) {
        // Call from JS to wasm to JS and throw an Error from JS.
        run_wasm_collect_detailed_wasm_stack_explicit_throw_from_js(test_execution_tier::LIFTOFF);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_CollectDetailedWasmStack_ExplicitThrowFromJs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 129), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest>(TestFactoryImpl::<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest>::new_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_explicit_throw_from_js_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest, base: WasmExecutionTestBase);

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest {
    pub unsafe fn test_body(&self) {
        // Call from JS to wasm to JS and throw an Error from JS.
        run_wasm_collect_detailed_wasm_stack_explicit_throw_from_js(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_explicit_throw_from_js_test_test_info()
 {
    *WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_CollectDetailedWasmStack_ExplicitThrowFromJs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 129), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest>(TestFactoryImpl::<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest>::new_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_explicit_throw_from_js_test())).0).release().cast())
    };
}

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_VTABLE
        ));
        // Call from JS to wasm to JS and throw an Error from JS.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_EXPLICIT_THROW_FROM_JS_TEST_VTABLE
        ));
        // Call from JS to wasm to JS and throw an Error from JS.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackExplicitThrowFromJsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackExplicitThrowFromJsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Trigger a trap in wasm, stack should contain a source url.
pub unsafe fn run_wasm_collect_detailed_wasm_stack_wasm_url(execution_tier: TestExecutionTier) {
    // Create a WasmRunner with stack checks and traps enabled.
    rt::object!(
        r = WasmRunner0::<i32>::construct_ptrrtcvoid(
            execution_tier,
            Ptr::to(&mut Ptr::null()),
            Ptr::new(rt::literal(b"main\0"))
        )
    );
    rt::scoped!(vector<u8, allocator<u8>>, trap_code = vector::with_n_and_value_2(1, Ptr::to(&mut (EXPR_UNREACHABLE as u8))));
    r.build_str(trap_code.data_mut(), trap_code.data_mut().add(trap_code.size()));
    let f = r.new_function::<i32>(c"call_main".p());
    f.build(initializer_list::of(&[EXPR_CALL_FUNCTION as u8, 0]));
    let wasm_index = f.function_index();
    let js_wasm_wrapper = r.builder().wrap_code(wasm_index);
    let js_trampoline =
        cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            Local::<Function>::cast(compile_run(c"(function callFn(fn) { fn(); })".p())).deref(),
        ));
    let isolate = WasmExecutionTestBase::current_i_isolate();
    isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
    // Set the wasm script source url.
    let url = c"http://example.com/example.wasm".p();
    let source_url =
        <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::from_value(url)));
    r.builder()
        .instance_object()
        .module_object()
        .script()
        .set_source_url(TaggedUnion::from_tagged(source_url.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    // Run the js wrapper.
    let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
        isolate,
    );
    let mut maybe_exc = MaybeDirectHandle::<Object>::new();
    let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
        [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(js_wasm_wrapper)];
    let maybe_return_obj = Execution::try_call(
        isolate,
        DirectHandle::from_direct_handle_js_function(js_trampoline),
        global,
        vector_of_2(args.p()).to_vector(),
        MessageHandling::Report,
        maybe_exc.p(),
    );
    check!(maybe_return_obj.is_null(), c"maybe_return_obj.is_null()");
    let exception = maybe_exc.to_handle_checked_2();
    // Extract stack trace from the exception.
    let stack_trace_object =
        <DirectHandle<FixedArray>>::from_handle(
            isolate.get_simple_stack_trace(cast::<JSReceiver, Object, _, _>(exception)),
        );
    check_ne!(
        0,
        *Ptr::to(&mut stack_trace_object.length()).value_move(),
        c"0u != stack_trace_object->length().value()"
    );
    let stack_frame = <DirectHandle<CallSiteInfo>>::with_object(
        cast::<CallSiteInfo, Object, _, Tagged<CallSiteInfo>>(stack_trace_object.get(0)),
        isolate,
    );
    let maybe_stack_trace_str = serialize_call_site_info_should_throw(isolate, stack_frame, ShouldThrow::ThrowOnError);
    check!(!maybe_stack_trace_str.is_null(), c"!maybe_stack_trace_str.is_null()");
    let stack_trace_str = maybe_stack_trace_str.to_handle_checked();
    // Check if the source_url is part of the stack trace.
    check_ne!(
        rt::scoped(string::with_value(
            rt::scoped(stack_trace_str.to_c_string(Ptr::null())).0.get(),
            rt::zeroed!(allocator<i8>)
        ))
        .0
        .find_str(url, 0),
        c"std::string(stack_trace_str->ToCString().get()).find(url) != std::string::npos"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest, base: WasmExecutionTestBase);

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest {
    pub unsafe fn test_body(&self) {
        // Trigger a trap in wasm, stack should contain a source url.
        run_wasm_collect_detailed_wasm_stack_wasm_url(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_wasm_url_test_test_info() {
    *WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_CollectDetailedWasmStack_WasmUrl".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 178), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest>(TestFactoryImpl::<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest>::new_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_wasm_url_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest, base: WasmExecutionTestBase);

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest {
    pub unsafe fn test_body(&self) {
        // Trigger a trap in wasm, stack should contain a source url.
        run_wasm_collect_detailed_wasm_stack_wasm_url(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_wasm_url_test_test_info() {
    *WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_CollectDetailedWasmStack_WasmUrl".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 178), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest>(TestFactoryImpl::<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest>::new_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_wasm_url_test())).0).release().cast())
    };
}

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_VTABLE));
        // Trigger a trap in wasm, stack should contain a source url.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_URL_TEST_VTABLE));
        // Trigger a trap in wasm, stack should contain a source url.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmUrlTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmUrlTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
pub unsafe fn run_wasm_collect_detailed_wasm_stack_wasm_error(execution_tier: TestExecutionTier) {
    for pos_shift in 0..3i32 {
        // Test a position with 1, 2 or 3 bytes needed to represent it.
        let unreachable_pos: i32 = 1i32.wrapping_shl((8 * pos_shift) as u32);
        // Create a WasmRunner with stack checks and traps enabled.
        rt::object!(
            r = WasmRunner0::<i32>::construct_ptrrtcvoid(
                execution_tier,
                Ptr::to(&mut Ptr::null()),
                Ptr::new(rt::literal(b"main\0"))
            )
        );
        rt::scoped!(vector<u8, allocator<u8>>, trap_code = vector::with_n_and_value_2((unreachable_pos + 1) as usize, Ptr::to(&mut (EXPR_NOP as u8))));
        *trap_code.index_mut(unreachable_pos as usize).m() = EXPR_UNREACHABLE as u8;
        r.build_str(trap_code.data_mut(), trap_code.data_mut().add(trap_code.size()));
        let wasm_index_1 = r.function().func_index;
        let f2 = r.new_function::<i32>(c"call_main".p());
        f2.build(initializer_list::of(&[EXPR_CALL_FUNCTION as u8, 0]));
        let wasm_index_2 = f2.function_index();
        let js_wasm_wrapper = r.builder().wrap_code(wasm_index_2);
        let js_trampoline =
            cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
                Local::<Function>::cast(compile_run(c"(function callFn(fn) { fn(); })".p())).deref(),
            ));
        let isolate = WasmExecutionTestBase::current_i_isolate();
        isolate.set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
        let global = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(isolate.context().global_object().base.base),
            isolate,
        );
        let mut maybe_exc = MaybeDirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(js_wasm_wrapper)];
        let maybe_return_obj = Execution::try_call(
            isolate,
            DirectHandle::from_direct_handle_js_function(js_trampoline),
            global,
            vector_of_2(args.p()).to_vector(),
            MessageHandling::Report,
            maybe_exc.p(),
        );
        check!(maybe_return_obj.is_null(), c"maybe_return_obj.is_null()");
        let exception = maybe_exc.to_handle_checked_2();
        let main_offset = r.builder().get_function_at(wasm_index_1 as i32).code.offset() as i32;
        let call_main_offset = r.builder().get_function_at(wasm_index_2 as i32).code.offset() as i32;
        // Column is 1-based, so add 1 for the expected wasm output. Line number
        // is always 1.
        let expected_main_pos =
            unreachable_pos.wrapping_add(main_offset).wrapping_add(MAIN_LOCALS_LENGTH).wrapping_add(1);
        let expected_call_main_pos = call_main_offset.wrapping_add(MAIN_LOCALS_LENGTH).wrapping_add(1);
        let expected_exceptions: [ExceptionInfo; 3] = [
            /* - */ ExceptionInfo { func_name: c"$main".p(), line_nr: 1, column: expected_main_pos },
            /* - */ ExceptionInfo { func_name: c"$call_main".p(), line_nr: 1, column: expected_call_main_pos },
            /* - */ ExceptionInfo { func_name: c"callFn".p(), line_nr: 1, column: 24 },
        ];
        check_exception_infos::<3, _>(isolate, exception, expected_exceptions.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest, base: WasmExecutionTestBase);

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest {
    pub unsafe fn test_body(&self) {
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
        run_wasm_collect_detailed_wasm_stack_wasm_error(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_wasm_error_test_test_info() {
    *WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_CollectDetailedWasmStack_WasmError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 236)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 236), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 236), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest>(TestFactoryImpl::<WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest>::new_wasm_stack_test_run_wasm_liftoff_collect_detailed_wasm_stack_wasm_error_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest, base: WasmExecutionTestBase);

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest {
    pub unsafe fn test_body(&self) {
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
        run_wasm_collect_detailed_wasm_stack_wasm_error(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_wasm_error_test_test_info() {
    *WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmStackTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_CollectDetailedWasmStack_WasmError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 236)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 236), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-stack-unittest.cc".p(), 236), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest>(TestFactoryImpl::<WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest>::new_wasm_stack_test_run_wasm_turbofan_collect_detailed_wasm_stack_wasm_error_test())).0).release().cast())
    };
}

pub const MAIN_LOCALS_LENGTH: i32 = 1;

impl WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_STACK_TEST_RUN_WASM_LIFTOFF_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_VTABLE));
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_STACK_TEST_RUN_WASM_TURBOFAN_COLLECT_DETAILED_WASM_STACK_WASM_ERROR_TEST_VTABLE));
        // Trigger a trap in wasm, stack should be JS -> wasm -> wasm.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmStackTestRunWasmLiftoffCollectDetailedWasmStackWasmErrorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: WasmStackTestRunWasmTurbofanCollectDetailedWasmStackWasmErrorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
