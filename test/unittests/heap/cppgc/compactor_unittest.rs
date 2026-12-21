// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/compactor-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    ConstructWithAllocationHandle, New, make_garbage_collected, make_garbage_collected_4,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::{Heap, HeapMarkingType, HeapOptions, HeapSweepingType};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMemberCompactableGCed;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrCompactorTestCompactAcrossPagesTest, UniquePtrCompactorTestInteriorSlotToNextObjectTest,
    UniquePtrCompactorTestInteriorSlotToPreviousObjectTest, UniquePtrCompactorTestNonEmptySpaceAllDeadTest,
    UniquePtrCompactorTestNonEmptySpaceAllLiveTest, UniquePtrCompactorTestNonEmptySpaceHalfLiveTest,
    UniquePtrCompactorTestNothingToCompactTest, UniquePtrCompactorTestOnStackSlotShouldBeFilteredTest, allocator,
    default_delete, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::PAGE_SIZE;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, CompactableSpaceHandling, FreeMemoryHandling, GCConfig, IsForcedGC, SweepingConfig,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_260_VALUE, SOURCE_LOCATION_IMPL_403_VALUE, SOURCE_LOCATION_IMPL_467_VALUE,
    SOURCE_LOCATION_IMPL_468_VALUE, SOURCE_LOCATION_IMPL_513_VALUE, SOURCE_LOCATION_IMPL_69_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_compactable_g_ced_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_compactor_test;
use crate::test_::unittests::heap::cppgc::tests::{TEST_WITH_PLATFORM_PLATFORM, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr, expect_eq, expect_eq_2,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

rt::derives!(CompactableCustomSpace, base: CustomSpace<CompactableCustomSpace>);

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::new() };
        this.vptr = Ptr::new(rt::table!(COMPACTABLE_CUSTOM_SPACE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CompactableCustomSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CustomSpace::<Self>::destroy(self); }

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
        type_info: ptr::null(),
        slots: CompactableCustomSpaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_custom_space_index: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<CompactableCustomSpace>)
                    .get_custom_space_index::<{ CompactableCustomSpace::SPACE_INDEX }>()
            },
            is_compactable: |p0| unsafe {
                Ptr::new(p0 as *mut CustomSpace<CompactableCustomSpace>)
                    .is_compactable::<{ CompactableCustomSpace::SUPPORTS_COMPACTION }>()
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
    pub unsafe fn new() -> Self { Self { other: BasicMemberCompactableGCed::from_ptrrtcvoid(Ptr::null()), id: 0 } }
}

rt::forward!(CompactableGCed as New: new() -> Self = Self::new);

impl CompactableGCed {
    #[inline]
    pub unsafe fn destroy(&self) { *G_DESTRUCTOR_CALLCOUNT.p().m() = (*G_DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_3(self.other.p());
        visitor.register_movable_reference(self.other.get_slot_for_testing());
    }
}

pub static G_DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableHolder<const NUM_OBJECTS: i32, const N: usize> {
    pub objects: [BasicMemberCompactableGCed; N],
}

impl CompactableHolder<10, 10> {
    #[inline]
    pub unsafe fn construct(&self, allocation_handle: Ptr<AllocationHandle>) {
        self.m().objects = [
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
            self.objects
                .p()
                .cast::<BasicMemberCompactableGCed>()
                .offset(i as isize)
                .assign_ptr(make_garbage_collected::<CompactableGCed>(allocation_handle));
        }
    }
}

impl CompactableHolder<1, 1> {
    #[inline]
    pub unsafe fn construct(&self, allocation_handle: Ptr<AllocationHandle>) {
        self.m().objects = [BasicMemberCompactableGCed::new()];
        for i in 0..1i32 {
            self.objects
                .p()
                .cast::<BasicMemberCompactableGCed>()
                .offset(i as isize)
                .assign_ptr(make_garbage_collected::<CompactableGCed>(allocation_handle));
        }
    }
}

impl CompactableHolder<3, 3> {
    #[inline]
    pub unsafe fn construct(&self, allocation_handle: Ptr<AllocationHandle>) {
        self.m().objects =
            [BasicMemberCompactableGCed::new(), BasicMemberCompactableGCed::new(), BasicMemberCompactableGCed::new()];
        for i in 0..3i32 {
            self.objects
                .p()
                .cast::<BasicMemberCompactableGCed>()
                .offset(i as isize)
                .assign_ptr(make_garbage_collected::<CompactableGCed>(allocation_handle));
        }
    }
}

impl<const NUM_OBJECTS: i32, const N: usize> CompactableHolder<NUM_OBJECTS, N> {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        for i in 0..NUM_OBJECTS {
            visitor.trace_3(self.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize));
            visitor.register_movable_reference(
                self.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize).get_slot_for_testing(),
            );
        }
    }
}

