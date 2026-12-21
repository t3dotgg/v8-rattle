// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/memory-reducer-unittest.cc

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{Isolate, IsolatePriority};
use crate::include::v8_maybe::New;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest,
    UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest,
    UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest,
    UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest,
    UniquePtrMemoryReducerFromDoneToDoneTest, UniquePtrMemoryReducerFromDoneToWaitTest,
    UniquePtrMemoryReducerFromRunToDoneTest, UniquePtrMemoryReducerFromRunToRunTest,
    UniquePtrMemoryReducerFromRunToWaitTest, UniquePtrMemoryReducerFromWaitToDoneTest,
    UniquePtrMemoryReducerFromWaitToRunTest, UniquePtrMemoryReducerFromWaitToWaitTest, allocator, default_delete,
    eq_unique_ptr, make_shared, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::base::flags::GCFlags;
use crate::src::base::logging::{check, check_eq, check_ge, check_not_null, unreachable, v8_fatal};
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector, TAGGED_SIZE,
};
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::heap::GCFlag;
use crate::src::heap::heap_controller::V8HeapTrait;
use crate::src::heap::memory_reducer::{
    COMMITTED_MEMORY_DELTA, COMMITTED_MEMORY_FACTOR, LimitBasedMemoryReducer, MemoryReducer, MemoryReducerEvent,
    MemoryReducerEventType, MemoryReducerId, MemoryReducerState, SHORT_DELAY_MS, WATCHDOG_DELAY_MS,
};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_253_VALUE, SOURCE_LOCATION_IMPL_337_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_with_memory_reducer_mock_platform_mixin;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, WithCppHeap, WithHeapInternals};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithPlatform, WithContextMixin, WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin,
    WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(MemoryReducerFromDoneToDoneTest, base: Test);

impl MemoryReducerFromDoneToDoneTest {
    pub unsafe fn test_body(&self) {
        let mut state0 = MemoryReducerState::create_done(1.0, 0);
        let mut state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_low_allocation_rate(0.0)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            88
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_high_allocation_rate(0.0)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            91
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_pending_gc(0.0)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            94
        );
        state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut mark_compact_event_garbage_left(0.0, (*COMMITTED_MEMORY_DELTA.p()).wrapping_sub(1))),
        );
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            99
        );
        state0 = MemoryReducerState::create_done(1.0, (1000 * MB) as usize);
        state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut mark_compact_event_garbage_left(
                0.0,
                rt::f64_to_usize((1000 * MB) as f64 * *COMMITTED_MEMORY_FACTOR.p()).wrapping_sub(1),
            )),
        );
        expect_eq_2!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            107
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryReducer".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromDoneToDone".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    83,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                83,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                83,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryReducerFromDoneToDoneTest>(
                    TestFactoryImpl::<MemoryReducerFromDoneToDoneTest>::new_memory_reducer_from_done_to_done_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryReducerFromDoneToDoneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_FROM_DONE_TO_DONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryReducerFromDoneToDoneTestVtable {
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
pub struct MemoryReducerFromDoneToWaitTest {
    pub base: Test,
}

rt::derives!(MemoryReducerFromDoneToWaitTest, base: Test);

impl MemoryReducerFromDoneToWaitTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let mut state0 = MemoryReducerState::create_done(1.0, 0);
        let mut state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut mark_compact_event_garbage_left(2.0, *COMMITTED_MEMORY_DELTA.p())),
        );
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            120
        );
        expect_eq!(
            Ptr::to(&mut V8_FLAGS.memory_reducer_delay_ms.to_value().wrapping_add(2)),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"v8_flags.memory_reducer_delay_ms + 2",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            121
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"0",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            122
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut state1.last_gc_time_ms()),
            i32,
            f64,
            c"2",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            123
        );
        state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut mark_compact_event_no_garbage_left(2.0, *COMMITTED_MEMORY_DELTA.p())),
        );
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            128
        );
        expect_eq!(
            Ptr::to(&mut V8_FLAGS.memory_reducer_delay_ms.to_value().wrapping_add(2)),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"v8_flags.memory_reducer_delay_ms + 2",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            129
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"0",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            130
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut state1.last_gc_time_ms()),
            i32,
            f64,
            c"2",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            131
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut possible_garbage_event(0.0)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            134
        );
        expect_eq!(
            V8_FLAGS.p().gc_memory_reducer_start_delay_ms.p(),
            Ptr::to(&mut state1.next_gc_start_ms()),
            FlagValue<u32>,
            f64,
            c"v8_flags.gc_memory_reducer_start_delay_ms",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            136
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"0",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            137
        );
        expect_eq!(
            Ptr::to(&mut state0.last_gc_time_ms()),
            Ptr::to(&mut state1.last_gc_time_ms()),
            f64,
            f64,
            c"state0.last_gc_time_ms()",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            138
        );
        state0 = MemoryReducerState::create_done(1.0, (1000 * MB) as usize);
        state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut mark_compact_event_garbage_left(
                2.0,
                rt::f64_to_usize((1000 * MB) as f64 * *COMMITTED_MEMORY_FACTOR.p()),
            )),
        );
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            145
        );
        expect_eq!(
            Ptr::to(&mut V8_FLAGS.memory_reducer_delay_ms.to_value().wrapping_add(2)),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"v8_flags.memory_reducer_delay_ms + 2",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            146
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"0",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            147
        );
        expect_eq_2!(
            Ptr::to(&mut 2),
            Ptr::to(&mut state1.last_gc_time_ms()),
            i32,
            f64,
            c"2",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            148
        );
    }
}

