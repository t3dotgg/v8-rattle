// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-js-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check_le, check_lt};
use crate::src::base::macros::bit_cast;
use crate::src::base::strings::snprintf;
use crate::src::base::vector::{Vector, vector_of_2, vector_of_with_size};
use crate::src::codegen::signature::FunctionSig;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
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
    ManuallyImportedJSFunction, TestExecutionTier, add_code, test_execution_tier,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner0, WasmRunner2, compile_run};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn arg_d(&self, which: i32) -> f64 { self.base.wrapping_mul(which) as f64 + (which & 1) as f64 * 0.5 }
}

pub unsafe fn create_js_selector(sig: Ptr<FunctionSig>, which: i32) -> ManuallyImportedJSFunction {
    let max_params: i32 = 11;
    check_lt!(which, sig.parameter_count() as i32, c"which < static_cast<int>(sig->parameter_count())");
    check_lt!(sig.parameter_count() as i32, max_params, c"static_cast<int>(sig->parameter_count()) < kMaxParams");
    rt::local!(source, array<i8, 256>);
    let param = (b'a' as i32).wrapping_add(which) as i8;
    snprintf(
        span::from_array_mut(source),
        c"(function(%s) { return %c; })".p(),
        rt::va!(*CREATE_JS_SELECTOR_FORMALS.p().cast::<Ptr<i8>>().add(sig.parameter_count()), param as i32),
    );
    let js_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        Local::<Function>::cast(compile_run(source.data_mut())).deref(),
    ));
    let import = ManuallyImportedJSFunction { sig, js_function };
    import
}

pub static CREATE_JS_SELECTOR_FORMALS: rt::Global<[Ptr<i8>; 11]> = rt::Global::new([
    Ptr::new(rt::EMPTY.as_ptr()),
    Ptr::new(c"a".as_ptr()),
    Ptr::new(c"a,b".as_ptr()),
    Ptr::new(c"a,b,c".as_ptr()),
    Ptr::new(c"a,b,c,d".as_ptr()),
    Ptr::new(c"a,b,c,d,e".as_ptr()),
    Ptr::new(c"a,b,c,d,e,f".as_ptr()),
    Ptr::new(c"a,b,c,d,e,f,g".as_ptr()),
    Ptr::new(c"a,b,c,d,e,f,g,h".as_ptr()),
    Ptr::new(c"a,b,c,d,e,f,g,h,i".as_ptr()),
    Ptr::new(c"a,b,c,d,e,f,g,h,i,j".as_ptr()),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_int32_sub_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_Int32Sub_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 73)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 73), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 73), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_int32_sub_jswrapped_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_int32_sub_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_INT32_SUB_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_int32_sub_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_INT32_SUB_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_Int32Sub_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 73)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 73), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 73), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_int32_sub_jswrapped_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_int32_sub_jswrapped(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<i32, i32, i32>::construct(execution_tier));
    r.build(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_SUB as u8]));
    r.check_call_via_js(33.0, 44, 11);
    r.check_call_via_js(-8723487.0, -8000000, 723487);
}

impl RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_INT32_SUB_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_INT32_SUB_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunInt32SubJswrappedTestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunInt32SubJswrappedTestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_float32_div_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT32_DIV_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_float32_div_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT32_DIV_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_Float32Div_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 81)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 81), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 81), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_float32_div_jswrapped_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_float32_div_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT32_DIV_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_float32_div_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT32_DIV_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_Float32Div_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 81)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 81), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 81), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_float32_div_jswrapped_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_float32_div_jswrapped(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<f32, f32, f32>::construct(execution_tier));
    r.build(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_F32_DIV as u8]));
    r.check_call_via_js(92.0, 46.0, 0.5f64 as f32);
    r.check_call_via_js(64.0, -16.0, -0.25f64 as f32);
}

impl RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT32_DIV_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT32_DIV_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunFloat32DivJswrappedTestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunFloat32DivJswrappedTestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_float64_add_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT64_ADD_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_float64_add_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT64_ADD_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_Float64Add_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 89), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_float64_add_jswrapped_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_float64_add_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT64_ADD_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_float64_add_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT64_ADD_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_Float64Add_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 89), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_float64_add_jswrapped_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_float64_add_jswrapped(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<f64, f64, f64>::construct(execution_tier));
    r.build(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_F64_ADD as u8]));
    r.check_call_via_js(3.0, 2.0, 1.0);
    r.check_call_via_js(-5.5, -5.25, -0.25);
}

