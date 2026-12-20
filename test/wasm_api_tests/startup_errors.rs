// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/startup-errors.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrWasmCapiTestStartupErrorsTest, allocator, make_unique, unique_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmFunctionBuilder, WasmModuleBuilder};
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_UNREACHABLE};
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_unique_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_wasm_capi_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{cmp_helper_streq, make_and_register_test_info};
use crate::third_party::wasm_api::wasm::{Extern, Frame, Func, FuncType, Instance, Trap, Val, VecValType, destroyer, vec};

pub unsafe fn dummy_callback(args: *const vec<Val>, results: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestStartupErrorsTest {
    pub base: WasmCapiTest,
}

impl WasmCapiTestStartupErrorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let sig = Signature::<ValueType>::new(0, 0, std::ptr::null::<ValueType>());
        let start_func =
            WasmModuleBuilder::add_function(WasmCapiTest::builder(this as *mut WasmCapiTest), &raw const sig);
        WasmFunctionBuilder::emit_code(
            start_func,
            initializer_list::<u8> {
                __begin: &[EXPR_UNREACHABLE as u8, EXPR_END as u8] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        WasmModuleBuilder::mark_start_function(WasmCapiTest::builder(this as *mut WasmCapiTest), start_func);
        WasmModuleBuilder::add_import_function_sig(
            WasmCapiTest::builder(this as *mut WasmCapiTest),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"dummy".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            &raw const sig,
            basic_string_view::<i8, CharTraitsI8>::new(),
            false,
            ImportEncoding::Regular,
        );
        WasmCapiTest::compile(this as *mut WasmCapiTest);
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = unique_ptr::<Trap, destroyer>::new());
        // Try to make an Instance with non-matching imports.
        rt::scoped!(unique_ptr<Func, destroyer>, bad_func = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), WasmCapiTest::cpp_i_i_sig(this as *mut WasmCapiTest), Some(dummy_callback)));
        let mut bad_imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut bad_imports, bad_func.get());
        let _bad_imports = rt::guard(&raw mut bad_imports);
        rt::scoped!(unique_ptr<Instance, destroyer>, instance = Instance::make(WasmCapiTest::store(this as *mut WasmCapiTest), WasmCapiTest::module(this as *mut WasmCapiTest), &raw const bad_imports, &raw mut trap));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Instance, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"instance".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const instance,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_unique_ptr::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, vec<i8>);
                cmp_helper_streq(&raw mut gtest_ar, c"\"Uncaught LinkError: instantiation: Import #0 \\\"\\\" \\\"dummy\\\": \" \"imported function does not match the expected type\"".as_ptr(), c"trap->message().get()".as_ptr(), c"Uncaught LinkError: instantiation: Import #0 \"\" \"dummy\": imported function does not match the expected type".as_ptr(), vec::<i8>::get_mut({
                    Trap::message(t.p(), trap.arrow());
                    t.live()
                }));
            }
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Frame, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap->origin()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Trap::origin(trap.arrow())).0,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Don't crash if there is no {trap}.
        unique_ptr::<Instance, destroyer>::assign_move::<(), ()>(
            &raw mut instance,
            &mut rt::scoped(Instance::make(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                WasmCapiTest::module(this as *mut WasmCapiTest),
                &raw const bad_imports,
                std::ptr::null_mut::<unique_ptr<Trap, destroyer>>(),
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Instance, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"instance".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const instance,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Try to make an instance with a {start} function that traps.
        rt::scoped!(unique_ptr<FuncType, destroyer>, good_sig = {
            rt::temp!(t, VecValType);
            rt::temp!(t_2, VecValType);
            VecValType::make(t.p());
            FuncType::make(t.live(), {
                VecValType::make(t_2.p());
                t_2.live()
            })
        });
        rt::scoped!(unique_ptr<Func, destroyer>, good_func = Func::make(WasmCapiTest::store(this as *mut WasmCapiTest), good_sig.get(), Some(dummy_callback)));
        let mut good_imports = rt::room!(vec<*mut Extern>);
        vec::<*mut Extern>::make_with_args_extern(&raw mut good_imports, good_func.get());
        let _good_imports = rt::guard(&raw mut good_imports);
        unique_ptr::<Instance, destroyer>::assign_move::<(), ()>(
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
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Instance, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"instance".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const instance,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_unique_ptr::<Trap>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const trap,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, vec<i8>);
                cmp_helper_streq(
                    &raw mut gtest_ar,
                    c"\"Uncaught RuntimeError: unreachable\"".as_ptr(),
                    c"trap->message().get()".as_ptr(),
                    c"Uncaught RuntimeError: unreachable".as_ptr(),
                    vec::<i8>::get_mut({
                        Trap::message(t.p(), trap.arrow());
                        t.live()
                    }),
                );
            }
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_unique_ptr::<Frame>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"trap->origin()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &rt::scoped(Trap::origin(trap.arrow())).0,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Don't crash if there is no {trap}.
        unique_ptr::<Instance, destroyer>::assign_move::<(), ()>(
            &raw mut instance,
            &mut rt::scoped(Instance::make(
                WasmCapiTest::store(this as *mut WasmCapiTest),
                WasmCapiTest::module(this as *mut WasmCapiTest),
                &raw const good_imports,
                std::ptr::null_mut::<unique_ptr<Trap, destroyer>>(),
            ))
            .0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut rt::c_void, unique_ptr<Instance, destroyer>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"instance".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const instance,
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
                        c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCapiTestStartupErrorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCapiTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StartupErrors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/startup-errors.cc".as_ptr(),
                19,
            ),
            UniquePtrWasmCapiTestStartupErrorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCapiTestStartupErrorsTest>>(
                    TestFactoryImplVtable::<WasmCapiTestStartupErrorsTest>::new_wasm_capi_test_startup_errors_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCapiTestStartupErrorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCapiTest::construct(this as *mut WasmCapiTest);
        (*this).base.base.vptr = &raw const WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCapiTest::destroy(this as *mut WasmCapiTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestStartupErrorsTestVtable {
    pub destroy: unsafe fn(*mut WasmCapiTestStartupErrorsTest),
    pub delete: unsafe fn(*mut WasmCapiTestStartupErrorsTest),
    pub set_up: unsafe fn(*mut WasmCapiTestStartupErrorsTest),
    pub tear_down: unsafe fn(*mut WasmCapiTestStartupErrorsTest),
    pub test_body: unsafe fn(*mut WasmCapiTestStartupErrorsTest),
    pub setup: unsafe fn(*mut WasmCapiTestStartupErrorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE: rt::Const<(rt::VTable<WasmCapiTestStartupErrorsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCapiTestStartupErrorsTestVtable {
            destroy: WasmCapiTestStartupErrorsTest::destroy,
            delete: |p0| unsafe {
                WasmCapiTestStartupErrorsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmCapiTestStartupErrorsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
