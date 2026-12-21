// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-heap-unittest.cc

use std::ptr;
use crate::include::v8_callbacks::GCType;
use crate::include::v8_isolate::IsolateScope;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrLocalHeapTestCurrentBackgroundTest, UniquePtrLocalHeapTestCurrentTest,
    UniquePtrLocalHeapTestGCEpilogueTest, UniquePtrLocalHeapTestInitializeTest,
    UniquePtrLocalHeapTestRootsProviderTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::OptionalUnparkedScope;
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_null, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::common::globals::{AllocationHint, AllocationType, RELAXED_LOAD, ThreadKind};
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint, GCRootsProvider, GCRootsProviderScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::test_::unittests::copies::lib::memory::{
    make_unique_background_thread, make_unique_background_thread_for_gc_epilogue,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, invoke_atomic_major_gc};
use crate::test_::unittests::test_utils::{
    CountersMode, InternalTestWithIsolate, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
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
pub struct LocalHeapTestInitializeTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHeapTestInitializeTest, base: InternalTestWithIsolate);

impl LocalHeapTestInitializeTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        heap.safepoint().assert_main_thread_is_only_thread();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LocalHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Initialize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    24,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                24,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                24,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLocalHeapTestInitializeTest>(
                    TestFactoryImpl::<LocalHeapTestInitializeTest>::new_local_heap_test_initialize_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LocalHeapTestInitializeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_HEAP_TEST_INITIALIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestInitializeTestVtable {
    pub destroy: unsafe fn(*mut LocalHeapTestInitializeTest),
    pub delete: unsafe fn(*mut LocalHeapTestInitializeTest),
    pub set_up: unsafe fn(*mut LocalHeapTestInitializeTest),
    pub tear_down: unsafe fn(*mut LocalHeapTestInitializeTest),
    pub test_body: unsafe fn(*mut LocalHeapTestInitializeTest),
    pub setup: unsafe fn(*mut LocalHeapTestInitializeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HEAP_TEST_INITIALIZE_TEST_VTABLE: rt::Const<(rt::VTable<LocalHeapTestInitializeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LocalHeapTestInitializeTestVtable {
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
pub struct LocalHeapTestCurrentTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHeapTestCurrentTest, base: InternalTestWithIsolate);

impl LocalHeapTestCurrentTest {
    pub unsafe fn test_body(&self) {
        check_eq!(
            LocalHeap::current(),
            TestWithIsolate::i_isolate(self).main_thread_local_heap(),
            c"LocalHeap::Current() == i_isolate()->main_thread_local_heap()"
        );
        check!(LocalHeap::current().is_main_thread(), c"LocalHeap::Current()->is_main_thread()");
    }
}

pub static LOCAL_HEAP_TEST_CURRENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_heap_test_current_test_test_info() {
    *LOCAL_HEAP_TEST_CURRENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LocalHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Current".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    29,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                29,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                29,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLocalHeapTestCurrentTest>(TestFactoryImpl::<
                    LocalHeapTestCurrentTest,
                >::new_local_heap_test_current_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LocalHeapTestCurrentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_HEAP_TEST_CURRENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestCurrentTestVtable {
    pub destroy: unsafe fn(*mut LocalHeapTestCurrentTest),
    pub delete: unsafe fn(*mut LocalHeapTestCurrentTest),
    pub set_up: unsafe fn(*mut LocalHeapTestCurrentTest),
    pub tear_down: unsafe fn(*mut LocalHeapTestCurrentTest),
    pub test_body: unsafe fn(*mut LocalHeapTestCurrentTest),
    pub setup: unsafe fn(*mut LocalHeapTestCurrentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HEAP_TEST_CURRENT_TEST_VTABLE: rt::Const<(rt::VTable<LocalHeapTestCurrentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LocalHeapTestCurrentTestVtable {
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
pub struct BackgroundThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
}

rt::derives!(BackgroundThread, base: Thread);

impl BackgroundThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BackgroundThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"BackgroundThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(BACKGROUND_THREAD_VTABLE));
        self.m().heap = heap;
    }

    #[inline]
    pub unsafe fn run(&self) {
        check_null!(LocalHeap::try_get_current(), c"(LocalHeap::TryGetCurrent()) == nullptr");
        {
            rt::object!(
                lh = LocalHeap::construct(
                    self.heap,
                    ThreadKind::Background,
                    unique_ptr::from_ptrrtcvoid(Ptr::null()),
                    Stack::get_current_frame_address(
                        rt::zeroed!(PreventNonDefaultParameters),
                        default_current_frame_address!()
                    )
                )
            );
            check_eq!(lh, LocalHeap::current(), c"&lh == LocalHeap::Current()");
        }
        check_null!(LocalHeap::try_get_current(), c"(LocalHeap::TryGetCurrent()) == nullptr");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThreadVtable {
    pub destroy: unsafe fn(*mut BackgroundThread),
    pub delete: unsafe fn(*mut BackgroundThread),
    pub run: unsafe fn(*mut BackgroundThread),
    pub notify_started_and_dispatch: unsafe fn(*mut BackgroundThread),
    pub dispatch: unsafe fn(*mut BackgroundThread),
}

pub static BACKGROUND_THREAD_VTABLE: rt::Const<(rt::VTable<BackgroundThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundThreadVtable {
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
pub struct LocalHeapTestCurrentBackgroundTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHeapTestCurrentBackgroundTest, base: InternalTestWithIsolate);

impl LocalHeapTestCurrentBackgroundTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        rt::scoped!(unique_ptr<BackgroundThread, default_delete<BackgroundThread>>, thread = make_unique_background_thread(heap));
        check!(thread.start(), c"thread->Start()");
        thread.join();
    }
}

pub static LOCAL_HEAP_TEST_CURRENT_BACKGROUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_heap_test_current_background_test_test_info() {
    *LOCAL_HEAP_TEST_CURRENT_BACKGROUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LocalHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CurrentBackground".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    54,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                54,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                54,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLocalHeapTestCurrentBackgroundTest>(
                    TestFactoryImpl::<LocalHeapTestCurrentBackgroundTest>::new_local_heap_test_current_background_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LocalHeapTestCurrentBackgroundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_HEAP_TEST_CURRENT_BACKGROUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestCurrentBackgroundTestVtable {
    pub destroy: unsafe fn(*mut LocalHeapTestCurrentBackgroundTest),
    pub delete: unsafe fn(*mut LocalHeapTestCurrentBackgroundTest),
    pub set_up: unsafe fn(*mut LocalHeapTestCurrentBackgroundTest),
    pub tear_down: unsafe fn(*mut LocalHeapTestCurrentBackgroundTest),
    pub test_body: unsafe fn(*mut LocalHeapTestCurrentBackgroundTest),
    pub setup: unsafe fn(*mut LocalHeapTestCurrentBackgroundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HEAP_TEST_CURRENT_BACKGROUND_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalHeapTestCurrentBackgroundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalHeapTestCurrentBackgroundTestVtable {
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
pub struct GCEpilogue {
    pub was_invoked: bool,
    pub started: bool,
    pub stop_requested: bool,
    pub mutex: Mutex,
    pub cv: ConditionVariable,
}

impl GCEpilogue {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().was_invoked = false;
        self.m().started = false;
        self.m().stop_requested = false;
        self.mutex.construct();
        self.cv.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.cv.destroy();
        self.mutex.destroy();
    }

    #[inline]
    pub unsafe fn callback(data: Ptr<rt::c_void>) { data.cast::<Self>().m().was_invoked = true; }

    pub unsafe fn callback_plain(p0: *mut rt::c_void) { Self::callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn notify_started(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().started = true;
        self.cv.notify_one();
    }

    #[inline]
    pub unsafe fn wait_until_started(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        while !self.started {
            self.cv.wait(self.mutex.p());
        }
    }

    #[inline]
    pub unsafe fn request_stop(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.m().stop_requested = true;
    }

    #[inline]
    pub unsafe fn stop_requested(&self) -> bool {
        let _lock_guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.stop_requested
    }

    #[inline]
    pub unsafe fn was_invoked(&self) -> bool { self.was_invoked }
}

impl rt::Destroy for GCEpilogue {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCEpilogue) { GCEpilogue::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThreadForGCEpilogue {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub parked: bool,
    pub epilogue: Ptr<GCEpilogue>,
}

rt::derives!(BackgroundThreadForGCEpilogue, base: Thread);

impl BackgroundThreadForGCEpilogue {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<BackgroundThreadForGCEpilogueVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>, parked: bool, epilogue: Ptr<GCEpilogue>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"BackgroundThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(BACKGROUND_THREAD_FOR_GC_EPILOGUE_VTABLE));
        self.m().heap = heap;
        self.m().parked = parked;
        self.m().epilogue = epilogue;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            lh = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        rt::scoped!(OptionalUnparkedScope, unparked_scope = OptionalUnparkedScope::new());
        if !self.parked {
            unparked_scope.emplace_with_arg_2::<Ptr<LocalHeap>, Ptr<LocalHeap>>(Ptr::to(&mut { lh }));
        }
        {
            rt::scoped!(OptionalUnparkedScope, nested_unparked_scope = OptionalUnparkedScope::new());
            if self.parked {
                nested_unparked_scope.emplace_with_arg_2::<Ptr<LocalHeap>, Ptr<LocalHeap>>(Ptr::to(&mut { lh }));
            }
            lh.add_gc_epilogue_callback(
                Some(GCEpilogue::callback_plain),
                self.epilogue.cast(),
                GCCallbacksInSafepoint::ALL,
            );
        }
        self.epilogue.notify_started();
        while !self.epilogue.stop_requested() {
            lh.safepoint();
        }
        rt::scoped!(OptionalUnparkedScope, nested_unparked_scope = OptionalUnparkedScope::new());
        if self.parked {
            nested_unparked_scope.emplace_with_arg_2::<Ptr<LocalHeap>, Ptr<LocalHeap>>(Ptr::to(&mut { lh }));
        }
        lh.remove_gc_epilogue_callback(Some(GCEpilogue::callback_plain), self.epilogue.cast());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThreadForGCEpilogueVtable {
    pub destroy: unsafe fn(*mut BackgroundThreadForGCEpilogue),
    pub delete: unsafe fn(*mut BackgroundThreadForGCEpilogue),
    pub run: unsafe fn(*mut BackgroundThreadForGCEpilogue),
    pub notify_started_and_dispatch: unsafe fn(*mut BackgroundThreadForGCEpilogue),
    pub dispatch: unsafe fn(*mut BackgroundThreadForGCEpilogue),
}

pub static BACKGROUND_THREAD_FOR_GC_EPILOGUE_VTABLE: rt::Const<(rt::VTable<BackgroundThreadForGCEpilogueVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BackgroundThreadForGCEpilogueVtable {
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
pub struct LocalHeapTestGCEpilogueTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHeapTestGCEpilogueTest, base: InternalTestWithIsolate);

impl LocalHeapTestGCEpilogueTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let lh = heap.main_thread_local_heap();
        rt::object!(epilogue = array::<GCEpilogue, 3>::construct_gc_epilogue());
        lh.add_gc_epilogue_callback(
            Some(GCEpilogue::callback_plain),
            epilogue.index_mut(0).cast(),
            GCCallbacksInSafepoint::ALL,
        );
        rt::scoped!(unique_ptr<BackgroundThreadForGCEpilogue, default_delete<BackgroundThreadForGCEpilogue>>, thread1 = make_unique_background_thread_for_gc_epilogue(heap, true, epilogue.index_mut(1)));
        rt::scoped!(unique_ptr<BackgroundThreadForGCEpilogue, default_delete<BackgroundThreadForGCEpilogue>>, thread2 = make_unique_background_thread_for_gc_epilogue(heap, false, epilogue.index_mut(2)));
        check!(thread1.start(), c"thread1->Start()");
        check!(thread2.start(), c"thread2->Start()");
        epilogue.index_mut(1).wait_until_started();
        epilogue.index_mut(2).wait_until_started();
        invoke_atomic_major_gc(TestWithIsolate::i_isolate(self));
        epilogue.index_mut(1).request_stop();
        epilogue.index_mut(2).request_stop();
        thread1.join();
        thread2.join();
        lh.remove_gc_epilogue_callback(Some(GCEpilogue::callback_plain), epilogue.index_mut(0).cast());
        for e in rt::each(epilogue.begin_mut().__i, epilogue.end_mut().__i) {
            check!(e.was_invoked(), c"e.WasInvoked()");
        }
    }
}

pub static LOCAL_HEAP_TEST_GC_EPILOGUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_heap_test_gc_epilogue_test_test_info() {
    *LOCAL_HEAP_TEST_GC_EPILOGUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LocalHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GCEpilogue".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    139,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                139,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                139,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLocalHeapTestGCEpilogueTest>(
                    TestFactoryImpl::<LocalHeapTestGCEpilogueTest>::new_local_heap_test_gc_epilogue_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LocalHeapTestGCEpilogueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_HEAP_TEST_GC_EPILOGUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestGCEpilogueTestVtable {
    pub destroy: unsafe fn(*mut LocalHeapTestGCEpilogueTest),
    pub delete: unsafe fn(*mut LocalHeapTestGCEpilogueTest),
    pub set_up: unsafe fn(*mut LocalHeapTestGCEpilogueTest),
    pub tear_down: unsafe fn(*mut LocalHeapTestGCEpilogueTest),
    pub test_body: unsafe fn(*mut LocalHeapTestGCEpilogueTest),
    pub setup: unsafe fn(*mut LocalHeapTestGCEpilogueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HEAP_TEST_GC_EPILOGUE_TEST_VTABLE: rt::Const<(rt::VTable<LocalHeapTestGCEpilogueTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LocalHeapTestGCEpilogueTestVtable {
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
pub struct DirectPointerUser {
    pub base: GCRootsProvider,
    pub array: Tagged<FixedArray>,
}

rt::derives!(DirectPointerUser, base: GCRootsProvider);

impl DirectPointerUser {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DirectPointerUserVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { GCRootsProvider::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCRootsProvider::new(), array: Tagged::new() };
        this.vptr = Ptr::new(rt::table!(DIRECT_POINTER_USER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn array(&self) -> Tagged<FixedArray> { self.array }

    #[inline]
    pub unsafe fn set_array(&self, array: Handle_2<FixedArray>) { self.m().array = array.deref(); }

    #[inline]
    pub unsafe fn iterate(&self, v: Ptr<RootVisitor>) {
        v.dyn_visit_root_pointer(Root::StrongRoots, Ptr::null(), FullObjectSlot::with_object(self.array.base.base.p()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectPointerUserVtable {
    pub destroy: unsafe fn(*mut DirectPointerUser),
    pub delete: unsafe fn(*mut DirectPointerUser),
    pub iterate: unsafe fn(*mut DirectPointerUser, *mut RootVisitor),
    pub gc_epilogue_in_safepoint: unsafe fn(*mut DirectPointerUser, GCType),
}

pub static DIRECT_POINTER_USER_VTABLE: rt::Const<(rt::VTable<DirectPointerUserVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DirectPointerUserVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            iterate: |p0, p1| unsafe { (*p0).iterate(Ptr::new(p1)) },
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                Ptr::new(p0 as *mut GCRootsProvider).gc_epilogue_in_safepoint(p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestRootsProviderTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHeapTestRootsProviderTest, base: InternalTestWithIsolate);

impl LocalHeapTestRootsProviderTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _isolate_scope = rt::scoped(IsolateScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let _global_handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let lh = TestWithIsolate::i_isolate(self).heap_mut().main_thread_local_heap();
        rt::scoped!(unique_ptr<DirectPointerUser, default_delete<DirectPointerUser>>, data = make_unique::<_, unique_ptr<DirectPointerUser, default_delete<DirectPointerUser>>>(DirectPointerUser::new()));
        let _roots_provider_scope = rt::scoped(GCRootsProviderScope::new(lh, data.get().cast()));
        {
            let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
            let mut value = <DirectHandle<HeapNumber>>::from_handle(factory.new_heap_number_young(101.0));
            let array = cast::<FixedArray, FixedArray, _, Handle_2<FixedArray>>(factory.new_fixed_array(
                3,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            array.set_value(2, TaggedObject::from_tagged_impl(value.deref().base.base), DEFAULT_MODE);
            data.set_array(array);
        }
        TestWithIsolate::invoke_minor_gc(self, TestWithIsolate::i_isolate(self));
        let mut value = data.array().get_with_relaxed_load_tag(2, RELAXED_LOAD);
        let mut number = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(value);
        let _cmp = number.value() == 101.0;
        rt::check!(_cmp, v8_fatal, c"number->value() == 101");
        TestWithIsolate::invoke_major_gc(self, TestWithIsolate::i_isolate(self));
        value = data.array().get_with_relaxed_load_tag(2, RELAXED_LOAD);
        number = cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(value);
        let _cmp = number.value() == 101.0;
        rt::check!(_cmp, v8_fatal, c"number->value() == 101");
    }
}

pub static LOCAL_HEAP_TEST_ROOTS_PROVIDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_heap_test_roots_provider_test_test_info() {
    *LOCAL_HEAP_TEST_ROOTS_PROVIDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LocalHeapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RootsProvider".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    178,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                178,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".p(),
                178,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLocalHeapTestRootsProviderTest>(
                    TestFactoryImpl::<LocalHeapTestRootsProviderTest>::new_local_heap_test_roots_provider_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LocalHeapTestRootsProviderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_HEAP_TEST_ROOTS_PROVIDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestRootsProviderTestVtable {
    pub destroy: unsafe fn(*mut LocalHeapTestRootsProviderTest),
    pub delete: unsafe fn(*mut LocalHeapTestRootsProviderTest),
    pub set_up: unsafe fn(*mut LocalHeapTestRootsProviderTest),
    pub tear_down: unsafe fn(*mut LocalHeapTestRootsProviderTest),
    pub test_body: unsafe fn(*mut LocalHeapTestRootsProviderTest),
    pub setup: unsafe fn(*mut LocalHeapTestRootsProviderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HEAP_TEST_ROOTS_PROVIDER_TEST_VTABLE: rt::Const<(rt::VTable<LocalHeapTestRootsProviderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LocalHeapTestRootsProviderTestVtable {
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
