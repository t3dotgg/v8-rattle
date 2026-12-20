// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/profiler/circular-queue-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_1100, unique_ptr_46cd};
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_a67a9, base_CmpNEImpl_T_T_425_71631};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::test_::unittests::copies::src::profiler::circular_queue::{
    SamplingCircularQueue_isize_12, SamplingCircularQueue_isize_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularQueueTest_SamplingCircularQueue_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularQueueTest_SamplingCircularQueue_Test_vtable {
    pub destroy: unsafe fn(*mut CircularQueueTest_SamplingCircularQueue_Test),
    pub delete: unsafe fn(*mut CircularQueueTest_SamplingCircularQueue_Test),
    pub SetUp: unsafe fn(*mut CircularQueueTest_SamplingCircularQueue_Test),
    pub TearDown: unsafe fn(*mut CircularQueueTest_SamplingCircularQueue_Test),
    pub TestBody: unsafe fn(*mut CircularQueueTest_SamplingCircularQueue_Test),
    pub Setup: unsafe fn(*mut CircularQueueTest_SamplingCircularQueue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CircularQueueTest_SamplingCircularQueue_Test_VTABLE: rt::Const<(
    rt::VTable<CircularQueueTest_SamplingCircularQueue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CircularQueueTest_SamplingCircularQueue_Test_vtable {
        destroy: CircularQueueTest_SamplingCircularQueue_Test::dtor,
        delete: |p0| unsafe {
            CircularQueueTest_SamplingCircularQueue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CircularQueueTest_SamplingCircularQueue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CircularQueueTest_SamplingCircularQueue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const CircularQueueTest_SamplingCircularQueue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kMaxRecordsInQueue: i32 = 4;
        rt::local!(scq, SamplingCircularQueue_isize_4);
        SamplingCircularQueue_isize_4::ctor(scq);
        // Check that we are using non-reserved values.
        // Fill up the first chunk.
        rt::check!(SamplingCircularQueue_isize_4::Peek(scq).is_null(), V8_Fatal, c"!scq.Peek()");
        for i in 1..1i32.wrapping_add(kMaxRecordsInQueue) as isize {
            let rec = SamplingCircularQueue_isize_4::StartEnqueue(scq);
            rt::check!(!rec.is_null(), V8_Fatal, c"rec");
            *rec = i;
            SamplingCircularQueue_isize_4::FinishEnqueue(scq);
        }
        // The queue is full, enqueue is not allowed.
        rt::check!(SamplingCircularQueue_isize_4::StartEnqueue(scq).is_null(), V8_Fatal, c"!scq.StartEnqueue()");
        // Try to enqueue when the queue is full. Consumption must be available.
        rt::check!(!SamplingCircularQueue_isize_4::Peek(scq).is_null(), V8_Fatal, c"scq.Peek()");
        for _ in 0..10i32 {
            let rec = SamplingCircularQueue_isize_4::StartEnqueue(scq);
            rt::check!(rec.is_null(), V8_Fatal, c"!rec");
            rt::check!(!SamplingCircularQueue_isize_4::Peek(scq).is_null(), V8_Fatal, c"scq.Peek()");
        }
        // Consume all records.
        for i in 1..1i32.wrapping_add(kMaxRecordsInQueue) as isize {
            let rec = SamplingCircularQueue_isize_4::Peek(scq);
            rt::check!(!rec.is_null(), V8_Fatal, c"rec");
            let _cmp = CmpEQImpl_isize_isize(i, *rec);
            rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<isize>(rec, SamplingCircularQueue_isize_4::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue_isize_4::Remove(scq);
            let _cmp = base_CmpNEImpl_T_T_425_71631::<isize>(rec, SamplingCircularQueue_isize_4::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        // The queue is empty.
        rt::check!(SamplingCircularQueue_isize_4::Peek(scq).is_null(), V8_Fatal, c"!scq.Peek()");
        rt::check!(SamplingCircularQueue_isize_4::Peek(scq).is_null(), V8_Fatal, c"!scq.Peek()");
        for i in 0..(kMaxRecordsInQueue / 2) as isize {
            let rec = SamplingCircularQueue_isize_4::StartEnqueue(scq);
            rt::check!(!rec.is_null(), V8_Fatal, c"rec");
            *rec = i;
            SamplingCircularQueue_isize_4::FinishEnqueue(scq);
        }
        // Consume all available kMaxRecordsInQueue / 2 records.
        rt::check!(!SamplingCircularQueue_isize_4::Peek(scq).is_null(), V8_Fatal, c"scq.Peek()");
        for i in 0..(kMaxRecordsInQueue / 2) as isize {
            let rec = SamplingCircularQueue_isize_4::Peek(scq);
            rt::check!(!rec.is_null(), V8_Fatal, c"rec");
            let _cmp = CmpEQImpl_isize_isize(i, *rec);
            rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<isize>(rec, SamplingCircularQueue_isize_4::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue_isize_4::Remove(scq);
            let _cmp = base_CmpNEImpl_T_T_425_71631::<isize>(rec, SamplingCircularQueue_isize_4::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        // The queue is empty.
        rt::check!(SamplingCircularQueue_isize_4::Peek(scq).is_null(), V8_Fatal, c"!scq.Peek()");
    }
}

pub static CircularQueueTest_SamplingCircularQueue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CircularQueueTest_SamplingCircularQueue_Test_test_info_() {
    *CircularQueueTest_SamplingCircularQueue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46cd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SamplingCircularQueue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_46cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CircularQueueTest_SamplingCircularQueue_Test>>(
                    TestFactoryImpl::<CircularQueueTest_SamplingCircularQueue_Test>::internal_new_730a5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CircularQueueTest_SamplingCircularQueue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducerThread {
    pub base: Thread,
    pub scq_: *mut SamplingCircularQueue_isize_12,
    pub records_per_chunk_: i32,
    pub value_: isize,
    pub finished_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProducerThread_vtable {
    pub destroy: unsafe fn(*mut ProducerThread),
    pub delete: unsafe fn(*mut ProducerThread),
    pub Run: unsafe fn(*mut ProducerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ProducerThread),
    pub Dispatch: unsafe fn(*mut ProducerThread),
}

impl rt::Destroy for ProducerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProducerThread) { ProducerThread::dtor(this) }
}

pub static ProducerThread_VTABLE: rt::Const<(rt::VTable<ProducerThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProducerThread_vtable {
        destroy: ProducerThread::dtor,
        delete: |p0| unsafe {
            ProducerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ProducerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ProducerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        scq: *mut SamplingCircularQueue_isize_12,
        records_per_chunk: i32,
        value: isize,
        finished: *mut Semaphore,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"producer".as_ptr(), 0));
        (*this).base.vptr = &raw const ProducerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).scq_ = scq;
        (*this).records_per_chunk_ = records_per_chunk;
        (*this).value_ = value;
        (*this).finished_ = finished;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut i = (*this).value_;
        while i < (*this).value_.wrapping_add((*this).records_per_chunk_ as isize) {
            let rec = SamplingCircularQueue_isize_12::StartEnqueue((*this).scq_);
            rt::check!(!rec.is_null(), V8_Fatal, c"rec");
            *rec = i;
            SamplingCircularQueue_isize_12::FinishEnqueue((*this).scq_);
            i = i.wrapping_add(1);
        }
        Semaphore::Signal((*this).finished_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularQueueTest_SamplingCircularQueueMultithreading_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CircularQueueTest_SamplingCircularQueueMultithreading_Test_vtable {
    pub destroy: unsafe fn(*mut CircularQueueTest_SamplingCircularQueueMultithreading_Test),
    pub delete: unsafe fn(*mut CircularQueueTest_SamplingCircularQueueMultithreading_Test),
    pub SetUp: unsafe fn(*mut CircularQueueTest_SamplingCircularQueueMultithreading_Test),
    pub TearDown: unsafe fn(*mut CircularQueueTest_SamplingCircularQueueMultithreading_Test),
    pub TestBody: unsafe fn(*mut CircularQueueTest_SamplingCircularQueueMultithreading_Test),
    pub Setup: unsafe fn(
        *mut CircularQueueTest_SamplingCircularQueueMultithreading_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CircularQueueTest_SamplingCircularQueueMultithreading_Test_VTABLE: rt::Const<(
    rt::VTable<CircularQueueTest_SamplingCircularQueueMultithreading_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CircularQueueTest_SamplingCircularQueueMultithreading_Test_vtable {
        destroy: CircularQueueTest_SamplingCircularQueueMultithreading_Test::dtor,
        delete: |p0| unsafe {
            CircularQueueTest_SamplingCircularQueueMultithreading_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CircularQueueTest_SamplingCircularQueueMultithreading_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CircularQueueTest_SamplingCircularQueueMultithreading_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const CircularQueueTest_SamplingCircularQueueMultithreading_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Emulate multiple VM threads working 'one thread at a time.'
        // This test enqueues data from different threads. This corresponds
        // to the case of profiling under Linux, where signal handler that
        // does sampling is called in the context of different VM threads.

        let kRecordsPerChunk: i32 = 4;
        rt::local!(scq, SamplingCircularQueue_isize_12);
        SamplingCircularQueue_isize_12::ctor(scq);
        rt::local!(semaphore, Semaphore);
        Semaphore::ctor(semaphore, 0);
        let _semaphore = rt::guard(semaphore);
        rt::local!(producer1, ProducerThread);
        ProducerThread::ctor(producer1, scq, kRecordsPerChunk, 1, semaphore);
        let _producer1 = rt::guard(producer1);
        rt::local!(producer2, ProducerThread);
        ProducerThread::ctor(producer2, scq, kRecordsPerChunk, 10, semaphore);
        let _producer2 = rt::guard(producer2);
        rt::local!(producer3, ProducerThread);
        ProducerThread::ctor(producer3, scq, kRecordsPerChunk, 20, semaphore);
        let _producer3 = rt::guard(producer3);
        rt::check!(SamplingCircularQueue_isize_12::Peek(scq).is_null(), V8_Fatal, c"!scq.Peek()");
        rt::check!(Thread::Start(producer1 as *mut Thread), V8_Fatal, c"producer1.Start()");
        Semaphore::Wait(semaphore);
        for i in 1..1i32.wrapping_add(kRecordsPerChunk) as isize {
            let rec = SamplingCircularQueue_isize_12::Peek(scq);
            rt::check!(!rec.is_null(), V8_Fatal, c"rec");
            let _cmp = CmpEQImpl_isize_isize(i, *rec);
            rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<isize>(rec, SamplingCircularQueue_isize_12::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue_isize_12::Remove(scq);
            let _cmp = base_CmpNEImpl_T_T_425_71631::<isize>(rec, SamplingCircularQueue_isize_12::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        rt::check!(SamplingCircularQueue_isize_12::Peek(scq).is_null(), V8_Fatal, c"!scq.Peek()");
        rt::check!(Thread::Start(producer2 as *mut Thread), V8_Fatal, c"producer2.Start()");
        Semaphore::Wait(semaphore);
        for i in 10..10i32.wrapping_add(kRecordsPerChunk) as isize {
            let rec = SamplingCircularQueue_isize_12::Peek(scq);
            rt::check!(!rec.is_null(), V8_Fatal, c"rec");
            let _cmp = CmpEQImpl_isize_isize(i, *rec);
            rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<isize>(rec, SamplingCircularQueue_isize_12::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue_isize_12::Remove(scq);
            let _cmp = base_CmpNEImpl_T_T_425_71631::<isize>(rec, SamplingCircularQueue_isize_12::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        rt::check!(SamplingCircularQueue_isize_12::Peek(scq).is_null(), V8_Fatal, c"!scq.Peek()");
        rt::check!(Thread::Start(producer3 as *mut Thread), V8_Fatal, c"producer3.Start()");
        Semaphore::Wait(semaphore);
        for i in 20..20i32.wrapping_add(kRecordsPerChunk) as isize {
            let rec = SamplingCircularQueue_isize_12::Peek(scq);
            rt::check!(!rec.is_null(), V8_Fatal, c"rec");
            let _cmp = CmpEQImpl_isize_isize(i, *rec);
            rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(i) == static_cast<int64_t>(*rec)");
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<isize>(rec, SamplingCircularQueue_isize_12::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec == reinterpret_cast<Record*>(scq.Peek())");
            SamplingCircularQueue_isize_12::Remove(scq);
            let _cmp = base_CmpNEImpl_T_T_425_71631::<isize>(rec, SamplingCircularQueue_isize_12::Peek(scq));
            rt::check!(_cmp, V8_Fatal, c"rec != reinterpret_cast<Record*>(scq.Peek())");
        }
        rt::check!(SamplingCircularQueue_isize_12::Peek(scq).is_null(), V8_Fatal, c"!scq.Peek()");
    }
}

pub static CircularQueueTest_SamplingCircularQueueMultithreading_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CircularQueueTest_SamplingCircularQueueMultithreading_Test_test_info_() {
    *CircularQueueTest_SamplingCircularQueueMultithreading_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1100);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SamplingCircularQueueMultithreading".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/profiler/circular-queue-unittest.cc".as_ptr(),
                110,
            ),
            unique_ptr_1100::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CircularQueueTest_SamplingCircularQueueMultithreading_Test>,
                >(TestFactoryImpl::<
                    CircularQueueTest_SamplingCircularQueueMultithreading_Test,
                >::internal_new_7a16b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CircularQueueTest_SamplingCircularQueueMultithreading_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