pub static MEMORY_REDUCER_FROM_DONE_TO_WAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_done_to_wait_test_test_info() {
    *MEMORY_REDUCER_FROM_DONE_TO_WAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryReducer".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromDoneToWait".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    111,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                111,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                111,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryReducerFromDoneToWaitTest>(
                    TestFactoryImpl::<MemoryReducerFromDoneToWaitTest>::new_memory_reducer_from_done_to_wait_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryReducerFromDoneToWaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_FROM_DONE_TO_WAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryReducerFromDoneToWaitTestVtable {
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
pub struct MemoryReducerFromWaitToWaitTest {
    pub base: Test,
}

rt::derives!(MemoryReducerFromWaitToWaitTest, base: Test);

impl MemoryReducerFromWaitToWaitTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let mut state0 =
            MemoryReducerState::create_wait(MemoryReducer::max_number_of_gcs().wrapping_sub(1), 1000.0, 1.0);
        let mut state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut possible_garbage_event(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            160
        );
        expect_eq!(
            Ptr::to(&mut state0.next_gc_start_ms()),
            Ptr::to(&mut state1.next_gc_start_ms()),
            f64,
            f64,
            c"state0.next_gc_start_ms()",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            161
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            162
        );
        state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut timer_event_low_allocation_rate(state0.next_gc_start_ms() - 1.0)),
        );
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            166
        );
        expect_eq!(
            Ptr::to(&mut state0.next_gc_start_ms()),
            Ptr::to(&mut state1.next_gc_start_ms()),
            f64,
            f64,
            c"state0.next_gc_start_ms()",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            167
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            168
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_high_allocation_rate(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            171
        );
        expect_eq!(
            Ptr::to(&mut 2000u32.wrapping_add(V8_FLAGS.memory_reducer_delay_ms.to_value())),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"2000 + v8_flags.memory_reducer_delay_ms",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            172
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            173
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_pending_gc(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            176
        );
        expect_eq!(
            Ptr::to(&mut 2000u32.wrapping_add(V8_FLAGS.memory_reducer_delay_ms.to_value())),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"2000 + v8_flags.memory_reducer_delay_ms",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            177
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            178
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut mark_compact_event_garbage_left(2e03, 0)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            181
        );
        expect_eq!(
            Ptr::to(&mut 2000u32.wrapping_add(V8_FLAGS.memory_reducer_delay_ms.to_value())),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"2000 + v8_flags.memory_reducer_delay_ms",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            182
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            183
        );
        expect_eq!(
            Ptr::to(&mut 2000),
            Ptr::to(&mut state1.last_gc_time_ms()),
            i32,
            f64,
            c"2000",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            184
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut mark_compact_event_no_garbage_left(2e03, 0)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            187
        );
        expect_eq!(
            Ptr::to(&mut 2000u32.wrapping_add(V8_FLAGS.memory_reducer_delay_ms.to_value())),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"2000 + v8_flags.memory_reducer_delay_ms",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            188
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            189
        );
        expect_eq!(
            Ptr::to(&mut 2000),
            Ptr::to(&mut state1.last_gc_time_ms()),
            i32,
            f64,
            c"2000",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            190
        );
        state0 = MemoryReducerState::create_wait(MemoryReducer::max_number_of_gcs().wrapping_sub(1), 1000.0, 0.0);
        state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut timer_event_high_allocation_rate((*WATCHDOG_DELAY_MS.p()).wrapping_add(1) as f64)),
        );
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            198
        );
        expect_eq!(
            Ptr::to(
                &mut ((*WATCHDOG_DELAY_MS.p()).wrapping_add(1) as u32)
                    .wrapping_add(V8_FLAGS.memory_reducer_delay_ms.to_value())
            ),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"MemoryReducer::kWatchdogDelayMs + 1 + v8_flags.memory_reducer_delay_ms",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            201
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            202
        );
        expect_eq!(
            Ptr::to(&mut state0.last_gc_time_ms()),
            Ptr::to(&mut state1.last_gc_time_ms()),
            f64,
            f64,
            c"state0.last_gc_time_ms()",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            203
        );
        state0 = MemoryReducerState::create_wait(MemoryReducer::max_number_of_gcs().wrapping_sub(1), 1000.0, 1.0);
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_high_allocation_rate(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            208
        );
        expect_eq!(
            Ptr::to(&mut 2000u32.wrapping_add(V8_FLAGS.memory_reducer_delay_ms.to_value())),
            Ptr::to(&mut state1.next_gc_start_ms()),
            u32,
            f64,
            c"2000 + v8_flags.memory_reducer_delay_ms",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            209
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            210
        );
        expect_eq_2!(
            Ptr::to(&mut state0.last_gc_time_ms()),
            Ptr::to(&mut state1.last_gc_time_ms()),
            f64,
            f64,
            c"state0.last_gc_time_ms()",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            211
        );
    }
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_WAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_wait_to_wait_test_test_info() {
    *MEMORY_REDUCER_FROM_WAIT_TO_WAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryReducer".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromWaitToWait".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    152,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                152,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                152,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryReducerFromWaitToWaitTest>(
                    TestFactoryImpl::<MemoryReducerFromWaitToWaitTest>::new_memory_reducer_from_wait_to_wait_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryReducerFromWaitToWaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_FROM_WAIT_TO_WAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryReducerFromWaitToWaitTestVtable {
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
pub struct MemoryReducerFromWaitToRunTest {
    pub base: Test,
}

rt::derives!(MemoryReducerFromWaitToRunTest, base: Test);

impl MemoryReducerFromWaitToRunTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let state0 = MemoryReducerState::create_wait(0, 1000.0, 1.0);
        let mut state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut timer_event_low_allocation_rate(state0.next_gc_start_ms() + 1.0)),
        );
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Run),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kRun",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            223
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs().wrapping_add(1)),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs() + 1",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            224
        );
        state1 = MemoryReducer::step(
            state0.p(),
            Ptr::to(&mut timer_event_high_allocation_rate((*WATCHDOG_DELAY_MS.p()).wrapping_add(2) as f64)),
        );
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Run),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kRun",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            229
        );
        expect_eq_2!(
            Ptr::to(&mut state0.started_gcs().wrapping_add(1)),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs() + 1",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            230
        );
    }
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_RUN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_wait_to_run_test_test_info() {
    *MEMORY_REDUCER_FROM_WAIT_TO_RUN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryReducer".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromWaitToRun".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    215,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                215,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                215,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryReducerFromWaitToRunTest>(
                    TestFactoryImpl::<MemoryReducerFromWaitToRunTest>::new_memory_reducer_from_wait_to_run_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryReducerFromWaitToRunTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_FROM_WAIT_TO_RUN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemoryReducerFromWaitToRunTestVtable {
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
pub struct MemoryReducerFromWaitToDoneTest {
    pub base: Test,
}

rt::derives!(MemoryReducerFromWaitToDoneTest, base: Test);

impl MemoryReducerFromWaitToDoneTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        if MemoryReducer::max_number_of_gcs() <= 1 {
            return;
        }
        let state0 = MemoryReducerState::create_wait(MemoryReducer::max_number_of_gcs(), 0.0, 1.0);
        let mut state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_low_allocation_rate(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            243
        );
        expect_eq!(
            Ptr::to(&mut state0.last_gc_time_ms()),
            Ptr::to(&mut state1.last_gc_time_ms()),
            f64,
            f64,
            c"state0.last_gc_time_ms()",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            244
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_high_allocation_rate(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            247
        );
        expect_eq!(
            Ptr::to(&mut state0.last_gc_time_ms()),
            Ptr::to(&mut state1.last_gc_time_ms()),
            f64,
            f64,
            c"state0.last_gc_time_ms()",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            248
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_pending_gc(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            251
        );
        expect_eq_2!(
            Ptr::to(&mut state0.last_gc_time_ms()),
            Ptr::to(&mut state1.last_gc_time_ms()),
            f64,
            f64,
            c"state0.last_gc_time_ms()",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            252
        );
    }
}

pub static MEMORY_REDUCER_FROM_WAIT_TO_DONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_wait_to_done_test_test_info() {
    *MEMORY_REDUCER_FROM_WAIT_TO_DONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryReducer".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromWaitToDone".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    234,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                234,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                234,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryReducerFromWaitToDoneTest>(
                    TestFactoryImpl::<MemoryReducerFromWaitToDoneTest>::new_memory_reducer_from_wait_to_done_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryReducerFromWaitToDoneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_FROM_WAIT_TO_DONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryReducerFromWaitToDoneTestVtable {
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
pub struct MemoryReducerFromRunToRunTest {
    pub base: Test,
}

rt::derives!(MemoryReducerFromRunToRunTest, base: Test);

impl MemoryReducerFromRunToRunTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let state0 = MemoryReducerState::create_run(1);
        let mut state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_low_allocation_rate(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Run),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kRun",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            263
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            264
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_high_allocation_rate(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Run),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kRun",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            267
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            268
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut timer_event_pending_gc(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Run),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kRun",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            271
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            272
        );
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut possible_garbage_event(2e03)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Run),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kRun",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            275
        );
        expect_eq_2!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            276
        );
    }
}

