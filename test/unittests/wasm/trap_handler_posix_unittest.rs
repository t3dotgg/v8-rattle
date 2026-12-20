// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/trap-handler-posix-unittest.cc

use crate::imports::{sigemptyset, siglongjmp};
use crate::include::v8_initialization::V8;
use crate::lib::memory::{UniquePtrSignalHandlerFallbackTestDoTestTest, allocator, make_unique};
use crate::lib::setjmp::__jmp_buf_tag;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::trap_handler::handler_outside_posix::remove_trap_handler;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_signal_handler_fallback_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn crash_on_purpose() { rt::load_volatile(42usize as *mut i32); }

/// When using V8::RegisterDefaultSignalHandler, we save the old one to fall back
/// on if V8 doesn't handle the signal. This allows tools like ASan to register a
/// handler early on during the process startup and still generate stack traces
/// on failures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTest {
    pub base: Test,
    pub old_segv_action: sigaction,
    /// We get SIGBUS on Mac sometimes.
    pub old_bus_action: sigaction,
}

impl SignalHandlerFallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SIGNAL_HANDLER_FALLBACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        rt::local!(action, sigaction);
        *(*action).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::signal_handler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*action).sa_mask);
        (*action).sa_flags = 4 | 0x08000000;
        rt::sigaction(11i32, action as *const rt::c_void, &raw mut (*this).old_segv_action as *mut rt::c_void);
        rt::sigaction(7i32, action as *const rt::c_void, &raw mut (*this).old_bus_action as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        // be a good citizen and restore the old signal handler.
        rt::sigaction(
            11i32,
            &raw const (*this).old_segv_action as *const rt::c_void,
            std::ptr::null_mut::<rt::c_void>(),
        );
        rt::sigaction(7i32, &raw const (*this).old_bus_action as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn signal_handler(signal: i32, info: *mut siginfo_t, p3: *mut rt::c_void) {
        // Since we use siglongjmp to "return" from the signal handler, we need to
        // restore pkey permissions with full access here. Normally we would only
        // give the signal handler read access.
        let needs_full_access = true;
        MemoryProtectionKey::set_default_permissions_for_all_keys_in_signal_handler(needs_full_access);
        siglongjmp(SIGNAL_HANDLER_FALLBACK_TEST_CONTINUATION.p() as *mut __jmp_buf_tag, 1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTestVtable {
    pub destroy: unsafe fn(*mut SignalHandlerFallbackTest),
    pub delete: unsafe fn(*mut SignalHandlerFallbackTest),
    pub set_up: unsafe fn(*mut SignalHandlerFallbackTest),
    pub tear_down: unsafe fn(*mut SignalHandlerFallbackTest),
    pub test_body: unsafe fn(*mut SignalHandlerFallbackTest),
    pub setup: unsafe fn(*mut SignalHandlerFallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIGNAL_HANDLER_FALLBACK_TEST_VTABLE: rt::Const<(rt::VTable<SignalHandlerFallbackTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SignalHandlerFallbackTestVtable {
            destroy: SignalHandlerFallbackTest::destroy,
            delete: |p0| unsafe {
                SignalHandlerFallbackTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: SignalHandlerFallbackTest::set_up,
            tear_down: SignalHandlerFallbackTest::tear_down,
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static SIGNAL_HANDLER_FALLBACK_TEST_CONTINUATION: rt::Global<[__jmp_buf_tag; 1]> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTestDoTestTest {
    pub base: SignalHandlerFallbackTest,
}

impl SignalHandlerFallbackTestDoTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        let save_sigs: i32 = 1;
        let mut is_done = false;
        let way =
            rt::set_jump(SIGNAL_HANDLER_FALLBACK_TEST_CONTINUATION.p() as *mut rt::c_void, save_sigs, || unsafe {
                let use_default_trap_handler = true;
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(V8::enable_web_assembly_trap_handler(
                                use_default_trap_handler
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                                    __size: 56,
                                    _of: std::marker::PhantomData,
                                },
                                66,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"v8::V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                crash_on_purpose();
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                        68,
                        c"Failed".as_ptr(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                is_done = true;
                return;
            });
        if is_done {
            return;
        }
        if way != 0 {
            // Our signal handler ran.
            remove_trap_handler();
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Success,
                    c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                    72,
                    c"Succeeded".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                75,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
        return;
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSignalHandlerFallbackTestDoTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SignalHandlerFallbackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_signal_handler_fallback_test(),
            SuiteApiResolver::<SignalHandlerFallbackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<SignalHandlerFallbackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrSignalHandlerFallbackTestDoTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SignalHandlerFallbackTestDoTestTest>>(TestFactoryImplVtable::<SignalHandlerFallbackTestDoTestTest>::new_signal_handler_fallback_test_do_test_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SignalHandlerFallbackTestDoTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SignalHandlerFallbackTest::construct(this as *mut SignalHandlerFallbackTest);
        (*this).base.base.vptr =
            &raw const SIGNAL_HANDLER_FALLBACK_TEST_DO_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SignalHandlerFallbackTest::destroy(this as *mut SignalHandlerFallbackTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTestDoTestTestVtable {
    pub destroy: unsafe fn(*mut SignalHandlerFallbackTestDoTestTest),
    pub delete: unsafe fn(*mut SignalHandlerFallbackTestDoTestTest),
    pub set_up: unsafe fn(*mut SignalHandlerFallbackTestDoTestTest),
    pub tear_down: unsafe fn(*mut SignalHandlerFallbackTestDoTestTest),
    pub test_body: unsafe fn(*mut SignalHandlerFallbackTestDoTestTest),
    pub setup: unsafe fn(*mut SignalHandlerFallbackTestDoTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SIGNAL_HANDLER_FALLBACK_TEST_DO_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<SignalHandlerFallbackTestDoTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SignalHandlerFallbackTestDoTestTestVtable {
        destroy: SignalHandlerFallbackTestDoTestTest::destroy,
        delete: |p0| unsafe {
            SignalHandlerFallbackTestDoTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { SignalHandlerFallbackTest::set_up(p0 as *mut SignalHandlerFallbackTest) },
        tear_down: |p0| unsafe { SignalHandlerFallbackTest::tear_down(p0 as *mut SignalHandlerFallbackTest) },
        test_body: SignalHandlerFallbackTestDoTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
