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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_ThreadIdValidationThread, unique_ptr_c777};
use crate::lib::__vector::vector::vector_ThreadId;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::thread_id::ThreadId;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_ThreadIdValidationThread_0;
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_ThreadId_ref_ThreadId_ref;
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
pub struct ThreadIdValidationThread {
    pub base: Thread,
    pub refs_: *mut vector_ThreadId,
    pub thread_no_: i32,
    pub thread_to_start_: *mut Thread,
    pub semaphore_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIdValidationThread_vtable {
    pub destroy: unsafe fn(*mut ThreadIdValidationThread),
    pub delete: unsafe fn(*mut ThreadIdValidationThread),
    pub Run: unsafe fn(*mut ThreadIdValidationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadIdValidationThread),
    pub Dispatch: unsafe fn(*mut ThreadIdValidationThread),
}

pub static ThreadIdValidationThread_VTABLE: rt::Const<(rt::VTable<ThreadIdValidationThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadIdValidationThread_vtable {
            destroy: ThreadIdValidationThread::dtor,
            delete: |p0| unsafe {
                ThreadIdValidationThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ThreadIdValidationThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ThreadIdValidationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        thread_to_start: *mut Thread,
        refs: *mut vector_ThreadId,
        thread_no: u32,
        semaphore: *mut Semaphore,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadRefValidationThread".as_ptr(), 0));
        (*this).base.vptr = &raw const ThreadIdValidationThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).refs_ = refs;
        (*this).thread_no_ = thread_no as i32;
        (*this).thread_to_start_ = thread_to_start;
        (*this).semaphore_ = semaphore;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let thread_id = ThreadId::Current();
        rt::check!(thread_id.IsValid(), V8_Fatal, c"thread_id.IsValid()");
        for i in 0..(*this).thread_no_ {
            let _cmp =
                CmpNEImpl_ThreadId_ref_ThreadId_ref(*vector_ThreadId::op_index((*this).refs_, i as usize), thread_id);
            rt::check!(_cmp, V8_Fatal, c"(*refs_)[i] != thread_id");
        }
        *vector_ThreadId::op_index((*this).refs_, (*this).thread_no_ as usize) = thread_id;
        if !(*this).thread_to_start_.is_null() {
            rt::check!(Thread::Start((*this).thread_to_start_), V8_Fatal, c"thread_to_start_->Start()");
        }
        Semaphore::Signal((*this).semaphore_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadsTest_ThreadIdValidation_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadsTest_ThreadIdValidation_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadsTest_ThreadIdValidation_Test),
    pub delete: unsafe fn(*mut ThreadsTest_ThreadIdValidation_Test),
    pub SetUp: unsafe fn(*mut ThreadsTest_ThreadIdValidation_Test),
    pub TearDown: unsafe fn(*mut ThreadsTest_ThreadIdValidation_Test),
    pub TestBody: unsafe fn(*mut ThreadsTest_ThreadIdValidation_Test),
    pub Setup: unsafe fn(*mut ThreadsTest_ThreadIdValidation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadsTest_ThreadIdValidation_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadsTest_ThreadIdValidation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadsTest_ThreadIdValidation_Test_vtable {
        destroy: ThreadsTest_ThreadIdValidation_Test::dtor,
        delete: |p0| unsafe {
            ThreadsTest_ThreadIdValidation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadsTest_ThreadIdValidation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadsTest_ThreadIdValidation_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kNThreads: i32 = 100;
        let mut threads: [unique_ptr_ThreadIdValidationThread; 100] = {
            rt::local!(v_1, [unique_ptr_ThreadIdValidationThread; 100]);
            rt::construct_array(v_1 as *mut unique_ptr_ThreadIdValidationThread, 100usize, |e_2| {
                *e_2 = unique_ptr_ThreadIdValidationThread::new_157()
            });
            *v_1
        };
        let _threads = rt::guard(&raw mut threads);
        rt::local!(refs, vector_ThreadId);
        vector_ThreadId::__Cr_ctor_usize_T_653eb(refs, kNThreads as usize, &ThreadId::Invalid());
        let _refs = rt::guard(refs);
        rt::local!(semaphore, Semaphore);
        Semaphore::ctor(semaphore, 0);
        let _semaphore = rt::guard(semaphore);
        let mut i: i32 = 100 - 1;
        while i >= 0 {
            let prev: *mut ThreadIdValidationThread = if i == 100 - 1 {
                std::ptr::null_mut::<ThreadIdValidationThread>()
            } else {
                (*(&raw mut threads as *mut unique_ptr_ThreadIdValidationThread).offset(i.wrapping_add(1) as isize))
                    .get()
            };
            {
                rt::temp!(t_4, unique_ptr_ThreadIdValidationThread);
                *t_4.p() = make_unique_ThreadIdValidationThread_0(prev as *mut Thread, refs, i as u32, semaphore);
                let a_3 = t_4.live();
                unique_ptr_ThreadIdValidationThread::op_assign_unique_ptr_ThreadIdValidationThread_ref(
                    (&raw mut threads as *mut unique_ptr_ThreadIdValidationThread).offset(i as isize),
                    a_3,
                );
            }
            i = i.wrapping_sub(1);
        }
        rt::check!(Thread::Start(threads[0].op_arrow() as *mut Thread), V8_Fatal, c"threads[0]->Start()");
        for _ in 0..kNThreads {
            Semaphore::Wait(semaphore);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ThreadsTest_ThreadIdValidation_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadsTest_ThreadIdValidation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadsTest_ThreadIdValidation_Test_test_info_() {
    *ThreadsTest_ThreadIdValidation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c777);
        string::ctor_0(t_1.p(), c"ThreadsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThreadIdValidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/threads-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/threads-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_c777::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ThreadsTest_ThreadIdValidation_Test>>(TestFactoryImpl::<
                        ThreadsTest_ThreadIdValidation_Test,
                    >::internal_new_cad00(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadsTest_ThreadIdValidation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
