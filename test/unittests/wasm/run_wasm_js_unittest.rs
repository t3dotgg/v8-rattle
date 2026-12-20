// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-js-unittest.cc

use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect0Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect1Test, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect2Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect3Test, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect4Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect5Test, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect6Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect7Test, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect0Test, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect1Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect2Test, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect3Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect4Test, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect5Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect6Test, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect7Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test,
    UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect0Test, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect1Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect2Test, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect3Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect4Test, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect5Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect6Test, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect7Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect0Test, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect1Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect2Test, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect3Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect4Test, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect5Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect6Test, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect7Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test,
    UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorWasmType;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check_le_2, check_lt};
use crate::src::base::macros::bit_cast;
use crate::src::base::strings::sn_print_f;
use crate::src::base::vector::{ConstVector, Vector, vector_of_array_ref, vector_of_with_size};
use crate::src::codegen::signature::Signature;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::wasm::value_type::{ValueType, WASM_F64, WASM_FUNC_REF};
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_FUNCTION, EXPR_F32_DIV, EXPR_F64_ADD, EXPR_F64_CONST, EXPR_I32_CONST, EXPR_I32_POPCNT, EXPR_I32_SUB,
    EXPR_LOCAL_GET, EXPR_RETURN_CALL, EXPR_RETURN_CALL_INDIRECT,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::to_byte_module_type_index;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunnerF32F32, CommonWasmRunnerF64F64, CommonWasmRunnerI32I32,
    ManuallyImportedJSFunction, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    add_code, test_execution_tier,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner, WasmRunnerF32F32, WasmRunnerF64F64, WasmRunnerI32I32, WasmRunner_2, compile_run,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// A helper for generating predictable but unique argument values that
/// are easy to debug (e.g. with misaligned stacks).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredictableInputValues {
    pub base: i32,
}

impl PredictableInputValues {
    #[inline]
    pub unsafe fn new(base: i32) -> Self { Self { base } }

    #[inline]
    pub unsafe fn arg_d(this: *mut Self, which: i32) -> f64 {
        (*this).base.wrapping_mul(which) as f64 + (which & 1) as f64 * 0.5
    }
}

pub unsafe fn create_js_selector(sig: *mut Signature<ValueType>, which: i32) -> ManuallyImportedJSFunction {
    let max_params: i32 = 11;
    check_lt!(
        which,
        Signature::<ValueType>::parameter_count(sig) as i32,
        c"which < static_cast<int>(sig->parameter_count())"
    );
    check_lt!(
        Signature::<ValueType>::parameter_count(sig) as i32,
        max_params,
        c"static_cast<int>(sig->parameter_count()) < kMaxParams"
    );
    rt::local!(source, array<i8, 256>);
    let param = (b'a' as i32).wrapping_add(which) as i8;
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 256>, 256>(source),
        c"(function(%s) { return %c; })".as_ptr(),
        rt::va!(
            *(CREATE_JS_SELECTOR_FORMALS.p() as *mut *const i8).add(Signature::<ValueType>::parameter_count(sig)),
            param as i32
        ),
    );
    let js_function =
        cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(
                array::<i8, 256>::data(source),
            )))),
        );
    let import = ManuallyImportedJSFunction { sig: sig, js_function };
    import
}

