// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-transition-array-unittest.cc

use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::{
    UniquePtrConcurrentSearchThread_2,
    UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest,
    UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest,
    UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsTest,
    UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest,
    UniquePtrConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest,
    UniquePtrConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest, UniquePtrPersistentHandles, allocator,
    make_unique,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq, check_ge, cmp_eq_impl_tagged_tagged, v8_fatal};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::ThreadKind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{TransitionFlag, TransitionKindFlag};
use crate::src::objects::property_details::{NONE, PropertyConstness, PropertyKind, Representation};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    TestTransitionsAccessor, WithContextMixinVtable,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// Background search thread class
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    // protected instead of private due to having a subclass.
    pub heap: *mut Heap,
    pub background_thread_started: *mut Semaphore,
    pub ph: UniquePtrPersistentHandles,
    pub name: Handle<Name>,
    pub map: Handle<Map>,
    pub result_map: optional<Handle<Map>>,
}

impl ConcurrentSearchThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CONCURRENT_SEARCH_THREAD_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).ph);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        background_thread_started: *mut Semaphore,
        mut ph: UniquePtrPersistentHandles,
        name: Handle<Name>,
        map: Handle<Map>,
        result_map: optional<Handle<Map>>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const CONCURRENT_SEARCH_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).background_thread_started = background_thread_started;
        (*this).ph = UniquePtrPersistentHandles::new_move(&raw mut ph);
        (*this).name = name;
        (*this).map = map;
        (*this).result_map = result_map;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::new_move(&raw mut (*this).ph),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        Semaphore::signal((*this).background_thread_started);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            TransitionsAccessor::search_transition(
                &mut TransitionsAccessor::new(Heap::isolate((*this).heap), (*this).map.deref(), true),
                (*this).name.deref(),
                PropertyKind::Data,
                NONE,
            ),
            if (*this).result_map.to_bool() {
                (*optional::<Handle<Map>>::deref_mut(&raw mut (*this).result_map)).deref()
            } else {
                <Tagged<Map>>::new()
            },
        );
        rt::check!(_cmp, v8_fatal, c"TransitionsAccessor(heap_->isolate(), *map_, true) .SearchTransition(*name_, PropertyKind::kData, NONE) == result_map_ ? **result_map_ : Tagged<Map>()");
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentSearchThread),
    pub delete: unsafe fn(*mut ConcurrentSearchThread),
    pub run: unsafe fn(*mut ConcurrentSearchThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentSearchThread),
    pub dispatch: unsafe fn(*mut ConcurrentSearchThread),
}

pub static CONCURRENT_SEARCH_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentSearchThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentSearchThreadVtable {
            destroy: ConcurrentSearchThread::destroy,
            delete: |p0| unsafe {
                ConcurrentSearchThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentSearchThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

/// Background search thread class that creates the transitions accessor before
/// the main thread modifies the TransitionArray, and searches the transition
/// only after the main thread finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchOnOutdatedAccessorThread {
    pub base: ConcurrentSearchThread,
    pub main_thread_finished: *mut Semaphore,
}

impl ConcurrentSearchOnOutdatedAccessorThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentSearchThread::destroy(this as *mut ConcurrentSearchThread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        background_thread_started: *mut Semaphore,
        main_thread_finished: *mut Semaphore,
        mut ph: UniquePtrPersistentHandles,
        name: Handle<Name>,
        map: Handle<Map>,
        result_map: Handle<Map>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        ConcurrentSearchThread::construct(
            this as *mut ConcurrentSearchThread,
            heap,
            background_thread_started,
            UniquePtrPersistentHandles::new_move(&raw mut ph),
            name,
            map,
            optional::<Handle<Map>>::from_v_ref(result_map),
        );
        (*this).base.base.vptr =
            &raw const CONCURRENT_SEARCH_ON_OUTDATED_ACCESSOR_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).main_thread_finished = main_thread_finished;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).base.heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::new_move(&raw mut (*this).base.ph),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        Semaphore::signal((*this).base.background_thread_started);
        Semaphore::wait((*this).main_thread_finished);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            TransitionsAccessor::search_transition(
                &mut TransitionsAccessor::new(
                    Heap::isolate(ConcurrentSearchThread::heap(this as *mut ConcurrentSearchThread)),
                    (*this).base.map.deref(),
                    true,
                ),
                (*this).base.name.deref(),
                PropertyKind::Data,
                NONE,
            ),
            if (*this).base.result_map.to_bool() {
                (*optional::<Handle<Map>>::deref_mut(&raw mut (*this).base.result_map)).deref()
            } else {
                <Tagged<Map>>::new()
            },
        );
        rt::check!(_cmp, v8_fatal, c"TransitionsAccessor(heap()->isolate(), *map_, true) .SearchTransition(*name_, PropertyKind::kData, NONE) == result_map_ ? **result_map_ : Tagged<Map>()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchOnOutdatedAccessorThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
    pub delete: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
    pub run: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
    pub dispatch: unsafe fn(*mut ConcurrentSearchOnOutdatedAccessorThread),
}

