// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-transition-array-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::memory::{
    UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest,
    UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest,
    UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsTest,
    UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest,
    UniquePtrConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest,
    UniquePtrConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_eq_5, check_ge, cmp_eq_impl_5, v8_fatal};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::ThreadKind;
use crate::src::handles::handles::{DirectHandle, Handle_2};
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
use crate::test_::unittests::test_utils::{TestTransitionsAccessor, TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Background search thread class
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchThread {
    pub base: Thread,
    // protected instead of private due to having a subclass.
    pub heap: Ptr<Heap>,
    pub background_thread_started: Ptr<Semaphore>,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub name: Handle_2<Name>,
    pub map: Handle_2<Map>,
    pub result_map: optional_3<Handle_2<Map>>,
}

rt::derives!(ConcurrentSearchThread, base: Thread);

impl ConcurrentSearchThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentSearchThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_SEARCH_THREAD_VTABLE));
        self.ph.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        background_thread_started: Ptr<Semaphore>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        name: Handle_2<Name>,
        map: Handle_2<Map>,
        result_map: optional_3<Handle_2<Map>>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_SEARCH_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().background_thread_started = background_thread_started;
        self.m().ph = unique_ptr::new_move(ph.p());
        self.m().name = name;
        self.m().map = map;
        self.m().result_map = result_map;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::new_move(self.ph.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        self.background_thread_started.signal();
        let _cmp = cmp_eq_impl_5::<_, Map>(
            Ptr::to(&mut TransitionsAccessor::new(self.heap.isolate(), self.map.deref(), true)).search_transition(
                self.name.deref(),
                PropertyKind::Data,
                NONE,
            ),
            if self.result_map.to_bool() { (*self.result_map.deref_mut_2()).deref() } else { <Tagged<Map>>::new() },
        );
        rt::check!(_cmp, v8_fatal, c"TransitionsAccessor(heap_->isolate(), *map_, true) .SearchTransition(*name_, PropertyKind::kData, NONE) == result_map_ ? **result_map_ : Tagged<Map>()");
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }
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
        type_info: ptr::null(),
        slots: ConcurrentSearchThreadVtable {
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

/// Background search thread class that creates the transitions accessor before
/// the main thread modifies the TransitionArray, and searches the transition
/// only after the main thread finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentSearchOnOutdatedAccessorThread {
    pub base: ConcurrentSearchThread,
    pub main_thread_finished: Ptr<Semaphore>,
}

rt::derives!(ConcurrentSearchOnOutdatedAccessorThread, base: ConcurrentSearchThread);

