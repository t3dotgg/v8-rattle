// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/trap-handler-posix-unittest.cc

use std::ptr;
use crate::imports::{sigemptyset, siglongjmp};
use crate::include::v8_initialization::V8;
use crate::lib::memory::{UniquePtrSignalHandlerFallbackTestDoTestTest, allocator, make_unique};
use crate::lib::setjmp::__jmp_buf_tag;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::trap_handler::handler_outside_posix::remove_trap_handler;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_signal_handler_fallback_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true, fail,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn crash_on_purpose() { rt::load_volatile(Ptr::new(42usize as *mut i32)); }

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

rt::derives!(SignalHandlerFallbackTest, base: Test);

impl SignalHandlerFallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIGNAL_HANDLER_FALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn set_up(&self) {
        rt::local!(action, sigaction);
        *action.__sigaction_handler.sa_sigaction().m() =
            rt::c_callback(Some(Self::signal_handler_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(action.sa_mask.p().raw());
        action.m().sa_flags = 4 | 0x08000000;
        rt::sigaction(11i32, action.raw() as *mut rt::c_void, self.old_segv_action.p().raw() as *mut rt::c_void);
        rt::sigaction(7i32, action.raw() as *mut rt::c_void, self.old_bus_action.p().raw() as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        // be a good citizen and restore the old signal handler.
        rt::sigaction(11i32, self.old_segv_action.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
        rt::sigaction(7i32, self.old_bus_action.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn signal_handler(signal: i32, info: Ptr<siginfo_t>, p3: Ptr<rt::c_void>) {
        // Since we use siglongjmp to "return" from the signal handler, we need to
        // restore pkey permissions with full access here. Normally we would only
        // give the signal handler read access.
        let needs_full_access = true;
        MemoryProtectionKey::set_default_permissions_for_all_keys_in_signal_handler(needs_full_access);
        siglongjmp(SIGNAL_HANDLER_FALLBACK_TEST_CONTINUATION.p().raw() as *mut __jmp_buf_tag, 1)
    }

    pub unsafe fn signal_handler_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
        Self::signal_handler(p0, Ptr::new(p1), Ptr::new(p2))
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
        type_info: ptr::null(),
        slots: SignalHandlerFallbackTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub static SIGNAL_HANDLER_FALLBACK_TEST_CONTINUATION: rt::Global<[__jmp_buf_tag; 1]> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignalHandlerFallbackTestDoTestTest {
    pub base: SignalHandlerFallbackTest,
}

rt::derives!(SignalHandlerFallbackTestDoTestTest, base: SignalHandlerFallbackTest);

impl SignalHandlerFallbackTestDoTestTest {
    pub unsafe fn test_body(&self) {
        let save_sigs: i32 = 1;
        let mut is_done = false;
        let way = rt::set_jump(
            SIGNAL_HANDLER_FALLBACK_TEST_CONTINUATION.p().raw() as *mut rt::c_void,
            save_sigs,
            || unsafe {
                let use_default_trap_handler = true;
                expect_true!(
                    V8::enable_web_assembly_trap_handler(use_default_trap_handler),
                    c"../../test/unittests/wasm/trap-handler-posix-unittest.cc",
                    c"v8::V8::EnableWebAssemblyTrapHandler(kUseDefaultTrapHandler)",
                    66
                );
                crash_on_purpose();
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".p(),
                            68,
                            c"Failed".p()
                        )
                    );
                    t_2.assign(t);
                }
                is_done = true;
                return;
            },
        );
        if is_done {
            return;
        }
        if way != 0 {
            // Our signal handler ran.
            remove_trap_handler();
            {
                rt::temp!(t, Message);
                t.p().construct();
                let a = t.live();
                rt::temp!(t_2, AssertHelper);
                t_2.p().construct(
                    TestPartResultType::Success,
                    c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".p(),
                    72,
                    c"Succeeded".p(),
                );
                t_2.live().assign(a);
            }
            return;
        }
        fail!(c"../../test/unittests/wasm/trap-handler-posix-unittest.cc", 75);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SignalHandlerFallbackTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_signal_handler_fallback_test(), SuiteApiResolver::<SignalHandlerFallbackTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".p(), 62), SuiteApiResolver::<SignalHandlerFallbackTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/trap-handler-posix-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSignalHandlerFallbackTestDoTestTest>(TestFactoryImpl::<SignalHandlerFallbackTestDoTestTest>::new_signal_handler_fallback_test_do_test_test())).0).release().cast())
    };
}

impl SignalHandlerFallbackTestDoTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SignalHandlerFallbackTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SIGNAL_HANDLER_FALLBACK_TEST_DO_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SignalHandlerFallbackTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SignalHandlerFallbackTestDoTestTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut SignalHandlerFallbackTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut SignalHandlerFallbackTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
