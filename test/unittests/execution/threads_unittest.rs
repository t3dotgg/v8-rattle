// Copyright 2008 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/execution/threads-unittest.cc

use crate::lib::memory::{
    UniquePtrThreadIdValidationThread, UniquePtrThreadsTestThreadIdValidationTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorThreadId;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::thread_id::ThreadId;
use crate::test_::unittests::copies::lib::memory::make_unique_0_thread_id_validation_thread;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_thread_id;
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
pub struct ThreadIdValidationThread {
    pub base: Thread,
    pub refs: *mut VectorThreadId,
    pub thread_no: i32,
    pub thread_to_start: *mut Thread,
    pub semaphore: *mut Semaphore,
}

impl ThreadIdValidationThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        thread_to_start: *mut Thread,
        refs: *mut VectorThreadId,
        thread_no: u32,
        semaphore: *mut Semaphore,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadRefValidationThread".as_ptr(), 0));
        (*this).base.vptr = &raw const THREAD_ID_VALIDATION_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).refs = refs;
        (*this).thread_no = thread_no as i32;
        (*this).thread_to_start = thread_to_start;
        (*this).semaphore = semaphore;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let thread_id = ThreadId::current();
        check!(thread_id.is_valid(), c"thread_id.IsValid()");
        for i in 0..(*this).thread_no {
            let _cmp = cmp_ne_impl_thread_id(*VectorThreadId::index((*this).refs, i as usize), thread_id);
            rt::check!(_cmp, v8_fatal, c"(*refs_)[i] != thread_id");
        }
        *VectorThreadId::index((*this).refs, (*this).thread_no as usize) = thread_id;
        if !(*this).thread_to_start.is_null() {
            check!(Thread::start((*this).thread_to_start), c"thread_to_start_->Start()");
        }
        Semaphore::signal((*this).semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIdValidationThreadVtable {
    pub destroy: unsafe fn(*mut ThreadIdValidationThread),
    pub delete: unsafe fn(*mut ThreadIdValidationThread),
    pub run: unsafe fn(*mut ThreadIdValidationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadIdValidationThread),
    pub dispatch: unsafe fn(*mut ThreadIdValidationThread),
}

pub static THREAD_ID_VALIDATION_THREAD_VTABLE: rt::Const<(rt::VTable<ThreadIdValidationThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadIdValidationThreadVtable {
            destroy: ThreadIdValidationThread::destroy,
            delete: |p0| unsafe {
                ThreadIdValidationThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ThreadIdValidationThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadsTestThreadIdValidationTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ThreadsTestThreadIdValidationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n_threads: i32 = 100;
        rt::local!(threads, [UniquePtrThreadIdValidationThread; 100]);
        rt::construct_array(threads as *mut UniquePtrThreadIdValidationThread, rt::len(threads), |e_1| {
            *e_1 = UniquePtrThreadIdValidationThread::new()
        });
        let _threads = rt::guard(threads);
        rt::object!(refs = VectorThreadId::construct_with_x(n_threads as usize, &ThreadId::invalid()));
        rt::object!(semaphore = Semaphore::construct(0));
        let mut i: i32 = 100 - 1;
        while i >= 0 {
            let prev: *mut ThreadIdValidationThread = if i == 100 - 1 {
                std::ptr::null_mut::<ThreadIdValidationThread>()
            } else {
                (*(threads as *mut UniquePtrThreadIdValidationThread).offset(i.wrapping_add(1) as isize)).get()
            };
            UniquePtrThreadIdValidationThread::assign_move::<(), ()>(
                (threads as *mut UniquePtrThreadIdValidationThread).offset(i as isize),
                &mut rt::scoped(make_unique_0_thread_id_validation_thread(
                    prev as *mut Thread,
                    refs,
                    i as u32,
                    semaphore,
                ))
                .0,
            );
            i -= 1;
        }
        check!(Thread::start((*threads)[0].arrow() as *mut Thread), c"threads[0]->Start()");
        for _ in 0..n_threads {
            Semaphore::wait(semaphore);
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadsTestThreadIdValidationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ThreadIdValidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/threads-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/execution/threads-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/threads-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrThreadsTestThreadIdValidationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadsTestThreadIdValidationTest>>(TestFactoryImplVtable::<ThreadsTestThreadIdValidationTest>::new_threads_test_thread_id_validation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadsTestThreadIdValidationTest {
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
            &raw const THREADS_TEST_THREAD_ID_VALIDATION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct ThreadsTestThreadIdValidationTestVtable {
    pub destroy: unsafe fn(*mut ThreadsTestThreadIdValidationTest),
    pub delete: unsafe fn(*mut ThreadsTestThreadIdValidationTest),
    pub set_up: unsafe fn(*mut ThreadsTestThreadIdValidationTest),
    pub tear_down: unsafe fn(*mut ThreadsTestThreadIdValidationTest),
    pub test_body: unsafe fn(*mut ThreadsTestThreadIdValidationTest),
    pub setup: unsafe fn(*mut ThreadsTestThreadIdValidationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADS_TEST_THREAD_ID_VALIDATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadsTestThreadIdValidationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadsTestThreadIdValidationTestVtable {
        destroy: ThreadsTestThreadIdValidationTest::destroy,
        delete: |p0| unsafe {
            ThreadsTestThreadIdValidationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadsTestThreadIdValidationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
