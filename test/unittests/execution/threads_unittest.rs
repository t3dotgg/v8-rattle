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
    Delete, UniquePtrThreadsTestThreadIdValidationTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::thread_id::ThreadId;
use crate::test_::unittests::copies::lib::memory::make_unique_0_thread_id_validation_thread;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_thread_id;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIdValidationThread {
    pub base: Thread,
    pub refs: *mut vector<ThreadId, allocator<ThreadId>>,
    pub thread_no: i32,
    pub thread_to_start: *mut Thread,
    pub semaphore: *mut Semaphore,
}

impl ThreadIdValidationThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ThreadIdValidationThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

rt::forward!(ThreadIdValidationThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ThreadIdValidationThread {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        thread_to_start: *mut Thread,
        refs: *mut vector<ThreadId, allocator<ThreadId>>,
        thread_no: u32,
        semaphore: *mut Semaphore,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadRefValidationThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(THREAD_ID_VALIDATION_THREAD_VTABLE);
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
            let _cmp = cmp_ne_impl_thread_id(
                *vector::<ThreadId, allocator<ThreadId>>::index_mut((*this).refs, i as usize),
                thread_id,
            );
            rt::check!(_cmp, v8_fatal, c"(*refs_)[i] != thread_id");
        }
        *vector::<ThreadId, allocator<ThreadId>>::index_mut((*this).refs, (*this).thread_no as usize) = thread_id;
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
    pub base: InternalTestWithIsolate,
}

impl ThreadsTestThreadIdValidationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let n_threads: i32 = 100;
        rt::local!(threads, [unique_ptr<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>; 100]);
        rt::construct_array(
            threads as *mut unique_ptr<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>,
            rt::len(threads),
            |e_1| *e_1 = unique_ptr::<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>::new(),
        );
        let _threads = rt::guard(threads);
        rt::scoped!(vector<ThreadId, allocator<ThreadId>>, refs = vector::<ThreadId, allocator<ThreadId>>::with_n_and_x(n_threads as usize, &ThreadId::invalid()));
        rt::object!(semaphore = Semaphore::construct(0));
        let mut i: i32 = 100 - 1;
        while i >= 0 {
            let prev: *mut ThreadIdValidationThread = if i == 100 - 1 {
                std::ptr::null_mut::<ThreadIdValidationThread>()
            } else {
                (*(threads as *mut unique_ptr<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>)
                    .offset(i.wrapping_add(1) as isize))
                .get()
            };
            unique_ptr::<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>::assign_move::<(), (), ()>(
                (threads as *mut unique_ptr<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>)
                    .offset(i as isize),
                &mut rt::scoped(make_unique_0_thread_id_validation_thread(
                    prev as *mut Thread,
                    &raw mut refs,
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ThreadsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ThreadIdValidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/execution/threads-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                71,
            ))
            .0,
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/threads-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/threads-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrThreadsTestThreadIdValidationTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ThreadsTestThreadIdValidationTest>,
                    UniquePtrThreadsTestThreadIdValidationTest,
                >(
                    TestFactoryImpl::<ThreadsTestThreadIdValidationTest>::new_threads_test_thread_id_validation_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ThreadsTestThreadIdValidationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(THREADS_TEST_THREAD_ID_VALIDATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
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