pub static MEMORY_REDUCER_FROM_RUN_TO_RUN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_run_to_run_test_test_info() {
    *MEMORY_REDUCER_FROM_RUN_TO_RUN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryReducer".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromRunToRun".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    256,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                256,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryReducerFromRunToRunTest>(
                    TestFactoryImpl::<MemoryReducerFromRunToRunTest>::new_memory_reducer_from_run_to_run_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryReducerFromRunToRunTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_FROM_RUN_TO_RUN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemoryReducerFromRunToRunTestVtable {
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
pub struct MemoryReducerFromRunToDoneTest {
    pub base: Test,
}

rt::derives!(MemoryReducerFromRunToDoneTest, base: Test);

impl MemoryReducerFromRunToDoneTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let started_gcs: i32 = if MemoryReducer::max_number_of_gcs() > 1 { 2 } else { 1 };
        let mut state0 = MemoryReducerState::create_run(started_gcs);
        let mut state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut mark_compact_event_no_garbage_left(2e03, 0)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            287
        );
        expect_eq!(
            Ptr::to(&mut 2000),
            Ptr::to(&mut state1.last_gc_time_ms()),
            i32,
            f64,
            c"2000",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            288
        );
        state0 = MemoryReducerState::create_run(MemoryReducer::max_number_of_gcs());
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut mark_compact_event_garbage_left(2e03, 0)));
        expect_eq_2!(
            Ptr::to(&mut MemoryReducerId::Done),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kDone",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            293
        );
    }
}

