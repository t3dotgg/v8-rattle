// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/wasm-api-tests/startup-errors.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrWasmCapiTestStartupErrorsTest, allocator, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::wasm_module_builder::ImportEncoding;
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_UNREACHABLE};
use crate::test_::wasm_api_tests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_capi_test;
use crate::test_::wasm_api_tests::wasm_api_test::WasmCapiTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_6, expect_ne_6,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{cmp_helper_streq, make_and_register_test_info};
use crate::third_party::wasm_api::wasm::{
    Extern, Frame, Func, FuncType, Instance, Name, Trap, Val, ValType, destroyer, vec,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn dummy_callback(args: Ptr<vec<Val>>, results: Ptr<vec<Val>>) -> unique_ptr<Trap, destroyer> {
    unique_ptr::from_ptrrtcvoid(Ptr::null())
}

pub unsafe fn dummy_callback_plain(p0: *const vec<Val>, p1: *mut vec<Val>) -> unique_ptr<Trap, destroyer> {
    dummy_callback(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiTestStartupErrorsTest {
    pub base: WasmCapiTest,
}

rt::derives!(WasmCapiTestStartupErrorsTest, base: WasmCapiTest);

impl WasmCapiTestStartupErrorsTest {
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
        self.compile();
        rt::scoped!(unique_ptr<Trap, destroyer>, trap = unique_ptr::<Trap, destroyer>::new());
        // Try to make an Instance with non-matching imports.
        rt::scoped!(unique_ptr<Func, destroyer>, bad_func = Func::make(self.store(), self.cpp_i_i_sig(), Some(dummy_callback_plain)));
        rt::object!(mut bad_imports = vec::<Ptr<Extern>>::make_with_args_func(bad_func.get()));
        rt::scoped!(unique_ptr<Instance, destroyer>, instance = Instance::make(self.store(), self.module(), bad_imports.p(), trap.p()));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), instance.p(), unique_ptr<Instance, destroyer>, c"nullptr", c"instance", c"../../test/wasm-api-tests/startup-errors.cc", 33);
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            trap.p(),
            Trap,
            c"trap",
            c"../../test/wasm-api-tests/startup-errors.cc",
            34
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Name);
                trap.message(t.p());
                cmp_helper_streq(gtest_ar.p(), c"\"Uncaught LinkError: instantiation: Import #0 \\\"\\\" \\\"dummy\\\": \" \"imported function does not match the expected type\"".p(), c"trap->message().get()".p(), c"Uncaught LinkError: instantiation: Import #0 \"\" \"dummy\": imported function does not match the expected type".p(), t.live().get_mut());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".p(),
                        38,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_6!(Ptr::to(&mut Ptr::null()), Ptr::to(&mut rt::scoped(trap.origin()).0), unique_ptr<Frame, destroyer>, c"nullptr", c"trap->origin()", c"../../test/wasm-api-tests/startup-errors.cc", 39);
        // Don't crash if there is no {trap}.
        instance.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Instance::make(self.store(), self.module(), bad_imports.p(), Ptr::null())).0,
        ));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), instance.p(), unique_ptr<Instance, destroyer>, c"nullptr", c"instance", c"../../test/wasm-api-tests/startup-errors.cc", 42);
        // Try to make an instance with a {start} function that traps.
        rt::scoped!(unique_ptr<FuncType, destroyer>, good_sig = {
            rt::object!(t = vec::<unique_ptr<ValType, destroyer>>::make());
            rt::object!(t_2 = vec::<unique_ptr<ValType, destroyer>>::make());
            FuncType::make(t, t_2)
        });
        rt::scoped!(unique_ptr<Func, destroyer>, good_func = Func::make(self.store(), good_sig.get(), Some(dummy_callback_plain)));
        rt::object!(mut good_imports = vec::<Ptr<Extern>>::make_with_args_func(good_func.get()));
        instance.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Instance::make(self.store(), self.module(), good_imports.p(), trap.p())).0,
        ));
        expect_eq_6!(Ptr::to(&mut Ptr::null()), instance.p(), unique_ptr<Instance, destroyer>, c"nullptr", c"instance", c"../../test/wasm-api-tests/startup-errors.cc", 50);
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            trap.p(),
            Trap,
            c"trap",
            c"../../test/wasm-api-tests/startup-errors.cc",
            51
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Name);
                trap.message(t.p());
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"Uncaught RuntimeError: unreachable\"".p(),
                    c"trap->message().get()".p(),
                    c"Uncaught RuntimeError: unreachable".p(),
                    t.live().get_mut(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/wasm-api-tests/startup-errors.cc".p(),
                        52,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne_6!(
            Ptr::to(&mut Ptr::null()),
            Ptr::to(&mut rt::scoped(trap.origin()).0),
            Frame,
            c"trap->origin()",
            c"../../test/wasm-api-tests/startup-errors.cc",
            53
        );
        // Don't crash if there is no {trap}.
        instance.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Instance::make(self.store(), self.module(), good_imports.p(), Ptr::null())).0,
        ));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<rt::c_void>, unique_ptr<Instance, destroyer>, ()>(c"nullptr".p(), c"instance".p(), Ptr::to(&mut Ptr::null()), instance.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/wasm-api-tests/startup-errors.cc".p(),
                    56,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmCapiTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StartupErrors".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/wasm-api-tests/startup-errors.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    19,
                ))
                .0,
            ),
            get_type_id_wasm_capi_test(),
            SuiteApiResolver::<WasmCapiTest>::get_set_up_case_or_suite(
                c"../../test/wasm-api-tests/startup-errors.cc".p(),
                19,
            ),
            SuiteApiResolver::<WasmCapiTest>::get_tear_down_case_or_suite(
                c"../../test/wasm-api-tests/startup-errors.cc".p(),
                19,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmCapiTestStartupErrorsTest>(
                    TestFactoryImpl::<WasmCapiTestStartupErrorsTest>::new_wasm_capi_test_startup_errors_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl WasmCapiTestStartupErrorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCapiTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CAPI_TEST_STARTUP_ERRORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCapiTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmCapiTestStartupErrorsTestVtable {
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