rt::forward!(CompactableHolder<10, 10> as ConstructWithAllocationHandle: construct(&self, allocation_handle: Ptr<AllocationHandle>) = Self::construct);
rt::forward!(CompactableHolder<1, 1> as ConstructWithAllocationHandle: construct(&self, allocation_handle: Ptr<AllocationHandle>) = Self::construct);
rt::forward!(CompactableHolder<3, 3> as ConstructWithAllocationHandle: construct(&self, allocation_handle: Ptr<AllocationHandle>) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest {
    pub base: TestWithPlatform,
    pub heap: unique_ptr<Heap, default_delete<Heap>>,
}

rt::derives!(CompactorTest, base: TestWithPlatform);

impl CompactorTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(COMPACTOR_TEST_VTABLE));
        self.heap.destroy::<(), (), (), ()>();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(COMPACTOR_TEST_VTABLE));
        self.m().heap = unique_ptr::<Heap, default_delete<Heap>>::new();
        rt::scoped!(HeapOptions, options = HeapOptions::new());
        options.custom_spaces.emplace_back_with_arg::<unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>, Ptr<unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>>>(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>>(CompactableCustomSpace::new())).0));
        self.heap.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(Heap::create(
                shared_ptr::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p()),
                Ptr::to(&mut rt::scoped(HeapOptions::new_move(options.p())).0),
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn start_compaction(&self) {
        self.compactor().enable_for_next_gc_for_testing();
        self.compactor().initialize_if_should_compact(HeapMarkingType::Incremental, EmbedderStackState::NoHeapPointers);
        expect_true_2!(
            self.compactor().is_enabled_for_testing(),
            c"../../test/unittests/heap/cppgc/compactor-unittest.cc",
            c"compactor().IsEnabledForTesting()",
            77
        );
    }

    #[inline]
    pub unsafe fn finish_compaction(&self) { self.compactor().compact_spaces_if_enabled(); }

    #[inline]
    pub unsafe fn start_gc(&self) {
        *G_DESTRUCTOR_CALLCOUNT.p().m() = 0;
        self.start_compaction();
        self.heap().start_incremental_garbage_collection(GCConfig::precise_incremental_config());
    }

    #[inline]
    pub unsafe fn end_gc(&self) {
        self.heap().marker().finish_marking(EmbedderStackState::NoHeapPointers);
        self.heap().get_marker_ref_for_testing().reset::<(), (), (), ()>(Ptr::null());
        self.finish_compaction();
        // Sweeping also verifies the object start bitmap.
        let sweeping_config = SweepingConfig {
            sweeping_type: HeapSweepingType::Atomic,
            compactable_space_handling: CompactableSpaceHandling::Ignore,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
        };
        self.heap().sweeper_mut().start(sweeping_config);
        self.heap().sweeper_mut().finish_if_running();
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<heap::Heap> { heap::Heap::from_mut(self.heap.get()) }

    #[inline]
    pub unsafe fn get_allocation_handle(&self) -> Ptr<AllocationHandle> { self.heap.get_allocation_handle() }

    #[inline]
    pub unsafe fn compactor(&self) -> Ptr<Compactor> { self.heap().compactor() }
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
    type_info: ptr::null(),
    slots: CompactorTestVtable {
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
pub struct CompactorTestNothingToCompactTest {
    pub base: CompactorTest,
}

rt::derives!(CompactorTestNothingToCompactTest, base: CompactorTest);

impl CompactorTestNothingToCompactTest {
    pub unsafe fn test_body(&self) {
        self.start_compaction();
        self.heap().stats_collector().notify_marking_started(
            CollectionType::Major,
            HeapMarkingType::Atomic,
            IsForcedGC::NotForced,
        );
        self.heap().stats_collector().notify_marking_completed(0);
        self.finish_compaction();
        self.heap().stats_collector().notify_sweeping_completed(HeapSweepingType::Atomic);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompactorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NothingToCompact".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    122,
                ))
                .0,
            ),
            get_type_id_compactor_test(),
            SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                122,
            ),
            SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                122,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompactorTestNothingToCompactTest>(
                    TestFactoryImpl::<CompactorTestNothingToCompactTest>::new_compactor_test_nothing_to_compact_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompactorTestNothingToCompactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPACTOR_TEST_NOTHING_TO_COMPACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CompactorTestNothingToCompactTestVtable {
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
pub struct CompactorTestNonEmptySpaceAllLiveTest {
    pub base: CompactorTest,
}

rt::derives!(CompactorTestNonEmptySpaceAllLiveTest, base: CompactorTest);

impl CompactorTestNonEmptySpaceAllLiveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicPersistent::<CompactableHolder<10, 10>, StrongPersistentPolicy>::construct_10(
                make_garbage_collected_4::<CompactableHolder<10, 10>, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_69_VALUE.p() })
            )
        );
        let mut references: [Ptr<CompactableGCed>; 10] = [
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
        ];
        for i in 0..NUM_OBJECTS {
            *references.p().cast::<Ptr<CompactableGCed>>().offset(i as isize).m() =
                holder.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize).to_ptr();
        }
        self.start_gc();
        self.end_gc();
        expect_eq!(
            Ptr::to(&mut 0),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"CompactableGCed::g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/compactor-unittest.cc",
            144
        );
        for i in 0..NUM_OBJECTS {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<BasicMemberCompactableGCed, Ptr<CompactableGCed>, ()>(c"holder->objects[i]".p(), c"references[i]".p(), holder.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize), references.p().cast::<Ptr<CompactableGCed>>().offset(i as isize)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                        146,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_LIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_non_empty_space_all_live_test_test_info() {
    *COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_LIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompactorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonEmptySpaceAllLive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 133)).0), get_type_id_compactor_test(), SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 133), SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompactorTestNonEmptySpaceAllLiveTest>(TestFactoryImpl::<CompactorTestNonEmptySpaceAllLiveTest>::new_compactor_test_non_empty_space_all_live_test())).0).release().cast())
    };
}

