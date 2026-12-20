// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/safepoint-unittest.cc

use crate::lib::atomic::{AtomicBaseTrue, AtomicI32, MEMORY_ORDER_SEQ_CST};
use crate::lib::memory::{
    UniquePtrPersistentHandles, UniquePtrSafepointTestReachSafepointWithoutLocalHeapsTest,
    UniquePtrSafepointTestStopParkedThreadsTest, UniquePtrSafepointTestStopRunningThreadsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorParkedThread, VectorRunningThread};
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::common::globals::ThreadKind;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::heap::safepoint::IsolateSafepointScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTestReachSafepointWithoutLocalHeapsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SafepointTestReachSafepointWithoutLocalHeapsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let run: bool = {
            rt::object!(scope = IsolateSafepointScope::construct(heap));
            true
        };
        check!(run, c"run");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSafepointTestReachSafepointWithoutLocalHeapsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SafepointTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReachSafepointWithoutLocalHeaps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrSafepointTestReachSafepointWithoutLocalHeapsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SafepointTestReachSafepointWithoutLocalHeapsTest>>(TestFactoryImplVtable::<SafepointTestReachSafepointWithoutLocalHeapsTest>::new_safepoint_test_reach_safepoint_without_local_heaps_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTestReachSafepointWithoutLocalHeapsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAFEPOINT_TEST_REACH_SAFEPOINT_WITHOUT_LOCAL_HEAPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTestReachSafepointWithoutLocalHeapsTestVtable {
    pub destroy: unsafe fn(*mut SafepointTestReachSafepointWithoutLocalHeapsTest),
    pub delete: unsafe fn(*mut SafepointTestReachSafepointWithoutLocalHeapsTest),
    pub set_up: unsafe fn(*mut SafepointTestReachSafepointWithoutLocalHeapsTest),
    pub tear_down: unsafe fn(*mut SafepointTestReachSafepointWithoutLocalHeapsTest),
    pub test_body: unsafe fn(*mut SafepointTestReachSafepointWithoutLocalHeapsTest),
    pub setup: unsafe fn(*mut SafepointTestReachSafepointWithoutLocalHeapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TEST_REACH_SAFEPOINT_WITHOUT_LOCAL_HEAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTestReachSafepointWithoutLocalHeapsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTestReachSafepointWithoutLocalHeapsTestVtable {
        destroy: SafepointTestReachSafepointWithoutLocalHeapsTest::destroy,
        delete: |p0| unsafe {
            SafepointTestReachSafepointWithoutLocalHeapsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SafepointTestReachSafepointWithoutLocalHeapsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub mutex: *mut Mutex,
}

impl ParkedThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, mutex: *mut Mutex) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const PARKED_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).mutex = mutex;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        if !(*this).mutex.is_null() {
            let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).mutex));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedThreadVtable {
    pub destroy: unsafe fn(*mut ParkedThread),
    pub delete: unsafe fn(*mut ParkedThread),
    pub run: unsafe fn(*mut ParkedThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ParkedThread),
    pub dispatch: unsafe fn(*mut ParkedThread),
}