pub static CREATE_JS_SELECTOR_FORMALS: rt::Global<[*const i8; 11]> = rt::Global::new([
    rt::EMPTY.as_ptr(),
    c"a".as_ptr(),
    c"a,b".as_ptr(),
    c"a,b,c".as_ptr(),
    c"a,b,c,d".as_ptr(),
    c"a,b,c,d,e".as_ptr(),
    c"a,b,c,d,e,f".as_ptr(),
    c"a,b,c,d,e,f,g".as_ptr(),
    c"a,b,c,d,e,f,g,h".as_ptr(),
    c"a,b,c,d,e,f,g,h,i".as_ptr(),
    c"a,b,c,d,e,f,g,h,i,j".as_ptr(),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_int32_sub_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_Int32Sub_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_int32_sub_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_int32_sub_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_INT32_SUB_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_int32_sub_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_INT32_SUB_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_Int32Sub_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_int32_sub_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_int32_sub_jswrapped(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerI32I32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_SUB as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    CommonWasmRunnerI32I32::check_call_via_js(r as *mut CommonWasmRunnerI32I32, 33.0, 44, 11);
    CommonWasmRunnerI32I32::check_call_via_js(r as *mut CommonWasmRunnerI32I32, -8723487.0, -8000000, 723487);
}

impl RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_INT32_SUB_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_INT32_SUB_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_INT32_SUB_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_INT32_SUB_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_float32_div_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT32_DIV_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_float32_div_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT32_DIV_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_Float32Div_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_float32_div_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_float32_div_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT32_DIV_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_float32_div_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT32_DIV_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_Float32Div_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_float32_div_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_float32_div_jswrapped(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerF32F32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_F32_DIV as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    CommonWasmRunnerF32F32::check_call_via_js(r as *mut CommonWasmRunnerF32F32, 92.0, 46.0, 0.5f64 as f32);
    CommonWasmRunnerF32F32::check_call_via_js(r as *mut CommonWasmRunnerF32F32, 64.0, -16.0, -0.25f64 as f32);
}

impl RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT32_DIV_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT32_DIV_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT32_DIV_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT32_DIV_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_float64_add_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT64_ADD_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_float64_add_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT64_ADD_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_Float64Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_float64_add_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_float64_add_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT64_ADD_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_float64_add_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT64_ADD_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_Float64Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_float64_add_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_float64_add_jswrapped(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerF64F64::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_F64_ADD as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    CommonWasmRunnerF64F64::check_call_via_js(r as *mut CommonWasmRunnerF64F64, 3.0, 2.0, 1.0);
    CommonWasmRunnerF64F64::check_call_via_js(r as *mut CommonWasmRunnerF64F64, -5.5, -5.25, -0.25);
}

impl RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT64_ADD_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT64_ADD_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT64_ADD_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT64_ADD_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_i32_popcount_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_I32_POPCOUNT_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_i32_popcount_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_I32_POPCOUNT_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_I32Popcount_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_i32_popcount_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_i32_popcount_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_I32_POPCOUNT_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_i32_popcount_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_I32_POPCOUNT_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_I32Popcount_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_i32_popcount_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_i32_popcount_jswrapped(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I32_POPCNT as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    CommonWasmRunner::<i32, i32>::check_call_via_js(r as *mut CommonWasmRunner<i32, i32>, 2.0, 9);
    CommonWasmRunner::<i32, i32>::check_call_via_js(r as *mut CommonWasmRunner<i32, i32>, 3.0, 11);
    CommonWasmRunner::<i32, i32>::check_call_via_js(r as *mut CommonWasmRunner<i32, i32>, 6.0, 0x3F);
}

impl RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_I32_POPCOUNT_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_I32_POPCOUNT_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_I32_POPCOUNT_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_I32_POPCOUNT_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_call_js_add_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_CALL_JS_ADD_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_call_js_add_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_CALL_JS_ADD_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_CallJS_Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_call_js_add_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_call_js_add_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_CALL_JS_ADD_JSWRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_call_js_add_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_CALL_JS_ADD_JSWRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_CallJS_Add_jswrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                106,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_call_js_add_jswrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_call_js_add_jswrapped(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::init_isolate_once()));
    let source: *const i8 = c"(function(a) { return a + 99; })".as_ptr();
    let js_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(source)))),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_i(), js_function };
    rt::object!(
        r = WasmRunner::<i32, i32>::construct_manually_imported_js_function(execution_tier, &mut &raw mut import)
    );
    let js_index: u32 = 0;
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, js_index as u8] as *const [u8; 4]
                as *const u8,
            __size: 4,
        },
    );
    CommonWasmRunner::<i32, i32>::check_call_via_js(r as *mut CommonWasmRunner<i32, i32>, 101.0, 2);
    CommonWasmRunner::<i32, i32>::check_call_via_js(r as *mut CommonWasmRunner<i32, i32>, 199.0, 100);
    CommonWasmRunner::<i32, i32>::check_call_via_js(r as *mut CommonWasmRunner<i32, i32>, -666666801.0, -666666900);
}

