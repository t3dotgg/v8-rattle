// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/regressions.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrWasmCapiTestRegressionsTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_UNREACHABLE};
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestRegressionsTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestRegressionsTest, base: WasmCapiTest);

impl WasmCapiTestRegressionsTest {
    pub unsafe fn test_body(&self) {
        let mut sig = FunctionSig::new(0, 0, Ptr::null());
        let start_func = self.builder().add_function(sig.p());
        start_func.emit_code(initializer_list::of(&[EXPR_UNREACHABLE as u8, EXPR_END as u8]));
        self.builder().mark_start_function(start_func);
        self.builder().add_import_function_sig(
            string_view::of(c"dummy"),
            sig.p(),
            string_view::new(),
            false,
            ImportEncoding::Regular,
        );
        // Ensure we can validate.
        let valid = self.validate();
        expect_eq!(
            valid.p(),
            Ptr::to(&mut true),
            bool,
            bool,
            c"valid",
            c"true",
            c"../../test/wasm-api-tests/regressions.cc",
            20
        );
        // Ensure we can compile after validating.
        self.compile();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regressions".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/regressions.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    11,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/regressions.cc".p(),
                11,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/regressions.cc".p(),
                11,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestRegressionsTest>(
                    TestFactoryImpl::<WasmCapiTestRegressionsTest>::new_wasm_capi_test_regressions_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestRegressionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_REGRESSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmCapiTestRegressionsTestVtable {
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
