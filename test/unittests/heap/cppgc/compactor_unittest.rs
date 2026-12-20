// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/compactor-unittest.cc

use crate::include::cppgc::allocation::{
    MakeGarbageCollectedTraitInternalAllocationDispatcher_2, make_garbage_collected, make_garbage_collected_3,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::{Heap, HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::member::BasicMemberCompactableGCed;
use crate::include::cppgc::persistent::{BasicPersistent10, BasicPersistent1CompactableHolder, BasicPersistent3};
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrCompactorTestCompactAcrossPagesTest, UniquePtrCompactorTestInteriorSlotToNextObjectTest,
    UniquePtrCompactorTestInteriorSlotToPreviousObjectTest, UniquePtrCompactorTestNonEmptySpaceAllDeadTest,
    UniquePtrCompactorTestNonEmptySpaceAllLiveTest, UniquePtrCompactorTestNonEmptySpaceHalfLiveTest,
    UniquePtrCompactorTestNothingToCompactTest, UniquePtrCompactorTestOnStackSlotShouldBeFilteredTest, UniquePtrHeap,
    UniquePtrMarkerBase, allocator, make_unique, shared_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorCustomSpaceBase;
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::PAGE_SIZE;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_167_VALUE, SOURCE_LOCATION_IMPL_298_VALUE, SOURCE_LOCATION_IMPL_31_VALUE,
    SOURCE_LOCATION_IMPL_358_VALUE, SOURCE_LOCATION_IMPL_543_VALUE, SOURCE_LOCATION_IMPL_571_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_compactable_g_ced_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_compactor_test;
use crate::test_::unittests::heap::cppgc::tests::{TEST_WITH_PLATFORM_PLATFORM, TestWithPlatform};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::Construct;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.base.base.vptr = &raw const COMPACTABLE_CUSTOM_SPACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CustomSpace::<Self>::destroy(this as *mut CustomSpace<Self>); }

    pub const SPACE_INDEX: usize = 0;

    pub const SUPPORTS_COMPACTION: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpaceVtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpace),
    pub delete: unsafe fn(*mut CompactableCustomSpace),
    pub get_custom_space_index: unsafe fn(*const CompactableCustomSpace) -> CustomSpaceIndex,
    pub is_compactable: unsafe fn(*const CompactableCustomSpace) -> bool,
}

pub static COMPACTABLE_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<CompactableCustomSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompactableCustomSpaceVtable {
            destroy: CompactableCustomSpace::destroy,
            delete: |p0| unsafe {
                CompactableCustomSpace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_custom_space_index: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::get_custom_space_index(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
            is_compactable: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::is_compactable(p0 as *const CustomSpace<CompactableCustomSpace>)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableGCed {
    pub other: BasicMemberCompactableGCed,
    pub id: usize,
}

impl CompactableGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { other: BasicMemberCompactableGCed::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()), id: 0 }
    }
}

impl New for CompactableGCed {
    #[inline(always)]
    unsafe fn new() -> Self { CompactableGCed::new() }
}

impl CompactableGCed {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *G_DESTRUCTOR_CALLCOUNT.p() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_3::<Self>(visitor, &raw const (*this).other);
        Visitor::register_movable_reference::<Self>(
            visitor,
            BasicMemberCompactableGCed::get_slot_for_testing(&raw const (*this).other),
        );
    }
}

impl Destroy for CompactableGCed {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CompactableGCed::destroy(this) }
}

pub static G_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableHolder<const NUM_OBJECTS: i32, const N: usize> {
    pub objects: [BasicMemberCompactableGCed; N],
}

impl CompactableHolder<10, 10> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).objects = [
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
            BasicMemberCompactableGCed::new(),
        ];
        for i in 0..10i32 {
            BasicMemberCompactableGCed::assign_ptr(
                (&raw mut (*this).objects as *mut BasicMemberCompactableGCed).offset(i as isize),
                make_garbage_collected::<
                    CompactableGCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>,
                    { CompactableCustomSpace::SPACE_INDEX },
                >(allocation_handle),
            );
        }
    }
}

impl CompactableHolder<1, 1> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).objects = [BasicMemberCompactableGCed::new()];
        for i in 0..1i32 {
            BasicMemberCompactableGCed::assign_ptr(
                (&raw mut (*this).objects as *mut BasicMemberCompactableGCed).offset(i as isize),
                make_garbage_collected::<
                    CompactableGCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>,
                    { CompactableCustomSpace::SPACE_INDEX },
                >(allocation_handle),
            );
        }
    }
}

