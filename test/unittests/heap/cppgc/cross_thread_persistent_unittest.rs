// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::commands::minimize_command::ConstructCopy;
use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{Construct_20, __policy_func, __policy_storage, function_6};
use crate::lib::memory::{
    UniquePtrCrossThreadPersistentTestDestroyRacingWithGCTest,
    UniquePtrCrossThreadPersistentTestRetainStronglyOnDifferentThreadTest,
    UniquePtrCrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::objects::string::New;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_196_VALUE, SOURCE_LOCATION_IMPL_203_VALUE, SOURCE_LOCATION_IMPL_246_VALUE,
    SOURCE_LOCATION_IMPL_456_VALUE, SOURCE_LOCATION_IMPL_519_VALUE, SOURCE_LOCATION_IMPL_85_VALUE,
    SOURCE_LOCATION_IMPL_94_VALUE, SOURCE_LOCATION_IMPL_99_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_cross_thread_persistent_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub a: i32,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { a: 0 };
        *DESTRUCTOR_CALL_COUNT.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *DESTRUCTOR_CALL_COUNT.p() = (*DESTRUCTOR_CALL_COUNT.p()).wrapping_add(1);
    }
}

impl New for GCed {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::new() }
}

impl Destroy for GCed {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GCed::destroy(this) }
}

pub static DESTRUCTOR_CALL_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runner {
    pub base: Thread,
    pub callback: function_6,
}

impl Runner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_6::destroy(&raw mut (*this).callback);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct<Callback: Copy>(this: *mut Self, callback: *mut Callback)
    where
        Callback: rt::Destroy + ConstructCopy,
        __policy_func<unsafe fn(*const __policy_storage)>: Construct_20<Callback>,
    {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"CrossThreadPersistent Thread".as_ptr(), 0));
        (*this).base.vptr = &raw const RUNNER_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t, Callback);
            <Callback as ConstructCopy>::construct_copy(t.p(), callback);
            function_6::construct_from_test_body_closure::<Callback>(&raw mut (*this).callback, t.live());
        }
    }

    #[inline]
    pub unsafe fn construct_2(
        this: *mut Self,
        callback: CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"CrossThreadPersistent Thread".as_ptr(), 0));
        (*this).base.vptr = &raw const RUNNER_VTABLE.0.0.slots as *const rt::Table;
        function_6::construct::<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>(
            &raw mut (*this).callback,
            callback,
        );
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { function_6::call(&raw const (*this).callback); }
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
    unsafe fn destroy(this: *mut Runner) { Runner::destroy(this) }
}

