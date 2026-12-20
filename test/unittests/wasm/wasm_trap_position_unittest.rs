// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-trap-position-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_debug::StackTrace;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrI8Array, UniquePtrWasmTrapPositionTestRunWasmLiftoffIllegalLoadTest,
    UniquePtrWasmTrapPositionTestRunWasmLiftoffUnreachableTest,
    UniquePtrWasmTrapPositionTestRunWasmTurbofanIllegalLoadTest,
    UniquePtrWasmTrapPositionTestRunWasmTurbofanUnreachableTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_i32_2, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::vector_of_array_ref;
use crate::src::codegen::machine_type::MachineType;
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::call_site_info::CallSiteInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::is_js_error;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::{Object, print};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_END, EXPR_I32_CONST, EXPR_IF, EXPR_NOP, EXPR_UNREACHABLE,
};
use crate::test_::common::wasm::wasm_macro_gen::load_store_opcode_of;
use crate::test_::common::wasm::wasm_run_utils::{
    TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionInfo {
    pub func_name: *const i8,
    pub line_nr: i32,
    pub column: i32,
}

pub unsafe fn check_exception_infos<const N: usize, const N_2: i32>(
    isolate: *mut Isolate,
    exc: DirectHandle<Object>,
    exc_infos: *const [ExceptionInfo; N],
) {
    // Check that it's indeed an Error object.
    check!(is_js_error(exc.deref_object()), c"IsJSError(*exc)");
    print(exc.deref_object());
    // Extract stack frame from the exception.
    let stack = Isolate::get_simple_stack_trace(
        isolate,
        DirectHandle::<JSReceiver>::from_direct_handle_js_object(cast::<
            DirectHandle<Object>,
            DirectHandle<JSObject>,
            JSObject,
            Object,
        >(exc)),
    );
    let _cmp = cmp_eq_impl_i32_2(
        N_2,
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            stack.arrow().arrow() as *const FixedArrayBase
        )),
    );
    rt::check!(_cmp, v8_fatal, c"N == stack->length().value()");
    for i in 0..N_2 {
        let info = DirectHandle::<CallSiteInfo>::with_object(
            cast::<TaggedObject, Tagged<CallSiteInfo>, CallSiteInfo, Object>(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    stack.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                ),
            ),
            isolate,
        );
        rt::scoped!(
            UniquePtrI8Array,
            func_name = String::to_c_string(
                cast::<DirectHandle<PrimitiveHeapObject>, DirectHandle<String>, String, PrimitiveHeapObject>(
                    CallSiteInfo::get_function_name(info)
                )
                .arrow()
                .arrow()
                .arrow(),
                std::ptr::null_mut::<usize>()
            )
        );
        let exp_ = (*(exc_infos as *const ExceptionInfo).offset(i as isize)).func_name;
        let found_ = func_name.get() as *const i8;
        if found_.is_null() || strcmp(exp_, found_) != 0 {
            v8_fatal(
                c"Check failed: (%s) != (%s) ('%s' vs '%s').".as_ptr(),
                rt::va!(
                    c"excInfos[i].func_name".as_ptr(),
                    c"func_name.get()".as_ptr(),
                    exp_,
                    if !found_.is_null() { found_ } else { c"<null>".as_ptr() }
                ),
            );
        }
        check_eq!(
            (*(exc_infos as *const ExceptionInfo).offset(i as isize)).line_nr,
            CallSiteInfo::get_line_number(info),
            c"excInfos[i].line_nr == CallSiteInfo::GetLineNumber(info)"
        );
        check_eq!(
            (*(exc_infos as *const ExceptionInfo).offset(i as isize)).column,
            CallSiteInfo::get_column_number(info),
            c"excInfos[i].column == CallSiteInfo::GetColumnNumber(info)"
        );
    }
}

/// Trigger a trap for executing unreachable.
pub unsafe fn run_wasm_unreachable(execution_tier: TestExecutionTier) {
    // Create a WasmRunner with stack checks and traps enabled.
    rt::object!(
        r = WasmRunner_2::<()>::construct_mutrtcvoid(
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            rt::literal(b"main\0")
        )
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> { __begin: &[EXPR_UNREACHABLE as u8] as *const [u8; 1] as *const u8, __size: 1 },
    );
    let wasm_index = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
    let js_wasm_wrapper =
        TestingModuleBuilder::wrap_code(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index);
    let js_trampoline = DirectHandle::<JSFunction>::from_handle(cast::<
        Handle<JSReceiver>,
        Handle<JSFunction>,
        JSFunction,
        JSReceiver,
    >(Utils::open_handle_function(
        Local::<Function>::deref(&Local::<Function>::cast(compile_run(c"(function callFn(fn) { fn(); })".as_ptr()))),
    )));
    let isolate = WasmExecutionTestBase::current_i_isolate();
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Context::global_object(Isolate::context(isolate).arrow()).base.base),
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
    let expected_exceptions: [ExceptionInfo; 2] = [
        /* -- */ ExceptionInfo { func_name: c"main".as_ptr(), line_nr: 1, column: 7 },
        /* -- */ ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
    ];
    check_exception_infos::<2, 2>(isolate, maybe_exc.to_handle_checked(), &raw const expected_exceptions);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTestRunWasmLiftoffUnreachableTest {
    pub base: WasmExecutionTestBase,
}

