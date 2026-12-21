// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{ConstructTestBodyClosure_3, __policy_func, __policy_storage, function_6};
use crate::lib::memory::{
    UniquePtrCrossThreadPersistentTestDestroyRacingWithGCTest,
    UniquePtrCrossThreadPersistentTestRetainStronglyOnDifferentThreadTest,
    UniquePtrCrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_118_VALUE, SOURCE_LOCATION_IMPL_150_VALUE, SOURCE_LOCATION_IMPL_213_VALUE,
    SOURCE_LOCATION_IMPL_215_VALUE, SOURCE_LOCATION_IMPL_298_VALUE, SOURCE_LOCATION_IMPL_30_VALUE,
    SOURCE_LOCATION_IMPL_365_VALUE, SOURCE_LOCATION_IMPL_386_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_cross_thread_persistent_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false_6,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub a: i32,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { a: 0 };
        *DESTRUCTOR_CALL_COUNT.p().m() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *DESTRUCTOR_CALL_COUNT.p().m() = (*DESTRUCTOR_CALL_COUNT.p()).wrapping_add(1); }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

pub static DESTRUCTOR_CALL_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runner {
    pub base: Thread,
    pub callback: function_6,
}

rt::derives!(Runner, base: Thread);

impl Runner {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.callback.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct<Callback: Copy>(&self, callback: Ptr<Callback>)
    where
        Callback: rt::Destroy + ConstructCopy,
        __policy_func<unsafe fn(*const __policy_storage)>: ConstructTestBodyClosure_3<Callback>,
    {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"CrossThreadPersistent Thread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(RUNNER_VTABLE));
        rt::object!(Callback, t = <Callback as ConstructCopy>::construct_copy(callback));
        self.callback.construct_from_test_body_closure(t);
    }

    #[inline]
    pub unsafe fn construct_2(&self, callback: CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"CrossThreadPersistent Thread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(RUNNER_VTABLE));
        self.callback.construct(callback);
    }

    #[inline]
    pub unsafe fn run(&self) { self.callback.call(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunnerVtable {
    pub destroy: unsafe fn(*mut Runner),
    pub delete: unsafe fn(*mut Runner),
    pub run: unsafe fn(*mut Runner),
    pub notify_started_and_dispatch: unsafe fn(*mut Runner),
    pub dispatch: unsafe fn(*mut Runner),
}

impl rt::Destroy for Runner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Runner) { Runner::destroy(&*this) }
}

pub static RUNNER_VTABLE: rt::Const<(rt::VTable<RunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunnerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(&self, other: Ptr<Self>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest {
    pub base: TestWithHeap,
}

rt::derives!(CrossThreadPersistentTest, base: TestWithHeap);

impl CrossThreadPersistentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CROSS_THREAD_PERSISTENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestVtable {
    pub destroy: unsafe fn(*mut CrossThreadPersistentTest),
    pub delete: unsafe fn(*mut CrossThreadPersistentTest),
    pub set_up: unsafe fn(*mut CrossThreadPersistentTest),
    pub tear_down: unsafe fn(*mut CrossThreadPersistentTest),
    pub test_body: unsafe fn(*mut CrossThreadPersistentTest),
    pub setup: unsafe fn(*mut CrossThreadPersistentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CROSS_THREAD_PERSISTENT_TEST_VTABLE: rt::Const<(rt::VTable<CrossThreadPersistentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CrossThreadPersistentTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest {
    pub base: CrossThreadPersistentTest,
}

rt::derives!(CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest, base: CrossThreadPersistentTest);

impl CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_213_VALUE.p() })
            )
        );
        {
            rt::local!(runner, Runner);
            {
                rt::temp!(t, CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure);
                runner.construct::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>({
                    t.p().obj.construct_move(holder);
                    t.live()
                });
            }
            let _runner = rt::guard(runner);
            expect_false_6!(
                holder,
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc",
                c"holder",
                50
            );
            expect_eq!(
                Ptr::to(&mut 0),
                DESTRUCTOR_CALL_COUNT.p(),
                u32,
                usize,
                c"0u",
                c"GCed::destructor_call_count",
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc",
                51
            );
            self.precise_gc();
            expect_eq!(
                Ptr::to(&mut 0),
                DESTRUCTOR_CALL_COUNT.p(),
                u32,
                usize,
                c"0u",
                c"GCed::destructor_call_count",
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc",
                53
            );
            runner.start_synchronously();
            runner.join();
        }
        expect_eq!(
            Ptr::to(&mut 0),
            DESTRUCTOR_CALL_COUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::destructor_call_count",
            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc",
            57
        );
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 1),
            DESTRUCTOR_CALL_COUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::destructor_call_count",
            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc",
            59
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CrossThreadPersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainStronglyOnDifferentThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 45)).0), get_type_id_cross_thread_persistent_test(), SuiteApiResolver::<CrossThreadPersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), 45), SuiteApiResolver::<CrossThreadPersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), 45), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCrossThreadPersistentTestRetainStronglyOnDifferentThreadTest>(TestFactoryImpl::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest>::new_cross_thread_persistent_test_retain_strongly_on_different_thread_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure {
    pub obj: BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
}

impl CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.obj.construct_move(other.obj.p()); }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.obj.construct_copy(
            other.obj.p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_118_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.obj.destroy(); }
}

