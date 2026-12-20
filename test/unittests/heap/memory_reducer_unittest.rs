// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/memory-reducer-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::fast::scope::New;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{Isolate, IsolatePriority};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, Task, TaskPriority, TaskRunner,
    TaskVtable, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrIdleTask, UniquePtrJobHandle, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest,
    UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest,
    UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest,
    UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest,
    UniquePtrMemoryReducerFromDoneToDoneTest, UniquePtrMemoryReducerFromDoneToWaitTest,
    UniquePtrMemoryReducerFromRunToDoneTest, UniquePtrMemoryReducerFromRunToRunTest,
    UniquePtrMemoryReducerFromRunToWaitTest, UniquePtrMemoryReducerFromWaitToDoneTest,
    UniquePtrMemoryReducerFromWaitToRunTest, UniquePtrMemoryReducerFromWaitToWaitTest, UniquePtrScopedBlockingCall,
    UniquePtrScopedBoostablePriority, UniquePtrTask, UniquePtrTracingController, allocator, default_delete,
    eq_unique_ptr, make_shared_2, make_unique, shared_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::opaque::{PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq_3, check_ge_2, check_not_null, unreachable, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector, TAGGED_SIZE,
};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{GCFlag, Heap};
use crate::src::heap::heap_controller::{HeapLimits, V8HeapTrait};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::memory_reducer::{
    COMMITTED_MEMORY_DELTA, COMMITTED_MEMORY_FACTOR, LimitBasedMemoryReducer, MemoryReducer, MemoryReducerEvent,
    MemoryReducerEventType, MemoryReducerId, MemoryReducerState, SHORT_DELAY_MS, WATCHDOG_DELAY_MS,
};
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_345_VALUE, SOURCE_LOCATION_IMPL_536_VALUE,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_embedder_stack_state;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_with_memory_reducer_mock_platform_mixin;
use crate::test_::unittests::heap::heap_utils::{
    ManualGCScope,
    WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
};
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithDefaultPlatformMixinVtable,
    WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

pub unsafe fn mark_compact_event(
    time_ms: f64,
    next_gc_likely_to_collect_more: bool,
    committed_memory: usize,
) -> MemoryReducerEvent {
    let mut event = rt::room!(MemoryReducerEvent);
    event.type_ = MemoryReducerEventType::MarkCompact;
    event.time_ms = time_ms;
    event.next_gc_likely_to_collect_more = next_gc_likely_to_collect_more;
    event.committed_memory = committed_memory;
    event
}

pub unsafe fn mark_compact_event_garbage_left(time_ms: f64, committed_memory: usize) -> MemoryReducerEvent {
    mark_compact_event(time_ms, true, committed_memory)
}

pub unsafe fn mark_compact_event_no_garbage_left(time_ms: f64, committed_memory: usize) -> MemoryReducerEvent {
    mark_compact_event(time_ms, false, committed_memory)
}

pub unsafe fn timer_event(
    time_ms: f64,
    should_start_incremental_gc: bool,
    can_start_incremental_gc: bool,
) -> MemoryReducerEvent {
    let mut event = rt::room!(MemoryReducerEvent);
    event.type_ = MemoryReducerEventType::Timer;
    event.time_ms = time_ms;
    event.should_start_incremental_gc = should_start_incremental_gc;
    event.can_start_incremental_gc = can_start_incremental_gc;
    event
}

pub unsafe fn timer_event_low_allocation_rate(time_ms: f64) -> MemoryReducerEvent { timer_event(time_ms, true, true) }

pub unsafe fn timer_event_high_allocation_rate(time_ms: f64) -> MemoryReducerEvent { timer_event(time_ms, false, true) }

pub unsafe fn timer_event_pending_gc(time_ms: f64) -> MemoryReducerEvent { timer_event(time_ms, true, false) }

