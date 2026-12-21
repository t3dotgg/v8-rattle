// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsops-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrRunJSOpsTestArrayLiteralTest, UniquePtrRunJSOpsTestBinopAddTest, UniquePtrRunJSOpsTestBinopAndTest,
    UniquePtrRunJSOpsTestBinopDivideTest, UniquePtrRunJSOpsTestBinopEqualTest,
    UniquePtrRunJSOpsTestBinopGreaterThanOrEqualTest, UniquePtrRunJSOpsTestBinopGreaterThanTest,
    UniquePtrRunJSOpsTestBinopInTest, UniquePtrRunJSOpsTestBinopInstanceOfTest,
    UniquePtrRunJSOpsTestBinopLessThanOrEqualTest, UniquePtrRunJSOpsTestBinopLessThanTest,
    UniquePtrRunJSOpsTestBinopModulusTest, UniquePtrRunJSOpsTestBinopMultiplyTest,
    UniquePtrRunJSOpsTestBinopNotEqualTest, UniquePtrRunJSOpsTestBinopOrTest, UniquePtrRunJSOpsTestBinopShiftLeftTest,
    UniquePtrRunJSOpsTestBinopShiftRightLogicalTest, UniquePtrRunJSOpsTestBinopShiftRightTest,
    UniquePtrRunJSOpsTestBinopStrictEqualTest, UniquePtrRunJSOpsTestBinopSubtractTest,
    UniquePtrRunJSOpsTestBinopXorTest, UniquePtrRunJSOpsTestBlockLoadStoreNestedTest,
    UniquePtrRunJSOpsTestBlockLoadStoreTest, UniquePtrRunJSOpsTestClassLiteralTest,
    UniquePtrRunJSOpsTestContextLoadTest, UniquePtrRunJSOpsTestContextStoreTest, UniquePtrRunJSOpsTestGlobalLoadTest,
    UniquePtrRunJSOpsTestGlobalStoreStrictTest, UniquePtrRunJSOpsTestLookupLoadTest,
    UniquePtrRunJSOpsTestLookupStoreTest, UniquePtrRunJSOpsTestObjectLiteralComputedTest,
    UniquePtrRunJSOpsTestObjectLiteralGetterTest, UniquePtrRunJSOpsTestObjectLiteralNonStringTest,
    UniquePtrRunJSOpsTestObjectLiteralPrototypeTest, UniquePtrRunJSOpsTestPropertyKeyedDeleteTest,
    UniquePtrRunJSOpsTestPropertyKeyedLoadTest, UniquePtrRunJSOpsTestPropertyKeyedStoreTest,
    UniquePtrRunJSOpsTestPropertyNamedDeleteTest, UniquePtrRunJSOpsTestPropertyNamedLoadTest,
    UniquePtrRunJSOpsTestPropertyNamedStoreTest, UniquePtrRunJSOpsTestRegExpLiteralTest,
    UniquePtrRunJSOpsTestUnopCountPostTest, UniquePtrRunJSOpsTestUnopCountPreTest, UniquePtrRunJSOpsTestUnopNotTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::handles::handles::DirectHandle;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopAddTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopAddTest, base: TestWithContext);

impl RunJSOpsTestBinopAddTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a + b; })".p(),
                0
            )
        );
        t.check_call_f64(3.0, 1.0, 2.0);
        t.check_call_f64(-11.0, -2.0, -9.0);
        t.check_call_f64(-11.0, -1.5, -9.5);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"AB".p())),
            DirectHandle::from_handle_string(t.new_string(c"A".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"A11".p())),
            DirectHandle::from_handle_string(t.new_string(c"A".p())),
            DirectHandle::from_handle(t.new_number(11.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"12B".p())),
            DirectHandle::from_handle(t.new_number(12.0)),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"38".p())),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"8".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"31".p())),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"3[object Object]".p())),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopAdd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    15,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                15,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                15,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopAddTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopAddTest>::new_run_js_ops_test_binop_add_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopAddTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopAddTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_ADD_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopAddTestVtable {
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
pub struct RunJSOpsTestBinopSubtractTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopSubtractTest, base: TestWithContext);

impl RunJSOpsTestBinopSubtractTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a - b; })".p(),
                0
            )
        );
        t.check_call_f64(3.0, 4.0, 1.0);
        t.check_call_f64(3.0, 4.5, 1.5);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(-9.0)),
            DirectHandle::from_handle_string(t.new_string(c"0".p())),
            DirectHandle::from_handle(t.new_number(9.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(-9.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle_string(t.new_string(c"9".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"2".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_SUBTRACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_subtract_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_SUBTRACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopSubtract".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    30,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                30,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                30,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopSubtractTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopSubtractTest>::new_run_js_ops_test_binop_subtract_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopSubtractTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_SUBTRACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopSubtractTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopSubtractTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopSubtractTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_SUBTRACT_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopSubtractTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopSubtractTestVtable {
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
pub struct RunJSOpsTestBinopMultiplyTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopMultiplyTest, base: TestWithContext);

impl RunJSOpsTestBinopMultiplyTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a * b; })".p(),
                0
            )
        );
        t.check_call_f64(6.0, 3.0, 2.0);
        t.check_call_f64(4.5, 2.0, 2.25);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(6.0)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle(t.new_number(2.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.5)),
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle_string(t.new_string(c"2.25".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(6.0)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"2".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_MULTIPLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_multiply_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_MULTIPLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopMultiply".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    43,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                43,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                43,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopMultiplyTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopMultiplyTest>::new_run_js_ops_test_binop_multiply_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopMultiplyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_MULTIPLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopMultiplyTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopMultiplyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_MULTIPLY_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopMultiplyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopMultiplyTestVtable {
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
pub struct RunJSOpsTestBinopDivideTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopDivideTest, base: TestWithContext);

impl RunJSOpsTestBinopDivideTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a / b; })".p(),
                0
            )
        );
        t.check_call_f64(2.0, 8.0, 4.0);
        t.check_call_f64(2.1, 8.4, 4.0);
        t.check_call_f64(f64::INFINITY, 8.0, 0.0);
        t.check_call_f64(-f64::INFINITY, -8.0, 0.0);
        t.check_call_with_object_and_object(
            t.infinity(),
            DirectHandle::from_handle(t.new_number(8.0)),
            DirectHandle::from_handle_string(t.new_string(c"0".p())),
        );
        t.check_call_with_object_and_object(
            t.minus_infinity(),
            DirectHandle::from_handle_string(t.new_string(c"-8".p())),
            DirectHandle::from_handle(t.new_number(0.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.5)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"2".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.5)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"([2])".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_DIVIDE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_divide_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_DIVIDE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopDivide".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    56,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                56,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                56,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopDivideTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopDivideTest>::new_run_js_ops_test_binop_divide_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopDivideTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_DIVIDE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopDivideTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopDivideTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopDivideTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_DIVIDE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopDivideTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopDivideTestVtable {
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
pub struct RunJSOpsTestBinopModulusTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopModulusTest, base: TestWithContext);

impl RunJSOpsTestBinopModulusTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a % b; })".p(),
                0
            )
        );
        t.check_call_f64(3.0, 8.0, 5.0);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle_string(t.new_string(c"8".p())),
            DirectHandle::from_handle(t.new_number(5.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle(t.new_number(8.0)),
            DirectHandle::from_handle_string(t.new_string(c"5".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"2".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_string(t.new_string(c"B".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"([2])".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"3".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_MODULUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_modulus_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_MODULUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopModulus".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    71,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                71,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                71,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopModulusTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopModulusTest>::new_run_js_ops_test_binop_modulus_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopModulusTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_MODULUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopModulusTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopModulusTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopModulusTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_MODULUS_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopModulusTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopModulusTestVtable {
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
pub struct RunJSOpsTestBinopShiftLeftTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopShiftLeftTest, base: TestWithContext);

impl RunJSOpsTestBinopShiftLeftTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a << b; })".p(),
                0
            )
        );
        t.check_call_f64(4.0, 2.0, 1.0);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle_string(t.new_string(c"2".p())),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle_string(t.new_string(c"1".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_LEFT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_shift_left_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_SHIFT_LEFT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopShiftLeft".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    83,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                83,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                83,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopShiftLeftTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopShiftLeftTest>::new_run_js_ops_test_binop_shift_left_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopShiftLeftTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_SHIFT_LEFT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftLeftTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopShiftLeftTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_LEFT_TEST_VTABLE: rt::Const<
    (rt::VTable<RunJSOpsTestBinopShiftLeftTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBinopShiftLeftTestVtable {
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
pub struct RunJSOpsTestBinopShiftRightTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopShiftRightTest, base: TestWithContext);

impl RunJSOpsTestBinopShiftRightTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a >> b; })".p(),
                0
            )
        );
        t.check_call_f64(4.0, 8.0, 1.0);
        t.check_call_f64(-4.0, -8.0, 1.0);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle_string(t.new_string(c"8".p())),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle(t.new_number(8.0)),
            DirectHandle::from_handle_string(t.new_string(c"1".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_shift_right_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopShiftRight".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    91,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                91,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                91,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopShiftRightTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopShiftRightTest>::new_run_js_ops_test_binop_shift_right_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopShiftRightTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftRightTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopShiftRightTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopShiftRightTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBinopShiftRightTestVtable {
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
pub struct RunJSOpsTestBinopShiftRightLogicalTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopShiftRightLogicalTest, base: TestWithContext);

impl RunJSOpsTestBinopShiftRightLogicalTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a >>> b; })".p(),
                0
            )
        );
        t.check_call_f64(4.0, 8.0, 1.0);
        t.check_call_f64(2147483644.0, -8.0, 1.0);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle_string(t.new_string(c"8".p())),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(4.0)),
            DirectHandle::from_handle(t.new_number(8.0)),
            DirectHandle::from_handle_string(t.new_string(c"1".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_shift_right_logical_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_LOGICAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"BinopShiftRightLogical".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 100), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopShiftRightLogicalTest>(TestFactoryImpl::<RunJSOpsTestBinopShiftRightLogicalTest>::new_run_js_ops_test_binop_shift_right_logical_test())).0).release().cast())
    };
}

impl RunJSOpsTestBinopShiftRightLogicalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_LOGICAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopShiftRightLogicalTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopShiftRightLogicalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_SHIFT_RIGHT_LOGICAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopShiftRightLogicalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBinopShiftRightLogicalTestVtable {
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
pub struct RunJSOpsTestBinopAndTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopAndTest, base: TestWithContext);

impl RunJSOpsTestBinopAndTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a & b; })".p(),
                0
            )
        );
        t.check_call_f64(7.0, 7.0, 15.0);
        t.check_call_f64(7.0, 15.0, 7.0);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle_string(t.new_string(c"15".p())),
            DirectHandle::from_handle(t.new_number(7.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle(t.new_number(15.0)),
            DirectHandle::from_handle_string(t.new_string(c"7".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_and_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopAnd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    109,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                109,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                109,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopAndTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopAndTest>::new_run_js_ops_test_binop_and_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopAndTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopAndTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_AND_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopAndTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopAndTestVtable {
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
pub struct RunJSOpsTestBinopOrTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopOrTest, base: TestWithContext);

impl RunJSOpsTestBinopOrTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a | b; })".p(),
                0
            )
        );
        t.check_call_f64(6.0, 4.0, 2.0);
        t.check_call_f64(6.0, 2.0, 4.0);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(6.0)),
            DirectHandle::from_handle_string(t.new_string(c"2".p())),
            DirectHandle::from_handle(t.new_number(4.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(6.0)),
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle_string(t.new_string(c"4".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_or_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopOr".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    118,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                118,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                118,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopOrTest>(TestFactoryImpl::<
                    RunJSOpsTestBinopOrTest,
                >::new_run_js_ops_test_binop_or_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopOrTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopOrTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_OR_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopOrTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopOrTestVtable {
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
pub struct RunJSOpsTestBinopXorTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopXorTest, base: TestWithContext);

impl RunJSOpsTestBinopXorTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a ^ b; })".p(),
                0
            )
        );
        t.check_call_f64(7.0, 15.0, 8.0);
        t.check_call_f64(7.0, 8.0, 15.0);
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle_string(t.new_string(c"8".p())),
            DirectHandle::from_handle(t.new_number(15.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle(t.new_number(8.0)),
            DirectHandle::from_handle_string(t.new_string(c"15".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_xor_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopXor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    127,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                127,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                127,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopXorTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopXorTest>::new_run_js_ops_test_binop_xor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopXorTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopXorTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_XOR_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopXorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopXorTestVtable {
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
pub struct RunJSOpsTestBinopStrictEqualTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopStrictEqualTest, base: TestWithContext);

impl RunJSOpsTestBinopStrictEqualTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a === b; })".p(),
                0
            )
        );
        t.check_true_f64(7.0, 7.0);
        t.check_false_f64(7.0, 8.0);
        t.check_true_f64(7.1, 7.1);
        t.check_false_f64(7.1, 8.1);
        t.check_true_with_object(
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.new_number(7.0)),
        );
        TestWithIsolate::try_run_js(self, c"var o = { desc : 'I am a singleton' }".p());
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_STRICT_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_strict_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_STRICT_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopStrictEqual".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    136,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                136,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                136,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopStrictEqualTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopStrictEqualTest>::new_run_js_ops_test_binop_strict_equal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopStrictEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_STRICT_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopStrictEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopStrictEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_STRICT_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopStrictEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBinopStrictEqualTestVtable {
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
pub struct RunJSOpsTestBinopEqualTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopEqualTest, base: TestWithContext);

impl RunJSOpsTestBinopEqualTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a == b; })".p(),
                0
            )
        );
        t.check_true_f64(7.0, 7.0);
        t.check_false_f64(7.0, 8.0);
        t.check_true_f64(7.1, 7.1);
        t.check_false_f64(7.1, 8.1);
        t.check_true_with_object(
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        TestWithIsolate::try_run_js(self, c"var o = { desc : 'I am a singleton' }".p());
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopEqual".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    155,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                155,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                155,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopEqualTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopEqualTest>::new_run_js_ops_test_binop_equal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopEqualTestVtable {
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
pub struct RunJSOpsTestBinopNotEqualTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopNotEqualTest, base: TestWithContext);

impl RunJSOpsTestBinopNotEqualTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a != b; })".p(),
                0
            )
        );
        t.check_false_f64(7.0, 7.0);
        t.check_true_f64(7.0, 8.0);
        t.check_false_f64(7.1, 7.1);
        t.check_true_f64(7.1, 8.1);
        t.check_false_with_object(
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        TestWithIsolate::try_run_js(self, c"var o = { desc : 'I am a singleton' }".p());
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"([1])".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_NOT_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_not_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_NOT_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopNotEqual".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    172,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                172,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                172,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopNotEqualTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopNotEqualTest>::new_run_js_ops_test_binop_not_equal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopNotEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_NOT_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopNotEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopNotEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_NOT_EQUAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopNotEqualTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopNotEqualTestVtable {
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
pub struct RunJSOpsTestBinopLessThanTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopLessThanTest, base: TestWithContext);

impl RunJSOpsTestBinopLessThanTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a < b; })".p(),
                0
            )
        );
        t.check_true_f64(7.0, 8.0);
        t.check_false_f64(8.0, 7.0);
        t.check_true_f64(-8.1, -8.0);
        t.check_false_f64(-8.0, -8.1);
        t.check_false_f64(0.111, 0.111);
        t.check_false_with_object(
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"6.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"8.1".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_LESS_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_less_than_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_LESS_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopLessThan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    189,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                189,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                189,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopLessThanTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopLessThanTest>::new_run_js_ops_test_binop_less_than_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopLessThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_LESS_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopLessThanTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopLessThanTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopLessThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_LESS_THAN_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopLessThanTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopLessThanTestVtable {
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
pub struct RunJSOpsTestBinopLessThanOrEqualTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopLessThanOrEqualTest, base: TestWithContext);

impl RunJSOpsTestBinopLessThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a <= b; })".p(),
                0
            )
        );
        t.check_true_f64(7.0, 8.0);
        t.check_false_f64(8.0, 7.0);
        t.check_true_f64(-8.1, -8.0);
        t.check_false_f64(-8.0, -8.1);
        t.check_true_f64(0.111, 0.111);
        t.check_true_with_object(
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"6.1".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"8.1".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_LESS_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_less_than_or_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_LESS_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"BinopLessThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 204)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 204), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 204), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopLessThanOrEqualTest>(TestFactoryImpl::<RunJSOpsTestBinopLessThanOrEqualTest>::new_run_js_ops_test_binop_less_than_or_equal_test())).0).release().cast())
    };
}

impl RunJSOpsTestBinopLessThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_LESS_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopLessThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopLessThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_LESS_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopLessThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBinopLessThanOrEqualTestVtable {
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
pub struct RunJSOpsTestBinopGreaterThanTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopGreaterThanTest, base: TestWithContext);

impl RunJSOpsTestBinopGreaterThanTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a > b; })".p(),
                0
            )
        );
        t.check_false_f64(7.0, 8.0);
        t.check_true_f64(8.0, 7.0);
        t.check_false_f64(-8.1, -8.0);
        t.check_true_f64(-8.0, -8.1);
        t.check_false_f64(0.111, 0.111);
        t.check_false_with_object(
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"6.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"8.1".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_GREATER_THAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_greater_than_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_GREATER_THAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopGreaterThan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    219,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                219,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                219,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopGreaterThanTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopGreaterThanTest>::new_run_js_ops_test_binop_greater_than_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopGreaterThanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_GREATER_THAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopGreaterThanTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopGreaterThanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_GREATER_THAN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopGreaterThanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBinopGreaterThanTestVtable {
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
pub struct RunJSOpsTestBinopGreaterThanOrEqualTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopGreaterThanOrEqualTest, base: TestWithContext);

impl RunJSOpsTestBinopGreaterThanOrEqualTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a >= b; })".p(),
                0
            )
        );
        t.check_false_f64(7.0, 8.0);
        t.check_true_f64(8.0, 7.0);
        t.check_false_f64(-8.1, -8.0);
        t.check_true_f64(-8.0, -8.1);
        t.check_true_f64(0.111, 0.111);
        t.check_true_with_object(
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"6.1".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"7.1".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(7.1)),
            DirectHandle::from_handle_string(t.new_string(c"8.1".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_greater_than_or_equal_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_GREATER_THAN_OR_EQUAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"BinopGreaterThanOrEqual".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 234), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopGreaterThanOrEqualTest>(TestFactoryImpl::<RunJSOpsTestBinopGreaterThanOrEqualTest>::new_run_js_ops_test_binop_greater_than_or_equal_test())).0).release().cast())
    };
}

impl RunJSOpsTestBinopGreaterThanOrEqualTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_GREATER_THAN_OR_EQUAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopGreaterThanOrEqualTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopGreaterThanOrEqualTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_GREATER_THAN_OR_EQUAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopGreaterThanOrEqualTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBinopGreaterThanOrEqualTestVtable {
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
pub struct RunJSOpsTestBinopInTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopInTest, base: TestWithContext);

impl RunJSOpsTestBinopInTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a in b; })".p(),
                0
            )
        );
        t.check_true_with_object(
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:42})".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(123.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:65})".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"([1,2,3])".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_IN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_in_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_IN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopIn".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    249,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                249,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                249,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopInTest>(TestFactoryImpl::<
                    RunJSOpsTestBinopInTest,
                >::new_run_js_ops_test_binop_in_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopInTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_IN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopInTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopInTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopInTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_IN_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestBinopInTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestBinopInTestVtable {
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
pub struct RunJSOpsTestBinopInstanceOfTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBinopInstanceOfTest, base: TestWithContext);

impl RunJSOpsTestBinopInstanceOfTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { return a instanceof b; })".p(),
                0
            )
        );
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(new Number(23))".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"Number".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(new Number(23))".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"String".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(new String('a'))".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"Number".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(new String('b'))".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"String".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"Number".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_string(t.new_string(c"abc".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"String".p())),
        );
        TestWithIsolate::try_run_js(self, c"var bound = (function() {}).bind(undefined)".p());
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(new bound())".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"bound".p())),
        );
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(new bound())".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"Object".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(new bound())".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"Number".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BINOP_INSTANCE_OF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_binop_instance_of_test_test_info() {
    *RUN_JS_OPS_TEST_BINOP_INSTANCE_OF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BinopInstanceOf".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    258,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                258,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                258,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBinopInstanceOfTest>(
                    TestFactoryImpl::<RunJSOpsTestBinopInstanceOfTest>::new_run_js_ops_test_binop_instance_of_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBinopInstanceOfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BINOP_INSTANCE_OF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBinopInstanceOfTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBinopInstanceOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BINOP_INSTANCE_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBinopInstanceOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBinopInstanceOfTestVtable {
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
pub struct RunJSOpsTestUnopNotTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestUnopNotTest, base: TestWithContext);

impl RunJSOpsTestUnopNotTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function(a) { return !a; })".p(), 0)
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.new_number(123.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_UNOP_NOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_unop_not_test_test_info() {
    *RUN_JS_OPS_TEST_UNOP_NOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnopNot".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    274,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                274,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                274,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestUnopNotTest>(TestFactoryImpl::<
                    RunJSOpsTestUnopNotTest,
                >::new_run_js_ops_test_unop_not_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestUnopNotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_UNOP_NOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopNotTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub delete: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestUnopNotTest),
    pub setup: unsafe fn(*mut RunJSOpsTestUnopNotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_UNOP_NOT_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestUnopNotTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestUnopNotTestVtable {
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
pub struct RunJSOpsTestUnopCountPostTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestUnopCountPostTest, base: TestWithContext);

impl RunJSOpsTestUnopCountPostTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function(a) { return a++; })".p(), 0)
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.3)),
            DirectHandle::from_handle(t.new_number(2.3)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(123.0)),
            DirectHandle::from_handle(t.new_number(123.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle_string(t.new_string(c"7".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_UNOP_COUNT_POST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_unop_count_post_test_test_info() {
    *RUN_JS_OPS_TEST_UNOP_COUNT_POST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnopCountPost".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    286,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                286,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                286,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestUnopCountPostTest>(
                    TestFactoryImpl::<RunJSOpsTestUnopCountPostTest>::new_run_js_ops_test_unop_count_post_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestUnopCountPostTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_UNOP_COUNT_POST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopCountPostTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub delete: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestUnopCountPostTest),
    pub setup: unsafe fn(*mut RunJSOpsTestUnopCountPostTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_UNOP_COUNT_POST_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestUnopCountPostTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestUnopCountPostTestVtable {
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
pub struct RunJSOpsTestUnopCountPreTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestUnopCountPreTest, base: TestWithContext);

impl RunJSOpsTestUnopCountPreTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function(a) { return ++a; })".p(), 0)
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.new_number(0.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(3.3)),
            DirectHandle::from_handle(t.new_number(2.3)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(124.0)),
            DirectHandle::from_handle(t.new_number(123.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(8.0)),
            DirectHandle::from_handle_string(t.new_string(c"7".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.nan()),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_UNOP_COUNT_PRE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_unop_count_pre_test_test_info() {
    *RUN_JS_OPS_TEST_UNOP_COUNT_PRE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UnopCountPre".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    300,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                300,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                300,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestUnopCountPreTest>(
                    TestFactoryImpl::<RunJSOpsTestUnopCountPreTest>::new_run_js_ops_test_unop_count_pre_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestUnopCountPreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_UNOP_COUNT_PRE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestUnopCountPreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestUnopCountPreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestUnopCountPreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_UNOP_COUNT_PRE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestUnopCountPreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestUnopCountPreTestVtable {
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
pub struct RunJSOpsTestPropertyNamedLoadTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestPropertyNamedLoadTest, base: TestWithContext);

impl RunJSOpsTestPropertyNamedLoadTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function(a,b) { return a.x; })".p(), 0)
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle_js_object(t.new_object(c"({y:23})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_named_load_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_NAMED_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PropertyNamedLoad".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    314,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                314,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                314,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestPropertyNamedLoadTest>(
                    TestFactoryImpl::<RunJSOpsTestPropertyNamedLoadTest>::new_run_js_ops_test_property_named_load_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestPropertyNamedLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_PROPERTY_NAMED_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyNamedLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyNamedLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestPropertyNamedLoadTestVtable {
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
pub struct RunJSOpsTestPropertyKeyedLoadTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestPropertyKeyedLoadTest, base: TestWithContext);

impl RunJSOpsTestPropertyKeyedLoadTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function(a,b) { return a[b]; })".p(), 0)
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(42.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"([23,42,65])".p())),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle_js_object(t.new_object(c"([23,42,65])".p())),
            DirectHandle::from_handle(t.new_number(4.0)),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_keyed_load_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_KEYED_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PropertyKeyedLoad".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    321,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                321,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                321,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestPropertyKeyedLoadTest>(
                    TestFactoryImpl::<RunJSOpsTestPropertyKeyedLoadTest>::new_run_js_ops_test_property_keyed_load_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestPropertyKeyedLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_PROPERTY_KEYED_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyKeyedLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyKeyedLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestPropertyKeyedLoadTestVtable {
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
pub struct RunJSOpsTestPropertyNamedStoreTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestPropertyNamedStoreTest, base: TestWithContext);

impl RunJSOpsTestPropertyNamedStoreTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { a.x = 7; return a.x; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_named_store_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_NAMED_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"PropertyNamedStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 330)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 330), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 330), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestPropertyNamedStoreTest>(TestFactoryImpl::<RunJSOpsTestPropertyNamedStoreTest>::new_run_js_ops_test_property_named_store_test())).0).release().cast())
    };
}

impl RunJSOpsTestPropertyNamedStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_PROPERTY_NAMED_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyNamedStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyNamedStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestPropertyNamedStoreTestVtable {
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
pub struct RunJSOpsTestPropertyKeyedStoreTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestPropertyKeyedStoreTest, base: TestWithContext);

impl RunJSOpsTestPropertyKeyedStoreTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { a[b] = 7; return a.x; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(7.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(9.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:9})".p())),
            DirectHandle::from_handle_string(t.new_string(c"y".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_keyed_store_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_KEYED_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"PropertyKeyedStore".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 337)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 337), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 337), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestPropertyKeyedStoreTest>(TestFactoryImpl::<RunJSOpsTestPropertyKeyedStoreTest>::new_run_js_ops_test_property_keyed_store_test())).0).release().cast())
    };
}

impl RunJSOpsTestPropertyKeyedStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_PROPERTY_KEYED_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyKeyedStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyKeyedStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestPropertyKeyedStoreTestVtable {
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
pub struct RunJSOpsTestPropertyNamedDeleteTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestPropertyNamedDeleteTest, base: TestWithContext);

impl RunJSOpsTestPropertyNamedDeleteTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { return delete a.x; })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"var o = Object.create({}, { x: { value:23 } });".p());
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"({x:42})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"({})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_DELETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_named_delete_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_NAMED_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"PropertyNamedDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 345)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 345), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 345), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestPropertyNamedDeleteTest>(TestFactoryImpl::<RunJSOpsTestPropertyNamedDeleteTest>::new_run_js_ops_test_property_named_delete_test())).0).release().cast())
    };
}

impl RunJSOpsTestPropertyNamedDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_PROPERTY_NAMED_DELETE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyNamedDeleteTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyNamedDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_NAMED_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyNamedDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestPropertyNamedDeleteTestVtable {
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
pub struct RunJSOpsTestPropertyKeyedDeleteTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestPropertyKeyedDeleteTest, base: TestWithContext);

