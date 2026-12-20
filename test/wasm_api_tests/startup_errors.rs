// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/startup-errors.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, __Cr_unique_ptr_4681_addf9cb1d1a74681, make_unique_T_712};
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
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{CmpHelperSTREQ, MakeAndRegisterTestInfo};
use crate::third_party::wasm_api::wasm::{
    Extern, Frame, Func, FuncType, Instance, Trap, Val, destroyer, vec, vec_unique_ptr_ValType_destroyer,
};

pub unsafe fn DummyCallback(args: *const vec<Val>, results: *mut vec<Val>) -> __Cr_unique_ptr_3dab3<Trap, destroyer> {
    __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_StartupErrors_Test {
    pub base: WasmCapiTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTest_StartupErrors_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCapiTest_StartupErrors_Test),
    pub delete: unsafe fn(*mut WasmCapiTest_StartupErrors_Test),
    pub SetUp: unsafe fn(*mut WasmCapiTest_StartupErrors_Test),
    pub TearDown: unsafe fn(*mut WasmCapiTest_StartupErrors_Test),
    pub TestBody: unsafe fn(*mut WasmCapiTest_StartupErrors_Test),
    pub Setup: unsafe fn(*mut WasmCapiTest_StartupErrors_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCapiTest_StartupErrors_Test_VTABLE: rt::Const<(rt::VTable<WasmCapiTest_StartupErrors_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTest_StartupErrors_Test_vtable {
            destroy: WasmCapiTest_StartupErrors_Test::dtor,
            delete: |p0| unsafe {
                WasmCapiTest_StartupErrors_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmCapiTest_StartupErrors_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCapiTest_StartupErrors_Test {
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
        WasmCapiTest::Compile(this as *mut WasmCapiTest);
        let mut trap = __Cr_unique_ptr_3dab3::<Trap, destroyer>::new_157();
        let _trap = rt::guard(&raw mut trap);
        // Try to make an Instance with non-matching imports.
        let mut bad_func = Func::make(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest),
            Some(DummyCallback),
        );
        let _bad_func = rt::guard(&raw mut bad_func);
        let mut bad_imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(&raw mut bad_imports, bad_func.get());
        let _bad_imports = rt::guard(&raw mut bad_imports);
        let mut instance = Instance::make(
            WasmCapiTest::store(this as *mut WasmCapiTest),
            WasmCapiTest::module(this as *mut WasmCapiTest),
            &raw const bad_imports,
            &raw mut trap,
        );
        let _instance = rt::guard(&raw mut instance);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Instance>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"instance".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const instance,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, vec<i8>);
                CmpHelperSTREQ(&raw mut gtest_ar, c"\"Uncaught LinkError: instantiation: Import #0 \\\"\\\" \\\"dummy\\\": \" \"imported function does not match the expected type\"".as_ptr(), c"trap->message().get()".as_ptr(), c"Uncaught LinkError: instantiation: Import #0 \"\" \"dummy\": imported function does not match the expected type".as_ptr(), vec::<i8>::get({
                    Trap::message(t_7.p(), trap.op_arrow());
                    t_7.live()
                }));
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Frame>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap->origin()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Trap::origin(trap.op_arrow())).0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        // Don't crash if there is no {trap}.
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::op_assign_unique_ptr_Instance_destroyer_ref(
            &raw mut instance,
            &mut rt::scoped(Instance::make(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                WasmCapiTest::module(this as *mut WasmCapiTest),
                &raw const bad_imports,
                std::ptr::null_mut::<__Cr_unique_ptr_3dab3<Trap, destroyer>>(),
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Instance>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"instance".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const instance,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        // Try to make an instance with a {start} function that traps.
        let mut good_sig: __Cr_unique_ptr_3dab3<FuncType, destroyer> = {
            rt::temp!(t_17, vec_unique_ptr_ValType_destroyer);
            rt::temp!(t_18, vec_unique_ptr_ValType_destroyer);
            vec_unique_ptr_ValType_destroyer::wasm_make_096d5(t_17.p());
            FuncType::make(t_17.live(), {
                vec_unique_ptr_ValType_destroyer::wasm_make_096d5(t_18.p());
                t_18.live()
            })
        };
        let _good_sig = rt::guard(&raw mut good_sig);
        let mut good_func =
            Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), good_sig.get(), Some(DummyCallback));
        let _good_func = rt::guard(&raw mut good_func);
        let mut good_imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_Func_ptr(&raw mut good_imports, good_func.get());
        let _good_imports = rt::guard(&raw mut good_imports);
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::op_assign_unique_ptr_Instance_destroyer_ref(
            &raw mut instance,
            &mut rt::scoped(Instance::make(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                WasmCapiTest::module(this as *mut WasmCapiTest),
                &raw const good_imports,
                &raw mut trap,
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Instance>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"instance".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const instance,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_25, vec<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"Uncaught RuntimeError: unreachable\"".as_ptr(),
                    c"trap->message().get()".as_ptr(),
                    c"Uncaught RuntimeError: unreachable".as_ptr(),
                    vec::<i8>::get({
                        Trap::message(t_25.p(), trap.op_arrow());
                        t_25.live()
                    }),
                );
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239::<Frame>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap->origin()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Trap::origin(trap.op_arrow())).0,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Don't crash if there is no {trap}.
        __Cr_unique_ptr_3dab3::<Instance, destroyer>::op_assign_unique_ptr_Instance_destroyer_ref(
            &raw mut instance,
            &mut rt::scoped(Instance::make(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                WasmCapiTest::module(this as *mut WasmCapiTest),
                &raw const good_imports,
                std::ptr::null_mut::<__Cr_unique_ptr_3dab3<Trap, destroyer>>(),
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb::<Instance>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"instance".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const instance,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCapiTest::ctor(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WasmCapiTest_StartupErrors_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCapiTest_StartupErrors_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCapiTest_StartupErrors_Test_test_info_() {
    *WasmCapiTest_StartupErrors_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4681_addf9cb1d1a74681);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StartupErrors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_WasmCapiTest(),
            SuiteApiResolver::<WasmCapiTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<WasmCapiTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                19,
            ),
            __Cr_unique_ptr_4681_addf9cb1d1a74681::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCapiTest_StartupErrors_Test>>(TestFactoryImpl::<
                    WasmCapiTest_StartupErrors_Test,
                >::internal_new_55fb3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTest_StartupErrors_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCapiTest::dtor(this as *mut WasmCapiTest); }
}
