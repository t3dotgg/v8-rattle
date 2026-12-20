// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/regressions.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrWasmCapiTestRegressionsTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmFunctionBuilder, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_UNREACHABLE};
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestRegressionsTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestRegressionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let sig = FunctionSig::new(0, 0, std::ptr::null::<ValueType>());
        let start_func =
            WasmModuleBuilder::add_function(WasmCapiTest::builder(this as *mut WasmCapiTest), &raw const sig);
        WasmFunctionBuilder::emit_code(start_func, initializer_list::of(&[EXPR_UNREACHABLE as u8, EXPR_END as u8]));
        WasmModuleBuilder::mark_start_function(WasmCapiTest::builder(this as *mut WasmCapiTest), start_func);
        WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            string_view::of(c"dummy"),
            &raw const sig,
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        // Ensure we can validate.
        let valid = WasmCapiTest::validate(this as *mut WasmCapiTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"valid".as_ptr(),
                c"true".as_ptr(),
                &raw const valid,
                &true,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/regressions.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Ensure we can compile after validating.
        WasmCapiTest::compile(this as *mut WasmCapiTest);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Regressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/wasm-api-tests/regressions.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                11,
            ))
            .0,
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/regressions.cc".as_ptr(),
                11,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/regressions.cc".as_ptr(),
                11,
            ),
            UniquePtrWasmCapiTestRegressionsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<WasmCapiTestRegressionsTest>,
                    UniquePtrWasmCapiTestRegressionsTest,
                >(
                    TestFactoryImpl::<WasmCapiTestRegressionsTest>::new_wasm_capi_test_regressions_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestRegressionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = rt::table!(WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestRegressionsTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestRegressionsTest),
    pub delete: unsafe fn(*mut WasmCapiTestRegressionsTest),
    pub set_up: unsafe fn(*mut WasmCapiTestRegressionsTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestRegressionsTest),
    pub test_body: unsafe fn(*mut WasmCapiTestRegressionsTest),
    pub setup: unsafe fn(*mut WasmCapiTestRegressionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestRegressionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTestRegressionsTestVtable {
            destroy: WasmCapiTestRegressionsTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestRegressionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestRegressionsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
