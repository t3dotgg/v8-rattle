// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/trap-handler-posix-unittest.cc

use crate::imports::{sigemptyset, siglongjmp};
use crate::include::v8_initialization::V8;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_062e};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::setjmp::__jmp_buf_tag;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::trap_handler::handler_outside_posix::RemoveTrapHandler;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SignalHandlerFallbackTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn CrashOnPurpose() { rt::load_volatile(42usize as *mut i32); }

/// When using V8::RegisterDefaultSignalHandler, we save the old one to fall back
/// on if V8 doesn't handle the signal. This allows tools like ASan to register a
/// handler early on during the process startup and still generate stack traces
/// on failures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTest {
    pub base: Test,
    pub old_segv_action_: sigaction,
    /// We get SIGBUS on Mac sometimes.
    pub old_bus_action_: sigaction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTest_vtable {
    pub destroy: unsafe fn(*mut SignalHandlerFallbackTest),
    pub delete: unsafe fn(*mut SignalHandlerFallbackTest),
    pub SetUp: unsafe fn(*mut SignalHandlerFallbackTest),
    pub TearDown: unsafe fn(*mut SignalHandlerFallbackTest),
    pub TestBody: unsafe fn(*mut SignalHandlerFallbackTest),
    pub Setup: unsafe fn(*mut SignalHandlerFallbackTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SignalHandlerFallbackTest_VTABLE: rt::Const<(rt::VTable<SignalHandlerFallbackTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SignalHandlerFallbackTest_vtable {
            destroy: SignalHandlerFallbackTest::dtor,
            delete: |p0| unsafe {
                SignalHandlerFallbackTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: SignalHandlerFallbackTest::SetUp,
            TearDown: SignalHandlerFallbackTest::TearDown,
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SignalHandlerFallbackTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SignalHandlerFallbackTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        rt::local!(action, sigaction);
        *(*action).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::SignalHandler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*action).sa_mask);
        (*action).sa_flags = 4 | 0x08000000;
        rt::sigaction(11i32, action as *const rt::c_void, &raw mut (*this).old_segv_action_ as *mut rt::c_void);
        rt::sigaction(7i32, action as *const rt::c_void, &raw mut (*this).old_bus_action_ as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        // be a good citizen and restore the old signal handler.
        rt::sigaction(
            11i32,
            &raw const (*this).old_segv_action_ as *const rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
        );
        rt::sigaction(
            7i32,
            &raw const (*this).old_bus_action_ as *const rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    #[inline]
    pub unsafe fn SignalHandler(signal: i32, info: *mut siginfo_t, p3: *mut rt::c_void) {
        // Since we use siglongjmp to "return" from the signal handler, we need to
        // restore pkey permissions with full access here. Normally we would only
        // give the signal handler read access.
        let kNeedsFullAccess = true;
        MemoryProtectionKey::SetDefaultPermissionsForAllKeysInSignalHandler(kNeedsFullAccess);
        siglongjmp(SignalHandlerFallbackTest_continuation_.p() as *mut __jmp_buf_tag, 1)
    }
}

pub static SignalHandlerFallbackTest_continuation_: rt::Global<[__jmp_buf_tag; 1]> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTest_DoTest_Test {
    pub base: SignalHandlerFallbackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTest_DoTest_Test_vtable {
    pub destroy: unsafe fn(*mut SignalHandlerFallbackTest_DoTest_Test),
    pub delete: unsafe fn(*mut SignalHandlerFallbackTest_DoTest_Test),
    pub SetUp: unsafe fn(*mut SignalHandlerFallbackTest_DoTest_Test),
    pub TearDown: unsafe fn(*mut SignalHandlerFallbackTest_DoTest_Test),
    pub TestBody: unsafe fn(*mut SignalHandlerFallbackTest_DoTest_Test),
    pub Setup: unsafe fn(*mut SignalHandlerFallbackTest_DoTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SignalHandlerFallbackTest_DoTest_Test_VTABLE: rt::Const<(
    rt::VTable<SignalHandlerFallbackTest_DoTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SignalHandlerFallbackTest_DoTest_Test_vtable {
        destroy: SignalHandlerFallbackTest_DoTest_Test::dtor,
        delete: |p0| unsafe {
            SignalHandlerFallbackTest_DoTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { SignalHandlerFallbackTest::SetUp(p0 as *mut SignalHandlerFallbackTest) },
        TearDown: |p0| unsafe { SignalHandlerFallbackTest::TearDown(p0 as *mut SignalHandlerFallbackTest) },
        TestBody: SignalHandlerFallbackTest_DoTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SignalHandlerFallbackTest_DoTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SignalHandlerFallbackTest::ctor(this as *mut SignalHandlerFallbackTest);
        (*this).base.base.vptr = &raw const SignalHandlerFallbackTest_DoTest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let save_sigs: i32 = 1;
        let mut is_done = false;
        let way = rt::set_jump(SignalHandlerFallbackTest_continuation_.p() as *mut rt::c_void, save_sigs, || unsafe {
            let kUseDefaultTrapHandler = true;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(V8::EnableWebAssemblyTrapHandler(
                        kUseDefaultTrapHandler,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            66,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8::V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            CrashOnPurpose();
            {
                rt::temp!(t_5, Message);
                rt::temp!(t_7, AssertHelper);
                Message::ctor(t_5.p());
                let a_6 = t_5.live() as *const Message;
                AssertHelper::ctor(
                    t_7.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                    68,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_7.live(), a_6);
            }
            is_done = true;
            return;
        });
        if is_done {
            return;
        }
        if way != 0 {
            // Our signal handler ran.
            RemoveTrapHandler();
            {
                rt::temp!(t_8, Message);
                rt::temp!(t_10, AssertHelper);
                Message::ctor(t_8.p());
                let a_9 = t_8.live() as *const Message;
                AssertHelper::ctor(
                    t_10.p(),
                    TestPartResult::kSuccess,
                    c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                    72,
                    c"Succeeded".as_ptr(),
                );
                AssertHelper::op_assign(t_10.live(), a_9);
            }
            return;
        }
        {
            rt::temp!(t_11, Message);
            rt::temp!(t_13, AssertHelper);
            Message::ctor(t_11.p());
            let a_12 = t_11.live() as *const Message;
            AssertHelper::ctor(
                t_13.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                75,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_13.live(), a_12);
        }
    }
}

pub static SignalHandlerFallbackTest_DoTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SignalHandlerFallbackTest_DoTest_Test_test_info_() {
    *SignalHandlerFallbackTest_DoTest_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_062e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SignalHandlerFallbackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_SignalHandlerFallbackTest(),
            SuiteApiResolver::<SignalHandlerFallbackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<SignalHandlerFallbackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_062e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SignalHandlerFallbackTest_DoTest_Test>>(TestFactoryImpl::<
                        SignalHandlerFallbackTest_DoTest_Test,
                    >::internal_new_a5995(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SignalHandlerFallbackTest_DoTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SignalHandlerFallbackTest::dtor(this as *mut SignalHandlerFallbackTest); }
}
