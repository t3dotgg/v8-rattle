// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-feedback-vector-unittest.cc

use std::ptr;
use crate::imports::stderr;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, __cxx_atomic_base_impl};
use crate::lib::hash_table::{eq_hash_const_iterator, ne_hash_const_iterator};
use crate::lib::memory::{
    UniquePtrConcurrentFeedbackVectorTestCheckLoadICStatesTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetInlineCacheState;
use crate::src::api::api::Utils;
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::globals::{InlineCacheState, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, MapHandles, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector, MapsAndHandlers, NexusConfig, is_load_ic_kind};
use crate::src::objects::heap_object::{HeapObject, is_map_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::utils::utils::FeedbackSlot;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// CYCLES is large enough to ensure we see every state we are interested in.
pub const CYCLES: i32 = 1000;

pub static ALL_STATES_SEEN: rt::Global<AtomicBool> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorExplorationThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub feedback_vector: Handle_2<FeedbackVector>,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub sema_started: Ptr<Semaphore>,
    /// These two semaphores control the explicit handshaking mode in case we
    /// didn't see all states within CYCLES loops.
    pub vector_ready: Ptr<Semaphore>,
    pub vector_consumed: Ptr<Semaphore>,
}

rt::derives!(FeedbackVectorExplorationThread, base: Thread);

impl FeedbackVectorExplorationThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FeedbackVectorExplorationThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ph.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        sema_started: Ptr<Semaphore>,
        vector_ready: Ptr<Semaphore>,
        vector_consumed: Ptr<Semaphore>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        feedback_vector: Handle_2<FeedbackVector>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(FEEDBACK_VECTOR_EXPLORATION_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().feedback_vector = feedback_vector;
        self.m().ph = unique_ptr::new_move(ph.p());
        self.m().sema_started = sema_started;
        self.m().vector_ready = vector_ready;
        self.m().vector_consumed = vector_consumed;
    }

    #[inline]
    pub unsafe fn all_required_states_seen(&self, found: Ptr<UnorderedSetInlineCacheState>) -> bool {
        let end = found.end();
        ne_hash_const_iterator(found.find_inline_cache_state(Ptr::to(&mut InlineCacheState::UNINITIALIZED)), end)
            && ne_hash_const_iterator(found.find_inline_cache_state(Ptr::to(&mut InlineCacheState::MONOMORPHIC)), end)
            && ne_hash_const_iterator(found.find_inline_cache_state(Ptr::to(&mut InlineCacheState::POLYMORPHIC)), end)
            && ne_hash_const_iterator(found.find_inline_cache_state(Ptr::to(&mut InlineCacheState::MEGAMORPHIC)), end)
    }

    #[inline]
    pub unsafe fn run(&self) {
        let isolate = self.heap.isolate();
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
        // Get the feedback vector
        let nexus_config = NexusConfig::from_background_thread(isolate, local_heap);
        let slot = FeedbackSlot::with_id(0);
        // FeedbackVectorExplorationThread signals that it's beginning it's loop.
        self.sema_started.signal();
        rt::scoped!(UnorderedSetInlineCacheState, found_states = UnorderedSetInlineCacheState::new());
        for _ in 0..CYCLES {
            rt::local!(nexus = FeedbackNexus::construct_with_vector(self.feedback_vector, slot, nexus_config.p()));
            let state = nexus.ic_state();
            if matches!(state, InlineCacheState::MONOMORPHIC | InlineCacheState::POLYMORPHIC) {
                rt::object!(MapHandles, maps = MapHandles::construct::<Isolate>(isolate));
                nexus.extract_maps(maps);
                let mut j: u32 = 0;
                while (j as usize) < maps.size() {
                    {
                        expect_true_2!(
                            is_map_heap_object((*maps.index_mut(j as usize)).deref().base),
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                            c"IsMap(*maps[j])",
                            77
                        );
                    }
                    j = j.wrapping_add(1);
                }
            }
            if eq_hash_const_iterator(found_states.find_mut_inline_cache_state(state.p()), found_states.end_mut()) {
                found_states.insert_copy_4(state.p());
                if self.all_required_states_seen(found_states.p()) {
                    // We are finished.
                    break;
                }
            }
        }
        if !self.all_required_states_seen(found_states.p()) {
            // Repeat the exercise with an explicit handshaking protocol. This ensures
            // at least coverage of the necessary code paths even though it is
            // avoiding actual concurrency. I found that in test runs, there is always
            // one or two bots that have a thread interleaving that doesn't allow all
            // states to be seen. This is for that situation.
            self.vector_ready.wait();
            rt::fprintf(*stderr.p(), c"Worker beginning to check for uninitialized\n".p(), rt::va!());
            {
                rt::local!(nexus = FeedbackNexus::construct_with_vector(self.feedback_vector, slot, nexus_config.p()));
                let state = nexus.ic_state();
                expect_eq_2!(
                    state.p(),
                    Ptr::to(&mut InlineCacheState::UNINITIALIZED),
                    InlineCacheState,
                    InlineCacheState,
                    c"state",
                    c"InlineCacheState::UNINITIALIZED",
                    c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                    101
                );
            }
            self.vector_consumed.signal();
            self.vector_ready.wait();
            rt::fprintf(*stderr.p(), c"Worker beginning to check for monomorphic\n".p(), rt::va!());
            {
                rt::local!(nexus = FeedbackNexus::construct_with_vector(self.feedback_vector, slot, nexus_config.p()));
                let state = nexus.ic_state();
                expect_eq!(
                    state.p(),
                    Ptr::to(&mut InlineCacheState::MONOMORPHIC),
                    InlineCacheState,
                    InlineCacheState,
                    c"state",
                    c"InlineCacheState::MONOMORPHIC",
                    c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                    109
                );
                rt::object!(MapHandles, maps = MapHandles::construct::<Isolate>(isolate));
                nexus.extract_maps(maps);
                expect_true_2!(
                    is_map_heap_object((*maps.index_mut(0)).deref().base),
                    c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                    c"IsMap(*maps[0])",
                    112
                );
            }
            self.vector_consumed.signal();
            self.vector_ready.wait();
            rt::fprintf(*stderr.p(), c"Worker beginning to check for polymorphic\n".p(), rt::va!());
            {
                rt::local!(nexus = FeedbackNexus::construct_with_vector(self.feedback_vector, slot, nexus_config.p()));
                let state = nexus.ic_state();
                expect_eq!(
                    state.p(),
                    Ptr::to(&mut InlineCacheState::POLYMORPHIC),
                    InlineCacheState,
                    InlineCacheState,
                    c"state",
                    c"InlineCacheState::POLYMORPHIC",
                    c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                    120
                );
                rt::object!(MapHandles, maps = MapHandles::construct::<Isolate>(isolate));
                nexus.extract_maps(maps);
                let mut i: u32 = 0;
                while (i as usize) < maps.size() {
                    {
                        expect_true_2!(
                            is_map_heap_object((*maps.index_mut(i as usize)).deref().base),
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                            c"IsMap(*maps[i])",
                            124
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
            self.vector_consumed.signal();
            self.vector_ready.wait();
            rt::fprintf(*stderr.p(), c"Worker beginning to check for megamorphic\n".p(), rt::va!());
            rt::local!(nexus = FeedbackNexus::construct_with_vector(self.feedback_vector, slot, nexus_config.p()));
            let state = nexus.ic_state();
            expect_eq_2!(
                state.p(),
                Ptr::to(&mut InlineCacheState::MEGAMORPHIC),
                InlineCacheState,
                InlineCacheState,
                c"state",
                c"InlineCacheState::MEGAMORPHIC",
                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                133
            );
        }
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&*ALL_STATES_SEEN.p(), true, MEMORY_ORDER_RELEASE);
        self.vector_consumed.signal();
        expect_true!(
            !self.ph.to_bool(),
            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
            c"!ph_",
            140
        );
        self.ph.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(local_heap.detach_persistent_handles()).0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorExplorationThreadVtable {
    pub destroy: unsafe fn(*mut FeedbackVectorExplorationThread),
    pub delete: unsafe fn(*mut FeedbackVectorExplorationThread),
    pub run: unsafe fn(*mut FeedbackVectorExplorationThread),
    pub notify_started_and_dispatch: unsafe fn(*mut FeedbackVectorExplorationThread),
    pub dispatch: unsafe fn(*mut FeedbackVectorExplorationThread),
}

pub static FEEDBACK_VECTOR_EXPLORATION_THREAD_VTABLE: rt::Const<(rt::VTable<FeedbackVectorExplorationThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FeedbackVectorExplorationThreadVtable {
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

pub unsafe fn checked_wait(semaphore: Ptr<Semaphore>) {
    while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&*ALL_STATES_SEEN.p(), MEMORY_ORDER_ACQUIRE) {
        if semaphore.wait_for(Ptr::to(&mut TimeDelta::from_milliseconds(1))) {
            break;
        }
    }
}

/// Verify that a LoadIC can be cycled through different states and safely
/// read on a background thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentFeedbackVectorTestCheckLoadICStatesTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentFeedbackVectorTestCheckLoadICStatesTest, base: TestWithContext);

impl ConcurrentFeedbackVectorTestCheckLoadICStatesTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.lazy_feedback_allocation.set(false);
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let o1 = cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(Utils::open_direct_handle_data(
            TestWithIsolate::run_js(self, c"o1 = { bar: {} };".p()).deref().cast(),
        ));
        let o2 = cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(Utils::open_direct_handle_data(
            TestWithIsolate::run_js(self, c"o2 = { baz: 3, bar: 3 };".p()).deref().cast(),
        ));
        let o3 = cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(Utils::open_direct_handle_data(
            TestWithIsolate::run_js(self, c"o3 = { blu: 3, baz: 3, bar: 3 };".p()).deref().cast(),
        ));
        let o4 = cast::<HeapObject, Object, _, DirectHandle<HeapObject>>(Utils::open_direct_handle_data(
            TestWithIsolate::run_js(self, c"o4 = { ble: 3, blu: 3, baz: 3, bar: 3 };".p()).deref().cast(),
        ));
        let result = TestWithIsolate::run_js(self, c"function foo(o) {  let a = o.bar;  return a;}foo(o1);foo;".p());
        let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_data(
            result.deref().cast(),
        ));
        let vector = Handle_2::with_object(function.feedback_vector(), TestWithIsolate::i_isolate(self));
        let slot = FeedbackSlot::with_id(0);
        rt::local!(nexus = FeedbackNexus::construct(TestWithIsolate::i_isolate(self), vector, slot));
        expect_true!(
            is_load_ic_kind(nexus.kind()),
            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
            c"IsLoadICKind(nexus.kind())",
            189
        );
        expect_eq!(
            Ptr::to(&mut InlineCacheState::MONOMORPHIC),
            Ptr::to(&mut nexus.ic_state()),
            InlineCacheState,
            InlineCacheState,
            c"InlineCacheState::MONOMORPHIC",
            c"nexus.ic_state()",
            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
            190
        );
        nexus.configure_uninitialized();
        // Now the basic environment is set up. Start the worker thread.
        rt::object!(sema_started = Semaphore::construct(0));
        rt::object!(vector_ready = Semaphore::construct(0));
        rt::object!(vector_consumed = Semaphore::construct(0));
        let persistent_vector =
            cast::<FeedbackVector, FeedbackVector, _, Handle_2<FeedbackVector>>(ph.new_handle_handle(vector));
        let p =
            rt::operator_new(size_of::<FeedbackVectorExplorationThread>()).cast::<FeedbackVectorExplorationThread>();
        p.construct(
            TestWithIsolate::i_isolate(self).heap_mut(),
            sema_started,
            vector_ready,
            vector_consumed,
            unique_ptr::new_move(ph.p()),
            persistent_vector,
        );
        rt::scoped!(unique_ptr<FeedbackVectorExplorationThread, default_delete<FeedbackVectorExplorationThread>>, thread = unique_ptr::<FeedbackVectorExplorationThread, default_delete<FeedbackVectorExplorationThread>>::with_ptr(p));
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
            c"thread->Start()",
            203
        );
        sema_started.wait();
        // Cycle the IC through all states repeatedly.

        // {dummy_handler} is just an arbitrary value to associate with a map in order
        // to fill in the feedback vector slots in a minimally acceptable way.
        let dummy_handler = MaybeObjectDirectHandle::with_object_tagged_object(
            TaggedObject::from_tagged_impl(Smi::from_int(10).base),
            TestWithIsolate::i_isolate(self),
        );
        for i in 0..CYCLES {
            if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&*ALL_STATES_SEEN.p(), MEMORY_ORDER_ACQUIRE)
            {
                break;
            }
            expect_eq!(
                Ptr::to(&mut InlineCacheState::UNINITIALIZED),
                Ptr::to(&mut nexus.ic_state()),
                InlineCacheState,
                InlineCacheState,
                c"InlineCacheState::UNINITIALIZED",
                c"nexus.ic_state()",
                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                215
            );
            if i == CYCLES - 1 {
                // If we haven't seen all states by the last attempt, enter an explicit
                // handshaking mode.
                vector_ready.signal();
                checked_wait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring monomorphic\n".p(), rt::va!());
            }
            nexus.configure_monomorphic(
                DirectHandle::new(),
                <DirectHandle<Map>>::with_object(o1.map(), TestWithIsolate::i_isolate(self)),
                dummy_handler.p(),
            );
            expect_eq!(
                Ptr::to(&mut InlineCacheState::MONOMORPHIC),
                Ptr::to(&mut nexus.ic_state()),
                InlineCacheState,
                InlineCacheState,
                c"InlineCacheState::MONOMORPHIC",
                c"nexus.ic_state()",
                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                226
            );
            if i == CYCLES - 1 {
                vector_ready.signal();
                checked_wait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring polymorphic\n".p(), rt::va!());
            }
            // Go polymorphic.
            rt::object!(map_and_handlers = MapsAndHandlers::construct(TestWithIsolate::i_isolate(self)));
            map_and_handlers
                .emplace_back(direct_handle_tagged(o1.map(), TestWithIsolate::i_isolate(self)), dummy_handler);
            map_and_handlers
                .emplace_back(direct_handle_tagged(o2.map(), TestWithIsolate::i_isolate(self)), dummy_handler);
            map_and_handlers
                .emplace_back(direct_handle_tagged(o3.map(), TestWithIsolate::i_isolate(self)), dummy_handler);
            map_and_handlers
                .emplace_back(direct_handle_tagged(o4.map(), TestWithIsolate::i_isolate(self)), dummy_handler);
            nexus.configure_polymorphic(DirectHandle::new(), map_and_handlers);
            expect_eq!(
                Ptr::to(&mut InlineCacheState::POLYMORPHIC),
                Ptr::to(&mut nexus.ic_state()),
                InlineCacheState,
                InlineCacheState,
                c"InlineCacheState::POLYMORPHIC",
                c"nexus.ic_state()",
                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                245
            );
            if i == CYCLES - 1 {
                vector_ready.signal();
                checked_wait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring megamorphic\n".p(), rt::va!());
            }
            // Go Megamorphic
            nexus.configure_megamorphic();
            expect_eq!(
                Ptr::to(&mut InlineCacheState::MEGAMORPHIC),
                Ptr::to(&mut nexus.ic_state()),
                InlineCacheState,
                InlineCacheState,
                c"InlineCacheState::MEGAMORPHIC",
                c"nexus.ic_state()",
                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                255
            );
            if i == CYCLES - 1 {
                vector_ready.signal();
                checked_wait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread finishing\n".p(), rt::va!());
            }
            nexus.configure_uninitialized();
        }
        expect_true!(
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&*ALL_STATES_SEEN.p(), MEMORY_ORDER_ACQUIRE),
            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
            c"all_states_seen.load(std::memory_order_acquire)",
            266
        );
        thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentFeedbackVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckLoadICStates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".p(), 163), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentFeedbackVectorTestCheckLoadICStatesTest>(TestFactoryImpl::<ConcurrentFeedbackVectorTestCheckLoadICStatesTest>::new_concurrent_feedback_vector_test_check_load_ic_states_test())).0).release().cast())
    };
}

impl ConcurrentFeedbackVectorTestCheckLoadICStatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_FEEDBACK_VECTOR_TEST_CHECK_LOAD_IC_STATES_TEST_VTABLE));
        // Verify that a LoadIC can be cycled through different states and safely
        // read on a background thread.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentFeedbackVectorTestCheckLoadICStatesTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentFeedbackVectorTestCheckLoadICStatesTest),
    pub delete: unsafe fn(*mut ConcurrentFeedbackVectorTestCheckLoadICStatesTest),
    pub set_up: unsafe fn(*mut ConcurrentFeedbackVectorTestCheckLoadICStatesTest),
    pub tear_down: unsafe fn(*mut ConcurrentFeedbackVectorTestCheckLoadICStatesTest),
    pub test_body: unsafe fn(*mut ConcurrentFeedbackVectorTestCheckLoadICStatesTest),
    pub setup: unsafe fn(*mut ConcurrentFeedbackVectorTestCheckLoadICStatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_FEEDBACK_VECTOR_TEST_CHECK_LOAD_IC_STATES_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentFeedbackVectorTestCheckLoadICStatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentFeedbackVectorTestCheckLoadICStatesTestVtable {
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
