// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/memory-reducer-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::libplatform::libplatform::{idle_task_support, priority_mode};
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{Isolate, isolate_priority};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, Task, TaskPriority, TaskRunner,
    Task_vtable, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_093b_2093b, __Cr_unique_ptr_1398_31398, __Cr_unique_ptr_Task_abff1,
    __Cr_unique_ptr_TracingController_f7ec3, make_unique_T_712, op_eq, unique_ptr_5beb, unique_ptr_6a67,
    unique_ptr_9719, unique_ptr_IdleTask, unique_ptr_JobHandle, unique_ptr_ScopedBlockingCall,
    unique_ptr_ScopedBoostablePriority, unique_ptr_a7d7, unique_ptr_b433, unique_ptr_b6d7, unique_ptr_cd68,
    unique_ptr_cfc5, unique_ptr_d278, unique_ptr_dd71,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::opaque::{PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_100d3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, OLD_SPACE, allocation_type, garbage_collection_reason, garbage_collector, kTaggedSize,
};
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, gc_flag};
use crate::src::heap::heap_controller::{HeapLimits, V8HeapTrait};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::memory_reducer::{
    LimitBasedMemoryReducer, MemoryReducer, MemoryReducer_Event, MemoryReducer_State,
    MemoryReducer_kCommittedMemoryDelta, MemoryReducer_kCommittedMemoryFactor, MemoryReducer_kShortDelayMs,
    MemoryReducer_kWatchdogDelayMs,
};
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::__Cr_make_shared_MockTaskRunner_0_684_d0799;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_36b2d, __Cr_source_location___impl_value_85ea5,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_3706;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, WithHeapInternals};
use crate::test_::unittests::test_utils::{
    WithContextMixin_bafd, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateScopeMixin_7b75,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

pub unsafe fn MarkCompactEvent(
    time_ms: f64,
    next_gc_likely_to_collect_more: bool,
    committed_memory: usize,
) -> MemoryReducer_Event {
    let mut event = rt::room!(MemoryReducer_Event);
    event.type_ = MemoryReducer::kMarkCompact;
    event.time_ms = time_ms;
    event.next_gc_likely_to_collect_more = next_gc_likely_to_collect_more;
    event.committed_memory = committed_memory;
    event
}

pub unsafe fn MarkCompactEventGarbageLeft(time_ms: f64, committed_memory: usize) -> MemoryReducer_Event {
    MarkCompactEvent(time_ms, true, committed_memory)
}

pub unsafe fn MarkCompactEventNoGarbageLeft(time_ms: f64, committed_memory: usize) -> MemoryReducer_Event {
    MarkCompactEvent(time_ms, false, committed_memory)
}

pub unsafe fn TimerEvent(
    time_ms: f64,
    should_start_incremental_gc: bool,
    can_start_incremental_gc: bool,
) -> MemoryReducer_Event {
    let mut event = rt::room!(MemoryReducer_Event);
    event.type_ = MemoryReducer::kTimer;
    event.time_ms = time_ms;
    event.should_start_incremental_gc = should_start_incremental_gc;
    event.can_start_incremental_gc = can_start_incremental_gc;
    event
}

pub unsafe fn TimerEventLowAllocationRate(time_ms: f64) -> MemoryReducer_Event { TimerEvent(time_ms, true, true) }

pub unsafe fn TimerEventHighAllocationRate(time_ms: f64) -> MemoryReducer_Event { TimerEvent(time_ms, false, true) }

pub unsafe fn TimerEventPendingGC(time_ms: f64) -> MemoryReducer_Event { TimerEvent(time_ms, true, false) }

pub unsafe fn PossibleGarbageEvent(time_ms: f64) -> MemoryReducer_Event {
    let mut event = rt::room!(MemoryReducer_Event);
    event.type_ = MemoryReducer::kPossibleGarbage;
    event.time_ms = time_ms;
    event
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromDoneToDone_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromDoneToDone_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_FromDoneToDone_Test),
    pub delete: unsafe fn(*mut MemoryReducer_FromDoneToDone_Test),
    pub SetUp: unsafe fn(*mut MemoryReducer_FromDoneToDone_Test),
    pub TearDown: unsafe fn(*mut MemoryReducer_FromDoneToDone_Test),
    pub TestBody: unsafe fn(*mut MemoryReducer_FromDoneToDone_Test),
    pub Setup: unsafe fn(*mut MemoryReducer_FromDoneToDone_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryReducer_FromDoneToDone_Test_VTABLE: rt::Const<
    (rt::VTable<MemoryReducer_FromDoneToDone_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducer_FromDoneToDone_Test_vtable {
        destroy: MemoryReducer_FromDoneToDone_Test::dtor,
        delete: |p0| unsafe {
            MemoryReducer_FromDoneToDone_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryReducer_FromDoneToDone_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryReducer_FromDoneToDone_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryReducer_FromDoneToDone_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut state0 = MemoryReducer_State::CreateDone(1.0, 0);
        let mut state1 = MemoryReducer::Step(&raw const state0, &TimerEventLowAllocationRate(0.0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventHighAllocationRate(0.0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventPendingGC(0.0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        state1 = MemoryReducer::Step(
            &raw const state0,
            &MarkCompactEventGarbageLeft(0.0, (*MemoryReducer_kCommittedMemoryDelta.p()).wrapping_sub(1)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        state0 = MemoryReducer_State::CreateDone(1.0, (1000 * MB) as usize);
        state1 = MemoryReducer::Step(
            &raw const state0,
            &MarkCompactEventGarbageLeft(
                0.0,
                rt::f64_to_usize((1000 * MB) as f64 * *MemoryReducer_kCommittedMemoryFactor.p()).wrapping_sub(1),
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static MemoryReducer_FromDoneToDone_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryReducer_FromDoneToDone_Test_test_info_() {
    *MemoryReducer_FromDoneToDone_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b6d7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromDoneToDone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                83,
            ),
            unique_ptr_b6d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryReducer_FromDoneToDone_Test>>(TestFactoryImpl::<
                    MemoryReducer_FromDoneToDone_Test,
                >::internal_new_df9f9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducer_FromDoneToDone_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromDoneToWait_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromDoneToWait_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_FromDoneToWait_Test),
    pub delete: unsafe fn(*mut MemoryReducer_FromDoneToWait_Test),
    pub SetUp: unsafe fn(*mut MemoryReducer_FromDoneToWait_Test),
    pub TearDown: unsafe fn(*mut MemoryReducer_FromDoneToWait_Test),
    pub TestBody: unsafe fn(*mut MemoryReducer_FromDoneToWait_Test),
    pub Setup: unsafe fn(*mut MemoryReducer_FromDoneToWait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryReducer_FromDoneToWait_Test_VTABLE: rt::Const<
    (rt::VTable<MemoryReducer_FromDoneToWait_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducer_FromDoneToWait_Test_vtable {
        destroy: MemoryReducer_FromDoneToWait_Test::dtor,
        delete: |p0| unsafe {
            MemoryReducer_FromDoneToWait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryReducer_FromDoneToWait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryReducer_FromDoneToWait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryReducer_FromDoneToWait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut state0 = MemoryReducer_State::CreateDone(1.0, 0);
        let mut state1 = MemoryReducer::Step(
            &raw const state0,
            &MarkCompactEventGarbageLeft(2.0, *MemoryReducer_kCommittedMemoryDelta.p()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"v8_flags.memory_reducer_delay_ms + 2".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &(*v8_flags.p()).memory_reducer_delay_ms.to_u32().wrapping_add(2),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &0,
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2,
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        state1 = MemoryReducer::Step(
            &raw const state0,
            &MarkCompactEventNoGarbageLeft(2.0, *MemoryReducer_kCommittedMemoryDelta.p()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"v8_flags.memory_reducer_delay_ms + 2".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &(*v8_flags.p()).memory_reducer_delay_ms.to_u32().wrapping_add(2),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &0,
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2,
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &PossibleGarbageEvent(0.0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FlagValue_u32_f64(
                &raw mut gtest_ar,
                c"v8_flags.gc_memory_reducer_start_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &raw const (*v8_flags.p()).gc_memory_reducer_start_delay_ms,
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &0,
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducer_State::last_gc_time_ms(&raw const state0),
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        state0 = MemoryReducer_State::CreateDone(1.0, (1000 * MB) as usize);
        state1 = MemoryReducer::Step(
            &raw const state0,
            &MarkCompactEventGarbageLeft(
                2.0,
                rt::f64_to_usize((1000 * MB) as f64 * *MemoryReducer_kCommittedMemoryFactor.p()),
            ),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"v8_flags.memory_reducer_delay_ms + 2".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &(*v8_flags.p()).memory_reducer_delay_ms.to_u32().wrapping_add(2),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &0,
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2,
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
    }
}

pub static MemoryReducer_FromDoneToWait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryReducer_FromDoneToWait_Test_test_info_() {
    *MemoryReducer_FromDoneToWait_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b433);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromDoneToWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_b433::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryReducer_FromDoneToWait_Test>>(TestFactoryImpl::<
                    MemoryReducer_FromDoneToWait_Test,
                >::internal_new_2ad89(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducer_FromDoneToWait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromWaitToWait_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromWaitToWait_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_FromWaitToWait_Test),
    pub delete: unsafe fn(*mut MemoryReducer_FromWaitToWait_Test),
    pub SetUp: unsafe fn(*mut MemoryReducer_FromWaitToWait_Test),
    pub TearDown: unsafe fn(*mut MemoryReducer_FromWaitToWait_Test),
    pub TestBody: unsafe fn(*mut MemoryReducer_FromWaitToWait_Test),
    pub Setup: unsafe fn(*mut MemoryReducer_FromWaitToWait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryReducer_FromWaitToWait_Test_VTABLE: rt::Const<
    (rt::VTable<MemoryReducer_FromWaitToWait_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducer_FromWaitToWait_Test_vtable {
        destroy: MemoryReducer_FromWaitToWait_Test::dtor,
        delete: |p0| unsafe {
            MemoryReducer_FromWaitToWait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryReducer_FromWaitToWait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryReducer_FromWaitToWait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryReducer_FromWaitToWait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut state0 = MemoryReducer_State::CreateWait(MemoryReducer::MaxNumberOfGCs().wrapping_sub(1), 1000.0, 1.0);
        let mut state1 = MemoryReducer::Step(&raw const state0, &PossibleGarbageEvent(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"state0.next_gc_start_ms()".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &MemoryReducer_State::next_gc_start_ms(&raw const state0),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        state1 = MemoryReducer::Step(
            &raw const state0,
            &TimerEventLowAllocationRate(MemoryReducer_State::next_gc_start_ms(&raw const state0) - 1.0),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"state0.next_gc_start_ms()".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &MemoryReducer_State::next_gc_start_ms(&raw const state0),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventHighAllocationRate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*v8_flags.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventPendingGC(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*v8_flags.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &MarkCompactEventGarbageLeft(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*v8_flags.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"2000".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2000,
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &MarkCompactEventNoGarbageLeft(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*v8_flags.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"2000".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2000,
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        state0 = MemoryReducer_State::CreateWait(MemoryReducer::MaxNumberOfGCs().wrapping_sub(1), 1000.0, 0.0);
        state1 = MemoryReducer::Step(
            &raw const state0,
            &TimerEventHighAllocationRate((*MemoryReducer_kWatchdogDelayMs.p()).wrapping_add(1) as f64),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"MemoryReducer::kWatchdogDelayMs + 1 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &((*MemoryReducer_kWatchdogDelayMs.p()).wrapping_add(1) as u32)
                    .wrapping_add((*v8_flags.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducer_State::last_gc_time_ms(&raw const state0),
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        state0 = MemoryReducer_State::CreateWait(MemoryReducer::MaxNumberOfGCs().wrapping_sub(1), 1000.0, 1.0);
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventHighAllocationRate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_f64(
                &raw mut gtest_ar,
                c"2000 + v8_flags.memory_reducer_delay_ms".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000u32.wrapping_add((*v8_flags.p()).memory_reducer_delay_ms.to_u32()),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducer_State::last_gc_time_ms(&raw const state0),
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
    }
}

pub static MemoryReducer_FromWaitToWait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryReducer_FromWaitToWait_Test_test_info_() {
    *MemoryReducer_FromWaitToWait_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd71);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromWaitToWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                152,
            ),
            unique_ptr_dd71::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryReducer_FromWaitToWait_Test>>(TestFactoryImpl::<
                    MemoryReducer_FromWaitToWait_Test,
                >::internal_new_07bd3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducer_FromWaitToWait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromWaitToRun_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromWaitToRun_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_FromWaitToRun_Test),
    pub delete: unsafe fn(*mut MemoryReducer_FromWaitToRun_Test),
    pub SetUp: unsafe fn(*mut MemoryReducer_FromWaitToRun_Test),
    pub TearDown: unsafe fn(*mut MemoryReducer_FromWaitToRun_Test),
    pub TestBody: unsafe fn(*mut MemoryReducer_FromWaitToRun_Test),
    pub Setup: unsafe fn(*mut MemoryReducer_FromWaitToRun_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryReducer_FromWaitToRun_Test_VTABLE: rt::Const<(rt::VTable<MemoryReducer_FromWaitToRun_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducer_FromWaitToRun_Test_vtable {
            destroy: MemoryReducer_FromWaitToRun_Test::dtor,
            delete: |p0| unsafe {
                MemoryReducer_FromWaitToRun_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemoryReducer_FromWaitToRun_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemoryReducer_FromWaitToRun_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryReducer_FromWaitToRun_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let state0 = MemoryReducer_State::CreateWait(0, 1000.0, 1.0);
        let mut state1 = MemoryReducer::Step(
            &raw const state0,
            &TimerEventLowAllocationRate(MemoryReducer_State::next_gc_start_ms(&raw const state0) + 1.0),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kRun,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs() + 1".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0).wrapping_add(1),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        state1 = MemoryReducer::Step(
            &raw const state0,
            &TimerEventHighAllocationRate((*MemoryReducer_kWatchdogDelayMs.p()).wrapping_add(2) as f64),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kRun,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs() + 1".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0).wrapping_add(1),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static MemoryReducer_FromWaitToRun_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryReducer_FromWaitToRun_Test_test_info_() {
    *MemoryReducer_FromWaitToRun_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d278);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromWaitToRun".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                215,
            ),
            unique_ptr_d278::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryReducer_FromWaitToRun_Test>>(TestFactoryImpl::<
                    MemoryReducer_FromWaitToRun_Test,
                >::internal_new_ca499(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducer_FromWaitToRun_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromWaitToDone_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromWaitToDone_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_FromWaitToDone_Test),
    pub delete: unsafe fn(*mut MemoryReducer_FromWaitToDone_Test),
    pub SetUp: unsafe fn(*mut MemoryReducer_FromWaitToDone_Test),
    pub TearDown: unsafe fn(*mut MemoryReducer_FromWaitToDone_Test),
    pub TestBody: unsafe fn(*mut MemoryReducer_FromWaitToDone_Test),
    pub Setup: unsafe fn(*mut MemoryReducer_FromWaitToDone_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryReducer_FromWaitToDone_Test_VTABLE: rt::Const<
    (rt::VTable<MemoryReducer_FromWaitToDone_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryReducer_FromWaitToDone_Test_vtable {
        destroy: MemoryReducer_FromWaitToDone_Test::dtor,
        delete: |p0| unsafe {
            MemoryReducer_FromWaitToDone_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryReducer_FromWaitToDone_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryReducer_FromWaitToDone_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryReducer_FromWaitToDone_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        if MemoryReducer::MaxNumberOfGCs() <= 1 {
            return;
        }
        let state0 = MemoryReducer_State::CreateWait(MemoryReducer::MaxNumberOfGCs(), 0.0, 1.0);
        let mut state1 = MemoryReducer::Step(&raw const state0, &TimerEventLowAllocationRate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducer_State::last_gc_time_ms(&raw const state0),
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventHighAllocationRate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducer_State::last_gc_time_ms(&raw const state0),
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventPendingGC(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        251,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"state0.last_gc_time_ms()".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &MemoryReducer_State::last_gc_time_ms(&raw const state0),
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static MemoryReducer_FromWaitToDone_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryReducer_FromWaitToDone_Test_test_info_() {
    *MemoryReducer_FromWaitToDone_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfc5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromWaitToDone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_cfc5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryReducer_FromWaitToDone_Test>>(TestFactoryImpl::<
                    MemoryReducer_FromWaitToDone_Test,
                >::internal_new_1d3e1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducer_FromWaitToDone_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromRunToRun_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromRunToRun_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_FromRunToRun_Test),
    pub delete: unsafe fn(*mut MemoryReducer_FromRunToRun_Test),
    pub SetUp: unsafe fn(*mut MemoryReducer_FromRunToRun_Test),
    pub TearDown: unsafe fn(*mut MemoryReducer_FromRunToRun_Test),
    pub TestBody: unsafe fn(*mut MemoryReducer_FromRunToRun_Test),
    pub Setup: unsafe fn(*mut MemoryReducer_FromRunToRun_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryReducer_FromRunToRun_Test_VTABLE: rt::Const<(rt::VTable<MemoryReducer_FromRunToRun_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducer_FromRunToRun_Test_vtable {
            destroy: MemoryReducer_FromRunToRun_Test::dtor,
            delete: |p0| unsafe {
                MemoryReducer_FromRunToRun_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemoryReducer_FromRunToRun_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemoryReducer_FromRunToRun_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryReducer_FromRunToRun_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let state0 = MemoryReducer_State::CreateRun(1);
        let mut state1 = MemoryReducer::Step(&raw const state0, &TimerEventLowAllocationRate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kRun,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventHighAllocationRate(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kRun,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        267,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &TimerEventPendingGC(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kRun,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        271,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        state1 = MemoryReducer::Step(&raw const state0, &PossibleGarbageEvent(2e03));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kRun".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kRun,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        276,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static MemoryReducer_FromRunToRun_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryReducer_FromRunToRun_Test_test_info_() {
    *MemoryReducer_FromRunToRun_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_093b_2093b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromRunToRun".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                256,
            ),
            __Cr_unique_ptr_093b_2093b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryReducer_FromRunToRun_Test>>(TestFactoryImpl::<
                    MemoryReducer_FromRunToRun_Test,
                >::internal_new_7e661(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducer_FromRunToRun_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromRunToDone_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromRunToDone_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_FromRunToDone_Test),
    pub delete: unsafe fn(*mut MemoryReducer_FromRunToDone_Test),
    pub SetUp: unsafe fn(*mut MemoryReducer_FromRunToDone_Test),
    pub TearDown: unsafe fn(*mut MemoryReducer_FromRunToDone_Test),
    pub TestBody: unsafe fn(*mut MemoryReducer_FromRunToDone_Test),
    pub Setup: unsafe fn(*mut MemoryReducer_FromRunToDone_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryReducer_FromRunToDone_Test_VTABLE: rt::Const<(rt::VTable<MemoryReducer_FromRunToDone_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducer_FromRunToDone_Test_vtable {
            destroy: MemoryReducer_FromRunToDone_Test::dtor,
            delete: |p0| unsafe {
                MemoryReducer_FromRunToDone_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemoryReducer_FromRunToDone_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemoryReducer_FromRunToDone_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryReducer_FromRunToDone_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let started_gcs: i32 = if MemoryReducer::MaxNumberOfGCs() > 1 { 2 } else { 1 };
        let mut state0 = MemoryReducer_State::CreateRun(started_gcs);
        let mut state1 = MemoryReducer::Step(&raw const state0, &MarkCompactEventNoGarbageLeft(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"2000".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2000,
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        state0 = MemoryReducer_State::CreateRun(MemoryReducer::MaxNumberOfGCs());
        state1 = MemoryReducer::Step(&raw const state0, &MarkCompactEventGarbageLeft(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kDone".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kDone,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        293,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static MemoryReducer_FromRunToDone_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryReducer_FromRunToDone_Test_test_info_() {
    *MemoryReducer_FromRunToDone_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1398_31398);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromRunToDone".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                280,
            ),
            __Cr_unique_ptr_1398_31398::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryReducer_FromRunToDone_Test>>(TestFactoryImpl::<
                    MemoryReducer_FromRunToDone_Test,
                >::internal_new_5d241(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducer_FromRunToDone_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromRunToWait_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducer_FromRunToWait_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryReducer_FromRunToWait_Test),
    pub delete: unsafe fn(*mut MemoryReducer_FromRunToWait_Test),
    pub SetUp: unsafe fn(*mut MemoryReducer_FromRunToWait_Test),
    pub TearDown: unsafe fn(*mut MemoryReducer_FromRunToWait_Test),
    pub TestBody: unsafe fn(*mut MemoryReducer_FromRunToWait_Test),
    pub Setup: unsafe fn(*mut MemoryReducer_FromRunToWait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryReducer_FromRunToWait_Test_VTABLE: rt::Const<(rt::VTable<MemoryReducer_FromRunToWait_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducer_FromRunToWait_Test_vtable {
            destroy: MemoryReducer_FromRunToWait_Test::dtor,
            delete: |p0| unsafe {
                MemoryReducer_FromRunToWait_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemoryReducer_FromRunToWait_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemoryReducer_FromRunToWait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemoryReducer_FromRunToWait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        if MemoryReducer::MaxNumberOfGCs() <= 1 {
            return;
        }
        let mut state0 = MemoryReducer_State::CreateRun(2);
        let mut state1 = MemoryReducer_State::CreateDone(1.0, 0);
        if MemoryReducer::MaxNumberOfGCs() > 2 {
            state1 = MemoryReducer::Step(&raw const state0, &MarkCompactEventGarbageLeft(2e03, 0));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"MemoryReducer::kWait".as_ptr(),
                    c"state1.id()".as_ptr(),
                    &MemoryReducer::kWait,
                    &MemoryReducer_State::id(&raw const state1),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            306,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_f64(
                    &raw mut gtest_ar,
                    c"2000 + MemoryReducer::kShortDelayMs".as_ptr(),
                    c"state1.next_gc_start_ms()".as_ptr(),
                    &2000i32.wrapping_add(*MemoryReducer_kShortDelayMs.p()),
                    &MemoryReducer_State::next_gc_start_ms(&raw const state1),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            307,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"state0.started_gcs()".as_ptr(),
                    c"state1.started_gcs()".as_ptr(),
                    &MemoryReducer_State::started_gcs(&raw const state0),
                    &MemoryReducer_State::started_gcs(&raw const state1),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            308,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_f64(
                    &raw mut gtest_ar,
                    c"2000".as_ptr(),
                    c"state1.last_gc_time_ms()".as_ptr(),
                    &2000,
                    &MemoryReducer_State::last_gc_time_ms(&raw const state1),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            309,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        state0 = MemoryReducer_State::CreateRun(1);
        state1 = MemoryReducer::Step(&raw const state0, &MarkCompactEventNoGarbageLeft(2e03, 0));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"MemoryReducer::kWait".as_ptr(),
                c"state1.id()".as_ptr(),
                &MemoryReducer::kWait,
                &MemoryReducer_State::id(&raw const state1),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        315,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"2000 + MemoryReducer::kShortDelayMs".as_ptr(),
                c"state1.next_gc_start_ms()".as_ptr(),
                &2000i32.wrapping_add(*MemoryReducer_kShortDelayMs.p()),
                &MemoryReducer_State::next_gc_start_ms(&raw const state1),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"state0.started_gcs()".as_ptr(),
                c"state1.started_gcs()".as_ptr(),
                &MemoryReducer_State::started_gcs(&raw const state0),
                &MemoryReducer_State::started_gcs(&raw const state1),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"2000".as_ptr(),
                c"state1.last_gc_time_ms()".as_ptr(),
                &2000,
                &MemoryReducer_State::last_gc_time_ms(&raw const state1),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static MemoryReducer_FromRunToWait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryReducer_FromRunToWait_Test_test_info_() {
    *MemoryReducer_FromRunToWait_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a67);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryReducer".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FromRunToWait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                297,
            ),
            unique_ptr_6a67::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryReducer_FromRunToWait_Test>>(TestFactoryImpl::<
                    MemoryReducer_FromRunToWait_Test,
                >::internal_new_af615(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryReducer_FromRunToWait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut MockTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockTaskRunner),
    pub delete: unsafe fn(*mut MockTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub delay_: f64,
    pub task_: __Cr_unique_ptr_Task_abff1,
}

pub static MockTaskRunner_VTABLE: rt::Const<(rt::VTable<MockTaskRunner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockTaskRunner_vtable {
        IdleTasksEnabled: MockTaskRunner::IdleTasksEnabled,
        NonNestableTasksEnabled: MockTaskRunner::NonNestableTasksEnabled,
        NonNestableDelayedTasksEnabled: MockTaskRunner::NonNestableDelayedTasksEnabled,
        destroy: MockTaskRunner::dtor,
        delete: |p0| unsafe {
            MockTaskRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PostTaskImpl: |p0, p1, p2| unsafe { MockTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2) },
        PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
            MockTaskRunner::PostNonNestableTaskImpl(p0, rt::same_bytes(p1), p2)
        },
        PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::PostNonNestableDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostIdleTaskImpl: |p0, p1, p2| unsafe { MockTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2) },
    },
},));

impl MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TaskRunner::new(), delay_: -1.0, task_: __Cr_unique_ptr_Task_abff1::new_157() };
        this.base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(&raw mut (*this).task_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(&raw mut (*this).task_, &raw mut task);
    }

    #[inline]
    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_85ea5.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        (*this).delay_ = delay_in_seconds;
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_36b2d.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostNonNestableDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Self::PostDelayedTaskImpl(this, __Cr_unique_ptr_Task_abff1::new(&raw mut task), delay_in_seconds, location);
    }

    #[inline]
    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn PendingTask(this: *const Self) -> bool {
        !op_eq::<Task, __Cr_default_delete_b7b17<Task>>((*this).task_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn PerformTask(this: *mut Self) {
        let mut task = __Cr_unique_ptr_Task_abff1::new(&raw mut (*this).task_);
        let _task = rt::guard(&raw mut task);
        let this_1 = task.op_arrow();
        ((**(this_1 as *const *const Task_vtable)).Run)(this_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerMockPlatform {
    pub base: DefaultPlatform,
    pub save_flags_: SaveFlags,
    pub default_platform_: *mut Platform,
    pub task_runner_: shared_ptr<MockTaskRunner>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryReducerMockPlatform_vtable {
    pub destroy: unsafe fn(*mut MemoryReducerMockPlatform),
    pub delete: unsafe fn(*mut MemoryReducerMockPlatform),
    pub GetPageAllocator: unsafe fn(*mut MemoryReducerMockPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut MemoryReducerMockPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut MemoryReducerMockPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut MemoryReducerMockPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut MemoryReducerMockPlatform) -> i32,
    pub GetForegroundTaskRunner:
        unsafe fn(*mut MemoryReducerMockPlatform, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut MemoryReducerMockPlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut MemoryReducerMockPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut MemoryReducerMockPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut MemoryReducerMockPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut MemoryReducerMockPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut MemoryReducerMockPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut MemoryReducerMockPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut MemoryReducerMockPlatform),
    pub GetHighAllocationThroughputObserver:
        unsafe fn(*mut MemoryReducerMockPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl:
        unsafe fn(*mut MemoryReducerMockPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl:
        unsafe fn(*mut MemoryReducerMockPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut MemoryReducerMockPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

pub static MemoryReducerMockPlatform_VTABLE: rt::Const<(rt::VTable<MemoryReducerMockPlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryReducerMockPlatform_vtable {
            destroy: MemoryReducerMockPlatform::dtor,
            delete: |p0| unsafe {
                MemoryReducerMockPlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetPageAllocator: |p0| unsafe { DefaultPlatform::GetPageAllocator(p0 as *mut DefaultPlatform) },
            GetThreadIsolatedAllocator: |p0| unsafe {
                DefaultPlatform::GetThreadIsolatedAllocator(p0 as *mut DefaultPlatform)
            },
            GetZeroSegmentSize: |p0| unsafe { DefaultPlatform::GetZeroSegmentSize(p0 as *mut DefaultPlatform) },
            OnCriticalMemoryPressure: |p0| unsafe { Platform::OnCriticalMemoryPressure(p0 as *mut Platform) },
            NumberOfWorkerThreads: |p0| unsafe { DefaultPlatform::NumberOfWorkerThreads(p0 as *mut DefaultPlatform) },
            GetForegroundTaskRunner: MemoryReducerMockPlatform::GetForegroundTaskRunner,
            IdleTasksEnabled: |p0, p1| unsafe { DefaultPlatform::IdleTasksEnabled(p0 as *mut DefaultPlatform, p1) },
            CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
            CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
            MonotonicallyIncreasingTime: |p0| unsafe {
                DefaultPlatform::MonotonicallyIncreasingTime(p0 as *mut DefaultPlatform)
            },
            CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
            CurrentClockTimeMillis: |p0| unsafe { DefaultPlatform::CurrentClockTimeMillis(p0 as *mut DefaultPlatform) },
            CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
                Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
            },
            GetStackTracePrinter: |p0| unsafe { DefaultPlatform::GetStackTracePrinter(p0 as *mut DefaultPlatform) },
            GetTracingController: |p0| unsafe { DefaultPlatform::GetTracingController(p0 as *mut DefaultPlatform) },
            DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
            GetHighAllocationThroughputObserver: |p0| unsafe {
                Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
            },
            CreateJobImpl: |p0, p1, p2, p3| unsafe {
                DefaultPlatform::CreateJobImpl(p0 as *mut DefaultPlatform, p1, rt::same_bytes(p2), p3)
            },
            PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
                DefaultPlatform::PostTaskOnWorkerThreadImpl(p0 as *mut DefaultPlatform, p1, rt::same_bytes(p2), p3)
            },
            PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
                DefaultPlatform::PostDelayedTaskOnWorkerThreadImpl(
                    p0 as *mut DefaultPlatform,
                    p1,
                    rt::same_bytes(p2),
                    p3,
                    p4,
                )
            },
        },
    },));

impl MemoryReducerMockPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, default_platform: *mut Platform) {
        DefaultPlatform::ctor(
            this as *mut DefaultPlatform,
            0,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        (*this).base.base.vptr = &raw const MemoryReducerMockPlatform_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::ctor(&raw mut (*this).save_flags_);
        (*this).default_platform_ = default_platform;
        (*this).task_runner_ = __Cr_make_shared_MockTaskRunner_0_684_d0799();
        rt::check!(!(*this).default_platform_.is_null(), V8_Fatal, c"(default_platform_) != nullptr");
        // The MemoryReducer is constructed alongside the Heap, which happens
        // before the test bodies are run. So, we choose which MemoryReducer we use
        // here.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).memory_reducer_limit_based, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_incremental_marking, false);
        DefaultPlatform::EnsureBackgroundTaskRunnerInitialized(this as *mut DefaultPlatform);
        V8::SetPlatformForTesting(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if V8::GetCurrentPlatform() == this as *mut Platform {
            V8::SetPlatformForTesting((*this).default_platform_);
        }
        <shared_ptr<MockTaskRunner>>::dtor(&raw mut (*this).task_runner_);
        SaveFlags::dtor(&raw mut (*this).save_flags_);
        DefaultPlatform::dtor(this as *mut DefaultPlatform);
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        p1: *mut Isolate,
        p2: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::__Cr_new_T_407_d4e4d::<MockTaskRunner>((*this).task_runner_)
    }

    #[inline]
    pub unsafe fn PendingTask(this: *const Self) -> bool {
        MockTaskRunner::PendingTask((*this).task_runner_.op_arrow())
    }

    #[inline]
    pub unsafe fn PerformTask(this: *mut Self) { MockTaskRunner::PerformTask((*this).task_runner_.op_arrow()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMemoryReducerMockPlatformMixin_TestWithPlatform {
    pub base: WithDefaultPlatformMixin<Test>,
    pub mock_platform_: MemoryReducerMockPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMemoryReducerMockPlatformMixin_TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithMemoryReducerMockPlatformMixin_TestWithPlatform),
    pub delete: unsafe fn(*mut WithMemoryReducerMockPlatformMixin_TestWithPlatform),
    pub SetUp: unsafe fn(*mut WithMemoryReducerMockPlatformMixin_TestWithPlatform),
    pub TearDown: unsafe fn(*mut WithMemoryReducerMockPlatformMixin_TestWithPlatform),
    pub TestBody: unsafe fn(*mut WithMemoryReducerMockPlatformMixin_TestWithPlatform),
    pub Setup:
        unsafe fn(*mut WithMemoryReducerMockPlatformMixin_TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithMemoryReducerMockPlatformMixin_TestWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithMemoryReducerMockPlatformMixin_TestWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithMemoryReducerMockPlatformMixin_TestWithPlatform_vtable {
        destroy: WithMemoryReducerMockPlatformMixin_TestWithPlatform::dtor,
        delete: |p0| unsafe {
            WithMemoryReducerMockPlatformMixin_TestWithPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithMemoryReducerMockPlatformMixin_TestWithPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WithMemoryReducerMockPlatformMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        MemoryReducerMockPlatform::dtor(&raw mut (*this).mock_platform_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr =
            &raw const WithMemoryReducerMockPlatformMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        MemoryReducerMockPlatform::ctor(
            &raw mut (*this).mock_platform_,
            WithDefaultPlatformMixin::<Test>::platform(this as *const WithDefaultPlatformMixin<Test>),
        );
    }

    #[inline]
    pub unsafe fn mock_platform(this: *mut Self) -> *mut MemoryReducerMockPlatform { &raw mut (*this).mock_platform_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test {
    pub base: WithContextMixin_bafd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test_vtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test),
    pub SetUp: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test),
    pub TearDown: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test),
    pub TestBody: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test),
    pub Setup: unsafe fn(
        *mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test_vtable {
        destroy: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test::dtor,
        delete: |p0| unsafe {
            LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_bafd::v8_ctor_23f5d(this as *mut WithContextMixin_bafd);
        *(this as *mut *const rt::Table) =
            &raw const LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false); // For SimulateFullSpace.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_incremental_marking, false);
        FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).memory_reducer_delay_ms, 0);
        let i_isolate = WithIsolateScopeMixin_7b75::i_isolate(this as *const WithIsolateScopeMixin_7b75);
        let heap = WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>::heap(
            this as *const WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>,
        );
        let platform = WithMemoryReducerMockPlatformMixin_TestWithPlatform::mock_platform(
            this as *mut WithMemoryReducerMockPlatformMixin_TestWithPlatform,
        );
        let marking = Heap::incremental_marking(heap);
        let memory_reducer = Heap::memory_reducer(heap) as *mut LimitBasedMemoryReducer;
        Heap::CollectGarbage(
            heap,
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        rt::check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), V8_Fatal, c"memory_reducer->is_scheduled()");
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>::SimulateFullSpace(Heap::old_space(
            heap,
        )
            as *mut PagedSpace);
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            (V8HeapTrait::kMinimumAllocationLimitGrowingStep / kTaggedSize as usize) as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        // Run the MemoryReducer task.
        MemoryReducerMockPlatform::PerformTask(platform);
        // Check that we do a GC here, and reschedule memory reducer.
        rt::check!(!IncrementalMarking::IsStopped(marking), V8_Fatal, c"!marking->IsStopped()");
        rt::check!(Heap::ShouldReduceMemory(heap), V8_Fatal, c"heap->ShouldReduceMemory()");
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
        rt::check!(IncrementalMarking::IsMajorMarking(marking), V8_Fatal, c"marking->IsMajorMarking()");
        while IncrementalMarking::IsMajorMarking(marking) {
            MemoryReducerMockPlatform::PerformTask(platform);
        }
        rt::check!(IncrementalMarking::IsStopped(marking), V8_Fatal, c"marking->IsStopped()");
        let _cmp = base_CmpEQImpl_T_T_424_100d3(
            embedder_stack_state::kNoHeapPointers,
            HeapBase::stack_state_of_prev_gc(HeapBase::internal_From_HeapHandle_ref_39c7f(CppHeap::GetHeapHandle(
                Heap::cpp_heap(heap),
            ))),
        );
        rt::check!(_cmp, V8_Fatal, c"cppgc::EmbedderStackState::kNoHeapPointers == cppgc::internal::HeapBase::From(heap->cpp_heap()->GetHeapHandle()) .stack_state_of_prev_gc()");
        // We did a GC, so memory reducer should be rescheduled.
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        rt::check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), V8_Fatal, c"memory_reducer->is_scheduled()");
        // Run the memory reducer task. Since we haven't allocated since the last
        // GC, this should not reschedule.
        MemoryReducerMockPlatform::PerformTask(platform);
        rt::check!(!MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"!platform.PendingTask()");
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
        rt::check!(IncrementalMarking::IsStopped(marking), V8_Fatal, c"marking->IsStopped()");
    }
}

pub static LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test_test_info_() {
    *LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9719);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LimitBasedMemoryReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LimitBasedMemoryReducerTriggersGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    431,
                );
                t_2.live()
            },
            GetTypeId_3706(),
            SuiteApiResolver::<WithContextMixin_bafd>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                431,
            ),
            SuiteApiResolver::<WithContextMixin_bafd>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                431,
            ),
            unique_ptr_9719::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test>,
                >(TestFactoryImpl::<
                    LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test,
                >::internal_new_06be4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LimitBasedMemoryReducerTest_LimitBasedMemoryReducerTriggersGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_bafd::v8_dtor_e6cd2(this as *mut WithContextMixin_bafd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test {
    pub base: WithContextMixin_bafd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test_vtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test),
    pub SetUp: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test),
    pub TearDown: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test),
    pub TestBody: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test),
    pub Setup: unsafe fn(
        *mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test_vtable {
        destroy: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test::dtor,
        delete: |p0| unsafe {
            LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_bafd::v8_ctor_23f5d(this as *mut WithContextMixin_bafd);
        *(this as *mut *const rt::Table) =
            &raw const LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() || !(*v8_flags.p()).memory_reducer.to_bool() {
            return;
        }
        FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).memory_reducer_delay_ms, 0);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin_7b75::i_isolate(this as *const WithIsolateScopeMixin_7b75),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let heap = WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>::heap(
            this as *const WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>,
        );
        let platform = WithMemoryReducerMockPlatformMixin_TestWithPlatform::mock_platform(
            this as *mut WithMemoryReducerMockPlatformMixin_TestWithPlatform,
        );
        let memory_reducer = Heap::memory_reducer(heap) as *mut LimitBasedMemoryReducer;
        HeapLimits::UpdateConsumedAfterGC(Heap::limits(heap));
        rt::check!(!MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"!platform.PendingTask()");
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
        // Trigger MemoryReducer and run a GC.
        LimitBasedMemoryReducer::NotifyMarkCompact(memory_reducer, 0);
        rt::check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), V8_Fatal, c"memory_reducer->is_scheduled()");
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        MemoryReducerMockPlatform::PerformTask(platform);
        // We did not do a GC, so don't reschedule.
        rt::check!(!MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"!platform.PendingTask()");
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
    }
}

pub static LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test_test_info_() {
    *LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5beb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LimitBasedMemoryReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LimitBasedMemoryReducerNotifyMarkCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            GetTypeId_3706(),
            SuiteApiResolver::<WithContextMixin_bafd>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<WithContextMixin_bafd>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                487,
            ),
            unique_ptr_5beb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test>,
                >(TestFactoryImpl::<
                    LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test,
                >::internal_new_5c955());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LimitBasedMemoryReducerTest_LimitBasedMemoryReducerNotifyMarkCompact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_bafd::v8_dtor_e6cd2(this as *mut WithContextMixin_bafd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test {
    pub base: WithContextMixin_bafd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test_vtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test),
    pub SetUp: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test),
    pub TearDown: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test),
    pub TestBody: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test),
    pub Setup: unsafe fn(
        *mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test_vtable {
        destroy: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test::dtor,
        delete: |p0| unsafe {
            LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_bafd::v8_ctor_23f5d(this as *mut WithContextMixin_bafd);
        *(this as *mut *const rt::Table) =
            &raw const LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() || !(*v8_flags.p()).memory_reducer.to_bool() {
            return;
        }
        FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).memory_reducer_delay_ms, 0);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin_7b75::i_isolate(this as *const WithIsolateScopeMixin_7b75),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin_7b75::i_isolate(this as *const WithIsolateScopeMixin_7b75);
        let heap = WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>::heap(
            this as *const WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>,
        );
        let platform = WithMemoryReducerMockPlatformMixin_TestWithPlatform::mock_platform(
            this as *mut WithMemoryReducerMockPlatformMixin_TestWithPlatform,
        );
        let memory_reducer = Heap::memory_reducer(heap) as *mut LimitBasedMemoryReducer;
        HeapLimits::UpdateConsumedAfterGC(Heap::limits(heap));
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
        rt::check!(!MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"!platform.PendingTask()");
        // Send to background.
        crate::src::execution::isolate::Isolate::SetPriority(isolate, isolate_priority::kBestEffort);
        // MemoryReducer should not be running yet, but the task to start it should
        // be scheduled by us going to background.
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        // Run the task to schedule MemoryReducer.
        MemoryReducerMockPlatform::PerformTask(platform);
        // Verify that MemoryReducer was scheduled.
        rt::check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), V8_Fatal, c"memory_reducer->is_scheduled()");
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        // Run the memory reducer task.
        MemoryReducerMockPlatform::PerformTask(platform);
        // Check that we don't reschedule the memory reducer here, because we didn't
        // do a GC.
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
        rt::check!(!MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"!platform.PendingTask()");
    }
}

pub static LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test_test_info_() {
    *LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7d7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LimitBasedMemoryReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LimitBasedMemoryReducerBackgrounded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    515,
                );
                t_2.live()
            },
            GetTypeId_3706(),
            SuiteApiResolver::<WithContextMixin_bafd>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                515,
            ),
            SuiteApiResolver::<WithContextMixin_bafd>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                515,
            ),
            unique_ptr_a7d7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test>,
                >(TestFactoryImpl::<
                    LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test,
                >::internal_new_ce343());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LimitBasedMemoryReducerTest_LimitBasedMemoryReducerBackgrounded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_bafd::v8_dtor_e6cd2(this as *mut WithContextMixin_bafd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test {
    pub base: WithContextMixin_bafd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test_vtable {
    pub destroy: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test),
    pub delete: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test),
    pub SetUp: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test),
    pub TearDown: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test),
    pub TestBody: unsafe fn(*mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test),
    pub Setup: unsafe fn(
        *mut LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test_VTABLE: rt::Const<(
    rt::VTable<LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test_vtable {
        destroy: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test::dtor,
        delete: |p0| unsafe {
            LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_bafd::v8_ctor_23f5d(this as *mut WithContextMixin_bafd);
        *(this as *mut *const rt::Table) =
            &raw const LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() || !(*v8_flags.p()).memory_reducer.to_bool() {
            return;
        }
        FlagValue::<u32>::Set_u32(&raw mut (*v8_flags.p()).memory_reducer_delay_ms, 0);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin_7b75::i_isolate(this as *const WithIsolateScopeMixin_7b75),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateScopeMixin_7b75::i_isolate(this as *const WithIsolateScopeMixin_7b75);
        let heap = WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>::heap(
            this as *const WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_7b75>>,
        );
        let platform = WithMemoryReducerMockPlatformMixin_TestWithPlatform::mock_platform(
            this as *mut WithMemoryReducerMockPlatformMixin_TestWithPlatform,
        );
        let marking = Heap::incremental_marking(heap);
        let memory_reducer = Heap::memory_reducer(heap) as *mut LimitBasedMemoryReducer;
        HeapLimits::UpdateConsumedAfterGC(Heap::limits(heap));
        // Allocate 20MB in old space after the simulated GC and start major
        // incremental marking.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).memory_reducer_for_small_heaps, false);
        for _ in 0..20i32 {
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                crate::src::execution::isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                (1024 * 1024 / kTaggedSize) as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            );
        }
        Heap::StartIncrementalMarking(
            heap,
            <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            garbage_collector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
        rt::check!(IncrementalMarking::IsMajorMarking(marking), V8_Fatal, c"marking->IsMajorMarking()");
        let limit_before = HeapLimits::old_generation_allocation_limit(Heap::limits(heap));
        let consumed = Heap::OldGenerationConsumedBytes(heap);
        let _cmp = CmpGEImpl_usize_usize(limit_before, consumed);
        rt::check!(_cmp, V8_Fatal, c"limit_before >= consumed");
        // Send to background while major marking is running, which schedules
        // MemoryReducer.
        crate::src::execution::isolate::Isolate::SetPriority(isolate, isolate_priority::kBestEffort);
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        // Run ActivateMemoryReducerTask to schedule LimitBasedMemoryReducer.
        MemoryReducerMockPlatform::PerformTask(platform);
        rt::check!(LimitBasedMemoryReducer::is_scheduled(memory_reducer), V8_Fatal, c"memory_reducer->is_scheduled()");
        rt::check!(MemoryReducerMockPlatform::PendingTask(platform), V8_Fatal, c"platform.PendingTask()");
        // Run LimitBasedMemoryReducer::TimerTask while major marking is running.
        MemoryReducerMockPlatform::PerformTask(platform);
        rt::check!(
            !LimitBasedMemoryReducer::is_scheduled(memory_reducer),
            V8_Fatal,
            c"!memory_reducer->is_scheduled()"
        );
        // Limits must not be shrunk while major incremental marking is running.
        let _cmp = CmpEQImpl_usize_usize(limit_before, HeapLimits::old_generation_allocation_limit(Heap::limits(heap)));
        rt::check!(_cmp, V8_Fatal, c"limit_before == heap->limits()->old_generation_allocation_limit()");
        let _cmp = CmpGEImpl_usize_usize(HeapLimits::old_generation_allocation_limit(Heap::limits(heap)), consumed);
        rt::check!(_cmp, V8_Fatal, c"heap->limits()->old_generation_allocation_limit() >= consumed");
    }
}

pub static LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test_test_info_() {
    *LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd68);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LimitBasedMemoryReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LimitBasedMemoryReducerOvershoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    556,
                );
                t_2.live()
            },
            GetTypeId_3706(),
            SuiteApiResolver::<WithContextMixin_bafd>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                556,
            ),
            SuiteApiResolver::<WithContextMixin_bafd>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-reducer-unittest.cc".as_ptr(),
                556,
            ),
            unique_ptr_cd68::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test>,
                >(TestFactoryImpl::<
                    LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test,
                >::internal_new_00c86());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LimitBasedMemoryReducerTest_LimitBasedMemoryReducerOvershoot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_bafd::v8_dtor_e6cd2(this as *mut WithContextMixin_bafd); }
}