impl ConcurrentSearchOnOutdatedAccessorThread {
    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentSearchThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        background_thread_started: Ptr<Semaphore>,
        main_thread_finished: Ptr<Semaphore>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        name: Handle_2<Name>,
        map: Handle_2<Map>,
        result_map: Handle_2<Map>,
    ) {
        let _ph = rt::guard(ph.p());
        ConcurrentSearchThread::construct(
            self,
            heap,
            background_thread_started,
            unique_ptr::new_move(ph.p()),
            name,
            map,
            optional_3::from_value_2(result_map),
        );
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_SEARCH_ON_OUTDATED_ACCESSOR_THREAD_VTABLE));
        self.m().main_thread_finished = main_thread_finished;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::new_move(self.ph.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        self.background_thread_started.signal();
        self.main_thread_finished.wait();
        let _cmp =
            cmp_eq_impl_5::<_, Map>(
                Ptr::to(&mut TransitionsAccessor::new(self.heap().isolate(), self.map.deref(), true))
                    .search_transition(self.name.deref(), PropertyKind::Data, NONE),
                if self.result_map.to_bool() { (*self.result_map.deref_mut_2()).deref() } else { <Tagged<Map>>::new() },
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
    type_info: ptr::null(),
    slots: ConcurrentSearchOnOutdatedAccessorThreadVtable {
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

/// Search on the main thread and in the background thread at the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest, base: TestWithContext);

impl ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let name = TestWithIsolate::make_string(self, c"name".p());
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name' to map1.
        let map0 = Map::create(TestWithIsolate::i_isolate(self), 0);
        let map1 = Map::copy_with_field(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name),
            FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
            attributes,
            PropertyConstness::Mutable,
            Representation::tagged(),
            TransitionFlag::OMIT_TRANSITION,
        )
        .to_handle_checked();
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name),
            DirectHandle::from_handle(map1),
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let persistent_name = Handle_2::<Name>::from_handle(ph.new_handle_handle(name));
        let persistent_map0 = ph.new_handle_handle(map0);
        let persistent_result_map1 = ph.new_handle_handle(map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
        p.construct(
            TestWithIsolate::i_isolate(self).heap_mut(),
            background_thread_started,
            unique_ptr::new_move(ph.p()),
            persistent_name,
            persistent_map0,
            optional_3::from_value_2(persistent_result_map1),
        );
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p));
        check!(thread.start(), c"thread->Start()");
        background_thread_started.wait();
        check_eq_5!(map1.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name.deref()), kind, attributes).to_handle_checked().deref(), c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name, kind, attributes) .ToHandleChecked()");
        thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentTransitionArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"FullFieldTransitions_OnlySearch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 95), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest>(TestFactoryImpl::<ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest>::new_concurrent_transition_array_test_full_field_transitions_only_search_test())).0).release().cast())
    };
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_ONLY_SEARCH_TEST_VTABLE));
        // Search on the main thread and in the background thread at the same time.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentTransitionArrayTestFullFieldTransitionsOnlySearchTestVtable {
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

/// Search and insert on the main thread, while the background thread searches at
/// the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentTransitionArrayTestFullFieldTransitionsTest, base: TestWithContext);

impl ConcurrentTransitionArrayTestFullFieldTransitionsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let name1 = TestWithIsolate::make_string(self, c"name1".p());
        let name2 = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"name2".p()));
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::create(TestWithIsolate::i_isolate(self), 0);
        let map1 = Map::copy_with_field(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name1),
            FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
            attributes,
            PropertyConstness::Mutable,
            Representation::tagged(),
            TransitionFlag::OMIT_TRANSITION,
        )
        .to_handle_checked();
        let map2 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(map0),
                DirectHandle::from_direct_handle(name2),
                FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name1),
            DirectHandle::from_handle(map1),
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let persistent_name1 = Handle_2::<Name>::from_handle(ph.new_handle_handle(name1));
        let persistent_map0 = ph.new_handle_handle(map0);
        let persistent_result_map1 = ph.new_handle_handle(map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
        p.construct(
            TestWithIsolate::i_isolate(self).heap_mut(),
            background_thread_started,
            unique_ptr::new_move(ph.p()),
            persistent_name1,
            persistent_map0,
            optional_3::from_value_2(persistent_result_map1),
        );
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p));
        check!(thread.start(), c"thread->Start()");
        background_thread_started.wait();
        check_eq_5!(map1.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name1.deref()), kind, attributes).to_handle_checked().deref(), c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_direct_handle(name2),
            map2,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        check_eq_5!(map2.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name2.deref()), kind, attributes).to_handle_checked().deref(), c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        thread.join();
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_full_field_transitions_test_test_info() {
    *CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentTransitionArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"FullFieldTransitions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 141), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsTest>(TestFactoryImpl::<ConcurrentTransitionArrayTestFullFieldTransitionsTest>::new_concurrent_transition_array_test_full_field_transitions_test())).0).release().cast())
    };
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_TEST_VTABLE));
        // Search and insert on the main thread, while the background thread searches at
        // the same time.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentTransitionArrayTestFullFieldTransitionsTestVtable {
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

/// Search and insert on the main thread which changes the encoding from kWeakRef
/// to FullTransitionArray, while the background thread searches at the same
/// time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest, base: TestWithContext);