impl RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_FLOAT64_ADD_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_FLOAT64_ADD_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunFloat64AddJswrappedTestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunFloat64AddJswrappedTestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_i32_popcount_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_I32_POPCOUNT_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_i32_popcount_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_I32_POPCOUNT_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_I32Popcount_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_i32_popcount_jswrapped_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_i32_popcount_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_I32_POPCOUNT_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_i32_popcount_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_I32_POPCOUNT_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_I32Popcount_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_i32_popcount_jswrapped_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_i32_popcount_jswrapped(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    r.build(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_I32_POPCNT as u8]));
    r.check_call_via_js(2.0, 9);
    r.check_call_via_js(3.0, 11);
    r.check_call_via_js(6.0, 0x3F);
}

impl RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_I32_POPCOUNT_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_I32_POPCOUNT_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunI32PopcountJswrappedTestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunI32PopcountJswrappedTestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_call_js_add_jswrapped(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_CALL_JS_ADD_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_call_js_add_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_CALL_JS_ADD_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_CallJS_Add_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 106)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 106), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 106), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest>::new_run_wasm_js_test_run_wasm_liftoff_run_call_js_add_jswrapped_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest {
    pub unsafe fn test_body(&self) { run_wasm_run_call_js_add_jswrapped(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_CALL_JS_ADD_JSWRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_call_js_add_jswrapped_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_CALL_JS_ADD_JSWRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_CallJS_Add_jswrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 106)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 106), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 106), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest>::new_run_wasm_js_test_run_wasm_turbofan_run_call_js_add_jswrapped_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_call_js_add_jswrapped(execution_tier: TestExecutionTier) {
    let sigs = rt::room!(TestSignatures);
    let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::init_isolate_once()));
    let source = c"(function(a) { return a + 99; })".p();
    let js_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        Local::<Function>::cast(compile_run(source)).deref(),
    ));
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_i(), js_function };
    rt::object!(
        r = WasmRunner::<i32, i32>::construct_manually_imported_js_function(execution_tier, Ptr::to(&mut import.p()))
    );
    let js_index: u32 = 0;
    r.build(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_CALL_FUNCTION as u8, js_index as u8]));
    r.check_call_via_js(101.0, 2);
    r.check_call_via_js(199.0, 100);
    r.check_call_via_js(-666666801.0, -666666900);
}

