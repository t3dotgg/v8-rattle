// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-exceptions-unittest.cc

use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryDelegateTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryDelegateTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest,
    UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest,
    UniquePtrRunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest,
    UniquePtrRunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::api::api::Utils;
use crate::src::base::macros::arraysize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::codegen::machine_type::MachineType;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::wasm::value_type::{ValueTypeBase, WASM_FUNC_REF, WASM_I32_STATIC};
use crate::src::wasm::wasm_constants::{FUNC_REF_CODE, VOID_CODE, WASM_PAGE_SIZE};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_CATCH, EXPR_CATCH_ALL, EXPR_DELEGATE, EXPR_DROP, EXPR_ELSE, EXPR_END,
    EXPR_I32_CONST, EXPR_I32_DIV_S, EXPR_I32_EQ, EXPR_I32_EQZ, EXPR_I32_REM_S, EXPR_IF, EXPR_LOCAL_GET, EXPR_NOP,
    EXPR_REF_NULL, EXPR_RETHROW, EXPR_TABLE_FILL, EXPR_THROW, EXPR_TRY, EXPR_UNREACHABLE, NUMERIC_PREFIX,
};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{load_store_opcode_of, to_byte_module_type_index, to_byte_value_type_code};
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunner_3, ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder,
    WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_wasm_execution_test_base, get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin,
};
use crate::test_::unittests::test_utils::{IsolateWithContextWrapper, WithDefaultPlatformMixinVtable};
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner, WasmRunner_2, WithWasmTrapHandlerMixin, compile_run,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverWasmUninitializedTestBase, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_throw(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_throw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_throw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_throw_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_throw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_throw(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 25] as *const u8,
            __size: 25,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_throw_with_value(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_THROW_WITH_VALUE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_throw_with_value_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_THROW_WITH_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchThrowWithValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_throw_with_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_throw_with_value(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_THROW_WITH_VALUE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_throw_with_value_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_THROW_WITH_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchThrowWithValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_throw_with_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_throw_with_value(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_i())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_THROW as u8,
                except,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except,
                EXPR_NOP as u8,
                EXPR_END as u8,
            ] as *const [u8; 26] as *const u8,
            __size: 26,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_THROW_WITH_VALUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_THROW_WITH_VALUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_THROW_WITH_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchThrowWithValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_THROW_WITH_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchThrowWithValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_multi_catch_throw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_MULTI_CATCH_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_multi_catch_throw_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_MULTI_CATCH_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryMultiCatchThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest>,
                >(TestFactoryImplVtable::<
                    RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest,
                >::new_run_wasm_exceptions_test_run_wasm_liftoff_try_multi_catch_throw_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_multi_catch_throw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_MULTI_CATCH_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_multi_catch_throw_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_MULTI_CATCH_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryMultiCatchThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest>,
                >(TestFactoryImplVtable::<
                    RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest,
                >::new_run_wasm_exceptions_test_run_wasm_turbofan_try_multi_catch_throw_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_multi_catch_throw(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except1 =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let except2 =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    let result2: u32 = 51;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (51 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((51i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((51i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except1,
                EXPR_END as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_EQ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except2,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except1,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CATCH as u8,
                except2,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 47] as *const u8,
            __size: 47,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result2 as f64, 2);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_MULTI_CATCH_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_MULTI_CATCH_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_MULTI_CATCH_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryMultiCatchThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_MULTI_CATCH_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryMultiCatchThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_all_throw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_all_throw_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchAllThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_all_throw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_all_throw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_all_throw_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchAllThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_all_throw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_all_throw(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except,
                EXPR_END as u8,
                EXPR_CATCH_ALL as u8,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 24] as *const u8,
            __size: 24,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_catch_all_throw(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CATCH_ALL_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_catch_all_throw_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CATCH_ALL_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchCatchAllThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_catch_all_throw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_catch_all_throw(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CATCH_ALL_THROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_catch_all_throw_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CATCH_ALL_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchCatchAllThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_catch_all_throw_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_catch_all_throw(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except1 =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let except2 =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    let result2: u32 = 51;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (51 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((51i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((51i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except1,
                EXPR_END as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_EQ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except2,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except1,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CATCH_ALL as u8,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 46] as *const u8,
            __size: 46,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result2 as f64, 2);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CATCH_ALL_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CATCH_ALL_THROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CATCH_ALL_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchCatchAllThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CATCH_ALL_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchCatchAllThrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_implicit_rethrow(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_IMPLICIT_RETHROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_implicit_rethrow_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_IMPLICIT_RETHROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryImplicitRethrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest>,
                >(TestFactoryImplVtable::<
                    RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest,
                >::new_run_wasm_exceptions_test_run_wasm_liftoff_try_implicit_rethrow_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_implicit_rethrow(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_IMPLICIT_RETHROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_implicit_rethrow_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_IMPLICIT_RETHROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryImplicitRethrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest>,
                >(TestFactoryImplVtable::<
                    RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest,
                >::new_run_wasm_exceptions_test_run_wasm_turbofan_try_implicit_rethrow_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_implicit_rethrow(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except1 =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let except2 =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except2,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except1,
                EXPR_I32_CONST as u8,
                (51 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((51i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((51i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except2,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 36] as *const u8,
            __size: 36,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_IMPLICIT_RETHROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_IMPLICIT_RETHROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_IMPLICIT_RETHROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryImplicitRethrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_IMPLICIT_RETHROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryImplicitRethrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_delegate(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_DELEGATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_delegate_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_DELEGATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryDelegateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryDelegate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryDelegateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_delegate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_delegate(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_DELEGATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_delegate_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_DELEGATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryDelegateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryDelegate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryDelegateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_delegate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_delegate(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except,
                EXPR_END as u8,
                EXPR_DELEGATE as u8,
                0u8,
                EXPR_CATCH as u8,
                except,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 29] as *const u8,
            __size: 29,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_DELEGATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_DELEGATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryDelegateTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest),
    pub setup: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_DELEGATE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryDelegateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryDelegateTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryDelegateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryDelegateTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_DELEGATE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryDelegateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryDelegateTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryDelegateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_test_catchless_try(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TEST_CATCHLESS_TRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_test_catchless_try_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TEST_CATCHLESS_TRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TestCatchlessTry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                172,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_test_catchless_try_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_test_catchless_try(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TEST_CATCHLESS_TRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_test_catchless_try_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TEST_CATCHLESS_TRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TestCatchlessTry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                172,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_test_catchless_try_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_test_catchless_try(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_i())
            as u8;
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_THROW as u8,
                except,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except,
                EXPR_NOP as u8,
                EXPR_END as u8,
            ] as *const [u8; 17] as *const u8,
            __size: 17,
        },
    );
    CommonWasmRunner_3::<u32>::check_call_via_js(r as *mut CommonWasmRunner_3<u32>, 0.0);
}

impl RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TEST_CATCHLESS_TRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TEST_CATCHLESS_TRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TEST_CATCHLESS_TRY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTestCatchlessTryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TEST_CATCHLESS_TRY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTestCatchlessTryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_rethrow(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_RETHROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_rethrow_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_RETHROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchRethrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_rethrow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_rethrow(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_RETHROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_rethrow_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_RETHROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchRethrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_rethrow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_rethrow(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except1 =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let except2 =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_THROW as u8,
                except2,
                EXPR_CATCH as u8,
                except2,
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_THROW as u8,
                except1,
                EXPR_CATCH as u8,
                except1,
                EXPR_I32_CONST as u8,
                (51 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((51i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((51i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((51i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_RETHROW as u8,
                1u8,
                EXPR_ELSE as u8,
                EXPR_RETHROW as u8,
                2u8,
                EXPR_END as u8,
                EXPR_END as u8,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except1,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CATCH as u8,
                except2,
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 50] as *const u8,
            __size: 50,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_RETHROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_RETHROW_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_RETHROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchRethrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_RETHROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchRethrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_delegate_to_caller(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_DELEGATE_TO_CALLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_delegate_to_caller_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_DELEGATE_TO_CALLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryDelegateToCaller".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                211,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest>,
                >(TestFactoryImplVtable::<
                    RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest,
                >::new_run_wasm_exceptions_test_run_wasm_liftoff_try_delegate_to_caller_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_delegate_to_caller(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_DELEGATE_TO_CALLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_delegate_to_caller_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_DELEGATE_TO_CALLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryDelegateToCaller".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                211,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_delegate_to_caller_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_delegate_to_caller(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result1: u32 = 42;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_THROW as u8,
                except,
                EXPR_END as u8,
                EXPR_DELEGATE as u8,
                1u8,
                EXPR_CATCH as u8,
                except,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 29] as *const u8,
            __size: 29,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    let trap: isize = 0xDEADBEEF;
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, trap as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_DELEGATE_TO_CALLER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_DELEGATE_TO_CALLER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_DELEGATE_TO_CALLER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryDelegateToCallerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_DELEGATE_TO_CALLER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryDelegateToCallerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_call_direct(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_DIRECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_call_direct_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_DIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchCallDirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest>,
                >(TestFactoryImplVtable::<
                    RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest,
                >::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_call_direct_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_call_direct(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_DIRECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_call_direct_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_DIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchCallDirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest>,
                >(TestFactoryImplVtable::<
                    RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest,
                >::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_call_direct_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_call_direct(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build a throwing helper function.
    let throw_func = WasmRunnerBase::new_function_function_sig(
        r as *mut WasmRunnerBase,
        TestSignatures::i_ii(),
        std::ptr::null::<i8>(),
    );
    WasmFunctionCompiler::build(
        throw_func,
        initializer_list::<u8> { __begin: &[EXPR_THROW as u8, except] as *const [u8; 2] as *const u8, __size: 2 },
    );
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_FUNCTION as u8,
                WasmFunctionCompiler::function_index(throw_func) as u8,
                EXPR_DROP as u8,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 38] as *const u8,
            __size: 38,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_DIRECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_DIRECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest),
    pub setup:
        unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_DIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallDirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_DIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallDirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_all_call_direct(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_DIRECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_all_call_direct_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_DIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchAllCallDirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                261,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_all_call_direct_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_all_call_direct(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_DIRECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_all_call_direct_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_DIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchAllCallDirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                261,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_all_call_direct_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_all_call_direct(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build a throwing helper function.
    let throw_func = WasmRunnerBase::new_function_function_sig(
        r as *mut WasmRunnerBase,
        TestSignatures::i_ii(),
        std::ptr::null::<i8>(),
    );
    WasmFunctionCompiler::build(
        throw_func,
        initializer_list::<u8> { __begin: &[EXPR_THROW as u8, except] as *const [u8; 2] as *const u8, __size: 2 },
    );
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_FUNCTION as u8,
                WasmFunctionCompiler::function_index(throw_func) as u8,
                EXPR_DROP as u8,
                EXPR_END as u8,
                EXPR_CATCH_ALL as u8,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 37] as *const u8,
            __size: 37,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_DIRECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_DIRECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_DIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallDirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_DIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallDirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_call_indirect(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_INDIRECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_call_indirect_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_INDIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchCallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    288,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                288,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                288,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_call_indirect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_call_indirect(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_INDIRECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_call_indirect_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_INDIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchCallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    288,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                288,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                288,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_call_indirect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_call_indirect(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build a throwing helper function.
    let throw_func = WasmRunnerBase::new_function_function_sig(
        r as *mut WasmRunnerBase,
        TestSignatures::i_ii(),
        std::ptr::null::<i8>(),
    );
    WasmFunctionCompiler::build(
        throw_func,
        initializer_list::<u8> { __begin: &[EXPR_THROW as u8, except] as *const [u8; 2] as *const u8, __size: 2 },
    );
    // Add an indirect function table.
    let mut indirect_function_table: [u16; 1] = [WasmFunctionCompiler::function_index(throw_func) as u16];
    TestingModuleBuilder::add_indirect_function_table(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        &raw mut indirect_function_table as *const u16,
        rt::len(&raw const indirect_function_table) as u32,
        WASM_FUNC_REF.base.to_value_type(),
    );
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_CALL_INDIRECT as u8,
                to_byte_module_type_index(WasmFunctionCompiler::sig_index(throw_func)),
                0u8,
                EXPR_DROP as u8,
                EXPR_END as u8,
                EXPR_CATCH as u8,
                except,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 41] as *const u8,
            __size: 41,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_INDIRECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_INDIRECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_INDIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallIndirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_INDIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallIndirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_all_call_indirect(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_INDIRECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_all_call_indirect_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_INDIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchAllCallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                321,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_all_call_indirect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_all_call_indirect(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_INDIRECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_all_call_indirect_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_INDIRECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchAllCallIndirect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                321,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_all_call_indirect_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_all_call_indirect(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let except =
        TestingModuleBuilder::add_exception(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::v_v())
            as u8;
    let result0: u32 = 23;
    let result1: u32 = 42;
    // Build a throwing helper function.
    let throw_func = WasmRunnerBase::new_function_function_sig(
        r as *mut WasmRunnerBase,
        TestSignatures::i_ii(),
        std::ptr::null::<i8>(),
    );
    WasmFunctionCompiler::build(
        throw_func,
        initializer_list::<u8> { __begin: &[EXPR_THROW as u8, except] as *const [u8; 2] as *const u8, __size: 2 },
    );
    // Add an indirect function table.
    let mut indirect_function_table: [u16; 1] = [WasmFunctionCompiler::function_index(throw_func) as u16];
    TestingModuleBuilder::add_indirect_function_table(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        &raw mut indirect_function_table as *const u16,
        rt::len(&raw const indirect_function_table) as u32,
        WASM_FUNC_REF.base.to_value_type(),
    );
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_CALL_INDIRECT as u8,
                to_byte_module_type_index(WasmFunctionCompiler::sig_index(throw_func)),
                0u8,
                EXPR_DROP as u8,
                EXPR_END as u8,
                EXPR_CATCH_ALL as u8,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 40] as *const u8,
            __size: 40,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_INDIRECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_INDIRECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_INDIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallIndirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_INDIRECT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallIndirectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_call_external(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_EXTERNAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_call_external_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchCallExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                354,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_call_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_call_external(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_EXTERNAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_call_external_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchCallExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    354,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                354,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                354,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_call_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_call_external(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::init_isolate_once()));
    let source: *const i8 = c"(function() { throw 'ball'; })".as_ptr();
    let js_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(source)))),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_ii(), js_function };
    rt::object!(
        r = WasmRunner::<u32, u32>::construct_manually_imported_js_function(execution_tier, &mut &raw mut import)
    );
    let result0: u32 = 23;
    let result1: u32 = 42;
    let js_func: u32 = 0;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_FUNCTION as u8,
                js_func as u8,
                EXPR_DROP as u8,
                EXPR_END as u8,
                EXPR_CATCH_ALL as u8,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 37] as *const u8,
            __size: 37,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_EXTERNAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_EXTERNAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_CALL_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchCallExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_CALL_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchCallExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_all_call_external(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_EXTERNAL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_all_call_external_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchAllCallExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                382,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_all_call_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_all_call_external(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_EXTERNAL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_all_call_external_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchAllCallExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                382,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_all_call_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_all_call_external(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::init_isolate_once()));
    let source: *const i8 = c"(function() { throw 'ball'; })".as_ptr();
    let js_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(source)))),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_ii(), js_function };
    rt::object!(
        r = WasmRunner::<u32, u32>::construct_manually_imported_js_function(execution_tier, &mut &raw mut import)
    );
    let result0: u32 = 23;
    let result1: u32 = 42;
    let js_func: u32 = 0;
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_EQZ as u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_FUNCTION as u8,
                js_func as u8,
                EXPR_DROP as u8,
                EXPR_END as u8,
                EXPR_CATCH_ALL as u8,
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 37] as *const u8,
            __size: 37,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result0 as f64, 0);
    CommonWasmRunner::<u32, u32>::check_call_via_js(r as *mut CommonWasmRunner<u32, u32>, result1 as f64, 1);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_EXTERNAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_EXTERNAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_ALL_CALL_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchAllCallExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_ALL_CALL_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchAllCallExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_trap_not_caught(code: *mut u8, code_size: usize, execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    rt::object!(
        r = WasmRunner_2::<u32>::construct_mutrtcvoid(
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            rt::literal(b"main\0")
        )
    );
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    // Add an indirect function table.
    let table_size: i32 = 2;
    TestingModuleBuilder::add_indirect_function_table(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        std::ptr::null::<u16>(),
        table_size as u32,
        WASM_FUNC_REF.base.to_value_type(),
    );
    // Build a trapping helper function.
    let trap_func = WasmRunnerBase::new_function_function_sig(
        r as *mut WasmRunnerBase,
        TestSignatures::i_ii(),
        std::ptr::null::<i8>(),
    );
    WasmFunctionCompiler::build_vector(
        trap_func,
        vector_of_with_size::<*mut u8, Vector<u8>>(code, code_size).to_u8_vector(),
    );
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((23i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((23i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((23i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_CONST as u8,
                (9 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((9i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((9i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((9i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_FUNCTION as u8,
                WasmFunctionCompiler::function_index(trap_func) as u8,
                EXPR_DROP as u8,
                EXPR_CATCH_ALL as u8,
                EXPR_I32_CONST as u8,
                (47 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((47i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((47i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((47i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((47i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 31] as *const u8,
            __size: 31,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner_3::<u32>::check_call_via_js_traps(r as *mut CommonWasmRunner_3<u32>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_trap_unreachable(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_UNREACHABLE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_unreachable_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_UNREACHABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchTrapUnreachable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    443,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                443,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_unreachable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_trap_unreachable(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_UNREACHABLE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_unreachable_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_UNREACHABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchTrapUnreachable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    443,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                443,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_unreachable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_trap_unreachable(execution_tier: TestExecutionTier) {
    let mut code: [u8; 1] = [EXPR_UNREACHABLE as u8];
    test_trap_not_caught(&raw mut code as *mut u8, arraysize!(code), execution_tier);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_UNREACHABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_UNREACHABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_UNREACHABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapUnreachableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_UNREACHABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapUnreachableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_try_catch_trap_mem_out_of_bounds(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_MEM_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_mem_out_of_bounds_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_MEM_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchTrapMemOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    448,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                448,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                448,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_mem_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_try_catch_trap_mem_out_of_bounds(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_MEM_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_mem_out_of_bounds_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_MEM_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchTrapMemOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    448,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                448,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                448,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_mem_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_trap_mem_out_of_bounds(execution_tier: TestExecutionTier) {
    let mut code: [u8; 5] = [
        EXPR_I32_CONST as u8,
        255 & (1u8 << 7).wrapping_sub(1),
        load_store_opcode_of(MachineType::Int32(), false) as u8,
        0,
        0,
    ];
    test_trap_not_caught(&raw mut code as *mut u8, arraysize!(code), execution_tier);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_MEM_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_MEM_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_MEM_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapMemOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_MEM_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapMemOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_trap_div_by_zero(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_DIV_BY_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_div_by_zero_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_DIV_BY_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchTrapDivByZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                453,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_div_by_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_trap_div_by_zero(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_DIV_BY_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_div_by_zero_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_DIV_BY_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchTrapDivByZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                453,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_div_by_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_trap_div_by_zero(execution_tier: TestExecutionTier) {
    let mut code: [u8; 5] =
        [EXPR_LOCAL_GET as u8, 0, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_DIV_S as u8];
    test_trap_not_caught(&raw mut code as *mut u8, arraysize!(code), execution_tier);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_DIV_BY_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_DIV_BY_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_DIV_BY_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapDivByZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_DIV_BY_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapDivByZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_trap_rem_by_zero(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_REM_BY_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_rem_by_zero_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_REM_BY_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchTrapRemByZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                458,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_rem_by_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_trap_rem_by_zero(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_REM_BY_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_rem_by_zero_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_REM_BY_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchTrapRemByZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    458,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                458,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_rem_by_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_trap_rem_by_zero(execution_tier: TestExecutionTier) {
    let mut code: [u8; 5] =
        [EXPR_LOCAL_GET as u8, 0, EXPR_I32_CONST as u8, 0 & (1u8 << 7).wrapping_sub(1), EXPR_I32_REM_S as u8];
    test_trap_not_caught(&raw mut code as *mut u8, arraysize!(code), execution_tier);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_REM_BY_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_REM_BY_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_REM_BY_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapRemByZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_REM_BY_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapRemByZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_trap_table_fill(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_TABLE_FILL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_table_fill_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_TABLE_FILL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TryCatchTrapTableFill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                463,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest>::new_run_wasm_exceptions_test_run_wasm_liftoff_try_catch_trap_table_fill_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_try_catch_trap_table_fill(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_TABLE_FILL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_table_fill_test_test_info() {
    *RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_TABLE_FILL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmExceptionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TryCatchTrapTableFill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                463,
            ),
            UniquePtrRunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest>>(TestFactoryImplVtable::<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest>::new_run_wasm_exceptions_test_run_wasm_turbofan_try_catch_trap_table_fill_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_try_catch_trap_table_fill(execution_tier: TestExecutionTier) {
    let table_index: i32 = 0;
    let length: i32 = 10; // OOB.
    let start: i32 = 10; // OOB.
    let mut code: [u8; 19] = [
        EXPR_I32_CONST as u8,
        ((length & ((1 << 7) - 1)) | 0x80) as u8,
        (((length >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        (((length >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
        (((length >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
        ((length >> 28) & ((1 << 7) - 1)) as u8,
        EXPR_REF_NULL as u8,
        to_byte_value_type_code(FUNC_REF_CODE),
        EXPR_I32_CONST as u8,
        ((start & ((1 << 7) - 1)) | 0x80) as u8,
        (((start >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        (((start >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
        (((start >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
        ((start >> 28) & ((1 << 7) - 1)) as u8,
        NUMERIC_PREFIX as u8,
        EXPR_TABLE_FILL as u8,
        table_index as u8,
        EXPR_I32_CONST as u8,
        42 & (1u8 << 7).wrapping_sub(1),
    ];
    test_trap_not_caught(&raw mut code as *mut u8, arraysize!(code), execution_tier);
}

impl RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_TABLE_FILL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_TABLE_FILL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_LIFTOFF_TRY_CATCH_TRAP_TABLE_FILL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTestVtable {
        destroy: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmLiftoffTryCatchTrapTableFillTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_TEST_RUN_WASM_TURBOFAN_TRY_CATCH_TRAP_TABLE_FILL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTestVtable {
        destroy: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest::destroy,
        delete: |p0| unsafe {
            RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmExceptionsTestRunWasmTurbofanTryCatchTrapTableFillTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_test_stack_overflow_not_caught(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_EXCEPTIONS_UNINITIALIZED_TEST_RUN_WASM_LIFTOFF_TEST_STACK_OVERFLOW_NOT_CAUGHT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_uninitialized_test_run_wasm_liftoff_test_stack_overflow_not_caught_test_test_info()
 {
    *RUN_WASM_EXCEPTIONS_UNINITIALIZED_TEST_RUN_WASM_LIFTOFF_TEST_STACK_OVERFLOW_NOT_CAUGHT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunWasmExceptionsUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_TestStackOverflowNotCaught".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(),
            SuiteApiResolverWasmUninitializedTestBase::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolverWasmUninitializedTestBase::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                474,
            ),
            UniquePtrRunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest,
                    >::new_run_wasm_exceptions_uninitialized_test_run_wasm_liftoff_test_stack_overflow_not_caught_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest {
    pub base: WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_test_stack_overflow_not_caught(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_EXCEPTIONS_UNINITIALIZED_TEST_RUN_WASM_TURBOFAN_TEST_STACK_OVERFLOW_NOT_CAUGHT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_exceptions_uninitialized_test_run_wasm_turbofan_test_stack_overflow_not_caught_test_test_info()
 {
    *RUN_WASM_EXCEPTIONS_UNINITIALIZED_TEST_RUN_WASM_TURBOFAN_TEST_STACK_OVERFLOW_NOT_CAUGHT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"RunWasmExceptionsUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_TestStackOverflowNotCaught".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            get_type_id_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(),
            SuiteApiResolverWasmUninitializedTestBase::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolverWasmUninitializedTestBase::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-exceptions-unittest.cc".as_ptr(),
                474,
            ),
            UniquePtrRunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest,
                    >::new_run_wasm_exceptions_uninitialized_test_run_wasm_turbofan_test_stack_overflow_not_caught_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_test_stack_overflow_not_caught(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    // v8_flags.stack_size must be set before isolate initialization.
    rt::object!(stack_size = FlagScope::<i32>::construct(&raw mut (*V8_FLAGS.p()).stack_size, 8));
    rt::object!(isolate_scope = IsolateWithContextWrapper::construct());
    rt::object!(
        r = WasmRunner_2::<u32>::construct_with_isolate(
            IsolateWithContextWrapper::isolate(isolate_scope),
            execution_tier
        )
    );
    // Build a function that calls itself until stack overflow.
    let stack_overflow = WasmRunnerBase::new_function_function_sig(
        r as *mut WasmRunnerBase,
        TestSignatures::v_v(),
        std::ptr::null::<i8>(),
    );
    WasmFunctionCompiler::build(
        stack_overflow,
        initializer_list::<u8> {
            __begin: &[EXPR_CALL_FUNCTION as u8, WasmFunctionCompiler::function_index(stack_overflow) as u8]
                as *const [u8; 2] as *const u8,
            __size: 2,
        },
    );
    // Build the main test function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_TRY as u8,
                ValueTypeBase::value_type_code(WASM_I32_STATIC.p() as *const ValueTypeBase),
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_FUNCTION as u8,
                WasmFunctionCompiler::function_index(stack_overflow) as u8,
                EXPR_CATCH_ALL as u8,
                EXPR_I32_CONST as u8,
                (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_END as u8,
            ] as *const [u8; 18] as *const u8,
            __size: 18,
        },
    );
    // Need to call through JS to allow for creation of stack traces.
    CommonWasmRunner_3::<u32>::check_call_via_js_traps(r as *mut CommonWasmRunner_3<u32>);
}

impl RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const RUN_WASM_EXCEPTIONS_UNINITIALIZED_TEST_RUN_WASM_LIFTOFF_TEST_STACK_OVERFLOW_NOT_CAUGHT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

impl RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const RUN_WASM_EXCEPTIONS_UNINITIALIZED_TEST_RUN_WASM_TURBOFAN_TEST_STACK_OVERFLOW_NOT_CAUGHT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_UNINITIALIZED_TEST_RUN_WASM_LIFTOFF_TEST_STACK_OVERFLOW_NOT_CAUGHT_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTestVtable {
            destroy: RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest::destroy,
            delete: |p0| unsafe {
                RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmExceptionsUninitializedTestRunWasmLiftoffTestStackOverflowNotCaughtTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTestVtable {
    pub destroy: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest),
    pub delete: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest),
    pub set_up: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest),
    pub tear_down: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest),
    pub test_body: unsafe fn(*mut RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest),
    pub setup: unsafe fn(
        *mut RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_EXCEPTIONS_UNINITIALIZED_TEST_RUN_WASM_TURBOFAN_TEST_STACK_OVERFLOW_NOT_CAUGHT_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTestVtable {
            destroy: RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest::destroy,
            delete: |p0| unsafe {
                RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmExceptionsUninitializedTestRunWasmTurbofanTestStackOverflowNotCaughtTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