pub static CONCURRENT_SEARCH_ON_OUTDATED_ACCESSOR_THREAD_VTABLE: rt::Const<(
    rt::VTable<ConcurrentSearchOnOutdatedAccessorThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentSearchOnOutdatedAccessorThreadVtable {
        destroy: ConcurrentSearchOnOutdatedAccessorThread::destroy,
        delete: |p0| unsafe {
            ConcurrentSearchOnOutdatedAccessorThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ConcurrentSearchOnOutdatedAccessorThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

/// Search on the main thread and in the background thread at the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let name = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"name".as_ptr());
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name' to map1.
        let map0 = Map::create(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0);
        let map1 = Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked();
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name), DirectHandle::<Map>::from_handle(map1), TransitionKindFlag::PROPERTY_TRANSITION);
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let persistent_name =
            Handle::<Name>::from_handle::<String>(PersistentHandles::new_handle_handle::<String>(ph.arrow(), name));
        let persistent_map0 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map0);
        let persistent_result_map1 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::construct(
            p,
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            background_thread_started,
            UniquePtrPersistentHandles::new_move(&raw mut ph),
            persistent_name,
            persistent_map0,
            optional::<Handle<Map>>::from_v_ref(persistent_result_map1),
        );
        rt::scoped!(UniquePtrConcurrentSearchThread_2, thread = UniquePtrConcurrentSearchThread_2::with_p(p));
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(background_thread_started);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map1.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name, kind, attributes) .ToHandleChecked()");
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentTransitionArrayTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"FullFieldTransitions_OnlySearch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest>>(TestFactoryImplVtable::<ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest>::new_concurrent_transition_array_test_full_field_transitions_only_search_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_ONLY_SEARCH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Search on the main thread and in the background thread at the same time.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest),
    pub set_up: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest),
    pub tear_down: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest),
    pub test_body: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest),
    pub setup: unsafe fn(
        *mut ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_ONLY_SEARCH_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTestVtable {
        destroy: ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest::destroy,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Search and insert on the main thread, while the background thread searches at
/// the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let name1 = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"name1".as_ptr());
        let name2 = DirectHandle::<String>::from_handle(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"name2".as_ptr(),
        ));
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::create(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0);
        let map1 = Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name1), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked();
        let map2 = DirectHandle::<Map>::from_handle(Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name2), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked());
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name1), DirectHandle::<Map>::from_handle(map1), TransitionKindFlag::PROPERTY_TRANSITION);
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let persistent_name1 =
            Handle::<Name>::from_handle::<String>(PersistentHandles::new_handle_handle::<String>(ph.arrow(), name1));
        let persistent_map0 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map0);
        let persistent_result_map1 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::construct(
            p,
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            background_thread_started,
            UniquePtrPersistentHandles::new_move(&raw mut ph),
            persistent_name1,
            persistent_map0,
            optional::<Handle<Map>>::from_v_ref(persistent_result_map1),
        );
        rt::scoped!(UniquePtrConcurrentSearchThread_2, thread = UniquePtrConcurrentSearchThread_2::with_p(p));
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(background_thread_started);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map1.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name1.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name2), map2, TransitionKindFlag::PROPERTY_TRANSITION);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map2.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name2.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_full_field_transitions_test_test_info() {
    *CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentTransitionArrayTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"FullFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentTransitionArrayTestFullFieldTransitionsTest>>(TestFactoryImplVtable::<ConcurrentTransitionArrayTestFullFieldTransitionsTest>::new_concurrent_transition_array_test_full_field_transitions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Search and insert on the main thread, while the background thread searches at
        // the same time.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsTest),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsTest),
    pub set_up: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsTest),
    pub tear_down: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsTest),
    pub test_body: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsTest),
    pub setup:
        unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTestFullFieldTransitionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTestFullFieldTransitionsTestVtable {
        destroy: ConcurrentTransitionArrayTestFullFieldTransitionsTest::destroy,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTestFullFieldTransitionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentTransitionArrayTestFullFieldTransitionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Search and insert on the main thread which changes the encoding from WeakRef
/// to FullTransitionArray, while the background thread searches at the same
/// time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let name1 = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"name1".as_ptr());
        let name2 = DirectHandle::<String>::from_handle(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"name2".as_ptr(),
        ));
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a simple transition array with transition 'name1' to map1.
        let map0 = Map::create(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0);
        let map1 = Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name1), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked();
        let map2 = DirectHandle::<Map>::from_handle(Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name2), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked());
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name1), DirectHandle::<Map>::from_handle(map1), TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION);
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check!(TestTransitionsAccessor::is_weak_ref_encoding(&raw mut transitions), c"transitions.IsWeakRefEncoding()");
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let persistent_name1 =
            Handle::<Name>::from_handle::<String>(PersistentHandles::new_handle_handle::<String>(ph.arrow(), name1));
        let persistent_map0 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map0);
        let persistent_result_map1 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::construct(
            p,
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            background_thread_started,
            UniquePtrPersistentHandles::new_move(&raw mut ph),
            persistent_name1,
            persistent_map0,
            optional::<Handle<Map>>::from_v_ref(persistent_result_map1),
        );
        rt::scoped!(UniquePtrConcurrentSearchThread_2, thread = UniquePtrConcurrentSearchThread_2::with_p(p));
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(background_thread_started);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map1.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name1.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name2), map2, TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION);
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map2.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name2.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_WEAK_REF_TO_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_weak_ref_to_full_field_transitions_test_test_info() {
    *CONCURRENT_TRANSITION_ARRAY_TEST_WEAK_REF_TO_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentTransitionArrayTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"WeakRefToFullFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest>>(TestFactoryImplVtable::<ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest>::new_concurrent_transition_array_test_weak_ref_to_full_field_transitions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_TRANSITION_ARRAY_TEST_WEAK_REF_TO_FULL_FIELD_TRANSITIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Search and insert on the main thread which changes the encoding from WeakRef
        // to FullTransitionArray, while the background thread searches at the same
        // time.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest),
    pub set_up: unsafe fn(*mut ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest),
    pub tear_down: unsafe fn(*mut ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest),
    pub test_body: unsafe fn(*mut ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest),
    pub setup: unsafe fn(
        *mut ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_WEAK_REF_TO_FULL_FIELD_TRANSITIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTestVtable {
        destroy: ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest::destroy,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Search and insert on the main thread, while the background thread searches at
/// the same time. In this case, we have a FullTransitionArray with enough slack
/// when we are concurrently writing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let name1 = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"name1".as_ptr());
        let name2 = DirectHandle::<String>::from_handle(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"name2".as_ptr(),
        ));
        let name3 = DirectHandle::<String>::from_handle(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"name3".as_ptr(),
        ));
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::create(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0);
        let map1 = Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name1), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked();
        let map2 = DirectHandle::<Map>::from_handle(Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name2), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked());
        let map3 = DirectHandle::<Map>::from_handle(Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name3), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked());
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name1), DirectHandle::<Map>::from_handle(map1), TransitionKindFlag::PROPERTY_TRANSITION);
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name2), map2, TransitionKindFlag::PROPERTY_TRANSITION);
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let persistent_name1 =
            Handle::<Name>::from_handle::<String>(PersistentHandles::new_handle_handle::<String>(ph.arrow(), name1));
        let persistent_map0 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map0);
        let persistent_result_map1 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::construct(
            p,
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            background_thread_started,
            UniquePtrPersistentHandles::new_move(&raw mut ph),
            persistent_name1,
            persistent_map0,
            optional::<Handle<Map>>::from_v_ref(persistent_result_map1),
        );
        rt::scoped!(UniquePtrConcurrentSearchThread_2, thread = UniquePtrConcurrentSearchThread_2::with_p(p));
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(background_thread_started);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map1.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name1.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map2.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name2.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        // Check that we have enough slack for the 3rd insertion into the
        // TransitionArray.
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check_ge!(TestTransitionsAccessor::capacity(&raw mut transitions), 3, c"transitions.Capacity() >= 3");
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name3), map3, TransitionKindFlag::PROPERTY_TRANSITION);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map3.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name3.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map3 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name3, kind, attributes) .ToHandleChecked()");
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_WITH_SLACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_full_field_transitions_with_slack_test_test_info() {
    *CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_WITH_SLACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentTransitionArrayTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"FullFieldTransitions_withSlack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                261,
            ),
            UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest>>(TestFactoryImplVtable::<ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest>::new_concurrent_transition_array_test_full_field_transitions_with_slack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_WITH_SLACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Search and insert on the main thread, while the background thread searches at
        // the same time. In this case, we have a FullTransitionArray with enough slack
        // when we are concurrently writing.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest),
    pub set_up: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest),
    pub tear_down: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest),
    pub test_body: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest),
    pub setup: unsafe fn(
        *mut ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_WITH_SLACK_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTestVtable {
        destroy: ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest::destroy,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Search and insert on the main thread which changes the encoding from
/// kUninitialized to FullTransitionArray, while the background thread searches
/// at the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let name1 = DirectHandle::<String>::from_handle(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"name1".as_ptr(),
        ));
        let name2 = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"name2".as_ptr());
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::create(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0);
        let map1 = DirectHandle::<Map>::from_handle(Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name1), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked());
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check!(
            TestTransitionsAccessor::is_uninitialized_encoding(&raw mut transitions),
            c"transitions.IsUninitializedEncoding()"
        );
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let persistent_name2 =
            Handle::<Name>::from_handle::<String>(PersistentHandles::new_handle_handle::<String>(ph.arrow(), name2));
        let persistent_map0 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map0);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        // Background thread will search for name2, guaranteed to *not* be on the map.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()) as *mut ConcurrentSearchThread;
        ConcurrentSearchThread::construct(
            p,
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            background_thread_started,
            UniquePtrPersistentHandles::new_move(&raw mut ph),
            persistent_name2,
            persistent_map0,
            optional::<Handle<Map>>::from_nullopt_t(NULLOPT),
        );
        rt::scoped!(UniquePtrConcurrentSearchThread_2, thread = UniquePtrConcurrentSearchThread_2::with_p(p));
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(background_thread_started);
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name1), map1, TransitionKindFlag::PROPERTY_TRANSITION);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map1.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name1.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_UNINITIALIZED_TO_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_uninitialized_to_full_field_transitions_test_test_info() {
    *CONCURRENT_TRANSITION_ARRAY_TEST_UNINITIALIZED_TO_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentTransitionArrayTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"UninitializedToFullFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    336,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                336,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                336,
            ),
            UniquePtrConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest>>(TestFactoryImplVtable::<ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest>::new_concurrent_transition_array_test_uninitialized_to_full_field_transitions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_TRANSITION_ARRAY_TEST_UNINITIALIZED_TO_FULL_FIELD_TRANSITIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Search and insert on the main thread which changes the encoding from
        // kUninitialized to FullTransitionArray, while the background thread searches
        // at the same time.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest),
    pub set_up: unsafe fn(*mut ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest),
    pub tear_down: unsafe fn(*mut ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest),
    pub test_body: unsafe fn(*mut ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest),
    pub setup: unsafe fn(
        *mut ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_UNINITIALIZED_TO_FULL_FIELD_TRANSITIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTestVtable {
        destroy: ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest::destroy,
        delete: |p0| unsafe {
            ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// In this test the background search will hold a pointer to an old transition
/// array with no slack, while the main thread will try to insert a value into
/// it. This makes it so that the main thread will create a new array, and the
/// background thread will have a pointer to the old one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let name1 = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"name1".as_ptr());
        let name2 = DirectHandle::<String>::from_handle(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::make_string(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"name2".as_ptr(),
        ));
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::create(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0);
        let map1 = Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name1), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked();
        let map2 = DirectHandle::<Map>::from_handle(Map::copy_with_field(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name2), FieldType::any_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), attributes, PropertyConstness::Mutable, Representation::tagged(), TransitionFlag::OMIT_TRANSITION).to_handle_checked());
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_handle_string(name1), DirectHandle::<Map>::from_handle(map1), TransitionKindFlag::PROPERTY_TRANSITION);
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let persistent_name1 =
            Handle::<Name>::from_handle::<String>(PersistentHandles::new_handle_handle::<String>(ph.arrow(), name1));
        let persistent_map0 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map0);
        let persistent_result_map1 = PersistentHandles::new_handle_handle::<Map>(ph.arrow(), map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        rt::object!(main_thread_finished = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchOnOutdatedAccessorThread>())
            as *mut ConcurrentSearchOnOutdatedAccessorThread;
        ConcurrentSearchOnOutdatedAccessorThread::construct(
            p,
            Isolate::heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            background_thread_started,
            main_thread_finished,
            UniquePtrPersistentHandles::new_move(&raw mut ph),
            persistent_name1,
            persistent_map0,
            persistent_result_map1,
        );
        rt::scoped!(
            UniquePtrConcurrentSearchThread_2,
            thread = UniquePtrConcurrentSearchThread_2::with_p(p as *mut ConcurrentSearchThread)
        );
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(background_thread_started);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map1.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name1.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        // Check that we do not have enough slack for the 2nd insertion into the
        // TransitionArray.
        let mut transitions = TestTransitionsAccessor::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0));
        check_eq!(TestTransitionsAccessor::capacity(&raw mut transitions), 1, c"transitions.Capacity() == 1");
        TransitionsAccessor::insert(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), DirectHandle::<Name>::from_direct_handle(name2), map2, TransitionKindFlag::PROPERTY_TRANSITION);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map2.deref(), TransitionsAccessor::search_transition_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Map>::from_handle(map0), <Tagged<Name>>::from_tagged::<String>(name2.deref()), kind, attributes).to_handle_checked().deref());
        rt::check!(_cmp, v8_fatal, c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        Semaphore::signal(main_thread_finished);
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_BACKGROUND_SEARCH_OLD_POINTER_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_full_field_transitions_background_search_old_pointer_test_test_info()
 {
    *CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_BACKGROUND_SEARCH_OLD_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentTransitionArrayTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"FullFieldTransitions_BackgroundSearchOldPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest,
                    >::new_concurrent_transition_array_test_full_field_transitions_background_search_old_pointer_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_BACKGROUND_SEARCH_OLD_POINTER_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // In this test the background search will hold a pointer to an old transition
        // array with no slack, while the main thread will try to insert a value into
        // it. This makes it so that the main thread will create a new array, and the
        // background thread will have a pointer to the old one.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest),
    pub delete: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest),
    pub set_up: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest),
    pub tear_down: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest),
    pub test_body: unsafe fn(*mut ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest),
    pub setup: unsafe fn(
        *mut ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_BACKGROUND_SEARCH_OLD_POINTER_TEST_VTABLE:
    rt::Const<(rt::VTable<ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTestVtable {
            destroy: ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest::destroy,
            delete: |p0| unsafe {
                ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