pub static MEMORY_REDUCER_FROM_RUN_TO_DONE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_run_to_done_test_test_info() {
    *MEMORY_REDUCER_FROM_RUN_TO_DONE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryReducer".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromRunToDone".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    280,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                280,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                280,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryReducerFromRunToDoneTest>(
                    TestFactoryImpl::<MemoryReducerFromRunToDoneTest>::new_memory_reducer_from_run_to_done_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryReducerFromRunToDoneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_FROM_RUN_TO_DONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemoryReducerFromRunToDoneTestVtable {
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
pub struct MemoryReducerFromRunToWaitTest {
    pub base: Test,
}

rt::derives!(MemoryReducerFromRunToWaitTest, base: Test);

impl MemoryReducerFromRunToWaitTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        if MemoryReducer::max_number_of_gcs() <= 1 {
            return;
        }
        let mut state0 = MemoryReducerState::create_run(2);
        let mut state1 = MemoryReducerState::create_done(1.0, 0);
        if MemoryReducer::max_number_of_gcs() > 2 {
            state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut mark_compact_event_garbage_left(2e03, 0)));
            expect_eq!(
                Ptr::to(&mut MemoryReducerId::Wait),
                Ptr::to(&mut state1.id()),
                MemoryReducerId,
                MemoryReducerId,
                c"MemoryReducer::kWait",
                c"state1.id()",
                c"../../test/unittests/heap/memory-reducer-unittest.cc",
                306
            );
            expect_eq!(
                Ptr::to(&mut 2000i32.wrapping_add(*SHORT_DELAY_MS.p())),
                Ptr::to(&mut state1.next_gc_start_ms()),
                i32,
                f64,
                c"2000 + MemoryReducer::kShortDelayMs",
                c"state1.next_gc_start_ms()",
                c"../../test/unittests/heap/memory-reducer-unittest.cc",
                307
            );
            expect_eq!(
                Ptr::to(&mut state0.started_gcs()),
                Ptr::to(&mut state1.started_gcs()),
                i32,
                i32,
                c"state0.started_gcs()",
                c"state1.started_gcs()",
                c"../../test/unittests/heap/memory-reducer-unittest.cc",
                308
            );
            expect_eq_2!(
                Ptr::to(&mut 2000),
                Ptr::to(&mut state1.last_gc_time_ms()),
                i32,
                f64,
                c"2000",
                c"state1.last_gc_time_ms()",
                c"../../test/unittests/heap/memory-reducer-unittest.cc",
                309
            );
        }
        state0 = MemoryReducerState::create_run(1);
        state1 = MemoryReducer::step(state0.p(), Ptr::to(&mut mark_compact_event_no_garbage_left(2e03, 0)));
        expect_eq!(
            Ptr::to(&mut MemoryReducerId::Wait),
            Ptr::to(&mut state1.id()),
            MemoryReducerId,
            MemoryReducerId,
            c"MemoryReducer::kWait",
            c"state1.id()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            315
        );
        expect_eq!(
            Ptr::to(&mut 2000i32.wrapping_add(*SHORT_DELAY_MS.p())),
            Ptr::to(&mut state1.next_gc_start_ms()),
            i32,
            f64,
            c"2000 + MemoryReducer::kShortDelayMs",
            c"state1.next_gc_start_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            316
        );
        expect_eq!(
            Ptr::to(&mut state0.started_gcs()),
            Ptr::to(&mut state1.started_gcs()),
            i32,
            i32,
            c"state0.started_gcs()",
            c"state1.started_gcs()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            317
        );
        expect_eq_2!(
            Ptr::to(&mut 2000),
            Ptr::to(&mut state1.last_gc_time_ms()),
            i32,
            f64,
            c"2000",
            c"state1.last_gc_time_ms()",
            c"../../test/unittests/heap/memory-reducer-unittest.cc",
            318
        );
    }
}