impl rt::Destroy for CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure) {
        CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure::destroy(&*this)
    }
}

impl CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CrossThreadPersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CROSS_THREAD_PERSISTENT_TEST_RETAIN_STRONGLY_ON_DIFFERENT_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CrossThreadPersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestVtable {
    pub destroy: unsafe fn(*mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest),
    pub delete: unsafe fn(*mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest),
    pub set_up: unsafe fn(*mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest),
    pub tear_down: unsafe fn(*mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest),
    pub test_body: unsafe fn(*mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest),
    pub setup: unsafe fn(
        *mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CROSS_THREAD_PERSISTENT_TEST_RETAIN_STRONGLY_ON_DIFFERENT_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestVtable {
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

rt::forward!(CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure as ConstructCopy: construct_copy(&self, other: Ptr<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>) = Self::construct_copy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest {
    pub base: CrossThreadPersistentTest,
}

rt::derives!(CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest, base: CrossThreadPersistentTest);

impl CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            in_ = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_215_VALUE.p() })
            )
        );
        // Set up |out| with an object that is always retained to ensure that the
        // different thread indeed moves back an empty handle.
        rt::object!(
            out_holder = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_150_VALUE.p() })
            )
        );
        rt::object!(
            out = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced_2(
                (*out_holder).deref(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_386_VALUE.p() })
            )
        );
        {
            rt::object!(
                temporary_holder = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_2(
                    (*in_).deref(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_298_VALUE.p() })
                )
            );
            rt::local!(runner, Runner);
            {
                rt::temp!(t, CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure);
                runner.construct::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>({
                    let v = t.p();
                    v.obj.construct_move(in_);
                    v.m().out = out;
                    t.live()
                });
            }
            let _runner = rt::guard(runner);
            expect_false_6!(in_, c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc", c"in", 73);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_basic_cross_thread_persistent(out),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"out".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            74,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            expect_eq!(
                Ptr::to(&mut 0),
                DESTRUCTOR_CALL_COUNT.p(),
                u32,
                usize,
                c"0u",
                c"GCed::destructor_call_count",
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc",
                75
            );
            self.precise_gc();
            expect_eq!(
                Ptr::to(&mut 0),
                DESTRUCTOR_CALL_COUNT.p(),
                u32,
                usize,
                c"0u",
                c"GCed::destructor_call_count",
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc",
                77
            );
            temporary_holder.clear();
            self.precise_gc();
            expect_eq!(
                Ptr::to(&mut 1),
                DESTRUCTOR_CALL_COUNT.p(),
                u32,
                usize,
                c"1u",
                c"GCed::destructor_call_count",
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc",
                80
            );
            runner.start_synchronously();
            runner.join();
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_basic_cross_thread_persistent(out),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"out".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    84,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static CROSS_THREAD_PERSISTENT_TEST_RETAIN_WEAKLY_ON_DIFFERENT_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cross_thread_persistent_test_retain_weakly_on_different_thread_test_test_info() {
    *CROSS_THREAD_PERSISTENT_TEST_RETAIN_WEAKLY_ON_DIFFERENT_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CrossThreadPersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"RetainWeaklyOnDifferentThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_cross_thread_persistent_test(), SuiteApiResolver::<CrossThreadPersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), 62), SuiteApiResolver::<CrossThreadPersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest>(TestFactoryImpl::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest>::new_cross_thread_persistent_test_retain_weakly_on_different_thread_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure {
    pub obj: BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    pub out: Ptr<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>,
}

