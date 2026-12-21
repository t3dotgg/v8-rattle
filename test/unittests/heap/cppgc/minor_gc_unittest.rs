// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/minor-gc-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::allocation;
use crate::include::cppgc::allocation::{
    AdditionalBytes, Call, MakeGarbageCollectedTrait, make_garbage_collected, make_garbage_collected_3,
    make_garbage_collected_4, make_garbage_collected_allocation_handle, make_garbage_collected_with_additional_bytes_2,
};
use crate::include::cppgc::explicit_management::{free_unreferenced_object, resize};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::heap_consistency::{HeapConsistency, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::internal::gc_info::{GCInfoTrait, GcInfo};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::internal::write_barrier::{WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, Trace, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::includes;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMinorGCTestAgeTableIsResetTest,
    UniquePtrMinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest,
    UniquePtrMinorGCTestReexecuteCustomCallbackTest, UniquePtrMinorGCTestRememberedSetInvalidationOnShrinkTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest,
    UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest,
    UniquePtrMinorGCTestRevisitNestedInConstructionObjectsTest, allocator, make_unique,
};
use crate::lib::set::{SetHeapObjectHeader, SetVoid};
use crate::lib::source_location::{source_location, source_location_impl};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::__tree_node;
use crate::lib::vector::vector;
use crate::opaque::StrongMemberTag;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode, EmptyBucketMode, SlotCallbackResult};
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_106_VALUE, SOURCE_LOCATION_IMPL_209_VALUE, SOURCE_LOCATION_IMPL_401_VALUE,
    SOURCE_LOCATION_IMPL_402_VALUE, SOURCE_LOCATION_IMPL_584_VALUE, SOURCE_LOCATION_IMPL_591_VALUE,
    SOURCE_LOCATION_IMPL_85_VALUE, SOURCE_LOCATION_IMPL_91_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_age_table_age;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_minor_gc_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_ne_5, assert_true,
    expect_eq, expect_eq_2, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Construct_14, Construct_15, Construct_16, Construct_17, Construct_18, Construct_19, Construct_20,
    Construct_21, Construct_22, SuiteApiResolver, TestFactoryImpl, TypeParameterizedTest, generate_names,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::GtestTypeParamsMinorGCTestForType;
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn is_heap_object_young(obj: Ptr<rt::c_void>) -> bool { HeapObjectHeader::from_object_mut(obj).is_young() }

pub unsafe fn is_heap_object_old(obj: Ptr<rt::c_void>) -> bool { !is_heap_object_young(obj) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedBase {
    pub vptr: Ptr<rt::Table>,
    pub next: BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl SimpleGCedBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(SIMPLE_G_CED_BASE_VTABLE)), next: BasicMember::new() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SIMPLE_G_CED_BASE_VTABLE));
        *DESTRUCTED_OBJECTS.p().m() = (*DESTRUCTED_OBJECTS.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) { v.trace(self.next.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedBaseVtable {
    pub destroy: unsafe fn(*mut SimpleGCedBase),
    pub delete: unsafe fn(*mut SimpleGCedBase),
    pub trace: unsafe fn(*const SimpleGCedBase, *mut Visitor),
}

pub static SIMPLE_G_CED_BASE_VTABLE: rt::Const<(rt::VTable<SimpleGCedBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimpleGCedBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<SimpleGCedBase>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

rt::derives!(SimpleGCedBase as GarbageCollected<SimpleGCedBase>);

rt::forward!(SimpleGCedBase as Trace: trace(&self, v: Ptr<Visitor>) = Self::trace);

pub static DESTRUCTED_OBJECTS: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCed<const SIZE: usize> {
    pub vptr: Ptr<rt::Table>,
    pub next: BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub array: [i8; SIZE],
}

pub type Large = SimpleGCed<131072>;

impl Large {
    #[inline]
    pub unsafe fn construct(&self) {
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(SimpleGCedBase, next)
                + size_of::<BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>(),
        );
        self.m().vptr = Ptr::new(rt::table!(SIMPLE_G_CED_131072_VTABLE));
    }
}

impl<const SIZE: usize> SimpleGCed<SIZE> {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<SimpleGCedVtable<SIZE>>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { SimpleGCedBase::destroy(self); }
}

impl SimpleGCed<16> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            next: rt::zeroed!(BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>),
            array: [0; 16],
        };
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            this.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(SimpleGCedBase, next)
                + size_of::<BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>(),
        );
        this.vptr = Ptr::new(rt::table!(SIMPLE_G_CED_16_VTABLE));
        this
    }
}

pub type Small = SimpleGCed<64>;

impl Small {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: Ptr::null(),
            next: rt::zeroed!(BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>),
            array: [0; 64],
        };
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            this.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(SimpleGCedBase, next)
                + size_of::<BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>(),
        );
        this.vptr = Ptr::new(rt::table!(SIMPLE_G_CED_64_VTABLE));
        this
    }
}

rt::forward!(SimpleGCed<16> as allocation::New: new() -> Self = Self::new);
rt::forward!(Small as allocation::New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleGCedVtable<const SIZE: usize> {
    pub destroy: unsafe fn(*mut SimpleGCed<SIZE>),
    pub delete: unsafe fn(*mut SimpleGCed<SIZE>),
    pub trace: unsafe fn(*const SimpleGCed<SIZE>, *mut Visitor),
}

pub type LargeVtable = SimpleGCedVtable<131072>;

pub static SIMPLE_G_CED_131072_VTABLE: rt::Const<(rt::VTable<LargeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LargeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<SimpleGCedBase>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut SimpleGCedBase).trace(Ptr::new(p1)) },
    },
},));

rt::derives!([const SIZE: usize] SimpleGCed<SIZE> as SimpleGCedBase);

pub static SIMPLE_G_CED_16_VTABLE: rt::Const<(rt::VTable<SimpleGCedVtable<16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SimpleGCedVtable::<16> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<SimpleGCedBase>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut SimpleGCedBase).trace(Ptr::new(p1)) },
    },
},));

pub type SmallVtable = SimpleGCedVtable<64>;

pub static SIMPLE_G_CED_64_VTABLE: rt::Const<(rt::VTable<SmallVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<SimpleGCedBase>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut SimpleGCedBase).trace(Ptr::new(p1)) },
    },
},));

pub unsafe fn expect_page_young(page: Ptr<BasePage>) {
    expect_true!(
        page.contains_young_objects(),
        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
        c"page.contains_young_objects()",
        65
    );
    let age_table = CagedHeapLocalData::get().age_table.p();
    expect_eq_2!(Ptr::to(&mut AgeTableAge::Young), Ptr::to(&mut age_table.get_age_for_range(CagedHeap::offset_from_address(page.payload_start_mut().cast()), CagedHeap::offset_from_address(page.payload_end_mut().cast()))), AgeTableAge, AgeTableAge, c"AgeTable::Age::kYoung", c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))", c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc", 70);
}

pub unsafe fn expect_page_mixed(page: Ptr<BasePage>) {
    expect_true!(
        page.contains_young_objects(),
        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
        c"page.contains_young_objects()",
        74
    );
    let age_table = CagedHeapLocalData::get().age_table.p();
    expect_eq_2!(Ptr::to(&mut AgeTableAge::Mixed), Ptr::to(&mut age_table.get_age_for_range(CagedHeap::offset_from_address(page.payload_start_mut().cast()), CagedHeap::offset_from_address(page.payload_end_mut().cast()))), AgeTableAge, AgeTableAge, c"AgeTable::Age::kMixed", c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))", c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc", 79);
}

pub unsafe fn expect_page_old(page: Ptr<BasePage>) {
    expect_false!(
        page.contains_young_objects(),
        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
        c"page.contains_young_objects()",
        83
    );
    let age_table = CagedHeapLocalData::get().age_table.p();
    expect_eq_2!(Ptr::to(&mut AgeTableAge::Old), Ptr::to(&mut age_table.get_age_for_range(CagedHeap::offset_from_address(page.payload_start_mut().cast()), CagedHeap::offset_from_address(page.payload_end_mut().cast()))), AgeTableAge, AgeTableAge, c"AgeTable::Age::kOld", c"age_table.GetAgeForRange( CagedHeap::OffsetFromAddress(page.PayloadStart()), CagedHeap::OffsetFromAddress(page.PayloadEnd()))", c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc", 88);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RememberedSetExtractor {
    pub slots: SetVoid,
}

impl RememberedSetExtractor {
    #[inline]
    pub unsafe fn construct(&self) { self.slots.construct(); }

    #[inline]
    pub unsafe fn destroy(&self) { self.slots.destroy(); }

    #[inline]
    pub unsafe fn extract(ret: Ptr<SetVoid>, heap: Ptr<Heap>) {
        rt::object!(extractor = Self::construct());
        extractor.traverse(heap::Heap::from_mut(heap).raw_heap_mut());
        ret.construct_move(extractor.slots.p());
    }

    #[inline]
    pub unsafe fn visit_page(&self, page: Ptr<BasePage>) {
        let slot_set = page.slot_set();
        if slot_set.is_null() {
            return;
        }
        let page_start = page.raw() as usize;
        let buckets_size = BasicSlotSet::<4>::buckets_for_size(page.allocated_size());
        slot_set.iterate::<{ BasicSlotSetAccessMode::ATOMIC as u8 }, { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 }>(
            page_start,
            0,
            buckets_size,
            move |slot: usize| -> SlotCallbackResult {
                self.slots.insert_move(Ptr::to(&mut Ptr::new(slot as *mut rt::c_void)));
                SlotCallbackResult::KEEP_SLOT
            },
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
    }

    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        self.visit_page(page.cast());
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        self.visit_page(page.cast());
        true
    }
}

impl rt::Destroy for RememberedSetExtractor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RememberedSetExtractor) { RememberedSetExtractor::destroy(&*this) }
}