impl ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let name1 = TestWithIsolate::make_string(self, c"name1".p());
        let name2 = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"name2".p()));
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a simple transition array with transition 'name1' to map1.
        let map0 = Map::create(TestWithIsolate::i_isolate(self), 0);
        let map1 = Map::copy_with_field(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name1),
            FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
            attributes,
            PropertyConstness::Mutable,
            Representation::tagged(),
            TransitionFlag::OMIT_TRANSITION,
        )
        .to_handle_checked();
        let map2 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(map0),
                DirectHandle::from_direct_handle(name2),
                FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name1),
            DirectHandle::from_handle(map1),
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
        );
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check!(transitions.is_weak_ref_encoding(), c"transitions.IsWeakRefEncoding()");
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let persistent_name1 = Handle_2::<Name>::from_handle(ph.new_handle_handle(name1));
        let persistent_map0 = ph.new_handle_handle(map0);
        let persistent_result_map1 = ph.new_handle_handle(map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
        p.construct(
            TestWithIsolate::i_isolate(self).heap_mut(),
            background_thread_started,
            unique_ptr::new_move(ph.p()),
            persistent_name1,
            persistent_map0,
            optional_3::from_value_2(persistent_result_map1),
        );
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p));
        check!(thread.start(), c"thread->Start()");
        background_thread_started.wait();
        check_eq_5!(map1.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name1.deref()), kind, attributes).to_handle_checked().deref(), c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_direct_handle(name2),
            map2,
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
        );
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        check_eq_5!(map2.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name2.deref()), kind, attributes).to_handle_checked().deref(), c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        thread.join();
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_WEAK_REF_TO_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_weak_ref_to_full_field_transitions_test_test_info() {
    *CONCURRENT_TRANSITION_ARRAY_TEST_WEAK_REF_TO_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentTransitionArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakRefToFullFieldTransitions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 199), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest>(TestFactoryImpl::<ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest>::new_concurrent_transition_array_test_weak_ref_to_full_field_transitions_test())).0).release().cast())
    };
}

impl ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_TRANSITION_ARRAY_TEST_WEAK_REF_TO_FULL_FIELD_TRANSITIONS_TEST_VTABLE));
        // Search and insert on the main thread which changes the encoding from kWeakRef
        // to FullTransitionArray, while the background thread searches at the same
        // time.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentTransitionArrayTestWeakRefToFullFieldTransitionsTestVtable {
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

/// Search and insert on the main thread, while the background thread searches at
/// the same time. In this case, we have a FullTransitionArray with enough slack
/// when we are concurrently writing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest, base: TestWithContext);

impl ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let name1 = TestWithIsolate::make_string(self, c"name1".p());
        let name2 = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"name2".p()));
        let name3 = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"name3".p()));
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::create(TestWithIsolate::i_isolate(self), 0);
        let map1 = Map::copy_with_field(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name1),
            FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
            attributes,
            PropertyConstness::Mutable,
            Representation::tagged(),
            TransitionFlag::OMIT_TRANSITION,
        )
        .to_handle_checked();
        let map2 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(map0),
                DirectHandle::from_direct_handle(name2),
                FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        let map3 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(map0),
                DirectHandle::from_direct_handle(name3),
                FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name1),
            DirectHandle::from_handle(map1),
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_direct_handle(name2),
            map2,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let persistent_name1 = Handle_2::<Name>::from_handle(ph.new_handle_handle(name1));
        let persistent_map0 = ph.new_handle_handle(map0);
        let persistent_result_map1 = ph.new_handle_handle(map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
        p.construct(
            TestWithIsolate::i_isolate(self).heap_mut(),
            background_thread_started,
            unique_ptr::new_move(ph.p()),
            persistent_name1,
            persistent_map0,
            optional_3::from_value_2(persistent_result_map1),
        );
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p));
        check!(thread.start(), c"thread->Start()");
        background_thread_started.wait();
        check_eq_5!(map1.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name1.deref()), kind, attributes).to_handle_checked().deref(), c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        check_eq_5!(map2.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name2.deref()), kind, attributes).to_handle_checked().deref(), c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        // Check that we have enough slack for the 3rd insertion into the
        // TransitionArray.
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check_ge!(transitions.capacity(), 3, c"transitions.Capacity() >= 3");
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_direct_handle(name3),
            map3,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        check_eq_5!(map3.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name3.deref()), kind, attributes).to_handle_checked().deref(), c"*map3 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name3, kind, attributes) .ToHandleChecked()");
        thread.join();
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_WITH_SLACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_full_field_transitions_with_slack_test_test_info() {
    *CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_WITH_SLACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentTransitionArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"FullFieldTransitions_withSlack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 261), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest>(TestFactoryImpl::<ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest>::new_concurrent_transition_array_test_full_field_transitions_with_slack_test())).0).release().cast())
    };
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_WITH_SLACK_TEST_VTABLE));
        // Search and insert on the main thread, while the background thread searches at
        // the same time. In this case, we have a FullTransitionArray with enough slack
        // when we are concurrently writing.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentTransitionArrayTestFullFieldTransitionsWithSlackTestVtable {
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