impl CompactableHolder<3, 3> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).objects =
            [BasicMemberCompactableGCed::new(), BasicMemberCompactableGCed::new(), BasicMemberCompactableGCed::new()];
        for i in 0..3i32 {
            BasicMemberCompactableGCed::assign_ptr(
                (&raw mut (*this).objects as *mut BasicMemberCompactableGCed).offset(i as isize),
                make_garbage_collected::<
                    CompactableGCed,
                    MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>,
                    { CompactableCustomSpace::SPACE_INDEX },
                >(allocation_handle),
            );
        }
    }
}

impl<const NUM_OBJECTS: i32, const N: usize> CompactableHolder<NUM_OBJECTS, N> {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        for i in 0..NUM_OBJECTS {
            Visitor::trace_3::<CompactableGCed>(
                visitor,
                (&raw const (*this).objects as *const BasicMemberCompactableGCed).offset(i as isize),
            );
            Visitor::register_movable_reference::<CompactableGCed>(
                visitor,
                BasicMemberCompactableGCed::get_slot_for_testing(
                    (&raw const (*this).objects as *const BasicMemberCompactableGCed).offset(i as isize),
                ),
            );
        }
    }
}

impl Construct<AllocationHandle> for CompactableHolder<10, 10> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        CompactableHolder::<10, 10>::construct(this, allocation_handle)
    }
}

impl Construct<AllocationHandle> for CompactableHolder<1, 1> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        CompactableHolder::<1, 1>::construct(this, allocation_handle)
    }
}

impl Construct<AllocationHandle> for CompactableHolder<3, 3> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        CompactableHolder::<3, 3>::construct(this, allocation_handle)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest {
    pub base: TestWithPlatform,
    pub heap: UniquePtrHeap,
}