pub const NUM_OBJECTS: i32 = 10;

impl CompactorTestNonEmptySpaceAllLiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_LIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CompactorTestNonEmptySpaceAllLiveTestVtable {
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
pub struct CompactorTestNonEmptySpaceAllDeadTest {
    pub base: CompactorTest,
}

rt::derives!(CompactorTestNonEmptySpaceAllDeadTest, base: CompactorTest);

impl CompactorTestNonEmptySpaceAllDeadTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicPersistent::<CompactableHolder<10, 10>, StrongPersistentPolicy>::construct_10(
                make_garbage_collected_4::<CompactableHolder<10, 10>, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_467_VALUE.p() })
            )
        );
        *G_DESTRUCTOR_CALLCOUNT.p().m() = 0;
        self.start_gc();
        for i in 0..TEST_BODY_NUM_OBJECTS {
            holder.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize).assign_ptrrtcvoid(Ptr::null());
        }
        self.end_gc();
        expect_eq_2!(
            Ptr::to(&mut 10),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"10u",
            c"CompactableGCed::g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/compactor-unittest.cc",
            161
        );
    }
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_DEAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_non_empty_space_all_dead_test_test_info() {
    *COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_DEAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompactorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonEmptySpaceAllDead".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 150)).0), get_type_id_compactor_test(), SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 150), SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 150), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompactorTestNonEmptySpaceAllDeadTest>(TestFactoryImpl::<CompactorTestNonEmptySpaceAllDeadTest>::new_compactor_test_non_empty_space_all_dead_test())).0).release().cast())
    };
}

