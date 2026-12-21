// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/safepoint-unittest.cc

use std::ptr;
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::{
    UniquePtrSafepointTestReachSafepointWithoutLocalHeapsTest, UniquePtrSafepointTestStopParkedThreadsTest,
    UniquePtrSafepointTestStopRunningThreadsTest, allocator, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::common::globals::ThreadKind;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::heap::safepoint::IsolateSafepointScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTestReachSafepointWithoutLocalHeapsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SafepointTestReachSafepointWithoutLocalHeapsTest, base: InternalTestWithIsolate);

impl SafepointTestReachSafepointWithoutLocalHeapsTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let run: bool = {
            rt::object!(scope = IsolateSafepointScope::construct(heap));
            true
        };
        check!(run, c"run");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReachSafepointWithoutLocalHeaps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/safepoint-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 20)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/safepoint-unittest.cc".p(), 20), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/safepoint-unittest.cc".p(), 20), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSafepointTestReachSafepointWithoutLocalHeapsTest>(TestFactoryImpl::<SafepointTestReachSafepointWithoutLocalHeapsTest>::new_safepoint_test_reach_safepoint_without_local_heaps_test())).0).release().cast())
    };
}

impl SafepointTestReachSafepointWithoutLocalHeapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SAFEPOINT_TEST_REACH_SAFEPOINT_WITHOUT_LOCAL_HEAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SafepointTestReachSafepointWithoutLocalHeapsTestVtable {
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
pub struct ParkedThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub mutex: Ptr<Mutex>,
}

rt::derives!(ParkedThread, base: Thread);

impl ParkedThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ParkedThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, mutex: Ptr<Mutex>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(PARKED_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().mutex = mutex;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        if !self.mutex.is_null() {
            let _guard = rt::scoped(MutexGuard::new(self.mutex));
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
    type_info: ptr::null(),
    slots: ParkedThreadVtable {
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
pub struct SafepointTestStopParkedThreadsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SafepointTestStopParkedThreadsTest, base: InternalTestWithIsolate);

impl SafepointTestStopParkedThreadsTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let mut safepoints: i32 = 0;
        let threads: i32 = 10;
        let runs: i32 = 5;
        for _ in 0..runs {
            rt::object!(mutex = Mutex::construct());
            rt::scoped!(
                vector<Ptr<ParkedThread>, allocator<Ptr<ParkedThread>>>,
                threads_2 = vector::<Ptr<ParkedThread>, allocator<Ptr<ParkedThread>>>::new()
            );
            Mutex::lock(mutex.raw());
            for i in 0..threads {
                let thread = rt::operator_new(size_of::<ParkedThread>()).cast::<ParkedThread>();
                thread.construct(heap, if i % 2 == 0 { mutex } else { Ptr::null() });
                check!(thread.start(), c"thread->Start()");
                threads_2.push_back_copy(thread);
            }
            {
                rt::object!(scope = IsolateSafepointScope::construct(heap));
                safepoints = safepoints.wrapping_add(1);
            }
            Mutex::unlock(mutex.raw());
            for thread in rt::values(threads_2.begin_mut().__i, threads_2.end_mut().__i) {
                thread.join();
                if !thread.is_null() {
                    thread.delete();
                }
            }
        }
        check_eq!(safepoints, runs, c"safepoints == kRuns");
    }
}

pub static SAFEPOINT_TEST_STOP_PARKED_THREADS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_safepoint_test_stop_parked_threads_test_test_info() {
    *SAFEPOINT_TEST_STOP_PARKED_THREADS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StopParkedThreads".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/safepoint-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    49,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/safepoint-unittest.cc".p(),
                49,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/safepoint-unittest.cc".p(),
                49,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSafepointTestStopParkedThreadsTest>(
                    TestFactoryImpl::<SafepointTestStopParkedThreadsTest>::new_safepoint_test_stop_parked_threads_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SafepointTestStopParkedThreadsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SAFEPOINT_TEST_STOP_PARKED_THREADS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SafepointTestStopParkedThreadsTestVtable {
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

pub const ITERATIONS: i32 = 10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunningThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub counter: Ptr<atomic<i32, __atomic_base<i32>>>,
}

rt::derives!(RunningThread, base: Thread);

impl RunningThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RunningThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, counter: Ptr<atomic<i32, __atomic_base<i32>>>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(RUNNING_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().counter = counter;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        for i in 0..ITERATIONS {
            self.counter.fetch_add(1, MEMORY_ORDER_SEQ_CST);
            if i % 100 == 0 {
                local_heap.safepoint();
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
    type_info: ptr::null(),
    slots: RunningThreadVtable {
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
pub struct SafepointTestStopRunningThreadsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SafepointTestStopRunningThreadsTest, base: InternalTestWithIsolate);

impl SafepointTestStopRunningThreadsTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let threads: i32 = 10;
        let runs: i32 = 5;
        let safepoints: i32 = 3;
        let mut safepoint_count: i32 = 0;
        for _ in 0..runs {
            let mut counter = atomic::<i32, __atomic_base<i32>>::from_value(0);
            rt::scoped!(
                vector<Ptr<RunningThread>, allocator<Ptr<RunningThread>>>,
                threads_2 = vector::<Ptr<RunningThread>, allocator<Ptr<RunningThread>>>::new()
            );
            for _ in 0..threads {
                let thread = rt::operator_new(size_of::<RunningThread>()).cast::<RunningThread>();
                thread.construct(heap, counter.p());
                check!(thread.start(), c"thread->Start()");
                threads_2.push_back_copy(thread);
            }
            for _ in 0..safepoints {
                rt::object!(scope = IsolateSafepointScope::construct(heap));
                safepoint_count = safepoint_count.wrapping_add(1);
            }
            for thread in rt::values(threads_2.begin_mut().__i, threads_2.end_mut().__i) {
                thread.join();
                if !thread.is_null() {
                    thread.delete();
                }
            }
        }
        check_eq!(safepoint_count, runs * safepoints, c"safepoint_count == kRuns * kSafepoints");
    }
}

pub static SAFEPOINT_TEST_STOP_RUNNING_THREADS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_safepoint_test_stop_running_threads_test_test_info() {
    *SAFEPOINT_TEST_STOP_RUNNING_THREADS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SafepointTest".p(), rt::zeroed!(allocator<i8>))).0), c"StopRunningThreads".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/safepoint-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 108)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/safepoint-unittest.cc".p(), 108), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/safepoint-unittest.cc".p(), 108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSafepointTestStopRunningThreadsTest>(TestFactoryImpl::<SafepointTestStopRunningThreadsTest>::new_safepoint_test_stop_running_threads_test())).0).release().cast())
    };
}

impl SafepointTestStopRunningThreadsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SAFEPOINT_TEST_STOP_RUNNING_THREADS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: SafepointTestStopRunningThreadsTestVtable {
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