impl RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_CALL_JS_ADD_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_CALL_JS_ADD_JSWRAPPED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_CALL_JS_ADD_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_CALL_JS_ADD_JSWRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_js_select_test(tier: TestExecutionTier, which: i32) {
    let max_params: i32 = 8;
    let mut inputs = PredictableInputValues::new(0x100);
    let type_ = WASM_F64.to_value_type();
    let mut types: [ValueType; 9] = [type_, type_, type_, type_, type_, type_, type_, type_, type_];
    for num_params in which.wrapping_add(1)..max_params {
        let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::init_isolate_once()));
        let mut sig = Signature::<ValueType>::new(1, num_params as usize, &raw mut types as *const ValueType);
        let mut import = create_js_selector(&raw mut sig, which);
        rt::object!(r = WasmRunner_2::<()>::construct_manually_imported_js_function(tier, &mut &raw mut import));
        let js_index: u32 = 0;
        let t =
            WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        {
            rt::scoped!(VectorWasmType, code = VectorWasmType::new());
            for i in 0..num_params {
                let mut buf: [u8; 9] = [
                    EXPR_F64_CONST as u8,
                    bit_cast::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) as u8,
                    (bit_cast::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 8) as u8,
                    (bit_cast::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 16) as u8,
                    (bit_cast::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 24) as u8,
                    (bit_cast::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 32) as u8,
                    (bit_cast::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 40) as u8,
                    (bit_cast::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 48) as u8,
                    (bit_cast::<f64, usize>(&PredictableInputValues::arg_d(&raw mut inputs, i)) >> 56) as u8,
                ];
                for __i in 0..size_of::<[u8; 9]>() {
                    VectorWasmType::push_back_3(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
                }
            }
            add_code!(&raw mut code, EXPR_CALL_FUNCTION as u8, js_index as u8);
            let end = VectorWasmType::size(&raw const code);
            VectorWasmType::push_back_move_move_4(&raw mut code, 0);
            WasmFunctionCompiler::build_vector(
                t,
                vector_of_with_size::<*mut u8, Vector<u8>>(VectorWasmType::data(&raw mut code), end).to_u8_vector(),
            );
        }
        let expected = PredictableInputValues::arg_d(&raw mut inputs, which);
        WasmRunnerBase::check_call_apply_via_js(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            ConstVector::<DirectHandle<Object>>::new(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelect0Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelect0Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelect0Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelect0Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 0);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect0Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect0Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect0Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect0Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect0Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelect0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect0TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelect0Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelect0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelect0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect0Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect0Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect0Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect0Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect0Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelect0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect0TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelect0Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelect0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelect0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelect1Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelect1Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelect1Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelect1Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 1);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect1TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect1Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect1Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect1Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect1Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect1Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelect1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect1TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelect1Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelect1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelect1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect1TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect1Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect1Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect1Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect1Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect1Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelect1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect1TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelect1Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelect1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelect1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelect2Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelect2Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelect2Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelect2Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 2);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect2TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect2Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect2Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect2Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect2Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect2Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelect2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect2TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelect2Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelect2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelect2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect2TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect2Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect2Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect2Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect2Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect2Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelect2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect2TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelect2Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelect2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelect2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelect3Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelect3Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                173,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelect3Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelect3Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 3);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect3TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect3Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect3Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect3Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect3Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect3Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelect3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect3TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelect3Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelect3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelect3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect3TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect3Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect3Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect3Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect3Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect3Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelect3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect3TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelect3Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelect3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelect3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect4Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect4Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_4(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelect4Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelect4Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect4Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect4Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_4(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelect4Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelect4Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect4TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect4Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect4Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect4Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect4Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect4Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelect4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect4TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelect4Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelect4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelect4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect4TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect4Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect4Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect4Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect4Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect4Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelect4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect4TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelect4Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelect4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelect4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect5Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect5Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_5(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_5_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelect5Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelect5Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect5Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect5Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_5(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_5_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelect5Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelect5Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_5(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 5);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect5TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect5Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect5Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect5Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect5Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect5Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT5_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelect5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect5TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelect5Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelect5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelect5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect5TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect5Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect5Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect5Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect5Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect5Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT5_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelect5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect5TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelect5Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelect5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelect5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect6Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect6Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_6_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_6_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect6Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelect6Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelect6Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_6_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect6Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect6Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_6_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_6_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect6Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelect6Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelect6Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_6_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_6(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 6);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT6_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT6_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect6Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect6Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect6Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect6Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect6Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelect6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect6TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelect6Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelect6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelect6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect6Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect6Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect6Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect6Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect6Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelect6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect6TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelect6Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelect6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelect6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect7Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect7Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_7(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelect7Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelect7Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect7Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect7Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_7(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                193,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelect7Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelect7Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 7);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect7TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect7Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect7Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect7Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect7Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect7Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelect7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelect7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect7TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelect7Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelect7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelect7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect7TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect7Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect7Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect7Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect7Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect7Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelect7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelect7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect7TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelect7Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelect7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelect7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_select_test(tier: TestExecutionTier, which: i32) {
    let mut inputs = PredictableInputValues::new(0x200);
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let max_params: i32 = 8;
    for num_params in which.wrapping_add(1)..max_params {
        let type_ = WASM_F64.to_value_type();
        let mut types: [ValueType; 9] = [type_, type_, type_, type_, type_, type_, type_, type_, type_];
        let sig = Signature::<ValueType>::new(1, num_params as usize, &raw mut types as *const ValueType);
        rt::object!(r = WasmRunner_2::<()>::construct(tier));
        let t =
            WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::build(
            t,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, which as u8] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        let mut args: [DirectHandle<Object>; 8] = [
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
        ];
        let expected = PredictableInputValues::arg_d(&raw mut inputs, which);
        WasmRunnerBase::check_call_apply_via_js(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut args as *const DirectHandle<Object>,
                max_params as usize,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelect_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                228,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 0);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelect0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect0TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelect0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect0TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelect_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                233,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 1);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect1TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelect1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect1TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect1TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelect1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect1TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelect_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                238,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 2);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect2TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelect2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect2TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect2TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelect2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect2TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelect_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 3);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect3TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelect3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect3TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect3TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelect3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect3TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_4(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_4(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelect_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect4TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelect4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect4TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect4TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelect4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect4TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_5(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_5_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_5(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_5_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_5_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelect_5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                253,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_5(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 5);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT5_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect5TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT5_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelect5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect5TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect5TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT5_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelect5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect5TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_6_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_6_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect6Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_6_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_6_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_6_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect6Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelect_6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                258,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_6_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_6(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 6);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT6_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT6_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelect6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect6TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelect6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect6TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_7(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_7(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelect_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                263,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 7);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect7TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelect7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect7TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect7TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelect7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect7TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_select_align_test(tier: TestExecutionTier, num_args: i32, num_params: i32) {
    let mut inputs = PredictableInputValues::new(0x300);
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let type_ = WASM_F64.to_value_type();
    let mut types: [ValueType; 11] = [type_, type_, type_, type_, type_, type_, type_, type_, type_, type_, type_];
    let sig = Signature::<ValueType>::new(1, num_params as usize, &raw mut types as *const ValueType);
    for which in 0..num_params {
        rt::object!(r = WasmRunner_2::<()>::construct(tier));
        let t =
            WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::build(
            t,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, which as u8] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        let mut args: [DirectHandle<Object>; 10] = [
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 8),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 9),
            )),
        ];
        let nan: f64 = f64::NAN;
        let expected: f64 = if which < num_args { PredictableInputValues::arg_d(&raw mut inputs, which) } else { nan };
        WasmRunnerBase::check_call_apply_via_js(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut args as *const DirectHandle<Object>,
                num_args as usize,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 0, 1);
    run_wasm_select_align_test(execution_tier, 0, 2);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                309,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 1, 2);
    run_wasm_select_align_test(execution_tier, 1, 3);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                315,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 2, 3);
    run_wasm_select_align_test(execution_tier, 2, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                321,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 3, 3);
    run_wasm_select_align_test(execution_tier, 3, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN3_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN3_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_4(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_4(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    327,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                327,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 4, 3);
    run_wasm_select_align_test(execution_tier, 4, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN4_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN4_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_7(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_7(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 7, 5);
    run_wasm_select_align_test(execution_tier, 7, 6);
    run_wasm_select_align_test(execution_tier, 7, 7);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN7_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN7_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_8(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_8_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_8(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_8_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                340,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_8(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 8, 5);
    run_wasm_select_align_test(execution_tier, 8, 6);
    run_wasm_select_align_test(execution_tier, 8, 7);
    run_wasm_select_align_test(execution_tier, 8, 8);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_9_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_9_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_9_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_9_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_9_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_9_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_9_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_9_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_9(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 9, 6);
    run_wasm_select_align_test(execution_tier, 9, 7);
    run_wasm_select_align_test(execution_tier, 9, 8);
    run_wasm_select_align_test(execution_tier, 9, 9);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN9_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN9_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_10(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_10_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_10_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_10_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_WASMSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_10_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_wasm_select_align_10(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_10_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_10_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_10_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_WASMSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_10_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_10(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 10, 7);
    run_wasm_select_align_test(execution_tier, 10, 8);
    run_wasm_select_align_test(execution_tier, 10, 9);
    run_wasm_select_align_test(execution_tier, 10, 10);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN10_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN10_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN10_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test),
    pub setup:
        unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN10_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_js_select_align_test(tier: TestExecutionTier, num_args: i32, num_params: i32) {
    let mut inputs = PredictableInputValues::new(0x400);
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let factory = Isolate::factory(isolate);
    let max_params: i32 = 10;
    check_le_2!(num_args, max_params, c"num_args <= kMaxParams");
    check_le_2!(num_params, max_params, c"num_params <= kMaxParams");
    let type_ = WASM_F64.to_value_type();
    let mut types: [ValueType; 11] = [type_, type_, type_, type_, type_, type_, type_, type_, type_, type_, type_];
    let mut sig = Signature::<ValueType>::new(1, num_params as usize, &raw mut types as *const ValueType);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"RunJSSelectAlignTest".as_ptr()));
    // Build the calling code.
    rt::scoped!(VectorWasmType, code = VectorWasmType::new());
    for i in 0..num_params {
        let mut buf: [u8; 2] = [EXPR_LOCAL_GET as u8, i as u8];
        for __i in 0..size_of::<[u8; 2]>() {
            VectorWasmType::push_back_3(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
        }
    }
    let imported_js_index: u8 = 0;
    add_code!(&raw mut code, EXPR_CALL_FUNCTION as u8, imported_js_index);
    let end = VectorWasmType::size(&raw const code);
    VectorWasmType::push_back_move_move_4(&raw mut code, 0);
    // Call different select JS functions.
    for which in 0..num_params {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut import = create_js_selector(&raw mut sig, which);
        rt::object!(r = WasmRunner_2::<()>::construct_manually_imported_js_function(tier, &mut &raw mut import));
        let t =
            WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::build_vector(
            t,
            vector_of_with_size::<*mut u8, Vector<u8>>(VectorWasmType::data(&raw mut code), end).to_u8_vector(),
        );
        let mut args: [DirectHandle<Object>; 10] = [
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 0),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 1),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 2),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 3),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 4),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 5),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 6),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 7),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 8),
            )),
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                factory as *mut FactoryBase<Factory>,
                PredictableInputValues::arg_d(&raw mut inputs, 9),
            )),
        ];
        let nan: f64 = f64::NAN;
        let expected: f64 = if which < num_args { PredictableInputValues::arg_d(&raw mut inputs, which) } else { nan };
        WasmRunnerBase::check_call_apply_via_js(
            r as *mut WasmRunnerBase,
            expected,
            WasmFunctionCompiler::function_index(t),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut args as *const DirectHandle<Object>,
                num_args as usize,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    420,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                420,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 0, 1);
    run_js_select_align_test(execution_tier, 0, 2);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                426,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 1, 2);
    run_js_select_align_test(execution_tier, 1, 3);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                432,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 2, 3);
    run_js_select_align_test(execution_tier, 2, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                438,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 3, 3);
    run_js_select_align_test(execution_tier, 3, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN3_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_4(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_4(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                444,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 4, 3);
    run_js_select_align_test(execution_tier, 4, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN4_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN4_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN4_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_7(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_7(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                450,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 7, 3);
    run_js_select_align_test(execution_tier, 7, 4);
    run_js_select_align_test(execution_tier, 7, 4);
    run_js_select_align_test(execution_tier, 7, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN7_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN7_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN7_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_8(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_8_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_8(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_8_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                458,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_8(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 8, 5);
    run_js_select_align_test(execution_tier, 8, 6);
    run_js_select_align_test(execution_tier, 8, 7);
    run_js_select_align_test(execution_tier, 8, 8);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN8_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_9_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_9_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_9_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_9_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_9_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_9_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_9_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                466,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_9_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_9(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 9, 6);
    run_js_select_align_test(execution_tier, 9, 7);
    run_js_select_align_test(execution_tier, 9, 8);
    run_js_select_align_test(execution_tier, 9, 9);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN9_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN9_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_10(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_10_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_10_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_10_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_JSSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_10_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_run_js_select_align_10(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_10_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_10_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_10_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_JSSelectAlign_10".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                474,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_10_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_js_select_align_10(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 10, 7);
    run_js_select_align_test(execution_tier, 10, 8);
    run_js_select_align_test(execution_tier, 10, 9);
    run_js_select_align_test(execution_tier, 10, 10);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN10_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN10_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN10_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10TestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10TestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test),
    pub setup: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN10_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10TestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Set up a test with an import, so we can return call it.
// Create a javascript function that returns left or right arguments
// depending on the value of the third argument
// function (a,b,c){ if(c)return a; return b; }

pub unsafe fn run_picker_test(tier: TestExecutionTier, indirect: bool) {
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    let source: *const i8 = c"(function(a,b,c) { if(c)return a; return b; })".as_ptr();
    let js_function = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(compile_run(source)))),
    );
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_iii(), js_function };
    rt::object!(r = WasmRunner::<i32, i32>::construct_manually_imported_js_function(tier, &mut &raw mut import));
    let js_index: u32 = 0;
    let left: i32 = -2;
    let right: i32 = 3;
    let rc_fn =
        WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, TestSignatures::i_i(), c"rc".as_ptr());
    if indirect {
        let sig_index = TestingModuleBuilder::add_signature(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            TestSignatures::i_iii(),
        );
        let mut indirect_function_table: [u16; 1] = [js_index as u16];
        TestingModuleBuilder::add_indirect_function_table(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            &raw mut indirect_function_table as *const u16,
            rt::len(&raw const indirect_function_table) as u32,
            WASM_FUNC_REF.base.to_value_type(),
        );
        WasmFunctionCompiler::build(
            rc_fn,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    ((left & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((left >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    ((right & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((right >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    ((js_index & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
                    (((js_index as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((js_index as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((js_index as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((js_index as i32 >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_RETURN_CALL_INDIRECT as u8,
                    to_byte_module_type_index(sig_index),
                    0u8,
                ] as *const [u8; 23] as *const u8,
                __size: 23,
            },
        );
    } else {
        WasmFunctionCompiler::build(
            rc_fn,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    ((left & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((left >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((left >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    ((right & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((right >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((right >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_RETURN_CALL as u8,
                    js_index as u8,
                ] as *const [u8; 16] as *const u8,
                __size: 16,
            },
        );
    }
    let mut args_left: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_number(
        FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 1.0),
    )];
    WasmRunnerBase::check_call_apply_via_js(
        r as *mut WasmRunnerBase,
        left as f64,
        WasmFunctionCompiler::function_index(rc_fn),
        vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args_left).to_object_direct_handle_vector(),
    );
    let mut args_right: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_number(
        FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0),
    )];
    WasmRunnerBase::check_call_apply_via_js(
        r as *mut WasmRunnerBase,
        right as f64,
        WasmFunctionCompiler::function_index(rc_fn),
        vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args_right).to_object_direct_handle_vector(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_run_return_call_imported_function(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_return_call_imported_function_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Run_ReturnCallImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            UniquePtrRunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest>::new_run_wasm_js_test_run_wasm_liftoff_run_return_call_imported_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_run_return_call_imported_function(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_return_call_imported_function_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmJsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Run_ReturnCallImportedFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-js-unittest.cc".as_ptr(),
                531,
            ),
            UniquePtrRunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest>>(TestFactoryImplVtable::<RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest>::new_run_wasm_js_test_run_wasm_turbofan_run_return_call_imported_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_run_return_call_imported_function(execution_tier: TestExecutionTier) {
    run_picker_test(execution_tier, false);
}

impl RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest),
    pub setup: unsafe fn(
        *mut RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTestVtable {
        destroy: RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTestVtable {
    pub destroy: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest),
    pub delete: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest),
    pub set_up: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest),
    pub tear_down: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest),
    pub test_body: unsafe fn(*mut RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest),
    pub setup: unsafe fn(
        *mut RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTestVtable {
        destroy: RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest::destroy,
        delete: |p0| unsafe {
            RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