impl WasmTrapPositionTestRunWasmLiftoffUnreachableTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trigger a trap for executing unreachable.
        run_wasm_unreachable(test_execution_tier::LIFTOFF);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTrapPositionTestRunWasmLiftoffUnreachableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTrapPositionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Unreachable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrWasmTrapPositionTestRunWasmLiftoffUnreachableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTrapPositionTestRunWasmLiftoffUnreachableTest>>(TestFactoryImplVtable::<WasmTrapPositionTestRunWasmLiftoffUnreachableTest>::new_wasm_trap_position_test_run_wasm_liftoff_unreachable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTestRunWasmTurbofanUnreachableTest {
    pub base: WasmExecutionTestBase,
}

impl WasmTrapPositionTestRunWasmTurbofanUnreachableTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trigger a trap for executing unreachable.
        run_wasm_unreachable(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_TRAP_POSITION_TEST_RUN_WASM_TURBOFAN_UNREACHABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_trap_position_test_run_wasm_turbofan_unreachable_test_test_info() {
    *WASM_TRAP_POSITION_TEST_RUN_WASM_TURBOFAN_UNREACHABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTrapPositionTestRunWasmTurbofanUnreachableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTrapPositionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Unreachable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                72,
            ),
            UniquePtrWasmTrapPositionTestRunWasmTurbofanUnreachableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTrapPositionTestRunWasmTurbofanUnreachableTest>>(TestFactoryImplVtable::<WasmTrapPositionTestRunWasmTurbofanUnreachableTest>::new_wasm_trap_position_test_run_wasm_turbofan_unreachable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTrapPositionTestRunWasmLiftoffUnreachableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRAP_POSITION_TEST_RUN_WASM_LIFTOFF_UNREACHABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Trigger a trap for executing unreachable.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmTrapPositionTestRunWasmTurbofanUnreachableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRAP_POSITION_TEST_RUN_WASM_TURBOFAN_UNREACHABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Trigger a trap for executing unreachable.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTestRunWasmLiftoffUnreachableTestVtable {
    pub destroy: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffUnreachableTest),
    pub delete: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffUnreachableTest),
    pub set_up: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffUnreachableTest),
    pub tear_down: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffUnreachableTest),
    pub test_body: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffUnreachableTest),
    pub setup: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffUnreachableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRAP_POSITION_TEST_RUN_WASM_LIFTOFF_UNREACHABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTrapPositionTestRunWasmLiftoffUnreachableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTrapPositionTestRunWasmLiftoffUnreachableTestVtable {
        destroy: WasmTrapPositionTestRunWasmLiftoffUnreachableTest::destroy,
        delete: |p0| unsafe {
            WasmTrapPositionTestRunWasmLiftoffUnreachableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTrapPositionTestRunWasmLiftoffUnreachableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTestRunWasmTurbofanUnreachableTestVtable {
    pub destroy: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanUnreachableTest),
    pub delete: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanUnreachableTest),
    pub set_up: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanUnreachableTest),
    pub tear_down: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanUnreachableTest),
    pub test_body: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanUnreachableTest),
    pub setup: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanUnreachableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRAP_POSITION_TEST_RUN_WASM_TURBOFAN_UNREACHABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTrapPositionTestRunWasmTurbofanUnreachableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTrapPositionTestRunWasmTurbofanUnreachableTestVtable {
        destroy: WasmTrapPositionTestRunWasmTurbofanUnreachableTest::destroy,
        delete: |p0| unsafe {
            WasmTrapPositionTestRunWasmTurbofanUnreachableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTrapPositionTestRunWasmTurbofanUnreachableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Trigger a trap for loading from out-of-bounds.
pub unsafe fn run_wasm_illegal_load(execution_tier: TestExecutionTier) {
    rt::object!(
        r = WasmRunner_2::<()>::construct_mutrtcvoid(
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            rt::literal(b"main\0")
        )
    );
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        0,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                253 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
                EXPR_DROP as u8,
                EXPR_END as u8,
            ] as *const [u8; 11] as *const u8,
            __size: 11,
        },
    );
    let wasm_index_1 = (*WasmRunnerBase::function(r as *mut WasmRunnerBase)).func_index;
    let f2 = WasmRunnerBase::new_function::<()>(r as *mut WasmRunnerBase, c"call_main".as_ptr());
    // Insert a NOP such that the position of the call is not one.
    WasmFunctionCompiler::build(
        f2,
        initializer_list::<u8> {
            __begin: &[EXPR_NOP as u8, EXPR_CALL_FUNCTION as u8, wasm_index_1 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let wasm_index_2 = WasmFunctionCompiler::function_index(f2);
    let js_wasm_wrapper =
        TestingModuleBuilder::wrap_code(WasmRunnerBase::builder(r as *mut WasmRunnerBase), wasm_index_2);
    let js_trampoline = DirectHandle::<JSFunction>::from_handle(cast::<
        Handle<JSReceiver>,
        Handle<JSFunction>,
        JSFunction,
        JSReceiver,
    >(Utils::open_handle_function(
        Local::<Function>::deref(&Local::<Function>::cast(compile_run(c"(function callFn(fn) { fn(); })".as_ptr()))),
    )));
    let isolate = WasmExecutionTestBase::current_i_isolate();
    Isolate::set_capture_stack_trace_for_uncaught_exceptions(isolate, true, 10, StackTrace::OVERVIEW);
    let global = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(Context::global_object(Isolate::context(isolate).arrow()).base.base),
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
    let expected_exceptions: [ExceptionInfo; 3] = [
        /* -- */ ExceptionInfo { func_name: c"main".as_ptr(), line_nr: 1, column: 13 },
        /* -- */ ExceptionInfo { func_name: c"call_main".as_ptr(), line_nr: 1, column: 30 },
        /* -- */ ExceptionInfo { func_name: c"callFn".as_ptr(), line_nr: 1, column: 24 },
    ];
    check_exception_infos::<3, 3>(isolate, maybe_exc.to_handle_checked(), &raw const expected_exceptions);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest {
    pub base: WasmExecutionTestBase,
}

impl WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trigger a trap for loading from out-of-bounds.
        run_wasm_illegal_load(test_execution_tier::LIFTOFF);
    }
}

pub static WASM_TRAP_POSITION_TEST_RUN_WASM_LIFTOFF_ILLEGAL_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_trap_position_test_run_wasm_liftoff_illegal_load_test_test_info() {
    *WASM_TRAP_POSITION_TEST_RUN_WASM_LIFTOFF_ILLEGAL_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTrapPositionTestRunWasmLiftoffIllegalLoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTrapPositionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_IllegalLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrWasmTrapPositionTestRunWasmLiftoffIllegalLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest>>(TestFactoryImplVtable::<WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest>::new_wasm_trap_position_test_run_wasm_liftoff_illegal_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest {
    pub base: WasmExecutionTestBase,
}

impl WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Trigger a trap for loading from out-of-bounds.
        run_wasm_illegal_load(test_execution_tier::TURBOFAN);
    }
}

pub static WASM_TRAP_POSITION_TEST_RUN_WASM_TURBOFAN_ILLEGAL_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_trap_position_test_run_wasm_turbofan_illegal_load_test_test_info() {
    *WASM_TRAP_POSITION_TEST_RUN_WASM_TURBOFAN_ILLEGAL_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTrapPositionTestRunWasmTurbofanIllegalLoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTrapPositionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_IllegalLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-trap-position-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrWasmTrapPositionTestRunWasmTurbofanIllegalLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest>>(TestFactoryImplVtable::<WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest>::new_wasm_trap_position_test_run_wasm_turbofan_illegal_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRAP_POSITION_TEST_RUN_WASM_LIFTOFF_ILLEGAL_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Trigger a trap for loading from out-of-bounds.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRAP_POSITION_TEST_RUN_WASM_TURBOFAN_ILLEGAL_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Trigger a trap for loading from out-of-bounds.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTestRunWasmLiftoffIllegalLoadTestVtable {
    pub destroy: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest),
    pub delete: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest),
    pub set_up: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest),
    pub tear_down: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest),
    pub test_body: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest),
    pub setup: unsafe fn(*mut WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRAP_POSITION_TEST_RUN_WASM_LIFTOFF_ILLEGAL_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTrapPositionTestRunWasmLiftoffIllegalLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTrapPositionTestRunWasmLiftoffIllegalLoadTestVtable {
        destroy: WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest::destroy,
        delete: |p0| unsafe {
            WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTrapPositionTestRunWasmLiftoffIllegalLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrapPositionTestRunWasmTurbofanIllegalLoadTestVtable {
    pub destroy: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest),
    pub delete: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest),
    pub set_up: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest),
    pub tear_down: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest),
    pub test_body: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest),
    pub setup: unsafe fn(*mut WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRAP_POSITION_TEST_RUN_WASM_TURBOFAN_ILLEGAL_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTrapPositionTestRunWasmTurbofanIllegalLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTrapPositionTestRunWasmTurbofanIllegalLoadTestVtable {
        destroy: WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest::destroy,
        delete: |p0| unsafe {
            WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTrapPositionTestRunWasmTurbofanIllegalLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