rt::derives!(RememberedSetExtractor as HeapVisitor<RememberedSetExtractor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTest {
    pub base: TestWithHeap,
}

rt::derives!(MinorGCTest, base: TestWithHeap);

impl MinorGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MINOR_GC_TEST_VTABLE));
        // Enable young generation flag and run GC. After the first run the heap
        // will enable minor GC.
        heap::Heap::from_mut(self.get_heap()).enable_generational_gc();
        self.collect_major();
        *DESTRUCTED_OBJECTS.p().m() = 0;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MINOR_GC_TEST_VTABLE));
        heap::Heap::from_mut(self.get_heap()).terminate();
        TestWithHeap::destroy(self);
    }

    #[inline]
    pub unsafe fn destructed_objects() -> usize { *DESTRUCTED_OBJECTS.p() }

    #[inline]
    pub unsafe fn collect_minor(&self) {
        heap::Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::minor_precise_atomic_config());
    }

    #[inline]
    pub unsafe fn collect_minor_with_stack(&self) {
        heap::Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::minor_conservative_atomic_config());
    }

    #[inline]
    pub unsafe fn collect_major(&self) {
        heap::Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::precise_atomic_config());
    }

    #[inline]
    pub unsafe fn collect_major_with_stack(&self) {
        heap::Heap::from_mut(self.get_heap()).collect_garbage(GCConfig::conservative_atomic_config());
    }

    #[inline]
    pub unsafe fn remembered_source_objects(&self) -> Ptr<SetHeapObjectHeader> {
        heap::Heap::from_mut(self.get_heap()).remembered_set().remembered_source_objects.p()
    }

    #[inline]
    pub unsafe fn remembered_in_construction_objects(&self) -> Ptr<SetHeapObjectHeader> {
        heap::Heap::from_mut(self.get_heap()).remembered_set().remembered_in_construction_objects.previous.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTest),
    pub delete: unsafe fn(*mut MinorGCTest),
    pub set_up: unsafe fn(*mut MinorGCTest),
    pub tear_down: unsafe fn(*mut MinorGCTest),
    pub test_body: unsafe fn(*mut MinorGCTest),
    pub setup: unsafe fn(*mut MinorGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_VTABLE: rt::Const<(rt::VTable<MinorGCTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestVtable {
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
pub struct MinorGCTestForType<SmallOrLarge> {
    pub base: MinorGCTest,
    pub _of: PhantomData<SmallOrLarge>,
}

rt::derives!([SmallOrLarge: Copy] MinorGCTestForType<SmallOrLarge>, base: MinorGCTest);

impl MinorGCTestForType<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_LARGE_VTABLE));
    }
}

impl<const N: usize> MinorGCTestForType<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

impl MinorGCTestForType<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_SMALL_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeVtable<SmallOrLarge> {
    pub destroy: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub delete: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub set_up: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub tear_down: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub test_body: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>),
    pub setup: unsafe fn(*mut MinorGCTestForType<SmallOrLarge>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<SmallOrLarge>,
}

pub static MINOR_GC_TEST_FOR_TYPE_LARGE_VTABLE: rt::Const<(rt::VTable<MinorGCTestForTypeVtable<Large>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MinorGCTestForTypeVtable::<Large> {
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
            _of: PhantomData,
        },
    },));

pub static MINOR_GC_TEST_FOR_TYPE_SMALL_VTABLE: rt::Const<(rt::VTable<MinorGCTestForTypeVtable<Small>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MinorGCTestForTypeVtable::<Small> {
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
            _of: PhantomData,
        },
    },));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GCType {
    Minor,
    Major,
}

pub unsafe fn run_gc_and_expect_objects_promoted_with(test: Ptr<MinorGCTest>, args: Ptr<Small>) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_young(args.cast())),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"(IsHeapObjectYoung(args) && ...)".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    201,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
    test.collect_minor_with_stack();
    rt::scoped!(
        AssertionResultExpectation,
        gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::from_bool(is_heap_object_old(args.cast())),
            expected_result: true
        }
    );
    if !gtest_are_.to_bool() {
        rt::object!(t = Message::construct());
        let a = string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc");
        rt::object!(
            string,
            t_2 = get_bool_assertion_failure_message(
                gtest_are_.assertion_result.p(),
                c"(IsHeapObjectOld(args) && ...)".p(),
                c"false".p(),
                c"true".p()
            )
        );
        rt::object!(
            t_3 = AssertHelper::construct_string_view(
                TestPartResultType::NonFatalFailure,
                a,
                215,
                t_2.to_basic_string_view()
            )
        );
        t_3.assign(t);
    }
}

pub unsafe fn run_gc_and_expect_objects_promoted<const N: usize>(
    test: Ptr<MinorGCTest>,
    args: Ptr<SimpleGCed<N>>,
    args_2: Ptr<SimpleGCed<N>>,
    args_3: Ptr<SimpleGCed<N>>,
    args_4: Ptr<SimpleGCed<N>>,
) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(
                    is_heap_object_young(args.cast())
                        && (is_heap_object_young(args_2.cast())
                            && (is_heap_object_young(args_3.cast()) && is_heap_object_young(args_4.cast())))
                ),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"(IsHeapObjectYoung(args) && ...)".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    201,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
    test.collect_minor();
    rt::scoped!(
        AssertionResultExpectation,
        gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::from_bool(
                is_heap_object_old(args.cast())
                    && (is_heap_object_old(args_2.cast())
                        && (is_heap_object_old(args_3.cast()) && is_heap_object_old(args_4.cast())))
            ),
            expected_result: true
        }
    );
    if !gtest_are_.to_bool() {
        rt::object!(t = Message::construct());
        let a = string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc");
        rt::object!(
            string,
            t_2 = get_bool_assertion_failure_message(
                gtest_are_.assertion_result.p(),
                c"(IsHeapObjectOld(args) && ...)".p(),
                c"false".p(),
                c"true".p()
            )
        );
        rt::object!(
            t_3 = AssertHelper::construct_string_view(
                TestPartResultType::NonFatalFailure,
                a,
                215,
                t_2.to_basic_string_view()
            )
        );
        t_3.assign(t);
    }
}

