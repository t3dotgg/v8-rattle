// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/semaphore-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrSemaphoreProducerConsumerTest, UniquePtrSemaphoreWaitAndSignalTest, UniquePtrSemaphoreWaitForTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_true, assert_true_2, expect_eq, expect_false_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

pub static ALPHABET: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"XKOAD"));

pub const ALPHABET_SIZE: usize = rt::len(ALPHABET.p()) - 1;

/// GCD(buffer size, alphabet size) = 1
pub const BUFFER_SIZE: usize = 987;

pub const DATA_SIZE: usize = BUFFER_SIZE * ALPHABET_SIZE * 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducerThread {
    pub base: Thread,
    pub buffer: Ptr<i8>,
    pub free_space: Ptr<Semaphore>,
    pub used_space: Ptr<Semaphore>,
}

rt::derives!(ProducerThread, base: Thread);

impl ProducerThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, buffer: Ptr<i8>, free_space: Ptr<Semaphore>, used_space: Ptr<Semaphore>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ProducerThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(PRODUCER_THREAD_VTABLE));
        self.m().buffer = buffer;
        self.m().free_space = free_space;
        self.m().used_space = used_space;
    }

    #[inline]
    pub unsafe fn run(&self) {
        for n in 0..DATA_SIZE {
            self.free_space.wait();
            *self.buffer.add(n % BUFFER_SIZE).m() = *ALPHABET.p().cast::<i8>().add(n % ALPHABET_SIZE);
            self.used_space.signal();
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
    unsafe fn destroy(this: *mut ProducerThread) { ProducerThread::destroy(&*this) }
}

pub static PRODUCER_THREAD_VTABLE: rt::Const<(rt::VTable<ProducerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProducerThreadVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsumerThread {
    pub base: Thread,
    pub buffer: Ptr<i8>,
    pub free_space: Ptr<Semaphore>,
    pub used_space: Ptr<Semaphore>,
}

rt::derives!(ConsumerThread, base: Thread);

impl ConsumerThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, buffer: Ptr<i8>, free_space: Ptr<Semaphore>, used_space: Ptr<Semaphore>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ConsumerThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONSUMER_THREAD_VTABLE));
        self.m().buffer = buffer;
        self.m().free_space = free_space;
        self.m().used_space = used_space;
    }

    #[inline]
    pub unsafe fn run(&self) {
        for n in 0..DATA_SIZE {
            self.used_space.wait();
            expect_eq!(
                ALPHABET.p().cast::<i8>().add(n % ALPHABET_SIZE),
                self.buffer.add(n % BUFFER_SIZE),
                i8,
                i8,
                c"kAlphabet[n % kAlphabetSize]",
                c"buffer_[n % kBufferSize]",
                c"../../test/unittests/base/platform/semaphore-unittest.cc",
                58
            );
            self.free_space.signal();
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
    unsafe fn destroy(this: *mut ConsumerThread) { ConsumerThread::destroy(&*this) }
}

pub static CONSUMER_THREAD_VTABLE: rt::Const<(rt::VTable<ConsumerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConsumerThreadVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WaitAndSignalThread {
    pub base: Thread,
    pub semaphore: Ptr<Semaphore>,
}

rt::derives!(WaitAndSignalThread, base: Thread);

impl WaitAndSignalThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, semaphore: Ptr<Semaphore>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"WaitAndSignalThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(WAIT_AND_SIGNAL_THREAD_VTABLE));
        self.m().semaphore = semaphore;
    }

    #[inline]
    pub unsafe fn run(&self) {
        for _ in 0..100i32 {
            self.semaphore.wait();
            assert_false!(
                self.semaphore.wait_for(Ptr::to(&mut TimeDelta::from_microseconds(1))),
                c"../../test/unittests/base/platform/semaphore-unittest.cc",
                c"semaphore_->WaitFor(TimeDelta::FromMicroseconds(1))",
                78
            );
            self.semaphore.signal();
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
    unsafe fn destroy(this: *mut WaitAndSignalThread) { WaitAndSignalThread::destroy(&*this) }
}

pub static WAIT_AND_SIGNAL_THREAD_VTABLE: rt::Const<(rt::VTable<WaitAndSignalThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WaitAndSignalThreadVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreProducerConsumerTest {
    pub base: Test,
}

rt::derives!(SemaphoreProducerConsumerTest, base: Test);

impl SemaphoreProducerConsumerTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [i8; BUFFER_SIZE]);
        rt::memset_inline(buffer.cast::<rt::c_void>(), 0i32, size_of::<[i8; BUFFER_SIZE]>());
        rt::object!(free_space = Semaphore::construct(BUFFER_SIZE as i32));
        rt::object!(used_space = Semaphore::construct(0));
        rt::object!(producer_thread = ProducerThread::construct(buffer.cast(), free_space, used_space));
        rt::object!(consumer_thread = ConsumerThread::construct(buffer.cast(), free_space, used_space));
        check!(producer_thread.start(), c"producer_thread.Start()");
        check!(consumer_thread.start(), c"consumer_thread.Start()");
        producer_thread.join();
        consumer_thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Semaphore".p(), rt::zeroed!(allocator<i8>))).0),
            c"ProducerConsumer".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    90,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                90,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                90,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSemaphoreProducerConsumerTest>(
                    TestFactoryImpl::<SemaphoreProducerConsumerTest>::new_semaphore_producer_consumer_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SemaphoreProducerConsumerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEMAPHORE_PRODUCER_CONSUMER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: SemaphoreProducerConsumerTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreWaitAndSignalTest {
    pub base: Test,
}

rt::derives!(SemaphoreWaitAndSignalTest, base: Test);

impl SemaphoreWaitAndSignalTest {
    pub unsafe fn test_body(&self) {
        rt::object!(semaphore = Semaphore::construct(0));
        rt::object!(t1 = WaitAndSignalThread::construct(semaphore));
        rt::object!(t2 = WaitAndSignalThread::construct(semaphore));
        check!(t1.start(), c"t1.Start()");
        check!(t2.start(), c"t2.Start()");
        // Make something available.
        semaphore.signal();
        t1.join();
        t2.join();
        semaphore.wait();
        expect_false_2!(
            semaphore.wait_for(Ptr::to(&mut TimeDelta::from_microseconds(1))),
            c"../../test/unittests/base/platform/semaphore-unittest.cc",
            c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1))",
            120
        );
    }
}

pub static SEMAPHORE_WAIT_AND_SIGNAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_semaphore_wait_and_signal_test_test_info() {
    *SEMAPHORE_WAIT_AND_SIGNAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Semaphore".p(), rt::zeroed!(allocator<i8>))).0),
            c"WaitAndSignal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    104,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                104,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                104,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSemaphoreWaitAndSignalTest>(
                    TestFactoryImpl::<SemaphoreWaitAndSignalTest>::new_semaphore_wait_and_signal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SemaphoreWaitAndSignalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEMAPHORE_WAIT_AND_SIGNAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: SemaphoreWaitAndSignalTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemaphoreWaitForTest {
    pub base: Test,
}

rt::derives!(SemaphoreWaitForTest, base: Test);

impl SemaphoreWaitForTest {
    pub unsafe fn test_body(&self) {
        rt::object!(semaphore = Semaphore::construct(0));
        // Semaphore not signalled - timeout.
        assert_false!(
            semaphore.wait_for(Ptr::to(&mut TimeDelta::from_microseconds(0))),
            c"../../test/unittests/base/platform/semaphore-unittest.cc",
            c"semaphore.WaitFor(TimeDelta::FromMicroseconds(0))",
            128
        );
        assert_false!(
            semaphore.wait_for(Ptr::to(&mut TimeDelta::from_microseconds(100))),
            c"../../test/unittests/base/platform/semaphore-unittest.cc",
            c"semaphore.WaitFor(TimeDelta::FromMicroseconds(100))",
            129
        );
        assert_false!(
            semaphore.wait_for(Ptr::to(&mut TimeDelta::from_microseconds(1000))),
            c"../../test/unittests/base/platform/semaphore-unittest.cc",
            c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1000))",
            130
        );
        // Semaphore signalled - no timeout.
        semaphore.signal();
        assert_true!(
            semaphore.wait_for(Ptr::to(&mut TimeDelta::from_microseconds(0))),
            c"../../test/unittests/base/platform/semaphore-unittest.cc",
            c"semaphore.WaitFor(TimeDelta::FromMicroseconds(0))",
            134
        );
        semaphore.signal();
        assert_true!(
            semaphore.wait_for(Ptr::to(&mut TimeDelta::from_microseconds(100))),
            c"../../test/unittests/base/platform/semaphore-unittest.cc",
            c"semaphore.WaitFor(TimeDelta::FromMicroseconds(100))",
            136
        );
        semaphore.signal();
        assert_true_2!(
            semaphore.wait_for(Ptr::to(&mut TimeDelta::from_microseconds(1000))),
            c"../../test/unittests/base/platform/semaphore-unittest.cc",
            c"semaphore.WaitFor(TimeDelta::FromMicroseconds(1000))",
            138
        );
    }
}

pub static SEMAPHORE_WAIT_FOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_semaphore_wait_for_test_test_info() {
    *SEMAPHORE_WAIT_FOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Semaphore".p(), rt::zeroed!(allocator<i8>))).0),
            c"WaitFor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    124,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                124,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/semaphore-unittest.cc".p(),
                124,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSemaphoreWaitForTest>(
                    TestFactoryImpl::<SemaphoreWaitForTest>::new_semaphore_wait_for_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SemaphoreWaitForTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SEMAPHORE_WAIT_FOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: SemaphoreWaitForTestVtable {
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
