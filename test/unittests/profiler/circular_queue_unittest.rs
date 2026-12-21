// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/circular-queue-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrCircularQueueTestSamplingCircularQueueMultithreadingTest,
    UniquePtrCircularQueueTestSamplingCircularQueueTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_2, check_eq, check_ne};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::test_::unittests::copies::src::profiler::circular_queue::{SamplingCircularQueue12, SamplingCircularQueue4};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularQueueTestSamplingCircularQueueTest {
    pub base: Test,
}

rt::derives!(CircularQueueTestSamplingCircularQueueTest, base: Test);

impl CircularQueueTestSamplingCircularQueueTest {
    pub unsafe fn test_body(&self) {
        let max_records_in_queue: i32 = 4;
        rt::local!(scq = SamplingCircularQueue4::construct());
        // Check that we are using non-reserved values.
        // Fill up the first chunk.
        check!(scq.peek().is_null(), c"!scq.Peek()");
        for i in 1..(1 + max_records_in_queue) as isize {
            let rec = scq.start_enqueue();
            check_2!(rec, c"rec");
            *rec.m() = i;
            scq.finish_enqueue();
        }
        // The queue is full, enqueue is not allowed.
        check!(scq.start_enqueue().is_null(), c"!scq.StartEnqueue()");
        // Try to enqueue when the queue is full. Consumption must be available.
        check_2!(scq.peek(), c"scq.Peek()");
        for _ in 0..10i32 {
            let rec = scq.start_enqueue();
            check!(rec.is_null(), c"!rec");
            check_2!(scq.peek(), c"scq.Peek()");
        }
        // Consume all records.
        for i in 1..(1 + max_records_in_queue) as isize {
            let rec = scq.peek();
            check_2!(rec, c"rec");
            check_eq!(i, *rec, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            check_eq!(rec, scq.peek(), c"rec == reinterpret_cast<Record*>(scq.Peek())");
            scq.remove();
            check_ne!(rec, scq.peek(), c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        // The queue is empty.
        check!(scq.peek().is_null(), c"!scq.Peek()");
        check!(scq.peek().is_null(), c"!scq.Peek()");
        for i in 0..(max_records_in_queue / 2) as isize {
            let rec = scq.start_enqueue();
            check_2!(rec, c"rec");
            *rec.m() = i;
            scq.finish_enqueue();
        }
        // Consume all available kMaxRecordsInQueue / 2 records.
        check_2!(scq.peek(), c"scq.Peek()");
        for i in 0..(max_records_in_queue / 2) as isize {
            let rec = scq.peek();
            check_2!(rec, c"rec");
            check_eq!(i, *rec, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            check_eq!(rec, scq.peek(), c"rec == reinterpret_cast<Record*>(scq.Peek())");
            scq.remove();
            check_ne!(rec, scq.peek(), c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        // The queue is empty.
        check!(scq.peek().is_null(), c"!scq.Peek()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CircularQueueTest".p(), rt::zeroed!(allocator<i8>))).0), c"SamplingCircularQueue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/circular-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/profiler/circular-queue-unittest.cc".p(), 14), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/circular-queue-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCircularQueueTestSamplingCircularQueueTest>(TestFactoryImpl::<CircularQueueTestSamplingCircularQueueTest>::new_circular_queue_test_sampling_circular_queue_test())).0).release().cast())
    };
}

impl CircularQueueTestSamplingCircularQueueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularQueueTestSamplingCircularQueueTestVtable {
    pub destroy: unsafe fn(*mut CircularQueueTestSamplingCircularQueueTest),
    pub delete: unsafe fn(*mut CircularQueueTestSamplingCircularQueueTest),
    pub set_up: unsafe fn(*mut CircularQueueTestSamplingCircularQueueTest),
    pub tear_down: unsafe fn(*mut CircularQueueTestSamplingCircularQueueTest),
    pub test_body: unsafe fn(*mut CircularQueueTestSamplingCircularQueueTest),
    pub setup: unsafe fn(*mut CircularQueueTestSamplingCircularQueueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<CircularQueueTestSamplingCircularQueueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CircularQueueTestSamplingCircularQueueTestVtable {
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
pub struct ProducerThread {
    pub base: Thread,
    pub scq: Ptr<SamplingCircularQueue12>,
    pub records_per_chunk: i32,
    pub value: isize,
    pub finished: Ptr<Semaphore>,
}

rt::derives!(ProducerThread, base: Thread);

impl ProducerThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        scq: Ptr<SamplingCircularQueue12>,
        records_per_chunk: i32,
        value: isize,
        finished: Ptr<Semaphore>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"producer".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(PRODUCER_THREAD_VTABLE));
        self.m().scq = scq;
        self.m().records_per_chunk = records_per_chunk;
        self.m().value = value;
        self.m().finished = finished;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let mut i = self.value;
        while i < self.value.wrapping_add(self.records_per_chunk as isize) {
            let rec = self.scq.start_enqueue();
            check_2!(rec, c"rec");
            *rec.m() = i;
            self.scq.finish_enqueue();
            i += 1;
        }
        self.finished.signal();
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
pub struct CircularQueueTestSamplingCircularQueueMultithreadingTest {
    pub base: Test,
}

rt::derives!(CircularQueueTestSamplingCircularQueueMultithreadingTest, base: Test);

impl CircularQueueTestSamplingCircularQueueMultithreadingTest {
    pub unsafe fn test_body(&self) {
        // Emulate multiple VM threads working 'one thread at a time.'
        // This test enqueues data from different threads. This corresponds
        // to the case of profiling under Linux, where signal handler that
        // does sampling is called in the context of different VM threads.

        let records_per_chunk: i32 = 4;
        rt::local!(scq = SamplingCircularQueue12::construct());
        rt::object!(semaphore = Semaphore::construct(0));
        rt::object!(producer1 = ProducerThread::construct(scq, records_per_chunk, 1, semaphore));
        rt::object!(producer2 = ProducerThread::construct(scq, records_per_chunk, 10, semaphore));
        rt::object!(producer3 = ProducerThread::construct(scq, records_per_chunk, 20, semaphore));
        check!(scq.peek().is_null(), c"!scq.Peek()");
        check!(producer1.start(), c"producer1.Start()");
        semaphore.wait();
        for i in 1..(1 + records_per_chunk) as isize {
            let rec = scq.peek();
            check_2!(rec, c"rec");
            check_eq!(i, *rec, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            check_eq!(rec, scq.peek(), c"rec == reinterpret_cast<Record*>(scq.Peek())");
            scq.remove();
            check_ne!(rec, scq.peek(), c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        check!(scq.peek().is_null(), c"!scq.Peek()");
        check!(producer2.start(), c"producer2.Start()");
        semaphore.wait();
        for i in 10..(10 + records_per_chunk) as isize {
            let rec = scq.peek();
            check_2!(rec, c"rec");
            check_eq!(i, *rec, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            check_eq!(rec, scq.peek(), c"rec == reinterpret_cast<Record*>(scq.Peek())");
            scq.remove();
            check_ne!(rec, scq.peek(), c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        check!(scq.peek().is_null(), c"!scq.Peek()");
        check!(producer3.start(), c"producer3.Start()");
        semaphore.wait();
        for i in 20..(20 + records_per_chunk) as isize {
            let rec = scq.peek();
            check_2!(rec, c"rec");
            check_eq!(i, *rec, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            check_eq!(rec, scq.peek(), c"rec == reinterpret_cast<Record*>(scq.Peek())");
            scq.remove();
            check_ne!(rec, scq.peek(), c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        check!(scq.peek().is_null(), c"!scq.Peek()");
    }
}

pub static CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_MULTITHREADING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_circular_queue_test_sampling_circular_queue_multithreading_test_test_info() {
    *CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_MULTITHREADING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CircularQueueTest".p(), rt::zeroed!(allocator<i8>))).0), c"SamplingCircularQueueMultithreading".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/profiler/circular-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 110)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/profiler/circular-queue-unittest.cc".p(), 110), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/profiler/circular-queue-unittest.cc".p(), 110), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCircularQueueTestSamplingCircularQueueMultithreadingTest>(TestFactoryImpl::<CircularQueueTestSamplingCircularQueueMultithreadingTest>::new_circular_queue_test_sampling_circular_queue_multithreading_test())).0).release().cast())
    };
}

impl CircularQueueTestSamplingCircularQueueMultithreadingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_MULTITHREADING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularQueueTestSamplingCircularQueueMultithreadingTestVtable {
    pub destroy: unsafe fn(*mut CircularQueueTestSamplingCircularQueueMultithreadingTest),
    pub delete: unsafe fn(*mut CircularQueueTestSamplingCircularQueueMultithreadingTest),
    pub set_up: unsafe fn(*mut CircularQueueTestSamplingCircularQueueMultithreadingTest),
    pub tear_down: unsafe fn(*mut CircularQueueTestSamplingCircularQueueMultithreadingTest),
    pub test_body: unsafe fn(*mut CircularQueueTestSamplingCircularQueueMultithreadingTest),
    pub setup:
        unsafe fn(*mut CircularQueueTestSamplingCircularQueueMultithreadingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_MULTITHREADING_TEST_VTABLE: rt::Const<(
    rt::VTable<CircularQueueTestSamplingCircularQueueMultithreadingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CircularQueueTestSamplingCircularQueueMultithreadingTestVtable {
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
