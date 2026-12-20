// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-feedback-vector-unittest.cc

use crate::imports::stderr;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_bool_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__hash_table::{__Cr_op_eq_T_T_6fbb5, __Cr_op_ne_T_T_abc4b};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_FeedbackVectorExplorationThread, unique_ptr_PersistentHandles, unique_ptr_cb63,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::api::api::Utils;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_vector::base_kInlineSize_b0ac7;
use crate::src::common::globals::{InlineCacheState, inline_cache_state, thread_kind};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, MapHandles, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::MaybeObjectDirectHandle;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector, IsLoadICKind, MapsAndHandlers, NexusConfig};
use crate::src::objects::heap_object::{HeapObject, IsMap_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::utils::utils::FeedbackSlot;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

/// kCycles is large enough to ensure we see every state we are interested in.
pub const kCycles: i32 = 1000;

pub static all_states_seen: rt::Global<__Cr_atomic_d82f7<bool, __atomic_base_bool_0>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorExplorationThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub feedback_vector_: Handle<FeedbackVector>,
    pub ph_: unique_ptr_PersistentHandles,
    pub sema_started_: *mut Semaphore,
    /// These two semaphores control the explicit handshaking mode in case we
    /// didn't see all states within kCycles loops.
    pub vector_ready_: *mut Semaphore,
    pub vector_consumed_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorExplorationThread_vtable {
    pub destroy: unsafe fn(*mut FeedbackVectorExplorationThread),
    pub delete: unsafe fn(*mut FeedbackVectorExplorationThread),
    pub Run: unsafe fn(*mut FeedbackVectorExplorationThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut FeedbackVectorExplorationThread),
    pub Dispatch: unsafe fn(*mut FeedbackVectorExplorationThread),
}

pub static FeedbackVectorExplorationThread_VTABLE: rt::Const<(rt::VTable<FeedbackVectorExplorationThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FeedbackVectorExplorationThread_vtable {
            destroy: FeedbackVectorExplorationThread::dtor,
            delete: |p0| unsafe {
                FeedbackVectorExplorationThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: FeedbackVectorExplorationThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl FeedbackVectorExplorationThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        vector_ready: *mut Semaphore,
        vector_consumed: *mut Semaphore,
        mut ph: unique_ptr_PersistentHandles,
        feedback_vector: Handle<FeedbackVector>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const FeedbackVectorExplorationThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).feedback_vector_ = feedback_vector;
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).sema_started_ = sema_started;
        (*this).vector_ready_ = vector_ready;
        (*this).vector_consumed_ = vector_consumed;
    }

    #[inline]
    pub unsafe fn AllRequiredStatesSeen(this: *mut Self, found: *const unordered_set_i32) -> bool {
        let end = unordered_set_i32::__Cr_end_const_f7e45(found);
        __Cr_op_ne_T_T_abc4b::<InlineCacheState, InlineCacheState>(
            unordered_set_i32::find_InlineCacheState_ref_const(found, &inline_cache_state::UNINITIALIZED),
            end,
        ) && __Cr_op_ne_T_T_abc4b::<InlineCacheState, InlineCacheState>(
            unordered_set_i32::find_InlineCacheState_ref_const(found, &inline_cache_state::MONOMORPHIC),
            end,
        ) && __Cr_op_ne_T_T_abc4b::<InlineCacheState, InlineCacheState>(
            unordered_set_i32::find_InlineCacheState_ref_const(found, &inline_cache_state::POLYMORPHIC),
            end,
        ) && __Cr_op_ne_T_T_abc4b::<InlineCacheState, InlineCacheState>(
            unordered_set_i32::find_InlineCacheState_ref_const(found, &inline_cache_state::MEGAMORPHIC),
            end,
        )
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap_);
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new(&raw mut (*this).ph_),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _scope = rt::scoped(UnparkedScope::new(local_heap));
        // Get the feedback vector
        let nexus_config = NexusConfig::FromBackgroundThread(isolate, local_heap);
        let slot = FeedbackSlot::new_i32(0);
        // FeedbackVectorExplorationThread signals that it's beginning it's loop.
        Semaphore::Signal((*this).sema_started_);
        let mut found_states = unordered_set_i32::new();
        let _found_states = rt::guard(&raw mut found_states);
        for _ in 0..kCycles {
            rt::local!(nexus, FeedbackNexus);
            FeedbackNexus::ctor_Handle_FeedbackVector(nexus, (*this).feedback_vector_, slot, &raw const nexus_config);
            let state = FeedbackNexus::ic_state(nexus);
            if state == inline_cache_state::MONOMORPHIC || state == inline_cache_state::POLYMORPHIC {
                rt::local!(maps, MapHandles);
                MapHandles::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(maps, isolate);
                let _maps = rt::guard(maps);
                FeedbackNexus::ExtractMaps(nexus, maps);
                let mut j: u32 = 0;
                while (j as usize) < MapHandles::size(maps) {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(IsMap_Tagged_HeapObject(
                                (*MapHandles::op_index(maps, j as usize)).internal_op_deref_const_6bcd5().base,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_1, Message);
                                rt::temp!(t_4, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::ctor(t_1.p());
                                let a_2 = t_1.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_3.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc"
                                            .as_ptr(),
                                        __size_: 67,
                                        _of: std::marker::PhantomData,
                                    },
                                    77,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_4.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsMap(*maps[j])".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_4.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_3.live(), a_2);
                            }
                        }
                    }
                    j = j.wrapping_add(1);
                }
            }
            if __Cr_op_eq_T_T_6fbb5::<InlineCacheState, InlineCacheState>(
                unordered_set_i32::find_InlineCacheState_ref(&raw mut found_states, &raw const state),
                unordered_set_i32::__Cr_end_58833(&raw mut found_states),
            ) {
                unordered_set_i32::__Cr_insert_T_3b24b(&raw mut found_states, &raw const state);
                if Self::AllRequiredStatesSeen(this, &raw const found_states) {
                    // We are finished.
                    break;
                }
            }
        }
        if !Self::AllRequiredStatesSeen(this, &raw const found_states) {
            // Repeat the exercise with an explicit handshaking protocol. This ensures
            // at least coverage of the necessary code paths even though it is
            // avoiding actual concurrency. I found that in test runs, there is always
            // one or two bots that have a thread interleaving that doesn't allow all
            // states to be seen. This is for that situation.
            Semaphore::Wait((*this).vector_ready_);
            rt::fprintf(*stderr.p(), c"Worker beginning to check for uninitialized\n".as_ptr(), rt::va!());
            {
                rt::local!(nexus, FeedbackNexus);
                FeedbackNexus::ctor_Handle_FeedbackVector(
                    nexus,
                    (*this).feedback_vector_,
                    slot,
                    &raw const nexus_config,
                );
                let state = FeedbackNexus::ic_state(nexus);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                        &raw mut gtest_ar,
                        c"state".as_ptr(),
                        c"InlineCacheState::UNINITIALIZED".as_ptr(),
                        &raw const state,
                        &inline_cache_state::UNINITIALIZED,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                                101,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
            }
            Semaphore::Signal((*this).vector_consumed_);
            Semaphore::Wait((*this).vector_ready_);
            rt::fprintf(*stderr.p(), c"Worker beginning to check for monomorphic\n".as_ptr(), rt::va!());
            {
                rt::local!(nexus, FeedbackNexus);
                FeedbackNexus::ctor_Handle_FeedbackVector(
                    nexus,
                    (*this).feedback_vector_,
                    slot,
                    &raw const nexus_config,
                );
                let state = FeedbackNexus::ic_state(nexus);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                        &raw mut gtest_ar,
                        c"state".as_ptr(),
                        c"InlineCacheState::MONOMORPHIC".as_ptr(),
                        &raw const state,
                        &inline_cache_state::MONOMORPHIC,
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_8, Message);
                            rt::temp!(t_10, AssertHelper);
                            Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const Message;
                            AssertHelper::ctor(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                                109,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                rt::local!(maps, MapHandles);
                MapHandles::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(maps, isolate);
                let _maps_2 = rt::guard(maps);
                FeedbackNexus::ExtractMaps(nexus, maps);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsMap_Tagged_HeapObject(
                            (*MapHandles::op_index(maps, 0)).internal_op_deref_const_6bcd5().base,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_14, string);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc"
                                        .as_ptr(),
                                    __size_: 67,
                                    _of: std::marker::PhantomData,
                                },
                                112,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_14.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsMap(*maps[0])".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_14.live()
                                }),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
            }
            Semaphore::Signal((*this).vector_consumed_);
            Semaphore::Wait((*this).vector_ready_);
            rt::fprintf(*stderr.p(), c"Worker beginning to check for polymorphic\n".as_ptr(), rt::va!());
            {
                rt::local!(nexus, FeedbackNexus);
                FeedbackNexus::ctor_Handle_FeedbackVector(
                    nexus,
                    (*this).feedback_vector_,
                    slot,
                    &raw const nexus_config,
                );
                let state = FeedbackNexus::ic_state(nexus);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                        &raw mut gtest_ar,
                        c"state".as_ptr(),
                        c"InlineCacheState::POLYMORPHIC".as_ptr(),
                        &raw const state,
                        &inline_cache_state::POLYMORPHIC,
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_15, Message);
                            rt::temp!(t_17, AssertHelper);
                            Message::ctor(t_15.p());
                            let a_16 = t_15.live() as *const Message;
                            AssertHelper::ctor(
                                t_17.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                                120,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_17.live(), a_16);
                        }
                    }
                }
                rt::local!(maps, MapHandles);
                MapHandles::ctor::<Isolate, { base_kInlineSize_b0ac7 }>(maps, isolate);
                let _maps_3 = rt::guard(maps);
                FeedbackNexus::ExtractMaps(nexus, maps);
                let mut i: u32 = 0;
                while (i as usize) < MapHandles::size(maps) {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(IsMap_Tagged_HeapObject(
                                (*MapHandles::op_index(maps, i as usize)).internal_op_deref_const_6bcd5().base,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_18, Message);
                                rt::temp!(t_21, string);
                                rt::temp!(t_20, AssertHelper);
                                Message::ctor(t_18.p());
                                let a_19 = t_18.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_20.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc"
                                            .as_ptr(),
                                        __size_: 67,
                                        _of: std::marker::PhantomData,
                                    },
                                    124,
                                    string::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_21.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsMap(*maps[i])".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_21.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_20.live(), a_19);
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            Semaphore::Signal((*this).vector_consumed_);
            Semaphore::Wait((*this).vector_ready_);
            rt::fprintf(*stderr.p(), c"Worker beginning to check for megamorphic\n".as_ptr(), rt::va!());
            {
                rt::local!(nexus, FeedbackNexus);
                FeedbackNexus::ctor_Handle_FeedbackVector(
                    nexus,
                    (*this).feedback_vector_,
                    slot,
                    &raw const nexus_config,
                );
                let state = FeedbackNexus::ic_state(nexus);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                        &raw mut gtest_ar,
                        c"state".as_ptr(),
                        c"InlineCacheState::MEGAMORPHIC".as_ptr(),
                        &raw const state,
                        &inline_cache_state::MEGAMORPHIC,
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_22, Message);
                            rt::temp!(t_24, AssertHelper);
                            Message::ctor(t_22.p());
                            let a_23 = t_22.live() as *const Message;
                            AssertHelper::ctor(
                                t_24.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                                133,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
            }
        }
        __atomic_base_bool_0::store(all_states_seen.p() as *mut __atomic_base_bool_0, true, memory_order_release);
        Semaphore::Signal((*this).vector_consumed_);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!(*this).ph_.to_bool()),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!ph_".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        unique_ptr_PersistentHandles::op_assign_unique_ptr_PersistentHandles_ref(
            &raw mut (*this).ph_,
            &mut rt::scoped(LocalHeap::DetachPersistentHandles(local_heap)).0,
        );
    }
}