pub unsafe fn run_gc_and_expect_objects_promoted_without(test: Ptr<MinorGCTest>, args: Ptr<Small>) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_young(args.cast())),
                expected_result: true
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"(IsHeapObjectYoung(args) && ...)".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    201,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
    test.collect_minor();
    rt::scoped!(
        AssertionResultExpectation,
        gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::from_bool(is_heap_object_old(args.cast())),
            expected_result: true
        }
    );
    if !gtest_are_.to_bool() {
        rt::object!(t = Message::construct());
        let a = string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc");
        rt::object!(
            string,
            t_2 = get_bool_assertion_failure_message(
                gtest_are_.assertion_result.p(),
                c"(IsHeapObjectOld(args) && ...)".p(),
                c"false".p(),
                c"true".p()
            )
        );
        rt::object!(
            t_3 = AssertHelper::construct_string_view(
                TestPartResultType::NonFatalFailure,
                a,
                215,
                t_2.to_basic_string_view()
            )
        );
        t_3.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectRememberedSlotsAdded {
    pub test: Ptr<MinorGCTest>,
    pub slots_expected_to_be_remembered: SetVoid,
    pub initial_slots: SetVoid,
}

impl ExpectRememberedSlotsAdded {
    #[inline]
    pub unsafe fn construct(
        &self,
        test: Ptr<MinorGCTest>,
        slots_expected_to_be_remembered: initializer_list<Ptr<rt::c_void>>,
    ) {
        self.m().test = test;
        self.slots_expected_to_be_remembered
            .construct_with_il(slots_expected_to_be_remembered, rt::zeroed!(less<Ptr<rt::c_void>>));
        RememberedSetExtractor::extract(self.initial_slots.p(), test.get_heap());
        // Check that the remembered set doesn't contain specified slots.
        expect_false_2!(includes(self.initial_slots.begin_mut(), self.initial_slots.end_mut(), self.slots_expected_to_be_remembered.begin_mut(), self.slots_expected_to_be_remembered.end_mut()), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc", c"std::includes(initial_slots_.begin(), initial_slots_.end(), slots_expected_to_be_remembered_.begin(), slots_expected_to_be_remembered_.end())", 228);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        {
            rt::object!(SetVoid, mut current_slots = RememberedSetExtractor::extract(self.test.get_heap()));
            expect_eq!(
                Ptr::to(&mut self.initial_slots.size().wrapping_add(self.slots_expected_to_be_remembered.size())),
                Ptr::to(&mut current_slots.size()),
                usize,
                usize,
                c"initial_slots_.size() + slots_expected_to_be_remembered_.size()",
                c"current_slots.size()",
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
                234
            );
            expect_true_2!(includes(current_slots.begin(), current_slots.end(), self.slots_expected_to_be_remembered.begin_mut(), self.slots_expected_to_be_remembered.end_mut()), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc", c"std::includes(current_slots.begin(), current_slots.end(), slots_expected_to_be_remembered_.begin(), slots_expected_to_be_remembered_.end())", 237);
        }
        self.initial_slots.destroy();
        self.slots_expected_to_be_remembered.destroy();
    }
}

impl rt::Destroy for ExpectRememberedSlotsAdded {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectRememberedSlotsAdded) { ExpectRememberedSlotsAdded::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectRememberedSlotsRemoved {
    pub test: Ptr<MinorGCTest>,
    pub slots_expected_to_be_removed: SetVoid,
    pub initial_slots: SetVoid,
}

impl ExpectRememberedSlotsRemoved {
    #[inline]
    pub unsafe fn construct(
        &self,
        test: Ptr<MinorGCTest>,
        slots_expected_to_be_removed: initializer_list<Ptr<rt::c_void>>,
    ) {
        self.m().test = test;
        self.slots_expected_to_be_removed
            .construct_with_il(slots_expected_to_be_removed, rt::zeroed!(less<Ptr<rt::c_void>>));
        RememberedSetExtractor::extract(self.initial_slots.p(), test.get_heap());
        // DCHECK_GE(initial_slots.size(), slots_expected_to_be_removed.size());
        // Check that the remembered set does contain specified slots to be removed.
        expect_true_2!(includes(self.initial_slots.begin_mut(), self.initial_slots.end_mut(), self.slots_expected_to_be_removed.begin_mut(), self.slots_expected_to_be_removed.end_mut()), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc", c"std::includes(initial_slots_.begin(), initial_slots_.end(), slots_expected_to_be_removed_.begin(), slots_expected_to_be_removed_.end())", 257);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        {
            rt::object!(SetVoid, mut current_slots = RememberedSetExtractor::extract(self.test.get_heap()));
            expect_eq!(
                Ptr::to(&mut self.initial_slots.size().wrapping_sub(self.slots_expected_to_be_removed.size())),
                Ptr::to(&mut current_slots.size()),
                usize,
                usize,
                c"initial_slots_.size() - slots_expected_to_be_removed_.size()",
                c"current_slots.size()",
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
                263
            );
            expect_false_2!(includes(current_slots.begin(), current_slots.end(), self.slots_expected_to_be_removed.begin_mut(), self.slots_expected_to_be_removed.end_mut()), c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc", c"std::includes(current_slots.begin(), current_slots.end(), slots_expected_to_be_removed_.begin(), slots_expected_to_be_removed_.end())", 266);
        }
        self.initial_slots.destroy();
        self.slots_expected_to_be_removed.destroy();
    }
}

impl rt::Destroy for ExpectRememberedSlotsRemoved {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectRememberedSlotsRemoved) { ExpectRememberedSlotsRemoved::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectNoRememberedSlotsAdded {
    pub test: Ptr<MinorGCTest>,
    pub initial_remembered_slots: SetVoid,
}

impl ExpectNoRememberedSlotsAdded {
    #[inline]
    pub unsafe fn construct(&self, test: Ptr<MinorGCTest>) {
        self.m().test = test;
        RememberedSetExtractor::extract(self.initial_remembered_slots.p(), test.get_heap());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, SetVoid);
                RememberedSetExtractor::extract(t.p(), self.test.get_heap());
                EqHelper::compare_set::<_, __tree_node<Ptr<rt::c_void>, Ptr<rt::c_void>>>(
                    gtest_ar.p(),
                    c"initial_remembered_slots_".p(),
                    c"RememberedSetExtractor::Extract(test_.GetHeap())".p(),
                    self.initial_remembered_slots.p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                        283,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.initial_remembered_slots.destroy();
    }
}

impl rt::Destroy for ExpectNoRememberedSlotsAdded {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectNoRememberedSlotsAdded) { ExpectNoRememberedSlotsAdded::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeMinorCollectionTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_LARGE_VTABLE));
    }
}

impl<const N: usize> MinorGCTestForTypeMinorCollectionTest<SimpleGCed<N>> {
    pub unsafe fn test_body(&self)
    where
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
    {
        make_garbage_collected::<SimpleGCed<N>>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut MinorGCTest::destructed_objects()),
            u32,
            usize,
            c"0u",
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            297
        );
        self.collect_minor();
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut MinorGCTest::destructed_objects()),
            u32,
            usize,
            c"1u",
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            299
        );
        {
            rt::object!(
                no_gc_scope =
                    NoGarbageCollectionScope::construct(heap::Heap::from_mut(self.get_heap()).base_heap_handle.p())
            );
            let mut prev: Ptr<SimpleGCed<N>> = Ptr::null();
            for _ in 0..64usize {
                let ptr = make_garbage_collected::<SimpleGCed<N>>(self.get_allocation_handle());
                ptr.next.assign_ptr(prev.cast());
                prev = ptr;
            }
        }
        self.collect_minor();
        expect_eq_2!(
            Ptr::to(&mut 65),
            Ptr::to(&mut MinorGCTest::destructed_objects()),
            u32,
            usize,
            c"65u",
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            313
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeMinorCollectionTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_SMALL_VTABLE));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_minor_collection_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 293));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeMinorCollectionTest<Small>,
            MinorGCTestForTypeMinorCollectionTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"MinorCollection".p(), 0, t_3)
    };
}

rt::forward!(MinorGCTestForTypeMinorCollectionTest<Large> as Construct_17: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeMinorCollectionTest<Small> as Construct_17: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeMinorCollectionTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut MinorGCTestForTypeMinorCollectionTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeMinorCollectionTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeMinorCollectionTestVtable::<Large> {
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
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeMinorCollectionTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeMinorCollectionTestVtable::<Small> {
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
        _of: PhantomData,
    },
},));

pub trait Construct<const N: usize>: Sized {
    unsafe fn construct(&self, raw: Ptr<SimpleGCed<N>>, loc: SourceLocation);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeStickyBitsTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_LARGE_VTABLE));
    }
}

impl<const N: usize> MinorGCTestForTypeStickyBitsTest<SimpleGCed<N>> {
    pub unsafe fn test_body(&self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
        SimpleGCed<N>: TestBodyValue,
    {
        rt::object!(
            BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
            p1 = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
                make_garbage_collected::<SimpleGCed<N>>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: <SimpleGCed<N> as TestBodyValue>::value().p() })
            )
        );
        self.collect_minor();
        expect_false!(
            HeapObjectHeader::from_object_mut(p1.get().cast()).is_young(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"HeapObjectHeader::FromObject(p1.Get()).IsYoung()",
            321
        );
        self.collect_major();
        expect_false!(
            HeapObjectHeader::from_object_mut(p1.get().cast()).is_young(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"HeapObjectHeader::FromObject(p1.Get()).IsYoung()",
            323
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut MinorGCTest::destructed_objects()),
            u32,
            usize,
            c"0u",
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            324
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeStickyBitsTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_SMALL_VTABLE));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_sticky_bits_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 316));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeStickyBitsTest<Small>,
            MinorGCTestForTypeStickyBitsTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"StickyBits".p(), 0, t_3)
    };
}

pub trait TestBodyValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

rt::forward!(MinorGCTestForTypeStickyBitsTest<Large> as Construct_22: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeStickyBitsTest<Small> as Construct_22: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeStickyBitsTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut MinorGCTestForTypeStickyBitsTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeStickyBitsTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeStickyBitsTestVtable::<Large> {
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
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeStickyBitsTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeStickyBitsTestVtable::<Small> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeOldObjectIsNotVisitedTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_LARGE_VTABLE));
    }
}

