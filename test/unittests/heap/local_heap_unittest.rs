// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-heap-unittest.cc

use crate::include::v8_callbacks::GCType;
use crate::include::v8_isolate::IsolateScope;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrBackgroundThreadForGCEpilogue, UniquePtrBackgroundThread_2, UniquePtrDirectPointerUser,
    UniquePtrLocalHeapTestCurrentBackgroundTest, UniquePtrLocalHeapTestCurrentTest,
    UniquePtrLocalHeapTestGCEpilogueTest, UniquePtrLocalHeapTestInitializeTest,
    UniquePtrLocalHeapTestRootsProviderTest, UniquePtrPersistentHandles, allocator, make_unique, make_unique_4,
};
use crate::lib::optional::{OptionalMoveBaseUnparkedScope, optional_2};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_null, cmp_eq_impl_ptr_2, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::common::globals::{AllocationHint, AllocationType, RELAXED_LOAD, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::collection_barrier::Construct;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint, GCRootsProvider, GCRootsProviderScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::heap::safepoint::IsolateSafepoint;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_f64_i32;
use crate::test_::unittests::copies::lib::memory::make_unique_0_background_thread_for_gc_epilogue;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, invoke_atomic_major_gc};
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
pub struct LocalHeapTestInitializeTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl LocalHeapTestInitializeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        IsolateSafepoint::assert_main_thread_is_only_thread(Heap::safepoint(heap));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalHeapTestInitializeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Initialize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrLocalHeapTestInitializeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalHeapTestInitializeTest>>(
                    TestFactoryImplVtable::<LocalHeapTestInitializeTest>::new_local_heap_test_initialize_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTestInitializeTest {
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
            &raw const LOCAL_HEAP_TEST_INITIALIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        type_info: std::ptr::null(),
        slots: LocalHeapTestInitializeTestVtable {
            destroy: LocalHeapTestInitializeTest::destroy,
            delete: |p0| unsafe {
                LocalHeapTestInitializeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LocalHeapTestInitializeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestCurrentTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl LocalHeapTestCurrentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp = cmp_eq_impl_ptr_2::<LocalHeap>(
            LocalHeap::current(),
            Isolate::main_thread_local_heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        rt::check!(_cmp, v8_fatal, c"LocalHeap::Current() == i_isolate()->main_thread_local_heap()");
        check!(LocalHeap::is_main_thread(LocalHeap::current()), c"LocalHeap::Current()->is_main_thread()");
    }
}

pub static LOCAL_HEAP_TEST_CURRENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_heap_test_current_test_test_info() {
    *LOCAL_HEAP_TEST_CURRENT_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrLocalHeapTestCurrentTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Current".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        29,
                    );
                    t_2.live()
                },
                get_type_id_test_with_isolate_with_internal_isolate_mixin(),
                SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                    c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                    29,
                ),
                SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                    c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                    29,
                ),
                UniquePtrLocalHeapTestCurrentTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<LocalHeapTestCurrentTest>>(
                        TestFactoryImplVtable::<LocalHeapTestCurrentTest>::new_local_heap_test_current_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LocalHeapTestCurrentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const LOCAL_HEAP_TEST_CURRENT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        type_info: std::ptr::null(),
        slots: LocalHeapTestCurrentTestVtable {
            destroy: LocalHeapTestCurrentTest::destroy,
            delete: |p0| unsafe {
                LocalHeapTestCurrentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LocalHeapTestCurrentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread {
    pub base: Thread,
    pub heap: *mut Heap,
}

impl BackgroundThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BACKGROUND_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        check_null!(LocalHeap::try_get_current(), c"(LocalHeap::TryGetCurrent()) == nullptr");
        {
            rt::object!(
                lh = LocalHeap::construct(
                    (*this).heap,
                    ThreadKind::Background,
                    UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                    Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
                )
            );
            let _cmp = cmp_eq_impl_ptr_2::<LocalHeap>(lh, LocalHeap::current());
            rt::check!(_cmp, v8_fatal, c"&lh == LocalHeap::Current()");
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
    type_info: std::ptr::null(),
    slots: BackgroundThreadVtable {
        destroy: BackgroundThread::destroy,
        delete: |p0| unsafe {
            BackgroundThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: BackgroundThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

impl Construct<Heap> for BackgroundThread {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) { BackgroundThread::construct(this, heap) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestCurrentBackgroundTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl LocalHeapTestCurrentBackgroundTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::scoped!(UniquePtrBackgroundThread_2, thread = make_unique_4::<Heap, BackgroundThread>(heap));
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static LOCAL_HEAP_TEST_CURRENT_BACKGROUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_heap_test_current_background_test_test_info() {
    *LOCAL_HEAP_TEST_CURRENT_BACKGROUND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalHeapTestCurrentBackgroundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CurrentBackground".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrLocalHeapTestCurrentBackgroundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalHeapTestCurrentBackgroundTest>>(TestFactoryImplVtable::<LocalHeapTestCurrentBackgroundTest>::new_local_heap_test_current_background_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTestCurrentBackgroundTest {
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
            &raw const LOCAL_HEAP_TEST_CURRENT_BACKGROUND_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: LocalHeapTestCurrentBackgroundTestVtable {
        destroy: LocalHeapTestCurrentBackgroundTest::destroy,
        delete: |p0| unsafe {
            LocalHeapTestCurrentBackgroundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalHeapTestCurrentBackgroundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).was_invoked = false;
        (*this).started = false;
        (*this).stop_requested = false;
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).cv);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConditionVariable::destroy(&raw mut (*this).cv);
        Mutex::destroy(&raw mut (*this).mutex);
    }

    #[inline]
    pub unsafe fn callback(data: *mut rt::c_void) { (*(data as *mut Self)).was_invoked = true; }

    #[inline]
    pub unsafe fn notify_started(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).started = true;
        ConditionVariable::notify_one(&raw mut (*this).cv);
    }

    #[inline]
    pub unsafe fn wait_until_started(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        while !(*this).started {
            ConditionVariable::wait(&raw mut (*this).cv, &raw mut (*this).mutex);
        }
    }

    #[inline]
    pub unsafe fn request_stop(this: *mut Self) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).stop_requested = true;
    }

    #[inline]
    pub unsafe fn stop_requested(this: *mut Self) -> bool {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).stop_requested
    }

    #[inline]
    pub unsafe fn was_invoked(this: *mut Self) -> bool { (*this).was_invoked }
}

impl rt::Destroy for GCEpilogue {
    #[inline(always)]
    unsafe fn destroy(this: *mut GCEpilogue) { GCEpilogue::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThreadForGCEpilogue {
    pub base: Thread,
    pub heap: *mut Heap,
    pub parked: bool,
    pub epilogue: *mut GCEpilogue,
}

impl BackgroundThreadForGCEpilogue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, parked: bool, epilogue: *mut GCEpilogue) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BACKGROUND_THREAD_FOR_GC_EPILOGUE_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).parked = parked;
        (*this).epilogue = epilogue;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            lh = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        rt::scoped!(optional_2<UnparkedScope, OptionalMoveBaseUnparkedScope>, unparked_scope = optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::new());
        if !(*this).parked {
            optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::emplace::<LocalHeap>(
                &raw mut unparked_scope,
                &mut { lh },
            );
        }
        {
            rt::scoped!(optional_2<UnparkedScope, OptionalMoveBaseUnparkedScope>, nested_unparked_scope = optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::new());
            if (*this).parked {
                optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::emplace::<LocalHeap>(
                    &raw mut nested_unparked_scope,
                    &mut { lh },
                );
            }
            LocalHeap::add_gc_epilogue_callback(
                lh,
                Some(GCEpilogue::callback),
                (*this).epilogue as *mut rt::c_void,
                GCCallbacksInSafepoint::ALL,
            );
        }
        GCEpilogue::notify_started((*this).epilogue);
        while !GCEpilogue::stop_requested((*this).epilogue) {
            LocalHeap::safepoint(lh);
        }
        {
            rt::scoped!(optional_2<UnparkedScope, OptionalMoveBaseUnparkedScope>, nested_unparked_scope = optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::new());
            if (*this).parked {
                optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::emplace::<LocalHeap>(
                    &raw mut nested_unparked_scope,
                    &mut { lh },
                );
            }
            LocalHeap::remove_gc_epilogue_callback(lh, Some(GCEpilogue::callback), (*this).epilogue as *mut rt::c_void);
        }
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
        type_info: std::ptr::null(),
        slots: BackgroundThreadForGCEpilogueVtable {
            destroy: BackgroundThreadForGCEpilogue::destroy,
            delete: |p0| unsafe {
                BackgroundThreadForGCEpilogue::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: BackgroundThreadForGCEpilogue::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestGCEpilogueTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl LocalHeapTestGCEpilogueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let lh = Heap::main_thread_local_heap(heap);
        rt::object!(epilogue = array::<GCEpilogue, 3>::construct_gc_epilogue());
        LocalHeap::add_gc_epilogue_callback(
            lh,
            Some(GCEpilogue::callback),
            array::<GCEpilogue, 3>::index(epilogue, 0) as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
        rt::scoped!(
            UniquePtrBackgroundThreadForGCEpilogue,
            thread1 =
                make_unique_0_background_thread_for_gc_epilogue(heap, true, array::<GCEpilogue, 3>::index(epilogue, 1))
        );
        rt::scoped!(
            UniquePtrBackgroundThreadForGCEpilogue,
            thread2 = make_unique_0_background_thread_for_gc_epilogue(
                heap,
                false,
                array::<GCEpilogue, 3>::index(epilogue, 2)
            )
        );
        check!(Thread::start(thread1.arrow() as *mut Thread), c"thread1->Start()");
        check!(Thread::start(thread2.arrow() as *mut Thread), c"thread2->Start()");
        GCEpilogue::wait_until_started(array::<GCEpilogue, 3>::index(epilogue, 1));
        GCEpilogue::wait_until_started(array::<GCEpilogue, 3>::index(epilogue, 2));
        invoke_atomic_major_gc(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        GCEpilogue::request_stop(array::<GCEpilogue, 3>::index(epilogue, 1));
        GCEpilogue::request_stop(array::<GCEpilogue, 3>::index(epilogue, 2));
        Thread::join(thread1.arrow() as *mut Thread);
        Thread::join(thread2.arrow() as *mut Thread);
        LocalHeap::remove_gc_epilogue_callback(
            lh,
            Some(GCEpilogue::callback),
            array::<GCEpilogue, 3>::index(epilogue, 0) as *mut rt::c_void,
        );
        for e in rt::each(array::<GCEpilogue, 3>::begin(epilogue).__i, array::<GCEpilogue, 3>::end(epilogue).__i) {
            check!(GCEpilogue::was_invoked(e), c"e.WasInvoked()");
        }
    }
}

pub static LOCAL_HEAP_TEST_GC_EPILOGUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_heap_test_gc_epilogue_test_test_info() {
    *LOCAL_HEAP_TEST_GC_EPILOGUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalHeapTestGCEpilogueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GCEpilogue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrLocalHeapTestGCEpilogueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalHeapTestGCEpilogueTest>>(
                    TestFactoryImplVtable::<LocalHeapTestGCEpilogueTest>::new_local_heap_test_gc_epilogue_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTestGCEpilogueTest {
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
            &raw const LOCAL_HEAP_TEST_GC_EPILOGUE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        type_info: std::ptr::null(),
        slots: LocalHeapTestGCEpilogueTestVtable {
            destroy: LocalHeapTestGCEpilogueTest::destroy,
            delete: |p0| unsafe {
                LocalHeapTestGCEpilogueTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LocalHeapTestGCEpilogueTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectPointerUser {
    pub base: GCRootsProvider,
    pub array: Tagged<FixedArray>,
}

impl DirectPointerUser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCRootsProvider::destroy(this as *mut GCRootsProvider); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCRootsProvider::new(), array: <Tagged<FixedArray>>::new() };
        this.base.vptr = &raw const DIRECT_POINTER_USER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn array(this: *const Self) -> Tagged<FixedArray> { (*this).array }

    #[inline]
    pub unsafe fn set_array(this: *mut Self, array: Handle<FixedArray>) { (*this).array = array.deref(); }

    #[inline]
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor) {
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StrongRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_object(&raw mut (*this).array.base.base)),
        );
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
        type_info: std::ptr::null(),
        slots: DirectPointerUserVtable {
            destroy: DirectPointerUser::destroy,
            delete: |p0| unsafe {
                DirectPointerUser::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            iterate: DirectPointerUser::iterate,
            gc_epilogue_in_safepoint: |p0, p1| unsafe {
                GCRootsProvider::gc_epilogue_in_safepoint(p0 as *mut GCRootsProvider, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeapTestRootsProviderTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl LocalHeapTestRootsProviderTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _isolate_scope = rt::scoped(IsolateScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let _global_handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let lh = Heap::main_thread_local_heap(Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::scoped!(UniquePtrDirectPointerUser, data = make_unique::<DirectPointerUser>(DirectPointerUser::new()));
        let _roots_provider_scope = rt::scoped(GCRootsProviderScope::new(lh, data.get() as *mut GCRootsProvider));
        {
            let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let mut value = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                factory as *mut FactoryBase<Factory>,
                101.0,
            ));
            let array = cast::<Handle<FixedArray>, Handle<FixedArray>, FixedArray, FixedArray>(
                FactoryBase::<Factory>::new_fixed_array(
                    factory as *mut FactoryBase<Factory>,
                    3,
                    AllocationType::Young,
                    AllocationHint::new(),
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                array.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                2,
                TaggedObject::from_tagged_impl(value.deref().base.base),
                DEFAULT_MODE,
            );
            DirectPointerUser::set_array(data.arrow(), array);
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let mut value = <TaggedArrayBase<FixedArray, Object>>::get_with_relaxed_load_tag(
            DirectPointerUser::array(data.arrow()).arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2,
            RELAXED_LOAD,
        );
        let mut number = cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(value);
        let _cmp = cmp_eq_impl_f64_i32(HeapNumber::value(number.arrow()), 101);
        rt::check!(_cmp, v8_fatal, c"number->value() == 101");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        value = <TaggedArrayBase<FixedArray, Object>>::get_with_relaxed_load_tag(
            DirectPointerUser::array(data.arrow()).arrow() as *const TaggedArrayBase<FixedArray, Object>,
            2,
            RELAXED_LOAD,
        );
        number = cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(value);
        let _cmp = cmp_eq_impl_f64_i32(HeapNumber::value(number.arrow()), 101);
        rt::check!(_cmp, v8_fatal, c"number->value() == 101");
    }
}

pub static LOCAL_HEAP_TEST_ROOTS_PROVIDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_heap_test_roots_provider_test_test_info() {
    *LOCAL_HEAP_TEST_ROOTS_PROVIDER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalHeapTestRootsProviderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RootsProvider".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-heap-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrLocalHeapTestRootsProviderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalHeapTestRootsProviderTest>>(
                    TestFactoryImplVtable::<LocalHeapTestRootsProviderTest>::new_local_heap_test_roots_provider_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHeapTestRootsProviderTest {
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
            &raw const LOCAL_HEAP_TEST_ROOTS_PROVIDER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        type_info: std::ptr::null(),
        slots: LocalHeapTestRootsProviderTestVtable {
            destroy: LocalHeapTestRootsProviderTest::destroy,
            delete: |p0| unsafe {
                LocalHeapTestRootsProviderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LocalHeapTestRootsProviderTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
