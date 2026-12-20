// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/semaphore-unittest.cc

use crate::lib::memory::{
    UniquePtrSemaphoreProducerConsumerTest, UniquePtrSemaphoreWaitAndSignalTest, UniquePtrSemaphoreWaitForTest,
    allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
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
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

pub static ALPHABET: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"XKOAD"));

pub const ALPHABET_SIZE: usize = size_of::<[i8; 6]>() - 1;

/// GCD(buffer size, alphabet size) = 1
pub const BUFFER_SIZE: usize = 987;

pub const DATA_SIZE: usize = BUFFER_SIZE * ALPHABET_SIZE * 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducerThread {
    pub base: Thread,
    pub buffer: *mut i8,
    pub free_space: *mut Semaphore,
    pub used_space: *mut Semaphore,
}

impl ProducerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, buffer: *mut i8, free_space: *mut Semaphore, used_space: *mut Semaphore) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ProducerThread".as_ptr(), 0));
        (*this).base.vptr = &raw const PRODUCER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).buffer = buffer;
        (*this).free_space = free_space;
        (*this).used_space = used_space;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        for n in 0..DATA_SIZE {
            Semaphore::wait((*this).free_space);
            *(*this).buffer.add(n % BUFFER_SIZE) = *(ALPHABET.p() as *const i8).add(n % ALPHABET_SIZE);
            Semaphore::signal((*this).used_space);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducerThreadVtable {
    pub destroy: unsafe fn(*mut ProducerThread),
    pub delete: unsafe fn(*mut ProducerThread),
    pub run: unsafe fn(*mut ProducerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ProducerThread),
    pub dispatch: unsafe fn(*mut ProducerThread),
}

impl rt::Destroy for ProducerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProducerThread) { ProducerThread::destroy(this) }
}

pub static PRODUCER_THREAD_VTABLE: rt::Const<(rt::VTable<ProducerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProducerThreadVtable {
        destroy: ProducerThread::destroy,
        delete: |p0| unsafe {
            ProducerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ProducerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumerThread {
    pub base: Thread,
    pub buffer: *const i8,
    pub free_space: *mut Semaphore,
    pub used_space: *mut Semaphore,
}

impl ConsumerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        buffer: *const i8,
        free_space: *mut Semaphore,
        used_space: *mut Semaphore,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ConsumerThread".as_ptr(), 0));
        (*this).base.vptr = &raw const CONSUMER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).buffer = buffer;
        (*this).free_space = free_space;
        (*this).used_space = used_space;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        for n in 0..DATA_SIZE {
            Semaphore::wait((*this).used_space);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i8, i8>(
                    &raw mut gtest_ar,
                    c"kAlphabet[n % kAlphabetSize]".as_ptr(),
                    c"buffer_[n % kBufferSize]".as_ptr(),
                    (ALPHABET.p() as *const i8).add(n % ALPHABET_SIZE),
                    (*this).buffer.add(n % BUFFER_SIZE),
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
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            58,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            Semaphore::signal((*this).free_space);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumerThreadVtable {
    pub destroy: unsafe fn(*mut ConsumerThread),
    pub delete: unsafe fn(*mut ConsumerThread),
    pub run: unsafe fn(*mut ConsumerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConsumerThread),
    pub dispatch: unsafe fn(*mut ConsumerThread),
}

impl rt::Destroy for ConsumerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsumerThread) { ConsumerThread::destroy(this) }
}

pub static CONSUMER_THREAD_VTABLE: rt::Const<(rt::VTable<ConsumerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsumerThreadVtable {
        destroy: ConsumerThread::destroy,
        delete: |p0| unsafe {
            ConsumerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ConsumerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitAndSignalThread {
    pub base: Thread,
    pub semaphore: *mut Semaphore,
}

impl WaitAndSignalThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, semaphore: *mut Semaphore) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"WaitAndSignalThread".as_ptr(), 0));
        (*this).base.vptr = &raw const WAIT_AND_SIGNAL_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).semaphore = semaphore;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        for _ in 0..100i32 {
            Semaphore::wait((*this).semaphore);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Semaphore::wait_for(
                            (*this).semaphore,
                            &TimeDelta::from_microseconds(1)
                        )),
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            78,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"semaphore_->WaitFor(TimeDelta::FromMicroseconds(1))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            Semaphore::signal((*this).semaphore);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitAndSignalThreadVtable {
    pub destroy: unsafe fn(*mut WaitAndSignalThread),
    pub delete: unsafe fn(*mut WaitAndSignalThread),
    pub run: unsafe fn(*mut WaitAndSignalThread),
    pub notify_started_and_dispatch: unsafe fn(*mut WaitAndSignalThread),
    pub dispatch: unsafe fn(*mut WaitAndSignalThread),
}