pub unsafe fn possible_garbage_event(time_ms: f64) -> MemoryReducerEvent {
    let mut event = rt::room!(MemoryReducerEvent);
    event.type_ = MemoryReducerEventType::PossibleGarbage;
    event.time_ms = time_ms;
    event
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromDoneToDoneTest {
    pub base: Test,
}

impl MemoryReducerFromDoneToDoneTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut state0 = MemoryReducerState::create_done(1.0, 0);
        let mut state1 = MemoryReducer::step(&raw const state0, &timer_event_low_allocation_rate(0.0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &timer_event_high_allocation_rate(0.0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &timer_event_pending_gc(0.0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(
            &raw const state0,
            &mark_compact_event_garbage_left(0.0, (*COMMITTED_MEMORY_DELTA.p()).wrapping_sub(1)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state0 = MemoryReducerState::create_done(1.0, (1000 * MB) as usize);
        state1 = MemoryReducer::step(
            &raw const state0,
            &mark_compact_event_garbage_left(
                0.0,
                rt::f64_to_usize((1000 * MB) as f64 * *COMMITTED_MEMORY_FACTOR.p()).wrapping_sub(1),
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryReducerFromDoneToDoneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromDoneToDone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                83,
            ),
            UniquePtrMemoryReducerFromDoneToDoneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryReducerFromDoneToDoneTest>>(
                    TestFactoryImplVtable::<MemoryReducerFromDoneToDoneTest>::new_memory_reducer_from_done_to_done_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducerFromDoneToDoneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_REDUCER_FROM_DONE_TO_DONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromDoneToDoneTestVtable {
    pub destroy: unsafe fn(*mut MemoryReducerFromDoneToDoneTest),
    pub delete: unsafe fn(*mut MemoryReducerFromDoneToDoneTest),
    pub set_up: unsafe fn(*mut MemoryReducerFromDoneToDoneTest),
    pub tear_down: unsafe fn(*mut MemoryReducerFromDoneToDoneTest),
    pub test_body: unsafe fn(*mut MemoryReducerFromDoneToDoneTest),
    pub setup: unsafe fn(*mut MemoryReducerFromDoneToDoneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REDUCER_FROM_DONE_TO_DONE_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryReducerFromDoneToDoneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducerFromDoneToDoneTestVtable {
        destroy: MemoryReducerFromDoneToDoneTest::destroy,
        delete: |p0| unsafe {
            MemoryReducerFromDoneToDoneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryReducerFromDoneToDoneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromDoneToWaitTest {
    pub base: Test,
}

impl MemoryReducerFromDoneToWaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        let mut state0 = MemoryReducerState::create_done(1.0, 0);
        let mut state1 =
            MemoryReducer::step(&raw const state0, &mark_compact_event_garbage_left(2.0, *COMMITTED_MEMORY_DELTA.p()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"v8_flags.memory_reducer_delay_ms + 2".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &(*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32().wrapping_add(2),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &0,
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2,
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(
            &raw const state0,
            &mark_compact_event_no_garbage_left(2.0, *COMMITTED_MEMORY_DELTA.p()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"v8_flags.memory_reducer_delay_ms + 2".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &(*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32().wrapping_add(2),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &0,
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2,
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &possible_garbage_event(0.0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<FlagValue<u32>, f64>(
                &raw mut gtest_ar,
                c"v8_flags.gc_memory_reducer_start_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &raw const (*V8_FLAGS.p()).gc_memory_reducer_start_delay_ms,
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &0,
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducerState::last_gc_time_ms(&raw const state0),
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state0 = MemoryReducerState::create_done(1.0, (1000 * MB) as usize);
        state1 = MemoryReducer::step(
            &raw const state0,
            &mark_compact_event_garbage_left(2.0, rt::f64_to_usize((1000 * MB) as f64 * *COMMITTED_MEMORY_FACTOR.p())),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"v8_flags.memory_reducer_delay_ms + 2".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &(*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32().wrapping_add(2),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &0,
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2,
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_REDUCER_FROM_DONE_TO_WAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_done_to_wait_test_test_info() {
    *MEMORY_REDUCER_FROM_DONE_TO_WAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryReducerFromDoneToWaitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromDoneToWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrMemoryReducerFromDoneToWaitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryReducerFromDoneToWaitTest>>(
                    TestFactoryImplVtable::<MemoryReducerFromDoneToWaitTest>::new_memory_reducer_from_done_to_wait_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducerFromDoneToWaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_REDUCER_FROM_DONE_TO_WAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromDoneToWaitTestVtable {
    pub destroy: unsafe fn(*mut MemoryReducerFromDoneToWaitTest),
    pub delete: unsafe fn(*mut MemoryReducerFromDoneToWaitTest),
    pub set_up: unsafe fn(*mut MemoryReducerFromDoneToWaitTest),
    pub tear_down: unsafe fn(*mut MemoryReducerFromDoneToWaitTest),
    pub test_body: unsafe fn(*mut MemoryReducerFromDoneToWaitTest),
    pub setup: unsafe fn(*mut MemoryReducerFromDoneToWaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REDUCER_FROM_DONE_TO_WAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryReducerFromDoneToWaitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducerFromDoneToWaitTestVtable {
        destroy: MemoryReducerFromDoneToWaitTest::destroy,
        delete: |p0| unsafe {
            MemoryReducerFromDoneToWaitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryReducerFromDoneToWaitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromWaitToWaitTest {
    pub base: Test,
}

impl MemoryReducerFromWaitToWaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        let mut state0 =
            MemoryReducerState::create_wait(MemoryReducer::max_number_of_gcs().wrapping_sub(1), 1000.0, 1.0);
        let mut state1 = MemoryReducer::step(&raw const state0, &possible_garbage_event(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"state0.next_gc_start_ms()".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &MemoryReducerState::next_gc_start_ms(&raw const state0),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(
            &raw const state0,
            &timer_event_low_allocation_rate(MemoryReducerState::next_gc_start_ms(&raw const state0) - 1.0),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"state0.next_gc_start_ms()".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &MemoryReducerState::next_gc_start_ms(&raw const state0),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &timer_event_high_allocation_rate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &timer_event_pending_gc(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &mark_compact_event_garbage_left(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"2000".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2000,
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &mark_compact_event_no_garbage_left(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"2000".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2000,
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state0 = MemoryReducerState::create_wait(MemoryReducer::max_number_of_gcs().wrapping_sub(1), 1000.0, 0.0);
        state1 = MemoryReducer::step(
            &raw const state0,
            &timer_event_high_allocation_rate((*WATCHDOG_DELAY_MS.p()).wrapping_add(1) as f64),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWatchdogDelayMs + 1 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &((*WATCHDOG_DELAY_MS.p()).wrapping_add(1) as u32)
                    .wrapping_add((*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducerState::last_gc_time_ms(&raw const state0),
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state0 = MemoryReducerState::create_wait(MemoryReducer::max_number_of_gcs().wrapping_sub(1), 1000.0, 1.0);
        state1 = MemoryReducer::step(&raw const state0, &timer_event_high_allocation_rate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, f64>(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*V8_FLAGS.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducerState::last_gc_time_ms(&raw const state0),
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_WAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_wait_to_wait_test_test_info() {
    *MEMORY_REDUCER_FROM_WAIT_TO_WAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryReducerFromWaitToWaitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromWaitToWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                152,
            ),
            UniquePtrMemoryReducerFromWaitToWaitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryReducerFromWaitToWaitTest>>(
                    TestFactoryImplVtable::<MemoryReducerFromWaitToWaitTest>::new_memory_reducer_from_wait_to_wait_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducerFromWaitToWaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_REDUCER_FROM_WAIT_TO_WAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromWaitToWaitTestVtable {
    pub destroy: unsafe fn(*mut MemoryReducerFromWaitToWaitTest),
    pub delete: unsafe fn(*mut MemoryReducerFromWaitToWaitTest),
    pub set_up: unsafe fn(*mut MemoryReducerFromWaitToWaitTest),
    pub tear_down: unsafe fn(*mut MemoryReducerFromWaitToWaitTest),
    pub test_body: unsafe fn(*mut MemoryReducerFromWaitToWaitTest),
    pub setup: unsafe fn(*mut MemoryReducerFromWaitToWaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_WAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryReducerFromWaitToWaitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducerFromWaitToWaitTestVtable {
        destroy: MemoryReducerFromWaitToWaitTest::destroy,
        delete: |p0| unsafe {
            MemoryReducerFromWaitToWaitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryReducerFromWaitToWaitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromWaitToRunTest {
    pub base: Test,
}

impl MemoryReducerFromWaitToRunTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        let state0 = MemoryReducerState::create_wait(0, 1000.0, 1.0);
        let mut state1 = MemoryReducer::step(
            &raw const state0,
            &timer_event_low_allocation_rate(MemoryReducerState::next_gc_start_ms(&raw const state0) + 1.0),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Run,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs() + 1".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0).wrapping_add(1),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(
            &raw const state0,
            &timer_event_high_allocation_rate((*WATCHDOG_DELAY_MS.p()).wrapping_add(2) as f64),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Run,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs() + 1".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0).wrapping_add(1),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_RUN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_wait_to_run_test_test_info() {
    *MEMORY_REDUCER_FROM_WAIT_TO_RUN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryReducerFromWaitToRunTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromWaitToRun".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                215,
            ),
            UniquePtrMemoryReducerFromWaitToRunTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryReducerFromWaitToRunTest>>(
                    TestFactoryImplVtable::<MemoryReducerFromWaitToRunTest>::new_memory_reducer_from_wait_to_run_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducerFromWaitToRunTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_REDUCER_FROM_WAIT_TO_RUN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromWaitToRunTestVtable {
    pub destroy: unsafe fn(*mut MemoryReducerFromWaitToRunTest),
    pub delete: unsafe fn(*mut MemoryReducerFromWaitToRunTest),
    pub set_up: unsafe fn(*mut MemoryReducerFromWaitToRunTest),
    pub tear_down: unsafe fn(*mut MemoryReducerFromWaitToRunTest),
    pub test_body: unsafe fn(*mut MemoryReducerFromWaitToRunTest),
    pub setup: unsafe fn(*mut MemoryReducerFromWaitToRunTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_RUN_TEST_VTABLE: rt::Const<(rt::VTable<MemoryReducerFromWaitToRunTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducerFromWaitToRunTestVtable {
            destroy: MemoryReducerFromWaitToRunTest::destroy,
            delete: |p0| unsafe {
                MemoryReducerFromWaitToRunTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemoryReducerFromWaitToRunTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromWaitToDoneTest {
    pub base: Test,
}

impl MemoryReducerFromWaitToDoneTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        if MemoryReducer::max_number_of_gcs() <= 1 {
            return;
        }
        let state0 = MemoryReducerState::create_wait(MemoryReducer::max_number_of_gcs(), 0.0, 1.0);
        let mut state1 = MemoryReducer::step(&raw const state0, &timer_event_low_allocation_rate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducerState::last_gc_time_ms(&raw const state0),
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &timer_event_high_allocation_rate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducerState::last_gc_time_ms(&raw const state0),
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &timer_event_pending_gc(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducerState::last_gc_time_ms(&raw const state0),
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_DONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_wait_to_done_test_test_info() {
    *MEMORY_REDUCER_FROM_WAIT_TO_DONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryReducerFromWaitToDoneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromWaitToDone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrMemoryReducerFromWaitToDoneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryReducerFromWaitToDoneTest>>(
                    TestFactoryImplVtable::<MemoryReducerFromWaitToDoneTest>::new_memory_reducer_from_wait_to_done_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducerFromWaitToDoneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_REDUCER_FROM_WAIT_TO_DONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromWaitToDoneTestVtable {
    pub destroy: unsafe fn(*mut MemoryReducerFromWaitToDoneTest),
    pub delete: unsafe fn(*mut MemoryReducerFromWaitToDoneTest),
    pub set_up: unsafe fn(*mut MemoryReducerFromWaitToDoneTest),
    pub tear_down: unsafe fn(*mut MemoryReducerFromWaitToDoneTest),
    pub test_body: unsafe fn(*mut MemoryReducerFromWaitToDoneTest),
    pub setup: unsafe fn(*mut MemoryReducerFromWaitToDoneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_DONE_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryReducerFromWaitToDoneTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducerFromWaitToDoneTestVtable {
        destroy: MemoryReducerFromWaitToDoneTest::destroy,
        delete: |p0| unsafe {
            MemoryReducerFromWaitToDoneTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryReducerFromWaitToDoneTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromRunToRunTest {
    pub base: Test,
}

impl MemoryReducerFromRunToRunTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        let state0 = MemoryReducerState::create_run(1);
        let mut state1 = MemoryReducer::step(&raw const state0, &timer_event_low_allocation_rate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Run,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &timer_event_high_allocation_rate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Run,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &timer_event_pending_gc(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Run,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state1 = MemoryReducer::step(&raw const state0, &possible_garbage_event(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Run,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        276,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_REDUCER_FROM_RUN_TO_RUN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_run_to_run_test_test_info() {
    *MEMORY_REDUCER_FROM_RUN_TO_RUN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryReducerFromRunToRunTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromRunToRun".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrMemoryReducerFromRunToRunTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryReducerFromRunToRunTest>>(
                    TestFactoryImplVtable::<MemoryReducerFromRunToRunTest>::new_memory_reducer_from_run_to_run_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducerFromRunToRunTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_REDUCER_FROM_RUN_TO_RUN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromRunToRunTestVtable {
    pub destroy: unsafe fn(*mut MemoryReducerFromRunToRunTest),
    pub delete: unsafe fn(*mut MemoryReducerFromRunToRunTest),
    pub set_up: unsafe fn(*mut MemoryReducerFromRunToRunTest),
    pub tear_down: unsafe fn(*mut MemoryReducerFromRunToRunTest),
    pub test_body: unsafe fn(*mut MemoryReducerFromRunToRunTest),
    pub setup: unsafe fn(*mut MemoryReducerFromRunToRunTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REDUCER_FROM_RUN_TO_RUN_TEST_VTABLE: rt::Const<(rt::VTable<MemoryReducerFromRunToRunTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducerFromRunToRunTestVtable {
            destroy: MemoryReducerFromRunToRunTest::destroy,
            delete: |p0| unsafe {
                MemoryReducerFromRunToRunTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemoryReducerFromRunToRunTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromRunToDoneTest {
    pub base: Test,
}

impl MemoryReducerFromRunToDoneTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        let started_gcs: i32 = if MemoryReducer::max_number_of_gcs() > 1 { 2 } else { 1 };
        let mut state0 = MemoryReducerState::create_run(started_gcs);
        let mut state1 = MemoryReducer::step(&raw const state0, &mark_compact_event_no_garbage_left(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"2000".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2000,
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        state0 = MemoryReducerState::create_run(MemoryReducer::max_number_of_gcs());
        state1 = MemoryReducer::step(&raw const state0, &mark_compact_event_garbage_left(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Done,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        293,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_REDUCER_FROM_RUN_TO_DONE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_run_to_done_test_test_info() {
    *MEMORY_REDUCER_FROM_RUN_TO_DONE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryReducerFromRunToDoneTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromRunToDone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                280,
            ),
            UniquePtrMemoryReducerFromRunToDoneTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryReducerFromRunToDoneTest>>(
                    TestFactoryImplVtable::<MemoryReducerFromRunToDoneTest>::new_memory_reducer_from_run_to_done_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducerFromRunToDoneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_REDUCER_FROM_RUN_TO_DONE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromRunToDoneTestVtable {
    pub destroy: unsafe fn(*mut MemoryReducerFromRunToDoneTest),
    pub delete: unsafe fn(*mut MemoryReducerFromRunToDoneTest),
    pub set_up: unsafe fn(*mut MemoryReducerFromRunToDoneTest),
    pub tear_down: unsafe fn(*mut MemoryReducerFromRunToDoneTest),
    pub test_body: unsafe fn(*mut MemoryReducerFromRunToDoneTest),
    pub setup: unsafe fn(*mut MemoryReducerFromRunToDoneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REDUCER_FROM_RUN_TO_DONE_TEST_VTABLE: rt::Const<(rt::VTable<MemoryReducerFromRunToDoneTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducerFromRunToDoneTestVtable {
            destroy: MemoryReducerFromRunToDoneTest::destroy,
            delete: |p0| unsafe {
                MemoryReducerFromRunToDoneTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemoryReducerFromRunToDoneTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromRunToWaitTest {
    pub base: Test,
}

impl MemoryReducerFromRunToWaitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        if MemoryReducer::max_number_of_gcs() <= 1 {
            return;
        }
        let mut state0 = MemoryReducerState::create_run(2);
        let mut state1 = MemoryReducerState::create_done(1.0, 0);
        if MemoryReducer::max_number_of_gcs() > 2 {
            state1 = MemoryReducer::step(&raw const state0, &mark_compact_event_garbage_left(2e03, 0));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                    &raw mut gtest_ar,
                    c"MemoryReducer::kWait".as_ptr(),
                    c"state1.id()".as_ptr(),
                    &MemoryReducerId::Wait,
                    &MemoryReducerState::id(&raw const state1),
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
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            306,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, f64>(
                    &raw mut gtest_ar,
                    c"2000 + MemoryReducer::kShortDelayMs".as_ptr(),
                    c"state1.next_gc_start_ms()".as_ptr(),
                    &2000i32.wrapping_add(*SHORT_DELAY_MS.p()),
                    &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            307,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"state0.started_gcs()".as_ptr(),
                    c"state1.started_gcs()".as_ptr(),
                    &MemoryReducerState::started_gcs(&raw const state0),
                    &MemoryReducerState::started_gcs(&raw const state1),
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
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            308,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, f64>(
                    &raw mut gtest_ar,
                    c"2000".as_ptr(),
                    c"state1.last_gc_time_ms()".as_ptr(),
                    &2000,
                    &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            309,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        state0 = MemoryReducerState::create_run(1);
        state1 = MemoryReducer::step(&raw const state0, &mark_compact_event_no_garbage_left(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MemoryReducerId, MemoryReducerId>(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducerId::Wait,
                &MemoryReducerState::id(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"2000 + MemoryReducer::kShortDelayMs".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000i32.wrapping_add(*SHORT_DELAY_MS.p()),
                &MemoryReducerState::next_gc_start_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducerState::started_gcs(&raw const state0),
                &MemoryReducerState::started_gcs(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, f64>(
                &raw mut gtest_ar,
                c"2000".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2000,
                &MemoryReducerState::last_gc_time_ms(&raw const state1),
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
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_REDUCER_FROM_RUN_TO_WAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_run_to_wait_test_test_info() {
    *MEMORY_REDUCER_FROM_RUN_TO_WAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryReducerFromRunToWaitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FromRunToWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    297,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                297,
            ),
            UniquePtrMemoryReducerFromRunToWaitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryReducerFromRunToWaitTest>>(
                    TestFactoryImplVtable::<MemoryReducerFromRunToWaitTest>::new_memory_reducer_from_run_to_wait_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducerFromRunToWaitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const MEMORY_REDUCER_FROM_RUN_TO_WAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerFromRunToWaitTestVtable {
    pub destroy: unsafe fn(*mut MemoryReducerFromRunToWaitTest),
    pub delete: unsafe fn(*mut MemoryReducerFromRunToWaitTest),
    pub set_up: unsafe fn(*mut MemoryReducerFromRunToWaitTest),
    pub tear_down: unsafe fn(*mut MemoryReducerFromRunToWaitTest),
    pub test_body: unsafe fn(*mut MemoryReducerFromRunToWaitTest),
    pub setup: unsafe fn(*mut MemoryReducerFromRunToWaitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_REDUCER_FROM_RUN_TO_WAIT_TEST_VTABLE: rt::Const<(rt::VTable<MemoryReducerFromRunToWaitTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducerFromRunToWaitTestVtable {
            destroy: MemoryReducerFromRunToWaitTest::destroy,
            delete: |p0| unsafe {
                MemoryReducerFromRunToWaitTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemoryReducerFromRunToWaitTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub delay: f64,
    pub task: UniquePtrTask,
}

impl MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TaskRunner::new(), delay: -1.0, task: UniquePtrTask::new() };
        this.base.vptr = &raw const MOCK_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrTask::destroy::<(), (), ()>(&raw mut (*this).task);
        TaskRunner::destroy(this as *mut TaskRunner);
    }
}

impl New for MockTaskRunner {
    #[inline(always)]
    unsafe fn new() -> Self { MockTaskRunner::new() }
}

impl Destroy<(), (), (), 0, 0, 0> for MockTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MockTaskRunner::destroy(this) }
}

impl MockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(this: *mut Self, mut task: UniquePtrTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        UniquePtrTask::assign_move::<(), ()>(&raw mut (*this).task, &raw mut task);
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        this: *mut Self,
        mut task: UniquePtrTask,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_task(
            this as *mut TaskRunner,
            UniquePtrTask::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_345_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: UniquePtrTask,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        (*this).delay = delay_in_seconds;
        TaskRunner::post_task(
            this as *mut TaskRunner,
            UniquePtrTask::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_536_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        this: *mut Self,
        mut task: UniquePtrTask,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Self::post_delayed_task_impl(this, UniquePtrTask::new_move(&raw mut task), delay_in_seconds, location);
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(this: *mut Self, mut task: UniquePtrIdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn pending_task(this: *const Self) -> bool {
        !eq_unique_ptr::<Task, default_delete<Task>>((*this).task, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn perform_task(this: *mut Self) {
        rt::scoped!(UniquePtrTask, task = UniquePtrTask::new_move(&raw mut (*this).task));
        let object = task.arrow();
        ((**(object as *const *const TaskVtable)).run)(object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut MockTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockTaskRunner),
    pub delete: unsafe fn(*mut MockTaskRunner),
    pub post_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
}

pub static MOCK_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockTaskRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockTaskRunnerVtable {
        idle_tasks_enabled: MockTaskRunner::idle_tasks_enabled,
        non_nestable_tasks_enabled: MockTaskRunner::non_nestable_tasks_enabled,
        non_nestable_delayed_tasks_enabled: MockTaskRunner::non_nestable_delayed_tasks_enabled,
        destroy: MockTaskRunner::destroy,
        delete: |p0| unsafe {
            MockTaskRunner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        post_task_impl: |p0, p1, p2| unsafe { MockTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2) },
        post_non_nestable_task_impl: |p0, p1, p2| unsafe {
            MockTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
        },
        post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
        },
        post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
        },
        post_idle_task_impl: |p0, p1, p2| unsafe { MockTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerMockPlatform {
    pub base: DefaultPlatform,
    pub save_flags: SaveFlags,
    pub default_platform: *mut Platform,
    pub task_runner: shared_ptr<MockTaskRunner>,
}

impl MemoryReducerMockPlatform {
    #[inline]
    pub unsafe fn construct(this: *mut Self, default_platform: *mut Platform) {
        DefaultPlatform::construct(
            this as *mut DefaultPlatform,
            0,
            IdleTaskSupport::Disabled,
            UniquePtrTracingController::new(),
            PriorityMode::DontApply,
        );
        (*this).base.base.vptr = &raw const MEMORY_REDUCER_MOCK_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::construct(&raw mut (*this).save_flags);
        (*this).default_platform = default_platform;
        (*this).task_runner = make_shared_2::<MockTaskRunner>();
        check_not_null!((*this).default_platform, c"(default_platform_) != nullptr");
        // The MemoryReducer is constructed alongside the Heap, which happens
        // before the test bodies are run. So, we choose which MemoryReducer we use
        // here.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).memory_reducer_limit_based, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_incremental_marking, false);
        DefaultPlatform::ensure_background_task_runner_initialized(this as *mut DefaultPlatform);
        V8::set_platform_for_testing(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if V8::get_current_platform() == this as *mut Platform {
            V8::set_platform_for_testing((*this).default_platform);
        }
        <shared_ptr<MockTaskRunner>>::destroy(&raw mut (*this).task_runner);
        SaveFlags::destroy(&raw mut (*this).save_flags);
        DefaultPlatform::destroy(this as *mut DefaultPlatform);
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        p1: *mut Isolate,
        p2: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::from_shared_ptr::<MockTaskRunner>((*this).task_runner)
    }

    #[inline]
    pub unsafe fn pending_task(this: *const Self) -> bool { MockTaskRunner::pending_task((*this).task_runner.arrow()) }

    #[inline]
    pub unsafe fn perform_task(this: *mut Self) { MockTaskRunner::perform_task((*this).task_runner.arrow()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerMockPlatformVtable {
    pub destroy: unsafe fn(*mut MemoryReducerMockPlatform),
    pub delete: unsafe fn(*mut MemoryReducerMockPlatform),
    pub get_page_allocator: unsafe fn(*mut MemoryReducerMockPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut MemoryReducerMockPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut MemoryReducerMockPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut MemoryReducerMockPlatform),
    pub number_of_worker_threads: unsafe fn(*mut MemoryReducerMockPlatform) -> i32,
    pub get_foreground_task_runner:
        unsafe fn(*mut MemoryReducerMockPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut MemoryReducerMockPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope: unsafe fn(*mut MemoryReducerMockPlatform) -> UniquePtrScopedBoostablePriority,
    pub create_blocking_scope: unsafe fn(*mut MemoryReducerMockPlatform, i32) -> UniquePtrScopedBlockingCall,
    pub monotonically_increasing_time: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MemoryReducerMockPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MemoryReducerMockPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MemoryReducerMockPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MemoryReducerMockPlatform),
    pub get_high_allocation_throughput_observer:
        unsafe fn(*mut MemoryReducerMockPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl:
        unsafe fn(*mut MemoryReducerMockPlatform, u8, usize, *const SourceLocation) -> UniquePtrJobHandle,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MemoryReducerMockPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl:
        unsafe fn(*mut MemoryReducerMockPlatform, u8, usize, f64, *const SourceLocation),
}

pub static MEMORY_REDUCER_MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MemoryReducerMockPlatformVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducerMockPlatformVtable {
            destroy: MemoryReducerMockPlatform::destroy,
            delete: |p0| unsafe {
                MemoryReducerMockPlatform::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_page_allocator: |p0| unsafe { DefaultPlatform::get_page_allocator(p0 as *mut DefaultPlatform) },
            get_thread_isolated_allocator: |p0| unsafe {
                DefaultPlatform::get_thread_isolated_allocator(p0 as *mut DefaultPlatform)
            },
            get_zero_segment_size: |p0| unsafe { DefaultPlatform::get_zero_segment_size(p0 as *mut DefaultPlatform) },
            on_critical_memory_pressure: |p0| unsafe { Platform::on_critical_memory_pressure(p0 as *mut Platform) },
            number_of_worker_threads: |p0| unsafe {
                DefaultPlatform::number_of_worker_threads(p0 as *mut DefaultPlatform)
            },
            get_foreground_task_runner: |p0, p1, p2| unsafe {
                MemoryReducerMockPlatform::get_foreground_task_runner(p0, p1, TaskPriority::task_priority(p2))
            },
            idle_tasks_enabled: |p0, p1| unsafe { DefaultPlatform::idle_tasks_enabled(p0 as *mut DefaultPlatform, p1) },
            create_boostable_priority_scope: |p0| unsafe {
                Platform::create_boostable_priority_scope(p0 as *mut Platform)
            },
            create_blocking_scope: |p0, p1| unsafe {
                Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::blocking_type(p1))
            },
            monotonically_increasing_time: |p0| unsafe {
                DefaultPlatform::monotonically_increasing_time(p0 as *mut DefaultPlatform)
            },
            current_clock_time_milliseconds: |p0| unsafe {
                Platform::current_clock_time_milliseconds(p0 as *mut Platform)
            },
            current_clock_time_millis: |p0| unsafe {
                DefaultPlatform::current_clock_time_millis(p0 as *mut DefaultPlatform)
            },
            current_clock_time_milliseconds_high_resolution: |p0| unsafe {
                Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
            },
            get_stack_trace_printer: |p0| unsafe {
                DefaultPlatform::get_stack_trace_printer(p0 as *mut DefaultPlatform)
            },
            get_tracing_controller: |p0| unsafe { DefaultPlatform::get_tracing_controller(p0 as *mut DefaultPlatform) },
            dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
            get_high_allocation_throughput_observer: |p0| unsafe {
                Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
            },
            create_job_impl: |p0, p1, p2, p3| unsafe {
                DefaultPlatform::create_job_impl(
                    p0 as *mut DefaultPlatform,
                    TaskPriority::task_priority(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
                DefaultPlatform::post_task_on_worker_thread_impl(
                    p0 as *mut DefaultPlatform,
                    TaskPriority::task_priority(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
                DefaultPlatform::post_delayed_task_on_worker_thread_impl(
                    p0 as *mut DefaultPlatform,
                    TaskPriority::task_priority(p1),
                    rt::same_bytes(p2),
                    p3,
                    p4,
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMemoryReducerMockPlatformMixin {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub mock_platform: MemoryReducerMockPlatform,
}

impl WithMemoryReducerMockPlatformMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        MemoryReducerMockPlatform::destroy(&raw mut (*this).mock_platform);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        MemoryReducerMockPlatform::construct(
            &raw mut (*this).mock_platform,
            WithDefaultPlatformMixinVtable::<Test>::platform(this as *const WithDefaultPlatformMixinVtable<Test>),
        );
    }

    #[inline]
    pub unsafe fn mock_platform(this: *mut Self) -> *mut MemoryReducerMockPlatform { &raw mut (*this).mock_platform }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMemoryReducerMockPlatformMixinVtable {
    pub destroy: unsafe fn(*mut WithMemoryReducerMockPlatformMixin),
    pub delete: unsafe fn(*mut WithMemoryReducerMockPlatformMixin),
    pub set_up: unsafe fn(*mut WithMemoryReducerMockPlatformMixin),
    pub tear_down: unsafe fn(*mut WithMemoryReducerMockPlatformMixin),
    pub test_body: unsafe fn(*mut WithMemoryReducerMockPlatformMixin),
    pub setup: unsafe fn(*mut WithMemoryReducerMockPlatformMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithMemoryReducerMockPlatformMixinVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithMemoryReducerMockPlatformMixinVtable {
        destroy: WithMemoryReducerMockPlatformMixin::destroy,
        delete: |p0| unsafe {
            WithMemoryReducerMockPlatformMixin::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest {
    pub base: WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>,
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).incremental_marking.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false); // For simulate_full_space.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_incremental_marking, false);
        FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).memory_reducer_delay_ms, 0);
        let i_isolate = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
            >,
        );
        let heap = WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let platform =
            WithMemoryReducerMockPlatformMixin::mock_platform(this as *mut WithMemoryReducerMockPlatformMixin);
        let marking = Heap::incremental_marking(heap);
        let memory_reducer = Heap::memory_reducer(heap) as *mut LimitBasedMemoryReducer;
        Heap::collect_garbage(
            heap,
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
        );
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"memory_reducer->is_scheduled()");
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::simulate_full_space(Heap::old_space(heap) as *mut PagedSpace);
        FactoryBase::<Factory>::new_fixed_array(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            (V8HeapTrait::MINIMUM_ALLOCATION_LIMIT_GROWING_STEP / TAGGED_SIZE as usize) as u32,
            AllocationType::Old,
            AllocationHint::new(),
        );
        // Run the MemoryReducer task.
        MemoryReducerMockPlatform::perform_task(platform);
        // Check that we do a GC here, and reschedule memory reducer.
        check!(!IncrementalMarking::is_stopped(marking), c"!marking->IsStopped()");
        check!(Heap::should_reduce_memory(heap), c"heap->ShouldReduceMemory()");
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
        check!(IncrementalMarking::is_major_marking(marking), c"marking->IsMajorMarking()");
        while IncrementalMarking::is_major_marking(marking) {
            MemoryReducerMockPlatform::perform_task(platform);
        }
        check!(IncrementalMarking::is_stopped(marking), c"marking->IsStopped()");
        let _cmp = cmp_eq_impl_embedder_stack_state(
            EmbedderStackState::NoHeapPointers,
            HeapBase::stack_state_of_prev_gc(HeapBase::from(CppHeap::get_heap_handle(Heap::cpp_heap(heap)))),
        );
        rt::check!(_cmp, v8_fatal, c"cppgc::EmbedderStackState::kNoHeapPointers == cppgc::internal::HeapBase::From(heap->cpp_heap()->GetHeapHandle()) .stack_state_of_prev_gc()");
        // We did a GC, so memory reducer should be rescheduled.
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"memory_reducer->is_scheduled()");
        // Run the memory reducer task. Since we haven't allocated since the last
        // GC, this should not reschedule.
        MemoryReducerMockPlatform::perform_task(platform);
        check!(!MemoryReducerMockPlatform::pending_task(platform), c"!platform.PendingTask()");
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
        check!(IncrementalMarking::is_stopped(marking), c"marking->IsStopped()");
    }
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_TRIGGERS_GC_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_limit_based_memory_reducer_test_limit_based_memory_reducer_triggers_gc_test_test_info() {
    *LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_TRIGGERS_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LimitBasedMemoryReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"LimitBasedMemoryReducerTriggersGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 431);
            t_2.live()
        }, get_type_id_with_memory_reducer_mock_platform_mixin(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), 431), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), 431), UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest>>(TestFactoryImplVtable::<LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest>::new_limit_based_memory_reducer_test_limit_based_memory_reducer_triggers_gc_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_TRIGGERS_GC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTestVtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest),
    pub set_up: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest),
    pub tear_down: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest),
    pub test_body: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest),
    pub setup: unsafe fn(
        *mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_TRIGGERS_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTestVtable {
        destroy: LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest::destroy,
        delete: |p0| unsafe {
            LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest {
    pub base: WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>,
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() || !(*V8_FLAGS.p()).memory_reducer.to_bool() {
            return;
        }
        FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).memory_reducer_delay_ms, 0);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
                >
            ))
        );
        let heap = WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let platform =
            WithMemoryReducerMockPlatformMixin::mock_platform(this as *mut WithMemoryReducerMockPlatformMixin);
        let memory_reducer = Heap::memory_reducer(heap) as *mut LimitBasedMemoryReducer;
        HeapLimits::update_consumed_after_gc(Heap::limits(heap));
        check!(!MemoryReducerMockPlatform::pending_task(platform), c"!platform.PendingTask()");
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
        // Trigger MemoryReducer and run a GC.
        LimitBasedMemoryReducer::notify_mark_compact(memory_reducer, 0);
        check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"memory_reducer->is_scheduled()");
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        MemoryReducerMockPlatform::perform_task(platform);
        // We did not do a GC, so don't reschedule.
        check!(!MemoryReducerMockPlatform::pending_task(platform), c"!platform.PendingTask()");
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
    }
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_NOTIFY_MARK_COMPACT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_limit_based_memory_reducer_test_limit_based_memory_reducer_notify_mark_compact_test_test_info() {
    *LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_NOTIFY_MARK_COMPACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LimitBasedMemoryReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"LimitBasedMemoryReducerNotifyMarkCompact".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 487);
            t_2.live()
        }, get_type_id_with_memory_reducer_mock_platform_mixin(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), 487), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), 487), UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest>>(TestFactoryImplVtable::<LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest>::new_limit_based_memory_reducer_test_limit_based_memory_reducer_notify_mark_compact_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_NOTIFY_MARK_COMPACT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTestVtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest),
    pub set_up: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest),
    pub tear_down: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest),
    pub test_body: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest),
    pub setup: unsafe fn(
        *mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_NOTIFY_MARK_COMPACT_TEST_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTestVtable {
        destroy: LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest::destroy,
        delete: |p0| unsafe {
            LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest {
    pub base: WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>,
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() || !(*V8_FLAGS.p()).memory_reducer.to_bool() {
            return;
        }
        FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).memory_reducer_delay_ms, 0);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
                >
            ))
        );
        let isolate = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
            >,
        );
        let heap = WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let platform =
            WithMemoryReducerMockPlatformMixin::mock_platform(this as *mut WithMemoryReducerMockPlatformMixin);
        let memory_reducer = Heap::memory_reducer(heap) as *mut LimitBasedMemoryReducer;
        HeapLimits::update_consumed_after_gc(Heap::limits(heap));
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
        check!(!MemoryReducerMockPlatform::pending_task(platform), c"!platform.PendingTask()");
        // Send to background.
        isolate::Isolate::set_priority(isolate, IsolatePriority::BestEffort);
        // MemoryReducer should not be running yet, but the task to start it should
        // be scheduled by us going to background.
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        // Run the task to schedule MemoryReducer.
        MemoryReducerMockPlatform::perform_task(platform);
        // Verify that MemoryReducer was scheduled.
        check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"memory_reducer->is_scheduled()");
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        // Run the memory reducer task.
        MemoryReducerMockPlatform::perform_task(platform);
        // Check that we don't reschedule the memory reducer here, because we didn't
        // do a GC.
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
        check!(!MemoryReducerMockPlatform::pending_task(platform), c"!platform.PendingTask()");
    }
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_BACKGROUNDED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_limit_based_memory_reducer_test_limit_based_memory_reducer_backgrounded_test_test_info() {
    *LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_BACKGROUNDED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LimitBasedMemoryReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"LimitBasedMemoryReducerBackgrounded".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 515);
            t_2.live()
        }, get_type_id_with_memory_reducer_mock_platform_mixin(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), 515), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), 515), UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest>>(TestFactoryImplVtable::<LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest>::new_limit_based_memory_reducer_test_limit_based_memory_reducer_backgrounded_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_BACKGROUNDED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTestVtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest),
    pub set_up: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest),
    pub tear_down: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest),
    pub test_body: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest),
    pub setup: unsafe fn(
        *mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_BACKGROUNDED_TEST_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTestVtable {
        destroy: LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest::destroy,
        delete: |p0| unsafe {
            LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest {
    pub base: WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>,
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() || !(*V8_FLAGS.p()).memory_reducer.to_bool() {
            return;
        }
        FlagValue::<u32>::set(&raw mut (*V8_FLAGS.p()).memory_reducer_delay_ms, 0);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
                >
            ))
        );
        let isolate = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
            >,
        );
        let heap = WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let platform =
            WithMemoryReducerMockPlatformMixin::mock_platform(this as *mut WithMemoryReducerMockPlatformMixin);
        let marking = Heap::incremental_marking(heap);
        let memory_reducer = Heap::memory_reducer(heap) as *mut LimitBasedMemoryReducer;
        HeapLimits::update_consumed_after_gc(Heap::limits(heap));
        // Allocate 20MB in old space after the simulated GC and start major
        // incremental marking.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).memory_reducer_for_small_heaps, false);
        for _ in 0..20i32 {
            FactoryBase::<Factory>::new_fixed_array(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                (1024 * 1024 / TAGGED_SIZE) as u32,
                AllocationType::Old,
                AllocationHint::new(),
            );
        }
        Heap::start_incremental_marking(
            heap,
            <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        check!(IncrementalMarking::is_major_marking(marking), c"marking->IsMajorMarking()");
        let limit_before = HeapLimits::old_generation_allocation_limit(Heap::limits(heap));
        let consumed = Heap::old_generation_consumed_bytes(heap);
        check_ge_2!(limit_before, consumed, c"limit_before >= consumed");
        // Send to background while major marking is running, which schedules
        // MemoryReducer.
        isolate::Isolate::set_priority(isolate, IsolatePriority::BestEffort);
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        // Run ActivateMemoryReducerTask to schedule LimitBasedMemoryReducer.
        MemoryReducerMockPlatform::perform_task(platform);
        check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"memory_reducer->is_scheduled()");
        check!(MemoryReducerMockPlatform::pending_task(platform), c"platform.PendingTask()");
        // Run LimitBasedMemoryReducer::TimerTask while major marking is running.
        MemoryReducerMockPlatform::perform_task(platform);
        check!(!LimitBasedMemoryReducer::is_scheduled(memory_reducer), c"!memory_reducer->is_scheduled()");
        // Limits must not be shrunk while major incremental marking is running.
        check_eq_3!(
            limit_before,
            HeapLimits::old_generation_allocation_limit(Heap::limits(heap)),
            c"limit_before == heap->limits()->old_generation_allocation_limit()"
        );
        check_ge_2!(
            HeapLimits::old_generation_allocation_limit(Heap::limits(heap)),
            consumed,
            c"heap->limits()->old_generation_allocation_limit() >= consumed"
        );
    }
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_OVERSHOOT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_limit_based_memory_reducer_test_limit_based_memory_reducer_overshoot_test_test_info() {
    *LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_OVERSHOOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"LimitBasedMemoryReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"LimitBasedMemoryReducerOvershoot".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 556);
            t_2.live()
        }, get_type_id_with_memory_reducer_mock_platform_mixin(), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), 556), SuiteApiResolver::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(), 556), UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest>>(TestFactoryImplVtable::<LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest>::new_limit_based_memory_reducer_test_limit_based_memory_reducer_overshoot_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) =
            &raw const LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_OVERSHOOT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTestVtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest),
    pub set_up: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest),
    pub tear_down: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest),
    pub test_body: unsafe fn(*mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest),
    pub setup: unsafe fn(
        *mut LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_OVERSHOOT_TEST_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTestVtable {
        destroy: LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest::destroy,
        delete: |p0| unsafe {
            LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