pub static RUNNER_VTABLE: rt::Const<(rt::VTable<RunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunnerVtable {
        destroy: Runner::destroy,
        delete: |p0| unsafe {
            Runner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: Runner::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest {
    pub base: TestWithHeap,
}

impl CrossThreadPersistentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CROSS_THREAD_PERSISTENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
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
        type_info: std::ptr::null(),
        slots: CrossThreadPersistentTestVtable {
            destroy: CrossThreadPersistentTest::destroy,
            delete: |p0| unsafe {
                CrossThreadPersistentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest {
    pub base: CrossThreadPersistentTest,
}

impl CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            holder = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_246_VALUE.p() })
            )
        );
        {
            rt::local!(runner, Runner);
            {
                rt::temp!(t, CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure);
                BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_move(
                    &raw mut (*t.p()).obj,
                    holder,
                );
                Runner::construct::<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>(
                    runner,
                    t.live(),
                );
            }
            let _runner = rt::guard(runner);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<
                            BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
                        >(holder),
                        expected_result: false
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
                                __data: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                                __size: 67,
                                _of: std::marker::PhantomData,
                            },
                            50,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"holder".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &0,
                    DESTRUCTOR_CALL_COUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            TestWithHeap::precise_gc(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &0,
                    DESTRUCTOR_CALL_COUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            Thread::start_synchronously(runner as *mut Thread);
            Thread::join(runner as *mut Thread);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::destructor_call_count".as_ptr(),
                &0,
                DESTRUCTOR_CALL_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::destructor_call_count".as_ptr(),
                &1,
                DESTRUCTOR_CALL_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                        59,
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
        rt::temp!(t_4, UniquePtrCrossThreadPersistentTestRetainStronglyOnDifferentThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CrossThreadPersistentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainStronglyOnDifferentThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            get_type_id_cross_thread_persistent_test(),
            SuiteApiResolver::<CrossThreadPersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<CrossThreadPersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                45,
            ),
            UniquePtrCrossThreadPersistentTestRetainStronglyOnDifferentThreadTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest>,
                >(TestFactoryImplVtable::<
                    CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest,
                >::new_cross_thread_persistent_test_retain_strongly_on_different_thread_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure {
    pub obj: BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
}

impl CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_copy(
            &raw mut (*this).obj,
            &raw const (*p1).obj,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_196_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_move(
            &raw mut (*this).obj,
            &raw mut (*p1).obj,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::destroy(&raw mut (*this).obj);
    }
}

impl rt::Destroy for CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure) {
        CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure::destroy(this)
    }
}

impl CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CrossThreadPersistentTest::construct(this as *mut CrossThreadPersistentTest);
        *(this as *mut *const rt::Table) =
            &raw const CROSS_THREAD_PERSISTENT_TEST_RETAIN_STRONGLY_ON_DIFFERENT_THREAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CrossThreadPersistentTest::destroy(this as *mut CrossThreadPersistentTest);
    }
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
    type_info: std::ptr::null(),
    slots: CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestVtable {
        destroy: CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest::destroy,
        delete: |p0| unsafe {
            CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CrossThreadPersistentTestRetainStronglyOnDifferentThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl ConstructCopy for CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure::construct_copy(this, p1)
    }
}

impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest {
    pub base: CrossThreadPersistentTest,
}

impl CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            in_ = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_203_VALUE.p() })
            )
        );
        // Set up |out| with an object that is always retained to ensure that the
        // different thread indeed moves back an empty handle.
        rt::object!(
            out_holder = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_99_VALUE.p() })
            )
        );
        rt::object!(
            out = BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_g_ced_2(
                BasicPersistent::<GCed, StrongPersistentPolicy>::deref(out_holder),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_85_VALUE.p() })
            )
        );
        {
            rt::object!(
                temporary_holder = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_2(
                    BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::deref(in_),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_456_VALUE.p() })
                )
            );
            rt::local!(runner, Runner);
            {
                rt::temp!(t, CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure);
                let v = t.p();
                BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_move(
                    &raw mut (*v).obj,
                    in_,
                );
                (*v).out = out;
                Runner::construct::<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>(
                    runner,
                    t.live(),
                );
            }
            let _runner = rt::guard(runner);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<
                            BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
                        >(in_),
                        expected_result: false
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
                                __data: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                                __size: 67,
                                _of: std::marker::PhantomData,
                            },
                            73,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"in".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new::<
                            BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
                        >(out),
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
                                __data: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                                __size: 67,
                                _of: std::marker::PhantomData,
                            },
                            74,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"out".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &0,
                    DESTRUCTOR_CALL_COUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            75,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            TestWithHeap::precise_gc(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &0,
                    DESTRUCTOR_CALL_COUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            77,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            BasicPersistent::<GCed, StrongPersistentPolicy>::clear(temporary_holder);
            TestWithHeap::precise_gc(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &1,
                    DESTRUCTOR_CALL_COUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            80,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            Thread::start_synchronously(runner as *mut Thread);
            Thread::join(runner as *mut Thread);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<
                        BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
                    >(out),
                    expected_result: false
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
                            __data: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            __size: 67,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"out".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static CROSS_THREAD_PERSISTENT_TEST_RETAIN_WEAKLY_ON_DIFFERENT_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cross_thread_persistent_test_retain_weakly_on_different_thread_test_test_info() {
    *CROSS_THREAD_PERSISTENT_TEST_RETAIN_WEAKLY_ON_DIFFERENT_THREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CrossThreadPersistentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RetainWeaklyOnDifferentThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_cross_thread_persistent_test(),
            SuiteApiResolver::<CrossThreadPersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<CrossThreadPersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrCrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest>,
                >(TestFactoryImplVtable::<
                    CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest,
                >::new_cross_thread_persistent_test_retain_weakly_on_different_thread_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure {
    pub obj: BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    pub out: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
}

impl CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_copy(
            &raw mut (*this).obj,
            &raw const (*p1).obj,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_519_VALUE.p() }),
        );
        (*this).out = (*p1).out;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::construct_move(
            &raw mut (*this).obj,
            &raw mut (*p1).obj,
        );
        (*this).out = (*p1).out;
    }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::assign(
            (*this).out,
            &raw const (*this).obj,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::destroy(&raw mut (*this).obj);
    }
}