impl RunJSOpsTestPropertyKeyedDeleteTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a, b) { return delete a[b]; })".p(),
                0
            )
        );
        TestWithIsolate::try_run_js(self, c"function getX() { return 'x'; }".p());
        TestWithIsolate::try_run_js(self, c"var o = Object.create({}, { x: { value:23 } });".p());
        t.check_true_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"({x:42})".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
        );
        t.check_false_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"(o)".p())),
            DirectHandle::from_handle_js_object(t.new_object(c"({toString:getX})".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_DELETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_property_keyed_delete_test_test_info() {
    *RUN_JS_OPS_TEST_PROPERTY_KEYED_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"PropertyKeyedDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 354)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 354), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 354), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestPropertyKeyedDeleteTest>(TestFactoryImpl::<RunJSOpsTestPropertyKeyedDeleteTest>::new_run_js_ops_test_property_keyed_delete_test())).0).release().cast())
    };
}

impl RunJSOpsTestPropertyKeyedDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_PROPERTY_KEYED_DELETE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestPropertyKeyedDeleteTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub delete: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest),
    pub setup: unsafe fn(*mut RunJSOpsTestPropertyKeyedDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_PROPERTY_KEYED_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestPropertyKeyedDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestPropertyKeyedDeleteTestVtable {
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
pub struct RunJSOpsTestGlobalLoadTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestGlobalLoadTest, base: TestWithContext);

impl RunJSOpsTestGlobalLoadTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function() { return g; })".p(), 0)
        );
        t.check_throws_with_object(DirectHandle::from_handle(t.undefined()), DirectHandle::from_handle(t.undefined()));
        TestWithIsolate::try_run_js(self, c"var g = 23;".p());
        t.check_call(DirectHandle::from_handle(t.new_number(23.0)));
    }
}

pub static RUN_JS_OPS_TEST_GLOBAL_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_global_load_test_test_info() {
    *RUN_JS_OPS_TEST_GLOBAL_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GlobalLoad".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    364,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                364,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                364,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestGlobalLoadTest>(
                    TestFactoryImpl::<RunJSOpsTestGlobalLoadTest>::new_run_js_ops_test_global_load_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestGlobalLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_GLOBAL_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestGlobalLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestGlobalLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestGlobalLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_GLOBAL_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestGlobalLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestGlobalLoadTestVtable {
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
pub struct RunJSOpsTestGlobalStoreStrictTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestGlobalStoreStrictTest, base: TestWithContext);

impl RunJSOpsTestGlobalStoreStrictTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { 'use strict'; g = a + b; return g; })".p(),
                0
            )
        );
        t.check_throws_with_object(
            DirectHandle::from_handle(t.new_number(22.0)),
            DirectHandle::from_handle(t.new_number(11.0)),
        );
        TestWithIsolate::try_run_js(self, c"var g = 'a global variable';".p());
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(33.0)),
            DirectHandle::from_handle(t.new_number(22.0)),
            DirectHandle::from_handle(t.new_number(11.0)),
        );
    }
}