impl<const N: usize> MinorGCTestForTypeOldObjectIsNotVisitedTest<SimpleGCed<N>> {
    pub unsafe fn test_body(&self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
        SimpleGCed<N>: TestBodyValue_2,
    {
        rt::object!(
            BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
            p = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
                make_garbage_collected::<SimpleGCed<N>>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: <SimpleGCed<N> as TestBodyValue_2>::value().p() })
            )
        );
        self.collect_minor();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut MinorGCTest::destructed_objects()),
            u32,
            usize,
            c"0u",
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            332
        );
        expect_false!(
            HeapObjectHeader::from_object_mut(p.get().cast()).is_young(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"HeapObjectHeader::FromObject(p.Get()).IsYoung()",
            333
        );
        // Check that the old deleted object won't be visited during minor GC.
        let raw = p.release();
        self.collect_minor();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut MinorGCTest::destructed_objects()),
            u32,
            usize,
            c"0u",
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            338
        );
        expect_false!(
            HeapObjectHeader::from_object_mut(raw.cast()).is_young(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"HeapObjectHeader::FromObject(raw).IsYoung()",
            339
        );
        expect_false!(
            HeapObjectHeader::from_object_mut(raw.cast()).is_free::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"HeapObjectHeader::FromObject(raw).IsFree()",
            340
        );
        // Check that the old deleted object will be revisited in major GC.
        self.collect_major();
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut MinorGCTest::destructed_objects()),
            u32,
            usize,
            c"1u",
            c"TestFixture::DestructedObjects()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            344
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeOldObjectIsNotVisitedTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_SMALL_VTABLE));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_old_object_is_not_visited_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 327));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeOldObjectIsNotVisitedTest<Small>,
            MinorGCTestForTypeOldObjectIsNotVisitedTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"OldObjectIsNotVisited".p(), 0, t_3)
    };
}

pub trait TestBodyValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

rt::forward!(MinorGCTestForTypeOldObjectIsNotVisitedTest<Large> as Construct_18: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeOldObjectIsNotVisitedTest<Small> as Construct_18: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeOldObjectIsNotVisitedTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<Large> {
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
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<Small> {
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
        _of: PhantomData,
    },
},));

pub unsafe fn inter_generational_pointer_test<const N: usize, const M: usize>(test: Ptr<MinorGCTest>, heap: Ptr<Heap>)
where
    BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
    MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
    SimpleGCed<N>: InterGenerationalPointerTestValue<SimpleGCed<M>>,
    MakeGarbageCollectedTrait<SimpleGCed<M>>: Call<SimpleGCed<M>>,
{
    rt::object!(
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
        old = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
            make_garbage_collected::<SimpleGCed<N>>(heap.get_allocation_handle()),
            SourceLocation::current(source_location {
                __ptr: <SimpleGCed<N> as InterGenerationalPointerTestValue<SimpleGCed<M>>>::value().p()
            })
        )
    );
    test.collect_minor();
    expect_false!(
        HeapObjectHeader::from_object_mut(old.get().cast()).is_young(),
        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
        c"HeapObjectHeader::FromObject(old.Get()).IsYoung()",
        352
    );
    let mut young: Ptr<SimpleGCed<M>> = Ptr::null();
    {
        rt::object!(no_gc_scope = NoGarbageCollectionScope::construct(heap::Heap::from_mut(heap).base_heap_handle.p()));
        // Allocate young objects.
        for _ in 0..64usize {
            let ptr = make_garbage_collected::<SimpleGCed<M>>(heap.get_allocation_handle());
            ptr.next.assign_ptr(young.cast());
            young = ptr;
            expect_true!(
                HeapObjectHeader::from_object_mut(young.cast()).is_young(),
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
                c"HeapObjectHeader::FromObject(young).IsYoung()",
                364
            );
            let offset = CagedHeap::offset_from_address(young.cast());
            // Age may be young or unknown.
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_age_table_age(c"AgeTable::Age::kOld".p(), c"CagedHeapLocalData::Get().age_table.GetAge(offset)".p(), Ptr::to(&mut AgeTableAge::Old), Ptr::to(&mut CagedHeapLocalData::get().age_table.get_age(offset))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                        368,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
    let remembered_set_size_before_barrier: usize = {
        rt::object!(SetVoid, t = RememberedSetExtractor::extract(test.get_heap()));
        t.size()
    };
    // Issue generational barrier.
    old.next.assign_ptr(young.cast());
    let remembered_set_size_after_barrier: usize = {
        rt::object!(SetVoid, t = RememberedSetExtractor::extract(test.get_heap()));
        t.size()
    };
    expect_eq!(
        Ptr::to(&mut remembered_set_size_before_barrier.wrapping_add(1)),
        remembered_set_size_after_barrier.p(),
        usize,
        usize,
        c"remembered_set_size_before_barrier + 1u",
        c"remembered_set_size_after_barrier",
        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
        382
    );
    // Check that the remembered set is visited.
    test.collect_minor();
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut MinorGCTest::destructed_objects()),
        u32,
        usize,
        c"0u",
        c"MinorGCTest::DestructedObjects()",
        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
        387
    );
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = {
                rt::temp!(t, SetVoid);
                RememberedSetExtractor::extract(t.p(), test.get_heap());
                AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(t.live().empty()),
                    expected_result: true,
                }
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"RememberedSetExtractor::Extract(test->GetHeap()).empty()".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    388,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
    for _ in 0..64usize {
        expect_false!(
            HeapObjectHeader::from_object_mut(young.cast()).is_free::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"HeapObjectHeader::FromObject(young).IsFree()",
            391
        );
        expect_false!(
            HeapObjectHeader::from_object_mut(young.cast()).is_young(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"HeapObjectHeader::FromObject(young).IsYoung()",
            392
        );
        young = young.next.get().cast();
    }
    old.release();
    test.collect_major();
    expect_eq_2!(
        Ptr::to(&mut 65),
        Ptr::to(&mut MinorGCTest::destructed_objects()),
        u32,
        usize,
        c"65u",
        c"MinorGCTest::DestructedObjects()",
        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
        398
    );
}

pub trait InterGenerationalPointerTestValue<Type2>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_LARGE_VTABLE
        ));
    }
}

impl<const N: usize> MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<SimpleGCed<N>> {
    pub unsafe fn test_body(&self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
        SimpleGCed<N>: InterGenerationalPointerTestValue<SimpleGCed<N>>,
    {
        inter_generational_pointer_test::<N, N>(self.base.base.p(), self.get_heap());
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_SMALL_VTABLE
        ));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_inter_generational_pointer_for_same_page_types_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 401));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Small>,
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"InterGenerationalPointerForSamePageTypes".p(), 0, t_3)
    };
}

rt::forward!(MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Large> as Construct_16: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Small> as Construct_16: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<Large> {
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
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<Small> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_LARGE_VTABLE
        ));
    }
}

impl<const N: usize> MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<SimpleGCed<N>> {
    pub unsafe fn test_body<const M: usize>(&self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
        SimpleGCed<N>: InterGenerationalPointerTestValue<SimpleGCed<M>>,
        MakeGarbageCollectedTrait<SimpleGCed<M>>: Call<SimpleGCed<M>>,
    {
        inter_generational_pointer_test::<N, M>(self.base.base.p(), self.get_heap());
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_SMALL_VTABLE
        ));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_REGISTERED: rt::Global<
    bool,
> = rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_inter_generational_pointer_for_different_page_types_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 406));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Small>,
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"InterGenerationalPointerForDifferentPageTypes".p(), 0, t_3)
    };
}

rt::forward!(MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Large> as Construct_15: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Small> as Construct_15: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_>),
    pub tear_down:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_>),
    pub test_body:
        unsafe fn(*mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<Large> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<64>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<Small> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<131072>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_LARGE_VTABLE
        ));
    }
}

impl<const N: usize> MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<SimpleGCed<N>> {
    pub unsafe fn test_body(&self)
    where
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
    {
        let mut stack_object = TestBodyStackAllocated::<SimpleGCed<N>>::new();
        // Try issuing generational barrier for on-stack object.
        stack_object.ptr = make_garbage_collected::<SimpleGCed<N>>(self.get_allocation_handle());
        let mut params = WriteBarrierParams::new();
        expect_eq_2!(Ptr::to(&mut WriteBarrierType::None), Ptr::to(&mut HeapConsistency::get_write_barrier_type_void_void(stack_object.ptr.p().cast(), stack_object.ptr.cast(), params.p())), WriteBarrierType, WriteBarrierType, c"subtle::HeapConsistency::WriteBarrierType::kNone", c"subtle::HeapConsistency::GetWriteBarrierType( reinterpret_cast<void*>(&stack_object.ptr), stack_object.ptr, params)", c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc", 428);
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_SMALL_VTABLE
        ));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_omit_generational_barrier_for_on_stack_object_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 412));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Small>,
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"OmitGenerationalBarrierForOnStackObject".p(), 0, t_3)
    };
}