pub const TEST_BODY_NUM_OBJECTS: i32 = 10;

impl CompactorTestNonEmptySpaceAllDeadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPACTOR_TEST_NON_EMPTY_SPACE_ALL_DEAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CompactorTestNonEmptySpaceAllDeadTestVtable {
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
pub struct CompactorTestNonEmptySpaceHalfLiveTest {
    pub base: CompactorTest,
}

rt::derives!(CompactorTestNonEmptySpaceHalfLiveTest, base: CompactorTest);

impl CompactorTestNonEmptySpaceHalfLiveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicPersistent::<CompactableHolder<10, 10>, StrongPersistentPolicy>::construct_10(
                make_garbage_collected_4::<CompactableHolder<10, 10>, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_403_VALUE.p() })
            )
        );
        let mut references: [Ptr<CompactableGCed>; 10] = [
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
        ];
        for i in 0..COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_BODY_NUM_OBJECTS {
            *references.p().cast::<Ptr<CompactableGCed>>().offset(i as isize).m() =
                holder.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize).to_ptr();
        }
        self.start_gc();
        let mut i: i32 = 0;
        while i < COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_BODY_NUM_OBJECTS {
            holder.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize).assign_ptrrtcvoid(Ptr::null());
            i += 2;
        }
        self.end_gc();
        // Half of object were destroyed.
        expect_eq!(
            Ptr::to(&mut 5),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"5u",
            c"CompactableGCed::g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/compactor-unittest.cc",
            179
        );
        // Remaining objects are compacted.
        let mut i: i32 = 1;
        while i < COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_BODY_NUM_OBJECTS {
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<BasicMemberCompactableGCed, Ptr<CompactableGCed>, ()>(c"holder->objects[i]".p(), c"references[i / 2]".p(), holder.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize), references.p().cast::<Ptr<CompactableGCed>>().offset((i / 2) as isize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                            182,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i += 2;
        }
    }
}

pub static COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_non_empty_space_half_live_test_test_info() {
    *COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompactorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonEmptySpaceHalfLive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_type_id_compactor_test(), SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 164), SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompactorTestNonEmptySpaceHalfLiveTest>(TestFactoryImpl::<CompactorTestNonEmptySpaceHalfLiveTest>::new_compactor_test_non_empty_space_half_live_test())).0).release().cast())
    };
}

pub const COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_TEST_BODY_NUM_OBJECTS: i32 = 10;