impl rt::Destroy for WaitAndSignalThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WaitAndSignalThread) { WaitAndSignalThread::destroy(this) }
}

pub static WAIT_AND_SIGNAL_THREAD_VTABLE: rt::Const<(rt::VTable<WaitAndSignalThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WaitAndSignalThreadVtable {
            destroy: WaitAndSignalThread::destroy,
            delete: |p0| unsafe {
                WaitAndSignalThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: WaitAndSignalThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreProducerConsumerTest {
    pub base: Test,
}

impl SemaphoreProducerConsumerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer, [i8; BUFFER_SIZE]);
        rt::memset_inline(buffer as *mut rt::c_void, 0i32, size_of::<[i8; BUFFER_SIZE]>());
        rt::object!(free_space = Semaphore::construct(BUFFER_SIZE as i32));
        rt::object!(used_space = Semaphore::construct(0));
        rt::object!(producer_thread = ProducerThread::construct(buffer as *mut i8, free_space, used_space));
        rt::object!(consumer_thread = ConsumerThread::construct(buffer as *const i8, free_space, used_space));
        check!(Thread::start(producer_thread as *mut Thread), c"producer_thread.Start()");
        check!(Thread::start(consumer_thread as *mut Thread), c"consumer_thread.Start()");
        Thread::join(producer_thread as *mut Thread);
        Thread::join(consumer_thread as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSemaphoreProducerConsumerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Semaphore".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProducerConsumer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                90,
            ),
            UniquePtrSemaphoreProducerConsumerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SemaphoreProducerConsumerTest>>(
                    TestFactoryImplVtable::<SemaphoreProducerConsumerTest>::new_semaphore_producer_consumer_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SemaphoreProducerConsumerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SEMAPHORE_PRODUCER_CONSUMER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreProducerConsumerTestVtable {
    pub destroy: unsafe fn(*mut SemaphoreProducerConsumerTest),
    pub delete: unsafe fn(*mut SemaphoreProducerConsumerTest),
    pub set_up: unsafe fn(*mut SemaphoreProducerConsumerTest),
    pub tear_down: unsafe fn(*mut SemaphoreProducerConsumerTest),
    pub test_body: unsafe fn(*mut SemaphoreProducerConsumerTest),
    pub setup: unsafe fn(*mut SemaphoreProducerConsumerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEMAPHORE_PRODUCER_CONSUMER_TEST_VTABLE: rt::Const<(rt::VTable<SemaphoreProducerConsumerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SemaphoreProducerConsumerTestVtable {
            destroy: SemaphoreProducerConsumerTest::destroy,
            delete: |p0| unsafe {
                SemaphoreProducerConsumerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SemaphoreProducerConsumerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreWaitAndSignalTest {
    pub base: Test,
}

impl SemaphoreWaitAndSignalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(semaphore = Semaphore::construct(0));
        rt::object!(t1 = WaitAndSignalThread::construct(semaphore));
        rt::object!(t2 = WaitAndSignalThread::construct(semaphore));
        check!(Thread::start(t1 as *mut Thread), c"t1.Start()");
        check!(Thread::start(t2 as *mut Thread), c"t2.Start()");
        // Make something available.
        Semaphore::signal(semaphore);
        Thread::join(t1 as *mut Thread);
        Thread::join(t2 as *mut Thread);
        Semaphore::wait(semaphore);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Semaphore::wait_for(
                        semaphore,
                        &TimeDelta::from_microseconds(1)
                    )),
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
                            __data: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1))".as_ptr(),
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

pub static SEMAPHORE_WAIT_AND_SIGNAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_semaphore_wait_and_signal_test_test_info() {
    *SEMAPHORE_WAIT_AND_SIGNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSemaphoreWaitAndSignalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Semaphore".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WaitAndSignal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrSemaphoreWaitAndSignalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SemaphoreWaitAndSignalTest>>(
                    TestFactoryImplVtable::<SemaphoreWaitAndSignalTest>::new_semaphore_wait_and_signal_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SemaphoreWaitAndSignalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SEMAPHORE_WAIT_AND_SIGNAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreWaitAndSignalTestVtable {
    pub destroy: unsafe fn(*mut SemaphoreWaitAndSignalTest),
    pub delete: unsafe fn(*mut SemaphoreWaitAndSignalTest),
    pub set_up: unsafe fn(*mut SemaphoreWaitAndSignalTest),
    pub tear_down: unsafe fn(*mut SemaphoreWaitAndSignalTest),
    pub test_body: unsafe fn(*mut SemaphoreWaitAndSignalTest),
    pub setup: unsafe fn(*mut SemaphoreWaitAndSignalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEMAPHORE_WAIT_AND_SIGNAL_TEST_VTABLE: rt::Const<(rt::VTable<SemaphoreWaitAndSignalTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SemaphoreWaitAndSignalTestVtable {
            destroy: SemaphoreWaitAndSignalTest::destroy,
            delete: |p0| unsafe {
                SemaphoreWaitAndSignalTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SemaphoreWaitAndSignalTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreWaitForTest {
    pub base: Test,
}

impl SemaphoreWaitForTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(semaphore = Semaphore::construct(0));
        // Semaphore not signalled - timeout.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Semaphore::wait_for(
                        semaphore,
                        &TimeDelta::from_microseconds(0)
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(0))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Semaphore::wait_for(
                        semaphore,
                        &TimeDelta::from_microseconds(100)
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(100))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Semaphore::wait_for(
                        semaphore,
                        &TimeDelta::from_microseconds(1000)
                    )),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1000))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Semaphore signalled - no timeout.
        Semaphore::signal(semaphore);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Semaphore::wait_for(
                        semaphore,
                        &TimeDelta::from_microseconds(0)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(0))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        Semaphore::signal(semaphore);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Semaphore::wait_for(
                        semaphore,
                        &TimeDelta::from_microseconds(100)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(100))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        Semaphore::signal(semaphore);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Semaphore::wait_for(
                        semaphore,
                        &TimeDelta::from_microseconds(1000)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1000))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static SEMAPHORE_WAIT_FOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_semaphore_wait_for_test_test_info() {
    *SEMAPHORE_WAIT_FOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSemaphoreWaitForTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Semaphore".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WaitFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrSemaphoreWaitForTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SemaphoreWaitForTest>>(TestFactoryImplVtable::<
                    SemaphoreWaitForTest,
                >::new_semaphore_wait_for_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SemaphoreWaitForTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SEMAPHORE_WAIT_FOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreWaitForTestVtable {
    pub destroy: unsafe fn(*mut SemaphoreWaitForTest),
    pub delete: unsafe fn(*mut SemaphoreWaitForTest),
    pub set_up: unsafe fn(*mut SemaphoreWaitForTest),
    pub tear_down: unsafe fn(*mut SemaphoreWaitForTest),
    pub test_body: unsafe fn(*mut SemaphoreWaitForTest),
    pub setup: unsafe fn(*mut SemaphoreWaitForTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SEMAPHORE_WAIT_FOR_TEST_VTABLE: rt::Const<(rt::VTable<SemaphoreWaitForTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SemaphoreWaitForTestVtable {
            destroy: SemaphoreWaitForTest::destroy,
            delete: |p0| unsafe {
                SemaphoreWaitForTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SemaphoreWaitForTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
