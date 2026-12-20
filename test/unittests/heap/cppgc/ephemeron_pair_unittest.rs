// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/ephemeron-pair-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
    make_garbage_collected_2, make_garbage_collected_5, make_garbage_collected_allocation_handle_3,
    make_garbage_collected_mutrtcvoid,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::{
    BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_2, BasicMemberGCedWeakMemberTag_5,
    BasicMemberMixinStrongMemberTag_4, BasicMemberMixinWeakMemberTag,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::{EphemeronPair, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrEphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest, UniquePtrEphemeronPairTestEmptyKeyTest,
    UniquePtrEphemeronPairTestEmptyValueTest, UniquePtrEphemeronPairTestEphemeronPairWithEmptyMixinValueTest,
    UniquePtrEphemeronPairTestEphemeronPairWithKeyInConstructionTest,
    UniquePtrEphemeronPairTestEphemeronPairWithMixinKeyTest, UniquePtrEphemeronPairTestTraceEphemeronDispatchTest,
    UniquePtrEphemeronPairTestValueMarkedWhenKeyIsMarkedTest, UniquePtrEphemeronPairTestValueNotMarkedBeforeKeyTest,
    UniquePtrEphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest, UniquePtrMarker, allocator, make_unique,
    make_unique_8,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::{Marker, MarkerBase};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::inspector::v8_console::Construct;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    make_garbage_collected_ephemeron_holder, make_garbage_collected_ephemeron_holder_with_mixins_g_ced_with_mixin,
    make_garbage_collected_ephemeron_holder_with_mixins_mutrtcvoid,
};
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_175_VALUE, SOURCE_LOCATION_IMPL_206_VALUE, SOURCE_LOCATION_IMPL_289_VALUE,
    SOURCE_LOCATION_IMPL_373_VALUE, SOURCE_LOCATION_IMPL_374_VALUE, SOURCE_LOCATION_IMPL_436_VALUE,
    SOURCE_LOCATION_IMPL_494_VALUE, SOURCE_LOCATION_IMPL_506_VALUE, SOURCE_LOCATION_IMPL_587_VALUE,
    SOURCE_LOCATION_IMPL_93_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_ephemeron_pair_test, get_type_id_test_with_heap,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest;
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_void,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolder {
    pub ephemeron_pair: EphemeronPair<GCed, GCed>,
}

impl EphemeronHolder {
    #[inline]
    pub unsafe fn construct(this: *mut Self, key: *mut GCed, value: *mut GCed) {
        EphemeronPair::<GCed, GCed>::construct(&raw mut (*this).ephemeron_pair, key, value);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_ephemeron_pair::<GCed, GCed>(visitor, &raw const (*this).ephemeron_pair);
    }

    #[inline]
    pub unsafe fn ephemeron_pair(this: *const Self) -> *const EphemeronPair<GCed, GCed> {
        &raw const (*this).ephemeron_pair
    }
}

impl Construct<GCed, *mut GCed> for EphemeronHolder {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, key: *mut GCed, value: *mut GCed) {
        EphemeronHolder::construct(this, key, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTest {
    pub base: TestWithHeap,
    pub marker: UniquePtrMarker,
}

impl EphemeronPairTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const EPHEMERON_PAIR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker = UniquePtrMarker::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const EPHEMERON_PAIR_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrMarker::destroy::<(), (), ()>(&raw mut (*this).marker);
        TestWithHeap::destroy(this as *mut TestWithHeap);
    }

    pub const INCREMENTAL_PRECISE_MARKING_CONFIG: MarkingConfig = MarkingConfig {
        collection_type: CollectionType::Major,
        stack_state: EmbedderStackState::NoHeapPointers,
        marking_type: HeapMarkingType::Incremental,
        is_forced_gc: IsForcedGC::NotForced,
    };

    #[inline]
    pub unsafe fn finish_steps(this: *mut Self) { while !Self::single_step(this) {} }

    #[inline]
    pub unsafe fn finish_marking(this: *mut Self) {
        MarkerBase::finish_marking((*this).marker.arrow() as *mut MarkerBase, EmbedderStackState::NoHeapPointers);
        // Pretend do finish sweeping as StatsCollector verifies that Notify*
        // methods are called in the right order.
        StatsCollector::notify_sweeping_completed(
            HeapBase::stats_collector(Heap::from(TestWithHeap::get_heap(this as *const TestWithHeap)) as *mut HeapBase),
            HeapSweepingType::Incremental,
        );
    }

    #[inline]
    pub unsafe fn initialize_marker(this: *mut Self, heap: *mut HeapBase, platform: *mut Platform) {
        UniquePtrMarker::assign_move::<(), ()>(
            &raw mut (*this).marker,
            &mut rt::scoped(make_unique_8::<HeapBase, *mut Platform, MarkingConfig, Marker>(
                heap,
                platform,
                Self::INCREMENTAL_PRECISE_MARKING_CONFIG,
            ))
            .0,
        );
        MarkerBase::start_marking((*this).marker.arrow() as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn single_step(this: *mut Self) -> bool {
        MarkerBase::incremental_marking_step_for_testing(
            (*this).marker.arrow() as *mut MarkerBase,
            EmbedderStackState::NoHeapPointers,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTest),
    pub delete: unsafe fn(*mut EphemeronPairTest),
    pub set_up: unsafe fn(*mut EphemeronPairTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTest),
    pub test_body: unsafe fn(*mut EphemeronPairTest),
    pub setup: unsafe fn(*mut EphemeronPairTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_VTABLE: rt::Const<(rt::VTable<EphemeronPairTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EphemeronPairTestVtable {
            destroy: EphemeronPairTest::destroy,
            delete: |p0| unsafe {
                EphemeronPairTest::destroy(p0);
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
pub struct EphemeronPairTestValueMarkedWhenKeyIsMarkedTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestValueMarkedWhenKeyIsMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let mut value = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_5::<
                    *mut *mut GCed,
                    *mut *mut GCed,
                    EphemeronHolder,
                    *mut *mut GCed,
                    *mut *mut GCed,
                >(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base), &raw mut key, &raw mut value
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_587_VALUE.p() })
            )
        );
        HeapObjectHeader::try_mark_atomic(HeapObjectHeader::from_object(key as *mut rt::c_void));
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_marking(this as *mut EphemeronPairTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestValueMarkedWhenKeyIsMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ValueMarkedWhenKeyIsMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrEphemeronPairTestValueMarkedWhenKeyIsMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestValueMarkedWhenKeyIsMarkedTest>>(TestFactoryImplVtable::<EphemeronPairTestValueMarkedWhenKeyIsMarkedTest>::new_ephemeron_pair_test_value_marked_when_key_is_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTestValueMarkedWhenKeyIsMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_VALUE_MARKED_WHEN_KEY_IS_MARKED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestValueMarkedWhenKeyIsMarkedTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub delete: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest),
    pub setup: unsafe fn(*mut EphemeronPairTestValueMarkedWhenKeyIsMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_VALUE_MARKED_WHEN_KEY_IS_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestValueMarkedWhenKeyIsMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTestValueMarkedWhenKeyIsMarkedTestVtable {
        destroy: EphemeronPairTestValueMarkedWhenKeyIsMarkedTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairTestValueMarkedWhenKeyIsMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairTestValueMarkedWhenKeyIsMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let mut value = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_5::<
                    *mut *mut GCed,
                    *mut *mut GCed,
                    EphemeronHolder,
                    *mut *mut GCed,
                    *mut *mut GCed,
                >(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base), &raw mut key, &raw mut value
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_175_VALUE.p() })
            )
        );
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_marking(this as *mut EphemeronPairTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        key as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(key).IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_WHEN_KEY_IS_NOT_MARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_value_not_marked_when_key_is_not_marked_test_test_info() {
    *EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_WHEN_KEY_IS_NOT_MARKED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ValueNotMarkedWhenKeyIsNotMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrEphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest>>(TestFactoryImplVtable::<EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest>::new_ephemeron_pair_test_value_not_marked_when_key_is_not_marked_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_WHEN_KEY_IS_NOT_MARKED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub delete: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest),
    pub setup:
        unsafe fn(*mut EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_WHEN_KEY_IS_NOT_MARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTestVtable {
        destroy: EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairTestValueNotMarkedWhenKeyIsNotMarkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestValueNotMarkedBeforeKeyTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestValueNotMarkedBeforeKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let mut value = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_5::<
                    *mut *mut GCed,
                    *mut *mut GCed,
                    EphemeronHolder,
                    *mut *mut GCed,
                    *mut *mut GCed,
                >(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base), &raw mut key, &raw mut value
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_373_VALUE.p() })
            )
        );
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_steps(this as *mut EphemeronPairTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        HeapObjectHeader::try_mark_atomic(HeapObjectHeader::from_object(key as *mut rt::c_void));
        EphemeronPairTest::finish_marking(this as *mut EphemeronPairTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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
}

pub static EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_BEFORE_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_value_not_marked_before_key_test_test_info() {
    *EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_BEFORE_KEY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestValueNotMarkedBeforeKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ValueNotMarkedBeforeKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrEphemeronPairTestValueNotMarkedBeforeKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestValueNotMarkedBeforeKeyTest>>(TestFactoryImplVtable::<EphemeronPairTestValueNotMarkedBeforeKeyTest>::new_ephemeron_pair_test_value_not_marked_before_key_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTestValueNotMarkedBeforeKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_BEFORE_KEY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestValueNotMarkedBeforeKeyTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub delete: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest),
    pub setup: unsafe fn(*mut EphemeronPairTestValueNotMarkedBeforeKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_VALUE_NOT_MARKED_BEFORE_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestValueNotMarkedBeforeKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTestValueNotMarkedBeforeKeyTestVtable {
        destroy: EphemeronPairTestValueNotMarkedBeforeKeyTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairTestValueNotMarkedBeforeKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairTestValueNotMarkedBeforeKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestTraceEphemeronDispatchTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestTraceEphemeronDispatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let mut value = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_5::<
                    *mut *mut GCed,
                    *mut *mut GCed,
                    EphemeronHolder,
                    *mut *mut GCed,
                    *mut *mut GCed,
                >(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base), &raw mut key, &raw mut value
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_506_VALUE.p() })
            )
        );
        HeapObjectHeader::try_mark_atomic(HeapObjectHeader::from_object(key as *mut rt::c_void));
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_marking(this as *mut EphemeronPairTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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
}

pub static EPHEMERON_PAIR_TEST_TRACE_EPHEMERON_DISPATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_trace_ephemeron_dispatch_test_test_info() {
    *EPHEMERON_PAIR_TEST_TRACE_EPHEMERON_DISPATCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestTraceEphemeronDispatchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TraceEphemeronDispatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrEphemeronPairTestTraceEphemeronDispatchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestTraceEphemeronDispatchTest>>(TestFactoryImplVtable::<EphemeronPairTestTraceEphemeronDispatchTest>::new_ephemeron_pair_test_trace_ephemeron_dispatch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTestTraceEphemeronDispatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_TRACE_EPHEMERON_DISPATCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestTraceEphemeronDispatchTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub delete: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest),
    pub setup: unsafe fn(*mut EphemeronPairTestTraceEphemeronDispatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_TRACE_EPHEMERON_DISPATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestTraceEphemeronDispatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTestTraceEphemeronDispatchTestVtable {
        destroy: EphemeronPairTestTraceEphemeronDispatchTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairTestTraceEphemeronDispatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairTestTraceEphemeronDispatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEmptyValueTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestEmptyValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_ephemeron_holder(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    &raw mut key,
                    &mut std::ptr::null_mut::<rt::c_void>()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_289_VALUE.p() })
            )
        );
        HeapObjectHeader::try_mark_atomic(HeapObjectHeader::from_object(key as *mut rt::c_void));
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_marking(this as *mut EphemeronPairTest);
    }
}

pub static EPHEMERON_PAIR_TEST_EMPTY_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_empty_value_test_test_info() {
    *EPHEMERON_PAIR_TEST_EMPTY_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestEmptyValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrEphemeronPairTestEmptyValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestEmptyValueTest>>(
                    TestFactoryImplVtable::<EphemeronPairTestEmptyValueTest>::new_ephemeron_pair_test_empty_value_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTestEmptyValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_EMPTY_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEmptyValueTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEmptyValueTest),
    pub setup: unsafe fn(*mut EphemeronPairTestEmptyValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EMPTY_VALUE_TEST_VTABLE: rt::Const<
    (rt::VTable<EphemeronPairTestEmptyValueTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTestEmptyValueTestVtable {
        destroy: EphemeronPairTestEmptyValueTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairTestEmptyValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairTestEmptyValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEmptyKeyTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestEmptyKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut value = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_mutrtcvoid::<GCed, EphemeronHolder>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    &mut std::ptr::null_mut::<rt::c_void>(),
                    &raw mut value
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_93_VALUE.p() })
            )
        );
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_marking(this as *mut EphemeronPairTest);
        // Key is not alive and value should thus not be held alive.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static EPHEMERON_PAIR_TEST_EMPTY_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_empty_key_test_test_info() {
    *EPHEMERON_PAIR_TEST_EMPTY_KEY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestEmptyKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                133,
            ),
            UniquePtrEphemeronPairTestEmptyKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestEmptyKeyTest>>(
                    TestFactoryImplVtable::<EphemeronPairTestEmptyKeyTest>::new_ephemeron_pair_test_empty_key_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTestEmptyKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_EMPTY_KEY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEmptyKeyTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEmptyKeyTest),
    pub setup: unsafe fn(*mut EphemeronPairTestEmptyKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EMPTY_KEY_TEST_VTABLE: rt::Const<(rt::VTable<EphemeronPairTestEmptyKeyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EphemeronPairTestEmptyKeyTestVtable {
            destroy: EphemeronPairTestEmptyKeyTest::destroy,
            delete: |p0| unsafe {
                EphemeronPairTestEmptyKeyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EphemeronPairTestEmptyKeyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest {
    pub base: TestWithHeap,
}

impl EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(this as *const TestWithHeap));
        let mut value = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(this as *const TestWithHeap));
        rt::object!(
            holder = BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::construct_ephemeron_holder(
                make_garbage_collected_5::<
                    *mut *mut GCed,
                    *mut *mut GCed,
                    EphemeronHolder,
                    *mut *mut GCed,
                    *mut *mut GCed,
                >(
                    TestWithHeap::get_allocation_handle(this as *const TestWithHeap), &raw mut key, &raw mut value
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_494_VALUE.p() })
            )
        );
        // The precise GC will not find the `key` anywhere and thus clear the
        // ephemeron.
        TestWithHeap::precise_gc(this as *mut TestWithHeap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"holder->ephemeron_pair().value.Get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_2::get(
                    &raw const (*EphemeronHolder::ephemeron_pair(BasicPersistent::<
                        EphemeronHolder,
                        StrongPersistentPolicy,
                    >::arrow(holder)))
                    .value,
                ),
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"holder->ephemeron_pair().key.Get()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicMemberGCedWeakMemberTag_5::get(
                    &raw const (*EphemeronHolder::ephemeron_pair(BasicPersistent::<
                        EphemeronHolder,
                        StrongPersistentPolicy,
                    >::arrow(holder)))
                    .key,
                ),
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EPHEMERON_PAIR_GC_TEST_EPHEMERON_PAIR_KEY_AND_VALUE_ARE_CLEARED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_gc_test_ephemeron_pair_key_and_value_are_cleared_test_test_info() {
    *EPHEMERON_PAIR_GC_TEST_EPHEMERON_PAIR_KEY_AND_VALUE_ARE_CLEARED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairGCTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EphemeronPairKeyAndValueAreCleared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_type_id_test_with_heap(),
            SuiteApiResolver::<TestWithHeap>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<TestWithHeap>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrEphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest>,
                >(TestFactoryImplVtable::<
                    EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest,
                >::new_ephemeron_pair_gc_test_ephemeron_pair_key_and_value_are_cleared_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_GC_TEST_EPHEMERON_PAIR_KEY_AND_VALUE_ARE_CLEARED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub delete: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub set_up: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub tear_down: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub test_body: unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest),
    pub setup:
        unsafe fn(*mut EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_GC_TEST_EPHEMERON_PAIR_KEY_AND_VALUE_ARE_CLEARED_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTestVtable {
        destroy: EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairGCTestEphemeronPairKeyAndValueAreClearedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const MIXIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MixinVtable { trace: Mixin::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherMixin {
    pub base: GarbageCollectedMixin,
}

impl OtherMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const OTHER_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherMixinVtable {
    pub trace: unsafe fn(*const OtherMixin, *mut Visitor),
}

pub static OTHER_MIXIN_VTABLE: rt::Const<(rt::VTable<OtherMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OtherMixinVtable { trace: OtherMixin::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_other_mixin: OtherMixin,
    pub base_mixin: Mixin,
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_other_mixin: OtherMixin::new(), base_mixin: Mixin::new() };
        this.base_other_mixin.base.vptr = &raw const G_CED_WITH_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        this.base_mixin.base.vptr = &raw const G_CED_WITH_MIXIN_VTABLE.0.1.slots as *const rt::Table;
        this
    }
}

impl New for GCedWithMixin {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithMixin::new() }
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>, rt::VTable<MixinVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: GCedWithMixinVtable { trace: GCedWithMixin::trace },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(GCedWithMixin, base_mixin) as isize),
            type_info: std::ptr::null(),
            slots: MixinVtable {
                trace: |p0, p1| unsafe {
                    GCedWithMixin::trace(
                        (p0 as *const u8).sub(offset_of!(GCedWithMixin, base_mixin)) as *const GCedWithMixin,
                        p1,
                    )
                },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolderWithMixins {
    pub ephemeron_pair: EphemeronPair<Mixin, Mixin>,
}

impl EphemeronHolderWithMixins {
    #[inline]
    pub unsafe fn construct(this: *mut Self, key: *mut Mixin, value: *mut Mixin) {
        EphemeronPair::<Mixin, Mixin>::construct(&raw mut (*this).ephemeron_pair, key, value);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_ephemeron_pair_mixin(visitor, &raw const (*this).ephemeron_pair);
    }

    #[inline]
    pub unsafe fn ephemeron_pair(this: *const Self) -> *const EphemeronPair<Mixin, Mixin> {
        &raw const (*this).ephemeron_pair
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithMixinKeyTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestEphemeronPairWithMixinKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key = make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let mut value = make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(holder = BasicPersistent::<EphemeronHolderWithMixins, StrongPersistentPolicy>::construct_ephemeron_holder_with_mixins(make_garbage_collected_ephemeron_holder_with_mixins_g_ced_with_mixin(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), &raw mut key, &raw mut value), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_436_VALUE.p() })));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void::<Mixin>(
                &raw mut gtest_ar,
                c"static_cast<void*>(key)".as_ptr(),
                c"holder->ephemeron_pair().key.Get()".as_ptr(),
                &(key as *mut rt::c_void),
                &BasicMemberMixinWeakMemberTag::get(
                    &raw const (*EphemeronHolderWithMixins::ephemeron_pair(BasicPersistent::<
                        EphemeronHolderWithMixins,
                        StrongPersistentPolicy,
                    >::arrow(holder)))
                    .key,
                ),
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void::<Mixin>(
                &raw mut gtest_ar,
                c"static_cast<void*>(value)".as_ptr(),
                c"holder->ephemeron_pair().value.Get()".as_ptr(),
                &(value as *mut rt::c_void),
                &BasicMemberMixinStrongMemberTag_4::get(
                    &raw const (*EphemeronHolderWithMixins::ephemeron_pair(BasicPersistent::<
                        EphemeronHolderWithMixins,
                        StrongPersistentPolicy,
                    >::arrow(holder)))
                    .value,
                ),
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_steps(this as *mut EphemeronPairTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object(key as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        209,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(key).TryMarkAtomic()".as_ptr(),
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
        EphemeronPairTest::finish_marking(this as *mut EphemeronPairTest);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        211,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_MIXIN_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_ephemeron_pair_with_mixin_key_test_test_info() {
    *EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_MIXIN_KEY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestEphemeronPairWithMixinKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EphemeronPairWithMixinKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                196,
            ),
            UniquePtrEphemeronPairTestEphemeronPairWithMixinKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestEphemeronPairWithMixinKeyTest>>(TestFactoryImplVtable::<EphemeronPairTestEphemeronPairWithMixinKeyTest>::new_ephemeron_pair_test_ephemeron_pair_with_mixin_key_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTestEphemeronPairWithMixinKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_MIXIN_KEY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithMixinKeyTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest),
    pub setup: unsafe fn(*mut EphemeronPairTestEphemeronPairWithMixinKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_MIXIN_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestEphemeronPairWithMixinKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTestEphemeronPairWithMixinKeyTestVtable {
        destroy: EphemeronPairTestEphemeronPairWithMixinKeyTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairTestEphemeronPairWithMixinKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairTestEphemeronPairWithMixinKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithEmptyMixinValueTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestEphemeronPairWithEmptyMixinValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut key = make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(holder = BasicPersistent::<EphemeronHolderWithMixins, StrongPersistentPolicy>::construct_ephemeron_holder_with_mixins(make_garbage_collected_ephemeron_holder_with_mixins_mutrtcvoid(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), &raw mut key, &mut std::ptr::null_mut::<rt::c_void>()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_374_VALUE.p() })));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void::<Mixin>(
                &raw mut gtest_ar,
                c"static_cast<void*>(key)".as_ptr(),
                c"holder->ephemeron_pair().key.Get()".as_ptr(),
                &(key as *mut rt::c_void),
                &BasicMemberMixinWeakMemberTag::get(
                    &raw const (*EphemeronHolderWithMixins::ephemeron_pair(BasicPersistent::<
                        EphemeronHolderWithMixins,
                        StrongPersistentPolicy,
                    >::arrow(holder)))
                    .key,
                ),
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
                        c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object(key as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(key).TryMarkAtomic()".as_ptr(),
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
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_steps(this as *mut EphemeronPairTest);
        EphemeronPairTest::finish_marking(this as *mut EphemeronPairTest);
    }
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_EMPTY_MIXIN_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_ephemeron_pair_with_empty_mixin_value_test_test_info() {
    *EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_EMPTY_MIXIN_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestEphemeronPairWithEmptyMixinValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EphemeronPairWithEmptyMixinValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                214,
            ),
            UniquePtrEphemeronPairTestEphemeronPairWithEmptyMixinValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestEphemeronPairWithEmptyMixinValueTest>>(TestFactoryImplVtable::<EphemeronPairTestEphemeronPairWithEmptyMixinValueTest>::new_ephemeron_pair_test_ephemeron_pair_with_empty_mixin_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EphemeronPairTestEphemeronPairWithEmptyMixinValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_EMPTY_MIXIN_VALUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithEmptyMixinValueTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest),
    pub setup:
        unsafe fn(*mut EphemeronPairTestEphemeronPairWithEmptyMixinValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_EMPTY_MIXIN_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestEphemeronPairWithEmptyMixinValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTestEphemeronPairWithEmptyMixinValueTestVtable {
        destroy: EphemeronPairTestEphemeronPairWithEmptyMixinValueTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairTestEphemeronPairWithEmptyMixinValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairTestEphemeronPairWithEmptyMixinValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyWithCallback {
    pub _empty: u8,
}

impl KeyWithCallback {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        callback: EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure,
    ) {
        EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure::call(&raw const callback, this);
    }
}

impl concurrent_marking_unittest::Construct<EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure>
    for KeyWithCallback
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        callback: EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure,
    ) {
        KeyWithCallback::construct(this, callback)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHolderForKeyWithCallback {
    pub ephemeron_pair: EphemeronPair<KeyWithCallback, GCed>,
}

impl EphemeronHolderForKeyWithCallback {
    #[inline]
    pub unsafe fn construct(this: *mut Self, key: *mut KeyWithCallback, value: *mut GCed) {
        EphemeronPair::<KeyWithCallback, GCed>::construct(&raw mut (*this).ephemeron_pair, key, value);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_ephemeron_pair::<KeyWithCallback, GCed>(visitor, &raw const (*this).ephemeron_pair);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithKeyInConstructionTest {
    pub base: EphemeronPairTest,
}

impl EphemeronPairTestEphemeronPairWithKeyInConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let value = make_garbage_collected_allocation_handle_3::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::scoped!(BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>, holder = BasicPersistent::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>::new(SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_206_VALUE.p() })));
        EphemeronPairTest::initialize_marker(
            this as *mut EphemeronPairTest,
            Heap::from(TestWithHeap::get_heap(&raw const (*this).base.base)) as *mut HeapBase,
            &raw mut (*rt::scoped(TestWithPlatform::get_platform_handle(&raw const (*this).base.base.base)).0.get())
                .base
                .base,
        );
        EphemeronPairTest::finish_steps(this as *mut EphemeronPairTest);
        make_garbage_collected_2::<
            *mut EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure,
            KeyWithCallback,
            EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure,
            { CanContainMixins::No as i32 },
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure {
                this_: this,
                holder: &raw mut holder,
                value,
            },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_marked::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        value as *mut rt::c_void
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        269,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(value).IsMarked()".as_ptr(),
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
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_KEY_IN_CONSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ephemeron_pair_test_ephemeron_pair_with_key_in_construction_test_test_info() {
    *EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_KEY_IN_CONSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEphemeronPairTestEphemeronPairWithKeyInConstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EphemeronPairTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EphemeronPairWithKeyInConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    251,
                );
                t_2.live()
            },
            get_type_id_ephemeron_pair_test(),
            SuiteApiResolver::<EphemeronPairTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                251,
            ),
            SuiteApiResolver::<EphemeronPairTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                251,
            ),
            UniquePtrEphemeronPairTestEphemeronPairWithKeyInConstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EphemeronPairTestEphemeronPairWithKeyInConstructionTest>>(TestFactoryImplVtable::<EphemeronPairTestEphemeronPairWithKeyInConstructionTest>::new_ephemeron_pair_test_ephemeron_pair_with_key_in_construction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure {
    pub this_: *mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest,
    pub holder: *mut BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>,
    pub value: *mut GCed,
}

impl EphemeronPairTestEphemeronPairWithKeyInConstructionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut thiz: *mut KeyWithCallback) {
        // The test doesn't use conservative stack scanning to retain key to
        // avoid retaining value as a side effect.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::try_mark_atomic(
                        HeapObjectHeader::from_object(thiz as *mut rt::c_void)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/ephemeron-pair-unittest.cc".as_ptr(),
                            __size: 58,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(thiz).TryMarkAtomic()".as_ptr(),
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
        BasicPersistent::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>::assign_2(
            (*this).holder,
            make_garbage_collected_5::<
                *mut *mut KeyWithCallback,
                *const *mut GCed,
                EphemeronHolderForKeyWithCallback,
                *mut *mut KeyWithCallback,
                *const *mut GCed,
            >(
                TestWithHeap::get_allocation_handle(&raw const (*(*this).this_).base.base),
                &raw mut thiz,
                &raw const (*this).value,
            ),
        );
        // Finishing marking at this point will leave an ephemeron pair
        // reachable where the key is still in construction. The GC needs to
        // mark the value for such pairs as live in the atomic pause as they key
        // is considered live.
        EphemeronPairTest::finish_marking((*this).this_ as *mut EphemeronPairTest);
    }
}

impl EphemeronPairTestEphemeronPairWithKeyInConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EphemeronPairTest::construct(this as *mut EphemeronPairTest);
        *(this as *mut *const rt::Table) =
            &raw const EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_KEY_IN_CONSTRUCTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EphemeronPairTest::destroy(this as *mut EphemeronPairTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPairTestEphemeronPairWithKeyInConstructionTestVtable {
    pub destroy: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub delete: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub set_up: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub tear_down: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub test_body: unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest),
    pub setup:
        unsafe fn(*mut EphemeronPairTestEphemeronPairWithKeyInConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EPHEMERON_PAIR_TEST_EPHEMERON_PAIR_WITH_KEY_IN_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<EphemeronPairTestEphemeronPairWithKeyInConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EphemeronPairTestEphemeronPairWithKeyInConstructionTestVtable {
        destroy: EphemeronPairTestEphemeronPairWithKeyInConstructionTest::destroy,
        delete: |p0| unsafe {
            EphemeronPairTestEphemeronPairWithKeyInConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EphemeronPairTestEphemeronPairWithKeyInConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