pub static RUN_JS_OPS_TEST_GLOBAL_STORE_STRICT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_global_store_strict_test_test_info() {
    *RUN_JS_OPS_TEST_GLOBAL_STORE_STRICT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GlobalStoreStrict".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    372,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                372,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                372,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestGlobalStoreStrictTest>(
                    TestFactoryImpl::<RunJSOpsTestGlobalStoreStrictTest>::new_run_js_ops_test_global_store_strict_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestGlobalStoreStrictTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_GLOBAL_STORE_STRICT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestGlobalStoreStrictTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub delete: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest),
    pub setup: unsafe fn(*mut RunJSOpsTestGlobalStoreStrictTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_GLOBAL_STORE_STRICT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestGlobalStoreStrictTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestGlobalStoreStrictTestVtable {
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
pub struct RunJSOpsTestContextLoadTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestContextLoadTest, base: TestWithContext);

impl RunJSOpsTestContextLoadTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { (function(){a}); return a + b; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(65.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(42.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"ab".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_CONTEXT_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_context_load_test_test_info() {
    *RUN_JS_OPS_TEST_CONTEXT_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ContextLoad".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    381,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                381,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                381,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestContextLoadTest>(
                    TestFactoryImpl::<RunJSOpsTestContextLoadTest>::new_run_js_ops_test_context_load_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestContextLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_CONTEXT_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestContextLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestContextLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestContextLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_CONTEXT_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestContextLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestContextLoadTestVtable {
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
pub struct RunJSOpsTestContextStoreTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestContextStoreTest, base: TestWithContext);

impl RunJSOpsTestContextStoreTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { (function(){x}); var x = a; return x; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_CONTEXT_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_context_store_test_test_info() {
    *RUN_JS_OPS_TEST_CONTEXT_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ContextStore".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    389,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                389,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                389,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestContextStoreTest>(
                    TestFactoryImpl::<RunJSOpsTestContextStoreTest>::new_run_js_ops_test_context_store_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestContextStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_CONTEXT_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestContextStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestContextStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestContextStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_CONTEXT_STORE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestContextStoreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestContextStoreTestVtable {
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
pub struct RunJSOpsTestLookupLoadTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestLookupLoadTest, base: TestWithContext);

impl RunJSOpsTestLookupLoadTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { with(a) { return x + b; } })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(24.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(32.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23, b:9})".p())),
            DirectHandle::from_handle(t.new_number(2.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(45.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({__proto__:{x:42}})".p())),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(69.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({get x() { return 65; }})".p())),
            DirectHandle::from_handle(t.new_number(4.0)),
        );
    }
}

pub static RUN_JS_OPS_TEST_LOOKUP_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_lookup_load_test_test_info() {
    *RUN_JS_OPS_TEST_LOOKUP_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LookupLoad".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    397,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                397,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                397,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestLookupLoadTest>(
                    TestFactoryImpl::<RunJSOpsTestLookupLoadTest>::new_run_js_ops_test_lookup_load_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestLookupLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_LOOKUP_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestLookupLoadTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub delete: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestLookupLoadTest),
    pub setup: unsafe fn(*mut RunJSOpsTestLookupLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_LOOKUP_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestLookupLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestLookupLoadTestVtable {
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
pub struct RunJSOpsTestLookupStoreTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestLookupStoreTest, base: TestWithContext);

impl RunJSOpsTestLookupStoreTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { var x; with(a) { x = b; } return x; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({y:23})".p())),
            DirectHandle::from_handle(t.new_number(2.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({b:23})".p())),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle_js_object(t.new_object(c"({__proto__:{x:42}})".p())),
            DirectHandle::from_handle(t.new_number(4.0)),
        );
    }
}

pub static RUN_JS_OPS_TEST_LOOKUP_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_lookup_store_test_test_info() {
    *RUN_JS_OPS_TEST_LOOKUP_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LookupStore".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    409,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                409,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                409,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestLookupStoreTest>(
                    TestFactoryImpl::<RunJSOpsTestLookupStoreTest>::new_run_js_ops_test_lookup_store_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestLookupStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_LOOKUP_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestLookupStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestLookupStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestLookupStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_LOOKUP_STORE_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestLookupStoreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestLookupStoreTestVtable {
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
pub struct RunJSOpsTestBlockLoadStoreTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBlockLoadStoreTest, base: TestWithContext);

impl RunJSOpsTestBlockLoadStoreTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { 'use strict'; { let x = a+a; return x; }})".p(),
                0
            )
        );
        t.check_call_with_object(
            DirectHandle::from_handle(t.new_number(46.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
        );
        t.check_call_with_object(
            DirectHandle::from_handle_string(t.new_string(c"aa".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_block_load_store_test_test_info() {
    *RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BlockLoadStore".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    420,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                420,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                420,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBlockLoadStoreTest>(
                    TestFactoryImpl::<RunJSOpsTestBlockLoadStoreTest>::new_run_js_ops_test_block_load_store_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestBlockLoadStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBlockLoadStoreTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBlockLoadStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_TEST_VTABLE: rt::Const<
    (rt::VTable<RunJSOpsTestBlockLoadStoreTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBlockLoadStoreTestVtable {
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
pub struct RunJSOpsTestBlockLoadStoreNestedTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestBlockLoadStoreNestedTest, base: TestWithContext);

impl RunJSOpsTestBlockLoadStoreNestedTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {'use strict';{ let x = a, y = a;  { let y = b;    return x + y;  }}})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(65.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(42.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"ab".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_NESTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_block_load_store_nested_test_test_info() {
    *RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_NESTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"BlockLoadStoreNested".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 428)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 428), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 428), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestBlockLoadStoreNestedTest>(TestFactoryImpl::<RunJSOpsTestBlockLoadStoreNestedTest>::new_run_js_ops_test_block_load_store_nested_test())).0).release().cast())
    };
}

impl RunJSOpsTestBlockLoadStoreNestedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_NESTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestBlockLoadStoreNestedTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub delete: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest),
    pub setup: unsafe fn(*mut RunJSOpsTestBlockLoadStoreNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_BLOCK_LOAD_STORE_NESTED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestBlockLoadStoreNestedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestBlockLoadStoreNestedTestVtable {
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
pub struct RunJSOpsTestObjectLiteralComputedTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestObjectLiteralComputedTest, base: TestWithContext);

impl RunJSOpsTestObjectLiteralComputedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { o = { x:a+b }; return o.x; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(65.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(42.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"ab".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_COMPUTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_object_literal_computed_test_test_info() {
    *RUN_JS_OPS_TEST_OBJECT_LITERAL_COMPUTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectLiteralComputed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 443)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 443), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 443), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestObjectLiteralComputedTest>(TestFactoryImpl::<RunJSOpsTestObjectLiteralComputedTest>::new_run_js_ops_test_object_literal_computed_test())).0).release().cast())
    };
}

impl RunJSOpsTestObjectLiteralComputedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_OBJECT_LITERAL_COMPUTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralComputedTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub delete: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest),
    pub setup: unsafe fn(*mut RunJSOpsTestObjectLiteralComputedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_COMPUTED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestObjectLiteralComputedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestObjectLiteralComputedTestVtable {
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
pub struct RunJSOpsTestObjectLiteralNonStringTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestObjectLiteralNonStringTest, base: TestWithContext);

impl RunJSOpsTestObjectLiteralNonStringTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { o = { 7:a+b }; return o[7]; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(65.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(42.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"ab".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_NON_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_object_literal_non_string_test_test_info() {
    *RUN_JS_OPS_TEST_OBJECT_LITERAL_NON_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectLiteralNonString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 451)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 451), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 451), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestObjectLiteralNonStringTest>(TestFactoryImpl::<RunJSOpsTestObjectLiteralNonStringTest>::new_run_js_ops_test_object_literal_non_string_test())).0).release().cast())
    };
}

impl RunJSOpsTestObjectLiteralNonStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_OBJECT_LITERAL_NON_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralNonStringTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub delete: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest),
    pub setup: unsafe fn(*mut RunJSOpsTestObjectLiteralNonStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_NON_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestObjectLiteralNonStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestObjectLiteralNonStringTestVtable {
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
pub struct RunJSOpsTestObjectLiteralPrototypeTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestObjectLiteralPrototypeTest, base: TestWithContext);

impl RunJSOpsTestObjectLiteralPrototypeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { o = { __proto__:a }; return o.x; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle_js_object(t.new_object(c"({x:23})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.undefined()),
            DirectHandle::from_handle_js_object(t.new_object(c"({y:42})".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_PROTOTYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_object_literal_prototype_test_test_info() {
    *RUN_JS_OPS_TEST_OBJECT_LITERAL_PROTOTYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectLiteralPrototype".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 459)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 459), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 459), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestObjectLiteralPrototypeTest>(TestFactoryImpl::<RunJSOpsTestObjectLiteralPrototypeTest>::new_run_js_ops_test_object_literal_prototype_test())).0).release().cast())
    };
}

impl RunJSOpsTestObjectLiteralPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_OBJECT_LITERAL_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralPrototypeTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub delete: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest),
    pub setup: unsafe fn(*mut RunJSOpsTestObjectLiteralPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_PROTOTYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestObjectLiteralPrototypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestObjectLiteralPrototypeTestVtable {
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
pub struct RunJSOpsTestObjectLiteralGetterTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestObjectLiteralGetterTest, base: TestWithContext);

impl RunJSOpsTestObjectLiteralGetterTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { o = { get x() {return a} }; return o.x; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle_string(t.new_string(c"x".p())),
            DirectHandle::from_handle(t.undefined()),
        );
    }
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_GETTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_object_literal_getter_test_test_info() {
    *RUN_JS_OPS_TEST_OBJECT_LITERAL_GETTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectLiteralGetter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 467)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 467), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsops-unittest.cc".p(), 467), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestObjectLiteralGetterTest>(TestFactoryImpl::<RunJSOpsTestObjectLiteralGetterTest>::new_run_js_ops_test_object_literal_getter_test())).0).release().cast())
    };
}

impl RunJSOpsTestObjectLiteralGetterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OPS_TEST_OBJECT_LITERAL_GETTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestObjectLiteralGetterTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub delete: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest),
    pub setup: unsafe fn(*mut RunJSOpsTestObjectLiteralGetterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_OBJECT_LITERAL_GETTER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSOpsTestObjectLiteralGetterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSOpsTestObjectLiteralGetterTestVtable {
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
pub struct RunJSOpsTestArrayLiteralTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestArrayLiteralTest, base: TestWithContext);

impl RunJSOpsTestArrayLiteralTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { o = [1, a + b, 3]; return o[1]; })".p(),
                0
            )
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(65.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(42.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"ab".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_ARRAY_LITERAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_array_literal_test_test_info() {
    *RUN_JS_OPS_TEST_ARRAY_LITERAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ArrayLiteral".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    475,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                475,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                475,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestArrayLiteralTest>(
                    TestFactoryImpl::<RunJSOpsTestArrayLiteralTest>::new_run_js_ops_test_array_literal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestArrayLiteralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_ARRAY_LITERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestArrayLiteralTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub delete: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestArrayLiteralTest),
    pub setup: unsafe fn(*mut RunJSOpsTestArrayLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_ARRAY_LITERAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestArrayLiteralTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestArrayLiteralTestVtable {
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
pub struct RunJSOpsTestRegExpLiteralTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestRegExpLiteralTest, base: TestWithContext);

impl RunJSOpsTestRegExpLiteralTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { o = /b/; return o.test(a); })".p(),
                0
            )
        );
        t.check_true(DirectHandle::from_handle_string(t.new_string(c"abc".p())));
        t.check_false(DirectHandle::from_handle_string(t.new_string(c"xyz".p())));
    }
}

pub static RUN_JS_OPS_TEST_REGEXP_LITERAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_regexp_literal_test_test_info() {
    *RUN_JS_OPS_TEST_REGEXP_LITERAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RegExpLiteral".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    483,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                483,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                483,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestRegExpLiteralTest>(
                    TestFactoryImpl::<RunJSOpsTestRegExpLiteralTest>::new_run_js_ops_test_regexp_literal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestRegExpLiteralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_REGEXP_LITERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestRegExpLiteralTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub delete: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest),
    pub setup: unsafe fn(*mut RunJSOpsTestRegExpLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_REGEXP_LITERAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestRegExpLiteralTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestRegExpLiteralTestVtable {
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
pub struct RunJSOpsTestClassLiteralTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSOpsTestClassLiteralTest, base: TestWithContext);

impl RunJSOpsTestClassLiteralTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  class C {    x() { return a; }    static y() { return b; }    get z() { return 0; }    constructor() {}  }  return new C().x() + C.y();})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(65.0)),
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.new_number(42.0)),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"ab".p())),
            DirectHandle::from_handle_string(t.new_string(c"a".p())),
            DirectHandle::from_handle_string(t.new_string(c"b".p())),
        );
    }
}

pub static RUN_JS_OPS_TEST_CLASS_LITERAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_ops_test_class_literal_test_test_info() {
    *RUN_JS_OPS_TEST_CLASS_LITERAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSOpsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClassLiteral".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    490,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                490,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsops-unittest.cc".p(),
                490,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSOpsTestClassLiteralTest>(
                    TestFactoryImpl::<RunJSOpsTestClassLiteralTest>::new_run_js_ops_test_class_literal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSOpsTestClassLiteralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OPS_TEST_CLASS_LITERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSOpsTestClassLiteralTestVtable {
    pub destroy: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub delete: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub set_up: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub tear_down: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub test_body: unsafe fn(*mut RunJSOpsTestClassLiteralTest),
    pub setup: unsafe fn(*mut RunJSOpsTestClassLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OPS_TEST_CLASS_LITERAL_TEST_VTABLE: rt::Const<(rt::VTable<RunJSOpsTestClassLiteralTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSOpsTestClassLiteralTestVtable {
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