impl CompactorTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const COMPACTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrHeap::destroy::<(), (), ()>(&raw mut (*this).heap);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const COMPACTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = UniquePtrHeap::new();
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        VectorCustomSpaceBase::emplace_back_compactable_custom_space_3(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique::<CompactableCustomSpace>(CompactableCustomSpace::new())).0,
        );
        UniquePtrHeap::assign_move::<(), ()>(
            &raw mut (*this).heap,
            &mut rt::scoped(Heap::create(
                <shared_ptr<Platform>>::from_shared_ptr_test_platform(*TEST_WITH_PLATFORM_PLATFORM.p()),
                &mut rt::scoped(HeapOptions::new_move(&raw mut options)).0,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn start_compaction(this: *mut Self) {
        Compactor::enable_for_next_gc_for_testing(Self::compactor(this));
        Compactor::initialize_if_should_compact(
            Self::compactor(this),
            HeapMarkingType::Incremental,
            EmbedderStackState::NoHeapPointers,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Compactor::is_enabled_for_testing(Self::compactor(
                        this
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
                            __data: c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            __size: 53,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compactor().IsEnabledForTesting()".as_ptr(),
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

    #[inline]
    pub unsafe fn finish_compaction(this: *mut Self) { Compactor::compact_spaces_if_enabled(Self::compactor(this)); }

    #[inline]
    pub unsafe fn start_gc(this: *mut Self) {
        *G_DESTRUCTOR_CALLCOUNT.p() = 0;
        Self::start_compaction(this);
        heap::Heap::start_incremental_garbage_collection(Self::heap(this), GCConfig::precise_incremental_config());
    }

    #[inline]
    pub unsafe fn end_gc(this: *mut Self) {
        MarkerBase::finish_marking(
            HeapBase::marker(Self::heap(this) as *const HeapBase),
            EmbedderStackState::NoHeapPointers,
        );
        UniquePtrMarkerBase::reset_marker_base(
            HeapBase::get_marker_ref_for_testing(Self::heap(this) as *mut HeapBase),
            std::ptr::null_mut::<MarkerBase>(),
        );
        Self::finish_compaction(this);
        // Sweeping also verifies the object start bitmap.
        let sweeping_config = SweepingConfig {
            sweeping_type: HeapSweepingType::Atomic,
            compactable_space_handling: CompactableSpaceHandling::Ignore,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
        };
        Sweeper::start(HeapBase::sweeper(Self::heap(this) as *mut HeapBase), sweeping_config);
        Sweeper::finish_if_running(HeapBase::sweeper(Self::heap(this) as *mut HeapBase));
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut heap::Heap { heap::Heap::from((*this).heap.get()) }

    #[inline]
    pub unsafe fn get_allocation_handle(this: *mut Self) -> *mut AllocationHandle {
        Heap::get_allocation_handle((*this).heap.arrow())
    }

    #[inline]
    pub unsafe fn compactor(this: *mut Self) -> *mut Compactor {
        HeapBase::compactor(Self::heap(this) as *mut HeapBase)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestVtable {
    pub destroy: unsafe fn(*mut CompactorTest),
    pub delete: unsafe fn(*mut CompactorTest),
    pub set_up: unsafe fn(*mut CompactorTest),
    pub tear_down: unsafe fn(*mut CompactorTest),
    pub test_body: unsafe fn(*mut CompactorTest),
    pub setup: unsafe fn(*mut CompactorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_VTABLE: rt::Const<(rt::VTable<CompactorTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestVtable {
        destroy: CompactorTest::destroy,
        delete: |p0| unsafe {
            CompactorTest::destroy(p0);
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
pub struct CompactorTestNothingToCompactTest {
    pub base: CompactorTest,
}

impl CompactorTestNothingToCompactTest {
    pub unsafe fn test_body(this: *mut Self) {
        CompactorTest::start_compaction(this as *mut CompactorTest);
        StatsCollector::notify_marking_started(
            HeapBase::stats_collector(CompactorTest::heap(this as *mut CompactorTest) as *mut HeapBase),
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        StatsCollector::notify_marking_completed(
            HeapBase::stats_collector(CompactorTest::heap(this as *mut CompactorTest) as *mut HeapBase),
            0,
        );
        CompactorTest::finish_compaction(this as *mut CompactorTest);
        StatsCollector::notify_sweeping_completed(
            HeapBase::stats_collector(CompactorTest::heap(this as *mut CompactorTest) as *mut HeapBase),
            HeapSweepingType::Atomic,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompactorTestNothingToCompactTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NothingToCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                122,
            ),
            UniquePtrCompactorTestNothingToCompactTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompactorTestNothingToCompactTest>>(TestFactoryImplVtable::<CompactorTestNothingToCompactTest>::new_compactor_test_nothing_to_compact_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompactorTestNothingToCompactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactorTest::construct(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPACTOR_TEST_NOTHING_TO_COMPACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompactorTest::destroy(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestNothingToCompactTestVtable {
    pub destroy: unsafe fn(*mut CompactorTestNothingToCompactTest),
    pub delete: unsafe fn(*mut CompactorTestNothingToCompactTest),
    pub set_up: unsafe fn(*mut CompactorTestNothingToCompactTest),
    pub tear_down: unsafe fn(*mut CompactorTestNothingToCompactTest),
    pub test_body: unsafe fn(*mut CompactorTestNothingToCompactTest),
    pub setup: unsafe fn(*mut CompactorTestNothingToCompactTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_NOTHING_TO_COMPACT_TEST_VTABLE: rt::Const<(
    rt::VTable<CompactorTestNothingToCompactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestNothingToCompactTestVtable {
        destroy: CompactorTestNothingToCompactTest::destroy,
        delete: |p0| unsafe {
            CompactorTestNothingToCompactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompactorTestNothingToCompactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestNonEmptySpaceAllLiveTest {
    pub base: CompactorTest,
}

impl CompactorTestNonEmptySpaceAllLiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            holder = BasicPersistent10::construct_10(
                make_garbage_collected_3::<AllocationHandle, CompactableHolder<10, 10>>(
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest),
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_298_VALUE.p() })
            )
        );
        let mut references: [*mut CompactableGCed; 10] = [
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
        ];
        for i in 0..NUM_OBJECTS {
            *(&raw mut references as *mut *mut CompactableGCed).offset(i as isize) =
                BasicMemberCompactableGCed::to_compactable_g_ced_ptr(
                    (&raw mut (*BasicPersistent10::arrow(holder)).objects as *mut BasicMemberCompactableGCed)
                        .offset(i as isize),
                );
        }
        CompactorTest::start_gc(this as *mut CompactorTest);
        CompactorTest::end_gc(this as *mut CompactorTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &0,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..NUM_OBJECTS {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<BasicMemberCompactableGCed, *mut CompactableGCed>(
                    &raw mut gtest_ar,
                    c"holder->objects[i]".as_ptr(),
                    c"references[i]".as_ptr(),
                    (&raw mut (*BasicPersistent10::arrow(holder)).objects as *mut BasicMemberCompactableGCed)
                        .offset(i as isize),
                    (&raw mut references as *mut *mut CompactableGCed).offset(i as isize),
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
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            146,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_LIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_non_empty_space_all_live_test_test_info() {
    *COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_LIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompactorTestNonEmptySpaceAllLiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NonEmptySpaceAllLive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                133,
            ),
            UniquePtrCompactorTestNonEmptySpaceAllLiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompactorTestNonEmptySpaceAllLiveTest>>(TestFactoryImplVtable::<CompactorTestNonEmptySpaceAllLiveTest>::new_compactor_test_non_empty_space_all_live_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const NUM_OBJECTS: i32 = 10;

impl CompactorTestNonEmptySpaceAllLiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactorTest::construct(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_LIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompactorTest::destroy(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestNonEmptySpaceAllLiveTestVtable {
    pub destroy: unsafe fn(*mut CompactorTestNonEmptySpaceAllLiveTest),
    pub delete: unsafe fn(*mut CompactorTestNonEmptySpaceAllLiveTest),
    pub set_up: unsafe fn(*mut CompactorTestNonEmptySpaceAllLiveTest),
    pub tear_down: unsafe fn(*mut CompactorTestNonEmptySpaceAllLiveTest),
    pub test_body: unsafe fn(*mut CompactorTestNonEmptySpaceAllLiveTest),
    pub setup: unsafe fn(*mut CompactorTestNonEmptySpaceAllLiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_LIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<CompactorTestNonEmptySpaceAllLiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestNonEmptySpaceAllLiveTestVtable {
        destroy: CompactorTestNonEmptySpaceAllLiveTest::destroy,
        delete: |p0| unsafe {
            CompactorTestNonEmptySpaceAllLiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompactorTestNonEmptySpaceAllLiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestNonEmptySpaceAllDeadTest {
    pub base: CompactorTest,
}

impl CompactorTestNonEmptySpaceAllDeadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            holder = BasicPersistent10::construct_10(
                make_garbage_collected_3::<AllocationHandle, CompactableHolder<10, 10>>(
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest),
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_31_VALUE.p() })
            )
        );
        *G_DESTRUCTOR_CALLCOUNT.p() = 0;
        CompactorTest::start_gc(this as *mut CompactorTest);
        for i in 0..TEST_BODY_NUM_OBJECTS {
            BasicMemberCompactableGCed::assign_mutrtcvoid(
                (&raw mut (*BasicPersistent10::arrow(holder)).objects as *mut BasicMemberCompactableGCed)
                    .offset(i as isize),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        CompactorTest::end_gc(this as *mut CompactorTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"10u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &10,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_DEAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_non_empty_space_all_dead_test_test_info() {
    *COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_DEAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompactorTestNonEmptySpaceAllDeadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NonEmptySpaceAllDead".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrCompactorTestNonEmptySpaceAllDeadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompactorTestNonEmptySpaceAllDeadTest>>(TestFactoryImplVtable::<CompactorTestNonEmptySpaceAllDeadTest>::new_compactor_test_non_empty_space_all_dead_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_NUM_OBJECTS: i32 = 10;

impl CompactorTestNonEmptySpaceAllDeadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactorTest::construct(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_DEAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompactorTest::destroy(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestNonEmptySpaceAllDeadTestVtable {
    pub destroy: unsafe fn(*mut CompactorTestNonEmptySpaceAllDeadTest),
    pub delete: unsafe fn(*mut CompactorTestNonEmptySpaceAllDeadTest),
    pub set_up: unsafe fn(*mut CompactorTestNonEmptySpaceAllDeadTest),
    pub tear_down: unsafe fn(*mut CompactorTestNonEmptySpaceAllDeadTest),
    pub test_body: unsafe fn(*mut CompactorTestNonEmptySpaceAllDeadTest),
    pub setup: unsafe fn(*mut CompactorTestNonEmptySpaceAllDeadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_DEAD_TEST_VTABLE: rt::Const<(
    rt::VTable<CompactorTestNonEmptySpaceAllDeadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestNonEmptySpaceAllDeadTestVtable {
        destroy: CompactorTestNonEmptySpaceAllDeadTest::destroy,
        delete: |p0| unsafe {
            CompactorTestNonEmptySpaceAllDeadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompactorTestNonEmptySpaceAllDeadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestNonEmptySpaceHalfLiveTest {
    pub base: CompactorTest,
}

impl CompactorTestNonEmptySpaceHalfLiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            holder = BasicPersistent10::construct_10(
                make_garbage_collected_3::<AllocationHandle, CompactableHolder<10, 10>>(
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest),
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_358_VALUE.p() })
            )
        );
        let mut references: [*mut CompactableGCed; 10] = [
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
        ];
        for i in 0..COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_BODY_NUM_OBJECTS {
            *(&raw mut references as *mut *mut CompactableGCed).offset(i as isize) =
                BasicMemberCompactableGCed::to_compactable_g_ced_ptr(
                    (&raw mut (*BasicPersistent10::arrow(holder)).objects as *mut BasicMemberCompactableGCed)
                        .offset(i as isize),
                );
        }
        CompactorTest::start_gc(this as *mut CompactorTest);
        let mut i: i32 = 0;
        while i < COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_BODY_NUM_OBJECTS {
            BasicMemberCompactableGCed::assign_mutrtcvoid(
                (&raw mut (*BasicPersistent10::arrow(holder)).objects as *mut BasicMemberCompactableGCed)
                    .offset(i as isize),
                std::ptr::null_mut::<rt::c_void>(),
            );
            i += 2;
        }
        CompactorTest::end_gc(this as *mut CompactorTest);
        // Half of object were destroyed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &5,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Remaining objects are compacted.
        let mut i: i32 = 1;
        while i < COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_BODY_NUM_OBJECTS {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<BasicMemberCompactableGCed, *mut CompactableGCed>(
                    &raw mut gtest_ar,
                    c"holder->objects[i]".as_ptr(),
                    c"references[i / 2]".as_ptr(),
                    (&raw mut (*BasicPersistent10::arrow(holder)).objects as *mut BasicMemberCompactableGCed)
                        .offset(i as isize),
                    (&raw mut references as *mut *mut CompactableGCed).offset((i / 2) as isize),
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
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            182,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 2;
        }
    }
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_non_empty_space_half_live_test_test_info() {
    *COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompactorTestNonEmptySpaceHalfLiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NonEmptySpaceHalfLive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                164,
            ),
            UniquePtrCompactorTestNonEmptySpaceHalfLiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompactorTestNonEmptySpaceHalfLiveTest>>(TestFactoryImplVtable::<CompactorTestNonEmptySpaceHalfLiveTest>::new_compactor_test_non_empty_space_half_live_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_BODY_NUM_OBJECTS: i32 = 10;

impl CompactorTestNonEmptySpaceHalfLiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactorTest::construct(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompactorTest::destroy(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestNonEmptySpaceHalfLiveTestVtable {
    pub destroy: unsafe fn(*mut CompactorTestNonEmptySpaceHalfLiveTest),
    pub delete: unsafe fn(*mut CompactorTestNonEmptySpaceHalfLiveTest),
    pub set_up: unsafe fn(*mut CompactorTestNonEmptySpaceHalfLiveTest),
    pub tear_down: unsafe fn(*mut CompactorTestNonEmptySpaceHalfLiveTest),
    pub test_body: unsafe fn(*mut CompactorTestNonEmptySpaceHalfLiveTest),
    pub setup: unsafe fn(*mut CompactorTestNonEmptySpaceHalfLiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<CompactorTestNonEmptySpaceHalfLiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestNonEmptySpaceHalfLiveTestVtable {
        destroy: CompactorTestNonEmptySpaceHalfLiveTest::destroy,
        delete: |p0| unsafe {
            CompactorTestNonEmptySpaceHalfLiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompactorTestNonEmptySpaceHalfLiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestCompactAcrossPagesTest {
    pub base: CompactorTest,
}

impl CompactorTestCompactAcrossPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            holder = BasicPersistent1CompactableHolder::construct_1(
                make_garbage_collected_3::<AllocationHandle, CompactableHolder<1, 1>>(
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest),
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_571_VALUE.p() })
            )
        );
        let reference = BasicMemberCompactableGCed::to_compactable_g_ced_ptr(
            &raw const (*BasicPersistent1CompactableHolder::arrow(holder)).objects[0],
        );
        for _ in 0..OBJECTS_PER_PAGE {
            let a = make_garbage_collected::<
                CompactableGCed,
                MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>,
                { CompactableCustomSpace::SPACE_INDEX },
            >(CompactorTest::get_allocation_handle(this as *mut CompactorTest));
            BasicMemberCompactableGCed::assign_ptr(
                &raw mut (*BasicPersistent1CompactableHolder::arrow(holder)).objects[0],
                a,
            );
        }
        // Last allocated object should be on a new page.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_compactable_g_ced_2(
                &raw mut gtest_ar,
                c"reference".as_ptr(),
                c"holder->objects[0]".as_ptr(),
                &raw const reference,
                &raw const (*BasicPersistent1CompactableHolder::arrow(holder)).objects[0],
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr::<BasePage>(
                &raw mut gtest_ar,
                c"BasePage::FromInnerAddress(heap(), reference)".as_ptr(),
                c"BasePage::FromInnerAddress(heap(), holder->objects[0])".as_ptr(),
                &BasePage::from_inner_address(
                    CompactorTest::heap(this as *mut CompactorTest) as *const HeapBase,
                    reference as *mut rt::c_void,
                ),
                &BasePage::from_inner_address(
                    CompactorTest::heap(this as *mut CompactorTest) as *const HeapBase,
                    BasicMemberCompactableGCed::to_compactable_g_ced_ptr(
                        &raw const (*BasicPersistent1CompactableHolder::arrow(holder)).objects[0],
                    ) as *mut rt::c_void,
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        CompactorTest::start_gc(this as *mut CompactorTest);
        CompactorTest::end_gc(this as *mut CompactorTest);
        // Half of object were destroyed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kObjectsPerPage".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                OBJECTS_PER_PAGE_STATIC.p(),
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut CompactableGCed, BasicMemberCompactableGCed>(
                &raw mut gtest_ar,
                c"reference".as_ptr(),
                c"holder->objects[0]".as_ptr(),
                &raw const reference,
                &raw const (*BasicPersistent1CompactableHolder::arrow(holder)).objects[0],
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPACTOR_TEST_COMPACT_ACROSS_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_compact_across_pages_test_test_info() {
    *COMPACTOR_TEST_COMPACT_ACROSS_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompactorTestCompactAcrossPagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompactAcrossPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    186,
                );
                t_2.live()
            },
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                186,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                186,
            ),
            UniquePtrCompactorTestCompactAcrossPagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompactorTestCompactAcrossPagesTest>>(TestFactoryImplVtable::<CompactorTestCompactAcrossPagesTest>::new_compactor_test_compact_across_pages_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const OBJECTS_PER_PAGE: usize = PAGE_SIZE / (size_of::<CompactableGCed>() + size_of::<HeapObjectHeader>());

pub static OBJECTS_PER_PAGE_STATIC: rt::Const<usize> = rt::Const::new(OBJECTS_PER_PAGE);

impl CompactorTestCompactAcrossPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactorTest::construct(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPACTOR_TEST_COMPACT_ACROSS_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompactorTest::destroy(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestCompactAcrossPagesTestVtable {
    pub destroy: unsafe fn(*mut CompactorTestCompactAcrossPagesTest),
    pub delete: unsafe fn(*mut CompactorTestCompactAcrossPagesTest),
    pub set_up: unsafe fn(*mut CompactorTestCompactAcrossPagesTest),
    pub tear_down: unsafe fn(*mut CompactorTestCompactAcrossPagesTest),
    pub test_body: unsafe fn(*mut CompactorTestCompactAcrossPagesTest),
    pub setup: unsafe fn(*mut CompactorTestCompactAcrossPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_COMPACT_ACROSS_PAGES_TEST_VTABLE: rt::Const<(
    rt::VTable<CompactorTestCompactAcrossPagesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestCompactAcrossPagesTestVtable {
        destroy: CompactorTestCompactAcrossPagesTest::destroy,
        delete: |p0| unsafe {
            CompactorTestCompactAcrossPagesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompactorTestCompactAcrossPagesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestInteriorSlotToPreviousObjectTest {
    pub base: CompactorTest,
}

impl CompactorTestInteriorSlotToPreviousObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            holder = BasicPersistent3::construct_3(
                make_garbage_collected_3::<AllocationHandle, CompactableHolder<3, 3>>(
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest),
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_543_VALUE.p() })
            )
        );
        let mut references: [*mut CompactableGCed; 3] = [
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
        ];
        for i in 0..COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_TEST_BODY_NUM_OBJECTS {
            *(&raw mut references as *mut *mut CompactableGCed).offset(i as isize) =
                BasicMemberCompactableGCed::to_compactable_g_ced_ptr(
                    (&raw mut (*BasicPersistent3::arrow(holder)).objects as *mut BasicMemberCompactableGCed)
                        .offset(i as isize),
                );
        }
        BasicMemberCompactableGCed::assign(
            &raw mut (*BasicMemberCompactableGCed::arrow(&raw const (*BasicPersistent3::arrow(holder)).objects[2]))
                .other,
            &raw const (*BasicPersistent3::arrow(holder)).objects[1],
        );
        BasicMemberCompactableGCed::assign_mutrtcvoid(
            &raw mut (*BasicPersistent3::arrow(holder)).objects[1],
            std::ptr::null_mut::<rt::c_void>(),
        );
        BasicMemberCompactableGCed::assign_mutrtcvoid(
            &raw mut (*BasicPersistent3::arrow(holder)).objects[0],
            std::ptr::null_mut::<rt::c_void>(),
        );
        CompactorTest::start_gc(this as *mut CompactorTest);
        CompactorTest::end_gc(this as *mut CompactorTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &1,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut CompactableGCed, BasicMemberCompactableGCed>(
                &raw mut gtest_ar,
                c"references[1]".as_ptr(),
                c"holder->objects[2]".as_ptr(),
                &raw const references[1],
                &raw const (*BasicPersistent3::arrow(holder)).objects[2],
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut CompactableGCed, BasicMemberCompactableGCed>(
                &raw mut gtest_ar,
                c"references[0]".as_ptr(),
                c"holder->objects[2]->other".as_ptr(),
                &raw const references[0],
                &raw const (*BasicMemberCompactableGCed::arrow(
                    &raw const (*BasicPersistent3::arrow(holder)).objects[2],
                ))
                .other,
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_interior_slot_to_previous_object_test_test_info() {
    *COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompactorTestInteriorSlotToPreviousObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InteriorSlotToPreviousObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrCompactorTestInteriorSlotToPreviousObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompactorTestInteriorSlotToPreviousObjectTest>>(TestFactoryImplVtable::<CompactorTestInteriorSlotToPreviousObjectTest>::new_compactor_test_interior_slot_to_previous_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_TEST_BODY_NUM_OBJECTS: i32 = 3;

impl CompactorTestInteriorSlotToPreviousObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactorTest::construct(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompactorTest::destroy(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestInteriorSlotToPreviousObjectTestVtable {
    pub destroy: unsafe fn(*mut CompactorTestInteriorSlotToPreviousObjectTest),
    pub delete: unsafe fn(*mut CompactorTestInteriorSlotToPreviousObjectTest),
    pub set_up: unsafe fn(*mut CompactorTestInteriorSlotToPreviousObjectTest),
    pub tear_down: unsafe fn(*mut CompactorTestInteriorSlotToPreviousObjectTest),
    pub test_body: unsafe fn(*mut CompactorTestInteriorSlotToPreviousObjectTest),
    pub setup: unsafe fn(*mut CompactorTestInteriorSlotToPreviousObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CompactorTestInteriorSlotToPreviousObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestInteriorSlotToPreviousObjectTestVtable {
        destroy: CompactorTestInteriorSlotToPreviousObjectTest::destroy,
        delete: |p0| unsafe {
            CompactorTestInteriorSlotToPreviousObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompactorTestInteriorSlotToPreviousObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestInteriorSlotToNextObjectTest {
    pub base: CompactorTest,
}

impl CompactorTestInteriorSlotToNextObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            holder = BasicPersistent3::construct_3(
                make_garbage_collected_3::<AllocationHandle, CompactableHolder<3, 3>>(
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest),
                    CompactorTest::get_allocation_handle(this as *mut CompactorTest)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_167_VALUE.p() })
            )
        );
        let mut references: [*mut CompactableGCed; 3] = [
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
        ];
        for i in 0..COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_TEST_BODY_NUM_OBJECTS {
            *(&raw mut references as *mut *mut CompactableGCed).offset(i as isize) =
                BasicMemberCompactableGCed::to_compactable_g_ced_ptr(
                    (&raw mut (*BasicPersistent3::arrow(holder)).objects as *mut BasicMemberCompactableGCed)
                        .offset(i as isize),
                );
        }
        BasicMemberCompactableGCed::assign(
            &raw mut (*BasicMemberCompactableGCed::arrow(&raw const (*BasicPersistent3::arrow(holder)).objects[1]))
                .other,
            &raw const (*BasicPersistent3::arrow(holder)).objects[2],
        );
        BasicMemberCompactableGCed::assign_mutrtcvoid(
            &raw mut (*BasicPersistent3::arrow(holder)).objects[2],
            std::ptr::null_mut::<rt::c_void>(),
        );
        BasicMemberCompactableGCed::assign_mutrtcvoid(
            &raw mut (*BasicPersistent3::arrow(holder)).objects[0],
            std::ptr::null_mut::<rt::c_void>(),
        );
        CompactorTest::start_gc(this as *mut CompactorTest);
        CompactorTest::end_gc(this as *mut CompactorTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &1,
                G_DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut CompactableGCed, BasicMemberCompactableGCed>(
                &raw mut gtest_ar,
                c"references[0]".as_ptr(),
                c"holder->objects[1]".as_ptr(),
                &raw const references[0],
                &raw const (*BasicPersistent3::arrow(holder)).objects[1],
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut CompactableGCed, BasicMemberCompactableGCed>(
                &raw mut gtest_ar,
                c"references[1]".as_ptr(),
                c"holder->objects[1]->other".as_ptr(),
                &raw const references[1],
                &raw const (*BasicMemberCompactableGCed::arrow(
                    &raw const (*BasicPersistent3::arrow(holder)).objects[1],
                ))
                .other,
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_interior_slot_to_next_object_test_test_info() {
    *COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompactorTestInteriorSlotToNextObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InteriorSlotToNextObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrCompactorTestInteriorSlotToNextObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompactorTestInteriorSlotToNextObjectTest>>(TestFactoryImplVtable::<CompactorTestInteriorSlotToNextObjectTest>::new_compactor_test_interior_slot_to_next_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_TEST_BODY_NUM_OBJECTS: i32 = 3;

impl CompactorTestInteriorSlotToNextObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactorTest::construct(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompactorTest::destroy(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestInteriorSlotToNextObjectTestVtable {
    pub destroy: unsafe fn(*mut CompactorTestInteriorSlotToNextObjectTest),
    pub delete: unsafe fn(*mut CompactorTestInteriorSlotToNextObjectTest),
    pub set_up: unsafe fn(*mut CompactorTestInteriorSlotToNextObjectTest),
    pub tear_down: unsafe fn(*mut CompactorTestInteriorSlotToNextObjectTest),
    pub test_body: unsafe fn(*mut CompactorTestInteriorSlotToNextObjectTest),
    pub setup: unsafe fn(*mut CompactorTestInteriorSlotToNextObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CompactorTestInteriorSlotToNextObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestInteriorSlotToNextObjectTestVtable {
        destroy: CompactorTestInteriorSlotToNextObjectTest::destroy,
        delete: |p0| unsafe {
            CompactorTestInteriorSlotToNextObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompactorTestInteriorSlotToNextObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestOnStackSlotShouldBeFilteredTest {
    pub base: CompactorTest,
}

impl CompactorTestOnStackSlotShouldBeFilteredTest {
    pub unsafe fn test_body(this: *mut Self) {
        CompactorTest::start_gc(this as *mut CompactorTest);
        let mut compactable_object = make_garbage_collected::<
            CompactableGCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher_2<CompactableGCed, CompactableCustomSpace>,
            { CompactableCustomSpace::SPACE_INDEX },
        >(CompactorTest::get_allocation_handle(this as *mut CompactorTest))
            as *const CompactableGCed;
        Visitor::register_movable_reference::<CompactableGCed>(
            MarkerBase::visitor(HeapBase::marker(CompactorTest::heap(this as *mut CompactorTest) as *const HeapBase)),
            &raw mut compactable_object,
        );
        CompactorTest::end_gc(this as *mut CompactorTest);
    }
}

pub static COMPACTOR_TEST_ON_STACK_SLOT_SHOULD_BE_FILTERED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_on_stack_slot_should_be_filtered_test_test_info() {
    *COMPACTOR_TEST_ON_STACK_SLOT_SHOULD_BE_FILTERED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompactorTestOnStackSlotShouldBeFilteredTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OnStackSlotShouldBeFiltered".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                246,
            ),
            UniquePtrCompactorTestOnStackSlotShouldBeFilteredTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompactorTestOnStackSlotShouldBeFilteredTest>>(TestFactoryImplVtable::<CompactorTestOnStackSlotShouldBeFilteredTest>::new_compactor_test_on_stack_slot_should_be_filtered_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompactorTestOnStackSlotShouldBeFilteredTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactorTest::construct(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPACTOR_TEST_ON_STACK_SLOT_SHOULD_BE_FILTERED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompactorTest::destroy(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTestOnStackSlotShouldBeFilteredTestVtable {
    pub destroy: unsafe fn(*mut CompactorTestOnStackSlotShouldBeFilteredTest),
    pub delete: unsafe fn(*mut CompactorTestOnStackSlotShouldBeFilteredTest),
    pub set_up: unsafe fn(*mut CompactorTestOnStackSlotShouldBeFilteredTest),
    pub tear_down: unsafe fn(*mut CompactorTestOnStackSlotShouldBeFilteredTest),
    pub test_body: unsafe fn(*mut CompactorTestOnStackSlotShouldBeFilteredTest),
    pub setup: unsafe fn(*mut CompactorTestOnStackSlotShouldBeFilteredTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPACTOR_TEST_ON_STACK_SLOT_SHOULD_BE_FILTERED_TEST_VTABLE: rt::Const<(
    rt::VTable<CompactorTestOnStackSlotShouldBeFilteredTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTestOnStackSlotShouldBeFilteredTestVtable {
        destroy: CompactorTestOnStackSlotShouldBeFilteredTest::destroy,
        delete: |p0| unsafe {
            CompactorTestOnStackSlotShouldBeFilteredTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompactorTestOnStackSlotShouldBeFilteredTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
