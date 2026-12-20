// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/regressions.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_cd44};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, wasm_module_builder_import_encoding};
use crate::src::wasm::wasm_opcodes::{kExprEnd, kExprUnreachable};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCapiTest;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Regressions_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_Regressions_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_Regressions_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_Regressions_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_Regressions_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_Regressions_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_Regressions_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_Regressions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_Regressions_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_Regressions_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_Regressions_Test_vtable {
            destroy: WasmCapiTest_Regressions_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_Regressions_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_Regressions_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_Regressions_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let sig = Signature::<ValueType>::new(0, 0, std::ptr::null::<ValueType>());
        let start_func =
            WasmModuleBuilder::AddFunction(WasmCapiTest::builder(this as *mut WasmCapiTest), &raw const sig);
        WasmFunctionBuilder::EmitCode(
            start_func,
            initializer_list::<u8> {
                __begin_: &[kExprUnreachable as u8, kExprEnd as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmModuleBuilder::MarkStartFunction(WasmCapiTest::builder(this as *mut WasmCapiTest), start_func);
        WasmModuleBuilder::AddImport_FunctionSig_ptr(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"dummy".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            &raw const sig,
            basic_string_view::<i8, char_traits_i8>::new(),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
        // Ensure we can validate.
        let valid = WasmCapiTest::Validate(this as *mut WasmCapiTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"valid".as_ptr(),
                c"true".as_ptr(),
                &raw const valid,
                &true,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/regressions.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Ensure we can compile after validating.
        WasmCapiTest::Compile(this as *mut WasmCapiTest);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_Regressions_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_Regressions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_Regressions_Test_test_info_() {
    *WasmCapiTest_Regressions_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd44);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/regressions.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    11,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/regressions.cc".as_ptr(),
                11,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/regressions.cc".as_ptr(),
                11,
            ),
            unique_ptr_cd44::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_Regressions_Test>>(TestFactoryImpl::<
                    WasmCapiTest_Regressions_Test,
                >::internal_new_8120e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_Regressions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
