// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/circular-queue-unittest.cc

use crate::lib::memory::{
    UniquePtrCircularQueueTestSamplingCircularQueueMultithreadingTest,
    UniquePtrCircularQueueTestSamplingCircularQueueTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_2, cmp_eq_impl_ptr_2, cmp_ne_impl_ptr, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::copies::base::logging::cmp_eq_impl_isize_isize;
use crate::test_::unittests::copies::src::profiler::circular_queue::{SamplingCircularQueue12, SamplingCircularQueue4};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularQueueTestSamplingCircularQueueTest {
    pub base: Test,
}

impl CircularQueueTestSamplingCircularQueueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let max_records_in_queue: i32 = 4;
        rt::local!(scq = SamplingCircularQueue4::construct());
        // Check that we are using non-reserved values.
        // Fill up the first chunk.
        check!(SamplingCircularQueue4::peek(scq).is_null(), c"!scq.Peek()");
        for i in 1..(1 + max_records_in_queue) as isize {
            let rec = SamplingCircularQueue4::start_enqueue(scq);
            check_2!(rec, c"rec");
            *rec = i;
            SamplingCircularQueue4::finish_enqueue(scq);
        }
        // The queue is full, enqueue is not allowed.
        check!(SamplingCircularQueue4::start_enqueue(scq).is_null(), c"!scq.StartEnqueue()");
        // Try to enqueue when the queue is full. Consumption must be available.
        check_2!(SamplingCircularQueue4::peek(scq), c"scq.Peek()");
        for _ in 0..10i32 {
            let rec = SamplingCircularQueue4::start_enqueue(scq);
            check!(rec.is_null(), c"!rec");
            check_2!(SamplingCircularQueue4::peek(scq), c"scq.Peek()");
        }
        // Consume all records.
        for i in 1..(1 + max_records_in_queue) as isize {
            let rec = SamplingCircularQueue4::peek(scq);
            check_2!(rec, c"rec");
            let _cmp = cmp_eq_impl_isize_isize(i, *rec);
            rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = cmp_eq_impl_ptr_2::<isize>(rec, SamplingCircularQueue4::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue4::remove(scq);
            let _cmp = cmp_ne_impl_ptr::<isize>(rec, SamplingCircularQueue4::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        // The queue is empty.
        check!(SamplingCircularQueue4::peek(scq).is_null(), c"!scq.Peek()");
        check!(SamplingCircularQueue4::peek(scq).is_null(), c"!scq.Peek()");
        for i in 0..(max_records_in_queue / 2) as isize {
            let rec = SamplingCircularQueue4::start_enqueue(scq);
            check_2!(rec, c"rec");
            *rec = i;
            SamplingCircularQueue4::finish_enqueue(scq);
        }
        // Consume all available kMaxRecordsInQueue / 2 records.
        check_2!(SamplingCircularQueue4::peek(scq), c"scq.Peek()");
        for i in 0..(max_records_in_queue / 2) as isize {
            let rec = SamplingCircularQueue4::peek(scq);
            check_2!(rec, c"rec");
            let _cmp = cmp_eq_impl_isize_isize(i, *rec);
            rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = cmp_eq_impl_ptr_2::<isize>(rec, SamplingCircularQueue4::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue4::remove(scq);
            let _cmp = cmp_ne_impl_ptr::<isize>(rec, SamplingCircularQueue4::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        // The queue is empty.
        check!(SamplingCircularQueue4::peek(scq).is_null(), c"!scq.Peek()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCircularQueueTestSamplingCircularQueueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SamplingCircularQueue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrCircularQueueTestSamplingCircularQueueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CircularQueueTestSamplingCircularQueueTest>>(TestFactoryImplVtable::<CircularQueueTestSamplingCircularQueueTest>::new_circular_queue_test_sampling_circular_queue_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CircularQueueTestSamplingCircularQueueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CircularQueueTestSamplingCircularQueueTestVtable {
        destroy: CircularQueueTestSamplingCircularQueueTest::destroy,
        delete: |p0| unsafe {
            CircularQueueTestSamplingCircularQueueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CircularQueueTestSamplingCircularQueueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducerThread {
    pub base: Thread,
    pub scq: *mut SamplingCircularQueue12,
    pub records_per_chunk: i32,
    pub value: isize,
    pub finished: *mut Semaphore,
}

impl ProducerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        scq: *mut SamplingCircularQueue12,
        records_per_chunk: i32,
        value: isize,
        finished: *mut Semaphore,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"producer".as_ptr(), 0));
        (*this).base.vptr = &raw const PRODUCER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).scq = scq;
        (*this).records_per_chunk = records_per_chunk;
        (*this).value = value;
        (*this).finished = finished;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let mut i = (*this).value;
        while i < (*this).value.wrapping_add((*this).records_per_chunk as isize) {
            let rec = SamplingCircularQueue12::start_enqueue((*this).scq);
            check_2!(rec, c"rec");
            *rec = i;
            SamplingCircularQueue12::finish_enqueue((*this).scq);
            i += 1;
        }
        Semaphore::signal((*this).finished);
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
pub struct CircularQueueTestSamplingCircularQueueMultithreadingTest {
    pub base: Test,
}

impl CircularQueueTestSamplingCircularQueueMultithreadingTest {
    pub unsafe fn test_body(this: *mut Self) {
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
        check!(SamplingCircularQueue12::peek(scq).is_null(), c"!scq.Peek()");
        check!(Thread::start(producer1 as *mut Thread), c"producer1.Start()");
        Semaphore::wait(semaphore);
        for i in 1..(1 + records_per_chunk) as isize {
            let rec = SamplingCircularQueue12::peek(scq);
            check_2!(rec, c"rec");
            let _cmp = cmp_eq_impl_isize_isize(i, *rec);
            rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = cmp_eq_impl_ptr_2::<isize>(rec, SamplingCircularQueue12::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue12::remove(scq);
            let _cmp = cmp_ne_impl_ptr::<isize>(rec, SamplingCircularQueue12::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        check!(SamplingCircularQueue12::peek(scq).is_null(), c"!scq.Peek()");
        check!(Thread::start(producer2 as *mut Thread), c"producer2.Start()");
        Semaphore::wait(semaphore);
        for i in 10..(10 + records_per_chunk) as isize {
            let rec = SamplingCircularQueue12::peek(scq);
            check_2!(rec, c"rec");
            let _cmp = cmp_eq_impl_isize_isize(i, *rec);
            rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = cmp_eq_impl_ptr_2::<isize>(rec, SamplingCircularQueue12::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue12::remove(scq);
            let _cmp = cmp_ne_impl_ptr::<isize>(rec, SamplingCircularQueue12::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        check!(SamplingCircularQueue12::peek(scq).is_null(), c"!scq.Peek()");
        check!(Thread::start(producer3 as *mut Thread), c"producer3.Start()");
        Semaphore::wait(semaphore);
        for i in 20..(20 + records_per_chunk) as isize {
            let rec = SamplingCircularQueue12::peek(scq);
            check_2!(rec, c"rec");
            let _cmp = cmp_eq_impl_isize_isize(i, *rec);
            rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = cmp_eq_impl_ptr_2::<isize>(rec, SamplingCircularQueue12::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue12::remove(scq);
            let _cmp = cmp_ne_impl_ptr::<isize>(rec, SamplingCircularQueue12::peek(scq));
            rt::check!(_cmp, v8_fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        check!(SamplingCircularQueue12::peek(scq).is_null(), c"!scq.Peek()");
    }
}

pub static CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_MULTITHREADING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_circular_queue_test_sampling_circular_queue_multithreading_test_test_info() {
    *CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_MULTITHREADING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCircularQueueTestSamplingCircularQueueMultithreadingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SamplingCircularQueueMultithreading".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                110,
            ),
            UniquePtrCircularQueueTestSamplingCircularQueueMultithreadingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CircularQueueTestSamplingCircularQueueMultithreadingTest>>(TestFactoryImplVtable::<CircularQueueTestSamplingCircularQueueMultithreadingTest>::new_circular_queue_test_sampling_circular_queue_multithreading_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CircularQueueTestSamplingCircularQueueMultithreadingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CIRCULAR_QUEUE_TEST_SAMPLING_CIRCULAR_QUEUE_MULTITHREADING_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CircularQueueTestSamplingCircularQueueMultithreadingTestVtable {
        destroy: CircularQueueTestSamplingCircularQueueMultithreadingTest::destroy,
        delete: |p0| unsafe {
            CircularQueueTestSamplingCircularQueueMultithreadingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CircularQueueTestSamplingCircularQueueMultithreadingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
