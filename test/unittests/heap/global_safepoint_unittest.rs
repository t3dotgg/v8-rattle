// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/global-safepoint-unittest.cc

use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_0ab1};
use crate::lib::__vector::vector::vector_unique_ptr_InfiniteLooperThread;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::heap::parked_scope::{ParkingSemaphore, ParkingThread};
use crate::src::heap::safepoint::{GlobalSafepoint, GlobalSafepointScope};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_InfiniteLooperThread_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_b574;
use crate::test_::unittests::test_utils::{
    IsolateWithContextWrapper, WithContextMixin, WithInternalIsolateMixin, WithIsolateScopeMixin_d3d0,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_0b05, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfiniteLooperThread {
    pub base: ParkingThread,
    pub sema_ready_: *mut ParkingSemaphore,
    pub sema_execute_start_: *mut ParkingSemaphore,
    pub sema_execute_complete_: *mut ParkingSemaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfiniteLooperThread_vtable {
    pub destroy: unsafe fn(*mut InfiniteLooperThread),
    pub delete: unsafe fn(*mut InfiniteLooperThread),
    pub Run: unsafe fn(*mut InfiniteLooperThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut InfiniteLooperThread),
    pub Dispatch: unsafe fn(*mut InfiniteLooperThread),
}

pub static InfiniteLooperThread_VTABLE: rt::Const<(rt::VTable<InfiniteLooperThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InfiniteLooperThread_vtable {
            destroy: InfiniteLooperThread::dtor,
            delete: |p0| unsafe {
                InfiniteLooperThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: InfiniteLooperThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl InfiniteLooperThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        sema_ready: *mut ParkingSemaphore,
        sema_execute_start: *mut ParkingSemaphore,
        sema_execute_complete: *mut ParkingSemaphore,
    ) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"InfiniteLooperThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = &raw const InfiniteLooperThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_ready_ = sema_ready;
        (*this).sema_execute_start_ = sema_execute_start;
        (*this).sema_execute_complete_ = sema_execute_complete;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(isolate_wrapper, IsolateWithContextWrapper);
        IsolateWithContextWrapper::ctor(isolate_wrapper);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let v8_isolate = IsolateWithContextWrapper::v8_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(v8_isolate));
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let source = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            c"for(;;) {}".as_ptr(),
            new_string_type::kNormal,
            -1,
        ));
        let context = Isolate::GetCurrentContext(v8_isolate);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Semaphore::Signal((*this).sema_ready_ as *mut Semaphore);
        ParkingSemaphore::ParkedWait_LocalIsolate_ptr(
            (*this).sema_execute_start_,
            crate::src::execution::isolate::Isolate::main_thread_local_isolate(IsolateWithContextWrapper::isolate(
                isolate_wrapper,
            )),
        );
        {
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<MaybeLocal<Value>>(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ))];
        }
        Semaphore::Signal((*this).sema_execute_complete_ as *mut Semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointTest_Interrupt_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixin_d3d0>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointTest_Interrupt_Test_vtable {
    pub destroy: unsafe fn(*mut GlobalSafepointTest_Interrupt_Test),
    pub delete: unsafe fn(*mut GlobalSafepointTest_Interrupt_Test),
    pub SetUp: unsafe fn(*mut GlobalSafepointTest_Interrupt_Test),
    pub TearDown: unsafe fn(*mut GlobalSafepointTest_Interrupt_Test),
    pub TestBody: unsafe fn(*mut GlobalSafepointTest_Interrupt_Test),
    pub Setup: unsafe fn(*mut GlobalSafepointTest_Interrupt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GlobalSafepointTest_Interrupt_Test_VTABLE: rt::Const<(
    rt::VTable<GlobalSafepointTest_Interrupt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalSafepointTest_Interrupt_Test_vtable {
        destroy: GlobalSafepointTest_Interrupt_Test::dtor,
        delete: |p0| unsafe {
            GlobalSafepointTest_Interrupt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GlobalSafepointTest_Interrupt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GlobalSafepointTest_Interrupt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixin_d3d0>>::internal_ctor_0fb5c(
            this as *mut WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixin_d3d0>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const GlobalSafepointTest_Interrupt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kThreads: i32 = 4;
        let i_main_isolate = WithIsolateScopeMixin_d3d0::i_isolate(this as *const WithIsolateScopeMixin_d3d0);
        rt::local!(sema_ready, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_ready, 0);
        let _sema_ready = rt::guard(sema_ready);
        rt::local!(sema_execute_start, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_execute_start, 0);
        let _sema_execute_start = rt::guard(sema_execute_start);
        rt::local!(sema_execute_complete, ParkingSemaphore);
        ParkingSemaphore::ctor(sema_execute_complete, 0);
        let _sema_execute_complete = rt::guard(sema_execute_complete);
        let mut threads = vector_unique_ptr_InfiniteLooperThread::new();
        let _threads = rt::guard(&raw mut threads);
        for _ in 0..kThreads {
            let mut thread = make_unique_InfiniteLooperThread_0(sema_ready, sema_execute_start, sema_execute_complete);
            let _thread = rt::guard(&raw mut thread);
            rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
            vector_unique_ptr_InfiniteLooperThread::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
        }
        let local_isolate = crate::src::execution::isolate::Isolate::main_thread_local_isolate(i_main_isolate);
        for _ in 0..kThreads {
            ParkingSemaphore::ParkedWait_LocalIsolate_ptr(sema_ready, local_isolate);
        }
        for _ in 0..kThreads {
            Semaphore::Signal(sema_execute_start as *mut Semaphore);
        }
        {
            // Test that a global safepoint interrupts threads infinitely looping in JS.

            // This wait is a big hack to increase the likelihood that the infinite
            // looper threads will have entered into a steady state of infinitely
            // looping. Otherwise the safepoint may be reached during allocation, such
            // as of FeedbackVectors, and we wouldn't be testing the interrupt check.
            OS::Sleep(TimeDelta::FromMilliseconds(500));
            rt::local!(global_safepoint, GlobalSafepointScope);
            GlobalSafepointScope::ctor(global_safepoint, i_main_isolate);
            let _global_safepoint = rt::guard(global_safepoint);
            GlobalSafepoint::internal_IterateSharedSpaceAndClientIsolates_Lambda_Lambda_206_60187(
                crate::src::execution::isolate::Isolate::global_safepoint(i_main_isolate),
                GlobalSafepointTest_Interrupt_Test_TestBody_Lambda { _empty: 0 },
            );
        }
        for _ in 0..kThreads {
            ParkingSemaphore::ParkedWait_LocalIsolate_ptr(sema_execute_complete, local_isolate);
        }
        ParkingThread::ParkedJoinAll_79e9(local_isolate, &raw const threads);
    }
}

pub static GlobalSafepointTest_Interrupt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GlobalSafepointTest_Interrupt_Test_test_info_() {
    *GlobalSafepointTest_Interrupt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ab1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GlobalSafepointTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Interrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/global-safepoint-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTypeId_b574(),
            SuiteApiResolver_0b05::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/global-safepoint-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver_0b05::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/global-safepoint-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_0ab1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GlobalSafepointTest_Interrupt_Test>>(TestFactoryImpl::<
                    GlobalSafepointTest_Interrupt_Test,
                >::internal_new_f3c98(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GlobalSafepointTest_Interrupt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixin_d3d0>>::internal_dtor_4ca7a(
            this as *mut WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixin_d3d0>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointTest_Interrupt_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl GlobalSafepointTest_Interrupt_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut crate::src::execution::isolate::Isolate) {
        StackGuard::RequestTerminateExecution(crate::src::execution::isolate::Isolate::stack_guard(client));
    }
}
