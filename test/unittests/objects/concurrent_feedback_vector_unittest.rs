// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-feedback-vector-unittest.cc

use crate::imports::stderr;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::hash_table::{eq_hash_const_iterator, ne_hash_const_iterator};
use crate::lib::memory::{
    Delete, UniquePtrConcurrentFeedbackVectorTestCheckLoadICStatesTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::UnorderedSetInlineCacheState;
use crate::src::api::api::Utils;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::globals::{InlineCacheState, ThreadKind};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, MapHandles, direct_handle_tagged};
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
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::utils::utils::FeedbackSlot;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

/// CYCLES is large enough to ensure we see every state we are interested in.
pub const CYCLES: i32 = 1000;

pub static ALL_STATES_SEEN: rt::Global<AtomicBool> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorExplorationThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub feedback_vector: Handle<FeedbackVector>,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub sema_started: *mut Semaphore,
    /// These two semaphores control the explicit handshaking mode in case we
    /// didn't see all states within CYCLES loops.
    pub vector_ready: *mut Semaphore,
    pub vector_consumed: *mut Semaphore,
}

impl FeedbackVectorExplorationThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FeedbackVectorExplorationThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(&raw mut (*this).ph);
        Thread::destroy(this as *mut Thread);
    }
}

rt::forward!(FeedbackVectorExplorationThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FeedbackVectorExplorationThread {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        vector_ready: *mut Semaphore,
        vector_consumed: *mut Semaphore,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        feedback_vector: Handle<FeedbackVector>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = rt::table!(FEEDBACK_VECTOR_EXPLORATION_THREAD_VTABLE);
        (*this).heap = heap;
        (*this).feedback_vector = feedback_vector;
        (*this).ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut ph);
        (*this).sema_started = sema_started;
        (*this).vector_ready = vector_ready;
        (*this).vector_consumed = vector_consumed;
    }

    #[inline]
    pub unsafe fn all_required_states_seen(this: *mut Self, found: *const UnorderedSetInlineCacheState) -> bool {
        let end = UnorderedSetInlineCacheState::end(found);
        ne_hash_const_iterator::<InlineCacheState, InlineCacheState>(
            UnorderedSetInlineCacheState::find(found, &InlineCacheState::UNINITIALIZED),
            end,
        ) && ne_hash_const_iterator::<InlineCacheState, InlineCacheState>(
            UnorderedSetInlineCacheState::find(found, &InlineCacheState::MONOMORPHIC),
            end,
        ) && ne_hash_const_iterator::<InlineCacheState, InlineCacheState>(
            UnorderedSetInlineCacheState::find(found, &InlineCacheState::POLYMORPHIC),
            end,
        ) && ne_hash_const_iterator::<InlineCacheState, InlineCacheState>(
            UnorderedSetInlineCacheState::find(found, &InlineCacheState::MEGAMORPHIC),
            end,
        )
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap);
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut (*this).ph),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        // Get the feedback vector
        let nexus_config = NexusConfig::from_background_thread(isolate, local_heap);
        let slot = FeedbackSlot::with_id(0);
        // FeedbackVectorExplorationThread signals that it's beginning it's loop.
        Semaphore::signal((*this).sema_started);
        rt::scoped!(UnorderedSetInlineCacheState, found_states = UnorderedSetInlineCacheState::new());
        for _ in 0..CYCLES {
            rt::local!(
                nexus = FeedbackNexus::construct_with_vector((*this).feedback_vector, slot, &raw const nexus_config)
            );
            let state = FeedbackNexus::ic_state(nexus);
            if matches!(state, InlineCacheState::MONOMORPHIC | InlineCacheState::POLYMORPHIC) {
                rt::object!(MapHandles, maps = MapHandles::construct::<Isolate, { INLINE_SIZE_4 }>(isolate));
                FeedbackNexus::extract_maps(nexus, maps);
                let mut j: u32 = 0;
                while (j as usize) < MapHandles::size(maps) {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(is_map_heap_object(
                                    (*MapHandles::index_mut(maps, j as usize)).deref().base
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(
                                        c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                                    ),
                                    77,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsMap(*maps[j])".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    j = j.wrapping_add(1);
                }
            }
            if eq_hash_const_iterator::<InlineCacheState, InlineCacheState>(
                UnorderedSetInlineCacheState::find_mut(&raw mut found_states, &raw const state),
                UnorderedSetInlineCacheState::end_mut(&raw mut found_states),
            ) {
                UnorderedSetInlineCacheState::insert_copy(&raw mut found_states, &raw const state);
                if Self::all_required_states_seen(this, &raw const found_states) {
                    // We are finished.
                    break;
                }
            }
        }
        if !Self::all_required_states_seen(this, &raw const found_states) {
            // Repeat the exercise with an explicit handshaking protocol. This ensures
            // at least coverage of the necessary code paths even though it is
            // avoiding actual concurrency. I found that in test runs, there is always
            // one or two bots that have a thread interleaving that doesn't allow all
            // states to be seen. This is for that situation.
            Semaphore::wait((*this).vector_ready);
            rt::fprintf(*stderr.p(), c"Worker beginning to check for uninitialized\n".as_ptr(), rt::va!());
            {
                rt::local!(
                    nexus =
                        FeedbackNexus::construct_with_vector((*this).feedback_vector, slot, &raw const nexus_config)
                );
                let state = FeedbackNexus::ic_state(nexus);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<InlineCacheState, InlineCacheState>(
                        &raw mut gtest_ar,
                        c"state".as_ptr(),
                        c"InlineCacheState::UNINITIALIZED".as_ptr(),
                        &raw const state,
                        &InlineCacheState::UNINITIALIZED,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                                101,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            Semaphore::signal((*this).vector_consumed);
            Semaphore::wait((*this).vector_ready);
            rt::fprintf(*stderr.p(), c"Worker beginning to check for monomorphic\n".as_ptr(), rt::va!());
            {
                rt::local!(
                    nexus =
                        FeedbackNexus::construct_with_vector((*this).feedback_vector, slot, &raw const nexus_config)
                );
                let state = FeedbackNexus::ic_state(nexus);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<InlineCacheState, InlineCacheState>(
                        &raw mut gtest_ar,
                        c"state".as_ptr(),
                        c"InlineCacheState::MONOMORPHIC".as_ptr(),
                        &raw const state,
                        &InlineCacheState::MONOMORPHIC,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                                109,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                rt::object!(MapHandles, maps = MapHandles::construct::<Isolate, { INLINE_SIZE_4 }>(isolate));
                FeedbackNexus::extract_maps(nexus, maps);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_map_heap_object(
                                (*MapHandles::index_mut(maps, 0)).deref().base
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc"),
                                112,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsMap(*maps[0])".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
            Semaphore::signal((*this).vector_consumed);
            Semaphore::wait((*this).vector_ready);
            rt::fprintf(*stderr.p(), c"Worker beginning to check for polymorphic\n".as_ptr(), rt::va!());
            {
                rt::local!(
                    nexus =
                        FeedbackNexus::construct_with_vector((*this).feedback_vector, slot, &raw const nexus_config)
                );
                let state = FeedbackNexus::ic_state(nexus);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<InlineCacheState, InlineCacheState>(
                        &raw mut gtest_ar,
                        c"state".as_ptr(),
                        c"InlineCacheState::POLYMORPHIC".as_ptr(),
                        &raw const state,
                        &InlineCacheState::POLYMORPHIC,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                                120,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                rt::object!(MapHandles, maps = MapHandles::construct::<Isolate, { INLINE_SIZE_4 }>(isolate));
                FeedbackNexus::extract_maps(nexus, maps);
                let mut i: u32 = 0;
                while (i as usize) < MapHandles::size(maps) {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(is_map_heap_object(
                                    (*MapHandles::index_mut(maps, i as usize)).deref().base
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(
                                        c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc",
                                    ),
                                    124,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsMap(*maps[i])".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            Semaphore::signal((*this).vector_consumed);
            Semaphore::wait((*this).vector_ready);
            rt::fprintf(*stderr.p(), c"Worker beginning to check for megamorphic\n".as_ptr(), rt::va!());
            {
                rt::local!(
                    nexus =
                        FeedbackNexus::construct_with_vector((*this).feedback_vector, slot, &raw const nexus_config)
                );
                let state = FeedbackNexus::ic_state(nexus);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<InlineCacheState, InlineCacheState>(
                        &raw mut gtest_ar,
                        c"state".as_ptr(),
                        c"InlineCacheState::MEGAMORPHIC".as_ptr(),
                        &raw const state,
                        &InlineCacheState::MEGAMORPHIC,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                                133,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            ALL_STATES_SEEN.p() as *mut __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            true,
            MEMORY_ORDER_RELEASE,
        );
        Semaphore::signal((*this).vector_consumed);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!(*this).ph.to_bool()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc"),
                        140,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!ph_".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).ph,
            &mut rt::scoped(LocalHeap::detach_persistent_handles(local_heap)).0,
        );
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
        type_info: std::ptr::null(),
        slots: FeedbackVectorExplorationThreadVtable {
            destroy: FeedbackVectorExplorationThread::destroy,
            delete: |p0| unsafe {
                FeedbackVectorExplorationThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: FeedbackVectorExplorationThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

pub unsafe fn checked_wait(semaphore: *mut Semaphore) {
    while !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
        ALL_STATES_SEEN.p() as *const __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
        MEMORY_ORDER_ACQUIRE,
    ) {
        if Semaphore::wait_for(semaphore, &TimeDelta::from_milliseconds(1)) {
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

impl ConcurrentFeedbackVectorTestCheckLoadICStatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_feedback_allocation, false);
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = Isolate::new_persistent_handles(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let o1 = cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(
            Utils::open_direct_handle_data(Local::<Value>::deref(&TestWithIsolate::run_js(
                this as *mut TestWithIsolate,
                c"o1 = { bar: {} };".as_ptr(),
            )) as *const Data),
        );
        let o2 = cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(
            Utils::open_direct_handle_data(Local::<Value>::deref(&TestWithIsolate::run_js(
                this as *mut TestWithIsolate,
                c"o2 = { baz: 3, bar: 3 };".as_ptr(),
            )) as *const Data),
        );
        let o3 = cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(
            Utils::open_direct_handle_data(Local::<Value>::deref(&TestWithIsolate::run_js(
                this as *mut TestWithIsolate,
                c"o3 = { blu: 3, baz: 3, bar: 3 };".as_ptr(),
            )) as *const Data),
        );
        let o4 = cast::<DirectHandle<Object>, DirectHandle<HeapObject>, HeapObject, Object>(
            Utils::open_direct_handle_data(Local::<Value>::deref(&TestWithIsolate::run_js(
                this as *mut TestWithIsolate,
                c"o4 = { ble: 3, blu: 3, baz: 3, bar: 3 };".as_ptr(),
            )) as *const Data),
        );
        let result = TestWithIsolate::run_js(
            this as *mut TestWithIsolate,
            c"function foo(o) {  let a = o.bar;  return a;}foo(o1);foo;".as_ptr(),
        );
        let function = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(
            Utils::open_direct_handle_data(Local::<Value>::deref(&raw const result) as *const Data),
        );
        let vector = Handle::<FeedbackVector>::with_object(
            JSFunction::feedback_vector(function.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let slot = FeedbackSlot::with_id(0);
        rt::local!(
            nexus = FeedbackNexus::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate), vector, slot)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_load_ic_kind(FeedbackNexus::kind(nexus))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc"),
                        189,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsLoadICKind(nexus.kind())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<InlineCacheState, InlineCacheState>(
                &raw mut gtest_ar,
                c"InlineCacheState::MONOMORPHIC".as_ptr(),
                c"nexus.ic_state()".as_ptr(),
                &InlineCacheState::MONOMORPHIC,
                &FeedbackNexus::ic_state(nexus),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        FeedbackNexus::configure_uninitialized(nexus);
        // Now the basic environment is set up. Start the worker thread.
        rt::object!(sema_started = Semaphore::construct(0));
        rt::object!(vector_ready = Semaphore::construct(0));
        rt::object!(vector_consumed = Semaphore::construct(0));
        let persistent_vector = cast::<Handle<FeedbackVector>, Handle<FeedbackVector>, FeedbackVector, FeedbackVector>(
            PersistentHandles::new_handle_handle::<FeedbackVector>(ph.arrow(), vector),
        );
        let p = rt::operator_new(size_of::<FeedbackVectorExplorationThread>()) as *mut FeedbackVectorExplorationThread;
        FeedbackVectorExplorationThread::construct(
            p,
            Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
            sema_started,
            vector_ready,
            vector_consumed,
            unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut ph),
            persistent_vector,
        );
        rt::scoped!(unique_ptr<FeedbackVectorExplorationThread, default_delete<FeedbackVectorExplorationThread>>, thread = unique_ptr::<FeedbackVectorExplorationThread, default_delete<FeedbackVectorExplorationThread>>::with_p(p));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc"),
                        203,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Semaphore::wait(sema_started);
        // Cycle the IC through all states repeatedly.

        // {dummy_handler} is just an arbitrary value to associate with a map in order
        // to fill in the feedback vector slots in a minimally acceptable way.
        let dummy_handler = MaybeObjectDirectHandle::with_object_tagged_object(
            TaggedObject::from_tagged_impl(Smi::from_int(10).base),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        for i in 0..CYCLES {
            if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
                ALL_STATES_SEEN.p() as *const __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
                MEMORY_ORDER_ACQUIRE,
            ) {
                break;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<InlineCacheState, InlineCacheState>(
                    &raw mut gtest_ar,
                    c"InlineCacheState::UNINITIALIZED".as_ptr(),
                    c"nexus.ic_state()".as_ptr(),
                    &InlineCacheState::UNINITIALIZED,
                    &FeedbackNexus::ic_state(nexus),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            215,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if i == CYCLES - 1 {
                // If we haven't seen all states by the last attempt, enter an explicit
                // handshaking mode.
                Semaphore::signal(vector_ready);
                checked_wait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring monomorphic\n".as_ptr(), rt::va!());
            }
            FeedbackNexus::configure_monomorphic(
                nexus,
                DirectHandle::<Name>::new(),
                DirectHandle::<Map>::with_object(
                    HeapObject::map(o1.arrow().arrow_heap_object().arrow()),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
                &raw const dummy_handler,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<InlineCacheState, InlineCacheState>(
                    &raw mut gtest_ar,
                    c"InlineCacheState::MONOMORPHIC".as_ptr(),
                    c"nexus.ic_state()".as_ptr(),
                    &InlineCacheState::MONOMORPHIC,
                    &FeedbackNexus::ic_state(nexus),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            226,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if i == CYCLES - 1 {
                Semaphore::signal(vector_ready);
                checked_wait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring polymorphic\n".as_ptr(), rt::va!());
            }
            // Go polymorphic.
            rt::object!(
                map_and_handlers =
                    MapsAndHandlers::construct(TestWithIsolate::i_isolate(this as *const TestWithIsolate))
            );
            MapsAndHandlers::emplace_back(
                map_and_handlers,
                direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(o1.arrow().arrow_heap_object().arrow()),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
                dummy_handler,
            );
            MapsAndHandlers::emplace_back(
                map_and_handlers,
                direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(o2.arrow().arrow_heap_object().arrow()),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
                dummy_handler,
            );
            MapsAndHandlers::emplace_back(
                map_and_handlers,
                direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(o3.arrow().arrow_heap_object().arrow()),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
                dummy_handler,
            );
            MapsAndHandlers::emplace_back(
                map_and_handlers,
                direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(o4.arrow().arrow_heap_object().arrow()),
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                ),
                dummy_handler,
            );
            FeedbackNexus::configure_polymorphic(nexus, DirectHandle::<Name>::new(), map_and_handlers);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<InlineCacheState, InlineCacheState>(
                    &raw mut gtest_ar,
                    c"InlineCacheState::POLYMORPHIC".as_ptr(),
                    c"nexus.ic_state()".as_ptr(),
                    &InlineCacheState::POLYMORPHIC,
                    &FeedbackNexus::ic_state(nexus),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            245,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if i == CYCLES - 1 {
                Semaphore::signal(vector_ready);
                checked_wait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring megamorphic\n".as_ptr(), rt::va!());
            }
            // Go Megamorphic
            FeedbackNexus::configure_megamorphic(nexus);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<InlineCacheState, InlineCacheState>(
                    &raw mut gtest_ar,
                    c"InlineCacheState::MEGAMORPHIC".as_ptr(),
                    c"nexus.ic_state()".as_ptr(),
                    &InlineCacheState::MEGAMORPHIC,
                    &FeedbackNexus::ic_state(nexus),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            255,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if i == CYCLES - 1 {
                Semaphore::signal(vector_ready);
                checked_wait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread finishing\n".as_ptr(), rt::va!());
            }
            FeedbackNexus::configure_uninitialized(nexus);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
                            ALL_STATES_SEEN.p() as *const __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
                            MEMORY_ORDER_ACQUIRE
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc"),
                        266,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"all_states_seen.load(std::memory_order_acquire)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ConcurrentFeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CheckLoadICStates".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 163)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(), 163), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(), 163), UniquePtrConcurrentFeedbackVectorTestCheckLoadICStatesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ConcurrentFeedbackVectorTestCheckLoadICStatesTest>, UniquePtrConcurrentFeedbackVectorTestCheckLoadICStatesTest>(TestFactoryImpl::<ConcurrentFeedbackVectorTestCheckLoadICStatesTest>::new_concurrent_feedback_vector_test_check_load_ic_states_test())).0) as *mut TestFactoryBase)
    };
}

impl ConcurrentFeedbackVectorTestCheckLoadICStatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(CONCURRENT_FEEDBACK_VECTOR_TEST_CHECK_LOAD_IC_STATES_TEST_VTABLE);
        // Verify that a LoadIC can be cycled through different states and safely
        // read on a background thread.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: ConcurrentFeedbackVectorTestCheckLoadICStatesTestVtable {
        destroy: ConcurrentFeedbackVectorTestCheckLoadICStatesTest::destroy,
        delete: |p0| unsafe {
            ConcurrentFeedbackVectorTestCheckLoadICStatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentFeedbackVectorTestCheckLoadICStatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