pub static MEMORY_REDUCER_FROM_RUN_TO_WAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_memory_reducer_from_run_to_wait_test_test_info() {
    *MEMORY_REDUCER_FROM_RUN_TO_WAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemoryReducer".p(), rt::zeroed!(allocator<i8>))).0),
            c"FromRunToWait".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    297,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                297,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".p(),
                297,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemoryReducerFromRunToWaitTest>(
                    TestFactoryImpl::<MemoryReducerFromRunToWaitTest>::new_memory_reducer_from_run_to_wait_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemoryReducerFromRunToWaitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_FROM_RUN_TO_WAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemoryReducerFromRunToWaitTestVtable {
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
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub delay: f64,
    pub task: unique_ptr<Task, default_delete<Task>>,
}

rt::derives!(MockTaskRunner, base: TaskRunner);

impl MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TaskRunner::new(), delay: -1.0, task: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(MOCK_TASK_RUNNER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.task.destroy::<(), (), (), ()>();
        TaskRunner::destroy(self);
    }
}

rt::forward!(MockTaskRunner as New: new() -> Self = Self::new);

impl MockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task.assign_move::<(), (), ()>(task.p());
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_253_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.m().delay = delay_in_seconds;
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_337_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_delayed_task_impl(unique_ptr::new_move(task.p()), delay_in_seconds, location);
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self) -> bool { false }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn pending_task(&self) -> bool { !eq_unique_ptr(self.task, Ptr::null()) }

    #[inline]
    pub unsafe fn perform_task(&self) {
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::new_move(self.task.p()));
        task.run();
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
    type_info: ptr::null(),
    slots: MockTaskRunnerVtable {
        idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
        non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
        non_nestable_delayed_tasks_enabled: |p0| unsafe { (*p0).non_nestable_delayed_tasks_enabled() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        post_non_nestable_task_impl: |p0, p1, p2| unsafe {
            (*p0).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
        },
        post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
        },
        post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_non_nestable_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
        },
        post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerMockPlatform {
    pub base: DefaultPlatform,
    pub save_flags: SaveFlags,
    pub default_platform: Ptr<Platform>,
    pub task_runner: shared_ptr<MockTaskRunner>,
}

rt::derives!(MemoryReducerMockPlatform, base: DefaultPlatform);