impl CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.obj.construct_move(other.obj.p());
        self.m().out = other.out;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.obj.construct_copy(
            other.obj.p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_30_VALUE.p() }),
        );
        self.m().out = other.out;
    }

    #[inline]
    pub unsafe fn call(&self) { self.out.assign(self.obj.p()); }

    #[inline]
    pub unsafe fn destroy(&self) { self.obj.destroy(); }
}

impl rt::Destroy for CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure) {
        CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure::destroy(&*this)
    }
}

impl CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CrossThreadPersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CROSS_THREAD_PERSISTENT_TEST_RETAIN_WEAKLY_ON_DIFFERENT_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CrossThreadPersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestVtable {
    pub destroy: unsafe fn(*mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest),
    pub delete: unsafe fn(*mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest),
    pub set_up: unsafe fn(*mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest),
    pub tear_down: unsafe fn(*mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest),
    pub test_body: unsafe fn(*mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest),
    pub setup: unsafe fn(
        *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CROSS_THREAD_PERSISTENT_TEST_RETAIN_WEAKLY_ON_DIFFERENT_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestVtable {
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

rt::forward!(CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure as ConstructCopy: construct_copy(&self, other: Ptr<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>) = Self::construct_copy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestDestroyRacingWithGCTest {
    pub base: CrossThreadPersistentTest,
}

rt::derives!(CrossThreadPersistentTestDestroyRacingWithGCTest, base: CrossThreadPersistentTest);

impl CrossThreadPersistentTestDestroyRacingWithGCTest {
    pub unsafe fn test_body(&self) {
        // Destroy a handle on a different thread while at the same time invoking a
        // garbage collection on the original thread.
        rt::object!(
            holder = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<GCed>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_365_VALUE.p() })
            )
        );
        rt::object!(
            runner =
                Runner::construct_2(CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure { obj: holder })
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_basic_cross_thread_persistent(holder),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"holder".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        93,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        runner.start_synchronously();
        self.precise_gc();
        runner.join();
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_basic_cross_thread_persistent(holder),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"holder".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    97,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static CROSS_THREAD_PERSISTENT_TEST_DESTROY_RACING_WITH_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_cross_thread_persistent_test_destroy_racing_with_gc_test_test_info() {
    *CROSS_THREAD_PERSISTENT_TEST_DESTROY_RACING_WITH_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CrossThreadPersistentTest".p(), rt::zeroed!(allocator<i8>))).0), c"DestroyRacingWithGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_type_id_cross_thread_persistent_test(), SuiteApiResolver::<CrossThreadPersistentTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), 87), SuiteApiResolver::<CrossThreadPersistentTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCrossThreadPersistentTestDestroyRacingWithGCTest>(TestFactoryImpl::<CrossThreadPersistentTestDestroyRacingWithGCTest>::new_cross_thread_persistent_test_destroy_racing_with_gc_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure {
    pub obj: Ptr<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>,
}

impl CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) { self.obj.clear(); }
}

impl CrossThreadPersistentTestDestroyRacingWithGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CrossThreadPersistentTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CROSS_THREAD_PERSISTENT_TEST_DESTROY_RACING_WITH_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CrossThreadPersistentTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestDestroyRacingWithGCTestVtable {
    pub destroy: unsafe fn(*mut CrossThreadPersistentTestDestroyRacingWithGCTest),
    pub delete: unsafe fn(*mut CrossThreadPersistentTestDestroyRacingWithGCTest),
    pub set_up: unsafe fn(*mut CrossThreadPersistentTestDestroyRacingWithGCTest),
    pub tear_down: unsafe fn(*mut CrossThreadPersistentTestDestroyRacingWithGCTest),
    pub test_body: unsafe fn(*mut CrossThreadPersistentTestDestroyRacingWithGCTest),
    pub setup: unsafe fn(*mut CrossThreadPersistentTestDestroyRacingWithGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CROSS_THREAD_PERSISTENT_TEST_DESTROY_RACING_WITH_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<CrossThreadPersistentTestDestroyRacingWithGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CrossThreadPersistentTestDestroyRacingWithGCTestVtable {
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
