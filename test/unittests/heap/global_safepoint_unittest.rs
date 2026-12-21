// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/global-safepoint-unittest.cc

use std::ptr;
use crate::include::v8_isolate::IsolateScope;
use crate::include::v8_local_handle::HandleScope;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::lib::memory::{UniquePtrGlobalSafepointTestInterruptTest, allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::string;
use crate::lib::vector::VectorInfiniteLooperThread;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::parked_scope::{ParkingSemaphore, ParkingThread};
use crate::src::heap::safepoint::GlobalSafepointScope;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::unittests::copies::lib::memory::make_unique_infinite_looper_thread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_js_shared_memory_with_native_context;
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWithContextWrapper, TestJSSharedMemoryWithNativeContext, TestJSSharedMemoryWithPlatform,
    WithIsolateMixin, WithIsolateScopeMixin,
};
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
pub struct InfiniteLooperThread {
    pub base: ParkingThread,
    pub sema_ready: Ptr<ParkingSemaphore>,
    pub sema_execute_start: Ptr<ParkingSemaphore>,
    pub sema_execute_complete: Ptr<ParkingSemaphore>,
}

rt::derives!(InfiniteLooperThread, base: ParkingThread);

impl InfiniteLooperThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InfiniteLooperThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        sema_ready: Ptr<ParkingSemaphore>,
        sema_execute_start: Ptr<ParkingSemaphore>,
        sema_execute_complete: Ptr<ParkingSemaphore>,
    ) {
        ParkingThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"InfiniteLooperThread".p(), 0)));
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INFINITE_LOOPER_THREAD_VTABLE));
        self.m().sema_ready = sema_ready;
        self.m().sema_execute_start = sema_execute_start;
        self.m().sema_execute_complete = sema_execute_complete;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(isolate_wrapper = IsolateWithContextWrapper::construct());
        let v8_isolate = isolate_wrapper.v8_isolate();
        let _isolate_scope = rt::scoped(IsolateScope::new(v8_isolate));
        let _scope = rt::scoped(HandleScope::new(v8_isolate));
        let source = Ptr::to(&mut String::new_from_utf8(v8_isolate, c"for(;;) {}".p(), NewStringType::Normal, -1))
            .to_local_checked();
        let context = v8_isolate.get_current_context();
        let script = Ptr::to(&mut Script::compile(context, source, Ptr::null())).to_local_checked();
        self.sema_ready.signal();
        self.sema_execute_start.parked_wait_local_isolate(isolate_wrapper.isolate().main_thread_local_isolate());
        use_2!(Use::new(Ptr::to(&mut script.run(context))));
        self.sema_execute_complete.signal();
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
        type_info: ptr::null(),
        slots: InfiniteLooperThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointTestInterruptTest {
    pub base: TestJSSharedMemoryWithNativeContext,
}

rt::derives!(GlobalSafepointTestInterruptTest, base: TestJSSharedMemoryWithNativeContext);

impl GlobalSafepointTestInterruptTest {
    pub unsafe fn test_body(&self) {
        let threads: i32 = 4;
        let i_main_isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        rt::object!(sema_ready = ParkingSemaphore::construct(0));
        rt::object!(sema_execute_start = ParkingSemaphore::construct(0));
        rt::object!(sema_execute_complete = ParkingSemaphore::construct(0));
        rt::scoped!(VectorInfiniteLooperThread, threads_2 = VectorInfiniteLooperThread::new());
        for _ in 0..threads {
            rt::scoped!(unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>, thread = make_unique_infinite_looper_thread(sema_ready, sema_execute_start, sema_execute_complete));
            check!(thread.start(), c"thread->Start()");
            threads_2.push_back(thread.p());
        }
        let local_isolate = i_main_isolate.main_thread_local_isolate();
        for _ in 0..threads {
            sema_ready.parked_wait_local_isolate(local_isolate);
        }
        for _ in 0..threads {
            sema_execute_start.signal();
        }
        {
            // Test that a global safepoint interrupts threads infinitely looping in JS.

            // This wait is a big hack to increase the likelihood that the infinite
            // looper threads will have entered into a steady state of infinitely
            // looping. Otherwise the safepoint may be reached during allocation, such
            // as of FeedbackVectors, and we wouldn't be testing the interrupt check.
            OS::sleep(TimeDelta::from_milliseconds(500));
            rt::object!(global_safepoint = GlobalSafepointScope::construct(i_main_isolate));
            i_main_isolate.global_safepoint().iterate_shared_space_and_client_isolates(|client: Ptr<Isolate>| {
                client.stack_guard().request_terminate_execution();
            });
        }
        for _ in 0..threads {
            sema_execute_complete.parked_wait_local_isolate(local_isolate);
        }
        ParkingThread::parked_join_all_local_isolate(local_isolate, threads_2.p());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GlobalSafepointTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Interrupt".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/global-safepoint-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    64,
                ))
                .0,
            ),
            get_type_id_test_js_shared_memory_with_native_context(),
            SuiteApiResolver::<TestJSSharedMemoryWithNativeContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/global-safepoint-unittest.cc".p(),
                64,
            ),
            SuiteApiResolver::<TestJSSharedMemoryWithNativeContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/global-safepoint-unittest.cc".p(),
                64,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGlobalSafepointTestInterruptTest>(
                    TestFactoryImpl::<GlobalSafepointTestInterruptTest>::new_global_safepoint_test_interrupt_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GlobalSafepointTestInterruptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithNativeContext::construct_test_js_shared_memory_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GLOBAL_SAFEPOINT_TEST_INTERRUPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestJSSharedMemoryWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: GlobalSafepointTestInterruptTestVtable {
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