impl MemoryReducerMockPlatform {
    #[inline]
    pub unsafe fn construct(&self, default_platform: Ptr<Platform>) {
        DefaultPlatform::construct(self, 0, IdleTaskSupport::Disabled, unique_ptr::new(), PriorityMode::DontApply);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_REDUCER_MOCK_PLATFORM_VTABLE));
        self.save_flags.construct();
        self.m().default_platform = default_platform;
        self.m().task_runner = make_shared::<MockTaskRunner>();
        check_not_null!(self.default_platform, c"(default_platform_) != nullptr");
        // The MemoryReducer is constructed alongside the Heap, which happens
        // before the test bodies are run. So, we choose which MemoryReducer we use
        // here.
        V8_FLAGS.memory_reducer_limit_based.set(true);
        V8_FLAGS.stress_incremental_marking.set(false);
        self.ensure_background_task_runner_initialized();
        V8::set_platform_for_testing(self.p().cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if V8::get_current_platform() == self.p().cast() {
            V8::set_platform_for_testing(self.default_platform);
        }
        self.task_runner.destroy();
        self.save_flags.destroy();
        DefaultPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, p1: Ptr<Isolate>, p2: TaskPriority) -> shared_ptr<TaskRunner> {
        shared_ptr::from_shared_ptr_copy(self.task_runner)
    }

    #[inline]
    pub unsafe fn pending_task(&self) -> bool { self.task_runner.pending_task() }

    #[inline]
    pub unsafe fn perform_task(&self) { self.task_runner.perform_task(); }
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
    pub create_boostable_priority_scope:
        unsafe fn(
            *mut MemoryReducerMockPlatform,
        ) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope: unsafe fn(
        *mut MemoryReducerMockPlatform,
        i32,
    ) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MemoryReducerMockPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MemoryReducerMockPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MemoryReducerMockPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MemoryReducerMockPlatform),
    pub get_high_allocation_throughput_observer:
        unsafe fn(*mut MemoryReducerMockPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut MemoryReducerMockPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MemoryReducerMockPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl:
        unsafe fn(*mut MemoryReducerMockPlatform, u8, usize, f64, *const SourceLocation),
}

pub static MEMORY_REDUCER_MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MemoryReducerMockPlatformVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MemoryReducerMockPlatformVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_page_allocator: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_page_allocator();
                p_.raw()
            },
            get_thread_isolated_allocator: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_thread_isolated_allocator();
                p_.raw()
            },
            get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).get_zero_segment_size() },
            on_critical_memory_pressure: |p0| unsafe { Ptr::new(p0 as *mut Platform).on_critical_memory_pressure() },
            number_of_worker_threads: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).number_of_worker_threads() },
            get_foreground_task_runner: |p0, p1, p2| unsafe {
                (*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
            },
            idle_tasks_enabled: |p0, p1| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).idle_tasks_enabled(Ptr::new(p1))
            },
            create_boostable_priority_scope: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
            },
            create_blocking_scope: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
            },
            monotonically_increasing_time: |p0| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).monotonically_increasing_time()
            },
            current_clock_time_milliseconds: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
            },
            current_clock_time_millis: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).current_clock_time_millis() },
            current_clock_time_milliseconds_high_resolution: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
            },
            get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).get_stack_trace_printer() },
            get_tracing_controller: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_tracing_controller();
                p_.raw()
            },
            dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
            get_high_allocation_throughput_observer: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
                p_.raw()
            },
            create_job_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).create_job_impl(
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).post_task_on_worker_thread_impl(
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut DefaultPlatform).post_delayed_task_on_worker_thread_impl(
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                    Ptr::new(p4),
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMemoryReducerMockPlatformMixin {
    pub base: TestWithPlatform,
    pub mock_platform: MemoryReducerMockPlatform,
}

rt::derives!(WithMemoryReducerMockPlatformMixin, base: TestWithPlatform);

impl WithMemoryReducerMockPlatformMixin {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE));
        self.mock_platform.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE));
        self.mock_platform.construct(self.platform());
    }

    #[inline]
    pub unsafe fn mock_platform(&self) -> Ptr<MemoryReducerMockPlatform> { self.mock_platform.p() }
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
    type_info: ptr::null(),
    slots: WithMemoryReducerMockPlatformMixinVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest {
    pub base: WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>,
}