/// Search and insert on the main thread which changes the encoding from
/// kUninitialized to FullTransitionArray, while the background thread searches
/// at the same time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest, base: TestWithContext);

impl ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let name1 = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"name1".p()));
        let name2 = TestWithIsolate::make_string(self, c"name2".p());
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::create(TestWithIsolate::i_isolate(self), 0);
        let map1 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(map0),
                DirectHandle::from_direct_handle(name1),
                FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check!(transitions.is_uninitialized_encoding(), c"transitions.IsUninitializedEncoding()");
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let persistent_name2 = Handle_2::<Name>::from_handle(ph.new_handle_handle(name2));
        let persistent_map0 = ph.new_handle_handle(map0);
        rt::object!(background_thread_started = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        // Background thread will search for name2, guaranteed to *not* be on the map.
        let p = rt::operator_new(size_of::<ConcurrentSearchThread>()).cast::<ConcurrentSearchThread>();
        p.construct(
            TestWithIsolate::i_isolate(self).heap_mut(),
            background_thread_started,
            unique_ptr::new_move(ph.p()),
            persistent_name2,
            persistent_map0,
            optional_3::from_nullopt_t(NULLOPT),
        );
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p));
        check!(thread.start(), c"thread->Start()");
        background_thread_started.wait();
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_direct_handle(name1),
            map1,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        check_eq_5!(map1.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name1.deref()), kind, attributes).to_handle_checked().deref(), c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        thread.join();
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_UNINITIALIZED_TO_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_uninitialized_to_full_field_transitions_test_test_info() {
    *CONCURRENT_TRANSITION_ARRAY_TEST_UNINITIALIZED_TO_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentTransitionArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"UninitializedToFullFieldTransitions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 336)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 336), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 336), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest>(TestFactoryImpl::<ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest>::new_concurrent_transition_array_test_uninitialized_to_full_field_transitions_test())).0).release().cast())
    };
}

impl ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_TRANSITION_ARRAY_TEST_UNINITIALIZED_TO_FULL_FIELD_TRANSITIONS_TEST_VTABLE));
        // Search and insert on the main thread which changes the encoding from
        // kUninitialized to FullTransitionArray, while the background thread searches
        // at the same time.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentTransitionArrayTestUninitializedToFullFieldTransitionsTestVtable {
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

/// In this test the background search will hold a pointer to an old transition
/// array with no slack, while the main thread will try to insert a value into
/// it. This makes it so that the main thread will create a new array, and the
/// background thread will have a pointer to the old one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest, base: TestWithContext);