impl rt::Destroy for CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure) {
        CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure::destroy(this)
    }
}

impl CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CrossThreadPersistentTest::construct(this as *mut CrossThreadPersistentTest);
        *(this as *mut *const rt::Table) =
            &raw const CROSS_THREAD_PERSISTENT_TEST_RETAIN_WEAKLY_ON_DIFFERENT_THREAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CrossThreadPersistentTest::destroy(this as *mut CrossThreadPersistentTest);
    }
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
    type_info: std::ptr::null(),
    slots: CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestVtable {
        destroy: CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest::destroy,
        delete: |p0| unsafe {
            CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl ConstructCopy for CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure::construct_copy(this, p1)
    }
}

impl Call for CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure::call(this)
    }
}

impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestDestroyRacingWithGCTest {
    pub base: CrossThreadPersistentTest,
}

impl CrossThreadPersistentTestDestroyRacingWithGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Destroy a handle on a different thread while at the same time invoking a
        // garbage collection on the original thread.
        rt::object!(
            holder = BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_g_ced(
                make_garbage_collected::<
                    GCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
                    0,
                >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_94_VALUE.p() })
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
                    assertion_result: AssertionResult::new::<
                        BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
                    >(holder),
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
                            __data: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            __size: 67,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"holder".as_ptr(),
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
        Thread::start_synchronously(runner as *mut Thread);
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        Thread::join(runner as *mut Thread);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<
                        BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
                    >(holder),
                    expected_result: false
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
                            __data: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            __size: 67,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"holder".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static CROSS_THREAD_PERSISTENT_TEST_DESTROY_RACING_WITH_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_cross_thread_persistent_test_destroy_racing_with_gc_test_test_info() {
    *CROSS_THREAD_PERSISTENT_TEST_DESTROY_RACING_WITH_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCrossThreadPersistentTestDestroyRacingWithGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CrossThreadPersistentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DestroyRacingWithGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            get_type_id_cross_thread_persistent_test(),
            SuiteApiResolver::<CrossThreadPersistentTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<CrossThreadPersistentTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                87,
            ),
            UniquePtrCrossThreadPersistentTestDestroyRacingWithGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CrossThreadPersistentTestDestroyRacingWithGCTest>>(TestFactoryImplVtable::<CrossThreadPersistentTestDestroyRacingWithGCTest>::new_cross_thread_persistent_test_destroy_racing_with_gc_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure {
    pub obj: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
}

impl CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::clear((*this).obj);
    }
}

impl CrossThreadPersistentTestDestroyRacingWithGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CrossThreadPersistentTest::construct(this as *mut CrossThreadPersistentTest);
        *(this as *mut *const rt::Table) =
            &raw const CROSS_THREAD_PERSISTENT_TEST_DESTROY_RACING_WITH_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CrossThreadPersistentTest::destroy(this as *mut CrossThreadPersistentTest);
    }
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
    type_info: std::ptr::null(),
    slots: CrossThreadPersistentTestDestroyRacingWithGCTestVtable {
        destroy: CrossThreadPersistentTestDestroyRacingWithGCTest::destroy,
        delete: |p0| unsafe {
            CrossThreadPersistentTestDestroyRacingWithGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CrossThreadPersistentTestDestroyRacingWithGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure::call(this) }
}
