// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/global-safepoint-unittest.cc

use crate::include::v8_isolate::{Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::{UniquePtrGlobalSafepointTestInterruptTest, UniquePtrInfiniteLooperThread, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorInfiniteLooperThread;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::heap::heap::Call;
use crate::src::heap::parked_scope::{ParkingSemaphore, ParkingThread};
use crate::src::heap::safepoint::{GlobalSafepoint, GlobalSafepointScope};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::unittests::copies::lib::memory::make_unique_0_infinite_looper_thread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_js_shared_memory_with_native_context;
use crate::test_::unittests::test_utils::{
    IsolateWithContextWrapper, WithInternalIsolateMixinTestJSSharedMemoryWithContext,
    WithIsolateMixinTestJSSharedMemoryWithPlatform, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfiniteLooperThread {
    pub base: ParkingThread,
    pub sema_ready: *mut ParkingSemaphore,
    pub sema_execute_start: *mut ParkingSemaphore,
    pub sema_execute_complete: *mut ParkingSemaphore,
}

impl InfiniteLooperThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParkingThread::destroy(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        sema_ready: *mut ParkingSemaphore,
        sema_execute_start: *mut ParkingSemaphore,
        sema_execute_complete: *mut ParkingSemaphore,
    ) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"InfiniteLooperThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) = &raw const INFINITE_LOOPER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).sema_ready = sema_ready;
        (*this).sema_execute_start = sema_execute_start;
        (*this).sema_execute_complete = sema_execute_complete;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(isolate_wrapper = IsolateWithContextWrapper::construct());
        let v8_isolate = IsolateWithContextWrapper::v8_isolate(isolate_wrapper);
        let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let source = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            v8_isolate,
            c"for(;;) {}".as_ptr(),
            NewStringType::Normal,
            -1,
        ));
        let context = Isolate::get_current_context(v8_isolate);
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Semaphore::signal((*this).sema_ready as *mut Semaphore);
        ParkingSemaphore::parked_wait_local_isolate(
            (*this).sema_execute_start,
            isolate::Isolate::main_thread_local_isolate(IsolateWithContextWrapper::isolate(isolate_wrapper)),
        );
        use_!(Use::new::<MaybeLocal<Value>>(&mut Script::run(Local::<Script>::arrow(&raw const script), context)));
        Semaphore::signal((*this).sema_execute_complete as *mut Semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InfiniteLooperThreadVtable {
    pub destroy: unsafe fn(*mut InfiniteLooperThread),
    pub delete: unsafe fn(*mut InfiniteLooperThread),
    pub run: unsafe fn(*mut InfiniteLooperThread),
    pub notify_started_and_dispatch: unsafe fn(*mut InfiniteLooperThread),
    pub dispatch: unsafe fn(*mut InfiniteLooperThread),
}

pub static INFINITE_LOOPER_THREAD_VTABLE: rt::Const<(rt::VTable<InfiniteLooperThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InfiniteLooperThreadVtable {
            destroy: InfiniteLooperThread::destroy,
            delete: |p0| unsafe {
                InfiniteLooperThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: InfiniteLooperThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointTestInterruptTest {
    pub base: WithInternalIsolateMixinTestJSSharedMemoryWithContext,
}

impl GlobalSafepointTestInterruptTest {
    pub unsafe fn test_body(this: *mut Self) {
        let threads: i32 = 4;
        let i_main_isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        );
        rt::object!(sema_ready = ParkingSemaphore::construct(0));
        rt::object!(sema_execute_start = ParkingSemaphore::construct(0));
        rt::object!(sema_execute_complete = ParkingSemaphore::construct(0));
        rt::scoped!(VectorInfiniteLooperThread, threads_2 = VectorInfiniteLooperThread::new());
        for _ in 0..threads {
            rt::scoped!(
                UniquePtrInfiniteLooperThread,
                thread = make_unique_0_infinite_looper_thread(sema_ready, sema_execute_start, sema_execute_complete)
            );
            check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
            VectorInfiniteLooperThread::push_back_move(&raw mut threads_2, &raw mut thread);
        }
        let local_isolate = isolate::Isolate::main_thread_local_isolate(i_main_isolate);
        for _ in 0..threads {
            ParkingSemaphore::parked_wait_local_isolate(sema_ready, local_isolate);
        }
        for _ in 0..threads {
            Semaphore::signal(sema_execute_start as *mut Semaphore);
        }
        {
            // Test that a global safepoint interrupts threads infinitely looping in JS.

            // This wait is a big hack to increase the likelihood that the infinite
            // looper threads will have entered into a steady state of infinitely
            // looping. Otherwise the safepoint may be reached during allocation, such
            // as of FeedbackVectors, and we wouldn't be testing the interrupt check.
            OS::sleep(TimeDelta::from_milliseconds(500));
            rt::object!(global_safepoint = GlobalSafepointScope::construct(i_main_isolate));
            GlobalSafepoint::iterate_shared_space_and_client_isolates::<GlobalSafepointTestInterruptTestTestBodyClosure>(
                isolate::Isolate::global_safepoint(i_main_isolate),
                GlobalSafepointTestInterruptTestTestBodyClosure { _empty: 0 },
            );
        }
        for _ in 0..threads {
            ParkingSemaphore::parked_wait_local_isolate(sema_execute_complete, local_isolate);
        }
        ParkingThread::parked_join_all_local_isolate::<InfiniteLooperThread>(local_isolate, &raw const threads_2);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGlobalSafepointTestInterruptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GlobalSafepointTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Interrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_js_shared_memory_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestJSSharedMemoryWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-safepoint-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestJSSharedMemoryWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-safepoint-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrGlobalSafepointTestInterruptTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GlobalSafepointTestInterruptTest>>(
                    TestFactoryImplVtable::<GlobalSafepointTestInterruptTest>::new_global_safepoint_test_interrupt_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointTestInterruptTestTestBodyClosure {
    pub _empty: u8,
}

impl GlobalSafepointTestInterruptTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut isolate::Isolate) {
        StackGuard::request_terminate_execution(isolate::Isolate::stack_guard(client));
    }
}

impl GlobalSafepointTestInterruptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::construct(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
        *(this as *mut *const rt::Table) =
            &raw const GLOBAL_SAFEPOINT_TEST_INTERRUPT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestJSSharedMemoryWithContext::destroy(
            this as *mut WithInternalIsolateMixinTestJSSharedMemoryWithContext,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointTestInterruptTestVtable {
    pub destroy: unsafe fn(*mut GlobalSafepointTestInterruptTest),
    pub delete: unsafe fn(*mut GlobalSafepointTestInterruptTest),
    pub set_up: unsafe fn(*mut GlobalSafepointTestInterruptTest),
    pub tear_down: unsafe fn(*mut GlobalSafepointTestInterruptTest),
    pub test_body: unsafe fn(*mut GlobalSafepointTestInterruptTest),
    pub setup: unsafe fn(*mut GlobalSafepointTestInterruptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GLOBAL_SAFEPOINT_TEST_INTERRUPT_TEST_VTABLE: rt::Const<(
    rt::VTable<GlobalSafepointTestInterruptTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalSafepointTestInterruptTestVtable {
        destroy: GlobalSafepointTestInterruptTest::destroy,
        delete: |p0| unsafe {
            GlobalSafepointTestInterruptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GlobalSafepointTestInterruptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for GlobalSafepointTestInterruptTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut isolate::Isolate) {
        GlobalSafepointTestInterruptTestTestBodyClosure::call(this, client)
    }
}