pub unsafe fn CheckedWait(semaphore: *mut Semaphore) {
    while !__atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
        all_states_seen.p() as *const __atomic_base_bool_0,
        memory_order_acquire,
    ) {
        if Semaphore::WaitFor(semaphore, &TimeDelta::FromMilliseconds(1)) {
            break;
        }
    }
}

/// Verify that a LoadIC can be cycled through different states and safely
/// read on a background thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentFeedbackVectorTest_CheckLoadICStates_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentFeedbackVectorTest_CheckLoadICStates_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentFeedbackVectorTest_CheckLoadICStates_Test),
    pub delete: unsafe fn(*mut ConcurrentFeedbackVectorTest_CheckLoadICStates_Test),
    pub SetUp: unsafe fn(*mut ConcurrentFeedbackVectorTest_CheckLoadICStates_Test),
    pub TearDown: unsafe fn(*mut ConcurrentFeedbackVectorTest_CheckLoadICStates_Test),
    pub TestBody: unsafe fn(*mut ConcurrentFeedbackVectorTest_CheckLoadICStates_Test),
    pub Setup:
        unsafe fn(*mut ConcurrentFeedbackVectorTest_CheckLoadICStates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentFeedbackVectorTest_CheckLoadICStates_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentFeedbackVectorTest_CheckLoadICStates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentFeedbackVectorTest_CheckLoadICStates_Test_vtable {
        destroy: ConcurrentFeedbackVectorTest_CheckLoadICStates_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentFeedbackVectorTest_CheckLoadICStates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentFeedbackVectorTest_CheckLoadICStates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentFeedbackVectorTest_CheckLoadICStates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentFeedbackVectorTest_CheckLoadICStates_Test_VTABLE.0.0.slots as *const rt::Table;
        // Verify that a LoadIC can be cycled through different states and safely
        // read on a background thread.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy_feedback_allocation, false);
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let o1 = internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"o1 = { bar: {} };".as_ptr(),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let o2 = internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"o2 = { baz: 3, bar: 3 };".as_ptr(),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let o3 = internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"o3 = { blu: 3, baz: 3, bar: 3 };".as_ptr(),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let o4 = internal_Cast_T_SourceLocation_520_cef79::<Object, HeapObject>(
            Utils::OpenDirectHandle_Data_ptr(
                Local::<Value>::op_deref(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"o4 = { ble: 3, blu: 3, baz: 3, bar: 3 };".as_ptr(),
                )) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo(o) {  let a = o.bar;  return a;}foo(o1);foo;".as_ptr(),
        );
        let function = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
            Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const result) as *const Data, false),
            SourceLocation::CurrentIfDebug(),
        );
        let vector = Handle::<FeedbackVector>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::feedback_vector(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let slot = FeedbackSlot::new_i32(0);
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(
            nexus,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            vector,
            slot,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsLoadICKind(FeedbackNexus::kind(nexus))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsLoadICKind(nexus.kind())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"InlineCacheState::MONOMORPHIC".as_ptr(),
                c"nexus.ic_state()".as_ptr(),
                &inline_cache_state::MONOMORPHIC,
                &FeedbackNexus::ic_state(nexus),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        FeedbackNexus::ConfigureUninitialized(nexus);
        // Now the basic environment is set up. Start the worker thread.
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        rt::local!(vector_ready, Semaphore);
        Semaphore::ctor(vector_ready, 0);
        let _vector_ready = rt::guard(vector_ready);
        rt::local!(vector_consumed, Semaphore);
        Semaphore::ctor(vector_consumed, 0);
        let _vector_consumed = rt::guard(vector_consumed);
        let persistent_vector = internal_Cast_T_SourceLocation_520_d4b93::<FeedbackVector, FeedbackVector>(
            PersistentHandles::NewHandle_44::<FeedbackVector>(ph.op_arrow(), vector),
            SourceLocation::CurrentIfDebug(),
        );
        let p_8 =
            rt::operator_new(size_of::<FeedbackVectorExplorationThread>()) as *mut FeedbackVectorExplorationThread;
        FeedbackVectorExplorationThread::ctor(
            p_8,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            sema_started,
            vector_ready,
            vector_consumed,
            unique_ptr_PersistentHandles::new(&raw mut ph),
            persistent_vector,
        );
        let mut thread = unique_ptr_FeedbackVectorExplorationThread::new_165(p_8);
        let _thread = rt::guard(&raw mut thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Thread::Start(thread.op_arrow() as *mut Thread)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        203,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Semaphore::Wait(sema_started);
        // Cycle the IC through all states repeatedly.

        // {dummy_handler} is just an arbitrary value to associate with a map in order
        // to fill in the feedback vector slots in a minimally acceptable way.
        let dummy_handler = MaybeObjectDirectHandle::new_Object(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(10).base),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        for i in 0..kCycles {
            if __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
                all_states_seen.p() as *const __atomic_base_bool_0,
                memory_order_acquire,
            ) {
                break;
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                    &raw mut gtest_ar,
                    c"InlineCacheState::UNINITIALIZED".as_ptr(),
                    c"nexus.ic_state()".as_ptr(),
                    &inline_cache_state::UNINITIALIZED,
                    &FeedbackNexus::ic_state(nexus),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_13, Message);
                        rt::temp!(t_15, AssertHelper);
                        Message::ctor(t_13.p());
                        let a_14 = t_13.live() as *const Message;
                        AssertHelper::ctor(
                            t_15.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            215,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            if i == kCycles - 1 {
                // If we haven't seen all states by the last attempt, enter an explicit
                // handshaking mode.
                Semaphore::Signal(vector_ready);
                CheckedWait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring monomorphic\n".as_ptr(), rt::va!());
            }
            FeedbackNexus::ConfigureMonomorphic(
                nexus,
                DirectHandle::<Name>::new(),
                DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                    HeapObject::map(o1.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                ),
                &raw const dummy_handler,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                    &raw mut gtest_ar,
                    c"InlineCacheState::MONOMORPHIC".as_ptr(),
                    c"nexus.ic_state()".as_ptr(),
                    &inline_cache_state::MONOMORPHIC,
                    &FeedbackNexus::ic_state(nexus),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            226,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            if i == kCycles - 1 {
                Semaphore::Signal(vector_ready);
                CheckedWait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring polymorphic\n".as_ptr(), rt::va!());
            }
            // Go polymorphic.
            rt::local!(map_and_handlers, MapsAndHandlers);
            MapsAndHandlers::ctor(
                map_and_handlers,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _map_and_handlers = rt::guard(map_and_handlers);
            MapsAndHandlers::emplace_back(
                map_and_handlers,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(o1.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                ),
                dummy_handler,
            );
            MapsAndHandlers::emplace_back(
                map_and_handlers,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(o2.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                ),
                dummy_handler,
            );
            MapsAndHandlers::emplace_back(
                map_and_handlers,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(o3.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                ),
                dummy_handler,
            );
            MapsAndHandlers::emplace_back(
                map_and_handlers,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(o4.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                ),
                dummy_handler,
            );
            FeedbackNexus::ConfigurePolymorphic(nexus, DirectHandle::<Name>::new(), map_and_handlers);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                    &raw mut gtest_ar,
                    c"InlineCacheState::POLYMORPHIC".as_ptr(),
                    c"nexus.ic_state()".as_ptr(),
                    &inline_cache_state::POLYMORPHIC,
                    &FeedbackNexus::ic_state(nexus),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            245,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            if i == kCycles - 1 {
                Semaphore::Signal(vector_ready);
                CheckedWait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread configuring megamorphic\n".as_ptr(), rt::va!());
            }
            // Go Megamorphic
            FeedbackNexus::ConfigureMegamorphic(nexus);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                    &raw mut gtest_ar,
                    c"InlineCacheState::MEGAMORPHIC".as_ptr(),
                    c"nexus.ic_state()".as_ptr(),
                    &inline_cache_state::MEGAMORPHIC,
                    &FeedbackNexus::ic_state(nexus),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            255,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            if i == kCycles - 1 {
                Semaphore::Signal(vector_ready);
                CheckedWait(vector_consumed);
                rt::fprintf(*stderr.p(), c"Main thread finishing\n".as_ptr(), rt::va!());
            }
            FeedbackNexus::ConfigureUninitialized(nexus);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
                        all_states_seen.p() as *const __atomic_base_bool_0,
                        memory_order_acquire,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        266,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"all_states_seen.load(std::memory_order_acquire)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentFeedbackVectorTest_CheckLoadICStates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentFeedbackVectorTest_CheckLoadICStates_Test_test_info_() {
    *ConcurrentFeedbackVectorTest_CheckLoadICStates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cb63);
        string::ctor_0(t_1.p(), c"ConcurrentFeedbackVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckLoadICStates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-feedback-vector-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_cb63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ConcurrentFeedbackVectorTest_CheckLoadICStates_Test>>(
                    TestFactoryImpl::<ConcurrentFeedbackVectorTest_CheckLoadICStates_Test>::internal_new_bbe15(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentFeedbackVectorTest_CheckLoadICStates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