impl ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let name1 = TestWithIsolate::make_string(self, c"name1".p());
        let name2 = <DirectHandle<String>>::from_handle(TestWithIsolate::make_string(self, c"name2".p()));
        let attributes = NONE;
        let kind = PropertyKind::Data;
        // Set map0 to be a full transition array with transition 'name1' to map1.
        let map0 = Map::create(TestWithIsolate::i_isolate(self), 0);
        let map1 = Map::copy_with_field(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name1),
            FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
            attributes,
            PropertyConstness::Mutable,
            Representation::tagged(),
            TransitionFlag::OMIT_TRANSITION,
        )
        .to_handle_checked();
        let map2 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(map0),
                DirectHandle::from_direct_handle(name2),
                FieldType::any_with_isolate(TestWithIsolate::i_isolate(self)),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_handle_string(name1),
            DirectHandle::from_handle(map1),
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let persistent_name1 = Handle_2::<Name>::from_handle(ph.new_handle_handle(name1));
        let persistent_map0 = ph.new_handle_handle(map0);
        let persistent_result_map1 = ph.new_handle_handle(map1);
        rt::object!(background_thread_started = Semaphore::construct(0));
        rt::object!(main_thread_finished = Semaphore::construct(0));
        // Pass persistent handles to background thread.
        let p = rt::operator_new(size_of::<ConcurrentSearchOnOutdatedAccessorThread>())
            .cast::<ConcurrentSearchOnOutdatedAccessorThread>();
        p.construct(
            TestWithIsolate::i_isolate(self).heap_mut(),
            background_thread_started,
            main_thread_finished,
            unique_ptr::new_move(ph.p()),
            persistent_name1,
            persistent_map0,
            persistent_result_map1,
        );
        rt::scoped!(unique_ptr<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>, thread = unique_ptr::<ConcurrentSearchThread, default_delete<ConcurrentSearchThread>>::with_ptr(p.cast()));
        check!(thread.start(), c"thread->Start()");
        background_thread_started.wait();
        check_eq_5!(map1.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name1.deref()), kind, attributes).to_handle_checked().deref(), c"*map1 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name1, kind, attributes) .ToHandleChecked()");
        // Check that we do not have enough slack for the 2nd insertion into the
        // TransitionArray.
        let transitions =
            TestTransitionsAccessor::new(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0));
        check_eq!(transitions.capacity(), 1, c"transitions.Capacity() == 1");
        TransitionsAccessor::insert(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_handle(map0),
            DirectHandle::from_direct_handle(name2),
            map2,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        check_eq_5!(map2.deref(), TransitionsAccessor::search_transition_isolate(TestWithIsolate::i_isolate(self), DirectHandle::from_handle(map0), Tagged::from_tagged(name2.deref()), kind, attributes).to_handle_checked().deref(), c"*map2 == *TransitionsAccessor::SearchTransition( i_isolate(), map0, *name2, kind, attributes) .ToHandleChecked()");
        main_thread_finished.signal();
        thread.join();
    }
}

pub static CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_BACKGROUND_SEARCH_OLD_POINTER_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_transition_array_test_full_field_transitions_background_search_old_pointer_test_test_info()
 {
    *CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_BACKGROUND_SEARCH_OLD_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentTransitionArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"FullFieldTransitions_BackgroundSearchOldPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 389)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 389), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-transition-array-unittest.cc".p(), 389), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest>(TestFactoryImpl::<ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest>::new_concurrent_transition_array_test_full_field_transitions_background_search_old_pointer_test())).0).release().cast())
    };
}

impl ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_TRANSITION_ARRAY_TEST_FULL_FIELD_TRANSITIONS_BACKGROUND_SEARCH_OLD_POINTER_TEST_VTABLE
        ));
        // In this test the background search will hold a pointer to an old transition
        // array with no slack, while the main thread will try to insert a value into
        // it. This makes it so that the main thread will create a new array, and the
        // background thread will have a pointer to the old one.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ConcurrentTransitionArrayTestFullFieldTransitionsBackgroundSearchOldPointerTestVtable {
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