rt::derives!(LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest, base: WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>);

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        V8_FLAGS.stress_concurrent_allocation.set(false); // For simulate_full_space.
        V8_FLAGS.stress_incremental_marking.set(false);
        V8_FLAGS.memory_reducer_delay_ms.set(0);
        let i_isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = self.heap();
        let platform = WithMemoryReducerMockPlatformMixin::mock_platform(self);
        let marking = heap.incremental_marking();
        let memory_reducer = heap.memory_reducer().cast::<LimitBasedMemoryReducer>();
        heap.collect_garbage(
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
        check!(platform.pending_task(), c"platform.PendingTask()");
        check!(memory_reducer.is_scheduled(), c"memory_reducer->is_scheduled()");
        check!(platform.pending_task(), c"platform.PendingTask()");
        WithHeapInternals::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>::simulate_full_space(
            heap.old_space().cast(),
        );
        i_isolate.factory().new_fixed_array(
            (V8HeapTrait::MINIMUM_ALLOCATION_LIMIT_GROWING_STEP / TAGGED_SIZE as usize) as u32,
            AllocationType::Old,
            AllocationHint::new(),
        );
        // Run the MemoryReducer task.
        platform.perform_task();
        // Check that we do a GC here, and reschedule memory reducer.
        check!(!marking.is_stopped(), c"!marking->IsStopped()");
        check!(heap.should_reduce_memory(), c"heap->ShouldReduceMemory()");
        check!(platform.pending_task(), c"platform.PendingTask()");
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
        check!(marking.is_major_marking(), c"marking->IsMajorMarking()");
        while marking.is_major_marking() {
            platform.perform_task();
        }
        check!(marking.is_stopped(), c"marking->IsStopped()");
        let _cmp = matches!(
            HeapBase::from_mut(heap.cpp_heap().get_heap_handle()).stack_state_of_prev_gc(),
            EmbedderStackState::NoHeapPointers
        );
        rt::check!(_cmp, v8_fatal, c"cppgc::EmbedderStackState::kNoHeapPointers == cppgc::internal::HeapBase::From(heap->cpp_heap()->GetHeapHandle()) .stack_state_of_prev_gc()");
        // We did a GC, so memory reducer should be rescheduled.
        check!(platform.pending_task(), c"platform.PendingTask()");
        check!(memory_reducer.is_scheduled(), c"memory_reducer->is_scheduled()");
        // Run the memory reducer task. Since we haven't allocated since the last
        // GC, this should not reschedule.
        platform.perform_task();
        check!(!platform.pending_task(), c"!platform.PendingTask()");
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
        check!(marking.is_stopped(), c"marking->IsStopped()");
    }
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_TRIGGERS_GC_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_limit_based_memory_reducer_test_limit_based_memory_reducer_triggers_gc_test_test_info() {
    *LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_TRIGGERS_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LimitBasedMemoryReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LimitBasedMemoryReducerTriggersGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 431)).0), get_type_id_with_memory_reducer_mock_platform_mixin(), SuiteApiResolver::<WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), 431), SuiteApiResolver::<WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), 431), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest>(TestFactoryImpl::<LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest>::new_limit_based_memory_reducer_test_limit_based_memory_reducer_triggers_gc_test())).0).release().cast())
    };
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::construct_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_TRIGGERS_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: LimitBasedMemoryReducerTestLimitBasedMemoryReducerTriggersGCTestVtable {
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
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest {
    pub base: WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>,
}

rt::derives!(LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest, base: WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>);

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() || !V8_FLAGS.memory_reducer.to_value() {
            return;
        }
        V8_FLAGS.memory_reducer_delay_ms.set(0);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let heap = self.heap();
        let platform = WithMemoryReducerMockPlatformMixin::mock_platform(self);
        let memory_reducer = heap.memory_reducer().cast::<LimitBasedMemoryReducer>();
        heap.limits().update_consumed_after_gc();
        check!(!platform.pending_task(), c"!platform.PendingTask()");
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
        // Trigger MemoryReducer and run a GC.
        memory_reducer.notify_mark_compact(0);
        check!(memory_reducer.is_scheduled(), c"memory_reducer->is_scheduled()");
        check!(platform.pending_task(), c"platform.PendingTask()");
        platform.perform_task();
        // We did not do a GC, so don't reschedule.
        check!(!platform.pending_task(), c"!platform.PendingTask()");
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
    }
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_NOTIFY_MARK_COMPACT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_limit_based_memory_reducer_test_limit_based_memory_reducer_notify_mark_compact_test_test_info() {
    *LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_NOTIFY_MARK_COMPACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LimitBasedMemoryReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LimitBasedMemoryReducerNotifyMarkCompact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 487)).0), get_type_id_with_memory_reducer_mock_platform_mixin(), SuiteApiResolver::<WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), 487), SuiteApiResolver::<WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), 487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest>(TestFactoryImpl::<LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest>::new_limit_based_memory_reducer_test_limit_based_memory_reducer_notify_mark_compact_test())).0).release().cast())
    };
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::construct_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_NOTIFY_MARK_COMPACT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: LimitBasedMemoryReducerTestLimitBasedMemoryReducerNotifyMarkCompactTestVtable {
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
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest {
    pub base: WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>,
}

rt::derives!(LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest, base: WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>);

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() || !V8_FLAGS.memory_reducer.to_value() {
            return;
        }
        V8_FLAGS.memory_reducer_delay_ms.set(0);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = self.heap();
        let platform = WithMemoryReducerMockPlatformMixin::mock_platform(self);
        let memory_reducer = heap.memory_reducer().cast::<LimitBasedMemoryReducer>();
        heap.limits().update_consumed_after_gc();
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
        check!(!platform.pending_task(), c"!platform.PendingTask()");
        // Send to background.
        isolate.set_priority(IsolatePriority::BestEffort);
        // MemoryReducer should not be running yet, but the task to start it should
        // be scheduled by us going to background.
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
        check!(platform.pending_task(), c"platform.PendingTask()");
        // Run the task to schedule MemoryReducer.
        platform.perform_task();
        // Verify that MemoryReducer was scheduled.
        check!(memory_reducer.is_scheduled(), c"memory_reducer->is_scheduled()");
        check!(platform.pending_task(), c"platform.PendingTask()");
        // Run the memory reducer task.
        platform.perform_task();
        // Check that we don't reschedule the memory reducer here, because we didn't
        // do a GC.
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
        check!(!platform.pending_task(), c"!platform.PendingTask()");
    }
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_BACKGROUNDED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_limit_based_memory_reducer_test_limit_based_memory_reducer_backgrounded_test_test_info() {
    *LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_BACKGROUNDED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LimitBasedMemoryReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LimitBasedMemoryReducerBackgrounded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 515)).0), get_type_id_with_memory_reducer_mock_platform_mixin(), SuiteApiResolver::<WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), 515), SuiteApiResolver::<WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), 515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest>(TestFactoryImpl::<LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest>::new_limit_based_memory_reducer_test_limit_based_memory_reducer_backgrounded_test())).0).release().cast())
    };
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::construct_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_BACKGROUNDED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: LimitBasedMemoryReducerTestLimitBasedMemoryReducerBackgroundedTestVtable {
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
pub struct LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest {
    pub base: WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>,
}

rt::derives!(LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest, base: WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>);

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() || !V8_FLAGS.memory_reducer.to_value() {
            return;
        }
        V8_FLAGS.memory_reducer_delay_ms.set(0);
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let heap = self.heap();
        let platform = WithMemoryReducerMockPlatformMixin::mock_platform(self);
        let marking = heap.incremental_marking();
        let memory_reducer = heap.memory_reducer().cast::<LimitBasedMemoryReducer>();
        heap.limits().update_consumed_after_gc();
        // Allocate 20MB in old space after the simulated GC and start major
        // incremental marking.
        V8_FLAGS.memory_reducer_for_small_heaps.set(false);
        for _ in 0..20i32 {
            isolate.factory().new_fixed_array(
                (1024 * 1024 / TAGGED_SIZE) as u32,
                AllocationType::Old,
                AllocationHint::new(),
            );
        }
        heap.start_incremental_marking(
            GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            GarbageCollector::MARK_COMPACTOR,
            c"missing reason".p(),
        );
        check!(marking.is_major_marking(), c"marking->IsMajorMarking()");
        let limit_before = heap.limits().old_generation_allocation_limit();
        let consumed = heap.old_generation_consumed_bytes();
        check_ge!(limit_before, consumed, c"limit_before >= consumed");
        // Send to background while major marking is running, which schedules
        // MemoryReducer.
        isolate.set_priority(IsolatePriority::BestEffort);
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
        check!(platform.pending_task(), c"platform.PendingTask()");
        // Run ActivateMemoryReducerTask to schedule LimitBasedMemoryReducer.
        platform.perform_task();
        check!(memory_reducer.is_scheduled(), c"memory_reducer->is_scheduled()");
        check!(platform.pending_task(), c"platform.PendingTask()");
        // Run LimitBasedMemoryReducer::TimerTask while major marking is running.
        platform.perform_task();
        check!(!memory_reducer.is_scheduled(), c"!memory_reducer->is_scheduled()");
        // Limits must not be shrunk while major incremental marking is running.
        check_eq!(
            limit_before,
            heap.limits().old_generation_allocation_limit(),
            c"limit_before == heap->limits()->old_generation_allocation_limit()"
        );
        check_ge!(
            heap.limits().old_generation_allocation_limit(),
            consumed,
            c"heap->limits()->old_generation_allocation_limit() >= consumed"
        );
    }
}

pub static LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_OVERSHOOT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_limit_based_memory_reducer_test_limit_based_memory_reducer_overshoot_test_test_info() {
    *LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_OVERSHOOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LimitBasedMemoryReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LimitBasedMemoryReducerOvershoot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 556)).0), get_type_id_with_memory_reducer_mock_platform_mixin(), SuiteApiResolver::<WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), 556), SuiteApiResolver::<WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-reducer-unittest.cc".p(), 556), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest>(TestFactoryImpl::<LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest>::new_limit_based_memory_reducer_test_limit_based_memory_reducer_overshoot_test())).0).release().cast())
    };
}

impl LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::construct_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIMIT_BASED_MEMORY_REDUCER_TEST_LIMIT_BASED_MEMORY_REDUCER_OVERSHOOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: LimitBasedMemoryReducerTestLimitBasedMemoryReducerOvershootTestVtable {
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
