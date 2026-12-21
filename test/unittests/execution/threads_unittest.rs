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

use std::ptr;
use crate::lib::memory::{UniquePtrThreadsTestThreadIdValidationTest, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::thread_id::ThreadId;
use crate::test_::unittests::copies::lib::memory::make_unique_thread_id_validation_thread;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_thread_id;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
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
pub struct ThreadIdValidationThread {
    pub base: Thread,
    pub refs: Ptr<vector<ThreadId, allocator<ThreadId>>>,
    pub thread_no: i32,
    pub thread_to_start: Ptr<Thread>,
    pub semaphore: Ptr<Semaphore>,
}

rt::derives!(ThreadIdValidationThread, base: Thread);

impl ThreadIdValidationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ThreadIdValidationThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        thread_to_start: Ptr<Thread>,
        refs: Ptr<vector<ThreadId, allocator<ThreadId>>>,
        thread_no: u32,
        semaphore: Ptr<Semaphore>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadRefValidationThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(THREAD_ID_VALIDATION_THREAD_VTABLE));
        self.m().refs = refs;
        self.m().thread_no = thread_no as i32;
        self.m().thread_to_start = thread_to_start;
        self.m().semaphore = semaphore;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let thread_id = ThreadId::current();
        check!(thread_id.is_valid(), c"thread_id.IsValid()");
        for i in 0..self.thread_no {
            let _cmp = cmp_ne_impl_thread_id(*self.refs.index_mut(i as usize), thread_id);
            rt::check!(_cmp, v8_fatal, c"(*refs_)[i] != thread_id");
        }
        *self.refs.index_mut(self.thread_no as usize).m() = thread_id;
        if !self.thread_to_start.is_null() {
            check!(self.thread_to_start.start(), c"thread_to_start_->Start()");
        }
        self.semaphore.signal();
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
        type_info: ptr::null(),
        slots: ThreadIdValidationThreadVtable {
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
pub struct ThreadsTestThreadIdValidationTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(ThreadsTestThreadIdValidationTest, base: InternalTestWithIsolate);

impl ThreadsTestThreadIdValidationTest {
    pub unsafe fn test_body(&self) {
        let n_threads: i32 = 100;
        rt::local!(threads, [unique_ptr<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>; 100]);
        rt::construct_array(
            threads.cast::<unique_ptr<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>>(),
            rt::len(threads),
            |e_1| *e_1.m() = unique_ptr::<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>::new(),
        );
        let _threads = rt::guard(threads);
        rt::scoped!(vector<ThreadId, allocator<ThreadId>>, refs = vector::with_n_and_value_2(n_threads as usize, Ptr::to(&mut ThreadId::invalid())));
        rt::object!(semaphore = Semaphore::construct(0));
        let mut i: i32 = 100 - 1;
        while i >= 0 {
            let prev: Ptr<ThreadIdValidationThread> = if i == 100 - 1 {
                Ptr::null()
            } else {
                threads
                    .cast::<unique_ptr<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>>()
                    .offset(i.wrapping_add(1) as isize)
                    .get()
            };
            threads
                .cast::<unique_ptr<ThreadIdValidationThread, default_delete<ThreadIdValidationThread>>>()
                .offset(i as isize)
                .assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(make_unique_thread_id_validation_thread(
                        prev.cast(),
                        refs.p(),
                        i as u32,
                        semaphore,
                    ))
                    .0,
                ));
            i -= 1;
        }
        check!(threads[0].start(), c"threads[0]->Start()");
        for _ in 0..n_threads {
            semaphore.wait();
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ThreadIdValidation".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/execution/threads-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    71,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/threads-unittest.cc".p(),
                71,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/threads-unittest.cc".p(),
                71,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadsTestThreadIdValidationTest>(
                    TestFactoryImpl::<ThreadsTestThreadIdValidationTest>::new_threads_test_thread_id_validation_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadsTestThreadIdValidationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(THREADS_TEST_THREAD_ID_VALIDATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadsTestThreadIdValidationTestVtable {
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