pub static PARKED_THREAD_VTABLE: rt::Const<(rt::VTable<ParkedThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParkedThreadVtable {
        destroy: ParkedThread::destroy,
        delete: |p0| unsafe {
            ParkedThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ParkedThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTestStopParkedThreadsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SafepointTestStopParkedThreadsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let mut safepoints: i32 = 0;
        let threads: i32 = 10;
        let runs: i32 = 5;
        for _ in 0..runs {
            rt::object!(mutex = Mutex::construct());
            rt::scoped!(VectorParkedThread, threads_2 = VectorParkedThread::new());
            Mutex::lock(mutex);
            for i in 0..threads {
                let thread = rt::operator_new(size_of::<ParkedThread>()) as *mut ParkedThread;
                ParkedThread::construct(thread, heap, if i % 2 == 0 { mutex } else { std::ptr::null_mut::<Mutex>() });
                check!(Thread::start(thread as *mut Thread), c"thread->Start()");
                VectorParkedThread::push_back(&raw mut threads_2, thread);
            }
            {
                rt::object!(scope = IsolateSafepointScope::construct(heap));
                safepoints = safepoints.wrapping_add(1);
            }
            Mutex::unlock(mutex);
            for thread in rt::values(
                VectorParkedThread::begin(&raw mut threads_2).__i,
                VectorParkedThread::end(&raw mut threads_2).__i,
            ) {
                Thread::join(thread as *mut Thread);
                if !thread.is_null() {
                    ((**(thread as *const *const ParkedThreadVtable)).delete)(thread);
                }
            }
        }
        check_eq!(safepoints, runs, c"safepoints == kRuns");
    }
}

pub static SAFEPOINT_TEST_STOP_PARKED_THREADS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_safepoint_test_stop_parked_threads_test_test_info() {
    *SAFEPOINT_TEST_STOP_PARKED_THREADS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSafepointTestStopParkedThreadsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SafepointTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StopParkedThreads".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrSafepointTestStopParkedThreadsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SafepointTestStopParkedThreadsTest>>(TestFactoryImplVtable::<SafepointTestStopParkedThreadsTest>::new_safepoint_test_stop_parked_threads_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTestStopParkedThreadsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAFEPOINT_TEST_STOP_PARKED_THREADS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTestStopParkedThreadsTestVtable {
    pub destroy: unsafe fn(*mut SafepointTestStopParkedThreadsTest),
    pub delete: unsafe fn(*mut SafepointTestStopParkedThreadsTest),
    pub set_up: unsafe fn(*mut SafepointTestStopParkedThreadsTest),
    pub tear_down: unsafe fn(*mut SafepointTestStopParkedThreadsTest),
    pub test_body: unsafe fn(*mut SafepointTestStopParkedThreadsTest),
    pub setup: unsafe fn(*mut SafepointTestStopParkedThreadsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TEST_STOP_PARKED_THREADS_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTestStopParkedThreadsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTestStopParkedThreadsTestVtable {
        destroy: SafepointTestStopParkedThreadsTest::destroy,
        delete: |p0| unsafe {
            SafepointTestStopParkedThreadsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SafepointTestStopParkedThreadsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const ITERATIONS: i32 = 10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunningThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub counter: *mut AtomicI32,
}

impl RunningThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, counter: *mut AtomicI32) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const RUNNING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).counter = counter;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        for i in 0..ITERATIONS {
            AtomicBaseTrue::<i32>::fetch_add((*this).counter as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_SEQ_CST);
            if i % 100 == 0 {
                LocalHeap::safepoint(local_heap);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunningThreadVtable {
    pub destroy: unsafe fn(*mut RunningThread),
    pub delete: unsafe fn(*mut RunningThread),
    pub run: unsafe fn(*mut RunningThread),
    pub notify_started_and_dispatch: unsafe fn(*mut RunningThread),
    pub dispatch: unsafe fn(*mut RunningThread),
}

pub static RUNNING_THREAD_VTABLE: rt::Const<(rt::VTable<RunningThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunningThreadVtable {
        destroy: RunningThread::destroy,
        delete: |p0| unsafe {
            RunningThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: RunningThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTestStopRunningThreadsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SafepointTestStopRunningThreadsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let threads: i32 = 10;
        let runs: i32 = 5;
        let safepoints: i32 = 3;
        let mut safepoint_count: i32 = 0;
        for _ in 0..runs {
            let mut counter = AtomicI32::from_d(0);
            rt::scoped!(VectorRunningThread, threads_2 = VectorRunningThread::new());
            for _ in 0..threads {
                let thread = rt::operator_new(size_of::<RunningThread>()) as *mut RunningThread;
                RunningThread::construct(thread, heap, &raw mut counter);
                check!(Thread::start(thread as *mut Thread), c"thread->Start()");
                VectorRunningThread::push_back(&raw mut threads_2, thread);
            }
            for _ in 0..safepoints {
                rt::object!(scope = IsolateSafepointScope::construct(heap));
                safepoint_count = safepoint_count.wrapping_add(1);
            }
            for thread in rt::values(
                VectorRunningThread::begin(&raw mut threads_2).__i,
                VectorRunningThread::end(&raw mut threads_2).__i,
            ) {
                Thread::join(thread as *mut Thread);
                if !thread.is_null() {
                    ((**(thread as *const *const RunningThreadVtable)).delete)(thread);
                }
            }
        }
        check_eq!(safepoint_count, runs * safepoints, c"safepoint_count == kRuns * kSafepoints");
    }
}

pub static SAFEPOINT_TEST_STOP_RUNNING_THREADS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_safepoint_test_stop_running_threads_test_test_info() {
    *SAFEPOINT_TEST_STOP_RUNNING_THREADS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSafepointTestStopRunningThreadsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SafepointTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StopRunningThreads".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                108,
            ),
            UniquePtrSafepointTestStopRunningThreadsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SafepointTestStopRunningThreadsTest>>(TestFactoryImplVtable::<SafepointTestStopRunningThreadsTest>::new_safepoint_test_stop_running_threads_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTestStopRunningThreadsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const SAFEPOINT_TEST_STOP_RUNNING_THREADS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTestStopRunningThreadsTestVtable {
    pub destroy: unsafe fn(*mut SafepointTestStopRunningThreadsTest),
    pub delete: unsafe fn(*mut SafepointTestStopRunningThreadsTest),
    pub set_up: unsafe fn(*mut SafepointTestStopRunningThreadsTest),
    pub tear_down: unsafe fn(*mut SafepointTestStopRunningThreadsTest),
    pub test_body: unsafe fn(*mut SafepointTestStopRunningThreadsTest),
    pub setup: unsafe fn(*mut SafepointTestStopRunningThreadsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TEST_STOP_RUNNING_THREADS_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTestStopRunningThreadsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTestStopRunningThreadsTestVtable {
        destroy: SafepointTestStopRunningThreadsTest::destroy,
        delete: |p0| unsafe {
            SafepointTestStopRunningThreadsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SafepointTestStopRunningThreadsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