rt::forward!(MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Large> as Construct_19: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Small> as Construct_19: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyStackAllocated<gtest_TypeParam_> {
    pub ptr: Ptr<gtest_TypeParam_>,
}

impl<const N: usize> TestBodyStackAllocated<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr: Ptr::null() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable::<Large> {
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
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable::<Small> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_LARGE_VTABLE));
    }
}

impl<const N: usize> MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<SimpleGCed<N>> {
    pub unsafe fn test_body(&self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
        SimpleGCed<N>: TestBodyValue_3,
    {
        rt::object!(
            BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
            old = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
                make_garbage_collected::<SimpleGCed<N>>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: <SimpleGCed<N> as TestBodyValue_3>::value().p() })
            )
        );
        self.collect_minor();
        expect_false!(
            HeapObjectHeader::from_object_mut(old.get().cast()).is_young(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"HeapObjectHeader::FromObject(old.Get()).IsYoung()",
            438
        );
        {
            rt::object!(unused_ = ExpectNoRememberedSlotsAdded::construct(self.base.base.p()));
            // Try issuing generational barrier for nullptr.
            old.next.assign_ptr(Ptr::null());
        }
        rt::object!(unused_ = ExpectNoRememberedSlotsAdded::construct(self.base.base.p()));
        // Try issuing generational barrier for sentinel.
        old.next.assign_sentinel_pointer(SENTINEL_POINTER);
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_SMALL_VTABLE));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_omit_generational_barrier_for_sentinels_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 431));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Small>,
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"OmitGenerationalBarrierForSentinels".p(), 0, t_3)
    };
}

pub trait TestBodyValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

rt::forward!(MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Large> as Construct_20: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Small> as Construct_20: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable::<Large> {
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
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable::<Small> {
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
        _of: PhantomData,
    },
},));

pub unsafe fn test_remembered_set_invalidation<const N: usize, const M: usize>(test: Ptr<MinorGCTest>)
where
    BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
    MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
    SimpleGCed<N>: TestRememberedSetInvalidationValue<SimpleGCed<M>>,
    MakeGarbageCollectedTrait<SimpleGCed<M>>: Call<SimpleGCed<M>>,
{
    rt::object!(
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>,
        old = <BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy> as Construct<N>>::construct(
            make_garbage_collected::<SimpleGCed<N>>(test.get_allocation_handle()),
            SourceLocation::current(source_location {
                __ptr: <SimpleGCed<N> as TestRememberedSetInvalidationValue<SimpleGCed<M>>>::value().p()
            })
        )
    );
    test.collect_minor();
    let young = make_garbage_collected::<SimpleGCed<M>>(test.get_allocation_handle());
    {
        rt::object!(
            unused_ = ExpectRememberedSlotsAdded::construct(
                test,
                initializer_list::of(&[old.next.get_slot_for_testing().cast()])
            )
        );
        // Issue the generational barrier.
        old.next.assign_ptr(young.cast());
    }
    {
        rt::object!(
            unused_ = ExpectRememberedSlotsRemoved::construct(
                test,
                initializer_list::of(&[old.next.get_slot_for_testing().cast()])
            )
        );
        // Release the persistent and free the old object.
        let old_raw = old.release();
        free_unreferenced_object(test.get_heap_handle(), old_raw);
    }
    // Visiting remembered slots must not fail.
    test.collect_minor();
}

pub trait TestRememberedSetInvalidationValue<To>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_LARGE_VTABLE));
    }
}

impl<const N: usize> MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<SimpleGCed<N>> {
    pub unsafe fn test_body<const M: usize>(&self)
    where
        BasicPersistent<SimpleGCed<N>, StrongPersistentPolicy>: rt::Destroy + Construct<N>,
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
        SimpleGCed<N>:
            TestRememberedSetInvalidationValue<SimpleGCed<N>> + TestRememberedSetInvalidationValue<SimpleGCed<M>>,
        MakeGarbageCollectedTrait<SimpleGCed<M>>: Call<SimpleGCed<M>>,
    {
        test_remembered_set_invalidation::<N, N>(self.base.base.p());
        test_remembered_set_invalidation::<N, M>(self.base.base.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_SMALL_VTABLE));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_remembered_set_invalidation_on_promptly_free_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 477));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Small>,
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"RememberedSetInvalidationOnPromptlyFree".p(), 0, t_3)
    };
}

rt::forward!(MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Large> as Construct_21: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Small> as Construct_21: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<Large> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<64>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<Small> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body::<131072>() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRememberedSetInvalidationOnShrinkTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestRememberedSetInvalidationOnShrinkTest, base: MinorGCTest);

impl MinorGCTestRememberedSetInvalidationOnShrinkTest {
    pub unsafe fn test_body(&self) {
        // Create an object with additional BYTES_TO_ALLOCATE bytes.
        rt::object!(
            old = BasicPersistent::<Small, StrongPersistentPolicy>::construct_64(
                make_garbage_collected_with_additional_bytes_2::<Small>(
                    self.get_allocation_handle(),
                    AdditionalBytes::new(BYTES_TO_ALLOCATE as u32)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_91_VALUE.p() })
            )
        );
        let get_member = move |i: usize| {
            old.get()
                .cast::<u8>()
                .add(size_of::<Small>())
                .add(i.wrapping_mul(size_of::<BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>()))
                .cast::<BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>()
        };
        self.collect_minor();
        let young = make_garbage_collected::<Small>(self.get_allocation_handle());
        let remembered_set_size_before_barrier: usize = {
            rt::object!(SetVoid, t = RememberedSetExtractor::extract(self.get_heap()));
            t.size()
        };
        // Issue the generational barriers.
        for i in FIRST_MEMBER_TO_INVALIDATE..LAST_MEMBER_TO_INVALIDATE {
            // Construct the member.
            rt::new_at(get_member(i), <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new());
            // Issue the barrier.
            get_member(i).assign_ptr(young);
        }
        let remembered_set_size_after_barrier: usize = {
            rt::object!(SetVoid, t = RememberedSetExtractor::extract(self.get_heap()));
            t.size()
        };
        // Check that barriers hit (LAST_MEMBER_TO_INVALIDATE -
        // FIRST_MEMBER_TO_INVALIDATE) times.
        expect_eq!(
            Ptr::to(&mut remembered_set_size_before_barrier.wrapping_add(64 - 64 / 2)),
            remembered_set_size_after_barrier.p(),
            usize,
            usize,
            c"remembered_set_size_before_barrier + (kLastMemberToInvalidate - kFirstMemberToInvalidate)",
            c"remembered_set_size_after_barrier",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            524
        );
        // Shrink the buffer for old object.
        resize(
            (*old).deref(),
            AdditionalBytes::new(
                (64 * size_of::<BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>() / 2) as u32,
            ),
        );
        let remembered_set_after_shrink: usize = {
            rt::object!(SetVoid, t = RememberedSetExtractor::extract(self.get_heap()));
            t.size()
        };
        // Check that the reference was invalidated.
        expect_eq!(
            remembered_set_size_before_barrier.p(),
            remembered_set_after_shrink.p(),
            usize,
            usize,
            c"remembered_set_size_before_barrier",
            c"remembered_set_after_shrink",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            533
        );
        // Visiting remembered slots must not fail.
        self.collect_minor();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RememberedSetInvalidationOnShrink".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 484)).0), get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 484), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 484), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestRememberedSetInvalidationOnShrinkTest>(TestFactoryImpl::<MinorGCTestRememberedSetInvalidationOnShrinkTest>::new_minor_gc_test_remembered_set_invalidation_on_shrink_test())).0).release().cast())
    };
}

pub const BYTES_TO_ALLOCATE: usize = 64 * size_of::<BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>();

pub const FIRST_MEMBER_TO_INVALIDATE: usize = 64 / 2;

pub const LAST_MEMBER_TO_INVALIDATE: usize = 64;

