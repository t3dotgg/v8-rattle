// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/safepoint-unittest.cc

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_066d, unique_ptr_PersistentHandles, unique_ptr_bda1, unique_ptr_e7b2,
};
use crate::lib::__vector::vector::{vector_ParkedThread_ptr, vector_RunningThread_ptr};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::common::globals::thread_kind;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::heap::safepoint::IsolateSafepointScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTest_ReachSafepointWithoutLocalHeaps_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTest_ReachSafepointWithoutLocalHeaps_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTest_ReachSafepointWithoutLocalHeaps_Test),
    pub delete: unsafe fn(*mut SafepointTest_ReachSafepointWithoutLocalHeaps_Test),
    pub SetUp: unsafe fn(*mut SafepointTest_ReachSafepointWithoutLocalHeaps_Test),
    pub TearDown: unsafe fn(*mut SafepointTest_ReachSafepointWithoutLocalHeaps_Test),
    pub TestBody: unsafe fn(*mut SafepointTest_ReachSafepointWithoutLocalHeaps_Test),
    pub Setup:
        unsafe fn(*mut SafepointTest_ReachSafepointWithoutLocalHeaps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTest_ReachSafepointWithoutLocalHeaps_Test_VTABLE: rt::Const<(
    rt::VTable<SafepointTest_ReachSafepointWithoutLocalHeaps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTest_ReachSafepointWithoutLocalHeaps_Test_vtable {
        destroy: SafepointTest_ReachSafepointWithoutLocalHeaps_Test::dtor,
        delete: |p0| unsafe {
            SafepointTest_ReachSafepointWithoutLocalHeaps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SafepointTest_ReachSafepointWithoutLocalHeaps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SafepointTest_ReachSafepointWithoutLocalHeaps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTest_ReachSafepointWithoutLocalHeaps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let run: bool = {
            rt::local!(scope, IsolateSafepointScope);
            IsolateSafepointScope::ctor(scope, heap);
            let _scope = rt::guard(scope);
            true
        };
        rt::check!(run, V8_Fatal, c"run");
    }
}

pub static SafepointTest_ReachSafepointWithoutLocalHeaps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTest_ReachSafepointWithoutLocalHeaps_Test_test_info_() {
    *SafepointTest_ReachSafepointWithoutLocalHeaps_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e7b2);
        string::ctor_0(t_1.p(), c"SafepointTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReachSafepointWithoutLocalHeaps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_e7b2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SafepointTest_ReachSafepointWithoutLocalHeaps_Test>>(
                    TestFactoryImpl::<SafepointTest_ReachSafepointWithoutLocalHeaps_Test>::internal_new_be8de(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTest_ReachSafepointWithoutLocalHeaps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub mutex_: *mut Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedThread_vtable {
    pub destroy: unsafe fn(*mut ParkedThread),
    pub delete: unsafe fn(*mut ParkedThread),
    pub Run: unsafe fn(*mut ParkedThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ParkedThread),
    pub Dispatch: unsafe fn(*mut ParkedThread),
}

pub static ParkedThread_VTABLE: rt::Const<(rt::VTable<ParkedThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParkedThread_vtable {
        destroy: ParkedThread::dtor,
        delete: |p0| unsafe {
            ParkedThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ParkedThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ParkedThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, mutex: *mut Mutex) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const ParkedThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).mutex_ = mutex;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        if !(*this).mutex_.is_null() {
            let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTest_StopParkedThreads_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTest_StopParkedThreads_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTest_StopParkedThreads_Test),
    pub delete: unsafe fn(*mut SafepointTest_StopParkedThreads_Test),
    pub SetUp: unsafe fn(*mut SafepointTest_StopParkedThreads_Test),
    pub TearDown: unsafe fn(*mut SafepointTest_StopParkedThreads_Test),
    pub TestBody: unsafe fn(*mut SafepointTest_StopParkedThreads_Test),
    pub Setup: unsafe fn(*mut SafepointTest_StopParkedThreads_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTest_StopParkedThreads_Test_VTABLE: rt::Const<(
    rt::VTable<SafepointTest_StopParkedThreads_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTest_StopParkedThreads_Test_vtable {
        destroy: SafepointTest_StopParkedThreads_Test::dtor,
        delete: |p0| unsafe {
            SafepointTest_StopParkedThreads_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SafepointTest_StopParkedThreads_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SafepointTest_StopParkedThreads_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTest_StopParkedThreads_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let mut safepoints: i32 = 0;
        let kThreads: i32 = 10;
        let kRuns: i32 = 5;
        for _ in 0..kRuns {
            rt::local!(mutex, Mutex);
            Mutex::ctor(mutex);
            let _mutex = rt::guard(mutex);
            let mut threads = vector_ParkedThread_ptr::new();
            let _threads = rt::guard(&raw mut threads);
            Mutex::Lock(mutex);
            for i in 0..kThreads {
                let thread = rt::operator_new(size_of::<ParkedThread>()) as *mut ParkedThread;
                ParkedThread::ctor(thread, heap, if i % 2 == 0 { mutex } else { std::ptr::null_mut::<Mutex>() });
                rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread->Start()");
                vector_ParkedThread_ptr::__Cr_push_back_T_7444b(&raw mut threads, thread);
            }
            {
                rt::local!(scope, IsolateSafepointScope);
                IsolateSafepointScope::ctor(scope, heap);
                let _scope = rt::guard(scope);
                safepoints = safepoints.wrapping_add(1);
            }
            Mutex::Unlock(mutex);
            for thread in rt::values(
                vector_ParkedThread_ptr::begin(&raw mut threads).__i_,
                vector_ParkedThread_ptr::end(&raw mut threads).__i_,
            ) {
                Thread::Join(thread as *mut Thread);
                if !thread.is_null() {
                    ((**(thread as *const *const ParkedThread_vtable)).delete)(thread);
                }
            }
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(safepoints, kRuns);
        rt::check!(_cmp, V8_Fatal, c"safepoints == kRuns");
    }
}

pub static SafepointTest_StopParkedThreads_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTest_StopParkedThreads_Test_test_info_() {
    *SafepointTest_StopParkedThreads_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_066d);
        string::ctor_0(t_1.p(), c"SafepointTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StopParkedThreads".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                49,
            ),
            unique_ptr_066d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SafepointTest_StopParkedThreads_Test>>(TestFactoryImpl::<
                        SafepointTest_StopParkedThreads_Test,
                    >::internal_new_7546c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTest_StopParkedThreads_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub const kIterations: i32 = 10000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunningThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub counter_: *mut atomic_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunningThread_vtable {
    pub destroy: unsafe fn(*mut RunningThread),
    pub delete: unsafe fn(*mut RunningThread),
    pub Run: unsafe fn(*mut RunningThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut RunningThread),
    pub Dispatch: unsafe fn(*mut RunningThread),
}

pub static RunningThread_VTABLE: rt::Const<(rt::VTable<RunningThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunningThread_vtable {
        destroy: RunningThread::dtor,
        delete: |p0| unsafe {
            RunningThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: RunningThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl RunningThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, counter: *mut atomic_i32) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const RunningThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).counter_ = counter;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        for i in 0..kIterations {
            __Cr___atomic_base_b8bb1::<i32>::fetch_add(
                (*this).counter_ as *mut __Cr___atomic_base_b8bb1<i32>,
                1,
                memory_order_seq_cst,
            );
            if i % 100 == 0 {
                LocalHeap::Safepoint(local_heap);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTest_StopRunningThreads_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTest_StopRunningThreads_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTest_StopRunningThreads_Test),
    pub delete: unsafe fn(*mut SafepointTest_StopRunningThreads_Test),
    pub SetUp: unsafe fn(*mut SafepointTest_StopRunningThreads_Test),
    pub TearDown: unsafe fn(*mut SafepointTest_StopRunningThreads_Test),
    pub TestBody: unsafe fn(*mut SafepointTest_StopRunningThreads_Test),
    pub Setup: unsafe fn(*mut SafepointTest_StopRunningThreads_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTest_StopRunningThreads_Test_VTABLE: rt::Const<(
    rt::VTable<SafepointTest_StopRunningThreads_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTest_StopRunningThreads_Test_vtable {
        destroy: SafepointTest_StopRunningThreads_Test::dtor,
        delete: |p0| unsafe {
            SafepointTest_StopRunningThreads_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SafepointTest_StopRunningThreads_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SafepointTest_StopRunningThreads_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTest_StopRunningThreads_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let kThreads: i32 = 10;
        let kRuns: i32 = 5;
        let kSafepoints: i32 = 3;
        let mut safepoint_count: i32 = 0;
        for _ in 0..kRuns {
            let mut counter = atomic_i32::__Cr_new_T_c444d(0);
            let mut threads = vector_RunningThread_ptr::new();
            let _threads = rt::guard(&raw mut threads);
            for _ in 0..kThreads {
                let thread = rt::operator_new(size_of::<RunningThread>()) as *mut RunningThread;
                RunningThread::ctor(thread, heap, &raw mut counter);
                rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread->Start()");
                vector_RunningThread_ptr::__Cr_push_back_T_7444b(&raw mut threads, thread);
            }
            for _ in 0..kSafepoints {
                rt::local!(scope, IsolateSafepointScope);
                IsolateSafepointScope::ctor(scope, heap);
                let _scope = rt::guard(scope);
                safepoint_count = safepoint_count.wrapping_add(1);
            }
            for thread in rt::values(
                vector_RunningThread_ptr::begin(&raw mut threads).__i_,
                vector_RunningThread_ptr::end(&raw mut threads).__i_,
            ) {
                Thread::Join(thread as *mut Thread);
                if !thread.is_null() {
                    ((**(thread as *const *const RunningThread_vtable)).delete)(thread);
                }
            }
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(safepoint_count, kRuns.wrapping_mul(kSafepoints));
        rt::check!(_cmp, V8_Fatal, c"safepoint_count == kRuns * kSafepoints");
    }
}

pub static SafepointTest_StopRunningThreads_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTest_StopRunningThreads_Test_test_info_() {
    *SafepointTest_StopRunningThreads_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bda1);
        string::ctor_0(t_1.p(), c"SafepointTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StopRunningThreads".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/safepoint-unittest.cc".as_ptr(),
                108,
            ),
            unique_ptr_bda1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SafepointTest_StopRunningThreads_Test>>(TestFactoryImpl::<
                        SafepointTest_StopRunningThreads_Test,
                    >::internal_new_db57a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTest_StopRunningThreads_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