impl CompactorTestNonEmptySpaceHalfLiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPACTOR_TEST_NON_EMPTY_SPACE_HALF_LIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CompactorTestNonEmptySpaceHalfLiveTestVtable {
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
pub struct CompactorTestCompactAcrossPagesTest {
    pub base: CompactorTest,
}

rt::derives!(CompactorTestCompactAcrossPagesTest, base: CompactorTest);

impl CompactorTestCompactAcrossPagesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicPersistent::<CompactableHolder<1, 1>, StrongPersistentPolicy>::construct_1(
                make_garbage_collected_4::<CompactableHolder<1, 1>, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_468_VALUE.p() })
            )
        );
        let reference = holder.objects[0].to_ptr();
        for _ in 0..OBJECTS_PER_PAGE {
            let a = make_garbage_collected::<CompactableGCed>(self.get_allocation_handle());
            holder.objects[0].assign_ptr(a);
        }
        // Last allocated object should be on a new page.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_compactable_g_ced_2(c"reference".p(), c"holder->objects[0]".p(), reference.p(), holder.objects[0].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                        198,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptr::<BasePage>(c"BasePage::FromInnerAddress(heap(), reference)".p(), c"BasePage::FromInnerAddress(heap(), holder->objects[0])".p(), Ptr::to(&mut BasePage::from_inner_address_mut(self.heap().cast(), reference.cast())), Ptr::to(&mut BasePage::from_inner_address_mut(self.heap().cast(), holder.objects[0].to_ptr().cast()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                        200,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.start_gc();
        self.end_gc();
        // Half of object were destroyed.
        expect_eq!(
            OBJECTS_PER_PAGE_STATIC.p(),
            G_DESTRUCTOR_CALLCOUNT.p(),
            usize,
            usize,
            c"kObjectsPerPage",
            c"CompactableGCed::g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/compactor-unittest.cc",
            204
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<CompactableGCed>, BasicMemberCompactableGCed, ()>(c"reference".p(), c"holder->objects[0]".p(), reference.p(), holder.objects[0].p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                    205,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COMPACTOR_TEST_COMPACT_ACROSS_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_compact_across_pages_test_test_info() {
    *COMPACTOR_TEST_COMPACT_ACROSS_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompactorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompactAcrossPages".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 186)).0), get_type_id_compactor_test(), SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 186), SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 186), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompactorTestCompactAcrossPagesTest>(TestFactoryImpl::<CompactorTestCompactAcrossPagesTest>::new_compactor_test_compact_across_pages_test())).0).release().cast())
    };
}

pub const OBJECTS_PER_PAGE: usize = PAGE_SIZE / (size_of::<CompactableGCed>() + size_of::<HeapObjectHeader>());

pub static OBJECTS_PER_PAGE_STATIC: rt::Const<usize> = rt::Const::new(OBJECTS_PER_PAGE);

impl CompactorTestCompactAcrossPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPACTOR_TEST_COMPACT_ACROSS_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CompactorTestCompactAcrossPagesTestVtable {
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
pub struct CompactorTestInteriorSlotToPreviousObjectTest {
    pub base: CompactorTest,
}

rt::derives!(CompactorTestInteriorSlotToPreviousObjectTest, base: CompactorTest);

impl CompactorTestInteriorSlotToPreviousObjectTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicPersistent::<CompactableHolder<3, 3>, StrongPersistentPolicy>::construct_3(
                make_garbage_collected_4::<CompactableHolder<3, 3>, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_513_VALUE.p() })
            )
        );
        let mut references: [Ptr<CompactableGCed>; 3] = [Ptr::null(), Ptr::null(), Ptr::null()];
        for i in 0..COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_TEST_BODY_NUM_OBJECTS {
            *references.p().cast::<Ptr<CompactableGCed>>().offset(i as isize).m() =
                holder.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize).to_ptr();
        }
        holder.objects[2].arrow().other.assign(holder.objects[1].p());
        holder.objects[1].assign_ptrrtcvoid(Ptr::null());
        holder.objects[0].assign_ptrrtcvoid(Ptr::null());
        self.start_gc();
        self.end_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"CompactableGCed::g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/compactor-unittest.cc",
            222
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<CompactableGCed>, BasicMemberCompactableGCed, ()>(c"references[1]".p(), c"holder->objects[2]".p(), references[1].p(), holder.objects[2].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                        223,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<CompactableGCed>, BasicMemberCompactableGCed, ()>(c"references[0]".p(), c"holder->objects[2]->other".p(), references[0].p(), holder.objects[2].arrow().other.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                    224,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_interior_slot_to_previous_object_test_test_info() {
    *COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompactorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InteriorSlotToPreviousObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 208)).0), get_type_id_compactor_test(), SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 208), SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 208), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompactorTestInteriorSlotToPreviousObjectTest>(TestFactoryImpl::<CompactorTestInteriorSlotToPreviousObjectTest>::new_compactor_test_interior_slot_to_previous_object_test())).0).release().cast())
    };
}

pub const COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_TEST_BODY_NUM_OBJECTS: i32 = 3;

impl CompactorTestInteriorSlotToPreviousObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPACTOR_TEST_INTERIOR_SLOT_TO_PREVIOUS_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CompactorTestInteriorSlotToPreviousObjectTestVtable {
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
pub struct CompactorTestInteriorSlotToNextObjectTest {
    pub base: CompactorTest,
}

rt::derives!(CompactorTestInteriorSlotToNextObjectTest, base: CompactorTest);

impl CompactorTestInteriorSlotToNextObjectTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            holder = BasicPersistent::<CompactableHolder<3, 3>, StrongPersistentPolicy>::construct_3(
                make_garbage_collected_4::<CompactableHolder<3, 3>, _, _>(
                    self.get_allocation_handle(),
                    self.get_allocation_handle()
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_260_VALUE.p() })
            )
        );
        let mut references: [Ptr<CompactableGCed>; 3] = [Ptr::null(), Ptr::null(), Ptr::null()];
        for i in 0..COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_TEST_BODY_NUM_OBJECTS {
            *references.p().cast::<Ptr<CompactableGCed>>().offset(i as isize).m() =
                holder.objects.p().cast::<BasicMemberCompactableGCed>().offset(i as isize).to_ptr();
        }
        holder.objects[1].arrow().other.assign(holder.objects[2].p());
        holder.objects[2].assign_ptrrtcvoid(Ptr::null());
        holder.objects[0].assign_ptrrtcvoid(Ptr::null());
        self.start_gc();
        self.end_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            G_DESTRUCTOR_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"CompactableGCed::g_destructor_callcount",
            c"../../test/unittests/heap/cppgc/compactor-unittest.cc",
            241
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<CompactableGCed>, BasicMemberCompactableGCed, ()>(c"references[0]".p(), c"holder->objects[1]".p(), references[0].p(), holder.objects[1].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                        242,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<CompactableGCed>, BasicMemberCompactableGCed, ()>(c"references[1]".p(), c"holder->objects[1]->other".p(), references[1].p(), holder.objects[1].arrow().other.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(),
                    243,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_interior_slot_to_next_object_test_test_info() {
    *COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompactorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InteriorSlotToNextObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 227)).0), get_type_id_compactor_test(), SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 227), SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 227), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompactorTestInteriorSlotToNextObjectTest>(TestFactoryImpl::<CompactorTestInteriorSlotToNextObjectTest>::new_compactor_test_interior_slot_to_next_object_test())).0).release().cast())
    };
}

pub const COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_TEST_BODY_NUM_OBJECTS: i32 = 3;

impl CompactorTestInteriorSlotToNextObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPACTOR_TEST_INTERIOR_SLOT_TO_NEXT_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CompactorTestInteriorSlotToNextObjectTestVtable {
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
pub struct CompactorTestOnStackSlotShouldBeFilteredTest {
    pub base: CompactorTest,
}

rt::derives!(CompactorTestOnStackSlotShouldBeFilteredTest, base: CompactorTest);

impl CompactorTestOnStackSlotShouldBeFilteredTest {
    pub unsafe fn test_body(&self) {
        self.start_gc();
        let mut compactable_object = make_garbage_collected::<CompactableGCed>(self.get_allocation_handle());
        self.heap().marker().visitor().register_movable_reference(compactable_object.p());
        self.end_gc();
    }
}

pub static COMPACTOR_TEST_ON_STACK_SLOT_SHOULD_BE_FILTERED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compactor_test_on_stack_slot_should_be_filtered_test_test_info() {
    *COMPACTOR_TEST_ON_STACK_SLOT_SHOULD_BE_FILTERED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompactorTest".p(), rt::zeroed!(allocator<i8>))).0), c"OnStackSlotShouldBeFiltered".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 246)).0), get_type_id_compactor_test(), SuiteApiResolver::<CompactorTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 246), SuiteApiResolver::<CompactorTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/compactor-unittest.cc".p(), 246), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompactorTestOnStackSlotShouldBeFilteredTest>(TestFactoryImpl::<CompactorTestOnStackSlotShouldBeFilteredTest>::new_compactor_test_on_stack_slot_should_be_filtered_test())).0).release().cast())
    };
}

impl CompactorTestOnStackSlotShouldBeFilteredTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPACTOR_TEST_ON_STACK_SLOT_SHOULD_BE_FILTERED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CompactorTestOnStackSlotShouldBeFilteredTestVtable {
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