impl MinorGCTestRememberedSetInvalidationOnShrinkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_REMEMBERED_SET_INVALIDATION_ON_SHRINK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRememberedSetInvalidationOnShrinkTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestRememberedSetInvalidationOnShrinkTest),
    pub delete: unsafe fn(*mut MinorGCTestRememberedSetInvalidationOnShrinkTest),
    pub set_up: unsafe fn(*mut MinorGCTestRememberedSetInvalidationOnShrinkTest),
    pub tear_down: unsafe fn(*mut MinorGCTestRememberedSetInvalidationOnShrinkTest),
    pub test_body: unsafe fn(*mut MinorGCTestRememberedSetInvalidationOnShrinkTest),
    pub setup: unsafe fn(*mut MinorGCTestRememberedSetInvalidationOnShrinkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_REMEMBERED_SET_INVALIDATION_ON_SHRINK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRememberedSetInvalidationOnShrinkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestRememberedSetInvalidationOnShrinkTestVtable {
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
pub struct InlinedObject<Value> {
    pub a: i32,
    pub ref_: BasicMember<Value, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub inner: InlinedObjectInner<Value>,
    pub _of: PhantomData<Value>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObjectInner<Value> {
    pub d: f64,
    pub ref_: BasicMember<Value, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub _of: PhantomData<Value>,
}

impl<const N: usize> InlinedObjectInner<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { d: -1.0, ref_: BasicMember::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn construct(&self, handle: Ptr<AllocationHandle>)
    where
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
    {
        self.m().d = -1.0;
        self.ref_.construct(make_garbage_collected::<SimpleGCed<N>>(handle));
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        v.trace(self.ref_.p());
    }
}

impl<const N: usize> InlinedObject<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { a: -1, ref_: BasicMember::new(), inner: InlinedObjectInner::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn construct(&self, handle: Ptr<AllocationHandle>)
    where
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
    {
        self.m().a = -1;
        self.ref_.construct(make_garbage_collected::<SimpleGCed<N>>(handle));
        self.inner.construct(handle);
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        v.trace(self.ref_.p());
        v.trace_object::<_, TraceTraitBase<InlinedObjectInner<SimpleGCed<N>>>>(self.inner.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray<Value> {
    pub objects: [InlinedObject<Value>; NUM_OBJECTS],
    pub heap_handle: Ptr<HeapHandle>,
    pub alloc_handle: Ptr<AllocationHandle>,
    pub _of: PhantomData<Value>,
}

pub const NUM_OBJECTS: usize = 16;

impl<const N: usize> GCedWithInlinedArray<SimpleGCed<N>> {
    #[inline]
    pub unsafe fn construct(&self, heap_handle: Ptr<HeapHandle>, alloc_handle: Ptr<AllocationHandle>) {
        rt::construct_array(
            self.objects.p().cast::<InlinedObject<SimpleGCed<N>>>(),
            rt::len(self.objects.p()),
            |e_1| *e_1.m() = InlinedObject::<SimpleGCed<N>>::new(),
        );
        self.m().heap_handle = heap_handle;
        self.m().alloc_handle = alloc_handle;
    }

    #[inline]
    pub unsafe fn set_in_place_range(&self, mut from: usize, to: usize)
    where
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
    {
        // DCHECK_GT(to, from);
        // DCHECK_GT(kNumObjects, from);
        while from != to {
            self.objects.p().cast::<InlinedObject<SimpleGCed<N>>>().add(from).construct(self.alloc_handle);
            from = from.wrapping_add(1);
        }
        self.generational_barrier_for_source_object(
            self.objects.p().cast::<InlinedObject<SimpleGCed<N>>>().add(from).cast(),
        );
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        for object in rt::each_in(self.objects.p()) {
            v.trace_object::<_, TraceTraitBase<InlinedObject<SimpleGCed<N>>>>(object);
        }
    }

    #[inline]
    pub unsafe fn generational_barrier_for_source_object(&self, object: Ptr<rt::c_void>) {
        // DCHECK(object);
        let mut params = WriteBarrierParams::new();
        let barrier_type =
            HeapConsistency::get_write_barrier_type_void_with_callback(object, params.p(), move || self.heap_handle);
        expect_eq!(
            Ptr::to(&mut WriteBarrierType::Generational),
            barrier_type.p(),
            WriteBarrierType,
            WriteBarrierType,
            c"HeapConsistency::WriteBarrierType::kGenerational",
            c"barrier_type",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            605
        );
        HeapConsistency::generational_barrier_for_source_object(params.p(), object);
    }
}

pub trait ConstructGCedWithInlinedArray<const N: usize>: Sized {
    unsafe fn construct(&self, raw: Ptr<GCedWithInlinedArray<SimpleGCed<N>>>, loc: SourceLocation);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_> {
    pub base: MinorGCTestForType<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_>, base: MinorGCTestForType<gtest_TypeParam_>);

impl MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Large> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Large>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_LARGE_VTABLE));
    }
}

impl<const N: usize> MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<SimpleGCed<N>> {
    pub unsafe fn test_body(&self)
    where
        BasicPersistent<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>:
            rt::Destroy + ConstructGCedWithInlinedArray<N>,
        GCInfoTrait<GCedWithInlinedArray<SimpleGCed<N>>>: GcInfo,
        SimpleGCed<N>: TestBodyValue_4,
        MakeGarbageCollectedTrait<SimpleGCed<N>>: Call<SimpleGCed<N>>,
    {
        rt::object!(BasicPersistent<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy>, array = <BasicPersistent<GCedWithInlinedArray<SimpleGCed<N>>, StrongPersistentPolicy> as ConstructGCedWithInlinedArray<N>>::construct(make_garbage_collected_allocation_handle::<GCedWithInlinedArray<SimpleGCed<N>>, _, _, _, _>(self.get_allocation_handle(), self.get_heap_handle(), self.get_allocation_handle()), SourceLocation::current(source_location { __ptr: <SimpleGCed<N> as TestBodyValue_4>::value().p() })));
        self.collect_minor();
        expect_true!(
            is_heap_object_old(array.get().cast()),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"IsHeapObjectOld(array.Get())",
            625
        );
        let remembered_objects = self.remembered_source_objects();
        {
            rt::object!(unused_ = ExpectNoRememberedSlotsAdded::construct(self.base.base.p()));
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(
                    &mut remembered_objects
                        .count_ptr(Ptr::to(&mut HeapObjectHeader::from_object_mut(array.objects.p().cast())))
                ),
                u32,
                usize,
                c"0u",
                c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))",
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
                631
            );
            array.set_in_place_range(2, 4);
            expect_eq_2!(
                Ptr::to(&mut 1),
                Ptr::to(
                    &mut remembered_objects
                        .count_ptr(Ptr::to(&mut HeapObjectHeader::from_object_mut(array.objects.p().cast())))
                ),
                u32,
                usize,
                c"1u",
                c"remembered_objects.count( &HeapObjectHeader::FromObject(array->objects))",
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
                636
            );
        }
        run_gc_and_expect_objects_promoted(
            self.base.base.p(),
            array.objects[2].ref_.get(),
            array.objects[2].inner.ref_.get(),
            array.objects[3].ref_.get(),
            array.objects[3].inner.ref_.get(),
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut remembered_objects.size()),
            u32,
            usize,
            c"0u",
            c"remembered_objects.size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            643
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTestForType::<SimpleGCed<N>>::destroy(self); }
}

impl MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Small> {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTestForType::<Small>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_SMALL_VTABLE));
    }
}

pub static GTEST_MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_REGISTERED: rt::Global<bool> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_minor_gc_test_for_type_generational_barrier_deferred_tracing_registered() {
    *GTEST_MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 615));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Small, Large>());
        TypeParameterizedTest::<GtestTypeParamsMinorGCTestForType>::register_str::<
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Small>,
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Large>,
        >(a, t_2.p(), c"MinorGCTestForType".p(), c"GenerationalBarrierDeferredTracing".p(), 0, t_3)
    };
}

pub trait TestBodyValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

rt::forward!(MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Large> as Construct_14: construct(&self) = Self::construct);
rt::forward!(MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Small> as Construct_14: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<Large> {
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
        _of: PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<Small> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCustomWeakCallback {
    pub _empty: u8,
}

impl GCedWithCustomWeakCallback {
    #[inline]
    pub unsafe fn custom_weak_callback_method(&self, broker: LivenessBroker) {
        *CUSTOM_CALLBACK_CALLED.p().m() = (*CUSTOM_CALLBACK_CALLED.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.register_weak_callback_method_g_ced_with_custom_weak_callback_2(self.p());
    }
}

pub static CUSTOM_CALLBACK_CALLED: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestReexecuteCustomCallbackTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestReexecuteCustomCallbackTest, base: MinorGCTest);

impl MinorGCTestReexecuteCustomCallbackTest {
    pub unsafe fn test_body(&self) {
        // Create an object with additional BYTES_TO_ALLOCATE bytes.
        rt::object!(old = BasicPersistent::<GCedWithCustomWeakCallback, StrongPersistentPolicy>::construct_g_ced_with_custom_weak_callback(make_garbage_collected::<GCedWithCustomWeakCallback>(self.get_allocation_handle()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_584_VALUE.p() })));
        self.collect_minor();
        expect_eq!(
            Ptr::to(&mut 1),
            CUSTOM_CALLBACK_CALLED.p(),
            u32,
            usize,
            c"1u",
            c"GCedWithCustomWeakCallback::custom_callback_called",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            671
        );
        self.collect_minor();
        expect_eq!(
            Ptr::to(&mut 2),
            CUSTOM_CALLBACK_CALLED.p(),
            u32,
            usize,
            c"2u",
            c"GCedWithCustomWeakCallback::custom_callback_called",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            674
        );
        self.collect_minor();
        expect_eq!(
            Ptr::to(&mut 3),
            CUSTOM_CALLBACK_CALLED.p(),
            u32,
            usize,
            c"3u",
            c"GCedWithCustomWeakCallback::custom_callback_called",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            677
        );
        self.collect_major();
        // The callback must be called only once.
        expect_eq_2!(
            Ptr::to(&mut 4),
            CUSTOM_CALLBACK_CALLED.p(),
            u32,
            usize,
            c"4u",
            c"GCedWithCustomWeakCallback::custom_callback_called",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            681
        );
    }
}

pub static MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_reexecute_custom_callback_test_test_info() {
    *MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReexecuteCustomCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 665)).0), get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 665), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 665), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestReexecuteCustomCallbackTest>(TestFactoryImpl::<MinorGCTestReexecuteCustomCallbackTest>::new_minor_gc_test_reexecute_custom_callback_test())).0).release().cast())
    };
}

impl MinorGCTestReexecuteCustomCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestReexecuteCustomCallbackTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestReexecuteCustomCallbackTest),
    pub delete: unsafe fn(*mut MinorGCTestReexecuteCustomCallbackTest),
    pub set_up: unsafe fn(*mut MinorGCTestReexecuteCustomCallbackTest),
    pub tear_down: unsafe fn(*mut MinorGCTestReexecuteCustomCallbackTest),
    pub test_body: unsafe fn(*mut MinorGCTestReexecuteCustomCallbackTest),
    pub setup: unsafe fn(*mut MinorGCTestReexecuteCustomCallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_REEXECUTE_CUSTOM_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestReexecuteCustomCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestReexecuteCustomCallbackTestVtable {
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
pub struct MinorGCTestAgeTableIsResetTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestAgeTableIsResetTest, base: MinorGCTest);

impl MinorGCTestAgeTableIsResetTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            p1 = BasicPersistent::<SimpleGCed<16>, StrongPersistentPolicy>::construct_16(
                make_garbage_collected::<SimpleGCed<16>>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_106_VALUE.p() })
            )
        );
        rt::object!(
            p2 = BasicPersistent::<Small, StrongPersistentPolicy>::construct_64(
                make_garbage_collected::<Small>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_85_VALUE.p() })
            )
        );
        rt::object!(
            p3 = BasicPersistent::<Large, StrongPersistentPolicy>::construct_131072(
                make_garbage_collected::<Large>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_209_VALUE.p() })
            )
        );
        let page1 = BasePage::from_payload_mut(p1.get().cast());
        let page2 = BasePage::from_payload_mut(p2.get().cast());
        let page3 = BasePage::from_payload_mut(p3.get().cast());
        assert_false!(
            page1.is_large(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"page1->is_large()",
            697
        );
        assert_false!(
            page2.is_large(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"page2->is_large()",
            698
        );
        assert_true!(
            page3.is_large(),
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            c"page3->is_large()",
            699
        );
        assert_ne_5!(
            page1.p(),
            page2.p(),
            c"page1",
            c"page2",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            701
        );
        assert_ne_5!(
            page1.p(),
            page3.p(),
            c"page1",
            c"page3",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            702
        );
        assert_ne_5!(
            page2.p(),
            page3.p(),
            c"page2",
            c"page3",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            703
        );
        // First, expect all the pages to be young.
        expect_page_young(page1);
        expect_page_young(page2);
        expect_page_young(page3);
        self.collect_minor();
        // Expect pages to be promoted after the minor GC.
        expect_page_old(page1);
        expect_page_old(page2);
        expect_page_old(page3);
        // Allocate another objects on the normal pages and a new large page.
        p1.assign_2(make_garbage_collected::<SimpleGCed<16>>(self.get_allocation_handle()));
        p2.assign_2(make_garbage_collected::<Small>(self.get_allocation_handle()));
        p3.assign_2(make_garbage_collected::<Large>(self.get_allocation_handle()));
        // Expect now the normal pages to be mixed.
        expect_page_mixed(page1);
        expect_page_mixed(page2);
        // The large page must remain old.
        expect_page_old(page3);
        self.collect_major();
        // After major GC all the pages must also become old.
        expect_page_old(page1);
        expect_page_old(page2);
        expect_page_old(BasePage::from_payload_mut(p3.get().cast()));
    }
}

pub static MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_age_table_is_reset_test_test_info() {
    *MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AgeTableIsReset".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    684,
                ))
                .0,
            ),
            get_type_id_minor_gc_test(),
            SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                684,
            ),
            SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(),
                684,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestAgeTableIsResetTest>(
                    TestFactoryImpl::<MinorGCTestAgeTableIsResetTest>::new_minor_gc_test_age_table_is_reset_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MinorGCTestAgeTableIsResetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestAgeTableIsResetTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestAgeTableIsResetTest),
    pub delete: unsafe fn(*mut MinorGCTestAgeTableIsResetTest),
    pub set_up: unsafe fn(*mut MinorGCTestAgeTableIsResetTest),
    pub tear_down: unsafe fn(*mut MinorGCTestAgeTableIsResetTest),
    pub test_body: unsafe fn(*mut MinorGCTestAgeTableIsResetTest),
    pub setup: unsafe fn(*mut MinorGCTestAgeTableIsResetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_AGE_TABLE_IS_RESET_TEST_VTABLE: rt::Const<
    (rt::VTable<MinorGCTestAgeTableIsResetTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestAgeTableIsResetTestVtable {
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
pub struct GCOnConstruction<const TYPE: i32> {
    pub _empty: u8,
}

impl GCOnConstruction<{ GCType::Major as i32 }> {
    #[inline]
    pub unsafe fn new_major(test: Ptr<MinorGCTest>, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        test.collect_major_with_stack();
        expect_eq!(
            depth.p(),
            Ptr::to(&mut test.remembered_in_construction_objects().size()),
            usize,
            usize,
            c"depth",
            c"test.RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            746
        );
        this
    }
}

impl GCOnConstruction<{ GCType::Minor as i32 }> {
    #[inline]
    pub unsafe fn new_minor(test: Ptr<MinorGCTest>, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        test.collect_minor_with_stack();
        expect_eq!(
            depth.p(),
            Ptr::to(&mut test.remembered_in_construction_objects().size()),
            usize,
            usize,
            c"depth",
            c"test.RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            746
        );
        this
    }
}

rt::forward!(GCOnConstruction<{ GCType::Major as i32 }> as New: new(test: Ptr<MinorGCTest>, depth: usize) -> Self = Self::new_major);
rt::forward!(GCOnConstruction<{ GCType::Minor as i32 }> as New: new(test: Ptr<MinorGCTest>, depth: usize) -> Self = Self::new_minor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InConstructionWithYoungRef<const TYPE: i32> {
    pub call_gc: GCOnConstruction<TYPE>,
    pub m: BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl<const TYPE: i32> InConstructionWithYoungRef<TYPE> {
    #[inline]
    pub unsafe fn construct(&self, test: Ptr<MinorGCTest>)
    where
        GCOnConstruction<TYPE>: New,
    {
        _ = <GCOnConstruction<TYPE> as New>::new(test, 1);
        self.m.construct(make_garbage_collected::<Small>(test.get_allocation_handle()));
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) { v.trace(self.m.p()); }
}

pub trait New: Sized {
    unsafe fn new(test: Ptr<MinorGCTest>, depth: usize) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest, base: MinorGCTest);

impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected_4::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>, Ptr<Self>, _>(
            self.get_allocation_handle(),
            self.p(),
        );
        run_gc_and_expect_objects_promoted_with(self.p().cast(), gced.m.get());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.remembered_in_construction_objects().size()),
            u32,
            usize,
            c"0u",
            c"RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            776
        );
    }
}

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_minor_minor_with_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RevisitInConstructionObjectsMinorMinorWithStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 767)).0), get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 767), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 767), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest>(TestFactoryImpl::<MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest>::new_minor_gc_test_revisit_in_construction_objects_minor_minor_with_stack_test())).0).release().cast())
    };
}

impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest),
    pub delete: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest),
    pub set_up: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest),
    pub tear_down: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest),
    pub test_body: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest),
    pub setup: unsafe fn(
        *mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITH_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestRevisitInConstructionObjectsMinorMinorWithStackTestVtable {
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
pub struct MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest, base: MinorGCTest);

impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(gced = BasicPersistent::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>, StrongPersistentPolicy>::construct_minor(make_garbage_collected_4::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>, Ptr<Self>, _>(self.get_allocation_handle(), self.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_402_VALUE.p() })));
        run_gc_and_expect_objects_promoted_without(self.p().cast(), gced.m.get());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.remembered_in_construction_objects().size()),
            u32,
            usize,
            c"0u",
            c"RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            789
        );
    }
}

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_minor_minor_without_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RevisitInConstructionObjectsMinorMinorWithoutStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 779)).0), get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 779), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 779), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest>(TestFactoryImpl::<MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest>::new_minor_gc_test_revisit_in_construction_objects_minor_minor_without_stack_test())).0).release().cast())
    };
}

impl MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest),
    pub delete: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest),
    pub set_up: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest),
    pub tear_down: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest),
    pub test_body: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest),
    pub setup: unsafe fn(
        *mut MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MINOR_MINOR_WITHOUT_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestRevisitInConstructionObjectsMinorMinorWithoutStackTestVtable {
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
pub struct MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest, base: MinorGCTest);

impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected_4::<InConstructionWithYoungRef<{ GCType::Major as i32 }>, Ptr<Self>, _>(
            self.get_allocation_handle(),
            self.p(),
        );
        run_gc_and_expect_objects_promoted_with(self.p().cast(), gced.m.get());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.remembered_in_construction_objects().size()),
            u32,
            usize,
            c"0u",
            c"RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            801
        );
    }
}

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_major_minor_with_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RevisitInConstructionObjectsMajorMinorWithStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 792), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest>(TestFactoryImpl::<MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest>::new_minor_gc_test_revisit_in_construction_objects_major_minor_with_stack_test())).0).release().cast())
    };
}

impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest),
    pub delete: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest),
    pub set_up: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest),
    pub tear_down: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest),
    pub test_body: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest),
    pub setup: unsafe fn(
        *mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITH_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestRevisitInConstructionObjectsMajorMinorWithStackTestVtable {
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
pub struct MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest, base: MinorGCTest);

impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(gced = BasicPersistent::<InConstructionWithYoungRef<{ GCType::Major as i32 }>, StrongPersistentPolicy>::construct_major(make_garbage_collected_4::<InConstructionWithYoungRef<{ GCType::Major as i32 }>, Ptr<Self>, _>(self.get_allocation_handle(), self.p()), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_401_VALUE.p() })));
        run_gc_and_expect_objects_promoted_without(self.p().cast(), gced.m.get());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.remembered_in_construction_objects().size()),
            u32,
            usize,
            c"0u",
            c"RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            814
        );
    }
}

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_in_construction_objects_major_minor_without_stack_test_test_info() {
    *MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RevisitInConstructionObjectsMajorMinorWithoutStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 804)).0), get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 804), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 804), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest>(TestFactoryImpl::<MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest>::new_minor_gc_test_revisit_in_construction_objects_major_minor_without_stack_test())).0).release().cast())
    };
}

impl MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest),
    pub delete: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest),
    pub set_up: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest),
    pub tear_down: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest),
    pub test_body: unsafe fn(*mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest),
    pub setup: unsafe fn(
        *mut MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_REVISIT_IN_CONSTRUCTION_OBJECTS_MAJOR_MINOR_WITHOUT_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestRevisitInConstructionObjectsMajorMinorWithoutStackTestVtable {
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
pub struct MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest, base: MinorGCTest);

impl MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected_4::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>, Ptr<Self>, _>(
            self.get_allocation_handle(),
            self.p(),
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut self.remembered_in_construction_objects().size()),
            u32,
            usize,
            c"1u",
            c"RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            821
        );
        self.collect_major();
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.remembered_in_construction_objects().size()),
            u32,
            usize,
            c"0u",
            c"RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            825
        );
    }
}

pub static MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_previous_in_construction_objects_are_dropped_after_full_gc_test_test_info() {
    *MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"PreviousInConstructionObjectsAreDroppedAfterFullGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 817)).0), get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 817), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 817), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest>(TestFactoryImpl::<MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest>::new_minor_gc_test_previous_in_construction_objects_are_dropped_after_full_gc_test())).0).release().cast())
    };
}

impl MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest),
    pub delete: unsafe fn(*mut MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest),
    pub set_up: unsafe fn(*mut MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest),
    pub tear_down: unsafe fn(*mut MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest),
    pub test_body: unsafe fn(*mut MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest),
    pub setup: unsafe fn(
        *mut MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_PREVIOUS_IN_CONSTRUCTION_OBJECTS_ARE_DROPPED_AFTER_FULL_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestPreviousInConstructionObjectsAreDroppedAfterFullGCTestVtable {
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
pub struct NestedInConstructionWithYoungRef {
    pub current_depth: usize,
    pub max_depth: usize,
    pub next: BasicMember<NestedInConstructionWithYoungRef, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub call_gc: GCOnConstruction<{ GCType::Minor as i32 }>,
    pub m: BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl NestedInConstructionWithYoungRef {
    #[inline]
    pub unsafe fn construct(&self, test: Ptr<MinorGCTest>, depth: usize) {
        self.construct_with_max_depth(test, 1, depth);
    }

    #[inline]
    pub unsafe fn construct_with_max_depth(&self, test: Ptr<MinorGCTest>, current_depth: usize, mut max_depth: usize) {
        self.m().current_depth = current_depth;
        self.m().max_depth = max_depth;
        {
            let mut t = rt::room!(usize);
            self.next.construct(if current_depth != max_depth {
                make_garbage_collected_3::<Self, _, _, _, _, _>(
                    test.get_allocation_handle(),
                    test,
                    {
                        t = current_depth.wrapping_add(1);
                        t.p()
                    },
                    max_depth.p(),
                )
            } else {
                Ptr::null()
            });
        }
        _ = GCOnConstruction::<{ GCType::Minor as i32 }>::new_minor(test, current_depth);
        self.m.construct(make_garbage_collected::<Small>(test.get_allocation_handle()));
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {
        v.trace(self.next.p());
        v.trace(self.m.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitNestedInConstructionObjectsTest {
    pub base: MinorGCTest,
}

rt::derives!(MinorGCTestRevisitNestedInConstructionObjectsTest, base: MinorGCTest);

impl MinorGCTestRevisitNestedInConstructionObjectsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            gced = BasicPersistent::<NestedInConstructionWithYoungRef, StrongPersistentPolicy>::construct_minor(
                make_garbage_collected_allocation_handle::<NestedInConstructionWithYoungRef, _, _, _, _>(
                    self.get_allocation_handle(),
                    self.p(),
                    Ptr::to(&mut 10)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_591_VALUE.p() })
            )
        );
        self.collect_minor();
        let mut p = gced.get();
        while !p.is_null() {
            {
                expect_true!(
                    is_heap_object_old(p.cast()),
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
                    c"IsHeapObjectOld(p)",
                    875
                );
                expect_true_2!(
                    is_heap_object_old(p.m.to_ptr().cast()),
                    c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
                    c"IsHeapObjectOld(p->m)",
                    876
                );
            }
            p = p.next.get();
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut self.remembered_in_construction_objects().size()),
            u32,
            usize,
            c"0u",
            c"RememberedInConstructionObjects().size()",
            c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc",
            879
        );
    }
}

pub static MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_minor_gc_test_revisit_nested_in_construction_objects_test_test_info() {
    *MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MinorGCTest".p(), rt::zeroed!(allocator<i8>))).0), c"RevisitNestedInConstructionObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 865)).0), get_type_id_minor_gc_test(), SuiteApiResolver::<MinorGCTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 865), SuiteApiResolver::<MinorGCTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".p(), 865), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMinorGCTestRevisitNestedInConstructionObjectsTest>(TestFactoryImpl::<MinorGCTestRevisitNestedInConstructionObjectsTest>::new_minor_gc_test_revisit_nested_in_construction_objects_test())).0).release().cast())
    };
}

impl MinorGCTestRevisitNestedInConstructionObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MinorGCTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MinorGCTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorGCTestRevisitNestedInConstructionObjectsTestVtable {
    pub destroy: unsafe fn(*mut MinorGCTestRevisitNestedInConstructionObjectsTest),
    pub delete: unsafe fn(*mut MinorGCTestRevisitNestedInConstructionObjectsTest),
    pub set_up: unsafe fn(*mut MinorGCTestRevisitNestedInConstructionObjectsTest),
    pub tear_down: unsafe fn(*mut MinorGCTestRevisitNestedInConstructionObjectsTest),
    pub test_body: unsafe fn(*mut MinorGCTestRevisitNestedInConstructionObjectsTest),
    pub setup: unsafe fn(*mut MinorGCTestRevisitNestedInConstructionObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MINOR_GC_TEST_REVISIT_NESTED_IN_CONSTRUCTION_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestRevisitNestedInConstructionObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MinorGCTestRevisitNestedInConstructionObjectsTestVtable {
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