impl RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_CALL_JS_ADD_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_CALL_JS_ADD_JSWRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunCallJSAddJswrappedTestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunCallJSAddJswrappedTestVtable {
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

pub unsafe fn run_js_select_test(tier: TestExecutionTier, which: i32) {
    let max_params: i32 = 8;
    let inputs = PredictableInputValues::new(0x100);
    let type_ = WASM_F64.to_value_type();
    let mut types: [ValueType; 9] = [type_, type_, type_, type_, type_, type_, type_, type_, type_];
    for num_params in which.wrapping_add(1)..max_params {
        let _scope = rt::scoped(HandleScope::new(WasmExecutionTestBase::init_isolate_once()));
        let mut sig = FunctionSig::new(1, num_params as usize, types.p().cast());
        let mut import = create_js_selector(sig.p(), which);
        rt::object!(r = WasmRunner0::<()>::construct_manually_imported_js_function(tier, Ptr::to(&mut import.p())));
        let js_index: u32 = 0;
        let t = r.new_function_function_sig(sig.p(), Ptr::null());
        {
            rt::scoped!(vector<u8, allocator<u8>>, code = vector::<u8, allocator<u8>>::new());
            for i in 0..num_params {
                let mut buf: [u8; 9] = [
                    EXPR_F64_CONST as u8,
                    bit_cast::<usize, _>(Ptr::to(&mut inputs.arg_d(i))) as u8,
                    (bit_cast::<usize, _>(Ptr::to(&mut inputs.arg_d(i))) >> 8) as u8,
                    (bit_cast::<usize, _>(Ptr::to(&mut inputs.arg_d(i))) >> 16) as u8,
                    (bit_cast::<usize, _>(Ptr::to(&mut inputs.arg_d(i))) >> 24) as u8,
                    (bit_cast::<usize, _>(Ptr::to(&mut inputs.arg_d(i))) >> 32) as u8,
                    (bit_cast::<usize, _>(Ptr::to(&mut inputs.arg_d(i))) >> 40) as u8,
                    (bit_cast::<usize, _>(Ptr::to(&mut inputs.arg_d(i))) >> 48) as u8,
                    (bit_cast::<usize, _>(Ptr::to(&mut inputs.arg_d(i))) >> 56) as u8,
                ];
                for __i in 0..rt::len(buf.p()) {
                    code.push_back_copy(*buf.p().cast::<u8>().add(__i));
                }
            }
            add_code!(code, EXPR_CALL_FUNCTION as u8, js_index as u8);
            let end = code.size();
            code.push_back_move(0);
            t.build_vector(vector_of_with_size(code.data_mut(), end).to_vector());
        }
        let expected = inputs.arg_d(which);
        r.check_call_apply_via_js(expected, t.function_index(), Vector::new());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelect0Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelect0Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelect_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect0Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelect0Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelect0Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelect0Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelect_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect0Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelect0Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 0);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect0TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect0TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect1Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelect1Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelect1Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelect_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 163), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect1Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelect1Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect1Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelect1Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelect1Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelect_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 163), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect1Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelect1Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_1_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 1);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect1TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect1TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect2Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelect2Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelect2Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelect_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 168), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect2Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelect2Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect2Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelect2Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelect2Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelect_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 168), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect2Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelect2Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_2_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 2);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect2TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect2TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect3Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelect3Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelect3Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelect_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 173)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 173), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 173), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect3Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelect3Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_3_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect3Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelect3Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelect3Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelect_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 173)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 173), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 173), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect3Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelect3Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_3_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 3);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect3TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect3TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect4Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelect4Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelect4Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_4(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelect_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 178), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect4Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelect4Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_4_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect4Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelect4Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelect4Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_4(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelect_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 178), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect4Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelect4Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_4_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect4TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect4TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect5Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelect5Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelect5Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_5(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_5_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelect_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 183)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 183), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 183), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect5Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelect5Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_5_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect5Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelect5Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelect5Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_5(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_5_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelect_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 183)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 183), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 183), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect5Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelect5Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_5_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_5(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 5);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect5TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect5TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelect6Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelect6Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_6_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelect_6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 188)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 188), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 188), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect6Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelect6Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_6_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelect6Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelect6Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_6_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelect_6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 188)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 188), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 188), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect6Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelect6Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_6_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_6(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 6);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect6TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect6TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelect7Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelect7Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelect7Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_7(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelect_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 193)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 193), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelect7Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelect7Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_7_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelect7Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelect7Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelect7Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_7(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelect_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 193)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 193), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelect7Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelect7Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_7_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_test(execution_tier, 7);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelect7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelect7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelect7TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelect7TestVtable {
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

pub unsafe fn run_wasm_select_test(tier: TestExecutionTier, which: i32) {
    let inputs = PredictableInputValues::new(0x200);
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let max_params: i32 = 8;
    for num_params in which.wrapping_add(1)..max_params {
        let type_ = WASM_F64.to_value_type();
        let mut types: [ValueType; 9] = [type_, type_, type_, type_, type_, type_, type_, type_, type_];
        let mut sig = FunctionSig::new(1, num_params as usize, types.p().cast());
        rt::object!(r = WasmRunner0::<()>::construct(tier));
        let t = r.new_function_function_sig(sig.p(), Ptr::null());
        t.build(initializer_list::of(&[EXPR_LOCAL_GET as u8, which as u8]));
        let mut args: [DirectHandle<Object, Handle<Object>>; 8] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(0)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(1)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(2)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(3)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(4)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(5)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(6)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(7)),
            ),
        ];
        let expected = inputs.arg_d(which);
        r.check_call_apply_via_js(
            expected,
            t.function_index(),
            Vector::with_data(args.p().cast(), max_params as usize),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelect_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 228)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 228), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 228), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect0Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelect_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 228)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 228), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 228), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect0Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 0);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect0TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect0TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelect_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 233)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 233), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 233), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect1Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelect_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 233)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 233), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 233), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect1Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_1_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 1);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect1TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect1TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelect_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 238)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 238), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 238), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect2Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelect_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 238)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 238), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 238), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect2Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_2_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 2);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect2TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect2TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelect_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 243), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect3Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_3_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelect_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 243), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect3Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_3_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 3);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect3TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect3TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_4(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelect_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 248)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 248), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 248), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect4Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_4_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_4(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelect_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 248)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 248), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 248), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect4Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_4_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect4TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect4TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_5(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_5_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelect_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 253)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 253), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 253), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect5Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_5_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_5(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_5_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_5_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_5_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelect_5".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 253)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 253), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 253), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect5Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_5_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_5(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 5);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect5Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT5_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect5TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect5TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_6_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelect_6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 258)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 258), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 258), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect6Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_6_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_6_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_6_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelect_6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 258)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 258), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 258), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect6Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_6_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_6(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 6);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect6TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect6TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_7(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelect_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 263)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 263), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 263), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelect7Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_7_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_7(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelect_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 263)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 263), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 263), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelect7Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_7_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_7(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_test(execution_tier, 7);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelect7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelect7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelect7TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelect7TestVtable {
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

pub unsafe fn run_wasm_select_align_test(tier: TestExecutionTier, num_args: i32, num_params: i32) {
    let inputs = PredictableInputValues::new(0x300);
    let isolate = WasmExecutionTestBase::init_isolate_once();
    rt::dcheck!(num_args <= 10);
    let type_ = WASM_F64.to_value_type();
    let mut types: [ValueType; 11] = [type_, type_, type_, type_, type_, type_, type_, type_, type_, type_, type_];
    let mut sig = FunctionSig::new(1, num_params as usize, types.p().cast());
    for which in 0..num_params {
        rt::object!(r = WasmRunner0::<()>::construct(tier));
        let t = r.new_function_function_sig(sig.p(), Ptr::null());
        t.build(initializer_list::of(&[EXPR_LOCAL_GET as u8, which as u8]));
        let mut args: [DirectHandle<Object, Handle<Object>>; 10] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(0)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(1)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(2)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(3)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(4)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(5)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(6)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(7)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(8)),
            ),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(inputs.arg_d(9)),
            ),
        ];
        let nan: f64 = f64::NAN;
        let expected: f64 = if which < num_args { inputs.arg_d(which) } else { nan };
        r.check_call_apply_via_js(expected, t.function_index(), Vector::with_data(args.p().cast(), num_args as usize));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 303), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 303), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 0, 1);
    run_wasm_select_align_test(execution_tier, 0, 2);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign0TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign0TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 309)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 309), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 309), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 309)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 309), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 309), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_1_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 1, 2);
    run_wasm_select_align_test(execution_tier, 1, 3);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign1TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign1TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 315)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 315), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 315), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 315)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 315), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 315), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_2_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 2, 3);
    run_wasm_select_align_test(execution_tier, 2, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign2TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign2TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 321)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 321), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 321), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_3_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 321)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 321), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 321), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_3_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 3, 3);
    run_wasm_select_align_test(execution_tier, 3, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign3TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign3TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_4(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 327)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 327), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_4_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_4(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 327)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 327), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 327), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_4_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_wasm_select_align_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_wasm_select_align_test(execution_tier, 4, 3);
    run_wasm_select_align_test(execution_tier, 4, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign4TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign4TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_7(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 333), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_7_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_7(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 333), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_7_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign7TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign7TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_8(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_8_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 340)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 340), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 340), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_8_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_8(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_8_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 340)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 340), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 340), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_8_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign8TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign8TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_9_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_9_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 348)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 348), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 348), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_9_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_9_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_9_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 348)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 348), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 348), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_9_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign9TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign9TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_10(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_10_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_10_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN_10_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_WASMSelectAlign_10".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 356)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 356), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 356), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10Test>::new_run_wasm_js_test_run_wasm_liftoff_run_wasm_select_align_10_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test {
    pub unsafe fn test_body(&self) { run_wasm_run_wasm_select_align_10(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_10_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_10_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN_10_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_WASMSelectAlign_10".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 356)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 356), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 356), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test>::new_run_wasm_js_test_run_wasm_turbofan_run_wasm_select_align_10_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_WASM_SELECT_ALIGN10_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_WASM_SELECT_ALIGN10_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunWASMSelectAlign10TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunWASMSelectAlign10TestVtable {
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

pub unsafe fn run_js_select_align_test(tier: TestExecutionTier, num_args: i32, num_params: i32) {
    let inputs = PredictableInputValues::new(0x400);
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let factory = isolate.factory();
    let max_params: i32 = 10;
    check_le!(num_args, max_params, c"num_args <= kMaxParams");
    check_le!(num_params, max_params, c"num_params <= kMaxParams");
    let type_ = WASM_F64.to_value_type();
    let mut types: [ValueType; 11] = [type_, type_, type_, type_, type_, type_, type_, type_, type_, type_, type_];
    let mut sig = FunctionSig::new(1, num_params as usize, types.p().cast());
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"RunJSSelectAlignTest".p()));
    // Build the calling code.
    rt::scoped!(vector<u8, allocator<u8>>, code = vector::<u8, allocator<u8>>::new());
    for i in 0..num_params {
        let mut buf: [u8; 2] = [EXPR_LOCAL_GET as u8, i as u8];
        for __i in 0..rt::len(buf.p()) {
            code.push_back_copy(*buf.p().cast::<u8>().add(__i));
        }
    }
    let imported_js_index: u8 = 0;
    add_code!(code, EXPR_CALL_FUNCTION as u8, imported_js_index);
    let end = code.size();
    code.push_back_move(0);
    // Call different select JS functions.
    for which in 0..num_params {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut import = create_js_selector(sig.p(), which);
        rt::object!(r = WasmRunner0::<()>::construct_manually_imported_js_function(tier, Ptr::to(&mut import.p())));
        let t = r.new_function_function_sig(sig.p(), Ptr::null());
        t.build_vector(vector_of_with_size(code.data_mut(), end).to_vector());
        let mut args: [DirectHandle<Object, Handle<Object>>; 10] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(0))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(1))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(2))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(3))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(4))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(5))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(6))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(7))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(8))),
            DirectHandle::<Object, Handle<Object>>::from_handle_number(factory.new_number_young(inputs.arg_d(9))),
        ];
        let nan: f64 = f64::NAN;
        let expected: f64 = if which < num_args { inputs.arg_d(which) } else { nan };
        r.check_call_apply_via_js(expected, t.function_index(), Vector::with_data(args.p().cast(), num_args as usize));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 420)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 420), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_0_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 420)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 420), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_align_0(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 0, 1);
    run_js_select_align_test(execution_tier, 0, 2);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign0TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign0TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 426)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 426), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 426), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_1_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_1_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 426)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 426), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 426), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_1_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_align_1(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 1, 2);
    run_js_select_align_test(execution_tier, 1, 3);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign1TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign1TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 432)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 432), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 432), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_2_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_2_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 432)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 432), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 432), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_2_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_align_2(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 2, 3);
    run_js_select_align_test(execution_tier, 2, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign2TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign2TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 438)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 438), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 438), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_3_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_3_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 438)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 438), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 438), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_3_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_align_3(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 3, 3);
    run_js_select_align_test(execution_tier, 3, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign3TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign3TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_4(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 444)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 444), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 444), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_4_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_4(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_4_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_4_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_4_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_4".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 444)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 444), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 444), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_4_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_js_select_align_4(execution_tier: TestExecutionTier) {
    WasmExecutionTestBase::init_isolate_once();
    run_js_select_align_test(execution_tier, 4, 3);
    run_js_select_align_test(execution_tier, 4, 4);
}

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN4_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign4TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign4TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_7(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 450)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 450), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 450), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_7_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_7(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_7_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 450)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 450), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 450), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_7_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign7TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign7TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_8(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_8_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 458)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 458), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 458), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_8_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_8(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_8_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 458)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 458), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 458), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_8_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign8TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign8TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_9_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_9_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 466)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 466), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 466), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_9_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_9_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_9_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 466)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 466), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 466), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_9_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign9TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign9TestVtable {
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
pub struct RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_10(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_10_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_10_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN_10_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_JSSelectAlign_10".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 474)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 474), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 474), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10Test>::new_run_wasm_js_test_run_wasm_liftoff_run_js_select_align_10_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test {
    pub unsafe fn test_body(&self) { run_wasm_run_js_select_align_10(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_10_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_10_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN_10_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_JSSelectAlign_10".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 474)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 474), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 474), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test>::new_run_wasm_js_test_run_wasm_turbofan_run_js_select_align_10_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_JS_SELECT_ALIGN10_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_JS_SELECT_ALIGN10_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunJSSelectAlign10TestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunJSSelectAlign10TestVtable {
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

// Set up a test with an import, so we can return call it.
// Create a javascript function that returns left or right arguments
// depending on the value of the third argument
// function (a,b,c){ if(c)return a; return b; }

pub unsafe fn run_picker_test(tier: TestExecutionTier, indirect: bool) {
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    let source = c"(function(a,b,c) { if(c)return a; return b; })".p();
    let js_function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        Local::<Function>::cast(compile_run(source)).deref(),
    ));
    let mut import = ManuallyImportedJSFunction { sig: TestSignatures::i_iii(), js_function };
    rt::object!(r = WasmRunner::<i32, i32>::construct_manually_imported_js_function(tier, Ptr::to(&mut import.p())));
    let js_index: u32 = 0;
    let left: i32 = -2;
    let right: i32 = 3;
    let rc_fn = r.new_function_function_sig(TestSignatures::i_i(), c"rc".p());
    if indirect {
        let sig_index = r.builder().add_signature(TestSignatures::i_iii());
        let mut indirect_function_table: [u16; 1] = [js_index as u16];
        r.builder().add_indirect_function_table(
            indirect_function_table.p().cast(),
            rt::len(indirect_function_table.p()) as u32,
            WASM_FUNC_REF.to_value_type(),
        );
        rc_fn.build(initializer_list::of(&[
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
            EXPR_I32_CONST as u8,
            ((js_index & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
            (((js_index as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((js_index as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((js_index as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((js_index as i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_RETURN_CALL_INDIRECT as u8,
            to_byte_module_type_index(sig_index),
            0,
        ]));
    } else {
        rc_fn.build(initializer_list::of(&[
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
        ]));
    }
    let mut args_left: [DirectHandle<Object, Handle<Object>>; 1] =
        [DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(1.0))];
    r.check_call_apply_via_js(left as f64, rc_fn.function_index(), vector_of_2(args_left.p()).to_vector());
    let mut args_right: [DirectHandle<Object, Handle<Object>>; 1] =
        [DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(0.0))];
    r.check_call_apply_via_js(right as f64, rc_fn.function_index(), vector_of_2(args_right.p()).to_vector());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest {
    pub unsafe fn test_body(&self) { run_wasm_run_return_call_imported_function(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_liftoff_run_return_call_imported_function_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_Run_ReturnCallImportedFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 531)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 531), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 531), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest>(TestFactoryImpl::<RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest>::new_run_wasm_js_test_run_wasm_liftoff_run_return_call_imported_function_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest, base: WasmExecutionTestBase);

impl RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest {
    pub unsafe fn test_body(&self) { run_wasm_run_return_call_imported_function(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_js_test_run_wasm_turbofan_run_return_call_imported_function_test_test_info() {
    *RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmJsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_Run_ReturnCallImportedFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 531)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 531), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-js-unittest.cc".p(), 531), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest>(TestFactoryImpl::<RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest>::new_run_wasm_js_test_run_wasm_turbofan_run_return_call_imported_function_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_run_return_call_imported_function(execution_tier: TestExecutionTier) {
    run_picker_test(execution_tier, false);
}

impl RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_LIFTOFF_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_JS_TEST_RUN_WASM_TURBOFAN_RUN_RETURN_CALL_IMPORTED_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmLiftoffRunReturnCallImportedFunctionTestVtable {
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
    type_info: ptr::null(),
    slots: RunWasmJsTestRunWasmTurbofanRunReturnCallImportedFunctionTestVtable {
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
